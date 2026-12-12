//! The Preferences dialog ([`Form`]): how much memory stacking may use (by default a quarter of the memory installed,
//! with why), the compute device and the GPU's self-test, the cache folder and what it takes, the autosave interval,
//! the theme and the language. The machine's settings go to the engine (`compute.set`, `cache.setFolder`; the GPU's
//! test is `compute.test`; the age at which temporary projects are offered for the trash goes with
//! `project.findOrphans`) and are remembered in [`crate::prefs::Prefs`], which the app hands to the engine again at
//! startup. FloraStack sends nothing anywhere: no telemetry, no crash reports, no update
//! checks, and the dialog says so.

use std::path::PathBuf;

use florastack_engine::model::Orphans;
use florastack_engine::{Device, Value, json};

use crate::app::{Dialog, FloraStackApp};
use crate::i18n::{LANGUAGES, tr, tr_args};
use crate::prefs::{DEFAULT_AUTOSAVE_MINUTES, Theme};

/// The memory budgets the dialog allows, in MiB.
const MEMORY_RANGE: std::ops::RangeInclusive<u32> = 256..=262_144;
/// The retouch sources' disk limits the dialog allows, in MiB (up to 1 TiB), and the engine's default.
const SOURCE_LIMIT_RANGE: std::ops::RangeInclusive<u32> = 0..=1_048_576;
pub const DEFAULT_SOURCE_LIMIT_MB: u32 = 4096;

/// The Preferences dialog's state: what it shows and what the user changes, applied by OK.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub memory_mb: u32,
    pub device: Device,
    /// The cache folder; empty for the app's local data folder.
    pub cache_folder: String,
    /// The memory budget, the device and the cache folder when the dialog opened: each changes only when the user
    /// changes it.
    opened: (u32, Device, String),
    /// Days unused before a temporary project is offered for the trash.
    pub orphan_days: u32,
    /// The disk the temporary projects may take, in GiB, 0 for no limit.
    pub temporary_gib: u32,
    /// The disk the frames warped for retouching may take in a project's cache, in MiB (`cache.setSourceLimit`).
    pub source_limit_mb: u32,
    pub autosave_minutes: u32,
    pub theme: Theme,
    /// The language chosen, `None` to follow the system's.
    pub language: Option<String>,
    /// Where the viewer's display transform comes from, and the profile file's path as typed.
    pub display: crate::display_profile::Choice,
    pub display_file: String,
    /// What the engine said of its device and memory (`compute.info`) and of its caches (`cache.info`).
    pub compute: Value,
    pub caches: Value,
}

impl Form {
    /// The form for the app's current settings.
    pub fn new(app: &mut FloraStackApp) -> Form {
        let compute = app.shell.run("compute.info", json!({})).unwrap_or(Value::Null);
        let caches = app.shell.run("cache.info", json!({})).unwrap_or(Value::Null);
        let budget = compute["memory"]["budgetMb"].as_u64().and_then(|m| u32::try_from(m).ok()).unwrap_or(1024);
        let device = serde_json::from_value(compute["preference"].clone()).unwrap_or_default();
        let cache_folder = app.prefs.cache_folder.as_ref().map(|f| f.display().to_string()).unwrap_or_default();
        let memory_mb = app.prefs.memory_mb.unwrap_or(budget);
        Form {
            memory_mb,
            device,
            opened: (memory_mb, device, cache_folder.clone()),
            cache_folder,
            orphan_days: app.prefs.orphan_days.unwrap_or(Orphans::DEFAULT_DAYS),
            temporary_gib: app.prefs.temporary_gib.unwrap_or(crate::prefs::DEFAULT_TEMPORARY_GIB),
            source_limit_mb: app.prefs.source_limit_mb.unwrap_or(DEFAULT_SOURCE_LIMIT_MB),
            autosave_minutes: app.prefs.autosave_minutes.unwrap_or(DEFAULT_AUTOSAVE_MINUTES),
            theme: app.prefs.theme,
            language: app.prefs.language.clone(),
            display_file: match &app.prefs.display_profile {
                crate::display_profile::Choice::File(path) => path.display().to_string(),
                _ => String::new(),
            },
            display: app.prefs.display_profile.clone(),
            compute,
            caches,
        }
    }

    fn suggested_mb(&self) -> u32 {
        self.compute["memory"]["suggestedMb"].as_u64().and_then(|m| u32::try_from(m).ok()).unwrap_or(1024)
    }
}

/// The string that warns of a cache folder on a `removable` or `network` drive, where the system may delete what is
/// moved to the trash.
pub(crate) fn drive_warning(drive: &str) -> &'static str {
    if drive == "network" { "drive-network" } else { "drive-removable" }
}

/// The choice that follows the system's language, with the language that is now.
fn follow_label() -> String {
    tr_args("language-system", &[("name", crate::i18n::system_language().name.into())])
}

/// A language's name as the lists show it, marked when its translation is yet to be reviewed (`beta`).
fn language_label(name: &str, beta: bool) -> String {
    if beta { tr_args("language-beta", &[("name", name.into())]) } else { name.to_owned() }
}

/// The languages to choose from, which the dialog and View > Language list: the system's, and each of the app's under
/// its own name, so that it is found whatever language the UI is in.
pub(crate) fn languages(ui: &mut egui::Ui, chosen: &mut Option<String>) {
    ui.selectable_value(chosen, None, follow_label());
    for language in LANGUAGES {
        ui.selectable_value(chosen, Some(language.tag.to_owned()), language_label(language.name, language.beta));
    }
}

/// A heading of the dialog's sections.
fn section(ui: &mut egui::Ui, key: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(tr(key)).strong());
}

/// The dialog: whether it closes, and the state it keeps.
pub fn dialog(app: &mut FloraStackApp, ui: &mut egui::Ui, mut form: Form) -> (bool, Form) {
    let mut close = false;
    ui.heading(tr("prefs-title"));
    egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
        memory(ui, &mut form);
        compute(app, ui, &mut form);
        cache(app, ui, &mut form);
        section(ui, "prefs-autosave");
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut form.autosave_minutes).range(0..=120).suffix(tr("prefs-minutes")));
            ui.weak(tr("prefs-autosave-help"));
        });
        section(ui, "prefs-appearance");
        ui.horizontal(|ui| {
            ui.label(tr("prefs-theme"));
            ui.radio_value(&mut form.theme, Theme::Dark, tr("prefs-theme-dark"));
            ui.radio_value(&mut form.theme, Theme::Light, tr("prefs-theme-light"));
        });
        ui.horizontal(|ui| {
            ui.label(tr("prefs-language"));
            let chosen = LANGUAGES.iter().find(|l| form.language.as_deref() == Some(l.tag));
            let shown = chosen.map_or_else(follow_label, |l| language_label(l.name, l.beta));
            egui::ComboBox::from_id_salt("prefs.language").selected_text(shown).show_ui(ui, |ui| languages(ui, &mut form.language));
        });
        display(app, ui, &mut form);
        section(ui, "prefs-privacy");
        ui.label(tr_args("prefs-no-telemetry", &[("name", florastack_engine::branding::DISPLAY_NAME.into())]));
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button(tr("prefs-ok")).clicked() {
            close = app.apply_preferences(ui.ctx(), &form);
        }
        if ui.button(tr("cancel")).clicked() {
            close = true;
        }
    });
    (close, form)
}

/// The memory budget, with the one suggested for this machine and what it does.
fn memory(ui: &mut egui::Ui, form: &mut Form) {
    section(ui, "prefs-memory");
    let suggested = form.suggested_mb();
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut form.memory_mb).range(MEMORY_RANGE).speed(64.0).suffix(" MiB"));
        if ui.add_enabled(form.memory_mb != suggested, egui::Button::new(tr("prefs-memory-suggested"))).clicked() {
            form.memory_mb = suggested;
        }
    });
    let installed = form.compute["memory"]["installedMb"].as_u64();
    let line = match installed {
        Some(mb) => {
            #[allow(clippy::cast_precision_loss, reason = "a size in gigabytes, shown rounded")]
            let gb = mb as f64 / 1024.0;
            tr_args("prefs-memory-installed", &[("installed", format!("{gb:.0}").into()), ("suggested", suggested.into())])
        }
        None => tr_args("prefs-memory-unknown", &[("suggested", suggested.into())]),
    };
    ui.weak(line);
    ui.label(tr("prefs-memory-help"));
}

/// The compute device and the GPU's self-test, with what it found.
fn compute(app: &mut FloraStackApp, ui: &mut egui::Ui, form: &mut Form) {
    section(ui, "prefs-compute");
    for (device, label, tip) in [
        (Device::Auto, "prefs-device-auto", "tip-device-auto"),
        (Device::Cpu, "prefs-device-cpu", "tip-device-cpu"),
        (Device::Gpu, "prefs-device-gpu", "tip-device-gpu"),
    ] {
        ui.radio_value(&mut form.device, device, tr(label)).on_hover_text(tr(tip));
    }
    let testing = app.shell.running(&["compute.test"]);
    ui.horizontal(|ui| {
        if ui.add_enabled(!testing, egui::Button::new(tr("prefs-test-gpu"))).on_hover_text(tr("tip-test-gpu")).clicked() {
            let device = if form.device == Device::Cpu { Device::Auto } else { form.device };
            app.shell.run("compute.test", json!({ "device": device }));
        }
        if testing {
            ui.spinner();
        }
    });
    let tested = app.shell.tested.as_ref().unwrap_or(&form.compute);
    let result = match tested["device"].as_str() {
        Some("gpu") => tr_args("prefs-gpu-passed", &[("name", tested["adapter"]["name"].as_str().unwrap_or("").to_owned().into())]),
        Some(_) => tr_args("prefs-gpu-unused", &[("reason", tested["reason"].as_str().unwrap_or("").to_owned().into())]),
        None => String::new(),
    };
    ui.weak(result);
}

/// The display profile: Automatic, sRGB or a file, and what the viewer shows through now.
fn display(app: &FloraStackApp, ui: &mut egui::Ui, form: &mut Form) {
    use crate::display_profile::Choice;
    section(ui, "prefs-display");
    ui.horizontal(|ui| {
        ui.radio_value(&mut form.display, Choice::Automatic, tr("prefs-display-automatic")).on_hover_text(tr("tip-display-automatic"));
        ui.radio_value(&mut form.display, Choice::Srgb, tr("prefs-display-srgb")).on_hover_text(tr("tip-display-srgb"));
        let file = Choice::File(PathBuf::from(form.display_file.trim()));
        ui.radio_value(&mut form.display, file, tr("prefs-display-file")).on_hover_text(tr("tip-display-file"));
    });
    if matches!(form.display, Choice::File(_)) {
        ui.horizontal(|ui| {
            let label = ui.label(tr("prefs-display-file")).id;
            if ui.add(egui::TextEdit::singleline(&mut form.display_file).desired_width(300.0)).labelled_by(label).changed() {
                form.display = Choice::File(PathBuf::from(form.display_file.trim()));
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.button(tr("browse")).clicked()
                && let Some(file) = crate::dialogs::read_file(("ICC", &["icc", "icm"]))
            {
                form.display_file = file.display().to_string();
                form.display = Choice::File(file);
            }
        });
    }
    ui.weak(tr("prefs-display-help"));
    if let Some(decided) = &app.display.decided {
        ui.label(decided.describe());
    }
}

/// The cache folder, and what the caches take, with a clean-up of what crashed runs left.
fn cache(app: &mut FloraStackApp, ui: &mut egui::Ui, form: &mut Form) {
    section(ui, "prefs-cache");
    ui.horizontal(|ui| {
        let default = crate::app::local_data().map(|d| d.display().to_string()).unwrap_or_default();
        ui.add(egui::TextEdit::singleline(&mut form.cache_folder).hint_text(default).desired_width(300.0));
        #[cfg(not(target_arch = "wasm32"))]
        if ui.button(tr("browse")).clicked()
            && let Some(folder) = crate::dialogs::read_folder(None)
        {
            form.cache_folder = folder.display().to_string();
        }
    });
    ui.weak(tr("prefs-cache-help"));
    // Where the system may delete what orphan cleanup moves to the trash.
    if let Some(drive @ ("removable" | "network")) = form.caches["temporaryProjects"]["drive"].as_str() {
        ui.colored_label(ui.visuals().warn_fg_color, tr(drive_warning(drive)));
    }
    ui.horizontal(|ui| {
        ui.label(tr("prefs-orphan-days"));
        ui.add(egui::DragValue::new(&mut form.orphan_days).range(1..=3650).suffix(tr("prefs-days")));
    })
    .response
    .on_hover_text(tr("tip-orphan-days"));
    ui.horizontal(|ui| {
        ui.label(tr("prefs-temporary-limit"));
        ui.add(egui::DragValue::new(&mut form.temporary_gib).range(0..=1_048_576).suffix(" GiB"));
        if form.temporary_gib == 0 {
            ui.weak(tr("prefs-no-limit"));
        }
    })
    .response
    .on_hover_text(tr("tip-temporary-limit"));
    ui.horizontal(|ui| {
        ui.label(tr("prefs-source-limit"));
        ui.add(egui::DragValue::new(&mut form.source_limit_mb).range(SOURCE_LIMIT_RANGE).speed(64).suffix(" MiB"));
    })
    .response
    .on_hover_text(tr("tip-source-limit"));
    let size = |key: &str| form.caches[key]["bytes"].as_u64().map(crate::export_tab::size_text);
    let rows = [
        ("prefs-cache-projects", size("temporaryProjects")),
        ("prefs-cache-tiles", size("tiles")),
        ("prefs-cache-project", size("project")),
        ("prefs-cache-sources", size("retouchSources")),
    ];
    egui::Grid::new("prefs.caches").show(ui, |ui| {
        for (label, size) in rows {
            if let Some(size) = size {
                ui.label(tr(label));
                ui.label(size);
                ui.end_row();
            }
        }
    });
    if ui.button(tr("prefs-cache-clean")).on_hover_text(tr("tip-cache-clean")).clicked() {
        app.shell.run("cache.removeAbandoned", json!({}));
        form.caches = app.shell.run("cache.info", json!({})).unwrap_or(Value::Null);
    }
}

impl FloraStackApp {
    /// Opens the Preferences dialog.
    pub fn open_preferences(&mut self) {
        self.shell.tested = None;
        let form = Form::new(self);
        self.dialog = Some(Dialog::Preferences(Box::new(form)));
    }

    /// Shows the UI in the language `chosen`, or the system's for `None`, from the next frame on, and remembers it.
    pub fn choose_language(&mut self, ctx: &egui::Context, chosen: Option<String>) {
        if self.prefs.language != chosen {
            crate::i18n::choose(chosen.as_deref());
            self.prefs.language = chosen;
            ctx.request_repaint();
        }
    }

    /// Applies the dialog's settings and remembers them: the device and the memory budget when they were changed
    /// (`compute.set`), the cache folder when it was changed (`cache.setFolder`; the app's local data folder when it
    /// was emptied), autosave, the theme and the language. Whether the engine took them all: the dialog stays open
    /// otherwise, with its message.
    pub fn apply_preferences(&mut self, ctx: &egui::Context, form: &Form) -> bool {
        let (memory_mb, device, opened_folder) = &form.opened;
        let mut applied = true;
        if (form.memory_mb, form.device) != (*memory_mb, *device) {
            applied = self.shell.run("compute.set", json!({ "device": form.device, "memoryMb": form.memory_mb })).is_some();
            self.shell.forget_compute();
            if applied {
                self.prefs.memory_mb = (form.memory_mb != form.suggested_mb()).then_some(form.memory_mb);
                self.prefs.device = (form.device != Device::Auto).then_some(form.device);
            }
        }
        let folder = form.cache_folder.trim();
        if folder != opened_folder.trim() {
            let target = if folder.is_empty() { crate::app::local_data() } else { Some(PathBuf::from(folder)) };
            if let Some(target) = target
                && self.set_cache_folder(&target)
            {
                self.prefs.cache_folder = (!folder.is_empty()).then(|| PathBuf::from(folder));
            } else {
                applied = false;
            }
        }
        if form.source_limit_mb != self.prefs.source_limit_mb.unwrap_or(DEFAULT_SOURCE_LIMIT_MB) {
            if self.set_source_limit(form.source_limit_mb) {
                self.prefs.source_limit_mb = (form.source_limit_mb != DEFAULT_SOURCE_LIMIT_MB).then_some(form.source_limit_mb);
            } else {
                applied = false;
            }
        }
        self.prefs.orphan_days = (form.orphan_days != Orphans::DEFAULT_DAYS).then_some(form.orphan_days);
        self.prefs.temporary_gib = (form.temporary_gib != crate::prefs::DEFAULT_TEMPORARY_GIB).then_some(form.temporary_gib);
        self.prefs.autosave_minutes = (form.autosave_minutes != DEFAULT_AUTOSAVE_MINUTES).then_some(form.autosave_minutes);
        self.set_autosave();
        self.choose_language(ctx, form.language.clone());
        if self.prefs.display_profile == form.display {
            // The same file may have been calibrated again: read it again.
            self.display.refresh();
        } else {
            self.prefs.display_profile = form.display.clone();
        }
        if self.prefs.theme != form.theme {
            self.prefs.theme = form.theme;
            crate::app::apply_theme(ctx, form.theme);
        }
        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_translation_yet_to_be_reviewed_says_so_in_the_lists() {
        assert_eq!(language_label("Deutsch", true), "Deutsch (beta)");
        assert_eq!(language_label("Deutsch", false), "Deutsch");
    }
}
