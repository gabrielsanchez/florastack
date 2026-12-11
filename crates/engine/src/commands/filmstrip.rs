//! The filmstrip: small previews of every frame, as shot and aligned onto the output's canvas, for the user to scrub
//! through the stack and spot what moved (`filmstrip.list`), with each frame's flags and the motion alignment found in
//! it. Previews are cache files that the project refers to, each keyed by what it was made from
//! (`crate::project::preview_key`, `aligned_preview_key`): `align.run` writes them as it reads the frames, and
//! `filmstrip.update` makes the ones that are missing or out of date, after frames are added, the develop settings or
//! the defect mask change, or the framing does. Making previews is bookkeeping, not an edit: it has no undo step.

use std::path::PathBuf;

use florastack_align::{Canvas, DefectMask, Flag, Framing, Status, inpaint};
use florastack_codecs::ReadOptions;
use florastack_core::{Affine, Monitor, Rect};
use florastack_project::{CacheRef, Edit, Frame, FrameId, Project};
use florastack_raw::{DevelopSettings, Quality};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{CommandError, Invalid};
use crate::frames::FrameReader;
use crate::jobs::{JobPlan, Lane, Stage, commit};
use crate::project::{
    FrameMotion, PREVIEW_SIDE, ProjectDataError, align_settings, aligned_preview_key, defect_mask_ref, develop_settings, frame_report, motion_map,
    preview_key, read_defect_mask, stored_alignment, write_aligned_preview, write_frame_preview, write_jpeg_preview,
};
use crate::registry::{CommandSpec, Meta, NoParams, Params, Requires};
use crate::session::Session;

pub(crate) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::query(
            Meta::new("filmstrip.list", "Filmstrip", "Every frame's previews, as shot and aligned, with its flags and the motion found in it.")
                .help(
                    "For each frame, in the project's order: its preview as shot (developed, its defects inpainted) \
                     and aligned onto the output's canvas, small JPEGs of at most 512 pixels a side, as paths to \
                     read; its flags (such as `moved` and `out-of-focus`); and what alignment found moved in it \
                     against its neighbor: a score, the largest displacement and the regions, in frame pixels. A \
                     preview that is missing or out of date is left out and counted in `stale`: \
                     `filmstrip.update` makes them.",
                )
                .requires(Requires::Project),
            list,
        ),
        CommandSpec::job(
            Meta::new("filmstrip.update", "Update filmstrip", "Makes the frames' previews that are missing or out of date.")
                .help(
                    "Reads and develops the frames whose preview is missing or out of date (their file, the develop \
                     settings or the defect mask changed), and aligns every aligned frame's preview onto the canvas \
                     of the framing set, which needs no frame read. A frame whose file can't be read is listed in \
                     `unreadable` and keeps its previews. Each frame's previews are published as soon as they are \
                     made, in a `partial` event (`{\"frame\", \"preview\", \"alignedPreview\"}`), so that a view can \
                     show them before the job ends. `align.run` makes them too, as it reads the frames. Runs beside \
                     other jobs as a preview; a newer call replaces an older one still running. Previews are \
                     cache files, not edits: no undo step.",
                )
                .requires(Requires::Project)
                .supersede(),
            Lane::Preview,
            update,
        ),
        CommandSpec::job(
            Meta::new("filmstrip.crop", "Crop filmstrip at 100%", "Makes every frame's aligned crop of one region at full size, for the filmstrip.")
                .help(
                    "Reads every frame to stack at full size (developed with the fast demosaic, its defects \
                     inpainted) and warps the region of `width` x `height` pixels around `center` (a point in the \
                     master frame's pixels; the canvas's center when left out) of the canvas of the framing set onto \
                     a crop, as the full stack warps it: its brightness and white balance matched, black where the \
                     frame doesn't cover it. The region is moved inside the canvas when it would leave it, and made \
                     smaller when the canvas is. Each crop is an sRGB JPEG in the project's `previews/` folder, \
                     published as soon as it is made in a `partial` event (`{\"frame\", \"path\"}`), so that a \
                     filmstrip can play the movement of a few pixels that its small previews hide. Runs beside other \
                     jobs as a preview; a newer call replaces an older one still running, and the crops of the call \
                     before are removed when one ends. Nothing in the project refers to them: no undo step, and \
                     they go when the project is closed.",
                )
                .requires(Requires::Project)
                .supersede()
                .examples(&["{}", r#"{ "center": [2000, 1500], "width": 800, "height": 600 }"#]),
            Lane::Preview,
            crop,
        ),
    ]
}

/// The region to crop.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CropParams {
    /// The region's center, in the master frame's pixels (as `align.info`'s framings map the canvas to them); the
    /// canvas's center when left out.
    #[serde(default)]
    center: Option<[f64; 2]>,
    /// The region's width, in pixels, from 16 to 4096; 1024 when left out.
    #[serde(default = "default_crop_width")]
    #[schemars(range(min = 16, max = 4096))]
    width: usize,
    /// The region's height, in pixels, from 16 to 4096; 768 when left out.
    #[serde(default = "default_crop_height")]
    #[schemars(range(min = 16, max = 4096))]
    height: usize,
}

fn default_crop_width() -> usize {
    1024
}

fn default_crop_height() -> usize {
    768
}

impl Params for CropParams {
    fn check(&self) -> Result<(), Invalid> {
        for (name, side) in [("width", self.width), ("height", self.height)] {
            if !(16..=4096).contains(&side) {
                return Err(Invalid::new(name, format!("is {side}, but it must be from 16 to 4096 pixels")));
            }
        }
        if self.center.is_some_and(|c| c.iter().any(|v| !v.is_finite() || v.abs() > 1e9)) {
            return Err(Invalid::new("center", "must be a point of finite coordinates"));
        }
        Ok(())
    }
}

/// A frame's crop, as published while the job runs.
#[derive(Debug, Serialize, JsonSchema)]
struct Cropped {
    frame: FrameId,
    /// The crop, an sRGB JPEG.
    path: String,
}

/// The crops made.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Crops {
    /// The region cropped, in the canvas's pixels: its top left corner and size.
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    /// The framing whose canvas it is.
    framing: Framing,
    /// Each frame stacked, in the stack's order, with its crop.
    frames: Vec<Cropped>,
}

/// The region of `canvas` to crop: `size` (no larger than the canvas) around `center` (the master frame's pixels), moved
/// inside the canvas.
fn crop_region(canvas: &Canvas, center: Option<[f64; 2]>, (width, height): (usize, usize)) -> Rect {
    let (w, h) = (width.min(canvas.width), height.min(canvas.height));
    let middle = (canvas.width as f64 / 2.0, canvas.height as f64 / 2.0);
    let (cx, cy) =
        center.and_then(|[x, y]| canvas.to_master.inverse().map(|to_canvas| to_canvas.apply(x, y))).map_or(middle, |(x, y)| (x + 0.5, y + 0.5));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to the canvas first")]
    let corner = |c: f64, side: usize, limit: usize| (c - side as f64 / 2.0).round().clamp(0.0, (limit - side) as f64) as usize;
    Rect::new(corner(cx, w, canvas.width), corner(cy, h, canvas.height), w, h)
}

fn crop(session: &Session, p: CropParams) -> Result<JobPlan<Crops>, CommandError> {
    let settings = super::stack::Chosen::Average(florastack_stack::AverageSettings::default());
    let mut plan = super::stack::StackPlan::new(session, "filmstrip.crop", settings, Quality::Preview)?;
    let rect = crop_region(&plan.canvas, p.center, (p.width, p.height));
    let previous = session.film_crops.clone();
    let job = JobPlan::new(move |ctx| {
        let total = plan.frames.len() as u64;
        let mut frames = Vec::with_capacity(plan.frames.len());
        let mut paths = Vec::with_capacity(plan.frames.len());
        for k in 0..plan.frames.len() {
            ctx.checkpoint()?;
            let (frame, image) = plan.crop(k, rect)?;
            let reference = write_jpeg_preview(&plan.cache, &format!("film-crop-{}", frame.get()), &image, None)?;
            let path = reference.path.resolve(plan.cache.path());
            let cropped = Cropped { frame, path: path.display().to_string() };
            ctx.partial(&cropped);
            frames.push(cropped);
            paths.push(path);
            ctx.step(k as u64 + 1, total)?;
        }
        let crops = Crops { x: rect.x, y: rect.y, width: rect.width, height: rect.height, framing: plan.framing, frames };
        Ok(commit(move |session: &mut Session| {
            for old in previous.iter().filter(|old| !paths.contains(old)) {
                if let Err(e) = florastack_core::fs::remove_file(old) {
                    tracing::debug!("cannot remove the old filmstrip crop {}: {e}", old.display());
                }
            }
            session.film_crops = paths;
            Ok(crops)
        }))
    });
    Ok(job.stages(&[(Stage::CroppingFrames, 1.0)]))
}

/// What a frame's previews should be made from now.
struct Wanted {
    /// The key a preview made now would have.
    preview: String,
    /// The frame's size, transform and the canvas, when it is aligned and the stack can be framed as set.
    aligned: Option<((usize, usize), Affine, Canvas)>,
}

/// What every frame's previews should be made from now, in the project's order.
fn wanted(project: &Project) -> Result<Vec<(FrameId, Wanted)>, CommandError> {
    let develop = develop_settings(project)?;
    let resolved = crate::project::develop(project)?;
    let mask = defect_mask_ref(project);
    let framing = align_settings(project).map_or(Framing::Narrow, |s| s.framing);
    let stored = stored_alignment(project).ok().flatten();
    let canvas = stored.as_ref().and_then(|s| s.canvas(framing).ok());
    project
        .frames
        .iter()
        .map(|f| {
            let aligned = match (&stored, &canvas) {
                (Some(stored), Some(canvas)) => stored
                    .frames
                    .iter()
                    .find(|s| s.frame == f.id())
                    .map(|s| ((stored.report.width, stored.report.height), s.alignment.transform, *canvas)),
                _ => None,
            };
            Ok((f.id(), Wanted { preview: preview_key(f, &develop, resolved.as_ref(), mask)?, aligned }))
        })
        .collect()
}

/// Whether `reference` was made from what `key` says.
fn current(reference: Option<&CacheRef>, key: &str) -> bool {
    reference.is_some_and(|r| r.key.as_deref() == Some(key))
}

/// Whether frame `f`'s aligned preview is current, given what it should be made from.
fn aligned_current(f: &Frame, wanted: &Wanted) -> bool {
    match (&wanted.aligned, &f.preview) {
        (Some((_, transform, canvas)), Some(preview)) => current(f.aligned_preview.as_ref(), &aligned_preview_key(preview, transform, canvas)),
        _ => false,
    }
}

/// The filmstrip.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Filmstrip {
    /// The previews' longest side, in pixels.
    side: usize,
    /// The framing the aligned previews show.
    framing: Framing,
    /// How many previews are missing or out of date: `filmstrip.update` makes them.
    stale: usize,
    frames: Vec<FilmstripFrame>,
}

/// A frame of the filmstrip.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct FilmstripFrame {
    frame: FrameId,
    enabled: bool,
    /// Whether it is the master that the others are aligned to.
    master: bool,
    /// The preview as shot, a JPEG file; none when it is missing or out of date.
    #[serde(skip_serializing_if = "Option::is_none")]
    preview: Option<String>,
    /// The preview aligned onto the output's canvas; none when the frame isn't aligned, or the preview is missing or
    /// out of date.
    #[serde(skip_serializing_if = "Option::is_none")]
    aligned_preview: Option<String>,
    /// What alignment flagged about it, such as `moved`.
    flags: Vec<Flag>,
    /// What moved in it against its neighbor, once aligned, when it was aligned.
    #[serde(skip_serializing_if = "Option::is_none")]
    motion: Option<FrameMotion>,
    /// Its motion map, cell by cell, a JSON file (`MotionMapFile`: the grid, from its cells to the frame's pixels,
    /// each cell's displacement and whether it counts as moved), for a view to overlay; none for the master and the
    /// frames that aren't aligned.
    #[serde(skip_serializing_if = "Option::is_none")]
    motion_map: Option<String>,
}

fn list(session: &Session, _: NoParams) -> Result<Filmstrip, CommandError> {
    let (project, folder) = (session.project()?, session.folder()?);
    let framing = align_settings(project).map_or(Framing::Narrow, |s| s.framing);
    let path = |r: &CacheRef| r.path.resolve(folder.path()).display().to_string();
    let mut stale = 0;
    let mut frames = Vec::with_capacity(project.frames.len());
    for (f, (_, wanted)) in project.frames.iter().zip(wanted(project)?) {
        let preview = f.preview.as_ref().filter(|r| current(Some(r), &wanted.preview));
        let aligned = f.aligned_preview.as_ref().filter(|_| preview.is_some() && aligned_current(f, &wanted));
        stale += usize::from(preview.is_none()) + usize::from(wanted.aligned.is_some() && aligned.is_none());
        let report = frame_report(f);
        frames.push(FilmstripFrame {
            frame: f.id(),
            enabled: f.enabled,
            master: report.as_ref().is_some_and(|r| r.status == Status::Master),
            preview: preview.map(path),
            aligned_preview: aligned.map(path),
            flags: report.as_ref().map(|r| r.flags.clone()).unwrap_or_default(),
            motion: report.and_then(|r| r.motion),
            motion_map: motion_map().and_then(|name| f.maps.get(&name)).map(path),
        });
    }
    Ok(Filmstrip { side: PREVIEW_SIDE, framing, stale, frames })
}

/// What `filmstrip.update` made.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Updated {
    /// How many previews it made, as shot and aligned.
    previews: usize,
    aligned_previews: usize,
    /// The frames whose file couldn't be read (moved, deleted or damaged), with why: their previews stay as they were.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unreadable: Vec<Unreadable>,
}

/// A frame whose file couldn't be read.
#[derive(Debug, Serialize, JsonSchema)]
struct Unreadable {
    frame: FrameId,
    reason: String,
}

/// A frame's previews, published by `filmstrip.update` as it makes them (`Event::Partial`), for a view to show before
/// the job ends.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Made {
    frame: FrameId,
    /// Its preview as shot.
    preview: String,
    /// Its preview aligned onto the output's canvas, when one was made now.
    #[serde(skip_serializing_if = "Option::is_none")]
    aligned_preview: Option<String>,
}

/// A frame whose previews `filmstrip.update` makes.
struct Job {
    id: FrameId,
    path: PathBuf,
    /// Its preview's key, when it needs a new one; else its current preview.
    preview: Result<CacheRef, String>,
    aligned: Option<((usize, usize), Affine, Canvas)>,
}

fn update(session: &Session, _: NoParams) -> Result<JobPlan<Updated>, CommandError> {
    let (project, folder) = (session.project()?, session.folder()?);
    let mut jobs = Vec::new();
    for (f, (id, wanted)) in project.frames.iter().zip(wanted(project)?) {
        let preview = match f.preview.as_ref().filter(|r| current(Some(r), &wanted.preview)) {
            Some(r) => Ok(r.clone()),
            None => Err(wanted.preview.clone()),
        };
        let aligned = wanted.aligned.filter(|_| preview.is_err() || !aligned_current(f, &wanted));
        if preview.is_err() || aligned.is_some() {
            jobs.push(Job { id, path: folder.frame_path(f), preview, aligned });
        }
    }
    let settings: DevelopSettings = develop_settings(project)?;
    let options = ReadOptions::default();
    let mut reader = match crate::project::develop(project)? {
        Some(develop) => FrameReader::with_develop(develop, options),
        None => FrameReader::new(settings, options),
    };
    let mask_ref = defect_mask_ref(project).cloned();
    let cache = session.cache_dir()?;
    let plan = JobPlan::new(move |ctx| {
        ctx.stage(0);
        let mut mask: Option<DefectMask> = None;
        if let Some(reference) = &mask_ref
            && jobs.iter().any(|j| j.preview.is_err())
        {
            mask = Some(read_defect_mask(&cache, reference)?);
        }
        let total = jobs.len() as u64;
        let mut edits = Vec::new();
        let (mut previews, mut aligned_previews, mut unreadable) = (0, 0, Vec::new());
        for (done, job) in jobs.into_iter().enumerate() {
            ctx.checkpoint()?;
            let preview = match job.preview {
                Ok(current) => current,
                Err(key) => {
                    let read = florastack_core::fs::read(&job.path)
                        .map_err(|source| ProjectDataError::from(florastack_project::ProjectError::Read { path: job.path.clone(), source }))
                        .and_then(|bytes| {
                            // A defect mask is the frames' size, so its frames are read whole; the others at twice
                            // the preview's size, which leaves the reduction to it something to average.
                            let frame = match &mask {
                                Some(_) => reader.read(&bytes, Quality::Preview),
                                None => reader.read_reduced(&bytes, 2 * crate::project::PREVIEW_SIDE),
                            };
                            frame.map_err(|source| ProjectDataError::ReadFrame { path: job.path.clone(), source })
                        });
                    let mut image = match read {
                        Ok(frame) => frame.image,
                        Err(e) => {
                            unreadable.push(Unreadable { frame: job.id, reason: super::reason(&e) });
                            ctx.step(done as u64 + 1, total)?;
                            continue;
                        }
                    };
                    if let Some(mask) = &mask {
                        inpaint(&mut image, mask)?;
                    }
                    previews += 1;
                    write_frame_preview(&cache, job.id, &image, key)?
                }
            };
            let aligned = match &job.aligned {
                Some((size, transform, canvas)) => {
                    aligned_previews += 1;
                    Some(write_aligned_preview(&cache, job.id, &preview, *size, transform, canvas)?)
                }
                None => None,
            };
            let root = cache.path();
            ctx.partial(&Made {
                frame: job.id,
                preview: preview.path.resolve(root).display().to_string(),
                aligned_preview: aligned.as_ref().map(|r| r.path.resolve(root).display().to_string()),
            });
            edits.push((job.id, preview, aligned));
            ctx.step(done as u64 + 1, total)?;
        }
        Ok(commit(move |session: &mut Session| {
            let project = session.project()?;
            // Frames removed meanwhile are left out; an aligned preview not made now stays as it was.
            let edits: Vec<Edit> = edits
                .into_iter()
                .filter_map(|(frame, preview, aligned)| {
                    let f = project.frame(frame)?;
                    let aligned = aligned.or_else(|| f.aligned_preview.clone());
                    Some(Edit::SetPreviews { frame, preview: Some(preview), aligned_preview: aligned })
                })
                .collect();
            if !edits.is_empty() {
                session.apply_system(Edit::Batch(edits))?;
            }
            Ok(Updated { previews, aligned_previews, unreadable })
        }))
    });
    Ok(plan.stages(&[(Stage::MakingPreviews, 1.0)]))
}
