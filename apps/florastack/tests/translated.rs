//! What the engine says, in the UI's language, headless (`egui_kittest`): the undo steps' names, the stages of jobs, the
//! built-in presets and what introduces an error. In a test binary of its own, with one test, since the language is the
//! whole process's.

mod common;

use common::{app, drop_files, frames, until};
use egui_kittest::kittest::Queryable;
use florastack_app::app::Dialog;
use florastack_app::presets::Source;
use florastack_engine::{JobState, json};

/// A translation that has only what this test looks at.
const GERMAN: &str = "\
command-align-set-title = Ausrichtung einstellen
command-align-run-title = Bilder ausrichten
stage-aligning-frames = Bilder werden ausgerichtet
built-in-landscape-name = Landschaft
built-in-landscape-description = Vom Vordergrund bis zum Horizont.
error-not-found = „{ $command }“ braucht etwas, das es nicht gibt.
action-undo-named = { $what } rückgängig machen
";

#[test]
fn the_engine_s_texts_show_in_the_ui_s_language() {
    let (dir, mut harness) = app("translated");
    drop_files(&mut harness, &frames(&dir.join("frames")));
    until(&mut harness, "the frames", |a| a.shell.frames.len() == 4 && !a.shell.busy());
    let aligning = harness.state_mut().shell.join_or_start("align.run", json!({})).expect("a job");
    until(&mut harness, "the alignment", |a| !a.shell.busy());
    florastack_app::i18n::use_strings("de", GERMAN);

    // A built-in preset, in the menu and the dialog that applies it; one without a translation stays in English.
    harness.get_by_label("Presets").click();
    harness.run_steps(2);
    harness.get_by_label("Microscope");
    harness.get_by_label("Landschaft").click();
    harness.run_steps(2);
    let Some(Dialog::ApplyPreset(applying)) = harness.state().dialog.clone() else { panic!("the preset's dialog") };
    assert_eq!(applying.source, Source::BuiltIn("landscape".to_owned()));
    assert_eq!((applying.name.as_str(), applying.description.as_str()), ("Landschaft", "Vom Vordergrund bis zum Horizont."));
    harness.state_mut().dialog = None;

    // The undo step, by the command that made it.
    assert!(harness.state_mut().shell.run("align.set", json!({ "rotation": false })).is_some());
    harness.run_steps(2);
    harness.get_by_label("Edit").click();
    harness.run_steps(2);
    harness.get_by_label_contains("Ausrichtung einstellen rückgängig machen");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);

    // A running job's stage: the alignment's, as it was while it ran.
    let mut job = harness.state().shell.engine().job(aligning).expect("the engine remembers it");
    job.state = JobState::Running;
    job.progress.stage = Some("Aligning frames".to_owned());
    harness.state_mut().shell.jobs.insert(aligning, job);
    harness.run_steps(2);
    assert!(
        harness.query_by(|node| node.value().or_else(|| node.label()).is_some_and(|text| text.contains("Bilder werden ausgerichtet"))).is_some(),
        "the stage beside the progress"
    );
    harness.state_mut().shell.jobs.remove(&aligning);

    // An error: the sentence for its kind, with the command's title, and then its message in English.
    assert!(harness.state_mut().shell.run("align.setMaster", json!({ "frame": 999 })).is_none());
    let notice = harness.state().shell.notices.last().cloned().expect("a notice");
    assert!(
        notice.error && notice.text.starts_with("„") && notice.text.contains("“ braucht etwas, das es nicht gibt. there is no "),
        "{}",
        notice.text
    );

    // One of the app's own languages, whole: the menus, and an error.
    florastack_app::i18n::choose(Some("es"));
    assert_eq!(florastack_app::i18n::language(), "es");
    harness.run_steps(2);
    harness.get_by_label("Archivo");
    assert!(harness.query_by_label("File").is_none());
    assert!(harness.state_mut().shell.run("align.setMaster", json!({ "frame": 999 })).is_none());
    let spanish = harness.state().shell.notices.last().map(|n| n.text.clone()).unwrap_or_default();
    assert!(spanish.starts_with("“Usar como toma maestra” necesita algo que no existe. there is no "), "{spanish}");

    // An output's description keeps a German noun's capital, which other languages lower-case.
    florastack_app::i18n::choose(Some("de"));
    let pyramid = florastack_app::stack_tab::made_with("pyramid", &json!({ "grit": 0.25 }));
    assert_eq!(pyramid, "Pyramide · Kornglättung 0.25");
    florastack_app::i18n::choose(Some("fr"));
    let pyramid = florastack_app::stack_tab::made_with("pyramid", &json!({ "grit": 0.25 }));
    assert_eq!(pyramid, "Pyramide · réduction du grain 0.25");

    // In English again, the message alone.
    florastack_app::i18n::choose(None);
    assert!(harness.state_mut().shell.run("align.setMaster", json!({ "frame": 999 })).is_none());
    assert!(harness.state().shell.notices.last().is_some_and(|n| n.text.starts_with("there is no ")));
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}
