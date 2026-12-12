//! [`Engine`]: the registry and the session, behind one API that the desktop app, the CLI, the control channel and
//! the MCP server all use.
//!
//! An engine belongs to one thread, the one that calls it (the UI thread, the CLI's main thread, the MCP server's
//! thread): it holds the open project, and nothing else changes it, so there is no lock around the project. Other
//! threads send that thread their requests. Jobs run on workers; [`Engine::poll`] (each UI frame, or when the waker
//! fires) and [`Engine::wait`] bring their progress and results back, commit them, and start the jobs waiting in line.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

use florastack_project::{Project, Trash};
use serde_json::Value;

use crate::compute::Compute;
use crate::error::{CommandError, Invalid};
use crate::events::Event;
#[cfg(not(target_arch = "wasm32"))]
use crate::jobs::JobState;
use crate::jobs::{Clock, Executor, JobId, JobInfo, Jobs, Waker};
use crate::registry::Registry;
use crate::session::{Host, Session};

/// The largest JSON text [`Engine::dispatch_json`] reads as parameters.
pub const MAX_PARAMS_BYTES: usize = 16 << 20;

/// How an engine is set up.
pub struct EngineConfig {
    /// The folder for temporary (unnamed) projects, and where orphan cleanup looks; the app's data folder.
    pub temporary_projects: Option<PathBuf>,
    /// Where orphaned temporary projects go: the system's trash, or a folder in tests.
    pub trash: Arc<dyn Trash + Send + Sync>,
    pub executor: Arc<dyn Executor>,
    pub clock: Arc<dyn Clock>,
    /// Called from workers when a job has news (see [`Waker`]).
    pub waker: Option<Waker>,
    /// How many heavy jobs run at once (1: one at a time, the others queued).
    pub max_heavy_jobs: usize,
    /// How many preview jobs run at once, alongside the heavy ones.
    pub max_preview_jobs: usize,
    /// Which device stacks, and the GPU's memory budget (`compute.set` changes it; [`crate::compute`]).
    pub compute: Compute,
    /// How stacks keep their working data on the host: the memory budget (1 GiB by default, whatever the machine,
    /// so that measurements don't depend on it; apps set the one `compute.info` suggests) and the tile folder.
    pub tiling: florastack_stack::Tiling,
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for EngineConfig {
    /// No temporary-projects folder, the system trash, threads for jobs, the system clock, the GPU when one passes
    /// the self-test.
    fn default() -> EngineConfig {
        EngineConfig {
            temporary_projects: None,
            trash: Arc::new(florastack_project::SystemTrash),
            executor: Arc::new(crate::jobs::ThreadExecutor::new()),
            clock: Arc::new(crate::jobs::SystemClock::new()),
            waker: None,
            max_heavy_jobs: 1,
            max_preview_jobs: 2,
            compute: Compute::default(),
            tiling: florastack_stack::Tiling::default(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Default for EngineConfig {
    /// The browser build's: temporary projects in the in-memory file system's `/projects` (florastack-core's `fs`),
    /// orphans moved to its `/trash`, a thread per lane on Web Workers, the page's clock, and the CPU (see
    /// [`crate::compute`]).
    fn default() -> EngineConfig {
        EngineConfig {
            temporary_projects: Some(PathBuf::from("/projects")),
            trash: Arc::new(florastack_project::FolderTrash::new("/trash")),
            executor: Arc::new(crate::jobs::LaneExecutor::new()),
            clock: Arc::new(crate::jobs::SystemClock::new()),
            waker: None,
            max_heavy_jobs: 1,
            max_preview_jobs: 1,
            compute: Compute::default(),
            tiling: florastack_stack::Tiling::default(),
        }
    }
}

/// What dispatching a command did.
#[derive(Clone, Debug, PartialEq)]
pub enum Dispatched {
    /// It ran; its result.
    Done(Value),
    /// It started a job (queued or running); its result comes with the job.
    Started(JobId),
}

impl Dispatched {
    /// As a JSON client sees it: the result, or `{"job": <id>}`.
    pub fn to_json(&self) -> Value {
        match self {
            Dispatched::Done(v) => v.clone(),
            Dispatched::Started(id) => serde_json::json!({ "job": id.0 }),
        }
    }
}

/// How to dispatch a command, beyond its parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DispatchOptions {
    /// Calls with the same key, one right after the other, are one undo step: the calls of one slider drag.
    pub coalesce: Option<String>,
}

/// The engine. See the module documentation.
pub struct Engine {
    registry: Arc<Registry>,
    session: Session,
    subscribers: Vec<Sender<Event>>,
}

impl Engine {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn session(&self) -> &Session {
        &self.session
    }
    /// An engine with FloraStack's commands.
    pub fn new(config: EngineConfig) -> Engine {
        Engine::with_registry(config, Registry::standard())
    }

    /// An engine with the commands of `registry` (the standard ones and a test's, say).
    pub fn with_registry(config: EngineConfig, registry: Arc<Registry>) -> Engine {
        let jobs = Jobs::new(config.executor, config.clock, config.waker, config.max_heavy_jobs, config.max_preview_jobs);
        let host = Host {
            temporary_projects: config.temporary_projects,
            trash: config.trash,
            compute: config.compute,
            tiling: config.tiling,
            source_limit: crate::retouch::DEFAULT_SOURCE_LIMIT,
        };
        Engine { registry, session: Session::new(host, jobs), subscribers: Vec::new() }
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    /// Installs host-supplied camera and rail drivers (including hardware simulators), before capture jobs run.
    /// Device access is serialized by the capture commands, independently of the project.
    pub fn capture_devices(&self) -> Arc<std::sync::Mutex<florastack_capture::Devices>> {
        self.session.capture.clone()
    }

    /// Runs the command `name` with JSON parameters (an object, or `null` for none). A job command returns
    /// [`Dispatched::Started`]; its result comes through [`Engine::wait`], [`Engine::job`] or the job events.
    pub fn dispatch(&mut self, name: &str, params: Value) -> Result<Dispatched, CommandError> {
        self.dispatch_with(name, params, DispatchOptions::default())
    }

    /// [`Engine::dispatch`] with parameters as JSON text, at most [`MAX_PARAMS_BYTES`] long.
    pub fn dispatch_json(&mut self, name: &str, params: &str) -> Result<Dispatched, CommandError> {
        let command = self.registry.spec(name)?.name();
        if params.len() > MAX_PARAMS_BYTES {
            return Err(CommandError::Invalid { command: command.to_owned(), source: Invalid::new("params", "are longer than 16 MiB") });
        }
        let params = if params.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(params).map_err(|source| CommandError::Params { command: command.to_owned(), source })?
        };
        self.dispatch(name, params)
    }

    /// [`Engine::dispatch`] with options.
    pub fn dispatch_with(&mut self, name: &str, params: Value, options: DispatchOptions) -> Result<Dispatched, CommandError> {
        let spec = self.registry.spec(name)?.clone();
        tracing::debug!("dispatch `{}`", spec.name());
        let result = self.session.dispatch(&spec, params, options.coalesce);
        self.flush();
        result
    }

    /// Runs a command to its end: dispatches it and, for a job, waits for its result.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run(&mut self, name: &str, params: Value) -> Result<Value, CommandError> {
        match self.dispatch(name, params)? {
            Dispatched::Done(value) => Ok(value),
            Dispatched::Started(job) => self.wait(job),
        }
    }

    /// Runs a command that isn't a job and returns its result. In the browser build, whose main thread may not block,
    /// a job isn't waited for: it runs, and this is an error that says so; poll for its end instead.
    #[cfg(target_arch = "wasm32")]
    pub fn run(&mut self, name: &str, params: Value) -> Result<Value, CommandError> {
        match self.dispatch(name, params)? {
            Dispatched::Done(value) => Ok(value),
            Dispatched::Started(job) => Err(CommandError::Unavailable {
                command: name.to_owned(),
                reason: format!("it runs as {job}, which the browser's main thread can't wait for"),
            }),
        }
    }

    /// Waits for job `job` to end, handling the other jobs' news meanwhile, and returns its result, or why it failed.
    /// Not in the browser build, whose main thread may not block: it polls instead.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wait(&mut self, job: JobId) -> Result<Value, CommandError> {
        loop {
            if !self.session.job_active(job) {
                self.flush();
                let info = self.session.jobs.info(job).ok_or_else(|| CommandError::NotFound { what: job.to_string() })?;
                return match info.state {
                    JobState::Done => Ok(info.result.unwrap_or(Value::Null)),
                    JobState::Cancelled => Err(CommandError::Cancelled),
                    _ => Err(self.session.jobs.take_failure(job).unwrap_or_else(|| CommandError::Unavailable {
                        command: info.command.clone(),
                        reason: info.error.map_or_else(|| "the job failed".to_owned(), |e| e.message),
                    })),
                };
            }
            self.session.pump(Some(Duration::from_millis(50)));
            self.flush();
        }
    }

    /// Brings the jobs' news in: progress, finished jobs (committed now), queued jobs started. Cheap when nothing
    /// happened; a UI calls it every frame. Returns how many messages there were.
    pub fn poll(&mut self) -> usize {
        let n = self.session.pump(None);
        self.flush();
        n
    }

    /// Asks a job to stop. False when no such job is queued or running.
    pub fn cancel(&mut self, job: JobId) -> bool {
        let cancelled = self.session.jobs.cancel(job);
        self.flush();
        cancelled
    }

    /// The jobs queued and running, then the last ones that finished.
    pub fn jobs(&self) -> Vec<JobInfo> {
        self.session.jobs.list()
    }

    pub fn job(&self, job: JobId) -> Option<JobInfo> {
        self.session.jobs.info(job)
    }

    /// The open project, to show.
    pub fn project(&self) -> Option<&Project> {
        self.session.project().ok()
    }

    /// The latest stack preview (`stack.preview`'s), for a viewer to show with [`crate::view::display`]: linear
    /// samples with the frames' color space, and an alpha channel where no frame covers a pixel. None before the
    /// first preview of the open project.
    pub fn stack_preview(&self) -> Option<std::sync::Arc<florastack_core::Image<f32>>> {
        self.session.stack_preview.clone()
    }

    /// The latest stack preview of `method` ("average", "pyramid", "depth-map" or "wavelet"), as
    /// [`Engine::stack_preview`] holds the latest of any: previews of two methods can be shown side by side.
    pub fn stack_preview_of(&self, method: &str) -> Option<std::sync::Arc<florastack_core::Image<f32>>> {
        self.session.stack_previews.get(method).cloned()
    }

    /// Reads a stacked output as full-precision linear samples in its recorded color space. The returned image
    /// owns its samples; changing it cannot change the project. Retouching is available through export commands.
    pub fn read_output(&self, id: florastack_project::OutputId) -> Result<florastack_core::Image<f32>, CommandError> {
        let output = self.session.project()?.output(id).ok_or_else(|| CommandError::NotFound { what: id.to_string() })?;
        let image = crate::project::read_image(self.session.folder()?, &output.image)?;
        image
            .into_image::<f32>()
            .map_err(|_| CommandError::Unavailable { command: "read_output".into(), reason: "the output is not a linear float image".into() })
    }

    /// The output open for retouching, as an app draws it (`retouch.open`).
    pub fn retouch(&self) -> Option<crate::retouch::RetouchView<'_>> {
        self.session.retouch.as_ref().map(|session| crate::retouch::RetouchView { session })
    }

    /// The output open for adjusting, as an app draws it (`adjust.open`).
    pub fn adjust(&self) -> Option<crate::adjust::AdjustView<'_>> {
        self.session.adjust.as_ref().map(|session| crate::adjust::AdjustView { session })
    }

    /// What changed in the adjust session since the last call, for an app to draw again; `None` when nothing did.
    pub fn take_adjust_changes(&mut self) -> Option<crate::adjust::AdjustChanges> {
        let closed = std::mem::take(&mut self.session.adjust_closed);
        let mut changes = self.session.adjust.as_mut().map(|s| std::mem::take(&mut s.changes)).unwrap_or_default();
        changes.closed |= closed;
        (changes != crate::adjust::AdjustChanges::default()).then_some(changes)
    }

    /// What changed in the retouch session since the last call, for an app to draw again; `None` when nothing did.
    pub fn take_retouch_changes(&mut self) -> Option<crate::retouch::RetouchChanges> {
        let closed = std::mem::take(&mut self.session.retouch_closed);
        let mut changes = self.session.retouch.as_mut().map(|s| std::mem::take(&mut s.changes)).unwrap_or_default();
        changes.closed |= closed;
        (changes != crate::retouch::RetouchChanges::default()).then_some(changes)
    }

    /// The open project's folder.
    pub fn project_path(&self) -> Option<&Path> {
        self.session.folder().ok().map(florastack_project::ProjectFolder::path)
    }

    /// Whether the open project has unsaved changes.
    pub fn is_dirty(&self) -> bool {
        self.session.is_dirty()
    }

    /// The commands whose steps an undo would undo and a redo would redo now, for clients that name commands
    /// themselves, in another language. The labels are the commands' titles.
    pub fn history_commands(&self) -> (Option<&'static str>, Option<&'static str>) {
        self.session.history_commands()
    }

    /// What an undo would undo now.
    pub fn undo_label(&self) -> Option<&str> {
        self.session.undo_label()
    }

    /// What a redo would redo now.
    pub fn redo_label(&self) -> Option<&str> {
        self.session.redo_label()
    }

    /// A channel of the engine's [`Event`]s from now on. A receiver that is dropped is forgotten.
    pub fn subscribe(&mut self) -> Receiver<Event> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.subscribers.push(tx);
        rx
    }

    fn flush(&mut self) {
        let events = self.session.take_events();
        if !self.subscribers.is_empty() {
            for event in events {
                self.subscribers.retain(|s| s.send(event.clone()).is_ok());
            }
        }
        // The retouch session waits for sources to paint again where the strokes changed: a job loads them.
        if self.session.retouch.as_mut().is_some_and(|r| std::mem::take(&mut r.start_repaint))
            && let Err(e) = self.dispatch("retouch.repaint", Value::Null)
        {
            tracing::warn!("the strokes can't be painted again: {e}");
        }
    }
}
