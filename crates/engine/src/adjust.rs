//! Adjusting an output: tone, color and detail for the whole image and within masks (florastack-edit), applied after
//! its retouch strokes and before its annotations.
//!
//! - **Stored** with the output (`Output::adjustments`, florastack-edit's `Adjustments` as data), changed only by the
//!   `adjust.*` commands, one undo step each (`Edit::SetAdjustments`); `None` and neutral adjustments leave the output
//!   as it is.
//! - **Written**: `output.save` and `export.run` write an output with its adjustments (`commands::output::Pixels`),
//!   rendered at full size from its retouched result. The reproducibility sidecar keeps the output's record, so
//!   `export.reproduce` renders them again.
//! - **Shown**: the adjust session ([`AdjustSession`], `adjust.open` to `adjust.close`) holds one output's renderer,
//!   made once from its retouched result, so that `adjust.preview` renders a view's size in a fraction of a second,
//!   reusing what the last render left alone. Apps draw its last preview through [`AdjustView`] and learn what changed
//!   with [`crate::Engine::take_adjust_changes`].
//!
//! The subject and background masks find the subject in the output itself (florastack-edit's `subject`). The depth
//! masks need the stack's depth map ([`depth`]): a depth-map output's own (its `depth` map), or, for the other methods,
//! the frames' focus measured at a quarter of their size and kept as the output's `focus-depth` map
//! (`adjust.mapDepth`; an export that needs it and finds none measures it for itself).
//!
//! An output is mirrored, turned, straightened and cropped last (the adjustments' `geometry`, florastack-edit's
//! [`Geometry`] and [`Layout`]). Whatever is written beside an output and lines up with it goes through the same layout:
//! its maps and its aligned frames. Everything before that, the retouch strokes, the masks and the project's maps, keeps
//! the coordinates of the output as it was stacked.
//!
//! The renderer works in linear Rec. 2020 primaries: an output is converted from its own primaries (its ICC profile's,
//! or sRGB's without one) and back, keeping its color-space tag, so that an adjusted output is written as the output
//! is.

use std::sync::Arc;

use florastack_codecs::{ColorEngine, LightCraftColor, NamedSpace, Profile, StandardCurve};
use florastack_core::{AnyImage, ColorSpace, Image};
use florastack_edit::{Adjustments, Renderer, Request};
use florastack_project::{Output, OutputId};

use crate::error::CommandError;
use crate::view::DisplayImage;

pub use florastack_edit::Adjustments as Settings;
pub use florastack_edit::Click;
pub use florastack_edit::settings::{MAX_CLICKS, MAX_SAMPLES};
/// What the apps edit: florastack-edit's settings.
pub use florastack_edit::{Component, Global, Local, Mask, Op, Selection, Shape, Stroke};
pub use florastack_edit::{CropHandle, Geometry, Layout, Mirror};

/// An output's adjustments, the defaults when it has none; refused when they don't read or aren't valid.
pub(crate) fn adjustments(output: &Output) -> Result<Adjustments, CommandError> {
    let Some(value) = &output.adjustments else { return Ok(Adjustments::default()) };
    let adjustments: Adjustments = florastack_project::from_data("adjustments", value)?;
    adjustments.validate()?;
    Ok(adjustments)
}

/// The adjustments an output is written with: `None` when they change nothing.
pub(crate) fn to_apply(output: &Output) -> Result<Option<Adjustments>, CommandError> {
    let adjustments = adjustments(output)?;
    Ok((!adjustments.is_neutral()).then_some(adjustments))
}

/// What converts an output's linear samples to the renderer's primaries and back.
pub(crate) struct Working {
    own: Profile,
    rec2020: Profile,
    color: ColorSpace,
}

impl Working {
    /// For `image`, linear light in the primaries its profile names (sRGB's without one).
    pub(crate) fn of(image: &Image<f32>) -> Result<Working, CommandError> {
        let engine = LightCraftColor;
        let own = match &image.color_space().icc {
            Some(icc) => engine.parse(icc)?,
            None => engine.standard(NamedSpace::Srgb, StandardCurve::Linear)?,
        };
        Ok(Working { own, rec2020: engine.standard(NamedSpace::Rec2020, StandardCurve::Linear)?, color: image.color_space().clone() })
    }

    /// `image` in Rec. 2020 primaries.
    pub(crate) fn to_rec2020(&self, image: &mut Image<f32>) -> Result<(), CommandError> {
        LightCraftColor.convert(image, &self.own, &self.rec2020)?;
        Ok(())
    }

    /// `image`, in Rec. 2020 primaries, back in the output's, with its color-space tag.
    pub(crate) fn back(&self, image: &mut Image<f32>) -> Result<(), CommandError> {
        LightCraftColor.convert(image, &self.rec2020, &self.own)?;
        image.set_color_space(self.color.clone());
        Ok(())
    }
}

/// A renderer for an output's (retouched) result, with what converts its renders back.
pub(crate) fn renderer(result: AnyImage) -> Result<(Renderer, Working), CommandError> {
    let mut image = crate::commands::scientific::linear(result)?;
    let working = Working::of(&image)?;
    working.to_rec2020(&mut image)?;
    let renderer = Renderer::new(&image)?;
    Ok((renderer, working))
}

/// `result` with `adjustments` applied at full size, as files are written, with the stack's `depth` map when its masks
/// need it.
pub(crate) fn apply(result: AnyImage, adjustments: &Adjustments, depth: Option<&Image<f32>>) -> Result<AnyImage, CommandError> {
    // Turning and cropping alone need no renderer: the samples stay what they are, beyond white too.
    if adjustments.keeps_tones() {
        return place(result, &adjustments.geometry);
    }
    let (renderer, working) = renderer(result)?;
    let renderer = match depth {
        Some(depth) => renderer.with_depth(depth)?,
        None => renderer,
    };
    let mut image = renderer.render(adjustments, &Request::FULL)?;
    working.back(&mut image)?;
    Ok(AnyImage::F32(image))
}

/// `image`, an output as it was stacked or one of its maps, mirrored, turned, straightened and cropped by `geometry`. A
/// map of one channel takes the nearest values: its measurements aren't blended.
pub(crate) fn place(image: AnyImage, geometry: &Geometry) -> Result<AnyImage, CommandError> {
    let layout = geometry.layout(image.width(), image.height());
    if layout.is_identity() {
        return Ok(image);
    }
    if image.channels() == 1 || geometry.angle == 0.0 {
        return Ok(match &image {
            AnyImage::U8(i) => AnyImage::U8(layout.map(i)?),
            AnyImage::U16(i) => AnyImage::U16(layout.map(i)?),
            AnyImage::F32(i) => AnyImage::F32(layout.map(i)?),
        });
    }
    Ok(AnyImage::F32(layout.image(&crate::commands::scientific::linear(image)?)?))
}

/// The output map that keeps the stack's depth map of an output that isn't a depth map.
pub(crate) const FOCUS_DEPTH: &str = "focus-depth";

/// A depth map's 16-bit samples (0 for the first frame to 65535 for the last) as fractions, for the renderer.
pub(crate) fn depth(map: &Image<u16>) -> Result<Image<f32>, CommandError> {
    let data = map.rows().flat_map(|row| row.iter().map(|&v| f32::from(v) / 65535.0)).collect();
    Ok(Image::from_vec(map.width(), map.height(), 1, ColorSpace::LINEAR, data).map_err(florastack_stack::StackError::from)?)
}

/// See the module documentation.
pub(crate) struct AdjustSession {
    pub output: OutputId,
    pub renderer: Arc<Renderer>,
    pub working: Arc<Working>,
    /// What the renderer was made from: the output's image and its visible strokes (`crate::retouch::render_key`).
    pub base: String,
    /// The last preview rendered, and the adjustments it shows; and the output without them, with where it lies in its
    /// own whole preview, when asked for.
    pub preview: Option<Arc<DisplayImage>>,
    pub before: Option<(Arc<DisplayImage>, Placement)>,
    /// Where the preview lies in the whole preview it is part of, and how it shows the output.
    pub placement: Placement,
    pub layout: Option<Layout>,
    pub shown: Option<Adjustments>,
    pub changes: AdjustChanges,
}

/// Where a preview lies: the size of the whole preview it is part of, and its top left corner there (a zoomed view's
/// window of it, `adjust.preview`'s `window`; the corner is 0, 0 without one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placement {
    pub full: (usize, usize),
    pub x: usize,
    pub y: usize,
}

/// What changed in the adjust session since an app last asked ([`crate::Engine::take_adjust_changes`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdjustChanges {
    /// Whether a new preview was rendered.
    pub preview: bool,
    /// Whether an output was opened (everything is new) or the session closed.
    pub opened: bool,
    pub closed: bool,
}

/// The adjust session, as an app draws it.
pub struct AdjustView<'a> {
    pub(crate) session: &'a AdjustSession,
}

impl AdjustView<'_> {
    pub fn output(&self) -> OutputId {
        self.session.output
    }

    /// The size of the output as it was stacked, in pixels: before it is turned and cropped.
    pub fn size(&self) -> (usize, usize) {
        (self.session.renderer.width(), self.session.renderer.height())
    }

    /// The last preview rendered (`adjust.preview`), linear light in sRGB's primaries.
    pub fn preview(&self) -> Option<&DisplayImage> {
        self.session.preview.as_deref()
    }

    /// The output without its adjustments, in the last preview's view, when `adjust.preview` was asked for it.
    pub fn before(&self) -> Option<&DisplayImage> {
        self.session.before.as_ref().map(|b| b.0.as_ref())
    }

    /// The previews, shared: the last one, and the output without its adjustments with where that lies in its own
    /// whole preview.
    #[allow(clippy::type_complexity)] // Two pictures, one with its place.
    pub fn previews(&self) -> (Option<Arc<DisplayImage>>, Option<(Arc<DisplayImage>, Placement)>) {
        (self.session.preview.clone(), self.session.before.clone())
    }

    /// Where the last preview lies in the whole preview it is part of.
    pub fn placement(&self) -> Placement {
        self.session.placement
    }

    /// How the last preview shows the output: turned and cropped, or uncropped.
    pub fn layout(&self) -> Option<Layout> {
        self.session.layout
    }

    /// The geometry the last preview was rendered with, which may not be the output's any more.
    pub fn geometry(&self) -> Option<Geometry> {
        self.session.shown.as_ref().map(|a| a.geometry)
    }

    /// Whether the session has the stack's depth map, which the depth masks need.
    pub fn has_depth(&self) -> bool {
        self.session.renderer.has_depth()
    }
}

#[cfg(test)]
mod tests {
    use florastack_core::Encoding;

    use super::*;

    /// An image in Adobe RGB's primaries goes to Rec. 2020 and back unchanged, with its tag.
    #[test]
    fn primaries_go_to_rec2020_and_back() {
        let profile = LightCraftColor.standard(NamedSpace::AdobeRgb, StandardCurve::Linear).unwrap();
        let color = ColorSpace { encoding: Encoding::Linear, icc: Some(profile.bytes().clone()) };
        let data: Vec<f32> = (0..48).map(|i| (i % 7) as f32 / 7.0).collect();
        let original = Image::from_vec(4, 4, 3, color.clone(), data).unwrap();
        let working = Working::of(&original).unwrap();
        let mut image = original.clone();
        working.to_rec2020(&mut image).unwrap();
        assert!(image.as_raw().iter().zip(original.as_raw()).any(|(a, b)| (a - b).abs() > 1e-3), "converted");
        working.back(&mut image).unwrap();
        assert_eq!(image.color_space(), &color);
        let d = image.as_raw().iter().zip(original.as_raw()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(d < 1e-5, "{d}");
        // Without a profile, sRGB's primaries.
        let srgb = Image::from_vec(2, 2, 3, ColorSpace::LINEAR, vec![0.5; 12]).unwrap();
        let mut image = srgb.clone();
        let working = Working::of(&srgb).unwrap();
        working.to_rec2020(&mut image).unwrap();
        working.back(&mut image).unwrap();
        assert!(image.as_raw().iter().all(|v| (v - 0.5).abs() < 1e-5));
    }
}
