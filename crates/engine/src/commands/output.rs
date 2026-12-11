//! The outputs: listing, renaming and removing them, and saving one to an image file (a job).

use std::io::Write as _;
use std::path::{Path, PathBuf};

use florastack_codecs::{OutputMetadata, OutputProfile, OutputSpec};
use florastack_core::{AnyImage, Monitor};
use florastack_project::{Edit, FrameId, Input, LayerId, MapName, OutputId, ProjectError, Value};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{absolute, check_name, check_path, display};
use crate::error::{CommandError, Invalid};
use crate::jobs::{JobPlan, Lane, Stage, commit};
use crate::project::extended_map;
use crate::registry::{CommandSpec, Effects, Meta, NoParams, Params, Requires};
use crate::session::Session;

pub(crate) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::query(
            Meta::new("output.list", "List outputs", "Lists the outputs, oldest first: how each was made, its maps and its retouch layers.")
                .requires(Requires::Project),
            list,
        ),
        CommandSpec::instant(
            Meta::new("output.rename", "Rename output", "Renames an output.").undoable().examples(&[r#"{ "output": 4, "name": "Pyramid, grit 0.5" }"#]),
            rename,
        ),
        CommandSpec::instant(
            Meta::new("output.remove", "Remove output", "Removes an output from the project.")
                .help("Its cache files stay until the project is closed, so that undo can bring it back whole.")
                .undoable()
                .examples(&[r#"{ "output": 4 }"#]),
            remove,
        ),
        CommandSpec::job(
            Meta::new("output.render", "Render output", "Renders an output as it is written: with its visible retouch strokes and its adjustments.")
                .help(
                    "For viewers: the result is a lossless image in the project's cache, whose `path` the result gives, \
                     kept as the output's `result` map and keyed by what it is made from, so that rendering it again \
                     reads it back until a stroke or an adjustment changes. An output with neither is its own image, \
                     with nothing rendered. Runs beside other jobs; a newer call for the same output replaces one                      still running, so that two outputs compared render side by side.",
                )
                .requires(Requires::Project)
                .supersede_by("output", "")
                .examples(&[r#"{ "output": 4 }"#]),
            Lane::Preview,
            render,
        ),
        CommandSpec::job(
            Meta::new("output.save", "Save output", "Writes an output to an image file, in the format, depth and color profile given.")
                .help(
                    "The metadata (EXIF, IPTC, XMP) comes from `metadataFrom`, or by default from the first of the \
                     output's frames, with the frame count in XMP. With `extended_range` in the spec and a 32-bit \
                     float depth (TIFF or OpenEXR), values outside [0, 1] are kept: for an output whose tone \
                     compression brought it into range (the pyramid method's), the result from before it is written \
                     (\"retain extended range\"). With `map`, one of the output's maps (`output.list` names them) is \
                     written instead, such as a depth-map output's `depth` and `confidence` maps: maps are data, so \
                     the spec's profile must be `untagged`, and a 16-bit depth keeps every level. The file is written \
                     whole to a temporary file and then renamed, so a failed write leaves nothing behind; an existing \
                     file is replaced only with `overwrite`. Runs as a job, which can be cancelled until writing \
                     starts.",
                )
                .requires(Requires::Project)
                .effects(Effects::Files)
                .examples(&[
                    r#"{ "output": 4, "path": "C:/Stacks/bee.tif", "spec": { "format": { "format": "tiff", "compression": "deflate" }, "depth": "u16" } }"#,
                    r#"{ "output": 4, "path": "C:/Stacks/bee.jpg", "spec": { "format": { "format": "jpeg", "quality": 92, "subsampling": "s444" }, "depth": "u8", "profile": "srgb" }, "overwrite": true }"#,
                    r#"{ "output": 5, "path": "C:/Stacks/bee.exr", "spec": { "format": { "format": "open-exr", "compression": "zip", "half": false }, "depth": "f32", "extended_range": true } }"#,
                    r#"{ "output": 6, "map": "depth", "path": "C:/Stacks/bee-depth.tif", "spec": { "format": { "format": "tiff", "compression": "deflate" }, "depth": "u16", "profile": "untagged" } }"#,
                ]),
            Lane::Heavy,
            save,
        ),
    ]
}

/// A retouch layer, listed.
#[derive(Debug, Serialize, JsonSchema)]
struct LayerInfo {
    id: LayerId,
    name: String,
    visible: bool,
    /// How many strokes it holds.
    strokes: usize,
}

/// An output, listed.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct OutputInfo {
    id: OutputId,
    name: String,
    /// The method's name, such as `pyramid`.
    method: String,
    /// The method's parameters.
    parameters: Value,
    /// When it was made, RFC 3339.
    created: String,
    /// The frames it was made from, in order.
    frames: Vec<FrameId>,
    /// The outputs it was made from (slabs).
    outputs: Vec<OutputId>,
    /// The names of its maps, such as `depth`.
    maps: Vec<String>,
    preview: bool,
    /// Its retouch layers, bottom first.
    layers: Vec<LayerInfo>,
    /// The canvas it was stacked on, as the alignment it was stacked with framed it; left out when that alignment
    /// isn't known (an output made before outputs recorded it). Two outputs of the same frames on different canvases
    /// (another framing) show the same point where their maps to the master frame meet.
    #[serde(skip_serializing_if = "Option::is_none")]
    canvas: Option<CanvasInfo>,
    /// The canvas its files and `output.render` show: the one it was stacked on, turned and cropped as its adjustments
    /// say (the same one when they don't).
    #[serde(skip_serializing_if = "Option::is_none")]
    shown_canvas: Option<CanvasInfo>,
}

/// An output's canvas.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct CanvasInfo {
    /// Its size, in pixels.
    width: usize,
    height: usize,
    /// The affine map from its pixels to the master frame's, `[[a, b, c], [d, e, f]]` (a pixel's center at `(x, y)`
    /// is the master's `(a x + b y + c, d x + e y + f)`, pixel centers at whole numbers).
    to_master: [[f64; 3]; 2],
}

/// `output`'s canvas, from the project state it was stacked from.
fn canvas(output: &florastack_project::Output) -> Option<CanvasInfo> {
    let stored = crate::project::stored_alignment(output.source_state.as_deref()?).ok().flatten()?;
    let canvas = stored.canvas(crate::retouch::output_framing(output)).ok()?;
    Some(CanvasInfo { width: canvas.width, height: canvas.height, to_master: canvas.to_master.m })
}

/// `output`'s canvas as its files show it: turned and cropped.
fn shown_canvas(output: &florastack_project::Output) -> Option<CanvasInfo> {
    let CanvasInfo { width, height, to_master } = canvas(output)?;
    let layout = crate::adjust::adjustments(output).ok()?.geometry.layout(width, height);
    let to_master = layout.affine().then(&florastack_core::Affine { m: to_master }).m;
    Some(CanvasInfo { width: layout.width(), height: layout.height(), to_master })
}

/// The outputs.
#[derive(Debug, Serialize, JsonSchema)]
struct OutputList {
    outputs: Vec<OutputInfo>,
}

fn list(session: &Session, _: NoParams) -> Result<OutputList, CommandError> {
    let outputs = session
        .project()?
        .outputs
        .iter()
        .map(|o| OutputInfo {
            id: o.id(),
            name: o.name.clone(),
            method: o.method.clone(),
            parameters: o.parameters.clone(),
            created: o.created().to_string(),
            frames: o.inputs.iter().filter_map(|i| if let Input::Frame(f) = i { Some(*f) } else { None }).collect(),
            outputs: o.inputs.iter().filter_map(|i| if let Input::Output(f) = i { Some(*f) } else { None }).collect(),
            maps: o.maps.keys().map(|m| m.as_str().to_owned()).collect(),
            preview: o.preview.is_some(),
            layers: o.retouch.iter().map(|l| LayerInfo { id: l.id(), name: l.name.clone(), visible: l.visible, strokes: l.strokes.len() }).collect(),
            canvas: canvas(o),
            shown_canvas: shown_canvas(o),
        })
        .collect();
    Ok(OutputList { outputs })
}

/// Renames an output.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RenameParams {
    /// The output's id, as `output.list` lists it.
    output: OutputId,
    /// Its new name: at most 200 characters, no control characters.
    name: String,
}

impl Params for RenameParams {
    fn check(&self) -> Result<(), Invalid> {
        check_name("name", &self.name)
    }
}

/// An output's name now.
#[derive(Debug, Serialize, JsonSchema)]
struct Renamed {
    output: OutputId,
    name: String,
}

/// The output map that keeps an output rendered with its strokes and adjustments (`output.render`).
pub(crate) const RESULT: &str = "result";

/// What an output's result is made from: its image, its visible strokes and its adjustments; `None` when it has
/// neither strokes nor adjustments that change anything, and its result is its image.
pub(crate) fn result_key(output: &florastack_project::Output) -> Result<Option<String>, CommandError> {
    let strokes = crate::retouch::visible_strokes(output);
    let adjustments = crate::adjust::to_apply(output)?;
    if strokes.is_empty() && adjustments.is_none() {
        return Ok(None);
    }
    let text = serde_json::to_string(&(&output.image.hash, &strokes, &adjustments)).unwrap_or_default();
    Ok(Some(format!("result {}", florastack_project::ContentHash::of(text.as_bytes()))))
}

/// The result `output.render` kept for `output`, when it is still what its strokes and adjustments make.
fn cached_result(output: &florastack_project::Output) -> Result<Option<florastack_project::CacheRef>, CommandError> {
    let Some(key) = result_key(output)? else { return Ok(None) };
    let name = crate::retouch::map_name(RESULT)?;
    Ok(output.maps.get(&name).filter(|r| r.key.as_deref() == Some(key.as_str())).cloned())
}

/// The output rendered.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Rendered {
    output: OutputId,
    /// The image file to show: the result in the cache, or the output's own image.
    path: String,
    /// How it came: `stacked` (nothing to render: the output's image), `cached` (rendered before) or `rendered`.
    how: &'static str,
}

fn render(session: &Session, p: OutputParams) -> Result<JobPlan<Rendered>, CommandError> {
    let output = find(session, p.output)?;
    let root = session.folder()?.path().to_path_buf();
    let id = p.output;
    let done = move |path: &Path, how| Rendered { output: id, path: display(path), how };
    let Some(key) = result_key(output)? else {
        let rendered = done(&output.image.path.resolve(&root), "stacked");
        return Ok(JobPlan::new(move |_| Ok(commit(move |_: &mut Session| Ok(rendered)))));
    };
    let name = crate::retouch::map_name(RESULT)?;
    if let Some(cached) = cached_result(output)? {
        let rendered = done(&cached.path.resolve(&root), "cached");
        return Ok(JobPlan::new(move |_| Ok(commit(move |_: &mut Session| Ok(rendered)))));
    }
    let mut notes = Vec::new();
    let spec = OutputSpec::new(florastack_codecs::Format::Tiff)?;
    let pixels = Pixels::of(session, id, None, OutputSpec { extended_range: false, ..spec }, &mut notes)?;
    let cache = session.cache_dir()?;
    let job = JobPlan::new(move |ctx| {
        let image = pixels.read(&cache, &mut notes)?;
        ctx.checkpoint()?;
        let reference =
            crate::project::write_image_in(&cache, florastack_project::Area::Cache, &format!("result-{}", id.get()), &image, Some(key.clone()))?;
        let rendered = done(&reference.path.resolve(&root), "rendered");
        Ok(commit(move |session: &mut Session| {
            // Kept only when the output is still what it was rendered from.
            let current = session.project()?.output(id).map(result_key).transpose()?.flatten();
            if current.as_deref() == Some(key.as_str()) {
                session.apply_system(Edit::SetOutputMap { output: id, name, map: Some(reference) })?;
            }
            Ok(rendered)
        }))
    });
    Ok(job.stages(&[(Stage::Rendering, 1.0)]))
}

fn find(session: &Session, output: OutputId) -> Result<&florastack_project::Output, CommandError> {
    session.project()?.output(output).ok_or_else(|| CommandError::NotFound { what: output.to_string() })
}

/// The size `output` was stacked at, in pixels, before it is turned and cropped: as it is open for adjusting, or from
/// its canvas as it was framed, or else its file's header.
pub(crate) fn stacked_size(session: &Session, output: &florastack_project::Output) -> Result<(usize, usize), CommandError> {
    if let Some(open) = session.adjust.as_ref().filter(|a| a.output == output.id()) {
        return Ok((open.renderer.width(), open.renderer.height()));
    }
    if let Some(canvas) = canvas(output) {
        return Ok((canvas.width, canvas.height));
    }
    let bytes = session.cache_dir()?.read(&output.image)?;
    let info = florastack_codecs::probe(&bytes)?;
    Ok((info.width, info.height))
}

fn rename(session: &mut Session, p: RenameParams) -> Result<Renamed, CommandError> {
    if find(session, p.output)?.name != p.name {
        session.apply(Edit::RenameOutput { output: p.output, name: p.name.clone() })?;
    }
    Ok(Renamed { output: p.output, name: p.name })
}

/// An output.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct OutputParams {
    /// The output's id, as `output.list` lists it.
    output: OutputId,
}

impl Params for OutputParams {}

/// The output removed.
#[derive(Debug, Serialize, JsonSchema)]
struct Removed {
    output: OutputId,
}

fn remove(session: &mut Session, p: OutputParams) -> Result<Removed, CommandError> {
    find(session, p.output)?;
    session.apply(Edit::RemoveOutput(p.output))?;
    Ok(Removed { output: p.output })
}

/// Saves an output to an image file.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SaveParams {
    /// The output's id, as `output.list` lists it.
    output: OutputId,
    /// The file to write.
    path: String,
    /// The format, its options, the bit depth and the color profile.
    spec: OutputSpec,
    /// The frame whose metadata the file gets; by default the first of the output's frames.
    #[serde(default)]
    metadata_from: Option<FrameId>,
    /// Copy that frame's metadata (EXIF, IPTC, XMP) into the file; on by default. Off, the file has only what
    /// FloraStack writes itself (the frame count).
    #[serde(default = "yes")]
    metadata: bool,
    /// One of the output's maps to write instead of the output, such as `depth` or `confidence`; the spec's profile
    /// must then be `untagged`.
    #[serde(default)]
    map: Option<String>,
    /// Replace the file if it exists.
    #[serde(default)]
    overwrite: bool,
}

impl Params for SaveParams {
    fn check(&self) -> Result<(), Invalid> {
        check_path("path", &self.path)?;
        if let Some(map) = &self.map {
            MapName::new(map).map_err(|e| Invalid::new("map", e.to_string()))?;
            if self.spec.profile != OutputProfile::Untagged {
                return Err(Invalid::new("spec", "a map is data, not a picture: write it with the profile \"untagged\", which keeps its values"));
            }
        }
        self.spec.validate().map_err(|e| Invalid::new("spec", e.to_string()))
    }
}

/// The file written.
#[derive(Debug, Serialize, JsonSchema)]
struct Written {
    path: String,
    /// Reproducibility manifest written beside this image.
    sidecar: String,
    /// Its size.
    bytes: u64,
    /// What the file couldn't hold or carry, such as metadata the format has no place for.
    warnings: Vec<String>,
}

/// Writes `bytes` to `path` through a temporary file in the same folder, renamed over it once complete.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), CommandError> {
    let write = |source| CommandError::from(ProjectError::Write { path: path.to_path_buf(), source });
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = path.with_file_name(format!(".{name}.{}.part", florastack_core::process::id()));
    let result = (|| {
        let mut file = florastack_core::fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        florastack_core::fs::rename(&temp, path)
    })();
    result.map_err(|e| {
        let _ = florastack_core::fs::remove_file(&temp);
        write(e)
    })
}

/// An image file staged by [`Publication::stage_image`].
pub(super) struct Staged {
    pub(super) hash: florastack_project::ContentHash,
    pub(super) bytes: u64,
    pub(super) warnings: Vec<florastack_codecs::Warning>,
}

/// Files staged beside their destinations, then published only after the job's final cancellation checkpoint.
#[derive(Default)]
pub(super) struct Publication {
    #[cfg(not(target_arch = "wasm32"))]
    files: Vec<(PathBuf, tempfile::NamedTempFile)>,
    #[cfg(target_arch = "wasm32")]
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl Publication {
    pub(super) fn stage(&mut self, path: &Path, bytes: &[u8]) -> Result<(), CommandError> {
        let parent = path.parent().ok_or_else(|| super::scientific::unavailable("an export needs a parent folder"))?;
        let error = |source| florastack_project::ProjectError::Write { path: path.to_path_buf(), source };
        florastack_core::fs::create_dir_all(parent).map_err(error)?;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut file = tempfile::Builder::new().prefix(".export-").suffix(".part").tempfile_in(parent).map_err(error)?;
            file.write_all(bytes).map_err(error)?;
            file.as_file().sync_all().map_err(error)?;
            self.files.push((path.to_path_buf(), file));
        }
        #[cfg(target_arch = "wasm32")]
        self.files.push((path.to_path_buf(), bytes.to_vec()));
        Ok(())
    }

    /// Stages `pixels` as an image file, written a band of rows at a time where the format allows it (TIFF and DNG),
    /// so that neither the converted image nor the file is whole in memory. Returns the file's hash and length and
    /// the write's warnings.
    pub(super) fn stage_image(
        &mut self,
        path: &Path,
        pixels: &AnyImage,
        spec: OutputSpec,
        metadata: &OutputMetadata,
    ) -> Result<Staged, CommandError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use std::io::{Seek as _, SeekFrom};
            let parent = path.parent().ok_or_else(|| super::scientific::unavailable("an export needs a parent folder"))?;
            let error = |source| florastack_project::ProjectError::Write { path: path.to_path_buf(), source };
            florastack_core::fs::create_dir_all(parent).map_err(error)?;
            let file = tempfile::Builder::new().prefix(".export-").suffix(".part").tempfile_in(parent).map_err(error)?;
            let mut writer = std::io::BufWriter::new(file);
            let written = florastack_codecs::write_to(&mut writer, &mut florastack_codecs::ImageRows(pixels), &spec, metadata)?;
            let mut file = writer.into_inner().map_err(|e| error(e.into_error()))?;
            file.as_file().sync_all().map_err(error)?;
            // The writer went back to the header once, so the hash is taken from the finished file.
            file.as_file_mut().seek(SeekFrom::Start(0)).map_err(error)?;
            let (hash, bytes) = florastack_project::ContentHash::of_reader(std::io::BufReader::new(file.as_file_mut())).map_err(error)?;
            self.files.push((path.to_path_buf(), file));
            Ok(Staged { hash, bytes, warnings: written.warnings })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let encoded = florastack_codecs::write(pixels, &spec, metadata)?;
            let staged =
                Staged { hash: florastack_project::ContentHash::of(&encoded.bytes), bytes: encoded.bytes.len() as u64, warnings: encoded.warnings };
            self.files.push((path.to_path_buf(), encoded.bytes));
            Ok(staged)
        }
    }

    pub(super) fn publish(self, ctx: &crate::jobs::JobContext, overwrite: bool) -> Result<(), CommandError> {
        if !overwrite && let Some((path, _)) = self.files.iter().find(|(p, _)| florastack_core::fs::path_exists(p)) {
            return Err(florastack_project::ProjectError::Exists { path: path.clone() }.into());
        }
        ctx.finalize()?;
        for (path, file) in self.files {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let result = if overwrite { file.persist(&path) } else { file.persist_noclobber(&path) };
                result.map_err(|e| florastack_project::ProjectError::Write { path, source: e.error })?;
            }
            #[cfg(target_arch = "wasm32")]
            write_atomically(&path, &file)?;
        }
        Ok(())
    }
}

/// Where a retouched output's pixels come from.
enum Retouched {
    /// The result open for retouching, as it is.
    Painted(florastack_core::Image<f32>),
    /// The result cached when the project was saved.
    Cached(florastack_project::CacheRef),
    /// The strokes, to paint again.
    Paint { strokes: Vec<florastack_retouch::Stroke>, loader: Box<crate::retouch::SourceLoader> },
}

/// What a file of an output is written from: one of its maps, its result from before tone compression (extended
/// range), or its result, retouched when it has visible strokes and adjusted when it has adjustments (`crate::adjust`).
/// Chosen when the job is planned, read when it runs.
pub(crate) struct Pixels {
    image: florastack_project::CacheRef,
    base: florastack_project::CacheRef,
    retouched: Option<Retouched>,
    adjust: Option<florastack_edit::Adjustments>,
    /// Where the stack's depth map comes from, when the adjustments' masks need it.
    depth: Option<super::adjust::DepthSource>,
    /// How a map is turned and cropped, as the output is, so that the two line up.
    placed: Option<florastack_edit::Geometry>,
}

impl Pixels {
    /// The pixels of output `id` for a file with `spec`: `map`, or the result (see [`Pixels`]); what the choice
    /// leaves out goes into `notes`.
    pub(crate) fn of(session: &Session, id: OutputId, map: Option<&str>, spec: OutputSpec, notes: &mut Vec<String>) -> Result<Pixels, CommandError> {
        Pixels::choose(session, id, map, spec, notes, true)
    }

    /// [`Pixels::of`], reading the result `output.render` keeps (the [`RESULT`] map) when it is still what the
    /// output's strokes and adjustments make, and `reuse` allows it.
    fn choose(
        session: &Session,
        id: OutputId,
        map: Option<&str>,
        spec: OutputSpec,
        notes: &mut Vec<String>,
        reuse: bool,
    ) -> Result<Pixels, CommandError> {
        let output = find(session, id)?;
        // "Retain extended range": the output's result from before its tone compression, when it has one.
        let extended = extended_map().and_then(|name| output.maps.get(&name)).cloned();
        let image = match (map, extended) {
            (Some(map), _) => {
                let name = MapName::new(map).map_err(|e| session.invalid("map", e.to_string()))?;
                output.maps.get(&name).cloned().ok_or_else(|| {
                    let names: Vec<&str> = output.maps.keys().map(MapName::as_str).collect();
                    session.invalid(
                        "map",
                        format!(
                            "output {id} has no map {map}: {}",
                            if names.is_empty() { "it has none".to_owned() } else { format!("it has {}", names.join(", ")) }
                        ),
                    )
                })?
            }
            (None, Some(extended)) if spec.extended_range && spec.depth.is_float() => extended,
            (None, Some(_)) if spec.extended_range => {
                notes.push("extended range is kept in float files only: this file holds the output brought into [0, 1]".to_owned());
                output.image.clone()
            }
            (None, _) => output.image.clone(),
        };
        // The result rendered before, which is what painting and adjusting again would give, bit for bit.
        if reuse
            && map.is_none()
            && image == output.image
            && let Some(result) = cached_result(output)?
        {
            return Ok(Pixels { image: result.clone(), base: result, retouched: None, adjust: None, depth: None, placed: None });
        }
        // A retouched output is written with its visible strokes: the result open for retouching, the result cached,
        // or the strokes painted again.
        let strokes = crate::retouch::visible_strokes(output);
        let retouched = if map.is_none() && !strokes.is_empty() {
            if image != output.image {
                notes.push("a retouched output is written as retouched, brought into [0, 1]: its extended range isn't retouched".to_owned());
            }
            let key = crate::retouch::render_key(output, &strokes);
            let open = session.retouch.as_ref().filter(|r| r.output == id && r.live.is_none() && r.painted == strokes);
            let cached = output.maps.get(&crate::retouch::map_name(crate::retouch::RETOUCHED)?).filter(|r| r.key.as_deref() == Some(key.as_str()));
            Some(match (open, cached) {
                (Some(open), _) => Retouched::Painted(open.canvas.whole()?),
                (None, Some(reference)) => Retouched::Cached(reference.clone()),
                (None, None) => Retouched::Paint { strokes, loader: Box::new(crate::retouch::SourceLoader::new(session, "output.save", id)?) },
            })
        } else {
            None
        };
        let adjust = if map.is_none() { crate::adjust::to_apply(output)? } else { None };
        if adjust.as_ref().is_some_and(|a| !a.keeps_tones()) && image != output.image {
            notes.push("an adjusted output is written as adjusted, brought into [0, 1]: its extended range isn't adjusted".to_owned());
        }
        let depth = match &adjust {
            Some(a) if a.needs_depth() && !a.keeps_tones() => Some(super::adjust::DepthSource::of(session, output, "output.save")?),
            _ => None,
        };
        // The result `output.render` keeps is turned and cropped already; every other map is as stacked.
        let placed = match map {
            Some(name) if name != RESULT => Some(crate::adjust::adjustments(output)?.geometry),
            _ => None,
        };
        Ok(Pixels { image, base: output.image.clone(), retouched, adjust, depth, placed })
    }

    /// Output `id`'s result with its visible strokes and without its adjustments: what adjusting starts from.
    pub(crate) fn base(session: &Session, id: OutputId, notes: &mut Vec<String>) -> Result<Pixels, CommandError> {
        let spec = OutputSpec::new(florastack_codecs::Format::Tiff)?;
        let mut pixels = Pixels::choose(session, id, None, OutputSpec { extended_range: false, ..spec }, notes, false)?;
        pixels.adjust = None;
        pixels.depth = None;
        Ok(pixels)
    }

    /// Reads the pixels (painting the strokes again when they must be); what goes wrong on the way goes into `notes`.
    pub(crate) fn read(self, cache: &florastack_project::CacheDir, notes: &mut Vec<String>) -> Result<AnyImage, CommandError> {
        let image = match self.retouched {
            None => crate::project::read_image(cache, &self.image)?,
            Some(Retouched::Painted(canvas)) => AnyImage::F32(canvas),
            Some(Retouched::Cached(reference)) => crate::project::read_image(cache, &reference)?,
            Some(Retouched::Paint { strokes, mut loader }) => {
                let base = crate::retouch::read_f32(cache, &self.base)?;
                let mut sources = Vec::new();
                // The frames' warped images aren't kept here: writing a file changes nothing in the project.
                let _ = crate::retouch::load_sources(&strokes, &mut sources, &mut loader, (base.width(), base.height()));
                let usable = crate::retouch::paintable(&strokes, &sources);
                if usable.len() < strokes.len() {
                    notes.push(format!("{} of the strokes can't be painted, their source being gone", strokes.len() - usable.len()));
                }
                AnyImage::F32(florastack_retouch::render(&base, &crate::retouch::painted(&usable, &base, &sources))?)
            }
        };
        if let Some(geometry) = &self.placed {
            return crate::adjust::place(image, geometry);
        }
        let Some(adjustments) = &self.adjust else { return Ok(image) };
        let depth = match self.depth {
            Some(source) => {
                let size = (image.width(), image.height());
                let (map, _) = source.read(cache, &florastack_core::Unmonitored, size)?;
                Some(crate::adjust::depth(&map)?)
            }
            None => None,
        };
        crate::adjust::apply(image, adjustments, depth.as_ref())
    }
}

/// The metadata of the frame file at `path`, for a file written from it; what goes wrong goes into `notes`.
pub(super) fn frame_metadata(path: Option<&Path>, notes: &mut Vec<String>) -> Option<florastack_codecs::Metadata> {
    let frame = path?;
    // Only the parts of the file that hold its metadata are read, not a RAW file's image data.
    match florastack_codecs::read_metadata_file(frame) {
        Ok(metadata) => Some(metadata),
        Err(e) => {
            notes.push(format!("the metadata of {} can't be read, so the file has none: {e}", frame.display()));
            None
        }
    }
}

fn yes() -> bool {
    true
}

/// When an output was made, as its files' metadata say it (the modification date): the time of the stack, in UTC,
/// not of the writing, so that an output written twice, or made again from its sidecar, gives the same bytes.
pub(crate) fn made(output: &florastack_project::Output) -> florastack_codecs::Timestamp {
    let (year, month, day, hour, minute, second) = output.created().civil();
    florastack_codecs::Timestamp { year, month, day, hour, minute, second }
}

fn save(session: &Session, p: SaveParams) -> Result<JobPlan<Written>, CommandError> {
    let project = session.project()?;
    let folder = session.folder()?;
    let output = find(session, p.output)?;
    let source_state = super::scientific::source(project, output)?;
    let settings = super::export::output_settings(project)?;
    settings.validate().map_err(|e| session.invalid("settings", e))?;
    let layers = if p.map.is_none() && settings.annotations { super::annotation::layers(output)? } else { Vec::new() };
    let calibration = super::scientific::canvas_calibration(&source_state, output, settings.pixels_per_micrometer)?;
    let mut sidecar = super::reproduce::Sidecar::new(
        session,
        p.output,
        super::reproduce::Export::Save { spec: p.spec, map: p.map.clone(), metadata: p.metadata, metadata_from: p.metadata_from, settings },
    )?;
    let mut early = Vec::new();
    let pixels = Pixels::of(session, p.output, p.map.as_deref(), p.spec, &mut early)?;
    let frames = crate::retouch::output_frames(project, output);
    let source = match p.metadata_from {
        Some(id) => Some(source_state.frame(id).or_else(|| project.frame(id)).ok_or_else(|| CommandError::NotFound { what: id.to_string() })?),
        None => frames.iter().find_map(|id| source_state.frame(*id)),
    };
    let source: Option<PathBuf> = source.map(|f| folder.frame_path(f));
    let frame_count = u32::try_from(frames.len()).unwrap_or(u32::MAX);
    let path = absolute(&p.path)?;
    let sidecar_path = super::reproduce::path(&path);
    if !p.overwrite && (florastack_core::fs::path_exists(&path) || florastack_core::fs::path_exists(&sidecar_path)) {
        let existing = if florastack_core::fs::path_exists(&path) { &path } else { &sidecar_path };
        return Err(session.unavailable(format!("{} exists: pass `overwrite` to replace it", existing.display())));
    }
    let cache = session.cache_dir()?;
    let spec = p.spec;
    let with_metadata = p.metadata;
    let made = made(output);
    let plan = JobPlan::new(move |ctx| {
        ctx.stage(0);
        let mut warnings = early;
        sidecar.prepare(&cache)?;
        let pixels = super::annotation::render(pixels.read(&cache, &mut warnings)?, &layers, calibration)?;
        ctx.checkpoint()?;
        let metadata = if with_metadata { frame_metadata(source.as_deref(), &mut warnings) } else { None };
        let metadata = OutputMetadata { source: metadata, frame_count: Some(frame_count), modified: Some(made) };
        ctx.checkpoint()?;
        ctx.stage(1);
        let mut publication = Publication::default();
        let staged = publication.stage_image(&path, &pixels, spec, &metadata)?;
        drop(pixels);
        ctx.stage(2);
        sidecar.artifact(&path, &path, if p.map.is_some() { "map" } else { "output" }, staged.hash, staged.bytes);
        publication.stage(&sidecar_path, &sidecar.bytes()?)?;
        publication.publish(ctx, p.overwrite)?;
        warnings.extend(staged.warnings.iter().map(ToString::to_string));
        let written = Written { path: display(&path), sidecar: display(&sidecar_path), bytes: staged.bytes, warnings };
        Ok(commit(move |_: &mut Session| Ok(written)))
    });
    Ok(plan.stages(&[(Stage::Reading, 0.2), (Stage::Encoding, 0.7), (Stage::Writing, 0.1)]))
}
