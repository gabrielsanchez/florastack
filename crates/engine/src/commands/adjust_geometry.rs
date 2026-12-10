//! Turning, mirroring, straightening and cropping an adjusted output (florastack-edit's `Geometry`): part of its
//! adjustments, applied after them and before the annotations, one undo step a command.

use florastack_edit::{Geometry, Mirror};
use florastack_project::OutputId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::adjust::{AdjustInfo, change, find, invalid};
use crate::error::{CommandError, Invalid};
use crate::registry::{CommandSpec, Meta, Params};
use crate::session::Session;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::instant(
            Meta::new("adjust.rotate", "Rotate", "Turns an output by quarter turns, in one undo step.")
                .help(
                    "Turns the output as it is seen, with its crop, by `quarterTurns` clockwise (counter-clockwise when \
                     negative). Pixels are copied, never resampled. Masks stay on what they select. For a smaller angle, \
                     straighten it with `adjust.crop`. The stacked output itself doesn't change: files are written turned.",
                )
                .undoable()
                .examples(&[r#"{ "output": 3, "quarterTurns": 1 }"#, r#"{ "output": 3, "quarterTurns": -1 }"#]),
            rotate,
        ),
        CommandSpec::instant(
            Meta::new("adjust.mirror", "Mirror", "Mirrors an output left to right or top to bottom, in one undo step.")
                .help(
                    "Mirrors the output as it is seen, with its crop: `horizontal` swaps left and right, `vertical` top and \
                     bottom. Mirroring again takes it back. Pixels are copied, never resampled.",
                )
                .undoable()
                .examples(&[r#"{ "output": 3, "direction": "horizontal" }"#]),
            mirror,
        ),
        CommandSpec::instant(
            Meta::new("adjust.crop", "Crop and straighten", "Crops an output, or straightens it by an angle, in one undo step.")
                .help(
                    "`rect` keeps the part between its left, top, right and bottom edges, fractions of the width and height \
                     of the output as `adjust.rotate` and `adjust.mirror` turned it; a part that reaches past the output is \
                     moved and shrunk inside it, and one wholly outside it is refused. `aspect` keeps the largest part with sides in that ratio (width, height), and \
                     `whole` everything. `angle` straightens: it turns the output about its center, in degrees clockwise, \
                     the crop shrinking where it would show empty corners; the edges of `rect` are then level in the \
                     straightened output. Only straightening resamples pixels, once. Exports, depth and confidence maps and \
                     aligned frames are written cropped alike. What is left out stays as it was.",
                )
                .undoable()
                .examples(&[
                    r#"{ "output": 3, "rect": [0.1, 0.2, 0.9, 0.8] }"#,
                    r#"{ "output": 3, "aspect": [1, 1], "angle": 1.5 }"#,
                    r#"{ "output": 3, "whole": true, "angle": 0 }"#,
                ]),
            crop,
        ),
    ]
}

/// How far to turn an output.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RotateParams {
    /// The output's id, as `output.list` lists it.
    output: OutputId,
    /// Quarter turns clockwise, from -3 to 3; counter-clockwise when negative.
    #[schemars(range(min = -3, max = 3))]
    quarter_turns: i32,
}

impl Params for RotateParams {
    fn check(&self) -> Result<(), Invalid> {
        if (-3..=3).contains(&self.quarter_turns) { Ok(()) } else { Err(Invalid::new("quarterTurns", "must be from -3 to 3")) }
    }
}

/// How to mirror an output.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct MirrorParams {
    /// The output's id, as `output.list` lists it.
    output: OutputId,
    /// Which sides change places.
    direction: Mirror,
}

impl Params for MirrorParams {}

/// What to keep of an output.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CropParams {
    /// The output's id, as `output.list` lists it.
    output: OutputId,
    /// The left, top, right and bottom edges of the part to keep, as fractions of the turned output's width and height.
    #[serde(default)]
    rect: Option<[f64; 4]>,
    /// Keeps the largest part whose sides have this ratio: its width and height, such as 3 and 2; at most 100 to 1.
    #[serde(default)]
    aspect: Option<[f64; 2]>,
    /// Keeps the whole output, or the largest part an angle leaves without empty corners.
    #[serde(default)]
    whole: bool,
    /// The angle to straighten the output by, in degrees clockwise, from -45 to 45.
    #[serde(default)]
    #[schemars(range(min = -45.0, max = 45.0))]
    angle: Option<f64>,
}

impl Params for CropParams {
    fn check(&self) -> Result<(), Invalid> {
        match usize::from(self.rect.is_some()) + usize::from(self.aspect.is_some()) + usize::from(self.whole) {
            0 if self.angle.is_none() => return Err(Invalid::new("rect", "give `rect`, `aspect`, `whole` or `angle`")),
            0 | 1 => {}
            _ => return Err(Invalid::new("rect", "give only one of `rect`, `aspect` and `whole`")),
        }
        if let Some([w, h]) = self.aspect {
            let most = florastack_edit::geometry::MAX_ASPECT;
            if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 && (1.0 / most..=most).contains(&(w / h))) {
                return Err(Invalid::new("aspect", format!("must be two positive numbers, one at most {most} times the other")));
            }
        }
        let field = if self.rect.is_some() { "rect" } else { "angle" };
        Geometry { angle: self.angle.unwrap_or_default(), crop: self.rect, ..Geometry::default() }
            .validate()
            .map_err(|e| Invalid::new(field, invalid(&e).reason))
    }
}

/// An output turned, mirrored or cropped.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Placed {
    /// The size its files have now, in pixels.
    width: usize,
    height: usize,
    #[serde(flatten)]
    info: AdjustInfo,
}

/// Changes output `id`'s geometry, given the size it was stacked at, as one undo step.
fn place(
    session: &mut Session,
    id: OutputId,
    to: impl FnOnce(Geometry, (usize, usize)) -> Result<Geometry, CommandError>,
) -> Result<Placed, CommandError> {
    let size = super::output::stacked_size(session, find(session, id)?)?;
    let mut layout = None;
    let adjustments = change(session, id, |a| {
        a.geometry = to(a.geometry, size)?;
        layout = Some(a.geometry.layout(size.0, size.1));
        Ok(())
    })?;
    let (width, height) = layout.map_or(size, |l| (l.width(), l.height()));
    Ok(Placed { width, height, info: AdjustInfo::new(id, adjustments) })
}

/// `g` with its crop inside the output, as turning and mirroring carry it along.
fn kept(g: Geometry, (w, h): (usize, usize)) -> Geometry {
    g.cropped(g.crop, w, h)
}

fn rotate(session: &mut Session, p: RotateParams) -> Result<Placed, CommandError> {
    place(session, p.output, |g, size| Ok(kept(g, size).turn(p.quarter_turns)))
}

fn mirror(session: &mut Session, p: MirrorParams) -> Result<Placed, CommandError> {
    place(session, p.output, |g, size| Ok(kept(g, size).flip(p.direction)))
}

fn crop(session: &mut Session, p: CropParams) -> Result<Placed, CommandError> {
    place(session, p.output, |g, (w, h)| {
        let angled = Geometry { angle: p.angle.unwrap_or(g.angle), ..g };
        Ok(match (p.rect, p.aspect) {
            (Some(rect), _) => {
                if !(Geometry { crop: Some(rect), ..angled }).crop_meets_image(w, h) {
                    let source = Invalid::new("rect", "lies wholly outside the output: its edges are fractions of the output's sides, from 0 to 1");
                    return Err(CommandError::Invalid { command: "adjust.crop".to_owned(), source });
                }
                angled.cropped(Some(rect), w, h)
            }
            (None, Some([across, down])) => angled.with_aspect(across / down, w, h),
            (None, None) if p.whole => Geometry { crop: None, ..angled },
            (None, None) => g.straightened(angled.angle, w, h),
        })
    })
}
