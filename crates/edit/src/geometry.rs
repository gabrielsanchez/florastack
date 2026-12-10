//! Mirroring, turning, straightening and cropping an adjusted image.
//!
//! [`Geometry`] is what the user sets, in the order it applies: the image is mirrored, turned by quarter turns,
//! straightened by an angle about its center, and cropped. The crop's rectangle and the angle are those of the image as
//! it is seen, mirrored and turned, so [`Geometry::turn`] and [`Geometry::flip`] carry them along: the crop stays on
//! what it frames.
//!
//! [`Geometry::layout`] resolves the settings for an image's size into a [`Layout`]: the result's size and where each of
//! its pixels comes from. Everything that must line up goes through one: the image, its maps, its aligned frames,
//! previews at any size ([`Layout::reduced`]), and the points an app draws or clicks ([`Layout::to_output`],
//! [`Layout::to_source`]). Without an angle a layout only moves pixels, and copies them exactly. An angle resamples the
//! image once, by core's bicubic warp; a map of measurements, such as depths, takes the nearest pixel's value instead,
//! as a blend of two depths is a depth nothing has.
//!
//! The rules of a crop's frame (keeping it inside the straightened image, what dragging its handles does) are
//! LightCraft's (`lightcraft-geom`).

use florastack_core::ops::{Border, Interpolation, warp_into};
use florastack_core::{Affine, Image, Orientation, Rect, Sample};
use lightcraft_geom::{CropGeometry, CropHandle as LcHandle, Point, Rect as LcRect, crop_fit_angle, drag_crop};
use rayon::prelude::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::EditError;
use crate::render::Window;
use crate::settings::check;

/// The largest angle an image is straightened by, in degrees either way. Beyond it, a quarter turn is nearer.
pub const MAX_ANGLE: f64 = 45.0;
/// The smallest a crop's side may be, as a fraction of the image's: less than a pixel of any image.
pub const MIN_CROP: f64 = 1e-6;
/// How far outside the image a crop's edge may be given, as fractions of its side: a long image straightened by a large
/// angle reaches many times its short side. Turning and mirroring take an edge
/// at `v` to `1 - v`, so the range is the same from either side.
const CROP_LIMITS: (f64, f64) = (-99.0, 100.0);
/// The most elongated crop [`Geometry::with_aspect`] makes, as a ratio of its sides.
pub const MAX_ASPECT: f64 = 100.0;

/// How an image is mirrored, turned, straightened and cropped, in that order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Geometry {
    /// Whether the image is mirrored left to right, before it is turned.
    pub mirror: bool,
    /// How many quarter turns clockwise it is turned, from 0 to 3.
    #[schemars(range(max = 3))]
    pub turns: u8,
    /// The angle it is straightened by, in degrees clockwise, from -45 to 45.
    #[schemars(range(min = -45.0, max = 45.0))]
    pub angle: f64,
    /// What is kept of it: the left, top, right and bottom edges as fractions of the mirrored and turned image's width
    /// and height, level in the straightened image. `null` keeps all of it, or the largest part in its proportions that
    /// an angle leaves without empty corners. A crop that reaches past the image is moved and shrunk inside it.
    pub crop: Option<[f64; 4]>,
}

/// Which way an image is mirrored, as it is seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Mirror {
    /// Left and right change places.
    Horizontal,
    /// Top and bottom change places.
    Vertical,
}

/// What is dragged of a crop's frame: a corner, an edge, or all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CropHandle {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
    Top,
    Right,
    Bottom,
    Left,
    /// The whole frame, moved at its size.
    Move,
}

impl CropHandle {
    /// The corners and edges, with where each is on the frame, as fractions of its width and height.
    pub const GRIPS: [(CropHandle, [f64; 2]); 8] = [
        (CropHandle::TopLeft, [0.0, 0.0]),
        (CropHandle::TopRight, [1.0, 0.0]),
        (CropHandle::BottomRight, [1.0, 1.0]),
        (CropHandle::BottomLeft, [0.0, 1.0]),
        (CropHandle::Top, [0.5, 0.0]),
        (CropHandle::Right, [1.0, 0.5]),
        (CropHandle::Bottom, [0.5, 1.0]),
        (CropHandle::Left, [0.0, 0.5]),
    ];

    fn lightcraft(self) -> LcHandle {
        match self {
            CropHandle::TopLeft => LcHandle::TopLeft,
            CropHandle::TopRight => LcHandle::TopRight,
            CropHandle::BottomRight => LcHandle::BottomRight,
            CropHandle::BottomLeft => LcHandle::BottomLeft,
            CropHandle::Top => LcHandle::Top,
            CropHandle::Right => LcHandle::Right,
            CropHandle::Bottom => LcHandle::Bottom,
            CropHandle::Left => LcHandle::Left,
            CropHandle::Move => LcHandle::Move,
        }
    }
}

impl Geometry {
    /// Whether it leaves the image as it is.
    pub fn is_neutral(&self) -> bool {
        *self == Geometry::default()
    }

    /// Checks the ranges.
    pub fn validate(&self) -> Result<(), EditError> {
        if self.turns > 3 {
            return Err(EditError::invalid(format!("turns must be from 0 to 3, not {}", self.turns)));
        }
        check("angle", self.angle, -MAX_ANGLE, MAX_ANGLE)?;
        if let Some([left, top, right, bottom]) = self.crop {
            for v in [left, top, right, bottom] {
                check("crop", v, CROP_LIMITS.0, CROP_LIMITS.1)?;
            }
            // A hair less than the smallest side, which `1 - v` can round away.
            let least = MIN_CROP * 0.999;
            if right - left < least || bottom - top < least {
                return Err(EditError::invalid("the crop's right edge must be right of its left one, and its bottom edge below its top one"));
            }
        }
        Ok(())
    }

    /// The whole image's orientation: its mirroring and quarter turns.
    pub fn orientation(&self) -> Orientation {
        Orientation::from_parts(self.mirror, self.turns)
    }

    /// The size of a `width` x `height` image once it is turned.
    pub fn turned_size(&self, width: usize, height: usize) -> (usize, usize) {
        if self.turns % 2 == 1 { (height, width) } else { (width, height) }
    }

    /// This geometry with the result turned by `quarters` more quarter turns clockwise (counter-clockwise when
    /// negative).
    #[must_use]
    pub fn turn(self, quarters: i32) -> Geometry {
        let mut g = self;
        for _ in 0..quarters.rem_euclid(4) {
            g.turns = (g.turns + 1) % 4;
            g.crop = g.crop.map(|[left, top, right, bottom]| [1.0 - bottom, left, 1.0 - top, right]);
        }
        g
    }

    /// This geometry with the result mirrored.
    #[must_use]
    pub fn flip(self, mirror: Mirror) -> Geometry {
        // Mirroring after `turns` quarter turns is turning the other way after mirroring.
        let flipped = Geometry {
            mirror: !self.mirror,
            turns: (4 - self.turns % 4) % 4,
            angle: if self.angle == 0.0 { 0.0 } else { -self.angle },
            crop: self.crop.map(|[left, top, right, bottom]| [1.0 - right, top, 1.0 - left, bottom]),
        };
        match mirror {
            Mirror::Horizontal => flipped,
            Mirror::Vertical => flipped.turn(2),
        }
    }

    /// This geometry straightened to `angle` degrees instead, for an image of `width` x `height`: the crop stays as it
    /// is while it fits the straightened image, and shrinks about its center where it doesn't. Without a crop, the
    /// result stays the largest that fits.
    #[must_use]
    pub fn straightened(self, angle: f64, width: usize, height: usize) -> Geometry {
        let angle = if angle.is_finite() { angle.clamp(-MAX_ANGLE, MAX_ANGLE) } else { 0.0 };
        let Some(_) = self.crop else { return Geometry { angle, ..self } };
        let (w, h) = self.sides(width, height);
        Geometry { angle, crop: Some(edges(self.frame(width, height).with_angle(angle, w, h).rect)), ..self }
    }

    /// This geometry with the largest crop whose width is `aspect` times its height.
    #[must_use]
    pub fn with_aspect(self, aspect: f64, width: usize, height: usize) -> Geometry {
        let aspect = if aspect.is_finite() { aspect.clamp(1.0 / MAX_ASPECT, MAX_ASPECT) } else { 1.0 };
        let (w, h) = self.sides(width, height);
        Geometry { crop: Some(edges(crop_fit_angle(w, h, self.angle, Some(aspect)).rect)), ..self }
    }

    /// This geometry with `crop` instead, moved and shrunk inside the straightened image; `None` for no crop.
    #[must_use]
    pub fn cropped(self, crop: Option<[f64; 4]>, width: usize, height: usize) -> Geometry {
        let asked = Geometry { crop, ..self };
        Geometry { crop: crop.map(|_| edges(asked.frame(width, height).rect)), ..self }
    }

    /// This geometry with its crop's `handle` dragged from `grab` to `pointer` (fractions of the turned image), its
    /// width kept `aspect` times its height when given. The frame stays inside the straightened image, and the edges
    /// across from the handle stay where they are.
    #[must_use]
    pub fn dragged(
        self,
        handle: CropHandle,
        (grab, pointer): ([f64; 2], [f64; 2]),
        aspect: Option<f64>,
        (width, height): (usize, usize),
    ) -> Geometry {
        let (w, h) = self.sides(width, height);
        let [grab, pointer] = [grab, pointer].map(|p| Point::new(p[0], p[1]));
        let frame = drag_crop(self.frame(width, height), handle.lightcraft(), grab, pointer, w, h, aspect);
        Geometry { crop: Some(edges(frame.rect)), ..self }
    }

    /// The crop's edges (left, top, right, bottom, as [`Geometry::crop`] gives them) as it applies to an image of
    /// `width` x `height`: inside the straightened image, and without a crop all that is kept.
    pub fn crop_edges(&self, width: usize, height: usize) -> [f64; 4] {
        edges(self.frame(width, height).rect)
    }

    /// Whether the crop shows any of an image of `width` x `height`: whether it meets the upright box around the
    /// straightened image. One that doesn't frames nothing, and can't be moved inside it meaningfully.
    pub fn crop_meets_image(&self, width: usize, height: usize) -> bool {
        let Some([left, top, right, bottom]) = self.crop else { return true };
        let (w, h) = self.sides(width, height);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        // Half the box's sides, as fractions of the turned image's.
        let (across, down) = ((w * cos.abs() + h * sin.abs()) / (2.0 * w), (w * sin.abs() + h * cos.abs()) / (2.0 * h));
        left < 0.5 + across && right > 0.5 - across && top < 0.5 + down && bottom > 0.5 - down
    }

    /// The turned image's sides.
    fn sides(&self, width: usize, height: usize) -> (f64, f64) {
        let (w, h) = self.turned_size(width.max(1), height.max(1));
        (w as f64, h as f64)
    }

    /// The crop's frame in the straightened image, inside it.
    fn frame(&self, width: usize, height: usize) -> CropGeometry {
        let (w, h) = self.sides(width, height);
        match self.crop {
            Some([left, top, right, bottom]) => {
                CropGeometry { rect: LcRect::new(left, top, right, bottom), angle: self.angle }.bounded(w, h).constrained(w, h)
            }
            None => crop_fit_angle(w, h, self.angle, None),
        }
    }

    /// Where this geometry puts the pixels of an image of `width` x `height`.
    pub fn layout(&self, width: usize, height: usize) -> Layout {
        let source = (width.max(1), height.max(1));
        let orientation = self.orientation();
        let frame = self.frame(width, height);
        let (w, h) = self.sides(width, height);
        if self.angle == 0.0 {
            let (turned_w, turned_h) = self.turned_size(source.0, source.1);
            let (x, out_w) = span(frame.rect.x0, frame.rect.x1, turned_w);
            let (y, out_h) = span(frame.rect.y0, frame.rect.y1, turned_h);
            return Layout::copy(source, orientation, Rect::new(x, y, out_w, out_h), false);
        }
        let rect = frame.rect_px(w, h);
        // Rounded down, so that the result reaches no further than the crop.
        let pixels = |v: f64, max: f64| whole((v + 1e-6).floor().clamp(1.0, max.max(1.0)));
        let size = (pixels(rect.width(), w + h), pixels(rect.height(), w + h));
        Layout::turned(source, orientation, self.angle, (rect.center().x, rect.center().y), size, false)
    }

    /// Where the whole image's pixels go, mirrored, turned and straightened but not cropped: what a crop's frame is
    /// drawn on. An angle leaves the corners of the result empty (0).
    pub fn layout_uncropped(&self, width: usize, height: usize) -> Layout {
        if self.angle == 0.0 {
            return Geometry { crop: None, ..*self }.layout(width, height);
        }
        let (w, h) = self.sides(width, height);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let pixels = |v: f64| whole(v.ceil().clamp(1.0, w + h + 1.0));
        let size = (pixels(w * cos.abs() + h * sin.abs()), pixels(w * sin.abs() + h * cos.abs()));
        Layout::turned((width.max(1), height.max(1)), self.orientation(), self.angle, (w / 2.0, h / 2.0), size, true)
    }
}

/// A crop's edges as [`Geometry::crop`] holds them.
fn edges(r: LcRect) -> [f64; 4] {
    [r.x0, r.y0, r.x1, r.y1]
}

/// A positive whole number as a size.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Positive, and at most an image's sides' sum.
fn whole(v: f64) -> usize {
    v.max(0.0) as usize
}

/// The whole pixels from the edge `from` to the edge `to` (fractions) of `side` pixels: the first, and how many, at
/// least one. The count is rounded on its own, so that a square crop is square wherever it lies.
fn span(from: f64, to: f64, side: usize) -> (usize, usize) {
    let count = whole(((to - from) * side as f64).round()).clamp(1, side.max(1));
    (whole((from * side as f64).round()).min(side.saturating_sub(count)), count)
}

/// A [`Geometry`] for an image of one size: the result's size, and where each of its pixels comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The image's size.
    source: (usize, usize),
    width: usize,
    height: usize,
    /// From the result's pixels to the image's (pixel centers at whole numbers).
    to_source: Affine,
    /// Whether every pixel of the result is one of the image's.
    copies: bool,
    /// Whether the result reaches past the image, where it is empty (0).
    blank: bool,
}

impl Layout {
    /// The pixels in `rect` of the turned image, as they are.
    fn copy(source: (usize, usize), orientation: Orientation, rect: Rect, blank: bool) -> Layout {
        let to_source = Affine::translation(rect.x as f64, rect.y as f64).then(&orientation.to_stored(source.0, source.1));
        Layout { source, width: rect.width, height: rect.height, to_source, copies: true, blank }
    }

    /// `size` pixels around `center` (in the turned image's pixels, edges at whole numbers) of the image turned by
    /// `angle` degrees about its center.
    fn turned(
        source: (usize, usize),
        orientation: Orientation,
        angle: f64,
        center: (f64, f64),
        (width, height): (usize, usize),
        blank: bool,
    ) -> Layout {
        let (w, h) = if orientation.swaps_axes() { (source.1, source.0) } else { source };
        let middle = (w as f64 / 2.0, h as f64 / 2.0);
        let to_source = Affine::translation(0.5 - width as f64 / 2.0 + center.0, 0.5 - height as f64 / 2.0 + center.1)
            .then(&Affine::similarity(middle, 1.0, -angle.to_radians(), (0.0, 0.0)))
            .then(&Affine::translation(-0.5, -0.5))
            .then(&orientation.to_stored(source.0, source.1));
        Layout { source, width, height, to_source, copies: false, blank }
    }

    /// The result's width.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The result's height.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The size of the image it is for.
    pub fn source(&self) -> (usize, usize) {
        self.source
    }

    /// The map from the result's pixels to the image's, pixel centers at whole numbers.
    pub fn affine(&self) -> Affine {
        self.to_source
    }

    /// Whether the result is the image as it is.
    pub fn is_identity(&self) -> bool {
        self.copies && (self.width, self.height) == self.source && self.to_source.is_identity()
    }

    /// This layout for the image reduced to `source` pixels and a result of `width` x `height`, for a preview. One that
    /// copies pixels still does: the crop is moved by less than a pixel of the preview.
    #[must_use]
    pub fn reduced(&self, source: (usize, usize), (width, height): (usize, usize)) -> Layout {
        if source == self.source && (width, height) == (self.width, self.height) {
            return *self;
        }
        let ratio = |a: usize, b: usize| a as f64 / b.max(1) as f64;
        let (kx, ky) = (ratio(self.width, width), ratio(self.height, height));
        let (sx, sy) = (ratio(source.0, self.source.0), ratio(source.1, self.source.1));
        // Sizes scale about the pixels' edges, half a pixel before their centers.
        let scaled = |x: f64, y: f64| Affine { m: [[x, 0.0, 0.5 * x - 0.5], [0.0, y, 0.5 * y - 0.5]] };
        let exact = scaled(kx, ky).then(&self.to_source).then(&scaled(sx, sy));
        let to_source = if self.copies { snapped(&exact, &self.to_source, source, (width, height)) } else { exact };
        Layout { source, width, height, to_source, ..*self }
    }

    /// The part of the image that `window` of the result is made from, with `margin` more pixels around it.
    pub fn source_rect(&self, window: Window, margin: usize) -> Rect {
        let last = |v: usize, size: usize| (v + size.max(1) - 1) as f64;
        let corners = [
            (window.x as f64, window.y as f64),
            (last(window.x, window.width), window.y as f64),
            (window.x as f64, last(window.y, window.height)),
            (last(window.x, window.width), last(window.y, window.height)),
        ]
        .map(|(x, y)| self.to_source.apply(x, y));
        // The bicubic warp reads two pixels around each point.
        let around = margin as f64 + if self.copies { 0.0 } else { 2.0 };
        let axis = |pick: fn(&(f64, f64)) -> f64, side: usize| {
            let (mut from, mut to) = (f64::INFINITY, f64::NEG_INFINITY);
            for v in corners.iter().map(pick) {
                (from, to) = (from.min(v), to.max(v));
            }
            let last = side.saturating_sub(1) as f64;
            let first = whole((from - around).floor().clamp(0.0, last));
            (first, whole((to + around).ceil().clamp(0.0, last)).saturating_sub(first) + 1)
        };
        let ((x, width), (y, height)) = (axis(|p| p.0, self.source.0), axis(|p| p.1, self.source.1));
        Rect::new(x, y, width, height)
    }

    /// The result of `image`, resampled smoothly by an angle: a picture, with three channels or four (the fourth its
    /// coverage), or one whose values blend.
    pub fn image(&self, image: &Image<f32>) -> Result<Image<f32>, EditError> {
        self.check(image)?;
        self.image_window(image, (0, 0), self.whole())
    }

    /// The result of `map`, each pixel the nearest one's value: for measurements, whose blends mean nothing.
    pub fn map<T: Sample>(&self, map: &Image<T>) -> Result<Image<T>, EditError> {
        self.check(map)?;
        self.nearest(map, (0, 0), self.whole())
    }

    fn check<T: Sample>(&self, image: &Image<T>) -> Result<(), EditError> {
        if (image.width(), image.height()) == self.source {
            return Ok(());
        }
        Err(EditError::image(format!("it is {}x{}, not the {}x{} its crop is for", image.width(), image.height(), self.source.0, self.source.1)))
    }

    fn whole(&self) -> Window {
        Window { x: 0, y: 0, width: self.width, height: self.height }
    }

    /// `window` of the result, from the part of the image whose top left corner is the image's pixel `at`.
    pub(crate) fn image_window(&self, part: &Image<f32>, at: (usize, usize), window: Window) -> Result<Image<f32>, EditError> {
        if self.copies {
            return self.nearest(part, at, window);
        }
        let channels = part.channels();
        // Colors under coverage are blended by how much is covered, or the empty pixels' black would darken the edge.
        let covered = channels == 4;
        let weighted = covered.then(|| {
            let mut weighted = part.clone();
            for row in weighted.rows_mut() {
                for p in row.as_chunks_mut::<4>().0 {
                    let a = p[3];
                    for v in &mut p[..3] {
                        *v *= a;
                    }
                }
            }
            weighted
        });
        let mut out = Image::new(window.width, window.height, channels, part.color_space().clone())?;
        let border = if self.blank { Border::Constant(0.0) } else { Border::Clamp };
        warp_into(weighted.as_ref().unwrap_or(part), &self.window_affine(at, window), Interpolation::Bicubic, border, &mut out)?;
        // The cubic overshoots at edges: kept within the image's own range.
        let colors = if covered { 3 } else { channels };
        let (low, high) = part
            .rows()
            .flat_map(|row| row.chunks_exact(channels))
            .flat_map(|p| p.iter().take(colors))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), v| (low.min(*v), high.max(*v)));
        let low = if self.blank { low.min(0.0) } else { low };
        out.par_rows_mut().for_each(|row| {
            for p in row.chunks_exact_mut(channels) {
                let (color, rest) = p.split_at_mut(colors);
                if let Some(a) = rest.first_mut() {
                    *a = a.clamp(0.0, 1.0);
                    let scale = if *a > 1e-4 { 1.0 / *a } else { 0.0 };
                    for v in color.iter_mut() {
                        *v *= scale;
                    }
                }
                for v in color {
                    *v = v.max(low).min(high);
                }
            }
        });
        Ok(out)
    }

    /// `window` of the result from the part of the image at `at`, each pixel the nearest one's.
    fn nearest<T: Sample>(&self, part: &Image<T>, at: (usize, usize), window: Window) -> Result<Image<T>, EditError> {
        let channels = part.channels();
        let mut out = Image::new(window.width, window.height, channels, part.color_space().clone())?;
        let map = self.window_affine(at, window);
        let (last_x, last_y) = (part.width().saturating_sub(1) as f64, part.height().saturating_sub(1) as f64);
        out.par_rows_mut().enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.chunks_exact_mut(channels).enumerate() {
                let (sx, sy) = map.apply(x as f64, y as f64);
                let (sx, sy) = (sx.round(), sy.round());
                if self.blank && !((0.0..=last_x).contains(&sx) && (0.0..=last_y).contains(&sy)) {
                    continue;
                }
                if let Some(from) = part.pixel(whole(sx.min(last_x)), whole(sy.min(last_y))) {
                    pixel.copy_from_slice(from);
                }
            }
        });
        Ok(out)
    }

    /// The map from `window`'s pixels to those of the part of the image at `at`.
    fn window_affine(&self, at: (usize, usize), window: Window) -> Affine {
        Affine::translation(window.x as f64, window.y as f64).then(&self.to_source).then(&Affine::translation(-(at.0 as f64), -(at.1 as f64)))
    }

    /// Where the image's point `p` is in the result, both as fractions of their width and height; outside 0 to 1 when
    /// it is cropped away.
    pub fn to_output(&self, p: [f64; 2]) -> [f64; 2] {
        let Some(back) = self.to_source.inverse() else { return p };
        let (x, y) = back.apply(p[0] * self.source.0 as f64 - 0.5, p[1] * self.source.1 as f64 - 0.5);
        [(x + 0.5) / self.width as f64, (y + 0.5) / self.height as f64]
    }

    /// Which point of the image the result shows at `p`, both as fractions of their width and height.
    pub fn to_source(&self, p: [f64; 2]) -> [f64; 2] {
        let (x, y) = self.to_source.apply(p[0] * self.width as f64 - 0.5, p[1] * self.height as f64 - 0.5);
        [(x + 0.5) / self.source.0 as f64, (y + 0.5) / self.source.1 as f64]
    }
}

/// `map`, from a result of `size` to an image of `source` pixels, turned exactly as `copy` (which copies pixels) is and
/// moved onto whole pixels inside the image.
fn snapped(map: &Affine, copy: &Affine, source: (usize, usize), size: (usize, usize)) -> Affine {
    let axis = |c: f64, [a, b, _]: [f64; 3], side: usize| {
        let reach = (a * size.0.saturating_sub(1) as f64) + (b * size.1.saturating_sub(1) as f64);
        let last = side.saturating_sub(1) as f64;
        // Both ends inside the image: the first pixel's place between these.
        let (low, high) = ((-reach).max(0.0), last - reach.max(0.0));
        [a, b, c.round().min(high).max(low)]
    };
    Affine { m: [axis(map.m[0][2], copy.m[0], source.0), axis(map.m[1][2], copy.m[1], source.1)] }
}
