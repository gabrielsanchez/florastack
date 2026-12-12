//! The app's side of the engine ([`Shell`]): it owns the [`Engine`] on the UI thread, dispatches the commands the UI
//! asks for, folds the engine's events into what the panels show (the jobs, the frame list, the outputs) and keeps
//! the messages to show the user. It decides nothing about the project: every change is a command.

use florastack_engine::time::Instant;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use florastack_engine::{
    CommandError, DispatchOptions, Dispatched, Engine, EngineConfig, ErrorInfo, Event, JobId, JobInfo, JobState, ProjectEvent, Value, json,
};

/// A frame, as the frame list shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameRow {
    pub id: u64,
    /// Its file's name.
    pub name: String,
    /// Its file, where the project looks for it.
    pub file: PathBuf,
    pub enabled: bool,
    /// What alignment flagged about it, such as `moved` or `out-of-focus` (and `limit` for any term's limit).
    pub flags: Vec<String>,
    /// Its preview as shot, a small JPEG in the project's cache, once made.
    pub preview: Option<PathBuf>,
    /// Its preview aligned onto the output's canvas, once aligned and made.
    pub aligned_preview: Option<PathBuf>,
    /// How its alignment went, once aligned (`align.info`).
    pub alignment: Option<Value>,
}

/// An output, as the Export tab shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputRow {
    pub id: u64,
    pub name: String,
    pub method: String,
    /// Its image, in the project's cache.
    pub image: PathBuf,
    /// The method's parameters it was made with.
    pub parameters: Value,
    /// A fingerprint of its retouch layers and adjustments, and whether it has any: an output with them is shown
    /// rendered (`output.render`), again when the fingerprint changes.
    pub edits: u64,
    pub edited: bool,
    /// The canvas it was stacked on (`output.list`'s), when known, and that canvas turned and cropped as the output is
    /// shown: two outputs compared are lined up by it.
    pub canvas: Option<crate::viewer::Canvas>,
    pub shown_canvas: Option<crate::viewer::Canvas>,
}

/// A canvas as `output.list` gives it.
fn canvas_of(canvas: &Value) -> Option<crate::viewer::Canvas> {
    let size = |key: &str| canvas[key].as_u64().and_then(|v| usize::try_from(v).ok());
    let to_master: [[f64; 3]; 2] = serde_json::from_value(canvas["toMaster"].clone()).ok()?;
    Some(crate::viewer::Canvas { size: [size("width")?, size("height")?], to_master })
}

/// A fingerprint of `value`'s JSON.
fn fingerprint(value: &impl serde::Serialize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(value).unwrap_or_default().hash(&mut hasher);
    hasher.finish()
}

/// Something to tell the user: a result, or what went wrong.
#[derive(Clone, Debug)]
pub struct Notice {
    pub text: String,
    pub error: bool,
    pub at: Instant,
}

/// See the module documentation.
pub struct Shell {
    engine: Engine,
    events: Receiver<Event>,
    /// Jobs queued, running, or ended since they were last shown.
    pub jobs: BTreeMap<JobId, JobInfo>,
    pub frames: Vec<FrameRow>,
    pub outputs: Vec<OutputRow>,
    pub notices: Vec<Notice>,
    /// The latest preview, until a project is opened or closed: a running capture's file, or a name for the stack
    /// preview the engine holds (`stack.preview`), which is `preview_image`.
    pub preview: Option<PathBuf>,
    /// The latest stack preview's pixels, when that is what `preview` names.
    pub preview_image: Option<Arc<florastack_engine::Image<f32>>>,
    /// The latest stack preview of each method, by its name: with both methods chosen, the pyramid's and the depth
    /// map's are shown side by side.
    pub previews: std::collections::BTreeMap<String, Arc<florastack_engine::Image<f32>>>,
    /// Each frame's crop at full size that `filmstrip.crop` made, by frame, as they come in.
    pub film_crops: BTreeMap<u64, PathBuf>,
    /// Advances when a running capture replaces the contents at its preview path.
    pub preview_revision: u64,
    /// The output a stacking job just made, for the viewer to show.
    pub made: Option<u64>,
    /// What a `project.findStacks` job just found, for the app to offer.
    pub stacks_found: Option<Value>,
    /// What the latest `stack.threshold` job showed: its picture, level and share below.
    pub threshold: Option<Value>,
    /// What an `export.run` job just wrote, for the app to tell.
    pub exported: Option<Value>,
    /// Whether an `export.measure` job ended since the app last looked: its estimate is better now.
    pub measured: bool,
    /// What the `output.render` jobs finished since the app last looked gave: each output and the file to show.
    pub rendered: Vec<Value>,
    pub relief: Option<Value>,
    /// What the latest `compute.test` found, until the Preferences dialog opens again.
    pub tested: Option<Value>,
    /// The stacking settings (`stack.get`), the alignment settings (`align.get`) and the alignment (`align.info`), read
    /// with the lists.
    pub stack_settings: Value,
    pub align_settings: Value,
    pub alignment: Value,
    /// The export settings (`export.get`), read with the lists.
    pub export_settings: Value,
    /// What changed in the retouch session since the Retouch tab last drew it.
    pub retouch: Option<florastack_engine::retouch::RetouchChanges>,
    /// What changed in the adjust session since the Adjust tab last drew it.
    pub adjust: Option<florastack_engine::adjust::AdjustChanges>,
    /// Projects opened or saved elsewhere since last asked, for the recent projects.
    pub opened: Vec<PathBuf>,
    /// The engine's compute device (`compute.info`), once asked.
    compute: Option<Value>,
    /// Whether the lists need reading again.
    stale: bool,
    /// Counts the project's changes, and the count when `filmstrip.update` was last asked for, which is asked for again
    /// only after the project changed (a failing update isn't asked for over and over).
    changes: u64,
    previews_asked: Option<u64>,
    /// The frames' previews a running `filmstrip.update` has published (`Event::Partial`) before it commits them, as
    /// shot and aligned, for the frame list to show at once.
    previews_made: BTreeMap<u64, (PathBuf, Option<PathBuf>)>,
    /// Counts the times the lists were read again, so that what the panels keep from the project can tell it is old.
    pub revision: u64,
}

impl Shell {
    pub fn new(mut config: EngineConfig, waker: Option<florastack_engine::Waker>) -> Shell {
        config.waker = waker;
        let mut engine = Engine::new(config);
        let events = engine.subscribe();
        Shell {
            engine,
            events,
            jobs: BTreeMap::new(),
            frames: Vec::new(),
            outputs: Vec::new(),
            notices: Vec::new(),
            preview: None,
            preview_image: None,
            previews: std::collections::BTreeMap::new(),
            film_crops: BTreeMap::new(),
            preview_revision: 0,
            made: None,
            stacks_found: None,
            threshold: None,
            exported: None,
            measured: false,
            rendered: Vec::new(),
            relief: None,
            tested: None,
            retouch: None,
            adjust: None,
            stack_settings: Value::Null,
            align_settings: Value::Null,
            alignment: Value::Null,
            export_settings: Value::Null,
            opened: Vec::new(),
            compute: None,
            stale: true,
            changes: 0,
            previews_made: BTreeMap::new(),
            previews_asked: None,
            revision: 0,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Automation uses the same engine on this thread; its normal events refresh the UI on the next poll.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn automation(&mut self, access: florastack_engine::automation::Access, method: &str, params: Value) -> Result<Value, CommandError> {
        let compute_changed = method == "command.dispatch" && params.get("command").and_then(Value::as_str) == Some("compute.set");
        let result = florastack_engine::automation::request(&mut self.engine, access, method, params);
        if result.is_ok() && compute_changed {
            self.forget_compute();
        }
        result
    }

    /// Tells the user something.
    pub fn notify(&mut self, text: impl Into<String>, error: bool) {
        self.notices.push(Notice { text: text.into(), error, at: Instant::now() });
    }

    fn failed(&mut self, command: &str, e: &CommandError) {
        tracing::info!("{command} failed: {e}");
        self.notify(self.explain(command, &e.info()), true);
    }

    /// What went wrong when `command` ran, for the user (`i18n::error_text`).
    pub fn explain(&self, command: &str, error: &ErrorInfo) -> String {
        crate::i18n::error_text(&error.code, &self.title(command), &error.message)
    }

    /// The title of `command` in the UI's language; its name, when there is no such command.
    pub fn title(&self, command: &str) -> String {
        crate::i18n::command_title(command, self.engine.registry().get(command).map_or(command, |c| c.title))
    }

    /// What an undo and a redo would change now, in the UI's language: the titles of the commands that made the steps.
    pub fn undo_titles(&self) -> (Option<String>, Option<String>) {
        let (undo, redo) = self.engine.history_commands();
        let title = |command: &str| Some(self.title(command)).filter(|t| !t.is_empty());
        (undo.and_then(title), redo.and_then(title))
    }

    /// Folds what changed in the retouch session into [`Shell::retouch`].
    fn take_retouch(&mut self) {
        if let Some(new) = self.engine.take_retouch_changes() {
            let old = self.retouch.take().unwrap_or_default();
            self.retouch = Some(florastack_engine::retouch::RetouchChanges {
                region: florastack_engine::retouch::union(old.region, new.region),
                source: old.source || new.source,
                opened: old.opened || new.opened,
                closed: (old.closed && !new.opened) || new.closed,
            });
        }
    }

    /// Folds what changed in the adjust session into [`Shell::adjust`].
    fn take_adjust(&mut self) {
        if let Some(new) = self.engine.take_adjust_changes() {
            let old = self.adjust.take().unwrap_or_default();
            self.adjust = Some(florastack_engine::adjust::AdjustChanges {
                preview: old.preview || new.preview,
                opened: old.opened || new.opened,
                closed: (old.closed && !new.opened) || new.closed,
            });
        }
    }

    /// Dispatches `name` with `params`: an instant command's or a query's result, or `None` for a job (which the top
    /// bar then follows) or a failure (which is shown).
    pub fn run(&mut self, name: &str, params: Value) -> Option<Value> {
        self.run_with(name, params, None)
    }

    /// [`Shell::run`] with calls of the same `coalesce` key, one after another, as one undo step (a slider's drag).
    pub fn run_with(&mut self, name: &str, params: Value, coalesce: Option<String>) -> Option<Value> {
        match self.dispatch_with(name, params, coalesce) {
            Ok(Dispatched::Done(value)) => Some(value),
            Ok(Dispatched::Started(_)) => None,
            Err(e) => {
                self.failed(name, &e);
                None
            }
        }
    }

    /// Dispatches `name` with `params` as [`Shell::run`] does, and says what it did, for scripts (the browser build's
    /// `window.florastack.dispatch`); a failure isn't shown.
    pub fn dispatch(&mut self, name: &str, params: Value) -> Result<Dispatched, CommandError> {
        self.dispatch_with(name, params, None)
    }

    fn dispatch_with(&mut self, name: &str, params: Value, coalesce: Option<String>) -> Result<Dispatched, CommandError> {
        let done = self.engine.dispatch_with(name, params, DispatchOptions { coalesce });
        self.take_retouch();
        self.take_adjust();
        if let Ok(Dispatched::Started(job)) = &done
            && let Some(info) = self.engine.job(*job)
        {
            self.jobs.insert(*job, info);
        }
        done
    }

    /// The job of command `name` that is queued or running, or else a new one started with `params`; none when it
    /// can't start, which is shown as [`Shell::run`] shows it.
    pub fn join_or_start(&mut self, name: &str, params: Value) -> Option<JobId> {
        if let Some(job) = self.jobs.values().find(|j| !j.state.is_finished() && j.command == name) {
            return Some(job.id);
        }
        match self.dispatch(name, params) {
            Ok(Dispatched::Started(job)) => Some(job),
            Ok(Dispatched::Done(_)) => None,
            Err(e) => {
                self.failed(name, &e);
                None
            }
        }
    }

    /// Whether a job of one of `commands` is queued or running.
    pub fn running(&self, commands: &[&str]) -> bool {
        self.jobs.values().any(|j| !j.state.is_finished() && commands.contains(&j.command.as_str()))
    }

    /// Whether a job is queued or running.
    pub fn busy(&self) -> bool {
        self.jobs.values().any(|j| !j.state.is_finished())
    }

    /// The compute device, asked of the engine the first time (which probes the GPU once per process).
    pub fn compute(&mut self) -> &Value {
        if self.compute.is_none() {
            self.compute = Some(self.engine.run("compute.info", json!({})).unwrap_or(Value::Null));
        }
        self.compute.as_ref().unwrap_or(&Value::Null)
    }

    /// Asks the engine for its compute device again next time: its preference changed.
    pub fn forget_compute(&mut self) {
        self.compute = None;
    }

    /// Brings the jobs' progress and results in and folds the engine's events; reads the lists again when the project
    /// changed. Returns whether anything changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = self.engine.poll() > 0;
        self.take_retouch();
        self.take_adjust();
        while let Ok(event) = self.events.try_recv() {
            changed = true;
            match event {
                Event::Job { job } => self.job_event(*job),
                Event::Project { state, path } => {
                    if matches!(state, ProjectEvent::Opened | ProjectEvent::Moved) {
                        self.opened.push(PathBuf::from(path));
                    }
                    if matches!(state, ProjectEvent::Opened | ProjectEvent::Closed) {
                        self.preview = None;
                        self.preview_image = None;
                        self.previews.clear();
                        self.film_crops.clear();
                        self.threshold = None;
                        self.relief = None;
                        self.previews_made.clear();
                    }
                    self.changes += 1;
                    self.stale = true;
                }
                Event::Changed { .. } => {
                    self.changes += 1;
                    self.stale = true;
                }
                Event::History { .. } => {}
                Event::Partial { command, item, .. } => {
                    if command == "filmstrip.update" {
                        self.preview_made(&item);
                    } else if command == "filmstrip.crop"
                        && let (Some(frame), Some(path)) = (item["frame"].as_u64(), item["path"].as_str())
                    {
                        self.film_crops.insert(frame, PathBuf::from(path));
                    }
                }
            }
        }
        if self.stale {
            self.refresh();
            self.stale = false;
            changed = true;
        }
        changed
    }

    /// Folds in a frame's previews that `filmstrip.update` has just made.
    fn preview_made(&mut self, item: &Value) {
        let (Some(frame), Some(preview)) = (item["frame"].as_u64(), item["preview"].as_str()) else { return };
        let made = (PathBuf::from(preview), item["alignedPreview"].as_str().map(PathBuf::from));
        if let Some(row) = self.frames.iter_mut().find(|f| f.id == frame) {
            row.preview = Some(made.0.clone());
            if made.1.is_some() {
                row.aligned_preview.clone_from(&made.1);
            }
        }
        self.previews_made.insert(frame, made);
    }

    /// Whether `filmstrip.update` is making previews now.
    pub fn making_previews(&self) -> bool {
        self.jobs.values().any(|j| j.command == "filmstrip.update" && !j.state.is_finished())
    }

    fn job_event(&mut self, job: JobInfo) {
        if job.command == "filmstrip.update" && job.state.is_finished() {
            // What it made is in the project now, or was never committed.
            self.previews_made.clear();
        }
        if matches!(job.command.as_str(), "watch.run" | "capture.run")
            && let Some(preview) = &job.preview
        {
            self.preview = Some(PathBuf::from(&preview.path));
            self.preview_image = None;
            if self.jobs.get(&job.id).and_then(|previous| previous.preview.as_ref()) != Some(preview) {
                self.preview_revision = self.preview_revision.saturating_add(1);
            }
        }
        if job.state.is_finished() {
            match job.state {
                JobState::Failed => {
                    let message = job.error.as_ref().map_or_else(|| self.title(&job.command), |e| self.explain(&job.command, e));
                    self.notify(message, true);
                }
                JobState::Done if job.command == "stack.preview" => {
                    if let Some(method) = job.result.as_ref().and_then(|r| r["method"].as_str())
                        && let Some(image) = self.engine.stack_preview_of(method)
                    {
                        self.previews.insert(method.to_owned(), image);
                    }
                    self.preview_image = self.engine.stack_preview();
                    self.preview = self.preview_image.is_some().then(|| PathBuf::from("stack preview"));
                    self.preview_revision = self.preview_revision.saturating_add(1);
                }
                JobState::Done if job.command == "capture.camera" => {
                    if let Some(path) = job.result.as_ref().and_then(|r| r["path"].as_str()) {
                        self.preview_image = None;
                        self.preview = Some(PathBuf::from(path));
                    }
                }
                JobState::Done if job.command == "project.findStacks" => self.stacks_found.clone_from(&job.result),
                JobState::Done if job.command == "stack.threshold" => self.threshold.clone_from(&job.result),
                JobState::Done if job.command == "export.run" => self.exported.clone_from(&job.result),
                JobState::Done if job.command == "export.measure" => self.measured = true,
                JobState::Done if job.command == "output.render" => self.rendered.extend(job.result.clone()),
                JobState::Done if job.command == "parallax.preview" => self.relief.clone_from(&job.result),
                JobState::Done if job.command.starts_with("parallax.") => self.notify(crate::i18n::tr("parallax-exported"), false),
                JobState::Done if job.command == "compute.test" => {
                    self.tested.clone_from(&job.result);
                    self.compute = None;
                }
                JobState::Done if job.command.starts_with("stack.") => {
                    self.made = job.result.as_ref().and_then(|r| r["output"].as_u64());
                }
                _ => {}
            }
        }
        self.jobs.insert(job.id, job);
        // Ended jobs stay listed only while others run, so that the top bar shows the batch through to its end.
        if !self.busy() {
            self.jobs.retain(|_, j| !j.state.is_finished());
        }
    }

    /// Reads the frame list and the outputs again, and asks for the frames' missing previews once per project.
    fn refresh(&mut self) {
        self.revision += 1;
        let listed = self.engine.run("output.list", json!({})).unwrap_or(Value::Null);
        let Some(project) = self.engine.project() else {
            self.frames.clear();
            self.outputs.clear();
            (self.stack_settings, self.align_settings, self.alignment) = (Value::Null, Value::Null, Value::Null);
            self.export_settings = Value::Null;
            return;
        };
        let root = self.engine.project_path().map(std::path::Path::to_path_buf).unwrap_or_default();
        let canvas =
            |id: u64, which: &str| listed["outputs"].as_array().and_then(|o| o.iter().find(|o| o["id"] == id)).and_then(|o| canvas_of(&o[which]));
        self.outputs = project
            .outputs
            .iter()
            .map(|o| OutputRow {
                id: o.id().get(),
                name: o.name.clone(),
                method: o.method.clone(),
                image: o.image.path.resolve(&root),
                parameters: o.parameters.clone(),
                edits: fingerprint(&(&o.retouch, &o.adjustments)),
                edited: o.adjustments.is_some() || o.retouch.iter().any(|l| l.visible && !l.strokes.is_empty()),
                canvas: canvas(o.id().get(), "canvas"),
                shown_canvas: canvas(o.id().get(), "shownCanvas"),
            })
            .collect();
        self.stack_settings = self.engine.run("stack.get", json!({})).map_or(Value::Null, |v| v["settings"].clone());
        self.align_settings = self.engine.run("align.get", json!({})).map_or(Value::Null, |v| v["settings"].clone());
        self.alignment = self.engine.run("align.info", json!({})).unwrap_or(Value::Null);
        self.export_settings = self.engine.run("export.get", json!({})).map_or(Value::Null, |v| v["settings"].clone());
        let aligned: BTreeMap<u64, &Value> =
            self.alignment["run"]["frames"].as_array().into_iter().flatten().filter_map(|f| Some((f["frame"].as_u64()?, f))).collect();
        let listed = self.engine.run("project.frames", json!({})).unwrap_or(Value::Null);
        let strip = self.engine.run("filmstrip.list", json!({})).unwrap_or(Value::Null);
        let previews: BTreeMap<u64, &Value> =
            strip["frames"].as_array().into_iter().flatten().filter_map(|f| Some((f["frame"].as_u64()?, f))).collect();
        let made = &self.previews_made;
        self.frames = listed["frames"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| {
                let id = f["id"].as_u64()?;
                let file = PathBuf::from(f["file"].as_str()?);
                let strip = previews.get(&id);
                Some(FrameRow {
                    id,
                    name: file.file_name().map_or_else(|| file.display().to_string(), |n| n.to_string_lossy().into_owned()),
                    file,
                    enabled: f["enabled"].as_bool().unwrap_or(true),
                    flags: f["flags"].as_array().into_iter().flatten().filter_map(flag_name).collect(),
                    preview: strip.and_then(|s| s["preview"].as_str()).map(PathBuf::from).or_else(|| made.get(&id).map(|m| m.0.clone())),
                    aligned_preview: strip
                        .and_then(|s| s["alignedPreview"].as_str())
                        .map(PathBuf::from)
                        .or_else(|| made.get(&id).and_then(|m| m.1.clone())),
                    alignment: aligned.get(&id).map(|&a| a.clone()),
                })
            })
            .collect();
        let stale = strip["stale"].as_u64().unwrap_or(0);
        let updating = self.making_previews();
        if stale > 0 && !updating && self.previews_asked != Some(self.changes) {
            self.previews_asked = Some(self.changes);
            self.run("filmstrip.update", json!({}));
        }
    }
}

/// A flag's name, as `project.frames` lists it: a string, or `{"limit": term}` for a term that reached its limit.
fn flag_name(flag: &Value) -> Option<String> {
    match flag {
        Value::String(name) => Some(name.clone()),
        Value::Object(map) => map.keys().next().cloned(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_are_named_whatever_their_shape() {
        assert_eq!(flag_name(&json!("out-of-focus")).as_deref(), Some("out-of-focus"));
        assert_eq!(flag_name(&json!({ "limit": "shift" })).as_deref(), Some("limit"));
        assert_eq!(flag_name(&json!(3)), None);
    }

    #[test]
    fn previews_published_while_they_are_made_show_at_once() {
        let mut shell = Shell::new(EngineConfig { compute: florastack_engine::Compute::CPU, ..EngineConfig::default() }, None);
        let row = |id| FrameRow {
            id,
            name: format!("{id}.tif"),
            file: PathBuf::from(format!("{id}.tif")),
            enabled: true,
            flags: Vec::new(),
            preview: None,
            aligned_preview: None,
            alignment: None,
        };
        shell.frames = vec![row(1), row(2)];
        shell.preview_made(&json!({ "frame": 2, "preview": "p2.jpg", "alignedPreview": "a2.jpg" }));
        shell.preview_made(&json!({ "frame": 1, "preview": "p1.jpg" }));
        shell.preview_made(&json!({ "frame": 9, "preview": "gone.jpg" }));
        shell.preview_made(&json!({ "preview": "no frame.jpg" }));
        let shown: Vec<_> = shell.frames.iter().map(|f| (f.preview.clone(), f.aligned_preview.clone())).collect();
        assert_eq!(shown, [(Some(PathBuf::from("p1.jpg")), None), (Some(PathBuf::from("p2.jpg")), Some(PathBuf::from("a2.jpg")))]);
        // Kept for the lists read again before the job commits them.
        assert_eq!(shell.previews_made.keys().copied().collect::<Vec<_>>(), [1, 2, 9]);
    }
}
