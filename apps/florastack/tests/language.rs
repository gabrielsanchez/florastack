//! Choosing the UI's language, headless (`egui_kittest`, through AccessKit): View > Language and the Preferences
//! dialog, what is remembered, and a remembered language that the app doesn't have. The app in these tests never reads
//! the system's languages (`i18n::follow_system`), so that they run in English on every machine; which of a system's
//! languages the app takes is tested in `src/i18n.rs`.

mod common;

use common::{app, drop_files, frames, settle};
use egui::epaint::text::{FallbackRequest, FontProvider as _};
use egui::{FontFamily, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use florastack_app::app::{Dialog, FloraStackApp, Options};
use florastack_app::prefs::Prefs;

/// Opens View > Language.
fn language_menu(harness: &mut egui_kittest::Harness<'_, FloraStackApp>) {
    harness.get_by_label("View").click();
    harness.run_steps(2);
    harness.get_by_label_contains("Language").click();
    harness.run_steps(3);
}

#[test]
fn the_language_is_chosen_from_the_menu_or_left_to_the_system() {
    let (dir, mut harness) = app("language");
    assert_eq!(harness.state().prefs.language, None, "the system's, until another is chosen");
    language_menu(&mut harness);
    harness.get_by_label("English").click();
    harness.run_steps(2);
    assert_eq!(harness.state().prefs.language.as_deref(), Some("en-US"), "English chosen is remembered as such, whatever the system's");
    assert_eq!(florastack_app::i18n::language(), "en-US");

    // The Preferences dialog shows the same choice, and OK keeps it.
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    harness.run_steps(2);
    let Some(Dialog::Preferences(form)) = harness.state().dialog.clone() else { panic!("the Preferences dialog") };
    assert_eq!(form.language.as_deref(), Some("en-US"));
    settle(&mut harness, "OK");
    harness.get_by_label("OK").click();
    harness.run_steps(3);
    assert!(harness.state().dialog.is_none());
    assert_eq!(harness.state().prefs.language.as_deref(), Some("en-US"));

    // Back to the system's, from the menu and from the dialog's form alike.
    language_menu(&mut harness);
    harness.get_by_label("System default (English)").click();
    harness.run_steps(2);
    assert_eq!(harness.state().prefs.language, None);
    let mut changed = (*form).clone();
    let ctx = harness.ctx.clone();
    assert!(harness.state_mut().apply_preferences(&ctx, &changed));
    assert_eq!(harness.state().prefs.language.as_deref(), Some("en-US"));
    changed.language = None;
    assert!(harness.state_mut().apply_preferences(&ctx, &changed));
    assert_eq!(harness.state().prefs.language, None);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn japanese_file_names_draw_with_the_system_s_fonts() {
    let request = FallbackRequest { cluster: "あ", family: &FontFamily::Proportional };
    if egui_system_font_provider::SystemFontProvider::new().font_for(&request).is_none() {
        florastack_testkit::skip!(Font, "no font installed here has Japanese characters");
        return;
    }
    let (dir, mut harness) = app("japanese-names");
    let ctx = harness.ctx.clone();
    harness.state_mut().use_system_fonts(&ctx);
    harness.step();
    let names = ["「花」マクロー１.png", "花の蕊・２枚目.png", "深度合成、３.png", "直射日光（４）.png"];
    let files: Vec<_> = frames(&dir.join("frames"))
        .into_iter()
        .zip(names)
        .map(|(file, name)| {
            let renamed = file.with_file_name(name);
            std::fs::rename(file, &renamed).unwrap();
            renamed
        })
        .collect();
    drop_files(&mut harness, &files);
    // egui_kittest panics when it draws a character that no font has.
    harness.run_steps(8);
    for name in names {
        assert!(harness.query_all_by_label_contains(name).next().is_some(), "{name} is in the list of frames");
    }
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_remembered_language_the_app_lacks_leaves_the_system_s() {
    let dir = std::env::temp_dir().join(format!("florastack-app-language-lacking-{}", std::process::id()));
    let engine = florastack_engine::EngineConfig {
        temporary_projects: Some(dir.join("temporary")),
        compute: florastack_engine::Compute::CPU,
        ..florastack_engine::EngineConfig::default()
    };
    let options = Options { engine, files: Vec::new() };
    let prefs = Prefs { language: Some("tlh".to_owned()), ..Prefs::default() };
    let mut harness = egui_kittest::Harness::builder()
        .with_size([1400.0, 900.0])
        .build_eframe(|cc| FloraStackApp::with_context(&cc.egui_ctx, options, prefs, None));
    harness.step();
    assert_eq!(florastack_app::i18n::language(), "en-US");
    harness.get_by_label("File");
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}
