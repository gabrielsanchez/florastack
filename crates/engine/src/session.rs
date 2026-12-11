//! The engine's state: the open project with its folder and undo history, the jobs, and the settings of the host
//! (where temporary projects go, which trash to use). Commands receive it ([`Session`]); it is the only place the
//! project changes, through [`Session::apply`].

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use florastack_project::{Aspects, CacheDir, Edit, MoveFailed, Project, ProjectFolder, Trash};

use crate::Dispatched;
use crate::compute::Compute;
use crate::error::{CommandError, Invalid};
use crate::events::{Event, ProjectEvent};
use crate::history::{History, StepList};
use crate::jobs::{Finished, JobId, Jobs, Lane};
use crate::registry::{CommandSpec, Requires, Runner, normalize};

/// The host's settings that commands use.
pub(crate) struct Host {
    pub(crate) temporary_projects: Option<PathBuf>,
    pub(crate) trash: Arc<dyn Trash + Send + Sync>,
    /// Which device stacks.
    pub(crate) compute: Compute,
    /// How stacks keep their working data: the memory they may take, and where tiles beyond it go.
    pub(crate) tiling: florastack_stack::Tiling,
    /// How much disk the frames warped for retouching may take in a project's cache (`cache.setSourceLimit`).
    pub(crate) source_limit: u64,
}

/// An open project.
struct Open {
    folder: ProjectFolder,
    project: Project,
    history: History,
}

/// The command running now, for the labels of the undo steps it makes and the names in its errors.
#[derive(Clone)]
struct Current {
    command: &'static str,
    title: &'static str,
    coalesce: Option<String>,
    /// Whether it has recorded its undo step already: its further edits join that step.
    stepped: bool,
}

/// What a command sees of the engine. See the module documentation.
pub struct Session {
    pub(crate) host: Host,
    /// User settings stay at the startup location even when the scratch cache is moved.
    pub(crate) calibration_path: Option<PathBuf>,
    open: Option<Open>,
    pub(crate) jobs: Jobs,
    current: Option<Current>,
    revision: u64,
    changed: Aspects,
    history_changed: bool,
    events: Vec<Event>,
    /// The picture `stack.threshold` showed last, which the next call removes; forgotten with the project.
    pub(crate) threshold_shown: Option<std::path::PathBuf>,
    /// The crops `filmstrip.crop` made last, which the next call removes; forgotten with the project.
    pub(crate) film_crops: Vec<std::path::PathBuf>,
    /// The latest stack preview (`stack.preview`), linear with the frames' color space and an alpha channel where
    /// frames leave pixels uncovered, for a viewer to read; dropped with the project.
    pub(crate) stack_preview: Option<std::sync::Arc<florastack_core::Image<f32>>>,
    /// The latest stack preview of each method, by its name ("average", "pyramid", "depth-map", "wavelet").
    pub(crate) stack_previews: std::collections::BTreeMap<&'static str, std::sync::Arc<florastack_core::Image<f32>>>,
    /// The frames' quarter-size copies the previews read, kept between them; dropped with the project.
    pub(crate) reduced: crate::commands::stack::SharedReduced,
    /// The depth-map method's quarter-size focus statistics the previews measured, kept between them; dropped with
    /// the project.
    pub(crate) reduced_focus: crate::commands::stack::SharedFocus,
    /// The output open for retouching (`crate::retouch`), and whether a session closed since an app last asked.
    /// How well outputs compressed with export settings (`export.measure`), by `commands::export::measure_key`;
    /// dropped with the project.
    pub(crate) export_ratios: std::collections::BTreeMap<String, f64>,
    pub(crate) retouch: Option<crate::retouch::RetouchSession>,
    pub(crate) retouch_closed: bool,
    /// The frames whose warped images retouching kept or read, the most recently used first: what eviction keeps
    /// longest (`crate::retouch`).
    pub(crate) source_use: Vec<florastack_project::FrameId>,
    /// The output open for adjusting (`crate::adjust`), and whether a session closed since an app last asked.
    pub(crate) adjust: Option<crate::adjust::AdjustSession>,
    pub(crate) adjust_closed: bool,
    /// The user's model settings (`models.json`, beside the calibration profiles), and the AI model, loaded when a
    /// selection first needs it (`commands::adjust_ai`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) models_path: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) model: crate::commands::adjust_ai::SharedModel,
    pub(crate) capture: Arc<std::sync::Mutex<florastack_capture::Devices>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) capture_preview: Arc<std::sync::Mutex<Option<tempfile::TempPath>>>,
}

/// Runs `f`, turning a panic into an error (AGENTS.md, Never crash: a last resort; the project only changes through
/// [`Project::apply`], which is all or nothing, so a panic can't leave it half changed).
pub(crate) fn guarded<T>(command: &str, f: impl FnOnce() -> Result<T, CommandError>) -> Result<T, CommandError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| {
        tracing::error!("`{command}` panicked");
        Err(CommandError::Internal { command: command.to_owned() })
    })
}

/// How long [`Session::close_project`] waits at a time for cancelled jobs to stop.
#[cfg(not(target_arch = "wasm32"))]
const STOP_POLL: Duration = Duration::from_millis(20);

impl Session {
    pub(crate) fn new(host: Host, jobs: Jobs) -> Session {
        let calibration_path = host.temporary_projects.as_ref().and_then(|p| p.parent()).map(|p| p.join("calibrations.json"));
        #[cfg(not(target_arch = "wasm32"))]
        let models_path = calibration_path.as_ref().and_then(|p| p.parent()).map(|p| p.join("models.json"));
        Session {
            host,
            calibration_path,
            open: None,
            jobs,
            current: None,
            revision: 0,
            changed: Aspects::NONE,
            history_changed: false,
            events: Vec::new(),
            threshold_shown: None,
            film_crops: Vec::new(),
            stack_preview: None,
            stack_previews: std::collections::BTreeMap::new(),
            reduced: crate::commands::stack::SharedReduced::default(),
            reduced_focus: crate::commands::stack::SharedFocus::default(),
            retouch: None,
            retouch_closed: false,
            export_ratios: std::collections::BTreeMap::new(),
            source_use: Vec::new(),
            adjust: None,
            adjust_closed: false,
            #[cfg(not(target_arch = "wasm32"))]
            models_path,
            #[cfg(not(target_arch = "wasm32"))]
            model: Arc::default(),
            capture: Arc::default(),
            #[cfg(not(target_arch = "wasm32"))]
            capture_preview: Arc::default(),
        }
    }

    fn command(&self) -> &'static str {
        self.current.as_ref().map_or("", |c| c.command)
    }

    /// An error saying that the running command can't run now, and why.
    pub fn unavailable(&self, reason: impl Into<String>) -> CommandError {
        CommandError::Unavailable { command: self.command().to_owned(), reason: reason.into() }
    }

    /// An error saying that a parameter of the running command can't be used.
    pub fn invalid(&self, field: impl Into<String>, reason: impl Into<String>) -> CommandError {
        CommandError::Invalid { command: self.command().to_owned(), source: Invalid::new(field, reason) }
    }

    fn no_project(&self) -> CommandError {
        self.unavailable("no project is open: create one with `project.new` or open one with `project.open`")
    }

    pub fn has_project(&self) -> bool {
        self.open.is_some()
    }

    /// The open project.
    pub fn project(&self) -> Result<&Project, CommandError> {
        self.open.as_ref().map(|o| &o.project).ok_or_else(|| self.no_project())
    }

    /// The open project's folder.
    pub fn folder(&self) -> Result<&ProjectFolder, CommandError> {
        self.open.as_ref().map(|o| &o.folder).ok_or_else(|| self.no_project())
    }

    /// The open project's cache, for a job's work to read and write cache files with.
    pub fn cache_dir(&self) -> Result<CacheDir, CommandError> {
        self.folder().map(|f| f.cache_dir().clone())
    }

    /// Where temporary projects go, if the host has said.
    pub fn temporary_projects(&self) -> Option<&Path> {
        self.host.temporary_projects.as_deref()
    }

    /// Where orphaned temporary projects are moved.
    pub fn trash(&self) -> &dyn Trash {
        self.host.trash.as_ref()
    }

    /// Which device stacks: the engine's preference, which jobs take when they are planned.
    pub fn compute(&self) -> Compute {
        self.host.compute
    }

    /// Changes the compute preference, for the jobs planned from now on.
    pub(crate) fn set_compute(&mut self, compute: Compute) {
        self.host.compute = compute;
    }

    /// How stacks keep their working data: the memory budget and the tile folder.
    pub fn tiling(&self) -> florastack_stack::Tiling {
        self.host.tiling.clone()
    }

    /// Changes how stacks keep their working data, for the jobs planned from now on.
    pub(crate) fn set_tiling(&mut self, tiling: florastack_stack::Tiling) {
        self.host.tiling = tiling;
    }

    /// Changes the folder of temporary projects (where orphan cleanup looks, too), for projects made from now on.
    pub(crate) fn set_temporary_projects(&mut self, folder: PathBuf) {
        self.host.temporary_projects = Some(folder);
    }

    pub fn is_dirty(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.history.is_dirty())
    }

    pub(crate) fn undo_label(&self) -> Option<&str> {
        self.open.as_ref().and_then(|o| o.history.undo_label())
    }

    pub(crate) fn redo_label(&self) -> Option<&str> {
        self.open.as_ref().and_then(|o| o.history.redo_label())
    }

    pub(crate) fn history_commands(&self) -> (Option<&'static str>, Option<&'static str>) {
        self.open.as_ref().map(|o| o.history.commands()).unwrap_or_default()
    }

    /// The undo steps, newest first, and the redo steps, next first: their labels and the commands that made them.
    pub fn history_steps(&self) -> (StepList, StepList) {
        self.open.as_ref().map(|o| o.history.steps()).unwrap_or_default()
    }

    /// What the undo and redo steps hold, in bytes, roughly (florastack-project's `Edit::weight`).
    pub fn history_bytes(&self) -> usize {
        self.open.as_ref().map_or(0, |o| o.history.weight())
    }

    /// Refuses an edit of what a running job depends on.
    fn check_locks(&self, aspects: Aspects) -> Result<(), CommandError> {
        match self.jobs.conflict(aspects) {
            Some((job, locked)) => Err(CommandError::Conflict { command: self.command().to_owned(), job: job.to_owned(), aspects: locked }),
            None => Ok(()),
        }
    }

    fn writable(&mut self) -> Result<&mut Open, CommandError> {
        let refused = match &self.open {
            None => Some(self.no_project()),
            Some(open) if open.folder.is_read_only() => Some(self.unavailable("the project was opened read-only")),
            Some(_) => None,
        };
        match (refused, self.open.as_mut()) {
            (Some(e), _) => Err(e),
            (None, Some(open)) => Ok(open),
            (None, None) => Err(CommandError::Internal { command: String::new() }),
        }
    }

    fn changed(&mut self, aspects: Aspects) {
        self.revision = self.revision.saturating_add(1);
        self.changed = self.changed.union(aspects);
        self.history_changed = true;
    }

    /// Changes the project: makes `edit`, as the running command's undo step (the first edit of a command records
    /// the step, the others join it). Refused, with nothing changed, when it touches what a running job depends on.
    pub fn apply(&mut self, edit: Edit) -> Result<(), CommandError> {
        if matches!(&edit, Edit::Batch(edits) if edits.is_empty()) {
            return Ok(());
        }
        let aspects = edit.aspects();
        self.check_locks(aspects)?;
        let current = self.current.clone().unwrap_or(Current { command: "", title: "Edit", coalesce: None, stepped: false });
        let open = self.writable()?;
        let inverse = open.project.apply(edit)?;
        if current.stepped || open.history.coalesces(current.command, current.coalesce.as_deref()) {
            open.history.merge(inverse);
        } else {
            open.history.record(current.title, current.command, inverse, current.coalesce.clone());
        }
        if let Some(c) = &mut self.current {
            c.stepped = true;
        }
        self.changed(aspects);
        Ok(())
    }

    /// Changes the project without an undo step: bookkeeping that the user didn't ask for, such as a cached result.
    /// The project needs saving after it.
    pub fn apply_system(&mut self, edit: Edit) -> Result<(), CommandError> {
        let aspects = edit.aspects();
        self.check_locks(aspects)?;
        let open = self.writable()?;
        open.project.apply(edit)?;
        open.history.system_edit();
        self.changed(aspects);
        Ok(())
    }

    /// Changes the project without an undo step and without making it need saving: what is worth keeping with the
    /// next save and no loss without one, such as the time a check of a frame's file can go by next time.
    pub(crate) fn apply_unsaved(&mut self, edit: Edit) -> Result<(), CommandError> {
        let aspects = edit.aspects();
        self.check_locks(aspects)?;
        self.writable()?.project.apply(edit)?;
        self.changed(aspects);
        Ok(())
    }

    /// Undoes the last step and returns its label.
    pub(crate) fn undo(&mut self) -> Result<String, CommandError> {
        let aspects = match self.open.as_ref().and_then(|o| o.history.undo.last()) {
            Some(step) => step.edit.aspects(),
            None if self.open.is_some() => return Err(self.unavailable("there is nothing to undo")),
            None => return Err(self.no_project()),
        };
        self.check_locks(aspects)?;
        let nothing = self.unavailable("there is nothing to undo");
        let open = self.writable()?;
        let Some(step) = open.history.take_undo() else { return Err(nothing) };
        match open.project.apply(step.edit.clone()) {
            Ok(redo) => {
                let label = step.label.clone();
                open.history.undone(step, redo);
                self.changed(aspects);
                Ok(label)
            }
            Err(e) => {
                open.history.restore_undo(step);
                Err(e.into())
            }
        }
    }

    /// Redoes the last undone step and returns its label.
    pub(crate) fn redo(&mut self) -> Result<String, CommandError> {
        let aspects = match self.open.as_ref().and_then(|o| o.history.redo.last()) {
            Some(step) => step.edit.aspects(),
            None if self.open.is_some() => return Err(self.unavailable("there is nothing to redo")),
            None => return Err(self.no_project()),
        };
        self.check_locks(aspects)?;
        let nothing = self.unavailable("there is nothing to redo");
        let open = self.writable()?;
        let Some(step) = open.history.take_redo() else { return Err(nothing) };
        match open.project.apply(step.edit.clone()) {
            Ok(undo) => {
                let label = step.label.clone();
                open.history.redone(step, undo);
                self.changed(aspects);
                Ok(label)
            }
            Err(e) => {
                open.history.restore_redo(step);
                Err(e.into())
            }
        }
    }

    /// Makes `folder` and `project` the open project, after closing the one open (see [`Session::close_project`]).
    /// The cache files that nothing refers to are removed. Returns how many.
    pub(crate) fn open_project(&mut self, folder: ProjectFolder, project: Project) -> usize {
        let cleaned = if folder.is_read_only() {
            0
        } else {
            folder.remove_unreferenced(&project).map_or_else(
                |e| {
                    tracing::warn!("cannot remove the unused cache files of {}: {e}", folder.path().display());
                    0
                },
                |files| files.len(),
            )
        };
        let path = folder.path().display().to_string();
        self.threshold_shown = None;
        self.film_crops.clear();
        self.stack_preview = None;
        self.stack_previews.clear();
        self.source_use.clear();
        self.export_ratios.clear();
        self.reduced = crate::commands::stack::SharedReduced::default();
        self.reduced_focus = crate::commands::stack::SharedFocus::default();
        self.close_retouch();
        self.open = Some(Open { folder, project, history: History::new() });
        self.events.push(Event::Project { state: ProjectEvent::Opened, path });
        self.changed(Aspects::ALL);
        cleaned
    }

    /// Lets the AI model go, if it is loaded: several gigabytes of memory.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))] // The browser build has no model.
    pub(crate) fn unload_model(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            *self.model.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }
    }

    /// Closes the retouch session, its result cached first when it can be, and the adjust session.
    fn close_retouch(&mut self) {
        if self.retouch.is_some() {
            if let Err(e) = self.flush_retouch() {
                tracing::warn!("the retouched result isn't cached: {e}");
            }
            self.retouch = None;
            self.retouch_closed = true;
        }
        if self.adjust.take().is_some() {
            self.adjust_closed = true;
        }
        self.unload_model();
    }

    /// Closes the open project: refused when it has unsaved changes, unless `discard`. Its jobs are cancelled first,
    /// and waited for, since they may still be writing into its folder; then the cache files that nothing refers to
    /// any more (the undo history is gone with it) are removed and the folder's lock is released. Returns the folder
    /// and how many files were removed, or `None` when no project was open.
    pub(crate) fn close_project(&mut self, discard: bool) -> Result<Option<(PathBuf, usize)>, CommandError> {
        let Some(open) = &self.open else { return Ok(None) };
        if open.history.is_dirty() && !open.folder.is_read_only() && !discard {
            return Err(
                self.unavailable("the project has unsaved changes: save it first with `project.save`, or pass `discardChanges` to throw them away")
            );
        }
        self.jobs.cancel_all();
        #[cfg(not(target_arch = "wasm32"))]
        while self.jobs.has_running() {
            self.pump(Some(STOP_POLL));
        }
        // A browser's main thread may not wait for the jobs to stop: they are asked to, and the project closes once
        // they have.
        #[cfg(target_arch = "wasm32")]
        {
            self.pump(None);
            if self.jobs.has_running() {
                return Err(self.unavailable("its jobs are stopping: close it again in a moment"));
            }
        }
        self.close_retouch();
        let Some(open) = self.open.take() else { return Ok(None) };
        self.threshold_shown = None;
        self.film_crops.clear();
        self.stack_preview = None;
        self.stack_previews.clear();
        self.source_use.clear();
        self.export_ratios.clear();
        self.reduced = crate::commands::stack::SharedReduced::default();
        self.reduced_focus = crate::commands::stack::SharedFocus::default();
        let cleaned = if open.folder.is_read_only() {
            0
        } else {
            open.folder.remove_unreferenced(&open.project).map_or_else(
                |e| {
                    tracing::warn!("cannot remove the unused cache files of {}: {e}", open.folder.path().display());
                    0
                },
                |files| files.len(),
            )
        };
        let path = open.folder.path().to_path_buf();
        drop(open);
        self.events.push(Event::Project { state: ProjectEvent::Closed, path: path.display().to_string() });
        self.changed(Aspects::ALL);
        Ok(Some((path, cleaned)))
    }

    /// Saves the open project.
    pub(crate) fn save(&mut self) -> Result<PathBuf, CommandError> {
        // The retouched result is cached first, so that the project saved refers to it.
        if let Err(e) = self.flush_retouch() {
            tracing::warn!("the retouched result isn't cached: {e}");
        }
        let open = self.writable()?;
        open.folder.save(&mut open.project)?;
        open.history.mark_saved();
        let path = open.folder.path().to_path_buf();
        self.history_changed = true;
        self.events.push(Event::Project { state: ProjectEvent::Saved, path: path.display().to_string() });
        Ok(path)
    }

    /// Moves (`moving`) or copies the open project's folder to `target`, saved first, and keeps the project open
    /// there with its undo history (Save As): a move for a temporary project, which leaves the temporary-projects
    /// folder, a copy otherwise, which leaves the original as it was. Refused while a job is running, since jobs write
    /// into the folder. Returns the folder it is open in now and whether it moved.
    pub(crate) fn relocate(&mut self, target: &Path, moving: bool) -> Result<(PathBuf, bool), CommandError> {
        if self.jobs.has_running() {
            return Err(self.unavailable("a job is using the project: wait for it to end, or cancel it with `job.cancel`"));
        }
        self.save()?;
        let Some(open) = self.open.take() else { return Err(self.no_project()) };
        let Open { folder, project, history } = open;
        let (folder, moved) = if moving {
            match folder.move_to(target).map_err(|f| *f) {
                Ok((folder, _, moved)) => (folder, moved),
                Err(MoveFailed { folder: Some(folder), error: e }) => {
                    self.open = Some(Open { folder, project, history });
                    return Err(e.into());
                }
                Err(MoveFailed { folder: None, error: e }) => {
                    // The folder couldn't be opened again where it was: the project is closed.
                    self.events.push(Event::Project { state: ProjectEvent::Closed, path: target.display().to_string() });
                    self.changed(Aspects::ALL);
                    return Err(e.into());
                }
            }
        } else {
            match folder.copy_to(target) {
                Ok((copy, _)) => (copy, false),
                Err(e) => {
                    self.open = Some(Open { folder, project, history });
                    return Err(e.into());
                }
            }
        };
        let path = folder.path().to_path_buf();
        let mut open = Open { folder, project, history };
        // Saved again where it is now, so that the file says where its frames are from there (`Frame::near`).
        if let Err(e) = open.folder.save(&mut open.project) {
            tracing::warn!("the project isn't saved again in {}: {e}", path.display());
        }
        self.open = Some(open);
        self.events.push(Event::Project { state: ProjectEvent::Moved, path: path.display().to_string() });
        self.changed(Aspects::ALL);
        Ok((path, moved))
    }

    fn check_requires(&self, spec: &CommandSpec) -> Result<(), CommandError> {
        match spec.info.requires {
            Requires::Nothing => Ok(()),
            Requires::Project => self.project().map(drop),
            Requires::WritableProject => match &self.open {
                None => Err(self.no_project()),
                Some(open) if open.folder.is_read_only() => Err(self.unavailable("the project was opened read-only")),
                Some(_) => Ok(()),
            },
        }
    }

    /// Runs a command with JSON parameters.
    pub(crate) fn dispatch(
        &mut self,
        spec: &Arc<CommandSpec>,
        params: serde_json::Value,
        coalesce: Option<String>,
    ) -> Result<Dispatched, CommandError> {
        let name = spec.name();
        let outer = self.current.replace(Current { command: name, title: spec.info.title, coalesce, stepped: false });
        let result = self.run(spec, params);
        self.current = outer;
        result
    }

    fn run(&mut self, spec: &Arc<CommandSpec>, params: serde_json::Value) -> Result<Dispatched, CommandError> {
        let name = spec.name();
        let params = normalize(name, params)?;
        self.check_requires(spec)?;
        match &spec.run {
            Runner::Query(f) => guarded(name, || f(self, params)).map(Dispatched::Done),
            Runner::Instant(f) => guarded(name, || f(self, params)).map(Dispatched::Done),
            Runner::Job(f) => {
                (spec.check)(params.clone())?;
                let lane = spec.lane().unwrap_or(Lane::Heavy);
                if !self.jobs.has_room(lane) {
                    let id = self.jobs.submit(spec.clone(), lane, params);
                    return Ok(Dispatched::Started(id));
                }
                // The lane is free: plan the job now, so that an error in the plan is the dispatch's.
                let key = spec.supersede_key(&params);
                let plan = guarded(name, || f(self, params))?;
                let id = self.jobs.submit_running(spec.clone(), lane, key);
                if let Err(e) = self.jobs.launch(id, plan) {
                    self.jobs.fail(id, e);
                    return Err(self.jobs.take_failure(id).unwrap_or(CommandError::Internal { command: name.to_owned() }));
                }
                Ok(Dispatched::Started(id))
            }
        }
    }

    /// Starts queued jobs whose lane has room.
    pub(crate) fn start_queued(&mut self) {
        while let Some((id, spec, params)) = self.jobs.next_to_start() {
            let outer = self.current.replace(Current { command: spec.name(), title: spec.info.title, coalesce: None, stepped: false });
            let planned = self.check_requires(&spec).and_then(|()| match &spec.run {
                Runner::Job(f) => guarded(spec.name(), || f(self, params)),
                Runner::Query(_) | Runner::Instant(_) => Err(CommandError::Internal { command: spec.name().to_owned() }),
            });
            self.current = outer;
            if let Err(e) = planned.and_then(|plan| self.jobs.launch(id, plan)) {
                self.jobs.fail(id, e);
            }
        }
    }

    /// Commits a finished job: runs its commit unless it was cancelled or failed.
    fn commit(&mut self, mut finished: Finished) {
        let outcome = std::mem::replace(&mut finished.outcome, Err(CommandError::Cancelled));
        let result = if finished.cancelled {
            Err(CommandError::Cancelled)
        } else {
            match outcome {
                Ok(commit) => {
                    let spec = finished.spec.clone();
                    let outer = self.current.replace(Current { command: spec.name(), title: spec.info.title, coalesce: None, stepped: false });
                    let result = guarded(spec.name(), || commit(self));
                    self.current = outer;
                    result
                }
                Err(e) => Err(e),
            }
        };
        if let Err(e) = &result
            && !matches!(e, CommandError::Cancelled)
        {
            tracing::warn!("job {} (`{}`) failed: {e}", finished.id.0, finished.spec.name());
        }
        self.jobs.complete(finished, result);
    }

    /// Handles what workers sent: progress, and finished jobs, which are committed; then starts queued jobs. Waits up
    /// to `timeout` for the first message (not at all with `None`). Returns how many messages there were.
    pub(crate) fn pump(&mut self, timeout: Option<Duration>) -> usize {
        let mut count = 0;
        let mut wait = timeout;
        while let Some(message) = self.jobs.receive(wait.take()) {
            count += 1;
            if let Some(finished) = self.jobs.handle(message) {
                self.commit(finished);
            }
        }
        self.start_queued();
        count
    }

    /// Whether job `id` is still queued or running.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code, reason = "for Engine::wait, which a browser doesn't have"))]
    pub(crate) fn job_active(&self, id: JobId) -> bool {
        self.jobs.is_active(id)
    }

    /// The events since the last call: project, change and history events, then jobs' partial results, then job events.
    pub(crate) fn take_events(&mut self) -> Vec<Event> {
        // Removing frames or aligning again can leave strokes without their source, which the session says.
        let affecting = Aspects::RETOUCH.union(Aspects::OUTPUTS).union(Aspects::FRAMES).union(Aspects::ALIGN);
        if self.retouch.is_some() && self.changed.intersects(affecting) {
            self.sync_retouch();
        }
        let mut events = std::mem::take(&mut self.events);
        if !self.changed.is_empty() {
            events.push(Event::Changed { revision: self.revision, aspects: self.changed });
            self.changed = Aspects::NONE;
        }
        if std::mem::take(&mut self.history_changed) {
            events.push(Event::History {
                undo: self.undo_label().map(str::to_owned),
                redo: self.redo_label().map(str::to_owned),
                dirty: self.is_dirty(),
            });
        }
        events.extend(self.jobs.take_partials().into_iter().map(|(job, command, item)| Event::Partial { job, command, item }));
        events.extend(self.jobs.take_changed().into_iter().map(|job| Event::Job { job: Box::new(job) }));
        events
    }
}
