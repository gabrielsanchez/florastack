//! Rendering adjustments with LightCraft's develop pipeline.
//!
//! A [`Renderer`] holds one image (linear light in Rec. 2020 primaries) and, when the output has one, the stack's depth
//! map ([`Renderer::with_depth`]); it renders any [`Adjustments`] at full size or reduced to fit a view ([`Request`]),
//! reusing the stages of its last renders that the change left alone (dragging a tone slider reruns only the
//! per-pixel stage).
//!
//! The image is handed to the pipeline as a rendered (display-referred) source, whose neutral rendering is the image
//! itself: a stacked output has already been brought into range (its tone compression), so it must not get a camera
//! look or a filmic curve. White balance is then relative, 6500 K being the image as it is.
//!
//! The image is then mirrored, turned, straightened and cropped ([`crate::geometry`]), after everything the pipeline does:
//! masks keep their places on it, and tones don't depend on the crop. A preview renders only the part of the image it
//! shows.
//!
//! The masks of the stack's focus (subject, background, depth ranges) reach the pipeline as segmentation mattes, the
//! ones a file's semantic masks would be: the subject ([`crate::subject`], found in the image itself) as the person
//! matte, which the pipeline's subject and background shapes use, and each depth range, the subject's part whose depth
//! lies in it, as one of the other mattes (skin, hair, teeth, glasses, sky), which a people or sky shape selects. That
//! is why an output's masks select at most [`MAX_DEPTH_RANGES`] different depth ranges.

use std::sync::{Arc, OnceLock};

use florastack_core::{ColorSpace, Image, Rect};
use lightcraft_develop::{BrushStroke, DevelopSettings, LocalAdjustments, Mask as LcMask, MaskComponent, MaskOp, MaskShape, WbMode, WhiteBalance};
use lightcraft_geom::Point;
use lightcraft_pipeline::masks::{MatteKind, Mattes};
use lightcraft_pipeline::{OutputDepth, OutputSpace, Overlay, PixelWindow, Quality, RenderRequest, SourceInfo, StageCache};
use lightcraft_raster::resample::{Filter, resize};
use lightcraft_raster::{Plane, Rgb32f};

use crate::error::EditError;
use crate::geometry::Layout;
use crate::settings::{Adjustments, Component, Global, Local, MAX_DEPTH_RANGES, Mask, Op, Selection, Shape, Stroke};

/// How many stops white is above middle gray (0.18), from which LightCraft's luminance ranges count: their 0 to 1 spans
/// 8 stops below middle gray to 4 above it.
const WHITE_OVER_GREY: f64 = 2.473_931_188_332_412;

/// The mattes that hold depth ranges, in order, with the pipeline shape that selects each.
const DEPTH_SLOTS: [MatteKind; MAX_DEPTH_RANGES] = [MatteKind::Skin, MatteKind::Hair, MatteKind::Teeth, MatteKind::Glasses, MatteKind::Sky];

/// How large a render is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The result's own size.
    Full,
    /// Reduced to fit in `width` by `height`, keeping the aspect ratio (never enlarged).
    Fit { width: usize, height: usize },
}

/// What to render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub size: Size,
    /// A quick render while a slider is dragged: the most expensive refinements are skipped.
    pub draft: bool,
    /// Shows this mask's region tinted red over the adjusted image.
    pub overlay: Option<u32>,
    /// Renders only this part of the image `size` gives (a zoomed view), its pixels as in the whole render.
    pub window: Option<Window>,
    /// Renders the whole image, mirrored, turned and straightened but not cropped, for choosing its crop
    /// ([`crate::Geometry::layout_uncropped`]).
    pub uncropped: bool,
    /// Renders on the GPU when LightCraft's GPU renderer can ([`crate::gpu`]), and on the CPU otherwise: for
    /// previews, as its samples differ from the CPU's by a fraction of an 8-bit step (`tests/gpu.rs`). Files are
    /// rendered on the CPU, the same on every machine.
    pub gpu: bool,
}

impl Request {
    /// The full-size render, as an export writes it.
    pub const FULL: Request = Request { size: Size::Full, draft: false, overlay: None, window: None, uncropped: false, gpu: false };
}

/// A rectangle of a render's pixels: its top left corner and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Window {
    /// The window within a render of `width` by `height`: cut back to it, and at least a pixel.
    #[must_use]
    pub fn within(self, width: usize, height: usize) -> Window {
        let w = PixelWindow { x: self.x, y: self.y, w: self.width, h: self.height }.clamped(width, height);
        Window { x: w.x, y: w.y, width: w.w, height: w.h }
    }
}

/// Gives each image a renderer is made for an id of its own.
static NEXT_IMAGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// One image to adjust, with what its renders reuse.
pub struct Renderer {
    /// The image's id: the same for the renderers [`Renderer::with_depth`] makes from this one.
    id: u64,
    source: Arc<Rgb32f>,
    /// The coverage channel of an RGBA image, which adjustments leave as it is.
    alpha: Option<Plane>,
    color: ColorSpace,
    /// The subject, found when a mask first needs it; shared with the renderers made from this one.
    subject: Arc<OnceLock<Plane>>,
    /// The stack's depth map, from 0 (the first frame) to 1 (the last).
    depth: Option<Arc<Plane>>,
    cache: StageCache,
    /// How many renders the GPU made.
    on_gpu: Arc<std::sync::atomic::AtomicU64>,
}

impl std::fmt::Debug for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Renderer")
            .field("width", &self.source.width)
            .field("height", &self.source.height)
            .field("alpha", &self.alpha.is_some())
            .field("depth", &self.depth.is_some())
            .finish_non_exhaustive()
    }
}

impl Renderer {
    /// A renderer for `image`: linear light in Rec. 2020 primaries, with three channels or four (the fourth coverage).
    /// Its color-space tag is given to every render.
    pub fn new(image: &Image<f32>) -> Result<Renderer, EditError> {
        let channels = image.channels();
        if channels != 3 && channels != 4 {
            return Err(EditError::image(format!("adjustments need an RGB image, not one with {channels} channels")));
        }
        let (width, height) = (image.width(), image.height());
        let mut source = Rgb32f::new(width, height);
        let mut alpha = (channels == 4).then(|| Plane::new(width, height));
        for (y, row) in image.rows().enumerate() {
            let start = y * width;
            let (Some(out), Some(px)) = (source.data.get_mut(start..start + width), Some(row.chunks_exact(channels))) else {
                return Err(EditError::image("the image's rows don't match its size"));
            };
            for (x, (o, p)) in out.iter_mut().zip(px).enumerate() {
                let finite = |v: Option<&f32>| v.copied().filter(|v| v.is_finite()).unwrap_or(0.0);
                *o = [finite(p.first()), finite(p.get(1)), finite(p.get(2))];
                if let Some(a) = alpha.as_mut().and_then(|a| a.data.get_mut(start + x)) {
                    *a = finite(p.get(3));
                }
            }
        }
        Ok(Renderer {
            id: NEXT_IMAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            source: Arc::new(source),
            alpha,
            color: image.color_space().clone(),
            subject: Arc::default(),
            depth: None,
            cache: StageCache::default(),
            on_gpu: Arc::default(),
        })
    }

    /// A renderer of the same image with the stack's depth map, for the depth masks: one channel with the image's
    /// aspect ratio, at any size (a quarter of the image's is plenty), from 0 (in focus in the stack's first frame) to
    /// 1 (its last). The image is shared, not copied.
    pub fn with_depth(&self, depth: &Image<f32>) -> Result<Renderer, EditError> {
        let (w, h) = (depth.width(), depth.height());
        // The map must cover the image: the same aspect ratio within a pixel of the map's rounding.
        let expected = h as f64 * self.source.width as f64 / self.source.height as f64;
        if depth.channels() != 1 || (w as f64 - expected).abs() > 1.0 {
            return Err(EditError::Guide { width: w, height: h });
        }
        let mut plane = Plane::new(w, h);
        for (dst, src) in plane.data.chunks_exact_mut(w).zip(depth.rows()) {
            for (d, s) in dst.iter_mut().zip(src) {
                *d = if s.is_finite() { s.clamp(0.0, 1.0) } else { 0.0 };
            }
        }
        Ok(Renderer {
            id: self.id,
            source: Arc::clone(&self.source),
            alpha: self.alpha.clone(),
            color: self.color.clone(),
            subject: Arc::clone(&self.subject),
            depth: Some(Arc::new(plane)),
            cache: StageCache::default(),
            on_gpu: Arc::clone(&self.on_gpu),
        })
    }

    /// How much each pixel belongs to the subject, from 0 to 1, at most [`crate::subject::WORKING_SIDE`] pixels on its
    /// long side ([`crate::subject`]).
    pub fn subject(&self) -> Result<Image<f32>, EditError> {
        let plane = self.subject_plane();
        Ok(Image::from_vec(plane.width, plane.height, 1, ColorSpace::LINEAR, plane.data.clone())?)
    }

    fn subject_plane(&self) -> &Plane {
        self.subject.get_or_init(|| crate::subject::subject(&self.source))
    }

    pub fn width(&self) -> usize {
        self.source.width
    }

    /// How many renders of this image the GPU made ([`Request::gpu`]), the renderers made from this one included.
    pub fn gpu_renders(&self) -> u64 {
        self.on_gpu.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The image's id: another for every image, the same for a renderer made from this one with a depth map.
    pub fn image_id(&self) -> u64 {
        self.id
    }

    /// The image without adjustments, reduced to fit in `side` by `side` pixels, as 8-bit sRGB: what a model of
    /// photos sees. RGB, rows from the top, with its width and height.
    pub fn rgb8(&self, side: usize) -> Result<(Vec<u8>, usize, usize), EditError> {
        let (w, h) = self.output_size(Size::Fit { width: side, height: side });
        let req = RenderRequest {
            // The size asked for, fitted: never LightCraft's snapping to a nearby exact size.
            exact_size: false,
            max_w: w,
            max_h: h,
            quality: Quality::Full,
            apply_crop: true,
            overlay: Overlay::None,
            space: OutputSpace::Srgb,
            depth: OutputDepth::U8,
            proof: None,
            window: None,
            display: None,
        };
        let (settings, info) = self.lightcraft(&Adjustments::default())?;
        let image = lightcraft_pipeline::render(&self.source, &info, &settings, &req).image;
        let rgb = image.data.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        Ok((rgb, image.width, image.height))
    }

    pub fn height(&self) -> usize {
        self.source.height
    }

    /// Whether the renderer has the stack's depth map, which the depth masks need.
    pub fn has_depth(&self) -> bool {
        self.depth.is_some()
    }

    /// Renders `adjustments`: linear light in Rec. 2020 primaries, with the source's channels and color-space tag.
    /// Neutral adjustments at full size give the image back exactly as it is.
    pub fn render(&self, adjustments: &Adjustments, request: &Request) -> Result<Image<f32>, EditError> {
        adjustments.validate()?;
        let layout = self.layout(adjustments, request.uncropped);
        if layout.is_identity() {
            return self.render_source(adjustments, request, self.output_size(request.size), request.window);
        }
        let out = fitted((layout.width(), layout.height()), request.size);
        // The image at the same scale: what the result's pixels come from.
        let (sw, sh) = layout.source();
        let scale = (out.0 as f64 / layout.width() as f64).max(out.1 as f64 / layout.height() as f64);
        let source = if out == (layout.width(), layout.height()) { (sw, sh) } else { (scaled(sw, scale), scaled(sh, scale)) };
        let layout = layout.reduced(source, out);
        let window = request.window.map_or(Window { x: 0, y: 0, width: out.0, height: out.1 }, |w| w.within(out.0, out.1));
        // A file renders the whole image, so that its pixels are what they are without a crop. A preview renders the
        // part it shows, with a margin for the adjustments that read around each pixel, unless that's most of it.
        let whole = Rect::new(0, 0, source.0, source.1);
        let part = if request.size == Size::Full && request.window.is_none() {
            whole
        } else {
            let part = layout.source_rect(window, (source.0.max(source.1) / 50).clamp(16, 256));
            if part.width * part.height * 4 > source.0 * source.1 * 3 { whole } else { part }
        };
        let cut = (part != whole).then_some(Window { x: part.x, y: part.y, width: part.width, height: part.height });
        let image = self.render_source(adjustments, request, source, cut)?;
        layout.image_window(&image, (part.x, part.y), window)
    }

    /// Where `adjustments` put the image's pixels: cropped, or `uncropped` for choosing a crop.
    pub fn layout(&self, adjustments: &Adjustments, uncropped: bool) -> Layout {
        let (w, h) = (self.source.width, self.source.height);
        if uncropped { adjustments.geometry.layout_uncropped(w, h) } else { adjustments.geometry.layout(w, h) }
    }

    /// The size of the whole render `request` asks for, its window being a part of it.
    pub fn render_size(&self, adjustments: &Adjustments, request: &Request) -> (usize, usize) {
        let layout = self.layout(adjustments, request.uncropped);
        fitted((layout.width(), layout.height()), request.size)
    }

    /// Renders `adjustments` without their geometry: the image at `w` by `h` pixels, or `window` of it.
    fn render_source(
        &self,
        adjustments: &Adjustments,
        request: &Request,
        (w, h): (usize, usize),
        window: Option<Window>,
    ) -> Result<Image<f32>, EditError> {
        let window = window.map(|win| win.within(w, h));
        if request.overlay.is_none() && window.is_none() && (w, h) == (self.source.width, self.source.height) && adjustments.keeps_tones() {
            return self.assemble(&self.source.data.iter().flatten().copied().collect::<Vec<_>>(), (w, h), None);
        }
        let (settings, info) = self.lightcraft(adjustments)?;
        let overlay = request
            .overlay
            .and_then(|id| adjustments.masks.iter().position(|m| m.id == id))
            .and_then(|i| u16::try_from(i + 1).ok())
            .map_or(Overlay::None, |id| Overlay::Mask { id, view: lightcraft_pipeline::MaskView::Color, color: [230, 40, 40], opacity: 60 });
        let req = RenderRequest {
            // The size asked for, fitted: never LightCraft's snapping to a nearby exact size.
            exact_size: false,
            max_w: w,
            max_h: h,
            quality: if request.draft { Quality::Draft } else { Quality::Full },
            apply_crop: true,
            overlay,
            space: OutputSpace::Rec2020,
            depth: if matches!(overlay, Overlay::None) { OutputDepth::F32Linear } else { OutputDepth::U8 },
            proof: None,
            window: window.map(|w| PixelWindow { x: w.x, y: w.y, w: w.width, h: w.height }),
            display: None,
        };
        let rendered = match self.on_gpu(request.gpu, &info, &settings, &req) {
            Some(rendered) => rendered,
            None => lightcraft_pipeline::render_cached(&self.source, &info, &settings, &req, &self.cache),
        };
        if let Some(deep) = rendered.deep {
            let lightcraft_pipeline::DeepSamples::F32(samples) = deep.samples else {
                return Err(EditError::image("the pipeline gave integer samples for a float render"));
            };
            return self.placed(&samples, (deep.width, deep.height), (w, h), window);
        }
        // An overlay is drawn on the 8-bit rendition, in Rec. 2020 with its curve: back to linear light.
        let trc = OutputSpace::Rec2020.trc();
        let image = rendered.image;
        let samples: Vec<f32> = image.data.iter().flat_map(|p| [p[0], p[1], p[2]].map(|v| trc.decode(f32::from(v) / 255.0))).collect();
        self.placed(&samples, (image.width, image.height), (w, h), window)
    }

    /// `req` rendered on the GPU, when `gpu` asks for it and the GPU renders it; `None` otherwise. Its float render is
    /// the HDR one, which with HDR off (always, here) is the linear float render the CPU makes.
    #[cfg(not(target_arch = "wasm32"))]
    fn on_gpu(&self, gpu: bool, info: &SourceInfo, settings: &DevelopSettings, req: &RenderRequest) -> Option<lightcraft_pipeline::Rendered> {
        if !gpu {
            return None;
        }
        let depth = if req.depth == OutputDepth::F32Linear { OutputDepth::F32Hdr } else { req.depth };
        let rendered = lightcraft_gpu::try_render(&self.source, info, settings, &RenderRequest { depth, ..*req }, Some(&self.cache)).ok()?;
        self.on_gpu.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(rendered)
    }

    /// The browser build renders on the CPU (LightCraft's GPU renderer has no WebGPU device there).
    #[cfg(target_arch = "wasm32")]
    #[allow(clippy::unused_self)] // The native version's signature.
    fn on_gpu(&self, _: bool, _: &SourceInfo, _: &DevelopSettings, _: &RenderRequest) -> Option<lightcraft_pipeline::Rendered> {
        None
    }

    /// [`Renderer::assemble`] for a render of `got` pixels asked for at `full` size, or of `window` of it.
    fn placed(&self, samples: &[f32], got: (usize, usize), full: (usize, usize), window: Option<Window>) -> Result<Image<f32>, EditError> {
        match window {
            Some(win) if (win.width, win.height) != got => Err(EditError::image("the pipeline rendered another window than the one asked for")),
            Some(win) => self.assemble(samples, full, Some(win)),
            None => self.assemble(samples, got, None),
        }
    }

    /// The color a color-range mask samples at `point` (fractions of the image's width and height), in `OkLab`, as
    /// [`Shape::Color`]'s samples hold it: the image's color there after the whole image's adjustments. `None`
    /// outside the image. Like a mask's, the point's place is the image's before its geometry.
    pub fn sample_color(&self, adjustments: &Adjustments, point: [f64; 2]) -> Result<Option<[f64; 3]>, EditError> {
        adjustments.validate()?;
        let (settings, info) = self.lightcraft(adjustments)?;
        let (w, h) = self.output_size(Size::Fit { width: 1024, height: 1024 });
        let req = RenderRequest {
            // The size asked for, fitted: never LightCraft's snapping to a nearby exact size.
            exact_size: false,
            max_w: w,
            max_h: h,
            quality: Quality::Full,
            apply_crop: true,
            overlay: Overlay::None,
            space: OutputSpace::Rec2020,
            depth: OutputDepth::U8,
            proof: None,
            window: None,
            display: None,
        };
        Ok(lightcraft_pipeline::color_range_sample(&self.source, &info, &settings, &req, Point::new(point[0], point[1])))
    }

    /// The size a render of `size` has before its geometry.
    fn output_size(&self, size: Size) -> (usize, usize) {
        fitted((self.source.width, self.source.height), size)
    }

    /// An image from interleaved RGB `samples`: a render of `full` (width, height), or of `window` of it, with the
    /// source's coverage resized to `full` and cut to the window.
    fn assemble(&self, samples: &[f32], full: (usize, usize), window: Option<Window>) -> Result<Image<f32>, EditError> {
        let win = window.unwrap_or(Window { x: 0, y: 0, width: full.0, height: full.1 });
        let (w, h) = (win.width, win.height);
        let Some(alpha) = &self.alpha else {
            return Ok(Image::from_vec(w, h, 3, self.color.clone(), samples.to_vec())?);
        };
        let resized;
        let alpha = if (alpha.width, alpha.height) == full {
            alpha
        } else {
            resized = resize(alpha, full.0, full.1, Filter::Bilinear);
            &resized
        };
        let mut data = Vec::new();
        data.try_reserve_exact(w.saturating_mul(h).saturating_mul(4)).map_err(|_| EditError::image("out of memory"))?;
        for (y, row) in samples.chunks_exact(w.max(1) * 3).take(h).enumerate() {
            let start = (win.y + y) * alpha.width + win.x;
            let coverage = alpha.data.get(start..start + w).ok_or_else(|| EditError::image("the window reaches past the image"))?;
            for (rgb, a) in row.as_chunks::<3>().0.iter().zip(coverage) {
                data.extend_from_slice(rgb);
                data.push(*a);
            }
        }
        Ok(Image::from_vec(w, h, 4, self.color.clone(), data)?)
    }

    /// The pipeline's settings and source description for `adjustments`.
    fn lightcraft(&self, adjustments: &Adjustments) -> Result<(DevelopSettings, SourceInfo), EditError> {
        let ranges = adjustments.depth_ranges();
        let mut info = SourceInfo { raw: false, ..SourceInfo::default() };
        if adjustments.uses_subject() {
            let depth = match (&self.depth, ranges.is_empty()) {
                (Some(depth), _) => Some(depth.as_ref()),
                (None, true) => None,
                (None, false) => return Err(EditError::NoDepth),
            };
            info.mattes = Some(Arc::new(mattes(self.subject_plane(), depth, &ranges)));
        }
        let mut settings = global(&adjustments.global);
        settings.masks = adjustments
            .masks
            .iter()
            .enumerate()
            .filter(|(_, m)| m.visible)
            .map(|(i, m)| mask(m, u32::try_from(i + 1).unwrap_or(u32::MAX), &ranges))
            .collect();
        Ok((settings, info))
    }
}

/// The size of an image of `w` by `h` pixels rendered at `size`.
fn fitted((w, h): (usize, usize), size: Size) -> (usize, usize) {
    match size {
        Size::Full => (w, h),
        Size::Fit { width, height } => {
            let scale = (width as f64 / w as f64).min(height as f64 / h as f64).min(1.0);
            (scaled(w, scale), scaled(h, scale))
        }
    }
}

/// `v` pixels at `scale` (at most 1): at least one.
fn scaled(v: usize, scale: f64) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Positive and at most the image's size.
    let reduced = (v as f64 * scale).round() as usize;
    reduced.clamp(1, v.max(1))
}

/// The subject as the person matte, and each depth range, the subject's part in it, as the matte of its slot.
fn mattes(subject: &Plane, depth: Option<&Plane>, ranges: &[[f64; 3]]) -> Mattes {
    let to_u8 = |f: &dyn Fn(usize, f32) -> f32| {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped to [0, 255] first.
        let data = subject.data.iter().enumerate().map(|(i, v)| (f(i, *v).clamp(0.0, 1.0) * 255.0 + 0.5) as u8).collect();
        lightcraft_raster::Image { width: subject.width, height: subject.height, data }
    };
    let mut mattes = Mattes::default();
    mattes.push(MatteKind::Person, to_u8(&|_, v| v));
    let Some(depth) = depth else { return mattes };
    for (range, kind) in ranges.iter().zip(DEPTH_SLOTS) {
        #[allow(clippy::cast_possible_truncation)] // Fractions from 0 to 1.
        let [from, to, feather] = range.map(|v| v as f32);
        // The depth map's resolution can differ from the subject's: sample it at the same fraction of the image.
        let (sw, sh, dw, dh) = (subject.width, subject.height, depth.width, depth.height);
        let matte = to_u8(&|i, s| {
            let (x, y) = (i % sw, i / sw);
            let d = depth.data.get((y * dh / sh.max(1)) * dw + x * dw / sw.max(1)).copied().unwrap_or(0.0);
            s * window(d, from, to, feather)
        });
        mattes.push(kind, matte);
    }
    mattes
}

/// How much `depth` lies within `[from, to]`: 1 inside, fading smoothly to 0 over `feather` beyond either end.
fn window(depth: f32, from: f32, to: f32, feather: f32) -> f32 {
    let fade = |d: f32| if feather > 0.0 { 1.0 - smoothstep((d / feather).clamp(0.0, 1.0)) } else { f32::from(u8::from(d <= 0.0)) };
    if depth < from {
        fade(from - depth)
    } else if depth > to {
        fade(depth - to)
    } else {
        1.0
    }
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Relative temperature (a mired shift around 6500 K, the image as it is) in Kelvin: the scale LightCraft gives
/// rendered images (its `rel_to_kelvin`).
fn kelvin(relative: f64) -> f64 {
    1e6 / (1e6 / 6500.0 - relative.clamp(-100.0, 100.0) * 0.8)
}

/// The pipeline's settings for the whole image's adjustments.
fn global(g: &Global) -> DevelopSettings {
    let mut s = DevelopSettings::default();
    #[allow(clippy::float_cmp)] // Neutral means exactly 0.
    if g.temperature != 0.0 || g.tint != 0.0 {
        s.wb = WhiteBalance { mode: WbMode::Custom, temp: kelvin(g.temperature), tint: g.tint, ..s.wb };
    }
    s.light.exposure = g.exposure;
    s.light.contrast = g.contrast;
    s.light.highlights = g.highlights;
    s.light.shadows = g.shadows;
    s.light.whites = g.whites;
    s.light.blacks = g.blacks;
    s.effects.texture = g.texture;
    s.effects.clarity = g.clarity;
    s.effects.dehaze = g.dehaze;
    s.color.vibrance = g.vibrance;
    s.color.saturation = g.saturation;
    s.detail.sharpen_amount = g.sharpening;
    s.detail.sharpen_radius = g.sharpen_radius;
    s.detail.sharpen_detail = g.sharpen_detail;
    s.detail.sharpen_masking = g.sharpen_masking;
    s.detail.nr_luminance = g.noise_reduction;
    s.detail.nr_detail = g.noise_detail;
    s.detail.nr_color = g.color_noise;
    s
}

fn local(l: &Local) -> LocalAdjustments {
    LocalAdjustments {
        temp: l.temperature,
        tint: l.tint,
        exposure: l.exposure,
        contrast: l.contrast,
        highlights: l.highlights,
        shadows: l.shadows,
        whites: l.whites,
        blacks: l.blacks,
        texture: l.texture,
        clarity: l.clarity,
        dehaze: l.dehaze,
        saturation: l.saturation,
        sharpness: l.sharpness,
        noise: l.noise,
        amount: l.amount,
        ..LocalAdjustments::default()
    }
}

fn mask(m: &Mask, id: u32, ranges: &[[f64; 3]]) -> LcMask {
    LcMask {
        id,
        name: m.name.clone(),
        visible: true,
        invert: m.invert,
        components: m.components.iter().map(|c| component(c, ranges)).collect(),
        adjust: local(&m.adjust),
        refine: m.refine,
        // An output has no lens corrections or transform under its masks: the frame as rendered.
        on_photo: false,
    }
}

fn point(p: [f64; 2]) -> Point {
    Point::new(p[0], p[1])
}

fn component(c: &Component, ranges: &[[f64; 3]]) -> MaskComponent {
    let op = match c.op {
        Op::Add => MaskOp::Add,
        Op::Subtract => MaskOp::Subtract,
        Op::Intersect => MaskOp::Intersect,
    };
    let shape = match &c.shape {
        // An ellipse far larger than the image, with a hard edge: everything.
        Shape::Whole => MaskShape::Radial { center: Point::new(0.5, 0.5), rx: 100.0, ry: 100.0, angle: 0.0, feather: 0.0, invert: false },
        Shape::Linear { start, end } => MaskShape::Linear { start: point(*start), end: point(*end) },
        Shape::Radial { center, radius_x, radius_y, angle, feather } => {
            MaskShape::Radial { center: point(*center), rx: *radius_x, ry: *radius_y, angle: *angle, feather: *feather, invert: false }
        }
        Shape::Brush { strokes } => MaskShape::Brush { strokes: strokes.iter().map(stroke).collect() },
        Shape::Luminance { low, high, low_feather, high_feather } => {
            // LightCraft's scale runs from 8 stops below middle gray to 4 above it; FloraStack's from 8 stops below
            // white to white, `high` at white taking in everything brighter.
            let level = |v: f64| (8.0 * v + WHITE_OVER_GREY) / 12.0;
            let width = |v: f64| 8.0 * v / 12.0;
            let hi = if *high >= 1.0 { 1.0 } else { level(*high) };
            MaskShape::LuminanceRange { lo: level(*low), hi, lo_feather: width(*low_feather), hi_feather: width(*high_feather) }
        }
        Shape::Color { samples, refine } => MaskShape::ColorRange { samples: samples.clone(), refine: *refine },
        Shape::Subject => MaskShape::Subject,
        Shape::Background => MaskShape::Background,
        // An AI selection the model hasn't made yet selects nothing (LightCraft's pipeline would guess one).
        Shape::Object { clicks, selection: Some(selection) } => MaskShape::Object {
            hint: clicks.iter().filter(|c| c.include).map(|c| point(c.at)).collect(),
            exclude: clicks.iter().filter(|c| !c.include).map(|c| point(c.at)).collect(),
            seg: Some(seg_mask(selection)),
            detail: Vec::new(),
            edge: 0.0,
        },
        Shape::Described { text, selection: Some(selection) } => {
            MaskShape::Prompt { text: text.clone(), seg: Some(seg_mask(selection)), detail: Vec::new(), edge: 0.0 }
        }
        Shape::Object { selection: None, .. } | Shape::Described { selection: None, .. } => nothing(),
        Shape::Depth { from, to, feather } => {
            #[allow(clippy::float_cmp)] // The same range, exactly: `Adjustments::depth_ranges` collected it from this shape.
            let slot = ranges.iter().position(|r| *r == [*from, *to, *feather]).and_then(|i| DEPTH_SLOTS.get(i));
            match slot {
                Some(MatteKind::Sky) => MaskShape::Sky,
                Some(kind) => {
                    let part = match kind {
                        MatteKind::Hair => "hair",
                        MatteKind::Teeth => "teeth",
                        MatteKind::Glasses => "glasses",
                        _ => "skin",
                    };
                    MaskShape::People { person: 0, parts: vec![part.to_owned()] }
                }
                // Validation allows no more ranges than slots; select nothing rather than another range.
                None => nothing(),
            }
        }
    };
    MaskComponent { name: None, op, invert: c.invert, shape }
}

/// A shape that selects nothing: a gradient wholly above the image.
fn nothing() -> MaskShape {
    MaskShape::Linear { start: Point::new(0.0, -2.0), end: Point::new(0.0, -1.0) }
}

/// A stored selection as LightCraft's pipeline reads it.
fn seg_mask(s: &Selection) -> lightcraft_develop::SegMask {
    lightcraft_develop::SegMask { side: s.side, data: s.data.clone(), rect: None, grid: None }
}

fn stroke(s: &Stroke) -> BrushStroke {
    BrushStroke {
        points: s.points.iter().copied().map(point).collect(),
        size: s.size,
        feather: s.feather,
        flow: s.flow,
        erase: s.erase,
        ..BrushStroke::default()
    }
}
