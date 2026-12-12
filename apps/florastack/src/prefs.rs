//! What the app remembers between runs ([`Prefs`]): the theme, the recent projects, the folders last used, the tab
//! and the method chosen, and the Preferences dialog's settings (the memory budget, the compute device, the cache
//! folder, the autosave interval, the language, the display profile). eframe keeps them with the window's size and place and the panels'
//! widths (its `persistence`), in the app's storage folder, on this machine only.

use std::path::{Path, PathBuf};
use std::time::Duration;

use florastack_engine::Device;
use serde::{Deserialize, Serialize};

/// The key the preferences are stored under.
const KEY: &str = "florastack-prefs";
/// How many recent projects File > Open recent lists.
pub const MAX_RECENT: usize = 10;

/// The UI's theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

/// The workflow's tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    #[default]
    Stack,
    Retouch,
    Adjust,
    Export,
    Batch,
    Capture,
}

impl Tab {
    pub const ALL: [Tab; 6] = [Tab::Stack, Tab::Retouch, Tab::Adjust, Tab::Export, Tab::Batch, Tab::Capture];

    /// The tabs this build shows: all of them on the desktop; in a browser, not the batch's (which reads and writes
    /// folders) nor capture's (which needs the user's devices).
    pub fn shown() -> Vec<Tab> {
        Tab::ALL.into_iter().filter(|t| crate::dialogs::NATIVE_FILES || !matches!(t, Tab::Batch | Tab::Capture)).collect()
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Tab::Stack => "tab-stack",
            Tab::Retouch => "tab-retouch",
            Tab::Adjust => "tab-adjust",
            Tab::Export => "tab-export",
            Tab::Batch => "tab-batch",
            Tab::Capture => "tab-capture",
        }
    }
}

/// The stacking method the Stack tab runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    Average,
    #[default]
    Pyramid,
    DepthMap,
    /// The wavelet method, on the CPU only.
    Wavelet,
    /// The pyramid and the depth map, two outputs.
    Both,
}

impl Method {
    pub const ALL: [Method; 5] = [Method::Pyramid, Method::DepthMap, Method::Average, Method::Wavelet, Method::Both];

    /// The commands that stack by it, in order.
    pub fn commands(self) -> &'static [&'static str] {
        match self {
            Method::Average => &["stack.average"],
            Method::Pyramid => &["stack.pyramid"],
            Method::DepthMap => &["stack.depthMap"],
            Method::Wavelet => &["stack.wavelet"],
            Method::Both => &["stack.pyramid", "stack.depthMap"],
        }
    }

    /// Its name, as `stack.preview` and `batch.run` take it: the pyramid's for both, which batches don't offer.
    pub fn name(self) -> &'static str {
        match self {
            Method::Average => "average",
            Method::Pyramid | Method::Both => "pyramid",
            Method::DepthMap => "depth-map",
            Method::Wavelet => "wavelet",
        }
    }

    /// Whether it makes a depth map, which asks for its contrast threshold first.
    pub fn uses_depth(self) -> bool {
        matches!(self, Method::DepthMap | Method::Both)
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Method::Average => "method-average",
            Method::Pyramid => "method-pyramid",
            Method::DepthMap => "method-depth-map",
            Method::Wavelet => "method-wavelet",
            Method::Both => "method-both",
        }
    }
}

/// How two outputs are compared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Compare {
    /// One view, the first output left of a line the user drags and the second right of it.
    #[default]
    Split,
    SideBySide,
}

/// The disk the temporary projects may take by default, in GiB: the command-line tool's default too.
pub const DEFAULT_TEMPORARY_GIB: u32 = 10;

/// The app's remembered settings. See the module documentation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: Theme,
    /// Project folders, the most recent first.
    pub recent: Vec<PathBuf>,
    /// The folder the last file dialog was in.
    pub last_folder: Option<PathBuf>,
    pub tab: Tab,
    pub method: Method,
    /// Whether the filmstrip plays the frames as shot rather than aligned onto the output's canvas.
    pub film_as_shot: bool,
    pub compare: Compare,
    /// The memory stacking may use, in MiB; `None` for the budget suggested for this machine's memory.
    pub memory_mb: Option<u32>,
    /// The compute device; `None` for the engine's default, `auto`.
    pub device: Option<Device>,
    /// The cache folder: temporary projects and spilled tiles; `None` for the app's local data folder.
    pub cache_folder: Option<PathBuf>,
    /// The disk the frames warped for retouching may take in a project's cache, in MiB; `None` for the engine's 4 GiB
    /// (`cache.setSourceLimit`).
    pub source_limit_mb: Option<u32>,
    /// Days a temporary project must be unused before it is offered for the trash; `None` for the engine's 30.
    pub orphan_days: Option<u32>,
    /// The disk the temporary projects may take, in GiB, beyond which the least recently used are offered for the
    /// trash; `None` for [`DEFAULT_TEMPORARY_GIB`], 0 for no limit.
    pub temporary_gib: Option<u32>,
    /// Minutes between a project's first unsaved change and its autosave, 0 for none; `None` for the default.
    pub autosave_minutes: Option<u32>,
    /// The UI's language (`en-US`), as chosen; `None` to follow the system's (`i18n::choose`).
    pub language: Option<String>,
    /// Where the viewer's display transform comes from (`display_profile.rs`).
    pub display_profile: crate::display_profile::Choice,
}

/// The autosave interval when none is set: two minutes, a few steps' work at most.
pub const DEFAULT_AUTOSAVE_MINUTES: u32 = 2;

impl Prefs {
    /// The parameters that find the temporary projects to offer for the trash (`project.findOrphans`,
    /// `project.trashOrphans`): those unused for the days set, and those beyond the disk limit.
    pub fn orphans(&self) -> florastack_engine::Value {
        let days = self.orphan_days.unwrap_or(florastack_engine::model::Orphans::DEFAULT_DAYS);
        let gib = self.temporary_gib.unwrap_or(DEFAULT_TEMPORARY_GIB);
        let mut params = florastack_engine::json!({ "days": days });
        if gib > 0 {
            params["budgetMb"] = florastack_engine::json!(u64::from(gib) * 1024);
        }
        params
    }

    /// The preferences eframe stored, or the defaults.
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Prefs {
        let mut prefs: Prefs = storage.and_then(|s| s.get_string(KEY)).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        if !Tab::shown().contains(&prefs.tab) {
            prefs.tab = Tab::default();
        }
        prefs
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        if let Ok(text) = serde_json::to_string(self) {
            storage.set_string(KEY, text);
        }
    }

    /// Puts `project` at the top of the recent projects.
    pub fn remember(&mut self, project: &Path) {
        self.recent.retain(|p| p != project);
        self.recent.insert(0, project.to_path_buf());
        self.recent.truncate(MAX_RECENT);
    }

    /// Drops the recent projects whose folder is gone.
    pub fn forget_missing(&mut self) {
        self.recent.retain(|p| florastack_engine::fs::path_is_dir(p));
    }

    /// How long after a project's first unsaved change it is saved; `None` for never.
    pub fn autosave(&self) -> Option<Duration> {
        let minutes = self.autosave_minutes.unwrap_or(DEFAULT_AUTOSAVE_MINUTES);
        (minutes > 0).then(|| Duration::from_secs(u64::from(minutes) * 60))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_projects_are_most_recent_first_without_duplicates() {
        let mut prefs = Prefs::default();
        for i in 0..12 {
            prefs.remember(Path::new(&format!("/p{i}")));
        }
        prefs.remember(Path::new("/p5"));
        assert_eq!(prefs.recent.len(), MAX_RECENT);
        assert_eq!(prefs.recent[0], Path::new("/p5"));
        assert_eq!(prefs.recent.iter().filter(|p| *p == Path::new("/p5")).count(), 1);
        prefs.forget_missing();
        assert!(prefs.recent.is_empty(), "none of them exists");
    }

    #[test]
    fn preferences_round_trip_and_unknown_or_missing_fields_are_fine() {
        let prefs = Prefs { theme: Theme::Light, tab: Tab::Export, method: Method::DepthMap, ..Prefs::default() };
        let text = serde_json::to_string(&prefs).unwrap();
        assert_eq!(serde_json::from_str::<Prefs>(&text).unwrap(), prefs);
        let partial: Prefs = serde_json::from_str(r#"{ "theme": "light", "future": 1 }"#).unwrap();
        assert_eq!(partial.theme, Theme::Light);
        let machine = Prefs { memory_mb: Some(2048), device: Some(Device::Cpu), autosave_minutes: Some(0), ..Prefs::default() };
        assert_eq!(serde_json::from_str::<Prefs>(&serde_json::to_string(&machine).unwrap()).unwrap(), machine);
    }

    #[test]
    fn autosave_defaults_to_two_minutes_and_zero_turns_it_off() {
        assert_eq!(Prefs::default().autosave(), Some(Duration::from_secs(120)));
        assert_eq!(Prefs { autosave_minutes: Some(5), ..Prefs::default() }.autosave(), Some(Duration::from_secs(300)));
        assert_eq!(Prefs { autosave_minutes: Some(0), ..Prefs::default() }.autosave(), None);
    }
}
