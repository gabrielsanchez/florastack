//! Stacking: the stacking settings, a preference group of the project (`stack.get`, `stack.set`, `stack.reset`), the
//! weighted average, the pyramid method, the depth-map method and the wavelet method of the aligned frames as new
//! outputs (`stack.average`, `stack.pyramid`, `stack.depthMap`, `stack.wavelet`, jobs), and a quarter-scale preview of
//! any of them (`stack.preview`, a preview job).
//!
//! Every job stacks the enabled frames of the stored alignment run, in the run's processing order, on the canvas of the
//! framing the alignment settings choose, as `align.info` shows it; frames whose alignment was rejected are left out
//! (their transform is only their reference's). Every enabled frame must be in the run: a frame added or enabled
//! since is an error that asks for `align.run`. Each frame is read and developed as alignment read it, with the
//! stack's defect mask inpainted (`align::Plan`), its brightness matched to the master's with the gain alignment
//! measured, and handed to florastack-stack's stacker, then dropped: memory holds one frame and the accumulators,
//! whatever the depth of the stack.
//!
//! - **The full stack** (`stack.average`, `stack.pyramid`, `stack.depthMap`, `stack.wavelet`) warps each frame onto the
//!   canvas a tile at a time, as the stacker reads it ([`Warped`]: florastack-align's `warp_to_canvas`, bicubic, with
//!   the frame's coverage, so that in wide framing a frame adds nothing where it has no pixels), and RAW frames get the
//!   settings' demosaic. Its commit adds the output (`Edit::AddOutput`, one undo step): the stacked image in the cache,
//!   linear `f32` TIFF, with an alpha channel when some pixels are covered by no frame (only wide framing has them),
//!   and a small JPEG preview for lists, with the method's parameters and the frames it was made from.
//! - **Range** (the pyramid and wavelet methods): the stack comes out unclipped and is brought into `[0, 1]` as its
//!   `tone` setting says (florastack-stack's `compress_range`). When that changes any pixel, the result before it is
//!   kept as the output's `extended` map, which `output.save` writes for "retain extended range" files.
//! - **Two passes** (the depth-map and wavelet methods): every frame is read twice, once to measure its focus and once
//!   to composite, with what the second pass needs made between them: the depth map from the focus statistics, or the
//!   wavelet method's choices of frame at every level. The depth-map method's output keeps the depth map and the
//!   confidence map as its `depth` and `confidence` maps, 16-bit (`output.save` with `map`), the depth at full
//!   precision as `depth-frames`, and where the depth was filled, each pixel's blend width as `depth-blend` (32-bit),
//!   which the export's contribution maps take again.
//! - **The CPU only** (the wavelet method): florastack-gpu has no kernels for it, so it stacks on the CPU even when a
//!   GPU is chosen.
//! - **The preview** (`stack.preview`) reduces each frame to a quarter of its size as soon as it is read
//!   (florastack-align's `thumbnail`, which the filmstrip uses too: block averages, then Lanczos3) and warps the small
//!   copy onto the quarter-size canvas as the full stack warps the frame (tile by tile, bicubic, with its feathered
//!   coverage), with the settings scaled to match (`Method::reduced`); RAW frames get the fast demosaic. The session
//!   keeps the small copies ([`ReducedFrames`]), so that the next preview, after a change of a setting, reads no file
//!   and only stacks; `stack.threshold` and the depth maps the adjust and retouch commands measure share them. It runs in the
//!   preview lane, beside a full stack, and a newer call cancels an older one still running, so that a preview follows
//!   every change of a setting. Its result stays in the session, the latest only, for a viewer to read
//!   (`Engine::stack_preview`); with `keepFile` it is also a lossless TIFF in `previews/`, which nothing in the project refers to:
//!   no undo step, and the file goes when the project is next closed or opened.
//!
//! Slabbing (`stack.slabbed`, `slab.rs`) stacks with the same plan, a method for the slabs and one for the final stack.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use florastack_align::{AlignError, Canvas, DEFAULT_FEATHER, Framing, Status, thumbnail, warp_to_canvas};
use florastack_core::{Affine, AnyImage, Image, Monitor, Rect};
use florastack_gpu::ops::WarpGeometry;
use florastack_gpu::{Frame as GpuFrame, GpuError, GpuStacked, GpuTiling, Method as GpuMethod};
// florastack-gpu's stacker natively, the browser's GPU worker's in a browser: the same methods (`crate::webgpu`).
#[cfg(not(target_arch = "wasm32"))]
use florastack_gpu::GpuStacker as DeviceStacker;

#[cfg(target_arch = "wasm32")]
use crate::webgpu::RemoteStacker as DeviceStacker;
use florastack_project::{Area, CacheDir, CacheRef, Edit, FrameId, Group, Input, Maps, NewOutput, OutputId, Preferences, Table};
use florastack_raw::Quality;
use florastack_stack::{
    AVERAGE, AverageSettings, DEPTH_MAP, Decisions, DepthMap, DepthSettings, FocusStats, FrameProgress, FrameSource, Gained, Lowpass, MAX_RADIUS,
    Method, PREVIEW_FACTOR, PYRAMID, Patch, PyramidSettings, Selector, StackError, StackSettings, StackShape, Stacked, Stacker, ThresholdMode,
    Tiling, Tone, WAVELET, Wavelet, WaveletSettings, compress_range, out_of_range,
};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize};

use super::align::Plan;
use super::check_name;
use crate::compute::{Backend, Compute, GpuDevice};
use crate::error::{CommandError, Invalid};
use crate::jobs::{JobContext, JobPlan, Lane, Stage, commit};
use crate::project::{
    Stale, align_settings, confidence_map, depth_map, develop_record, extended_map, stack_settings, stale_alignment, stored_alignment,
    write_float_rows, write_image, write_image_in, write_preview,
};
use crate::registry::{CommandSpec, Meta, NoParams, Params, Requires};
use crate::session::Session;

pub(crate) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::query(
            Meta::new("stack.get", "Stacking settings", "The stacking methods' settings.")
                .help(
                    "Every setting, with the keys the preferences don't set at their defaults: for the weighted average \
                     (`average`), the radius sharpness is measured over, the smoothing of the blend and the power that \
                     sets how strongly the sharpest frame wins; for the pyramid method (`pyramid`), the number of \
                     levels, the grit suppression, the decisions (luminance or channels), the range limit, the tone \
                     compression and the coarse limit; for the depth-map method (`depth_map`), the estimation radius, \
                     the smoothing radius and the contrast threshold: how it is chosen (`threshold`: auto, level or \
                     percentile), and its `level` and `percentile`; for the wavelet method (`wavelet`), the number of \
                     levels, the filter bank, the activity window, the consistency filter, the low-pass rule, the grit \
                     suppression, the noise floor, the range limit and the tone compression.",
                )
                .requires(Requires::Project),
            get,
        ),
        CommandSpec::instant(
            Meta::new("stack.set", "Set stacking settings", "Changes some of the stacking methods' settings.")
                .help(
                    "Only the keys given change, as when a preset is applied: `{\"average\": {\"radius\": 2}}` changes \
                     the weighted average's radius and leaves the rest as it is. The result is checked whole, and a \
                     misspelled key is an error. The settings apply to the next stack and preview.",
                )
                .undoable()
                .examples(&[
                    r#"{ "average": { "radius": 2.0 } }"#,
                    r#"{ "pyramid": { "grit": 0.25, "tone": "clip" } }"#,
                    r#"{ "depth_map": { "threshold": "percentile", "percentile": 40 } }"#,
                    r#"{ "wavelet": { "lowpass": "average", "window": 5 } }"#,
                ]),
            set,
        ),
        CommandSpec::instant(
            Meta::new("stack.reset", "Reset stacking settings", "Puts every stacking setting back at its default.").undoable(),
            reset,
        ),
    ]
    .into_iter()
    .chain(stacking())
    .collect()
}

/// The stacking jobs: one per method, and the preview.
fn stacking() -> Vec<CommandSpec> {
    vec![
        CommandSpec::job(
            Meta::new("stack.average", "Stack by weighted average", "Stacks the aligned frames by weighted average into a new output.")
                .help(
                    "Blends every frame into every pixel, each weighted by its sharpness there: the Laplacian's \
                     energy, averaged over `radius` pixels and raised to `power`, the weights smoothed over \
                     `smoothing` pixels. Fast, and a good fallback for simple subjects; where near and far detail \
                     overlap, the pyramid method is sharper. Uses the project's settings (`stack.get`), or the ones \
                     given for this stack only, and the stored alignment, framed as the alignment settings say \
                     (`align.info`): align the stack first with `align.run`, and again after adding or enabling \
                     frames. Frames whose alignment was rejected are left out. Pixels that no frame covers, which only \
                     wide framing has, are transparent. Runs as a job; the output is added in one undo step when it \
                     ends, or not at all when it is cancelled.",
                )
                .undoable()
                .examples(&["{}", r#"{ "radius": 2.0, "smoothing": 2.0, "name": "Average, smooth" }"#]),
            Lane::Heavy,
            average,
        ),
        CommandSpec::job(
            Meta::new("stack.pyramid", "Stack by pyramid", "Stacks the aligned frames by the pyramid method into a new output.")
                .help(
                    "Decomposes every frame into a Laplacian pyramid and keeps, at every level and position, the \
                     coefficients of the frame with the most local energy: the finest detail of every frame survives \
                     where near and far structure overlap (hair, bristles, antennae), without the veils the weighted \
                     average leaves around out-of-focus edges. The finest level is blended to keep noise down \
                     (`grit`), choices are made on luminance or on each channel (`decisions`), every pixel is held \
                     within the range the frames span there (`rangeLimit`), and the result is brought into [0, 1] as \
                     `tone` says; when that changes any pixel, the result before it is kept with the output for \
                     \"retain extended range\" files (`output.save` with `extendedRange` and 32-bit float). \
                     `coarseLimit` (off by default) keeps the coarse levels' choices within that many frames of the \
                     frame in focus there. Uses the project's settings (`stack.get`), or the ones given for this stack \
                     only, and the stored alignment, as `stack.average` does. Runs as a job; the output is added in \
                     one undo step when it ends, or not at all when it is cancelled.",
                )
                .undoable()
                .examples(&["{}", r#"{ "grit": 0.25, "name": "Pyramid, more detail" }"#, r#"{ "decisions": "channels", "tone": "keep" }"#]),
            Lane::Heavy,
            pyramid,
        ),
        CommandSpec::job(
            Meta::new("stack.depthMap", "Stack by depth map", "Stacks the aligned frames by the depth-map method into a new output.")
                .help(
                    "Finds, for every pixel, the frame in which it is sharpest, smooths that depth map with an \
                     edge-aware filter and takes each pixel from the frames at its depth, blending the two on either \
                     side: every pixel's color and contrast are its frames', for smooth tones and accurate color. Where \
                     the confidence (how clearly the sharpest frame stands out) is below the threshold, as in an \
                     out-of-focus background or on a smooth surface, the depth is filled from the confident pixels \
                     around instead, and blended from up to three frames on either side of it, which averages away \
                     their noise and the rings frames of slightly different brightness would leave. `radius` is the estimation radius the focus is measured over, `smoothing` the \
                     reach of the depth map's smoothing, and `threshold` how the contrast threshold is chosen: `auto` \
                     (from the statistics: the pixels whose depth follows noise, or else the 10th percentile), `level` \
                     (the absolute `level`) or `percentile` (`percentile` percent of the pixels). Reads every frame \
                     twice. The output keeps the depth map (the frame index scaled to 16 bits, 0 for the first frame) \
                     and the confidence map (0.5 at the threshold) as its `depth` and `confidence` maps, the depth \
                     at full precision as `depth-frames` and, where it was filled, each pixel's blend width in frames \
                     as `depth-blend`, which `output.save` writes with `map`. Where near and far detail overlap \
                     (hair, bristles), the pyramid method is sharper. Uses the project's settings (`stack.get`), or the \
                     ones given for this stack only, and the stored alignment, as `stack.average` does. Runs as a job; \
                     the output is added in one undo step when it ends, or not at all when it is cancelled.",
                )
                .undoable()
                .examples(&[
                    "{}",
                    r#"{ "threshold": "percentile", "percentile": 50, "name": "Depth map, more filled" }"#,
                    r#"{ "radius": 3.0, "smoothing": 16.0 }"#,
                ]),
            Lane::Heavy,
            depth,
        ),
        wavelet_spec(),
        CommandSpec::job(
            Meta::new("stack.preview", "Preview stack", "Stacks the aligned frames at a quarter of their size, as a quick preview.")
                .help(
                    "The weighted average of `stack.average`, or with `method` \"pyramid\", \"depth-map\" or \
                     \"wavelet\" the method of `stack.pyramid`, `stack.depthMap` or `stack.wavelet`, on frames \
                     reduced to a quarter of their size on each side with the settings scaled to match, so that it \
                     shows in seconds what the full stack will look like. Takes the same settings as that method's command. The \
                     first preview reads every frame; the engine keeps the reduced frames in memory, so that later \
                     previews of the same frames read no file and take a fraction of the time. The engine \
                     keeps the latest preview, and the latest of each method, in memory for its viewer, until the \
                     project is closed: no output, no undo step. With `keepFile` the preview is also written as a \
                     linear 32-bit float TIFF in the project's `previews/` folder and its `path` returned; each such \
                     file stays until the project is closed. Runs beside other jobs as a preview; a newer call \
                     replaces an older one of the same method still running, so call it after every change of a \
                     setting, and previews of two methods both finish.",
                )
                .requires(Requires::Project)
                .supersede_by("method", "average")
                .examples(&[
                    "{}",
                    r#"{ "smoothing": 3.0 }"#,
                    r#"{ "method": "pyramid", "grit": 0.25 }"#,
                    r#"{ "method": "depth-map", "threshold": "level", "level": 0.002 }"#,
                    r#"{ "method": "wavelet", "window": 5 }"#,
                ]),
            Lane::Preview,
            preview,
        ),
    ]
}

/// `stack.wavelet`.
fn wavelet_spec() -> CommandSpec {
    CommandSpec::job(
        Meta::new("stack.wavelet", "Stack by wavelet", "Stacks the aligned frames by the wavelet method into a new output.")
            .help(
                "Splits every frame by a shift-invariant wavelet transform and keeps, at every level and \
                 position, the detail of the frame with the most local activity, measured on luminance over a \
                 `window` of 3 or 5 samples: like the pyramid method, it keeps the finest detail where near and \
                 far structure overlap, and on real stacks it keeps a little more of it, with about as much \
                 noise. `levels` (0 chooses from the canvas's size) and `wavelet` (the filter bank, `bior22` or \
                 `db2`) shape the transform, `consistency` replaces isolated choices by the choice around them, \
                 `lowpass` makes the coarsest structure from the frames in focus there (`focus`), their average \
                 (`average`, which lightens dark objects only the sharp frames show) or the frame chosen most \
                 often (`select`), `noiseFloor` is the frames' noise in percent of white (0.4 by default, 0 off; \
                 raise it for high-ISO frames), below which the finest level blends frames evenly rather than \
                 picking the noisiest, and `grit`, `rangeLimit` and `tone` work as the pyramid's do. Reads every \
                 frame twice, stacks on the CPU only, and takes several times the pyramid's time and about twice \
                 its memory. Uses the project's settings (`stack.get`), or the ones given for this stack only, and \
                 the stored alignment, as `stack.average` does. Runs as a job; the output is added in one undo \
                 step when it ends, or not at all when it is cancelled.",
            )
            .undoable()
            .examples(&[
                "{}",
                r#"{ "window": 5, "name": "Wavelet, wider window" }"#,
                r#"{ "noiseFloor": 1.0, "name": "Wavelet, high ISO" }"#,
                r#"{ "lowpass": "average", "tone": "keep" }"#,
            ]),
        Lane::Heavy,
        wavelet,
    )
}

/// The stacking settings.
#[derive(Debug, Serialize, JsonSchema)]
struct Settings {
    /// Every setting, with the defaults filled in.
    settings: StackSettings,
}

fn get(session: &Session, _: NoParams) -> Result<Settings, CommandError> {
    Ok(Settings { settings: stack_settings(session.project()?)? })
}

/// Some stacking settings: any of [`StackSettings`]' keys, checked as such.
#[derive(Debug)]
struct StackPatch(Table);

impl<'de> Deserialize<'de> for StackPatch {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<StackPatch, D::Error> {
        let table = Table::deserialize(deserializer)?;
        // Every key, and the type of every value, is checked by the settings type itself.
        StackSettings::deserialize(serde_json::Value::Object(table.clone())).map_err(serde::de::Error::custom)?;
        Ok(StackPatch(table))
    }
}

impl JsonSchema for StackPatch {
    fn schema_name() -> Cow<'static, str> {
        StackSettings::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        StackSettings::json_schema(generator)
    }
}

impl Params for StackPatch {}

/// Sets the stacking preferences to `table`, after checking the settings it makes; no step when nothing changes.
fn set_table(session: &mut Session, table: Table) -> Result<Settings, CommandError> {
    let mut preferences = Preferences::new();
    preferences.set(Group::Stack, &table)?;
    let settings: StackSettings = preferences.get(Group::Stack)?;
    settings.validate().map_err(|e| session.invalid("settings", e.to_string()))?;
    if session.project()?.preferences.group(Group::Stack) != preferences.group(Group::Stack) {
        session.apply(Edit::SetPreferences { group: Group::Stack, table: preferences.group(Group::Stack).clone() })?;
    }
    Ok(Settings { settings })
}

fn set(session: &mut Session, patch: StackPatch) -> Result<Settings, CommandError> {
    let mut top = Preferences::new();
    top.set(Group::Stack, &patch.0)?;
    let mut merged = session.project()?.preferences.only(&[Group::Stack]);
    merged.layer(&top);
    set_table(session, merged.group(Group::Stack).clone())
}

fn reset(session: &mut Session, _: NoParams) -> Result<Settings, CommandError> {
    set_table(session, Table::new())
}

/// The weighted average's settings for one stack, on top of the project's: each one left out is the project's.
#[derive(Debug, Default)]
struct AverageParams {
    radius: Option<f64>,
    smoothing: Option<f64>,
    power: Option<f64>,
}

impl AverageParams {
    /// The settings these parameters make on top of `base`.
    fn settings(&self, base: &AverageSettings) -> AverageSettings {
        AverageSettings {
            radius: self.radius.unwrap_or(base.radius),
            smoothing: self.smoothing.unwrap_or(base.smoothing),
            power: self.power.unwrap_or(base.power),
        }
    }

    fn given(&self) -> Option<&'static str> {
        [("radius", self.radius.is_some()), ("smoothing", self.smoothing.is_some()), ("power", self.power.is_some())]
            .into_iter()
            .find_map(|(name, given)| given.then_some(name))
    }

    fn check(&self) -> Result<(), Invalid> {
        for (field, value) in [("radius", self.radius), ("smoothing", self.smoothing)] {
            if let Some(v) = value
                && !(v.is_finite() && (0.0..=MAX_RADIUS).contains(&v))
            {
                return Err(Invalid::new(field, "must be from 0 to 64 pixels"));
            }
        }
        self.settings(&AverageSettings::default()).validate().map_err(|e| Invalid::new("power", e.to_string()))
    }
}

/// The pyramid method's settings for one stack, on top of the project's: each one left out is the project's.
#[derive(Debug, Default)]
struct PyramidOverrides {
    levels: Option<u32>,
    grit: Option<f64>,
    decisions: Option<Decisions>,
    range_limit: Option<f64>,
    tone: Option<Tone>,
    #[allow(clippy::option_option)] // Missing (the project's), `null` (off for this stack) or a limit.
    coarse_limit: Option<Option<u32>>,
}

impl PyramidOverrides {
    fn settings(&self, base: &PyramidSettings) -> PyramidSettings {
        PyramidSettings {
            levels: self.levels.unwrap_or(base.levels),
            grit: self.grit.unwrap_or(base.grit),
            decisions: self.decisions.unwrap_or(base.decisions),
            range_limit: self.range_limit.unwrap_or(base.range_limit),
            tone: self.tone.unwrap_or(base.tone),
            coarse_limit: self.coarse_limit.unwrap_or(base.coarse_limit),
        }
    }

    fn given(&self) -> Option<&'static str> {
        [
            ("levels", self.levels.is_some()),
            ("grit", self.grit.is_some()),
            ("decisions", self.decisions.is_some()),
            ("rangeLimit", self.range_limit.is_some()),
            ("tone", self.tone.is_some()),
            ("coarseLimit", self.coarse_limit.is_some()),
        ]
        .into_iter()
        .find_map(|(name, given)| given.then_some(name))
    }

    fn check(&self) -> Result<(), Invalid> {
        let settings = self.settings(&PyramidSettings::default());
        settings.validate().map_err(|e| match e {
            StackError::Setting { name, .. } => Invalid::new(
                match name {
                    "range_limit" => "rangeLimit",
                    "coarse_limit" => "coarseLimit",
                    other => other,
                },
                e.to_string(),
            ),
            other => Invalid::new("settings", other.to_string()),
        })
    }
}

/// The depth-map method's settings for one stack, on top of the project's: each one left out is the project's.
#[derive(Debug, Default)]
pub(super) struct DepthOverrides {
    pub(super) radius: Option<f64>,
    pub(super) smoothing: Option<f64>,
    pub(super) threshold: Option<ThresholdMode>,
    pub(super) level: Option<f64>,
    pub(super) percentile: Option<f64>,
}

impl DepthOverrides {
    pub(super) fn settings(&self, base: &DepthSettings) -> DepthSettings {
        DepthSettings {
            radius: self.radius.unwrap_or(base.radius),
            smoothing: self.smoothing.unwrap_or(base.smoothing),
            threshold: self.threshold.unwrap_or(base.threshold),
            level: self.level.unwrap_or(base.level),
            percentile: self.percentile.unwrap_or(base.percentile),
        }
    }

    /// The first threshold setting given, if any.
    fn given_threshold(&self) -> Option<&'static str> {
        [("threshold", self.threshold.is_some()), ("level", self.level.is_some()), ("percentile", self.percentile.is_some())]
            .into_iter()
            .find_map(|(name, given)| given.then_some(name))
    }

    pub(super) fn check(&self) -> Result<(), Invalid> {
        self.settings(&DepthSettings::default()).validate().map_err(|e| match e {
            StackError::Setting { name, .. } => Invalid::new(name, e.to_string()),
            other => Invalid::new("settings", other.to_string()),
        })
    }
}

/// The wavelet method's settings for one stack, on top of the project's: each one left out is the project's.
#[derive(Debug, Default)]
struct WaveletOverrides {
    levels: Option<u32>,
    wavelet: Option<Wavelet>,
    window: Option<u32>,
    consistency: Option<bool>,
    lowpass: Option<Lowpass>,
    grit: Option<f64>,
    noise_floor: Option<f64>,
    range_limit: Option<f64>,
    tone: Option<Tone>,
}

impl WaveletOverrides {
    fn settings(&self, base: &WaveletSettings) -> WaveletSettings {
        WaveletSettings {
            levels: self.levels.unwrap_or(base.levels),
            wavelet: self.wavelet.unwrap_or(base.wavelet),
            window: self.window.unwrap_or(base.window),
            consistency: self.consistency.unwrap_or(base.consistency),
            lowpass: self.lowpass.unwrap_or(base.lowpass),
            grit: self.grit.unwrap_or(base.grit),
            noise_floor: self.noise_floor.unwrap_or(base.noise_floor),
            range_limit: self.range_limit.unwrap_or(base.range_limit),
            tone: self.tone.unwrap_or(base.tone),
        }
    }

    fn check(&self) -> Result<(), Invalid> {
        self.settings(&WaveletSettings::default()).validate().map_err(|e| match e {
            StackError::Setting { name, .. } => Invalid::new(
                match name {
                    "range_limit" => "rangeLimit",
                    "noise_floor" => "noiseFloor",
                    other => other,
                },
                e.to_string(),
            ),
            other => Invalid::new("settings", other.to_string()),
        })
    }
}

/// A present value, even `null`: tells `"coarseLimit": null` (off for this stack) from a missing key (the project's).
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// A weighted average stacked into a new output.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StackParams {
    /// The output's name; "Weighted average" when left out.
    #[serde(default)]
    name: Option<String>,
    /// The radius sharpness is measured over, in pixels, from 0 to 64; the project's (`stack.get`) when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 64.0))]
    radius: Option<f64>,
    /// How smoothly the blend moves from one frame to the next, in pixels, from 0 to 64; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 64.0))]
    smoothing: Option<f64>,
    /// How strongly the sharpest frame wins, from 0.5 to 4; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.5, max = 4.0))]
    power: Option<f64>,
}

impl Params for StackParams {
    fn check(&self) -> Result<(), Invalid> {
        if let Some(name) = &self.name {
            check_name("name", name)?;
        }
        AverageParams { radius: self.radius, smoothing: self.smoothing, power: self.power }.check()
    }
}

/// A pyramid stacked into a new output.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PyramidParams {
    /// The output's name; "Pyramid" when left out.
    #[serde(default)]
    name: Option<String>,
    /// The number of pyramid levels, 1 to 10, or 0 to choose from the canvas's size; the project's (`stack.get`) when
    /// left out.
    #[serde(default)]
    #[schemars(range(max = 10))]
    levels: Option<u32>,
    /// Grit suppression at the finest level, 0 (off) or from 0.25 to 1; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0))]
    grit: Option<f64>,
    /// Whether choices are made on luminance or on each channel; the project's when left out.
    #[serde(default)]
    decisions: Option<Decisions>,
    /// How strictly each pixel is held within the frames' range there, from 0 to 1; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0))]
    range_limit: Option<f64>,
    /// How the result is brought into [0, 1]: compress, clip or keep; the project's when left out.
    #[serde(default)]
    tone: Option<Tone>,
    /// The coarse limit in frames, 0 to 1000, or `null` for off; the project's when left out.
    #[serde(default, deserialize_with = "present")]
    #[schemars(range(max = 1000))]
    #[allow(clippy::option_option)] // Missing (the project's), `null` (off for this stack) or a limit.
    coarse_limit: Option<Option<u32>>,
}

impl PyramidParams {
    fn overrides(&self) -> PyramidOverrides {
        PyramidOverrides {
            levels: self.levels,
            grit: self.grit,
            decisions: self.decisions,
            range_limit: self.range_limit,
            tone: self.tone,
            coarse_limit: self.coarse_limit,
        }
    }
}

impl Params for PyramidParams {
    fn check(&self) -> Result<(), Invalid> {
        if let Some(name) = &self.name {
            check_name("name", name)?;
        }
        self.overrides().check()
    }
}

/// A depth map stacked into a new output.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DepthParams {
    /// The output's name; "Depth map" when left out.
    #[serde(default)]
    name: Option<String>,
    /// The estimation radius, in pixels, from 0 to 64; the project's (`stack.get`) when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 64.0))]
    radius: Option<f64>,
    /// The depth map's smoothing radius, in pixels, from 0 to 256; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 256.0))]
    smoothing: Option<f64>,
    /// How the contrast threshold is chosen: auto, level or percentile; the project's when left out.
    #[serde(default)]
    threshold: Option<ThresholdMode>,
    /// The threshold's absolute level, from 0, for `"threshold": "level"`; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0))]
    level: Option<f64>,
    /// The share of the pixels to fill at least, in percent from 0 to 100, for `"threshold": "percentile"`; the
    /// project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 100.0))]
    percentile: Option<f64>,
}

impl DepthParams {
    fn overrides(&self) -> DepthOverrides {
        DepthOverrides { radius: self.radius, smoothing: self.smoothing, threshold: self.threshold, level: self.level, percentile: self.percentile }
    }
}

impl Params for DepthParams {
    fn check(&self) -> Result<(), Invalid> {
        if let Some(name) = &self.name {
            check_name("name", name)?;
        }
        self.overrides().check()
    }
}

/// A stack by the wavelet method into a new output.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct WaveletParams {
    /// The output's name; "Wavelet" when left out.
    #[serde(default)]
    name: Option<String>,
    /// The number of levels, 1 to 10, or 0 to choose from the canvas's size; the project's (`stack.get`) when left
    /// out.
    #[serde(default)]
    #[schemars(range(max = 10))]
    levels: Option<u32>,
    /// The filter bank: `bior22` (symmetric) or `db2`; the project's when left out.
    #[serde(default)]
    wavelet: Option<Wavelet>,
    /// The side of the window activity is measured over, 3 or 5 samples; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 3, max = 5))]
    window: Option<u32>,
    /// Whether a majority filter replaces isolated choices at each level; the project's when left out.
    #[serde(default)]
    consistency: Option<bool>,
    /// How the coarsest low-pass is made: focus, average or select; the project's when left out.
    #[serde(default)]
    lowpass: Option<Lowpass>,
    /// Grit suppression at the finest level, 0 (off) or from 0.25 to 1; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0))]
    grit: Option<f64>,
    /// The frames' noise in percent of white, from 0 (off) to 2, below which the finest level blends frames evenly;
    /// the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 2.0))]
    noise_floor: Option<f64>,
    /// How strictly each pixel is held within the frames' range there, from 0 to 1; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0))]
    range_limit: Option<f64>,
    /// How the result is brought into [0, 1]: compress, clip or keep; the project's when left out.
    #[serde(default)]
    tone: Option<Tone>,
}

impl WaveletParams {
    fn overrides(&self) -> WaveletOverrides {
        WaveletOverrides {
            levels: self.levels,
            wavelet: self.wavelet,
            window: self.window,
            consistency: self.consistency,
            lowpass: self.lowpass,
            grit: self.grit,
            noise_floor: self.noise_floor,
            range_limit: self.range_limit,
            tone: self.tone,
        }
    }
}

impl Params for WaveletParams {
    fn check(&self) -> Result<(), Invalid> {
        if let Some(name) = &self.name {
            check_name("name", name)?;
        }
        self.overrides().check()
    }
}

/// A stacking method, by its name in outputs and commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum MethodName {
    /// The weighted average of `stack.average`.
    #[default]
    Average,
    /// The pyramid method of `stack.pyramid`.
    Pyramid,
    /// The depth-map method of `stack.depthMap`.
    #[serde(rename = "depth-map")]
    DepthMap,
    /// The wavelet method of `stack.wavelet`.
    Wavelet,
}

/// A stacking method and its settings for one stack, on top of the project's: what `stack.preview` takes, and each
/// stage of `stack.slabbed`.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct MethodParams {
    /// The method, "average", "pyramid", "depth-map" or "wavelet"; the settings below are that method's. Left out, the command's
    /// own: "average" for `stack.preview`, "pyramid" for the slabs of `stack.slabbed` and for its final
    /// stack.
    #[serde(default)]
    method: Option<MethodName>,
    /// The weighted average's or the depth-map method's radius, in pixels of the full-size frames, from 0 to 64; the
    /// project's (`stack.get`) when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 64.0))]
    radius: Option<f64>,
    /// The weighted average's smoothing, in pixels of the full-size frames, from 0 to 64, or the depth-map method's,
    /// from 0 to 256; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 256.0))]
    smoothing: Option<f64>,
    /// The weighted average's power, from 0.5 to 4; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.5, max = 4.0))]
    power: Option<f64>,
    /// The pyramid's or the wavelet method's levels at full size, 0 to 10 (0 chooses); the project's when left out.
    #[serde(default)]
    #[schemars(range(max = 10))]
    levels: Option<u32>,
    /// The pyramid's or the wavelet method's grit suppression, 0 or from 0.25 to 1; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0))]
    grit: Option<f64>,
    /// The pyramid's decisions, luminance or channels; the project's when left out.
    #[serde(default)]
    decisions: Option<Decisions>,
    /// The pyramid's or the wavelet method's range limit, from 0 to 1; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0))]
    range_limit: Option<f64>,
    /// The pyramid's or the wavelet method's tone compression: compress, clip or keep; the project's when left out.
    #[serde(default)]
    tone: Option<Tone>,
    /// The pyramid's coarse limit in frames, or `null` for off; the project's when left out.
    #[serde(default, deserialize_with = "present")]
    #[schemars(range(max = 1000))]
    #[allow(clippy::option_option)] // Missing (the project's), `null` (off for this stack) or a limit.
    coarse_limit: Option<Option<u32>>,
    /// How the depth-map method's contrast threshold is chosen: auto, level or percentile; the project's when left out.
    #[serde(default)]
    threshold: Option<ThresholdMode>,
    /// The depth-map method's threshold level, from 0; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0))]
    level: Option<f64>,
    /// The depth-map method's threshold percentile, from 0 to 100; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 100.0))]
    percentile: Option<f64>,
    /// The wavelet method's filter bank: `bior22` or `db2`; the project's when left out.
    #[serde(default)]
    wavelet: Option<Wavelet>,
    /// The wavelet method's activity window, 3 or 5 samples; the project's when left out.
    #[serde(default)]
    #[schemars(range(min = 3, max = 5))]
    window: Option<u32>,
    /// Whether the wavelet method's consistency filter is on; the project's when left out.
    #[serde(default)]
    consistency: Option<bool>,
    /// How the wavelet method makes the coarsest low-pass: focus, average or select; the project's when left out.
    #[serde(default)]
    lowpass: Option<Lowpass>,
    /// The wavelet method's noise floor, in percent of white at full size, from 0 (off) to 2; the project's when left
    /// out.
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 2.0))]
    noise_floor: Option<f64>,
    /// For `stack.preview` alone: also write the preview as a linear 32-bit float TIFF in the project's `previews/`
    /// folder and return its `path`. Off by default: the engine keeps the preview in memory for its viewer.
    #[serde(default)]
    pub(super) keep_file: bool,
}

impl MethodParams {
    fn average(&self) -> AverageParams {
        AverageParams { radius: self.radius, smoothing: self.smoothing, power: self.power }
    }

    fn pyramid(&self) -> PyramidOverrides {
        PyramidOverrides {
            levels: self.levels,
            grit: self.grit,
            decisions: self.decisions,
            range_limit: self.range_limit,
            tone: self.tone,
            coarse_limit: self.coarse_limit,
        }
    }

    fn depth(&self) -> DepthOverrides {
        DepthOverrides { radius: self.radius, smoothing: self.smoothing, threshold: self.threshold, level: self.level, percentile: self.percentile }
    }

    fn wavelet(&self) -> WaveletOverrides {
        WaveletOverrides {
            levels: self.levels,
            wavelet: self.wavelet,
            window: self.window,
            consistency: self.consistency,
            lowpass: self.lowpass,
            grit: self.grit,
            noise_floor: self.noise_floor,
            range_limit: self.range_limit,
            tone: self.tone,
        }
    }

    /// The first setting given that only the wavelet method has, if any.
    fn wavelet_only(&self) -> Option<&'static str> {
        [
            ("wavelet", self.wavelet.is_some()),
            ("window", self.window.is_some()),
            ("consistency", self.consistency.is_some()),
            ("lowpass", self.lowpass.is_some()),
            ("noiseFloor", self.noise_floor.is_some()),
        ]
        .into_iter()
        .find_map(|(name, given)| given.then_some(name))
    }

    /// The first setting given that only the pyramid method has, if any.
    fn pyramid_only(&self) -> Option<&'static str> {
        [("decisions", self.decisions.is_some()), ("coarseLimit", self.coarse_limit.is_some())]
            .into_iter()
            .find_map(|(name, given)| given.then_some(name))
    }

    /// The method these parameters name, or `default`, with their settings on top of the project's `settings`.
    pub(super) fn chosen(&self, default: MethodName, settings: &StackSettings) -> Chosen {
        match self.method.unwrap_or(default) {
            MethodName::Average => Chosen::Average(self.average().settings(&settings.average)),
            MethodName::Pyramid => Chosen::Pyramid(self.pyramid().settings(&settings.pyramid)),
            MethodName::DepthMap => Chosen::DepthMap(self.depth().settings(&settings.depth_map)),
            MethodName::Wavelet => Chosen::Wavelet(self.wavelet().settings(&settings.wavelet)),
        }
    }

    /// Checks the parameters for the method they name, or `default`: settings of another method are errors.
    pub(super) fn check_for(&self, default: MethodName) -> Result<(), Invalid> {
        let threshold = self.depth().given_threshold();
        let wavelet_only = self.wavelet_only();
        match self.method.unwrap_or(default) {
            MethodName::Average => {
                if let Some(name) = self.pyramid().given() {
                    return Err(Invalid::new(name, "is a setting of the pyramid method: pass `\"method\": \"pyramid\"`"));
                }
                if let Some(name) = threshold {
                    return Err(Invalid::new(name, "is a setting of the depth-map method: pass `\"method\": \"depth-map\"`"));
                }
                if let Some(name) = wavelet_only {
                    return Err(Invalid::new(name, "is a setting of the wavelet method: pass `\"method\": \"wavelet\"`"));
                }
                self.average().check()
            }
            MethodName::Pyramid => {
                if let Some(name) = self.average().given().or(threshold).or(wavelet_only) {
                    return Err(Invalid::new(name, "is a setting of another method, not of the pyramid method"));
                }
                self.pyramid().check()
            }
            MethodName::DepthMap => {
                if let Some(name) = self.pyramid().given().or(self.power.map(|_| "power")).or(wavelet_only) {
                    return Err(Invalid::new(name, "is a setting of another method, not of the depth-map method"));
                }
                self.depth().check()
            }
            MethodName::Wavelet => {
                if let Some(name) = self.average().given().or(threshold).or(self.pyramid_only()) {
                    return Err(Invalid::new(name, "is a setting of another method, not of the wavelet method"));
                }
                self.wavelet().check()
            }
        }
    }
}

impl Params for MethodParams {
    fn check(&self) -> Result<(), Invalid> {
        self.check_for(MethodName::Average)
    }
}

/// A method and its settings for one stack.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Chosen {
    Average(AverageSettings),
    Pyramid(PyramidSettings),
    DepthMap(DepthSettings),
    Wavelet(WaveletSettings),
}

/// The settings a stack was made with, as its result reports them.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(untagged)]
pub(super) enum UsedSettings {
    Average(AverageSettings),
    Pyramid(PyramidSettings),
    DepthMap(DepthSettings),
    Wavelet(WaveletSettings),
}

impl Chosen {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Chosen::Average(_) => AVERAGE,
            Chosen::Pyramid(_) => PYRAMID,
            Chosen::DepthMap(_) => DEPTH_MAP,
            Chosen::Wavelet(_) => WAVELET,
        }
    }

    /// The method's name as outputs are named by default.
    pub(super) fn title(&self) -> &'static str {
        match self {
            Chosen::Average(_) => "Weighted average",
            Chosen::Pyramid(_) => "Pyramid",
            Chosen::DepthMap(_) => "Depth map",
            Chosen::Wavelet(_) => "Wavelet",
        }
    }

    /// How many times the method reads every frame.
    pub(super) fn passes(&self) -> usize {
        if matches!(self, Chosen::DepthMap(_) | Chosen::Wavelet(_)) { 2 } else { 1 }
    }

    pub(super) fn validate(&self) -> Result<(), StackError> {
        match self {
            Chosen::Average(s) => s.validate(),
            Chosen::Pyramid(s) => s.validate(),
            Chosen::DepthMap(s) => s.validate(),
            Chosen::Wavelet(s) => s.validate(),
        }
    }

    /// The settings for frames reduced to a quarter of their size.
    fn reduced(&self) -> Chosen {
        let factor = PREVIEW_FACTOR as f64;
        match self {
            Chosen::Average(s) => Chosen::Average(s.reduced(factor)),
            Chosen::Pyramid(s) => Chosen::Pyramid(s.reduced(factor)),
            Chosen::DepthMap(s) => Chosen::DepthMap(s.reduced(factor)),
            Chosen::Wavelet(s) => Chosen::Wavelet(s.reduced(factor)),
        }
    }

    pub(super) fn used(&self) -> UsedSettings {
        match self {
            Chosen::Average(s) => UsedSettings::Average(s.clone()),
            Chosen::Pyramid(s) => UsedSettings::Pyramid(s.clone()),
            Chosen::DepthMap(s) => UsedSettings::DepthMap(s.clone()),
            Chosen::Wavelet(s) => UsedSettings::Wavelet(s.clone()),
        }
    }

    /// How the stack is brought into range: the weighted average's and the depth map's blends never leave their
    /// frames' range.
    pub(super) fn tone(&self) -> Tone {
        match self {
            Chosen::Average(_) | Chosen::DepthMap(_) => Tone::Keep,
            Chosen::Pyramid(s) => s.tone,
            Chosen::Wavelet(s) => s.tone,
        }
    }

    /// The tone compression a stack is stored with ([`store`]): the pyramid's or the wavelet method's, `None` for the
    /// other methods.
    pub(super) fn ranged(&self) -> Option<Tone> {
        match self {
            Chosen::Pyramid(s) => Some(s.tone),
            Chosen::Wavelet(s) => Some(s.tone),
            Chosen::Average(_) | Chosen::DepthMap(_) => None,
        }
    }

    /// The pyramid's or the wavelet method's levels on a `width` x `height` canvas.
    pub(super) fn levels(&self, width: usize, height: usize) -> Option<usize> {
        match self {
            Chosen::Average(_) | Chosen::DepthMap(_) => None,
            Chosen::Pyramid(s) => Some(s.levels_for(width, height)),
            Chosen::Wavelet(s) => Some(s.levels_for(width, height)),
        }
    }

    /// The names of a stacking job's stages: one pass over the frames and the end, or two passes and the end.
    fn stages(&self) -> &'static [(Stage, f32)] {
        match self {
            Chosen::DepthMap(_) => &[(Stage::MeasuringFocus, 0.45), (Stage::Compositing, 0.5), (Stage::Finishing, 0.05)],
            Chosen::Wavelet(_) => &[(Stage::ChoosingDetail, 0.45), (Stage::Compositing, 0.5), (Stage::Finishing, 0.05)],
            Chosen::Average(_) | Chosen::Pyramid(_) => &[(Stage::StackingFrames, 0.95), (Stage::Finishing, 0.05)],
        }
    }

    /// The parameters an output records.
    pub(super) fn parameters(&self, framing: Framing, width: usize, height: usize) -> serde_json::Value {
        match self {
            Chosen::Average(s) => serde_json::json!({ "radius": s.radius, "smoothing": s.smoothing, "power": s.power, "framing": framing }),
            Chosen::Pyramid(s) => serde_json::json!({
                "levels": s.levels_for(width, height),
                "grit": s.grit,
                "decisions": s.decisions,
                "rangeLimit": s.range_limit,
                "tone": s.tone,
                "coarseLimit": s.coarse_limit,
                "framing": framing,
            }),
            Chosen::DepthMap(s) => serde_json::json!({
                "radius": s.radius,
                "smoothing": s.smoothing,
                "threshold": s.threshold,
                "level": s.level,
                "percentile": s.percentile,
                "framing": framing,
            }),
            Chosen::Wavelet(s) => serde_json::json!({
                "levels": s.levels_for(width, height),
                "wavelet": s.wavelet,
                "window": s.window,
                "consistency": s.consistency,
                "lowpass": s.lowpass,
                "grit": s.grit,
                "noiseFloor": s.noise_floor,
                "rangeLimit": s.range_limit,
                "tone": s.tone,
                "framing": framing,
            }),
        }
    }
}

/// A frame warped onto the canvas a rectangle at a time, as the stacker reads it, with its coverage, which ramps up over
/// `feather` of the frame's pixels inside its edge.
struct Warped<'a> {
    frame: &'a Image<f32>,
    transform: Affine,
    canvas: Canvas,
    feather: f64,
}

impl FrameSource for Warped<'_> {
    fn width(&self) -> usize {
        self.canvas.width
    }

    fn height(&self) -> usize {
        self.canvas.height
    }

    fn channels(&self) -> usize {
        self.frame.channels()
    }

    fn read(&self, rect: Rect) -> Result<Patch, StackError> {
        let covered = warp_to_canvas(self.frame, &self.transform, &self.canvas, rect, self.feather).map_err(|e| match e {
            AlignError::Image(e) => StackError::Image(e),
            AlignError::Op(e) => StackError::Op(e),
            // A rectangle outside the canvas is the only other way the warp fails.
            _ => StackError::Region {
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: rect.height,
                frame_width: self.canvas.width,
                frame_height: self.canvas.height,
            },
        })?;
        Ok(Patch { image: covered.image, coverage: Some(covered.coverage) })
    }
}

/// A size in pixels, rounded, at least 1.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A canvas's side times a scale below 1.
fn to_size(v: f64) -> usize {
    if v.is_finite() { v.round().max(1.0) as usize } else { 1 }
}

/// The geometry of a frame reduced to `small` x `of` its `full` size: the canvas at the reduced frame's scale (with
/// the extents lined up, as in a resize) and the transform from the master's full-size pixels to the reduced frame's,
/// so that [`warp_to_canvas`] warps the reduced frame onto the reduced canvas as it would the frame onto the canvas.
fn reduced_geometry(canvas: &Canvas, transform: &Affine, full: (usize, usize), small: (usize, usize)) -> (Canvas, Affine, f64) {
    let (tx, ty) = (small.0 as f64 / full.0.max(1) as f64, small.1 as f64 / full.1.max(1) as f64);
    let scale = f64::midpoint(tx, ty);
    let (width, height) = (to_size(canvas.width as f64 * scale), to_size(canvas.height as f64 * scale));
    let (sx, sy) = (canvas.width as f64 / width as f64, canvas.height as f64 / height as f64);
    let to_canvas = Affine { m: [[sx, 0.0, 0.5 * sx - 0.5], [0.0, sy, 0.5 * sy - 0.5]] };
    let to_small = Affine { m: [[tx, 0.0, 0.5 * tx - 0.5], [0.0, ty, 0.5 * ty - 0.5]] };
    let reduced = Canvas { width, height, to_master: to_canvas.then(&canvas.to_master) };
    (reduced, transform.then(&to_small), DEFAULT_FEATHER * scale)
}

/// A frame to stack: its index in the plan's frames, and its alignment.
pub(super) struct ToStack {
    pub(super) index: usize,
    pub(super) id: FrameId,
    pub(super) transform: Affine,
    pub(super) gain: f32,
    /// Its white balance's gains, red, green and blue.
    pub(super) white_balance: [f32; 3],
}

/// What a stacking job reads, taken from the project when it starts.
pub(super) struct StackPlan {
    command: &'static str,
    pub(super) reader: Plan,
    /// The frames to stack, in the order they are stacked.
    pub(super) frames: Vec<ToStack>,
    /// Enabled frames left out: their alignment was rejected.
    pub(super) skipped: Vec<FrameId>,
    /// Why the alignment no longer fits the project, when it doesn't (`crate::project::stale_alignment`).
    pub(super) stale: Vec<Stale>,
    pub(super) canvas: Canvas,
    pub(super) framing: Framing,
    /// The frames' size, which the transforms are in.
    pub(super) size: (usize, usize),
    pub(super) settings: Chosen,
    pub(super) cache: CacheDir,
    /// Which device stacks, resolved on the worker when the stack starts (`crate::compute`).
    pub(super) compute: Compute,
    /// How the stack keeps its working data: the memory budget and the tile folder (`compute.set`).
    pub(super) tiling: Tiling,
    /// The frames' quarter-size copies kept between jobs, shared with the session, and each frame's key there, in
    /// the order of `frames`.
    reduced: SharedReduced,
    reduced_keys: Vec<String>,
    /// The quarter-size focus statistics kept between jobs, shared with the session.
    focus: SharedFocus,
}

/// The frames' quarter-size copies, developed, inpainted and reduced as the previews read them (`stack.preview`,
/// `stack.threshold`, and the depth maps of `adjust` and `retouch.mapFocus`), kept in the session between jobs so that
/// a preview after a change of a setting reads no file (roadmap 3.1). Keyed by what a copy is made from: the frame's
/// file, its development and the defect mask (`Plan::frame_key`), and the demosaic. Workers take the lock, only for a
/// lookup or an insertion; the engine's thread never does, and drops the whole with the project. They take at most
/// half the stacks' memory budget (`compute.set`); beyond it, the copies of frames the job doesn't stack go first, and
/// a copy that still doesn't fit isn't kept.
#[derive(Debug, Default)]
pub(crate) struct ReducedFrames {
    copies: std::collections::HashMap<String, Arc<Image<f32>>>,
    bytes: usize,
}

/// [`ReducedFrames`] as the session and its jobs share them.
#[derive(Clone, Debug, Default)]
pub(crate) struct SharedReduced(Arc<std::sync::Mutex<ReducedFrames>>);

impl SharedReduced {
    fn lock(&self) -> std::sync::MutexGuard<'_, ReducedFrames> {
        // A copy is inserted whole or not at all, so a poisoned lock holds nothing half done.
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The copy kept under `key`.
    pub(crate) fn get(&self, key: &str) -> Option<Arc<Image<f32>>> {
        self.lock().copies.get(key).cloned()
    }

    /// Keeps `copy` under `key` if it fits in `budget` bytes, dropping first the copies whose keys aren't in `wanted`.
    pub(crate) fn keep(&self, key: String, copy: Arc<Image<f32>>, wanted: &[String], budget: usize) {
        let bytes = |c: &Arc<Image<f32>>| size_of_val(c.as_raw());
        let size = bytes(&copy);
        let mut memo = self.lock();
        if let Some(old) = memo.copies.remove(&key) {
            memo.bytes = memo.bytes.saturating_sub(bytes(&old));
        }
        if memo.bytes.saturating_add(size) > budget {
            memo.copies.retain(|k, _| wanted.contains(k));
            memo.bytes = memo.copies.values().map(bytes).sum();
        }
        if memo.bytes.saturating_add(size) <= budget {
            memo.copies.insert(key, copy);
            memo.bytes = memo.bytes.saturating_add(size);
        }
    }

    /// The keys of the copies kept, sorted, and their bytes.
    #[cfg(test)]
    fn kept(&self) -> (Vec<String>, usize) {
        let memo = self.lock();
        let mut keys: Vec<String> = memo.copies.keys().cloned().collect();
        keys.sort();
        (keys, memo.bytes)
    }
}

/// The depth-map method's focus statistics of frames at a quarter of their size, as the previews measure them
/// (`stack.threshold`, `stack.preview` with the depth map, and the depth maps of `adjust` and `retouch.mapFocus`),
/// kept in the session between jobs so that a new threshold, or the same frames' depth for another command, measures
/// no frame again (roadmap 3.3). Keyed by what they are measured from ([`StackPlan::focus_key`]); the
/// [`SharedFocus::KEPT`] measured last are kept (12 to 16 bytes a pixel of the quarter-size canvas: 20 MB for 20 MP
/// frames), and dropped with the project. Workers take the lock, only for a lookup or an insertion.
#[derive(Clone, Debug, Default)]
pub(crate) struct SharedFocus(Arc<std::sync::Mutex<KeptFocus>>);

/// The focus statistics kept, each with its key and, once composited, the colors of the depth map they make (sRGB
/// 8-bit, `stack.threshold`'s picture), most recently used first.
type KeptFocus = Vec<(String, Arc<FocusStats>, Option<Arc<Image<u8>>>)>;

impl SharedFocus {
    /// How many measurements are kept: the project's framing and an output's, for one stack or two.
    const KEPT: usize = 4;

    fn lock(&self) -> std::sync::MutexGuard<'_, KeptFocus> {
        // An entry is inserted whole or not at all, so a poisoned lock holds nothing half done.
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The statistics kept under `key`, which become the most recently used.
    fn get(&self, key: &str) -> Option<Arc<FocusStats>> {
        let mut kept = self.lock();
        let i = kept.iter().position(|(k, ..)| k == key)?;
        let entry = kept.remove(i);
        let stats = Arc::clone(&entry.1);
        kept.insert(0, entry);
        Some(stats)
    }

    /// Keeps `stats` under `key`, dropping the least recently used beyond [`SharedFocus::KEPT`].
    fn keep(&self, key: String, stats: Arc<FocusStats>) {
        let mut kept = self.lock();
        kept.retain(|(k, ..)| *k != key);
        kept.insert(0, (key, stats, None));
        kept.truncate(SharedFocus::KEPT);
    }

    /// The colors kept with the statistics under `key`.
    fn colors(&self, key: &str) -> Option<Arc<Image<u8>>> {
        self.lock().iter().find(|(k, ..)| k == key).and_then(|(.., colors)| colors.clone())
    }

    /// Keeps `colors` with the statistics under `key`, when they are still kept.
    fn keep_colors(&self, key: &str, colors: Arc<Image<u8>>) {
        if let Some(entry) = self.lock().iter_mut().find(|(k, ..)| k == key) {
            entry.2 = Some(colors);
        }
    }

    /// The keys kept, most recently used first.
    #[cfg(test)]
    fn keys(&self) -> Vec<String> {
        self.lock().iter().map(|(k, ..)| k.clone()).collect()
    }
}

/// The gain as the frames' samples take it.
#[allow(clippy::cast_possible_truncation)] // A gain near 1.
fn gain(g: f64) -> f32 {
    if g.is_finite() && g > 0.0 { g as f32 } else { 1.0 }
}

impl StackPlan {
    pub(super) fn new(session: &Session, command: &'static str, settings: Chosen, quality: Quality) -> Result<StackPlan, CommandError> {
        let framing = align_settings(session.project()?)?.framing;
        StackPlan::build(session, command, settings, quality, None, framing)
    }

    /// The plan for `frames` (an output's, enabled or not) on the canvas `framing` gives, rather than the enabled
    /// frames and the framing the settings choose.
    pub(crate) fn of_frames(
        session: &Session,
        command: &'static str,
        settings: Chosen,
        quality: Quality,
        frames: &[FrameId],
        framing: Framing,
    ) -> Result<StackPlan, CommandError> {
        StackPlan::build(session, command, settings, quality, Some(frames), framing)
    }

    fn build(
        session: &Session,
        command: &'static str,
        settings: Chosen,
        quality: Quality,
        frames: Option<&[FrameId]>,
        framing: Framing,
    ) -> Result<StackPlan, CommandError> {
        let project = session.project()?;
        settings.validate()?;
        let Some(stored) = stored_alignment(project)? else {
            return Err(session.unavailable(
                "the stack isn't aligned: align it first with `align.run`, which only checks the frames and uses them as shot when alignment is turned off (`align.set` with `enabled: false`)",
            ));
        };
        let canvas = stored.canvas(framing)?;
        // Frames added or enabled since are refused below; the rest is for the result to say.
        let stale: Vec<Stale> = stale_alignment(project, &stored)?.into_iter().filter(|s| *s != Stale::Frames).collect();
        let reader = match frames {
            Some(ids) => Plan::with_frames(session, command, ids)?,
            None => Plan::new(session, command, 1)?,
        }
        .with_quality(quality);
        let enabled = reader.ids();
        let missing: Vec<String> = enabled.iter().filter(|id| !stored.frames.iter().any(|f| f.frame == **id)).map(ToString::to_string).collect();
        if !missing.is_empty() {
            return Err(session.unavailable(format!(
                "{} {} added or enabled since the stack was aligned: align it again with `align.run`",
                missing.join(", "),
                if missing.len() == 1 { "was" } else { "were" }
            )));
        }
        // The run's processing order, then any frame of the run it doesn't list.
        let mut order: Vec<FrameId> = stored.report.order.iter().copied().filter(|id| enabled.contains(id)).collect();
        let unlisted: Vec<FrameId> = enabled.iter().copied().filter(|id| !order.contains(id)).collect();
        order.extend(unlisted);
        let (mut frames, mut skipped) = (Vec::new(), Vec::new());
        for id in order {
            let (Some(index), Some(f)) = (enabled.iter().position(|&e| e == id), stored.frames.iter().find(|f| f.frame == id)) else { continue };
            if f.report.as_ref().is_some_and(|r| r.status == Status::Rejected) {
                skipped.push(id);
            } else {
                frames.push(ToStack {
                    index,
                    id,
                    transform: f.alignment.transform,
                    gain: gain(f.alignment.brightness_gain),
                    white_balance: crate::project::white_balance(&f.alignment),
                });
            }
        }
        if frames.is_empty() {
            return Err(session.unavailable("every enabled frame's alignment was rejected, so there is nothing to stack: see `align.info`"));
        }
        // Taken now, before the job reads a frame and may resolve the development, so that every job keys a frame alike.
        let reduced_keys = frames
            .iter()
            .map(|f| Ok(format!("{} demosaic {quality:?} reduced {PREVIEW_FACTOR}", reader.frame_key(f.index)?)))
            .collect::<Result<Vec<_>, CommandError>>()?;
        Ok(StackPlan {
            command,
            reader,
            frames,
            skipped,
            stale,
            canvas,
            framing,
            size: (stored.report.width, stored.report.height),
            settings,
            cache: session.cache_dir()?,
            compute: session.compute(),
            tiling: session.tiling(),
            reduced: session.reduced.clone(),
            reduced_keys,
            focus: session.reduced_focus.clone(),
        })
    }

    pub(super) fn internal(&self) -> CommandError {
        CommandError::Internal { command: self.command.to_owned() }
    }

    /// Reads the `k`-th frame to stack, developed and inpainted, and checks its size against the alignment's.
    fn read(&mut self, k: usize) -> Result<Image<f32>, CommandError> {
        let Some(f) = self.frames.get(k) else { return Err(self.internal()) };
        let (index, id) = (f.index, f.id);
        let image = self.reader.read(index)?;
        if (image.width(), image.height()) != self.size {
            return Err(CommandError::Unavailable {
                command: self.command.to_owned(),
                reason: format!(
                    "{id} is {}x{} pixels, but the stack was aligned with frames of {}x{}: align it again with `align.run`",
                    image.width(),
                    image.height(),
                    self.size.0,
                    self.size.1
                ),
            });
        }
        Ok(image)
    }

    /// The `k`-th frame to stack, read at full size and warped onto `rect` of the canvas as the full stack warps it,
    /// its brightness and white balance matched, black where it doesn't cover the canvas; and its id.
    pub(super) fn crop(&mut self, k: usize, rect: Rect) -> Result<(FrameId, Image<f32>), CommandError> {
        let image = self.read(k)?;
        let Some(f) = self.frames.get(k) else { return Err(self.internal()) };
        let mut crop = warp_to_canvas(&image, &f.transform, &self.canvas, rect, DEFAULT_FEATHER)?.image;
        drop(image);
        let gained = florastack_stack::Gained { frame: (), gain: f.gain, white_balance: f.white_balance };
        let c = crop.channels().max(1);
        let colors = c.min(3);
        for row in crop.rows_mut() {
            for pixel in row.chunks_exact_mut(c) {
                for (i, v) in pixel.iter_mut().take(colors).enumerate() {
                    *v *= gained.factor(i, c);
                }
            }
        }
        Ok((f.id, crop))
    }

    /// Reads the `k`-th frame to stack, at full size or, `reduced`, at a quarter of it, with what puts it on the
    /// canvas: its alignment, gain and coverage's feather.
    pub(super) fn load(&mut self, k: usize, reduced: bool) -> Result<Loaded, CommandError> {
        if reduced {
            let small = self.reduced_frame(k)?;
            let Some(frame) = self.frames.get(k) else { return Err(self.internal()) };
            let (w, h) = self.size;
            let (canvas, transform, feather) = reduced_geometry(&self.canvas, &frame.transform, (w, h), (small.width(), small.height()));
            Ok(Loaded::Warp { image: small, transform, canvas, feather, gain: frame.gain, white_balance: frame.white_balance })
        } else {
            let image = self.read(k)?;
            let Some(frame) = self.frames.get(k) else { return Err(self.internal()) };
            Ok(Loaded::Warp {
                image: Arc::new(image),
                transform: frame.transform,
                canvas: self.canvas,
                feather: DEFAULT_FEATHER,
                gain: frame.gain,
                white_balance: frame.white_balance,
            })
        }
    }

    /// The `k`-th frame to stack at a quarter of its size, from the session's [`ReducedFrames`] when they hold it, or
    /// read, reduced (florastack-align's `thumbnail`) and handed to them.
    fn reduced_frame(&mut self, k: usize) -> Result<Arc<Image<f32>>, CommandError> {
        let key = self.reduced_keys.get(k).ok_or_else(|| self.internal())?.clone();
        if let Some(small) = self.reduced.get(&key) {
            return Ok(small);
        }
        let image = self.read(k)?;
        let (w, h) = self.size;
        let small = Arc::new(thumbnail(&image, w.max(h).div_ceil(PREVIEW_FACTOR))?);
        drop(image);
        self.reduced.keep(key, Arc::clone(&small), &self.reduced_keys, self.tiling.budget / 2);
        Ok(small)
    }

    /// Stacks every frame with the plan's method, at full size or, `reduced`, at a quarter of it, each frame read,
    /// folded in and dropped: stage 0 reads the frames for a one-pass method, stages 0 and 1 read them twice for the
    /// depth-map method, and the last stage is the end. The stack and, for the depth-map method, its depth map.
    pub(super) fn stack_any(&mut self, ctx: &JobContext, reduced: bool) -> Result<(Stacked, Option<DepthMap>), CommandError> {
        let settings = if reduced { self.settings.reduced() } else { self.settings.clone() };
        // A preview is smaller: counted at half the sides, which is more than it takes.
        let scale = |(w, h): (usize, usize)| if reduced { (w.div_ceil(2), h.div_ceil(2)) } else { (w, h) };
        let needed = crate::compute::stack_memory(scale(self.size), scale((self.canvas.width, self.canvas.height)), self.tiling.budget);
        // The wavelet method's transforms take about twice the other methods' memory: 3.7 GB against the pyramid's
        // 1.8 GB on 20 MP frames.
        let needed = if matches!(self.settings, Chosen::Wavelet(_)) { needed.saturating_mul(2) } else { needed };
        crate::compute::check_memory(self.command, needed)?;
        self.reader.load_mask()?;
        let n = self.frames.len();
        let mut units = Units::new(n);
        // A preview's depth map starts from the session's focus statistics, or measures and keeps them.
        let focus = match (&self.settings, reduced) {
            (Chosen::DepthMap(depth), true) => {
                ctx.stage(0);
                let depth = depth.clone();
                Some(self.reduced_focus(&depth, ctx, &mut units)?.0)
            }
            _ => None,
        };
        let (compute, tiling) = (self.compute, self.tiling.clone());
        let colors_key = match (&self.settings, &focus) {
            (Chosen::DepthMap(depth), Some(_)) => Some(self.focus_key(depth)?),
            _ => None,
        };
        let mut feed = Warping { plan: self, range: 0..n, reduced };
        let stacked = stack_feed(&mut feed, &settings, focus, &tiling, &compute, ctx, ctx, &mut units, |stage, units| {
            ctx.stage(stage);
            *units = Units::new(n);
        })?;
        // A depth-map preview is the threshold's picture's colors too, at the preview's threshold.
        if let Some(key) = colors_key {
            self.focus.keep_colors(&key, Arc::new(srgb8(&stacked.0.image)?));
        }
        Ok(stacked)
    }

    /// The key of the focus measured from the plan's frames with `depth`'s radius: everything it depends on, hashed.
    fn focus_key(&self, depth: &DepthSettings) -> Result<String, CommandError> {
        use std::fmt::Write as _;
        let c = &self.canvas;
        let mut text = format!(
            "focus, FloraStack {}
radius {}
canvas {} {} {:?}
",
            env!("CARGO_PKG_VERSION"),
            depth.radius,
            c.width,
            c.height,
            c.to_master.m
        );
        for f in &self.frames {
            writeln!(text, "{} {:?} {} {:?}", self.reader.frame_key(f.index)?, f.transform.m, f.gain, f.white_balance)
                .map_err(|_| self.internal())?;
        }
        Ok(format!("focus {}", florastack_project::ContentHash::of(text.as_bytes())))
    }

    /// The depth-map method's focus statistics of the plan's frames at a quarter of their size, measured with
    /// `depth` (full-size settings) reduced, on the CPU: the session's ([`SharedFocus`]) when it has them, or measured
    /// now, each frame's progress one of `units`, and kept. Whether they were measured now.
    pub(super) fn reduced_focus(
        &mut self,
        depth: &DepthSettings,
        ctx: &dyn Monitor,
        units: &mut Units,
    ) -> Result<(Arc<FocusStats>, bool), CommandError> {
        let key = self.focus_key(depth)?;
        if let Some(stats) = self.focus.get(&key) {
            units.done = units.total;
            return Ok((stats, false));
        }
        self.reader.load_mask()?;
        let n = self.frames.len();
        let mut estimator = depth.reduced(PREVIEW_FACTOR as f64).estimator(&self.tiling)?;
        let mut feed = Warping { plan: self, range: 0..n, reduced: true };
        each(&mut feed, ctx, units, |loaded, progress, first| {
            loaded.source(|source| {
                if first {
                    estimator.begin(StackShape::of(source))?;
                }
                Ok::<_, CommandError>(estimator.add_frame(source, progress)?)
            })
        })?;
        let stats = Arc::new(estimator.finish(ctx)?);
        self.focus.keep(key, Arc::clone(&stats));
        Ok((stats, true))
    }

    /// The colors of the depth map that `stats` (the plan's frames' focus at a quarter of their size, measured with
    /// `depth` reduced) make at `depth`'s threshold and smoothing, sRGB 8-bit: the session's ([`SharedFocus`], from
    /// this or a depth-map preview) when it has them, or composited now on the CPU, a second pass over the frames'
    /// quarter-size copies, each frame's progress one of `units`, and kept. Later thresholds reuse them: what a
    /// threshold changes is mostly where the depth is filled, which the threshold's picture shows black.
    pub(super) fn reduced_colors(
        &mut self,
        depth: &DepthSettings,
        stats: Arc<FocusStats>,
        ctx: &dyn Monitor,
        units: &mut Units,
    ) -> Result<Arc<Image<u8>>, CommandError> {
        let key = self.focus_key(depth)?;
        if let Some(colors) = self.focus.colors(&key) {
            units.done = units.total;
            return Ok(colors);
        }
        let reduced = Chosen::DepthMap(depth.reduced(PREVIEW_FACTOR as f64));
        let (tiling, n) = (self.tiling.clone(), self.frames.len());
        let mut feed = Warping { plan: self, range: 0..n, reduced: true };
        let (stacked, _) = stack_cpu(&mut feed, &reduced, Some(stats), &tiling, ctx, ctx, units, |_, units| *units = Units::new(n))?;
        let colors = Arc::new(srgb8(&stacked.image)?);
        self.focus.keep_colors(&key, Arc::clone(&colors));
        Ok(colors)
    }

    pub(super) fn ids(&self) -> Vec<FrameId> {
        self.frames.iter().map(|f| f.id).collect()
    }
}

/// `image` (linear, in its profile's primaries) as 8-bit sRGB in sRGB's primaries, three channels: what a picture made
/// to be looked at takes.
fn srgb8(image: &Image<f32>) -> Result<Image<u8>, CommandError> {
    use florastack_core::Sample as _;
    let mut linear = image.clone();
    crate::view::to_srgb_primaries(&mut linear);
    let mut out = Image::new(linear.width(), linear.height(), 3, florastack_core::ColorSpace::SRGB).map_err(StackError::from)?;
    let c = linear.channels().max(1);
    for (from, to) in linear.rows().zip(out.rows_mut()) {
        for (pixel, rgb) in from.chunks_exact(c).zip(to.as_chunks_mut::<3>().0) {
            let at = |i: usize| pixel.get(if c >= 3 { i } else { 0 }).copied().unwrap_or(0.0);
            for (i, v) in rgb.iter_mut().enumerate() {
                let linear = at(i);
                let linear = if linear.is_finite() { linear.clamp(0.0, 1.0) } else { 0.0 };
                *v = u8::from_normalized(florastack_core::convert::linear_to_srgb(linear));
            }
        }
    }
    Ok(out)
}

/// Progress through a stage: a unit for each frame a stacker reads.
pub(super) struct Units {
    pub(super) done: u64,
    pub(super) total: u64,
}

impl Units {
    pub(super) fn new(total: usize) -> Units {
        Units { done: 0, total: total as u64 }
    }
}

/// A frame read for stacking, before it is put on the canvas: what a [`Feed`] loads, on another thread while the
/// frame before it is stacked.
pub(super) enum Loaded {
    /// A decoded frame, warped onto the canvas as it is stacked: by florastack-align's `warp_to_canvas` a rectangle
    /// at a time on the CPU ([`Warped`]), by florastack-gpu's warp kernel a tile at a time on the GPU.
    /// The image is shared with the session's [`ReducedFrames`] when it is a frame's quarter-size copy.
    Warp { image: Arc<Image<f32>>, transform: Affine, canvas: Canvas, feather: f64, gain: f32, white_balance: [f32; 3] },
    /// A frame already on the canvas (a slab's output), with its coverage where it has one.
    Canvas { image: Image<f32>, coverage: Option<Image<f32>> },
}

/// A frame on the canvas with its coverage, read from borrowed planes (florastack-stack's `CoveredFrame` owns them).
struct OnCanvas<'a> {
    image: &'a Image<f32>,
    coverage: &'a Image<f32>,
}

impl FrameSource for OnCanvas<'_> {
    fn width(&self) -> usize {
        self.image.width()
    }

    fn height(&self) -> usize {
        self.image.height()
    }

    fn channels(&self) -> usize {
        self.image.channels()
    }

    fn read(&self, rect: Rect) -> Result<Patch, StackError> {
        if rect.is_empty() || !rect.fits_in(self.image.width(), self.image.height()) {
            return Err(StackError::Region {
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: rect.height,
                frame_width: self.image.width(),
                frame_height: self.image.height(),
            });
        }
        Ok(Patch { image: self.image.crop(rect)?, coverage: Some(self.coverage.crop(rect)?) })
    }
}

impl Loaded {
    /// The frame as florastack-stack's stackers read it.
    pub(super) fn source<R>(&self, f: impl FnOnce(&dyn FrameSource) -> R) -> R {
        match self {
            Loaded::Warp { image, transform, canvas, feather, gain, white_balance } => f(&Gained {
                frame: Warped { frame: image, transform: *transform, canvas: *canvas, feather: *feather },
                gain: *gain,
                white_balance: *white_balance,
            }),
            Loaded::Canvas { image, coverage: Some(coverage) } => f(&OnCanvas { image, coverage }),
            Loaded::Canvas { image, coverage: None } => f(image),
        }
    }

    /// The frame as florastack-gpu's stackers read it.
    fn gpu(&self) -> GpuFrame<'_> {
        match self {
            Loaded::Warp { image, transform, canvas, feather, gain, white_balance } => GpuFrame::Warp {
                image,
                geometry: WarpGeometry {
                    to_frame: canvas.to_frame(transform),
                    frame_width: image.width(),
                    frame_height: image.height(),
                    feather: *feather,
                    gain: *gain,
                    white_balance: *white_balance,
                },
            },
            Loaded::Canvas { image, coverage } => GpuFrame::Canvas { image, coverage: coverage.as_ref() },
        }
    }

    /// The canvas's width and height, and the frame's channels.
    fn shape(&self) -> (usize, usize, usize) {
        match self {
            Loaded::Warp { image, canvas, .. } => (canvas.width, canvas.height, image.channels()),
            Loaded::Canvas { image, .. } => (image.width(), image.height(), image.channels()),
        }
    }
}

/// Frames to stack, read one at a time.
pub(super) trait Feed: Send {
    fn len(&self) -> usize;

    /// Reads frame `i`.
    fn load(&mut self, i: usize) -> Result<Loaded, CommandError>;
}

/// The frames of a plan in `range` of its frames to stack, warped onto the canvas, at full size or, `reduced`, at a
/// quarter of it.
pub(super) struct Warping<'a> {
    pub(super) plan: &'a mut StackPlan,
    pub(super) range: Range<usize>,
    pub(super) reduced: bool,
}

impl Feed for Warping<'_> {
    fn len(&self) -> usize {
        self.range.len()
    }

    fn load(&mut self, i: usize) -> Result<Loaded, CommandError> {
        self.plan.load(self.range.start + i, self.reduced)
    }
}

/// Reads every frame of `feed`, in order, and hands it to `fold` with its progress, one of `units`, and whether it is
/// the first. While a frame is folded, the next one is read and decoded beside it (`rayon::join`), so that decoding
/// overlaps stacking: two frames are in memory at most, the one folded and the next. With a single thread nothing
/// would overlap, so each frame is read only once the one before is folded, and memory holds one frame.
pub(super) fn each<E>(
    feed: &mut dyn Feed,
    ctx: &dyn Monitor,
    units: &mut Units,
    mut fold: impl FnMut(&Loaded, &dyn Monitor, bool) -> Result<(), E> + Send,
) -> Result<(), E>
where
    E: From<CommandError> + Send,
{
    let n = feed.len();
    let overlap = rayon::current_num_threads() > 1;
    let mut next: Option<Loaded> = None;
    for i in 0..n {
        ctx.checkpoint().map_err(CommandError::from)?;
        let current = match next.take() {
            Some(frame) => frame,
            None => feed.load(i)?,
        };
        let progress = FrameProgress { inner: ctx, frame: units.done, frames: units.total };
        if overlap && i + 1 < n {
            let (folded, loaded) = rayon::join(|| fold(&current, &progress, i == 0), || feed.load(i + 1));
            folded?;
            next = Some(loaded?);
        } else {
            fold(&current, &progress, i == 0)?;
        }
        drop(current);
        units.done += 1;
    }
    Ok(())
}

/// Stacks `feed` with `settings`, in one pass, or in two for the depth-map and wavelet methods: the depth-map
/// method's focus, then the composite, with the depth map made between them; the wavelet method's choices, then the
/// composite. `stage(i, units)` comes before pass `i` and, with `i` the number of passes,
/// before the end, whose progress goes to `finishing`. On the GPU when `compute` resolves to one; when the GPU fails
/// part way, the stack starts again on the CPU. For the depth-map method, `focus` is the first pass's statistics when
/// they are known already, measured from the same frames with the same radius: the frames are then read once. The
/// stack and, for the depth-map method, its depth map.
#[allow(clippy::too_many_arguments)] // The stack's inputs and the three ways its progress is reported.
pub(super) fn stack_feed(
    feed: &mut dyn Feed,
    settings: &Chosen,
    focus: Option<Arc<FocusStats>>,
    tiling: &Tiling,
    compute: &Compute,
    ctx: &dyn Monitor,
    finishing: &dyn Monitor,
    units: &mut Units,
    mut stage: impl FnMut(usize, &mut Units),
) -> Result<(Stacked, Option<DepthMap>), CommandError> {
    if let Backend::Gpu { gpu, tiling: gpu_tiling } = compute.backend() {
        if let Some(reason) = cpu_only(settings) {
            tracing::info!("stacking on the CPU: {reason}");
        } else {
            let gpu_tiling = GpuTiling { host_budget: tiling.budget, spill_dir: tiling.spill_dir.clone(), ..gpu_tiling };
            let start = units.done;
            match stack_gpu(feed, settings, focus.clone(), &gpu, &gpu_tiling, ctx, finishing, units, &mut stage) {
                Ok(done) => return Ok(done),
                Err(Failed::Command(e)) => return Err(e),
                Err(Failed::Gpu(e)) if e.is_cancelled() => return Err(CommandError::Cancelled),
                Err(Failed::Gpu(e)) => {
                    tracing::warn!("the GPU failed while stacking ({e}): stacking again on the CPU");
                    units.done = start;
                }
            }
        }
    }
    stack_cpu(feed, settings, focus, tiling, ctx, finishing, units, stage)
}

/// Why `settings` stack on the CPU even with a GPU: the settings the GPU's kernels don't have.
fn cpu_only(settings: &Chosen) -> Option<&'static str> {
    match settings {
        Chosen::Wavelet(_) => Some("the wavelet method isn't done on the GPU"),
        _ => None,
    }
}

/// [`stack_feed`] on the CPU.
#[allow(clippy::too_many_arguments)] // As stack_feed's.
fn stack_cpu(
    feed: &mut dyn Feed,
    settings: &Chosen,
    focus: Option<Arc<FocusStats>>,
    tiling: &Tiling,
    ctx: &dyn Monitor,
    finishing: &dyn Monitor,
    units: &mut Units,
    mut stage: impl FnMut(usize, &mut Units),
) -> Result<(Stacked, Option<DepthMap>), CommandError> {
    stage(0, units);
    let mut stacker = match settings {
        Chosen::Average(s) => s.stacker(tiling)?,
        Chosen::Pyramid(s) => s.stacker(tiling)?,
        Chosen::DepthMap(depth) => {
            let stats = if let Some(stats) = focus {
                stats
            } else {
                let mut estimator = depth.estimator(tiling)?;
                each(feed, ctx, units, |loaded, progress, first| {
                    loaded.source(|source| {
                        if first {
                            estimator.begin(StackShape::of(source))?;
                        }
                        Ok::<_, CommandError>(estimator.add_frame(source, progress)?)
                    })
                })?;
                Arc::new(estimator.finish(finishing)?)
            };
            ctx.checkpoint()?;
            let map = stats.resolve(depth.contrast_threshold(), depth.smoothing, None)?;
            drop(stats);
            stage(1, units);
            let mut compositor = map.compositor(tiling)?;
            each(feed, ctx, units, |loaded, progress, first| {
                loaded.source(|source| {
                    if first {
                        compositor.begin(StackShape::of(source))?;
                    }
                    Ok::<_, CommandError>(compositor.add_frame(source, progress)?)
                })
            })?;
            stage(2, units);
            return Ok((compositor.finish(finishing)?, Some(map)));
        }
        Chosen::Wavelet(wavelet) => {
            let mut selector = Selector::new(wavelet, tiling)?;
            each(feed, ctx, units, |loaded, progress, first| {
                loaded.source(|source| {
                    if first {
                        selector.begin(StackShape::of(source))?;
                    }
                    Ok::<_, CommandError>(selector.add_frame(source, progress)?)
                })
            })?;
            let choices = std::sync::Arc::new(selector.finish(finishing)?);
            drop(selector);
            ctx.checkpoint()?;
            stage(1, units);
            let mut compositor = choices.compositor(tiling)?;
            each(feed, ctx, units, |loaded, progress, first| {
                loaded.source(|source| {
                    if first {
                        compositor.begin(StackShape::of(source))?;
                    }
                    Ok::<_, CommandError>(compositor.add_frame(source, progress)?)
                })
            })?;
            stage(2, units);
            return Ok((compositor.finish(finishing)?, None));
        }
    };
    each(feed, ctx, units, |loaded, progress, first| {
        loaded.source(|source| {
            if first {
                stacker.begin(StackShape::of(source))?;
            }
            Ok::<_, CommandError>(stacker.add_frame(source, progress)?)
        })
    })?;
    stage(1, units);
    Ok((stacker.finish(finishing)?, None))
}

/// Why a stack on the GPU failed: the GPU (the stack starts again on the CPU), or anything else (it ends).
enum Failed {
    Gpu(GpuError),
    Command(CommandError),
}

impl From<GpuError> for Failed {
    fn from(e: GpuError) -> Failed {
        Failed::Gpu(e)
    }
}

impl From<CommandError> for Failed {
    fn from(e: CommandError) -> Failed {
        Failed::Command(e)
    }
}

impl From<StackError> for Failed {
    fn from(e: StackError) -> Failed {
        Failed::Command(e.into())
    }
}

/// florastack-stack's `Stacked` of a GPU stack.
fn stacked(s: GpuStacked) -> Stacked {
    Stacked { image: s.image, alpha: s.alpha, frames: s.frames, uncovered: s.uncovered }
}

/// The focus statistics of the GPU's pass 1, whose three channels are each pixel's depth, confidence and guide.
fn focus_stats(s: GpuStacked, radius: f64) -> Result<FocusStats, StackError> {
    let (w, h) = (s.image.width(), s.image.height());
    let mut planes = [(); 3].map(|()| Vec::with_capacity(w * h));
    for row in s.image.rows() {
        for pixel in row.as_chunks::<3>().0 {
            for (plane, &v) in planes.iter_mut().zip(pixel) {
                plane.push(v);
            }
        }
    }
    let [depth, confidence, guide] = planes.map(|p| Image::from_vec(w, h, 1, florastack_core::ColorSpace::LINEAR, p));
    Ok(FocusStats { frames: s.frames, depth: depth?, confidence: confidence?, guide: guide?, covered: s.alpha, uncovered: s.uncovered, radius })
}

/// Folds every frame of `feed` into `stacker`, which begins its stack on the first frame's canvas.
fn gpu_pass(stacker: &mut DeviceStacker, feed: &mut dyn Feed, ctx: &dyn Monitor, units: &mut Units) -> Result<(), Failed> {
    each(feed, ctx, units, |loaded, progress, first| {
        if first {
            let (w, h, c) = loaded.shape();
            stacker.begin(w, h, c)?;
        }
        Ok(stacker.add_frame(&loaded.gpu(), progress)?)
    })
}

/// [`stack_feed`] on the GPU (florastack-gpu's stackers, with the depth map between the depth-map method's passes
/// filled on the GPU too, [`resolve_on`]). Never called for the methods [`cpu_only`] names, which have no stacker there: the wavelet method
/// is a GPU error, so that it would stack again on the CPU.
#[allow(clippy::too_many_arguments)] // As stack_feed's.
fn stack_gpu(
    feed: &mut dyn Feed,
    settings: &Chosen,
    focus: Option<Arc<FocusStats>>,
    gpu: &GpuDevice,
    tiling: &GpuTiling,
    ctx: &dyn Monitor,
    finishing: &dyn Monitor,
    units: &mut Units,
    stage: &mut impl FnMut(usize, &mut Units),
) -> Result<(Stacked, Option<DepthMap>), Failed> {
    stage(0, units);
    let method = match settings {
        Chosen::Average(s) => GpuMethod::Average { radius: s.radius, smoothing: s.smoothing, power: s.power },
        Chosen::Pyramid(s) => {
            #[allow(clippy::cast_possible_truncation)] // A grit from 0.25 to 1, a range limit from 0 to 1.
            let (blend, range_limit) = ((s.grit > 0.0).then(|| (1.0 / s.grit) as f32), s.range_limit as f32);
            GpuMethod::Pyramid {
                levels: s.levels,
                blend,
                channel_decisions: s.decisions == Decisions::Channels,
                range_limit,
                coarse_limit: s.coarse_limit,
            }
        }
        Chosen::DepthMap(depth) => {
            let stats = if let Some(stats) = focus {
                stats
            } else {
                let mut estimator = DeviceStacker::new(gpu, GpuMethod::Focus { radius: depth.radius }, tiling.clone())?;
                gpu_pass(&mut estimator, feed, ctx, units)?;
                Arc::new(focus_stats(estimator.finish(finishing)?, depth.radius)?)
            };
            ctx.checkpoint().map_err(CommandError::from)?;
            let map = resolve_on(gpu, &stats, depth)?;
            drop(stats);
            stage(1, units);
            let method = GpuMethod::Composite { depth: std::sync::Arc::clone(&map.depth), blend: map.blend.clone(), frames: map.frames };
            let mut compositor = DeviceStacker::new(gpu, method, tiling.clone())?;
            gpu_pass(&mut compositor, feed, ctx, units)?;
            stage(2, units);
            return Ok((stacked(compositor.finish(finishing)?), Some(map)));
        }
        Chosen::Wavelet(_) => return Err(Failed::Gpu(GpuError::Unsupported { what: "the wavelet method" })),
    };
    let mut stacker = DeviceStacker::new(gpu, method, tiling.clone())?;
    gpu_pass(&mut stacker, feed, ctx, units)?;
    stage(1, units);
    Ok((stacked(stacker.finish(finishing)?), None))
}

/// The depth map of `stats` for `depth`'s threshold and smoothing, with its whole-canvas filling on the GPU
/// (florastack-gpu's `resolve::fill`, against florastack-stack's `depth::fill`); on the CPU when the GPU can't (planes
/// beyond the device's limits, or a device error, which the composite's pass then meets again if the device is gone).
#[cfg(not(target_arch = "wasm32"))]
fn resolve_on(gpu: &GpuDevice, stats: &FocusStats, depth: &DepthSettings) -> Result<DepthMap, StackError> {
    use florastack_gpu::resolve::{self, FillPlanes, FillSettings};
    use florastack_stack::depth::{EDGE, FILL_BLEND, Fill, Filled, MIN_SUPPORT, REACHED, fill};
    stats.resolve_with(depth.contrast_threshold(), depth.smoothing, None, |input: Fill<'_>| {
        let planes =
            FillPlanes { depth: input.depth, weights: &input.weights, confident: input.confident, guide: input.guide, covered: input.covered };
        let settings = FillSettings {
            smoothing: input.smoothing,
            edge: EDGE,
            min_support: MIN_SUPPORT,
            reached: REACHED,
            fill_blend: FILL_BLEND,
            frames: input.frames,
        };
        match resolve::fill(gpu, &planes, &settings) {
            Ok(filled) => Ok(Filled { depth: filled.depth, blend: filled.blend, confident: filled.confident }),
            Err(e) => {
                tracing::warn!("the depth map's filling failed on the GPU ({e}): filling it on the CPU");
                fill(input)
            }
        }
    })
}

/// In a browser, the depth map is resolved on the CPU: the GPU's worker has no filling yet.
#[cfg(target_arch = "wasm32")]
fn resolve_on(_gpu: &GpuDevice, stats: &FocusStats, depth: &DepthSettings) -> Result<DepthMap, StackError> {
    stats.resolve(depth.contrast_threshold(), depth.smoothing, None)
}

/// `image` with `alpha`, if there is one: an extra channel for gray and color images, the alpha channel they have
/// multiplied by it otherwise.
pub(super) fn with_alpha(image: &Image<f32>, alpha: Option<&Image<f32>>) -> Result<Image<f32>, CommandError> {
    Ok(add_alpha(image, alpha).map_err(StackError::from)?)
}

/// [`with_alpha`], with the image's own error.
fn add_alpha(image: &Image<f32>, alpha: Option<&Image<f32>>) -> Result<Image<f32>, florastack_core::ImageError> {
    let Some(alpha) = alpha else { return Ok(image.clone()) };
    let c = image.channels();
    let extra = usize::from(c == 1 || c == 3);
    let out_c = c + extra;
    let mut out = Image::new(image.width(), image.height(), out_c, image.color_space().clone())?;
    for ((dst, src), a) in out.rows_mut().zip(image.rows()).zip(alpha.rows()) {
        for ((d, s), &a) in dst.chunks_exact_mut(out_c).zip(src.chunks_exact(c)).zip(a) {
            d[..c].copy_from_slice(s);
            if extra == 1 {
                d[c] = a;
            } else {
                d[c - 1] *= a;
            }
        }
    }
    Ok(out)
}

/// A stack's image [`with_alpha`], a band of rows at a time, as its file is written: no copy of the whole image.
struct AlphaRows<'a> {
    image: &'a Image<f32>,
    alpha: Option<&'a Image<f32>>,
}

impl florastack_codecs::RowSource for AlphaRows<'_> {
    fn width(&self) -> usize {
        self.image.width()
    }

    fn height(&self) -> usize {
        self.image.height()
    }

    fn rows(&mut self, y: usize, rows: usize) -> Result<AnyImage, florastack_codecs::CodecError> {
        let band = Rect::new(0, y, self.image.width(), rows);
        let alpha = self.alpha.map(|a| a.crop(band)).transpose()?;
        Ok(AnyImage::F32(add_alpha(&self.image.crop(band)?, alpha.as_ref())?))
    }
}

/// How a stack was brought into range.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RangeSummary {
    /// The pixels the tone compression changed: 0 when every pixel was in [0, 1].
    out_of_range: usize,
    /// Whether the result before tone compression was kept as the output's `extended` map, for "retain extended
    /// range" files.
    extended: bool,
}

/// What stacking made.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct StackSummary {
    /// The new output.
    output: OutputId,
    /// Its size, in pixels.
    width: usize,
    height: usize,
    /// The frames stacked, in the order they were added.
    frames: Vec<FrameId>,
    /// The enabled frames left out, because their alignment was rejected.
    skipped: Vec<FrameId>,
    /// Why the alignment it was stacked with no longer fits the project, when it doesn't (as `align.info` says):
    /// align again with `align.run` and stack again for a result with the settings as they are now.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stale_alignment: Vec<Stale>,
    /// How many pixels no frame covers: transparent in the output (only wide framing has them).
    uncovered: usize,
    /// The settings it was stacked with, and the framing.
    settings: UsedSettings,
    framing: Framing,
    /// The pyramid's or the wavelet method's number of levels.
    #[serde(skip_serializing_if = "Option::is_none")]
    levels: Option<usize>,
    /// How the pyramid's or the wavelet method's result was brought into range.
    #[serde(skip_serializing_if = "Option::is_none")]
    range: Option<RangeSummary>,
    /// The depth-map method's threshold and the pixels it filled.
    #[serde(skip_serializing_if = "Option::is_none")]
    depth: Option<DepthSummary>,
}

/// What the depth-map method's threshold did.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct DepthSummary {
    /// The threshold's level of confidence: the level given, or the percentile's.
    level: f32,
    /// How many covered pixels were below it, whose depth was filled from the confident pixels around.
    filled: usize,
}

/// What stacking reads: the frame list, the development, the alignment (and the defect mask). The settings aren't
/// locked: a stack runs with the settings it started with, so that they can change, and previews follow, meanwhile.
pub(super) fn locks() -> florastack_project::Aspects {
    florastack_project::Aspects::FRAMES.union(florastack_project::Aspects::DEVELOP).union(florastack_project::Aspects::ALIGN)
}

/// A stack in the cache: an output's files.
pub(super) struct Stored {
    pub(super) image: CacheRef,
    pub(super) preview: CacheRef,
    pub(super) maps: Maps,
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) uncovered: usize,
    /// How a pyramid's or a wavelet stack's result was brought into range.
    pub(super) range: Option<RangeSummary>,
    /// What the depth-map method's threshold did.
    pub(super) depth: Option<DepthSummary>,
}

/// The file a stack is read from when it is stacked again: its result before tone compression, kept as the `extended`
/// map when compression changed it, or else its image.
pub(super) fn unclipped<'a>(image: &'a CacheRef, maps: &'a Maps) -> &'a CacheRef {
    extended_map().and_then(|name| maps.get(&name)).unwrap_or(image)
}

/// What a stack is stored as.
pub(super) enum Storage {
    /// An output: its image in 32-bit floats.
    Output,
    /// A slab of a slabbed stack, with its key if it has one: its image and `extended` map in half floats, which are 2.5 times
    /// smaller on disk and faster to write and read again, and hold what the final stack needs of them (a slab's values
    /// to within 1/4096 of themselves, against the 8-bit step of 1/255 and the noise of any photograph).
    Slab(Option<String>),
}

/// Stores a stack in the cache under `stem`, as `storage` says: the image, linear float, with an alpha channel when
/// some pixels are covered by no frame; a small JPEG preview for lists; the depth-map method's depth and confidence
/// maps, 16-bit; and, when `tone` (a pyramid's or a wavelet stack's: `None` for the methods whose blends never leave
/// their frames' range) changes any pixel, the result before it as the `extended` map.
pub(super) fn store(
    cache: &CacheDir,
    command: &str,
    stem: &str,
    stacked: Stacked,
    depth: Option<DepthMap>,
    tone: Option<Tone>,
    storage: Storage,
) -> Result<Stored, CommandError> {
    let (key, half) = match storage {
        Storage::Output => (None, false),
        Storage::Slab(key) => (key, true),
    };
    let write =
        |stem: &str, image: &Image<f32>, alpha: Option<&Image<f32>>, key| write_float_rows(cache, stem, &mut AlphaRows { image, alpha }, half, key);
    let Stacked { mut image, alpha, uncovered, .. } = stacked;
    let internal = || CommandError::Internal { command: command.to_owned() };
    let (width, height) = (image.width(), image.height());
    let mut maps = Maps::new();
    let depth = match depth {
        Some(map) => {
            let stored = write_image(cache, &format!("{stem}-depth"), &AnyImage::U16(map.depth_u16()?), None)?;
            maps.insert(depth_map().ok_or_else(internal)?, stored);
            let stored = write_image(cache, &format!("{stem}-confidence"), &AnyImage::U16(map.confidence_u16()?), None)?;
            maps.insert(confidence_map().ok_or_else(internal)?, stored);
            // The compositor is finished: normally this is the only owner, so retaining scientific precision needs
            // no extra whole-canvas allocation while the TIFF is encoded.
            let DepthMap { depth, blend, level, filled, .. } = map;
            let depth = std::sync::Arc::try_unwrap(depth).unwrap_or_else(|shared| (*shared).clone());
            let stored = write_image(cache, &format!("{stem}-depth-frames"), &AnyImage::F32(depth), None)?;
            maps.insert(crate::retouch::map_name("depth-frames")?, stored);
            // Where the depth was filled, the frames blended around it, which the contribution maps take again.
            if let Some(blend) = blend {
                let blend = std::sync::Arc::try_unwrap(blend).unwrap_or_else(|shared| (*shared).clone());
                let stored = write_image(cache, &format!("{stem}-depth-blend"), &AnyImage::F32(blend), None)?;
                maps.insert(crate::retouch::map_name("depth-blend")?, stored);
            }
            Some(DepthSummary { level, filled })
        }
        None => None,
    };
    let range = match tone {
        Some(tone) => {
            let mut summary = RangeSummary { out_of_range: 0, extended: false };
            if tone != Tone::Keep && out_of_range(&image) > 0 {
                let extended = write(&format!("{stem}-extended"), &image, alpha.as_ref(), None)?;
                maps.insert(extended_map().ok_or_else(internal)?, extended);
                summary.extended = true;
                summary.out_of_range = compress_range(&mut image, tone)?;
            }
            Some(summary)
        }
        None => None,
    };
    let reference = write(stem, &image, alpha.as_ref(), key)?;
    let preview = write_preview(cache, stem, &image, None)?;
    Ok(Stored { image: reference, preview, maps, width, height, uncovered, range, depth })
}

fn average(session: &Session, p: StackParams) -> Result<JobPlan<StackSummary>, CommandError> {
    let overrides = AverageParams { radius: p.radius, smoothing: p.smoothing, power: p.power };
    let settings = Chosen::Average(overrides.settings(&stack_settings(session.project()?)?.average));
    stack_job(session, "stack.average", settings, p.name.unwrap_or_else(|| "Weighted average".to_owned()))
}

fn pyramid(session: &Session, p: PyramidParams) -> Result<JobPlan<StackSummary>, CommandError> {
    let settings = Chosen::Pyramid(p.overrides().settings(&stack_settings(session.project()?)?.pyramid));
    stack_job(session, "stack.pyramid", settings, p.name.clone().unwrap_or_else(|| "Pyramid".to_owned()))
}

fn depth(session: &Session, p: DepthParams) -> Result<JobPlan<StackSummary>, CommandError> {
    let settings = Chosen::DepthMap(p.overrides().settings(&stack_settings(session.project()?)?.depth_map));
    stack_job(session, "stack.depthMap", settings, p.name.clone().unwrap_or_else(|| "Depth map".to_owned()))
}

fn wavelet(session: &Session, p: WaveletParams) -> Result<JobPlan<StackSummary>, CommandError> {
    let settings = Chosen::Wavelet(p.overrides().settings(&stack_settings(session.project()?)?.wavelet));
    stack_job(session, "stack.wavelet", settings, p.name.clone().unwrap_or_else(|| "Wavelet".to_owned()))
}

/// A full stack with `settings` into a new output named `name`.
fn stack_job(session: &Session, command: &'static str, settings: Chosen, name: String) -> Result<JobPlan<StackSummary>, CommandError> {
    let mut plan = StackPlan::new(session, command, settings, Quality::Output)?;
    let mut source = super::scientific::snapshot(session)?;
    let stages = plan.settings.stages();
    let job = JobPlan::new(move |ctx| {
        let (stacked, depth) = plan.stack_any(ctx, false)?;
        ctx.checkpoint()?;
        let method = plan.settings.name();
        let Stored { image, preview, maps, width, height, uncovered, range, depth } =
            store(&plan.cache, command, method, stacked, depth, plan.settings.ranged(), Storage::Output)?;
        let develop = match plan.reader.resolved_develop() {
            Some((frame, develop)) => Some(develop_record(frame, develop)?),
            None => None,
        };
        let ids = plan.ids();
        let parameters = plan.settings.parameters(plan.framing, width, height);
        if let Some(develop) = &develop {
            source.develop = Some(develop.clone());
        }
        let source_state = Some(std::sync::Arc::new(source));
        let levels = plan.settings.levels(width, height);
        let (skipped, settings, framing) = (plan.skipped.clone(), plan.settings.used(), plan.framing);
        let stale_alignment = plan.stale.clone();
        Ok(commit(move |session: &mut Session| {
            let mut edits = Vec::new();
            if let Some(develop) = develop {
                edits.push(Edit::SetDevelop(Some(develop)));
            }
            edits.push(Edit::AddOutput(Box::new(NewOutput {
                name,
                method: method.to_owned(),
                parameters,
                source_state,
                inputs: ids.iter().copied().map(Input::Frame).collect(),
                image,
                preview: Some(preview),
                maps,
            })));
            session.apply(Edit::Batch(edits))?;
            let output = session
                .project()?
                .outputs
                .last()
                .map(florastack_project::Output::id)
                .ok_or(CommandError::Internal { command: command.to_owned() })?;
            Ok(StackSummary { output, width, height, frames: ids, skipped, stale_alignment, uncovered, settings, framing, levels, range, depth })
        }))
    });
    Ok(job.stages(stages).locks(locks()))
}

/// A stack's preview.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Previewed {
    /// The preview as a file, when `keepFile` asked for one: a linear 32-bit float TIFF, with an alpha channel when
    /// some pixels are covered by no frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    /// Its size, in pixels: a quarter of the full stack's on each side.
    width: usize,
    height: usize,
    /// The frames stacked, in the order they were added.
    frames: Vec<FrameId>,
    /// The enabled frames left out, because their alignment was rejected.
    skipped: Vec<FrameId>,
    /// Why the alignment it was stacked with no longer fits the project, when it doesn't (as `align.info` says):
    /// align again with `align.run` and stack again for a result with the settings as they are now.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stale_alignment: Vec<Stale>,
    /// How many pixels no frame covers.
    uncovered: usize,
    /// The method, "average", "pyramid", "depth-map" or "wavelet".
    method: &'static str,
    /// The settings at full scale, and the framing.
    settings: UsedSettings,
    framing: Framing,
}

fn preview(session: &Session, p: MethodParams) -> Result<JobPlan<Previewed>, CommandError> {
    let settings = p.chosen(MethodName::Average, &stack_settings(session.project()?)?);
    let mut plan = StackPlan::new(session, "stack.preview", settings, Quality::Preview)?;
    let stages = plan.settings.stages();
    let job = JobPlan::new(move |ctx| {
        let (Stacked { mut image, alpha, uncovered, .. }, _) = plan.stack_any(ctx, true)?;
        ctx.checkpoint()?;
        let tone = plan.settings.tone();
        if tone != Tone::Keep {
            compress_range(&mut image, tone)?;
        }
        let (width, height) = (image.width(), image.height());
        let shown = AnyImage::F32(with_alpha(&image, alpha.as_ref())?);
        drop(image);
        let path = if p.keep_file {
            let reference = write_image_in(&plan.cache, Area::Previews, "stack-preview", &shown, None)?;
            Some(reference.path.resolve(plan.cache.path()).display().to_string())
        } else {
            None
        };
        let AnyImage::F32(shown) = shown else { return Err(CommandError::Internal { command: "stack.preview".to_owned() }) };
        let shown = std::sync::Arc::new(shown);
        let previewed = Previewed {
            path,
            width,
            height,
            frames: plan.ids(),
            skipped: plan.skipped.clone(),
            stale_alignment: plan.stale.clone(),
            uncovered,
            method: plan.settings.name(),
            settings: plan.settings.used(),
            framing: plan.framing,
        };
        // The session keeps the latest preview, for the viewer: a job's result is JSON, which carries no pixels.
        Ok(commit(move |session: &mut Session| {
            session.stack_previews.insert(previewed.method, std::sync::Arc::clone(&shown));
            session.stack_preview = Some(shown);
            Ok(previewed)
        }))
    });
    Ok(job.stages(stages))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_focus_measured_last_is_kept_and_the_least_recently_used_goes() {
        let memo = SharedFocus::default();
        let plane = || Image::<f32>::new(2, 2, 1, florastack_core::ColorSpace::LINEAR).unwrap();
        let stats =
            || Arc::new(FocusStats { frames: 2, depth: plane(), confidence: plane(), guide: plane(), covered: None, uncovered: 0, radius: 2.0 });
        for key in ["a", "b", "c", "d"] {
            memo.keep(key.into(), stats());
        }
        assert_eq!(memo.keys(), ["d", "c", "b", "a"]);
        assert!(memo.get("a").is_some(), "a kept key is found");
        assert_eq!(memo.keys(), ["a", "d", "c", "b"], "and becomes the most recently used");
        memo.keep("e".into(), stats());
        assert_eq!(memo.keys(), ["e", "a", "d", "c"], "the least recently used goes beyond the four kept");
        memo.keep("c".into(), stats());
        assert_eq!(memo.keys(), ["c", "e", "a", "d"], "a key kept again replaces its entry");
        assert!(memo.get("b").is_none());
    }

    #[test]
    fn reduced_frames_keep_what_fits_and_drop_unwanted_copies_first() {
        let memo = SharedReduced::default();
        // Copies of 4 x 4 x 1 samples: 64 bytes each.
        let copy = || Arc::new(Image::<f32>::new(4, 4, 1, florastack_core::ColorSpace::LINEAR).unwrap());
        let keys = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
        let wanted = keys(&["a", "b"]);
        memo.keep("a".into(), copy(), &wanted, 128);
        memo.keep("b".into(), copy(), &wanted, 128);
        assert_eq!(memo.kept(), (keys(&["a", "b"]), 128));
        memo.keep("a".into(), copy(), &wanted, 128);
        assert_eq!(memo.kept(), (keys(&["a", "b"]), 128), "a key kept again replaces its copy");
        memo.keep("c".into(), copy(), &wanted, 128);
        assert_eq!(memo.kept(), (keys(&["a", "b"]), 128), "a copy that doesn't fit isn't kept when every copy is wanted");
        memo.keep("c".into(), copy(), &keys(&["b", "c"]), 128);
        assert_eq!(memo.kept(), (keys(&["b", "c"]), 128), "a copy no longer wanted makes room");
        assert!(memo.get("b").is_some() && memo.get("a").is_none());
        memo.keep("d".into(), copy(), &keys(&["d"]), 32);
        assert_eq!(memo.kept(), (keys(&[]), 0), "larger than the budget: nothing unwanted stays, and it isn't kept");
    }
}
