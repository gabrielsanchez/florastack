//! Alignment: the alignment settings, a preference group of the project (`align.get`, `align.set`, `align.reset`),
//! aligning the stack (`align.run`, a job), sorting it by scale (`align.sortByScale`, a job), choosing its master by
//! hand (`align.setMaster`), and what the project holds of its alignment (`align.info`).
//!
//! Both jobs read and develop the enabled frames one at a time, inpaint the stack's defect mask in each (detecting one
//! first when the `detect_defects` setting asks for it and the project has none: `defects.rs`), write each frame's
//! preview for the filmstrip, and hand each to florastack-align's `StackAligner`, which keeps nothing of a frame but
//! its small focus and motion maps: memory doesn't grow with the stack. Once every frame is in, the narrow end sets the
//! processing order and the master (`florastack_align::order_stack`), and the commit records the run in the project as
//! one undo step (`Edit::SetAlignment`): every frame's transform, gain and score, with its report (status, flags such
//! as out of focus or moved, sharp-content fraction, the motion found against its neighbor), the run's report (frame
//! size, narrow end, processing order), the frames' previews as shot and aligned onto the canvas of the framing set,
//! and a mask it detected. Frames that aren't enabled lose any alignment they had, so that the frames with an
//! alignment are the run's. Sorting by scale aligns twice, first to measure every frame's scale in the present order,
//! then in scale order, and its commit puts the frames in that order (`Edit::SetFrameOrder`) in the same step; when
//! the project holds a run of these frames that still fits it, the scales are that run's and the frames are read
//! once.
//!
//! A run records what it read its frames with (`RunReport::made_from`), and `align.info` says when it no longer fits
//! the project (`crate::project::stale_alignment`). When only the processing order's settings changed since,
//! `align.run` reads no frame: it orders the stored run again (`crate::project::reorder_edit`).
//!
//! The framing isn't recorded with the run: it follows from the transforms whenever it is asked for (`align.info`,
//! and the stacking of roadmap 3), so that changing it needs no new alignment, and nor does the coverage of the
//! output by each frame (`florastack_align::Coverage`).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::path::PathBuf;

use florastack_align::{
    AlignError, AlignSettings, DefectDetector, DefectMask, End, Flag, Framing, MIN_DETECTION_FRAMES, PreparedFrame, Preparer, Similarity,
    StackAligner, StackAlignment, Status, detection_frames, frames_out_of_place, inpaint, measuring_settings, order_of_scales, order_stack_on,
    scale_order,
};
use florastack_codecs::ReadOptions;
use florastack_core::{Image, Monitor};
use florastack_project::{Aspects, CacheDir, CacheRef, Edit, Frame, FrameId, Group, Preferences, Project, Table};
use florastack_raw::{DevelopSettings, Quality, RawDevelop};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::CommandError;
use crate::frames::FrameReader;
use crate::jobs::{Commit, JobContext, JobPlan, Lane, Stage, commit};
use crate::project::{
    FrameMotion, MaskSource, MaskSummary, ProjectDataError, Stale, align_settings, alignment_edit, chosen_master, defect_mask_ref, defects_map,
    develop_record, made_from, motion_map, preview_key, read_defect_mask, reorder_edit, stale_alignment, store_defect_mask, stored_alignment,
    write_aligned_preview, write_frame_preview, write_motion_map,
};
use crate::registry::{CommandSpec, Meta, NoParams, Params, Requires};
use crate::session::Session;

#[allow(clippy::too_many_lines)] // The commands' help texts and examples.
pub(crate) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::query(
            Meta::new("align.get", "Alignment settings", "The stack's alignment, ordering, framing and focus settings.")
                .help(
                    "Every setting, with the keys the preferences don't set at their defaults: whether the frames are \
                     aligned at all (`enabled`), which terms are corrected and their limits, the processing order \
                     (`automatic_order`, `reverse_order`), the output's framing (`narrow`, `wide` or `common`) and the \
                     out-of-focus threshold (`min_sharp_fraction`).",
                )
                .requires(Requires::Project),
            get,
        ),
        CommandSpec::instant(
            Meta::new("align.set", "Set alignment settings", "Changes some of the stack's alignment, ordering, framing and focus settings.")
                .help(
                    "Only the keys given change, as when a preset is applied: `{\"framing\": \"wide\"}` keeps the \
                     widest field of view and leaves the rest as it is. The result is checked whole, and a misspelled \
                     key is an error. The framing applies at once, since it follows from the stored alignment \
                     (`align.info`); the other settings apply when the stack is next aligned.",
                )
                .undoable()
                .examples(&[
                    r#"{ "framing": "wide" }"#,
                    r#"{ "rotation": false, "brightness": false }"#,
                    r#"{ "automatic_order": false, "reverse_order": true, "min_sharp_fraction": 0.005 }"#,
                    r#"{ "enabled": false }"#,
                ]),
            set,
        ),
        CommandSpec::instant(
            Meta::new("align.reset", "Reset alignment settings", "Puts every alignment setting back at its default.").undoable(),
            reset,
        ),
        CommandSpec::job(
            Meta::new("align.run", "Align frames", "Aligns the enabled frames and orders the stack from its narrow end.")
                .help(
                    "Reads and develops every enabled frame in turn and aligns each to its neighbor, correcting the \
                     terms the settings say. Then the end of the stack with the narrower field of view becomes its \
                     start, and its frame the master that the others are aligned to (unless `automatic_order` is off, \
                     or `reverse_order` on), and every frame's sharp-content fraction is measured: the frames with no \
                     in-focus detail are flagged `out-of-focus`, for you to disable with `project.setFramesEnabled`. \
                     Frames that aren't enabled lose any alignment they had. The result lists the master, the order and \
                     the flagged and rejected frames; `align.info` has every frame's details. `outOfOrder` lists the \
                     frames whose magnification doesn't fit their place in the stack, as when the files aren't in the \
                     order of focus: `align.sortByScale` puts them in order, and until then narrow framing may keep \
                     the field of view of a frame that isn't the narrowest. When only the processing order's settings \
                     changed since the last run (`automatic_order`, `reverse_order`), no frame is read: the stored \
                     alignment is ordered again. With alignment turned off (`align.set` with `enabled: false`), the \
                     frames are used as shot: every frame is read, to check that they all have the same size and to \
                     make its preview, but nothing is estimated, flagged or rejected, and every frame's transform is \
                     the identity and its gain 1 (the result's `asShot`); the order, the master and the framing apply \
                     as for any run. Runs as a job; the alignment is recorded in one undo step when it ends, or not at \
                     all when it is cancelled.",
                )
                .undoable(),
            Lane::Heavy,
            run,
        ),
        CommandSpec::job(
            Meta::new(
                "align.sortByScale",
                "Sort frames by scale",
                "Puts the enabled frames in the order of their scale, then aligns them in that order.",
            )
            .help(
                "Repairs a stack shot or imported out of order. Focus breathing, or a rail, changes the \
                     magnification steadily with the focus, so the frames' scales give their focus order. A first \
                     pass aligns the frames as they are, to measure their scales; the frames are then sorted by scale, \
                     in the direction that keeps the stack's present trend, and aligned again in that order, as \
                     `align.run` does. Disabled frames keep their places in the list. Fails, changing nothing, when \
                     the scales differ too little to sort by, or when alignment is turned off. Runs as a job, which \
                     reads every frame twice, or once when the project holds an alignment of these frames that still fits it (`align.info` has no \
                     `stale`) and has their scales, none rejected; the new order and the alignment are one undo step.",
            )
            .undoable(),
            Lane::Heavy,
            sort_by_scale,
        ),
        CommandSpec::job(
            Meta::new(
                "align.setMaster",
                "Make master",
                "Makes a frame the master that the others are aligned to, or lets the stack choose it again.",
            )
            .help(
                "The master is the frame whose brightness and color the others are matched to, and whose pixel \
                     grid wide and common framing take; narrow framing keeps the field of view and pixel grid of the \
                     frame at the stack's narrow end whichever frame is the master. By default the processing order \
                     chooses it: the frame it starts from. A frame chosen here is the master of every alignment from \
                     now on, while it is enabled and aligns; `null` lets the processing order choose again. When the \
                     project holds an alignment that fits it, the alignment is rebased onto the new master, no frame \
                     read, and the aligned previews are made again from the frames' previews; otherwise the choice \
                     applies when the stack is next aligned. A disabled frame, or one alignment rejected, can't be \
                     made the master. The choice and the rebased alignment are one undo step.",
            )
            .undoable()
            .requires(Requires::Project)
            .examples(&[r#"{ "frame": 3 }"#, r#"{ "frame": null }"#]),
            Lane::Heavy,
            set_master,
        ),
        CommandSpec::query(
            Meta::new(
                "align.info",
                "Alignment",
                "The stack's alignment as the project holds it: each frame's, the processing order and the output's framings.",
            )
            .help(
                "For each aligned frame: its transform from the master's pixels and its terms (scale, rotation, \
                     shift), its brightness gain and score, its status and flags, its sharp-content fraction and what \
                     moved in it against its neighbor. \
                     For the run: the master, the frames' size, the narrow end, the processing order and the settings \
                     it ran with; `stale`, why it no longer fits the project (frames added, enabled or moved since, \
                     alignment or develop settings changed, another defect mask), in which case `align.run` aligns \
                     again, and `order` alone when it only has to order the run again; and `outOfOrder`, the frames \
                     whose magnification doesn't fit their place in the stack, which `align.sortByScale` repairs. \
                     For each framing (narrow, wide, common): the size of the output it gives and the \
                     transform from its pixels to the master's, or why the frames can't be framed that way; `framing` \
                     is the one the settings choose.",
            )
            .requires(Requires::Project),
            info,
        ),
    ]
}

/// The alignment settings.
#[derive(Debug, Serialize, JsonSchema)]
struct Settings {
    /// Every setting, with the defaults filled in.
    settings: AlignSettings,
}

fn get(session: &Session, _: NoParams) -> Result<Settings, CommandError> {
    Ok(Settings { settings: align_settings(session.project()?)? })
}

/// Some alignment settings: any of [`AlignSettings`]' keys, checked as such.
#[derive(Debug)]
pub(crate) struct AlignPatch(Table);

impl<'de> Deserialize<'de> for AlignPatch {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<AlignPatch, D::Error> {
        let table = Table::deserialize(deserializer)?;
        // Every key, and the type of every value, is checked by the settings type itself.
        AlignSettings::deserialize(serde_json::Value::Object(table.clone())).map_err(serde::de::Error::custom)?;
        Ok(AlignPatch(table))
    }
}

impl JsonSchema for AlignPatch {
    fn schema_name() -> Cow<'static, str> {
        AlignSettings::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        AlignSettings::json_schema(generator)
    }
}

impl Params for AlignPatch {}

/// Sets the alignment preferences to `table`, after checking the settings it makes; no step when nothing changes.
fn set_table(session: &mut Session, table: Table) -> Result<Settings, CommandError> {
    let mut preferences = Preferences::new();
    preferences.set(Group::Align, &table)?;
    let settings: AlignSettings = preferences.get(Group::Align)?;
    settings.validate().map_err(|e| session.invalid("settings", e.to_string()))?;
    if session.project()?.preferences.group(Group::Align) != preferences.group(Group::Align) {
        session.apply(Edit::SetPreferences { group: Group::Align, table: preferences.group(Group::Align).clone() })?;
    }
    Ok(Settings { settings })
}

fn set(session: &mut Session, patch: AlignPatch) -> Result<Settings, CommandError> {
    let mut top = Preferences::new();
    top.set(Group::Align, &patch.0)?;
    let mut merged = session.project()?.preferences.only(&[Group::Align]);
    merged.layer(&top);
    set_table(session, merged.group(Group::Align).clone())
}

fn reset(session: &mut Session, _: NoParams) -> Result<Settings, CommandError> {
    set_table(session, Table::new())
}

/// What an alignment job reads, taken from the project when it starts.
pub(crate) struct Plan {
    command: &'static str,
    /// The enabled frames, in the project's order, and their files.
    ids: Vec<FrameId>,
    paths: Vec<PathBuf>,
    /// The same frames as the project holds them, for their previews' keys.
    frames: Vec<Frame>,
    settings: AlignSettings,
    develop_settings: DevelopSettings,
    reader: FrameReader,
    /// Whether the project held the stack's development already, resolved with the develop settings in force.
    resolved: bool,
    /// The frame the development was resolved on, if this job resolved it.
    developed: Option<FrameId>,
    cache: CacheDir,
    /// The project's defect mask, and the mask itself once read, or detected by this job.
    mask_ref: Option<CacheRef>,
    mask: Option<DefectMask>,
    /// The mask this job detected and stored, with its summary.
    detected: Option<(CacheRef, MaskSummary)>,
    /// The previews this job wrote, by frame.
    previews: Vec<(FrameId, CacheRef)>,
    /// How RAW frames are demosaiced: the fast way for alignment and previews, the settings' way for a full stack.
    quality: Quality,
    /// The frame the user chose to be the master, if any (`align.setMaster`).
    chosen_master: Option<FrameId>,
}

impl Plan {
    pub(crate) fn new(session: &Session, command: &'static str, minimum: usize) -> Result<Plan, CommandError> {
        let project = session.project()?;
        let frames: Vec<&Frame> = project.frames.iter().filter(|f| f.enabled).collect();
        if frames.len() < minimum {
            let reason =
                if minimum > 1 { format!("it needs at least {minimum} enabled frames") } else { "the project has no enabled frames".to_owned() };
            return Err(session.unavailable(format!("{reason}: add frames with `project.addFrames`, or enable some with `project.setFramesEnabled`")));
        }
        Plan::of_frames(session, command, &frames)
    }

    /// A plan that reads `ids`, enabled or not, in the project's order (what retouching paints from).
    pub(crate) fn with_frames(session: &Session, command: &'static str, ids: &[FrameId]) -> Result<Plan, CommandError> {
        let project = session.project()?;
        let frames: Vec<&Frame> = project.frames.iter().filter(|f| ids.contains(&f.id())).collect();
        Plan::of_frames(session, command, &frames)
    }

    fn of_frames(session: &Session, command: &'static str, frames: &[&Frame]) -> Result<Plan, CommandError> {
        let (project, folder) = (session.project()?, session.folder()?);
        Self::of_state(session, command, project, folder, frames)
    }

    pub(crate) fn with_state(
        session: &Session,
        command: &'static str,
        project: &florastack_project::Project,
        ids: &[FrameId],
    ) -> Result<Plan, CommandError> {
        let frames: Vec<&Frame> = project.frames.iter().filter(|f| ids.contains(&f.id())).collect();
        Self::of_state(session, command, project, session.folder()?, &frames)
    }

    fn of_state(
        session: &Session,
        command: &'static str,
        project: &florastack_project::Project,
        folder: &florastack_project::ProjectFolder,
        frames: &[&Frame],
    ) -> Result<Plan, CommandError> {
        let settings = align_settings(project).map_err(|e| session.invalid("align", e.to_string()))?;
        let develop_settings = crate::project::develop_settings(project)?;
        let options = ReadOptions::default();
        let (reader, resolved) = match crate::project::develop(project)? {
            Some(develop) => (FrameReader::with_develop(develop, options), true),
            None => (FrameReader::new(develop_settings.clone(), options), false),
        };
        Ok(Plan {
            command,
            ids: frames.iter().map(|f| f.id()).collect(),
            paths: frames.iter().map(|f| folder.frame_path(f)).collect(),
            frames: frames.iter().map(|&f| f.clone()).collect(),
            settings,
            develop_settings,
            reader,
            resolved,
            developed: None,
            cache: session.cache_dir()?,
            mask_ref: defect_mask_ref(project).cloned(),
            mask: None,
            detected: None,
            previews: Vec::new(),
            quality: Quality::Preview,
            chosen_master: project.chosen_master,
        })
    }

    /// The plan reading RAW frames with `quality`'s demosaic.
    pub(crate) fn with_quality(mut self, quality: Quality) -> Plan {
        self.quality = quality;
        self
    }

    /// The enabled frames, in the project's order: the `i` of [`Plan::read`].
    pub(crate) fn ids(&self) -> &[FrameId] {
        &self.ids
    }

    /// What the `i`-th frame is read from, for the keys of what is made from it: its file's contents, the develop
    /// settings and the defect mask, as its preview's key says them ([`preview_key`]).
    pub(crate) fn frame_key(&self, i: usize) -> Result<String, CommandError> {
        let frame = self.frames.get(i).ok_or_else(|| self.internal())?;
        Ok(preview_key(frame, &self.develop_settings, self.reader.develop(), self.mask_ref.as_ref())?)
    }

    /// What RAW frames are developed with, for the same keys: the stack's development when the project holds it,
    /// hashed, or "unresolved" when this job resolves it on the first RAW frame it reads.
    pub(crate) fn develop_key(&self) -> Result<String, CommandError> {
        match (self.resolved, self.reader.develop()) {
            (true, Some(develop)) => {
                let bytes = serde_json::to_vec(&(develop.settings(), develop.resolved()))
                    .map_err(|source| florastack_project::ProjectError::Data { what: "resolved development", source })?;
                Ok(format!("resolved {}", florastack_project::ContentHash::of(&bytes)))
            }
            _ => Ok("unresolved".to_owned()),
        }
    }

    /// Reads the project's defect mask, if it has one, for [`Plan::read`] to inpaint; never detects one.
    pub(crate) fn load_mask(&mut self) -> Result<(), CommandError> {
        if let Some(reference) = &self.mask_ref {
            self.mask = Some(read_defect_mask(&self.cache, reference)?);
        }
        Ok(())
    }

    /// How many frames the job reads.
    pub(crate) fn frame_count(&self) -> usize {
        self.ids.len()
    }

    /// The stack's development, when this job resolved it, and the frame it was resolved on.
    pub(crate) fn resolved_develop(&self) -> Option<(FrameId, &RawDevelop)> {
        match (self.resolved, self.developed, self.reader.develop()) {
            (false, Some(frame), Some(develop)) => Some((frame, develop)),
            _ => None,
        }
    }

    fn internal(&self) -> CommandError {
        CommandError::Internal { command: self.command.to_owned() }
    }

    /// Whether this job detects a defect mask before aligning: the settings ask for one and the project has none.
    fn detects(&self) -> bool {
        self.settings.detect_defects && self.mask_ref.is_none() && self.ids.len() >= MIN_DETECTION_FRAMES
    }

    /// Reads and develops the `i`-th frame, without inpainting it.
    pub(crate) fn read_unmasked(&mut self, i: usize) -> Result<Image<f32>, CommandError> {
        let (Some(&id), Some(path)) = (self.ids.get(i), self.paths.get(i)) else { return Err(self.internal()) };
        let bytes = florastack_core::fs::read(path)
            .map_err(|source| ProjectDataError::from(florastack_project::ProjectError::Read { path: path.clone(), source }))?;
        let frame = self.frames.get(i).ok_or_else(|| self.internal())?;
        if florastack_project::ContentHash::of(&bytes) != frame.hash {
            return Err(CommandError::Unavailable {
                command: self.command.to_owned(),
                reason: format!("{} changed since it was added: remove and add the frame again before processing", path.display()),
            });
        }
        let had = self.reader.develop().is_some();
        let frame = self.reader.read(&bytes, self.quality).map_err(|source| ProjectDataError::ReadFrame { path: path.clone(), source })?;
        if !had && self.reader.develop().is_some() {
            self.developed = Some(id);
        }
        Ok(frame.image)
    }

    /// Reads and develops the `i`-th frame, with the stack's defects inpainted.
    pub(crate) fn read(&mut self, i: usize) -> Result<Image<f32>, CommandError> {
        let mut image = self.read_unmasked(i)?;
        if let Some(mask) = &self.mask {
            inpaint(&mut image, mask).map_err(|e| self.frame_error(i, e))?;
        }
        Ok(image)
    }

    /// An error about the `i`-th frame's size, as the user can act on it.
    pub(crate) fn frame_error(&self, i: usize, e: AlignError) -> CommandError {
        let (id, path) = (self.ids.get(i).map_or_else(String::new, ToString::to_string), self.paths.get(i).map(|p| p.display().to_string()));
        let path = path.unwrap_or_default();
        match e {
            AlignError::FrameSize { width, height, expected_width, expected_height, .. } => CommandError::Unavailable {
                command: self.command.to_owned(),
                reason: format!(
                    "{id} ({path}) is {width}x{height} pixels, but the stack's frames are {expected_width}x{expected_height}: frames must all have the same size, so disable it with `project.setFramesEnabled`"
                ),
            },
            AlignError::MaskSize { width, height, frame_width, frame_height } => CommandError::Unavailable {
                command: self.command.to_owned(),
                reason: format!(
                    "the defect mask is {width}x{height} pixels, but {id} ({path}) is {frame_width}x{frame_height}: import a mask of the frames' size with `defects.import`, or remove it with `defects.clear`"
                ),
            },
            other => other.into(),
        }
    }

    /// Reads the project's defect mask, or detects one when [`Plan::detects`] and stores it.
    fn defects(&mut self, ctx: &JobContext) -> Result<(), CommandError> {
        if let Some(reference) = &self.mask_ref {
            self.mask = Some(read_defect_mask(&self.cache, reference)?);
            return Ok(());
        }
        if !self.detects() {
            return Ok(());
        }
        let picked = detection_frames(self.ids.len());
        let mut detector: Option<DefectDetector> = None;
        for (done, &i) in picked.iter().enumerate() {
            ctx.checkpoint()?;
            let image = self.read_unmasked(i)?;
            let d = match &mut detector {
                Some(d) => d,
                empty => empty.insert(DefectDetector::new(image.width(), image.height())?),
            };
            d.add(&image, ctx).map_err(|e| self.frame_error(i, e))?;
            ctx.step(done as u64 + 1, picked.len() as u64)?;
        }
        let mask = detector.ok_or_else(|| self.internal())?.finish()?;
        let reference = store_defect_mask(&self.cache, &mask, MaskSource::Detected)?;
        self.detected = Some((reference, MaskSummary::of(&mask, MaskSource::Detected)));
        self.mask = Some(mask);
        Ok(())
    }

    /// Reads the `i`-th frame, inpainted, and prepares it for the aligner.
    fn load(&mut self, i: usize, with: &Preparer) -> Result<(Image<f32>, PreparedFrame), CommandError> {
        let image = self.read(i)?;
        let ready = with.prepare(&image).map_err(|e| self.frame_error(i, e))?;
        Ok((image, ready))
    }

    /// Aligns the frames in the order `positions` gives (`positions[k]` is the index in `ids` of the frame at position
    /// `k`), from their middle frame, reading each one in the aligner's order, inpainted; with `previews`, writes
    /// each frame's preview too. While a frame is aligned, the next one is read and prepared beside it
    /// (`rayon::join`, as stacking reads its frames, `stack::each`): two frames are in memory at most. With a single
    /// thread nothing would overlap, so each frame is read once the one before is aligned.
    fn align(&mut self, ctx: &JobContext, positions: &[usize], settings: &AlignSettings, previews: bool) -> Result<StackAlignment, CommandError> {
        let n = positions.len();
        let mut aligner = StackAligner::new(settings, n, n / 2)?;
        aligner.set_defects(self.mask.clone());
        let with = aligner.preparer();
        let order: Vec<usize> =
            aligner.order().iter().map(|&k| positions.get(k).copied().ok_or_else(|| self.internal())).collect::<Result<_, _>>()?;
        let overlap = rayon::current_num_threads() > 1;
        let mut next = None;
        for (at, &i) in order.iter().enumerate() {
            ctx.checkpoint()?;
            let (image, ready) = match next.take() {
                Some(frame) => frame,
                None => self.load(i, &with)?,
            };
            match order.get(at + 1) {
                Some(&following) if overlap => {
                    let (done, read) = rayon::join(|| aligner.add_prepared(ready, ctx).map(drop), || self.load(following, &with));
                    // This frame's error first: it is what the user would have met without reading ahead.
                    done.map_err(|e| self.frame_error(i, e))?;
                    next = Some(read?);
                }
                _ => aligner.add_prepared(ready, ctx).map(drop).map_err(|e| self.frame_error(i, e))?,
            }
            if previews {
                self.write_preview(i, &image)?;
            }
        }
        Ok(aligner.finish()?)
    }

    /// Writes the preview of the `i`-th frame, read as `image`, for the commit to record.
    fn write_preview(&mut self, i: usize, image: &Image<f32>) -> Result<(), CommandError> {
        let frame = self.frames.get(i).ok_or_else(|| self.internal())?;
        let mask = self.mask_ref.as_ref().or(self.detected.as_ref().map(|(r, _)| r));
        let key = preview_key(frame, &self.develop_settings, self.reader.develop(), mask)?;
        let reference = write_frame_preview(&self.cache, frame.id(), image, key)?;
        self.previews.push((frame.id(), reference));
        Ok(())
    }

    /// Reads the frames from the `from`-th on, inpainted, as alignment turned off uses them (as shot): checks that
    /// each has the size `size`, or the first one read's when that is `None`, and writes its preview. Returns that size.
    fn read_as_shot(&mut self, ctx: &JobContext, from: usize, size: Option<(usize, usize)>) -> Result<(usize, usize), CommandError> {
        let mut size = size;
        let count = self.ids.len();
        for i in from..count {
            ctx.checkpoint()?;
            let image = self.read(i)?;
            let (width, height) = (image.width(), image.height());
            match size {
                Some((expected_width, expected_height)) if (width, height) != (expected_width, expected_height) => {
                    return Err(self.frame_error(i, AlignError::FrameSize { index: i, width, height, expected_width, expected_height }));
                }
                Some(_) => {}
                None => size = Some((width, height)),
            }
            self.write_preview(i, &image)?;
            ctx.step((i - from) as u64 + 1, (count - from) as u64)?;
        }
        size.ok_or_else(|| self.internal())
    }

    /// The commit of a run that aligned the frames `ids` (in that order) as `alignment`: records it, with the frames
    /// put in that order first when `sort`, the stack's development when this job resolved it, the defect mask when it
    /// detected one, and the frames' previews, aligned onto the canvas the settings frame the output with.
    fn commit(self, ids: Vec<FrameId>, alignment: &StackAlignment, sort: bool) -> Result<Commit<Aligned>, CommandError> {
        let chosen = self.chosen_master.and_then(|m| ids.iter().position(|&i| i == m));
        let (rebased, order) = order_stack_on(alignment, &self.settings, chosen)?;
        let master_chosen = chosen == Some(rebased.master);
        let id = |i: usize| ids.get(i).copied();
        let summary = Aligned {
            master: id(rebased.master).ok_or_else(|| self.internal())?,
            master_chosen,
            narrow_end: order.narrow,
            start: order.start,
            order: order.frames.iter().filter_map(|&i| id(i)).collect(),
            out_of_focus: flagged(&rebased, &ids, |f| f.flags.contains(&Flag::OutOfFocus)),
            moved: flagged(&rebased, &ids, |f| f.flags.contains(&Flag::Moved)),
            off_trend: flagged(&rebased, &ids, |f| f.flags.contains(&Flag::OffTrend)),
            rejected: flagged(&rebased, &ids, |f| f.status == Status::Rejected),
            defects: self.detected.as_ref().map(|(_, s)| s.clone()),
            frame_order: None,
            out_of_order: frames_out_of_place(&rebased).into_iter().filter_map(id).collect(),
            reordered: false,
            as_shot: !self.settings.enabled,
        };
        let made = made_from(&self.develop_settings, self.reader.develop(), self.mask_ref.as_ref().or(self.detected.as_ref().map(|(r, _)| r)))?;
        let develop = match self.resolved_develop() {
            Some((reference, develop)) => Some(develop_record(reference, develop)?),
            None => None,
        };
        // The aligned previews, on the canvas of the framing the settings choose; none when the frames can't be framed so.
        let narrow = order.narrow_frame.filter(|&i| rebased.frames.get(i).is_some_and(|f| f.status != Status::Rejected));
        let canvas = rebased.canvas(self.settings.framing, narrow).ok();
        let mut previews = Vec::with_capacity(self.previews.len());
        for (frame, preview) in self.previews {
            let aligned = match (&canvas, ids.iter().position(|&i| i == frame).and_then(|i| rebased.frames.get(i))) {
                (Some(canvas), Some(f)) => {
                    Some(write_aligned_preview(&self.cache, frame, &preview, (rebased.width, rebased.height), &f.transform, canvas)?)
                }
                _ => None,
            };
            previews.push(Edit::SetPreviews { frame, preview: Some(preview), aligned_preview: aligned });
        }
        // Each aligned frame's motion map, in the cache; the frames without one (the master, the rejected ones, the
        // frames not in the run) lose any they had.
        let mut motions = Vec::new();
        for (f, &id) in rebased.frames.iter().zip(&ids) {
            if let Some(motion) = &f.motion {
                motions.push((id, write_motion_map(&self.cache, id, motion)?));
            }
        }
        let detected = self.detected.map(|(r, _)| r);
        let settings = self.settings;
        Ok(commit(move |session: &mut Session| {
            let project = session.project()?;
            let mut edits = Vec::new();
            let mut summary = summary;
            if sort {
                // The enabled frames take the places that enabled frames had, in their new order.
                let enabled: BTreeSet<FrameId> = ids.iter().copied().collect();
                let mut sorted = ids.iter().copied();
                let now: Vec<FrameId> = project.frames.iter().map(Frame::id).collect();
                let new: Vec<FrameId> = now.iter().map(|&f| if enabled.contains(&f) { sorted.next().unwrap_or(f) } else { f }).collect();
                if new != now {
                    edits.push(Edit::SetFrameOrder(new.clone()));
                }
                summary.frame_order = Some(new);
            }
            edits.push(alignment_edit(project, &ids, &rebased, &order, &settings, Some(made), master_chosen)?);
            if let Some(develop) = develop {
                edits.push(Edit::SetDevelop(Some(develop)));
            }
            if let (Some(map), Some(name)) = (detected, defects_map()) {
                edits.push(Edit::SetProjectMap { name, map: Some(map) });
            }
            edits.extend(previews);
            if let Some(name) = motion_map() {
                for frame in &project.frames {
                    let map = motions.iter().find(|(id, _)| *id == frame.id()).map(|(_, r)| r.clone());
                    if frame.maps.get(&name) != map.as_ref() {
                        edits.push(Edit::SetFrameMap { frame: frame.id(), name: name.clone(), map });
                    }
                }
            }
            session.apply(Edit::Batch(edits))?;
            Ok(summary)
        }))
    }
}

/// The ids of the frames of `alignment` (whose ids are `ids`) for which `f` holds.
fn flagged(alignment: &StackAlignment, ids: &[FrameId], f: impl Fn(&florastack_align::FrameAlignment) -> bool) -> Vec<FrameId> {
    alignment.frames.iter().zip(ids).filter(|(a, _)| f(a)).map(|(_, &id)| id).collect()
}

/// What aligning did.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Aligned {
    /// The frame the others are aligned to, which the output is framed on.
    master: FrameId,
    /// Whether the master is the frame chosen with `align.setMaster`: false when none was, or that frame isn't
    /// enabled or was rejected, and the processing order chose the master.
    master_chosen: bool,
    /// The end of the stack with the narrower field of view, when the frames' scales tell.
    narrow_end: Option<End>,
    /// The end the stack is processed from.
    start: End,
    /// The aligned frames, in the order the stack is processed.
    order: Vec<FrameId>,
    /// The frames with no in-focus detail: flagged for you to disable.
    out_of_focus: Vec<FrameId>,
    /// The frames in which part of the subject moved against their neighbor: `filmstrip.list` shows where.
    moved: Vec<FrameId>,
    /// The frames whose shift, scale or rotation is far from what their neighbors' predict, on a stack that otherwise
    /// changes smoothly: out of the order of focus, knocked, or aligned wrong. Flagged for you to look at.
    off_trend: Vec<FrameId>,
    /// The frames whose alignment couldn't be trusted, and keep their neighbor's (`align.info` says why).
    rejected: Vec<FrameId>,
    /// The defect mask this run detected and inpainted, when the settings asked for one (`detect_defects`) and the
    /// project had none.
    #[serde(skip_serializing_if = "Option::is_none")]
    defects: Option<MaskSummary>,
    /// After sorting by scale: the project's frame order now.
    #[serde(skip_serializing_if = "Option::is_none")]
    frame_order: Option<Vec<FrameId>>,
    /// The frames whose magnification doesn't fit their place in the stack: the stack isn't in the order of focus,
    /// and narrow framing may keep the field of view of a frame that isn't the narrowest. `align.sortByScale` puts
    /// them in order.
    out_of_order: Vec<FrameId>,
    /// Whether the stored alignment was only ordered again, no frame read: the processing order's settings alone had
    /// changed since it was made.
    reordered: bool,
    /// Whether alignment is turned off (the `enabled` setting), and the frames are used as shot: every transform is
    /// the identity and every gain 1.
    as_shot: bool,
}

/// What an alignment job reads, and its commit changes: the frame list, the development, the alignment (with the
/// defect mask) and the previews.
fn locks() -> Aspects {
    Aspects::FRAMES.union(Aspects::DEVELOP).union(Aspects::ALIGN)
}

/// The stages of an alignment job: finding the defects when it detects them, then the passes it names.
fn stages(plan: &Plan, passes: &'static [(Stage, f32)]) -> Vec<(Stage, f32)> {
    let mut stages = Vec::with_capacity(passes.len() + 1);
    if plan.detects() {
        stages.push((Stage::FindingDustAndHotPixels, 0.3));
    }
    stages.extend(passes.iter().copied());
    stages
}

/// The job that orders the stored run again instead of aligning, when that is all `align.run` has to do: the run is
/// of the enabled frames, in their order, and only the processing order's settings changed since
/// (`Stale::Order`). The aligned previews are made again from the frames' previews, on the canvas the new master
/// gives.
fn reorder(session: &Session) -> Result<Option<JobPlan<Aligned>>, CommandError> {
    reorder_job(session, session.project()?, Vec::new(), |aligned| aligned)
}

/// [`reorder`] for `project`, the open project or what it would be once `first` (edits made before, in the same undo
/// step) is made; `outcome` makes the job's result from what ordering did.
fn reorder_job<T: Serialize + Send + 'static>(
    session: &Session,
    project: &Project,
    first: Vec<Edit>,
    outcome: impl FnOnce(Aligned) -> T + Send + 'static,
) -> Result<Option<JobPlan<T>>, CommandError> {
    let Some(stored) = stored_alignment(project)? else { return Ok(None) };
    let enabled: Vec<FrameId> = project.frames.iter().filter(|f| f.enabled).map(Frame::id).collect();
    if stale_alignment(project, &stored)? != [Stale::Order] || stored.stack_order().as_ref() != Some(&enabled) {
        return Ok(None);
    }
    let settings = align_settings(project)?;
    let Some(reordered) = reorder_edit(project, &stored, &settings)? else { return Ok(None) };
    let (rebased, order, ids) = (reordered.alignment, reordered.order, reordered.ids);
    let id = |i: usize| ids.get(i).copied();
    let summary = Aligned {
        master: id(rebased.master).ok_or_else(|| CommandError::Internal { command: "align.run".to_owned() })?,
        master_chosen: chosen_master(project, &ids) == Some(rebased.master),
        narrow_end: order.narrow,
        start: order.start,
        order: order.frames.iter().filter_map(|&i| id(i)).collect(),
        out_of_focus: flagged(&rebased, &ids, |f| f.flags.contains(&Flag::OutOfFocus)),
        moved: flagged(&rebased, &ids, |f| f.flags.contains(&Flag::Moved)),
        off_trend: flagged(&rebased, &ids, |f| f.flags.contains(&Flag::OffTrend)),
        rejected: flagged(&rebased, &ids, |f| f.status == Status::Rejected),
        defects: None,
        frame_order: None,
        out_of_order: frames_out_of_place(&rebased).into_iter().filter_map(id).collect(),
        reordered: true,
        as_shot: !settings.enabled,
    };
    let narrow = order.narrow_frame.filter(|&i| rebased.frames.get(i).is_some_and(|f| f.status != Status::Rejected));
    let canvas = rebased.canvas(settings.framing, narrow).ok();
    let previews: Vec<(FrameId, Option<CacheRef>)> =
        project.frames.iter().filter(|f| ids.contains(&f.id())).map(|f| (f.id(), f.preview.clone())).collect();
    let cache = session.cache_dir()?;
    let edit = reordered.edit;
    let job = JobPlan::new(move |ctx| {
        let mut edits = first;
        edits.push(edit);
        for (frame, preview) in previews {
            ctx.checkpoint()?;
            let Some(preview) = preview else { continue };
            let aligned = match (&canvas, ids.iter().position(|&i| i == frame).and_then(|i| rebased.frames.get(i))) {
                (Some(canvas), Some(f)) => {
                    Some(write_aligned_preview(&cache, frame, &preview, (rebased.width, rebased.height), &f.transform, canvas)?)
                }
                _ => None,
            };
            edits.push(Edit::SetPreviews { frame, preview: Some(preview), aligned_preview: aligned });
        }
        Ok(commit(move |session: &mut Session| {
            session.apply(Edit::Batch(edits))?;
            Ok(outcome(summary))
        }))
    });
    Ok(Some(job.stages(&[(Stage::OrderingTheStack, 1.0)]).locks(locks())))
}

/// Which frame to make the master.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct MasterParams {
    /// The frame to make the master, or `null` to let the processing order choose it again (the frame at the stack's
    /// narrow end, by default).
    frame: Option<FrameId>,
}

impl Params for MasterParams {}

/// What choosing the master did.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct MasterSet {
    /// The frame chosen to be the master, if any.
    chosen_master: Option<FrameId>,
    /// The master of the project's alignment now, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    master: Option<FrameId>,
    /// Whether the stored alignment was rebased onto the new master, no frame read. False when the project has no
    /// alignment that fits it otherwise: the choice then applies when the stack is next aligned.
    reordered: bool,
}

fn set_master(session: &Session, p: MasterParams) -> Result<JobPlan<MasterSet>, CommandError> {
    let project = session.project()?;
    if let Some(id) = p.frame {
        let frame = project.frame(id).ok_or_else(|| CommandError::NotFound { what: id.to_string() })?;
        if !frame.enabled {
            return Err(session.unavailable(format!("{id} isn't enabled: enable it with `project.setFramesEnabled` before making it the master")));
        }
        if crate::project::frame_report(frame).is_some_and(|r| r.status == Status::Rejected) {
            return Err(session.unavailable(format!(
                "{id} was rejected by alignment, and has only its neighbor's transform: it can't be the master until it aligns"
            )));
        }
    }
    let first = if project.chosen_master == p.frame { Vec::new() } else { vec![Edit::SetChosenMaster(p.frame)] };
    let mut next = project.clone();
    next.chosen_master = p.frame;
    let chosen = p.frame;
    if let Some(job) =
        reorder_job(session, &next, first.clone(), move |aligned| MasterSet { chosen_master: chosen, master: Some(aligned.master), reordered: true })?
    {
        return Ok(job);
    }
    let master = project.alignment.as_ref().map(|a| a.master);
    Ok(JobPlan::new(move |_| {
        Ok(commit(move |session: &mut Session| {
            if !first.is_empty() {
                session.apply(Edit::Batch(first))?;
            }
            Ok(MasterSet { chosen_master: chosen, master, reordered: false })
        }))
    })
    .stages(&[(Stage::ChoosingTheMaster, 1.0)])
    .locks(locks()))
}

fn run(session: &Session, _: NoParams) -> Result<JobPlan<Aligned>, CommandError> {
    if let Some(job) = reorder(session)? {
        return Ok(job);
    }
    let mut plan = Plan::new(session, "align.run", 1)?;
    if !plan.settings.enabled {
        return Ok(as_shot(plan));
    }
    let stages = stages(&plan, &[(Stage::AligningFrames, 1.0)]);
    let job = JobPlan::new(move |ctx| {
        let mut stage = 0;
        if plan.detects() {
            ctx.stage(stage);
            stage += 1;
        }
        plan.defects(ctx)?;
        ctx.stage(stage);
        let positions: Vec<usize> = (0..plan.ids.len()).collect();
        let settings = plan.settings.clone();
        let alignment = plan.align(ctx, &positions, &settings, true)?;
        let ids = plan.ids.clone();
        plan.commit(ids, &alignment, false)
    });
    Ok(job.stages(&stages).locks(locks()))
}

/// `align.run` with alignment turned off: reads every frame, to check that they all have the same size and to write
/// their previews, and records them as shot (`StackAlignment::as_shot`), ordered and framed as any run is.
fn as_shot(mut plan: Plan) -> JobPlan<Aligned> {
    let stages = stages(&plan, &[(Stage::CheckingFrames, 1.0)]);
    let job = JobPlan::new(move |ctx| {
        let mut stage = 0;
        if plan.detects() {
            ctx.stage(stage);
            stage += 1;
        }
        plan.defects(ctx)?;
        ctx.stage(stage);
        let (width, height) = plan.read_as_shot(ctx, 0, None)?;
        let alignment = StackAlignment::as_shot(plan.ids.len(), 0, width, height)?;
        let ids = plan.ids.clone();
        plan.commit(ids, &alignment, false)
    });
    job.stages(&stages).locks(locks())
}

/// What a watch job's capture has aligned so far: the frames, in order, with the aligner that extends them, or with
/// their size when alignment is turned off and they are used as shot.
#[cfg(not(target_arch = "wasm32"))]
enum Capture {
    Aligning(Vec<FrameId>, Box<StackAligner>),
    AsShot(Vec<FrameId>, (usize, usize)),
}

#[cfg(not(target_arch = "wasm32"))]
impl Capture {
    fn ids(&self) -> &[FrameId] {
        match self {
            Capture::Aligning(ids, _) | Capture::AsShot(ids, _) => ids,
        }
    }
}

/// An additional command installed only in a watch job's private engine. Its registry owns the capture state,
/// so independent captures never share a chain. Project changes still use the same alignment commit as `align.run`.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn capture_spec() -> CommandSpec {
    use std::sync::{Arc, Mutex};
    let capture: Arc<Mutex<Option<Capture>>> = Arc::new(Mutex::new(None));
    CommandSpec::job(
        Meta::new("watch.align", "Align arriving frames", "Extends this capture's alignment with its newly ingested frames.").undoable(),
        Lane::Heavy,
        move |session, _: NoParams| {
            let mut plan = Plan::new(session, "watch.align", 1)?;
            let capture = capture.clone();
            Ok(JobPlan::new(move |ctx| {
                let mut guard = capture.lock().map_err(|_| plan.internal())?;
                let mut state = guard.take();
                // A capture of other frames, or made with alignment on and now off or the other way, starts again.
                let fits = |state: &Capture| plan.ids.starts_with(state.ids()) && matches!(state, Capture::AsShot(..)) != plan.settings.enabled;
                if state.as_ref().is_some_and(|state| !fits(state)) {
                    state = None;
                }
                plan.load_mask()?;
                if !plan.settings.enabled {
                    let (from, size) = match state {
                        Some(Capture::AsShot(ids, size)) => (ids.len(), Some(size)),
                        _ => (0, None),
                    };
                    let (width, height) = plan.read_as_shot(ctx, from, size)?;
                    let ids = plan.ids.clone();
                    let alignment = StackAlignment::as_shot(ids.len(), 0, width, height)?;
                    *guard = Some(Capture::AsShot(ids.clone(), (width, height)));
                    return plan.commit(ids, &alignment, false);
                }
                let (mut ids, mut aligner) = match state {
                    Some(Capture::Aligning(ids, aligner)) => (ids, aligner),
                    _ => (Vec::new(), Box::new(StackAligner::new(&plan.settings, 1, 0)?)),
                };
                aligner.set_defects(plan.mask.clone());
                for i in ids.len()..plan.ids.len() {
                    ctx.checkpoint()?;
                    let image = plan.read(i)?;
                    if ids.is_empty() {
                        aligner.add(&image, ctx)?;
                    } else {
                        aligner.append(&image, ctx)?;
                    }
                    let frame = plan.frames.get(i).ok_or_else(|| plan.internal())?;
                    let preview = write_frame_preview(&plan.cache, frame.id(), &image, plan.frame_key(i)?)?;
                    plan.previews.push((frame.id(), preview));
                    ids.push(frame.id());
                }
                let alignment = aligner.snapshot()?;
                *guard = Some(Capture::Aligning(ids.clone(), aligner));
                plan.commit(ids, &alignment, false)
            })
            .stages(&[(Stage::AligningArrivingFrames, 1.0)])
            .locks(locks()))
        },
    )
}

/// The order by scale of the enabled frames (`ids`, in the project's order), from the alignment the project holds,
/// when that has it: a run of exactly these frames, in this order, that still fits the project (but for its
/// processing order, which changes no scale), made with scale corrected and no frame rejected, since a rejected
/// frame has its reference's scale and not its own. An error when those scales differ too little to sort by.
fn known_order(session: &Session, ids: &[FrameId]) -> Result<Option<Vec<usize>>, CommandError> {
    let project = session.project()?;
    let Some(stored) = stored_alignment(project)? else { return Ok(None) };
    let fits = stale_alignment(project, &stored)?.iter().all(|s| *s == Stale::Order);
    let whole = stored.frames.iter().all(|f| f.report.as_ref().is_some_and(|r| r.status != Status::Rejected));
    if !fits || !whole || !stored.settings.scale || stored.frames.iter().map(|f| f.frame).ne(ids.iter().copied()) {
        return Ok(None);
    }
    let (w, h) = (stored.report.width, stored.report.height);
    let scales: Option<Vec<f64>> = stored.frames.iter().map(|f| Similarity::from_affine(&f.alignment.transform, w, h).map(|s| s.scale)).collect();
    let Some(scales) = scales else { return Ok(None) };
    Ok(Some(order_of_scales(&scales, w, h)?))
}

fn sort_by_scale(session: &Session, _: NoParams) -> Result<JobPlan<Aligned>, CommandError> {
    let mut plan = Plan::new(session, "align.sortByScale", 2)?;
    if !plan.settings.enabled {
        return Err(session.unavailable(
            "sorting by scale measures each frame's magnification by aligning it, and alignment is turned off: turn it on with `align.set` (`enabled`), or order the frames by hand with `project.moveFrames`",
        ));
    }
    let known = known_order(session, &plan.ids)?;
    let passes: &[(Stage, f32)] =
        if known.is_some() { &[(Stage::AligningFrames, 1.0)] } else { &[(Stage::MeasuringScales, 0.5), (Stage::AligningFrames, 0.5)] };
    let stages = stages(&plan, passes);
    let job = JobPlan::new(move |ctx| {
        let mut stage = 0;
        if plan.detects() {
            ctx.stage(stage);
            stage += 1;
        }
        plan.defects(ctx)?;
        ctx.stage(stage);
        let order = if let Some(order) = known {
            order
        } else {
            let present: Vec<usize> = (0..plan.ids.len()).collect();
            let measured = plan.align(ctx, &present, &measuring_settings(&plan.settings), false)?;
            stage += 1;
            ctx.stage(stage);
            scale_order(&measured)?
        };
        let settings = plan.settings.clone();
        let alignment = plan.align(ctx, &order, &settings, true)?;
        let ids: Vec<FrameId> = order.iter().filter_map(|&i| plan.ids.get(i).copied()).collect();
        plan.commit(ids, &alignment, true)
    });
    Ok(job.stages(&stages).locks(locks()))
}

/// The stack's alignment.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Info {
    /// Whether the project holds an alignment run.
    aligned: bool,
    /// The framing the settings choose.
    framing: Framing,
    /// The frame chosen to be the master with `align.setMaster`, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    chosen_master: Option<FrameId>,
    /// The run, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    run: Option<RunInfo>,
}

/// An alignment run.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct RunInfo {
    /// The frame the others are aligned to.
    master: FrameId,
    /// Whether it is the frame chosen with `align.setMaster`, rather than the one the processing order gives.
    master_chosen: bool,
    /// The frames' size, in pixels, which the transforms are in.
    width: usize,
    height: usize,
    /// The end with the narrower field of view, when the frames' scales tell.
    narrow_end: Option<End>,
    /// The end the stack is processed from.
    start: End,
    /// The run's frames, in the order the stack is processed.
    order: Vec<FrameId>,
    /// The settings it ran with.
    settings: AlignSettings,
    /// Why the run no longer fits the project, if it doesn't: `frames` (an enabled frame isn't in it, or its frames
    /// stand in another order now), `settings` (the alignment settings changed, beyond the framing), `develop` (the
    /// develop settings changed) or `defects` (another defect mask), for which `align.run` aligns again; or `order`
    /// (only the processing order's settings changed), for which it orders this run again. Empty when it fits.
    stale: Vec<Stale>,
    /// The frames whose magnification doesn't fit their place in the stack, which `align.sortByScale` would move.
    out_of_order: Vec<FrameId>,
    /// The output each framing gives.
    framings: Vec<FramingInfo>,
    /// The run's frames, in the project's frame order.
    frames: Vec<AlignedFrameInfo>,
}

/// The output a framing gives: its size and where it lies on the master frame, or why the frames can't be framed so.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct FramingInfo {
    framing: Framing,
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<usize>,
    /// From the output's pixels to the master frame's, as the rows of an affine transform `[[a, b, c], [d, e, f]]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    to_master: Option<[[f64; 3]; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// A frame's alignment.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct AlignedFrameInfo {
    frame: FrameId,
    /// From the master's pixels to this frame's, as the rows of an affine transform.
    transform: [[f64; 3]; 2],
    /// The transform's terms: the magnification relative to the master (above 1 when this frame shows the scene
    /// larger), the rotation in degrees and the shift in pixels, about the frame's center.
    #[serde(skip_serializing_if = "Option::is_none")]
    scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rotation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shift: Option<[f64; 2]>,
    /// The gain that matches its brightness to the master's.
    gain: f64,
    /// The gains, red, green and blue, that match its color to the master's on top of `gain`, when white balance was
    /// corrected.
    #[serde(skip_serializing_if = "Option::is_none")]
    white_balance: Option<[f64; 3]>,
    /// How well it matched its neighbor, from 0 to 1.
    score: f64,
    /// Aligned, rejected or the master (none when the project has no report for it).
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<Status>,
    flags: Vec<Flag>,
    /// The share of the stack's in-focus detail on which it is among the sharpest, when it could be told.
    #[serde(skip_serializing_if = "Option::is_none")]
    sharp_fraction: Option<f64>,
    /// The frame it was aligned to.
    #[serde(skip_serializing_if = "Option::is_none")]
    reference: Option<FrameId>,
    /// What moved in it against that frame: a score, the largest displacement and the regions, in frame pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    motion: Option<FrameMotion>,
}

fn info(session: &Session, _: NoParams) -> Result<Info, CommandError> {
    let project = session.project()?;
    let framing = align_settings(project)?.framing;
    let chosen_master = project.chosen_master;
    let Some(stored) = stored_alignment(project)? else { return Ok(Info { aligned: false, framing, chosen_master, run: None }) };
    let (w, h) = (stored.report.width, stored.report.height);
    let framings = Framing::ALL
        .into_iter()
        .map(|framing| match stored.canvas(framing) {
            Ok(c) => FramingInfo { framing, width: Some(c.width), height: Some(c.height), to_master: Some(c.to_master.m), error: None },
            Err(e) => FramingInfo { framing, width: None, height: None, to_master: None, error: Some(e.to_string()) },
        })
        .collect();
    let frames = stored
        .frames
        .iter()
        .map(|f| {
            let terms = Similarity::from_affine(&f.alignment.transform, w, h);
            let report = f.report.as_ref();
            AlignedFrameInfo {
                frame: f.frame,
                transform: f.alignment.transform.m,
                scale: terms.map(|t| t.scale),
                rotation: terms.map(|t| t.rotation_deg),
                shift: terms.map(|t| [t.shift_x, t.shift_y]),
                gain: f.alignment.brightness_gain,
                white_balance: f.alignment.white_balance,
                score: f.alignment.quality,
                status: report.map(|r| r.status),
                flags: report.map(|r| r.flags.clone()).unwrap_or_default(),
                sharp_fraction: report.and_then(|r| r.sharp_fraction),
                reference: report.and_then(|r| r.reference),
                motion: report.and_then(|r| r.motion.clone()),
            }
        })
        .collect();
    let run = RunInfo {
        master: stored.master,
        master_chosen: stored.report.chosen_master,
        width: w,
        height: h,
        narrow_end: stored.report.narrow_end,
        start: stored.report.start,
        order: stored.report.order.clone(),
        settings: stored.settings.clone(),
        stale: stale_alignment(project, &stored)?,
        out_of_order: stored.out_of_order(),
        framings,
        frames,
    };
    Ok(Info { aligned: true, framing, chosen_master, run: Some(run) })
}
