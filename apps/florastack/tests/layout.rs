//! That the panels' texts fit in every language, headless (`egui_kittest`): a row that can't wrap widens the settings
//! panel at the viewer's expense. In a test binary of its own, with one test, since the language is the whole process's.

mod common;

use common::{app, drop_files, frames, japanese_fonts, until};
use egui_kittest::kittest::Queryable;
use florastack_app::i18n::{LANGUAGES, choose, tr};
use florastack_app::prefs::Tab;
use florastack_engine::json;

/// The widest the settings panel may grow, from 300 points, to hold what a tab shows. The longest slider of the advanced
/// settings ("Smallest movement flagged (px)", with its "?") takes it to 397 in English.
const WIDEST: f32 = 420.0;

#[test]
fn no_language_widens_the_settings_panel() {
    let (dir, mut harness) = app("layout");
    drop_files(&mut harness, &frames(&dir.join("frames")));
    until(&mut harness, "the frames", |a| a.shell.frames.len() == 4 && !a.shell.busy());
    for command in ["align.run", "stack.pyramid", "stack.depthMap"] {
        harness.state_mut().shell.join_or_start(command, json!({})).expect("a job");
        until(&mut harness, command, |a| !a.shell.busy());
    }
    // A mask with a shape of each kind that has settings, for the Adjust tab.
    let output = harness.state().shell.outputs.last().expect("the outputs").id;
    let shapes = [
        json!({ "kind": "linear", "start": [0.0, 0.0], "end": [0.0, 0.5] }),
        json!({ "kind": "radial", "center": [0.5, 0.5], "radius_x": 0.2, "radius_y": 0.2, "angle": 0.0, "feather": 50.0 }),
        json!({ "kind": "brush", "strokes": [] }),
        json!({ "kind": "luminance", "low": 0.2, "high": 0.8, "low_feather": 0.1, "high_feather": 0.1 }),
        json!({ "kind": "color", "samples": [], "refine": 50.0 }),
        json!({ "kind": "depth", "from": 0.2, "to": 0.8, "feather": 0.1 }),
    ];
    let mask = json!({ "components": shapes.map(|shape| json!({ "shape": shape })), "adjust": {} });
    let added = harness.state_mut().shell.run("adjust.addMask", json!({ "output": output, "mask": mask })).expect("a mask");
    let mask = added["mask"].as_u64().and_then(|id| u32::try_from(id).ok());
    // The Stack tab's advanced settings, which stay open, for a method with rows of choices.
    harness.state_mut().prefs.tab = Tab::Stack;
    harness.run_steps(2);
    harness.get_by_label("Advanced").click();
    harness.run_steps(20);

    // Japanese draws with the system's fonts, as in the app's window, where a font has it.
    let japanese = japanese_fonts(&mut harness);
    let mut wide = Vec::new();
    for language in LANGUAGES {
        if language.tag == "ja" && !japanese {
            continue;
        }
        choose(Some(language.tag));
        for tab in Tab::ALL {
            harness.state_mut().prefs.tab = tab;
            // As wide as it starts, so that what another tab needed doesn't count.
            harness.ctx.data_mut(egui::util::IdTypeMap::remove_by_type::<egui::PanelState>);
            harness.run_steps(8);
            if tab == Tab::Adjust {
                until(&mut harness, "the output open for adjusting", |a| a.adjust.output == Some(output) && !a.shell.busy());
                harness.state_mut().adjust.selected = mask;
                harness.run_steps(8);
                assert!(harness.query_all_by_label(&tr("adjust-low-feather")).next().is_some(), "the mask's shapes are shown");
            }
            // From the tab's name at the panel's top left, the rightmost of the two on screen, to the window's edge.
            let title = tr(tab.label_key());
            let left = harness.get_all_by_label(&title).map(|node| node.rect().left()).fold(0.0, f32::max);
            let width = harness.ctx.content_rect().right() - left;
            assert!(width < 700.0, "{title} heads the settings panel");
            if width > WIDEST {
                wide.push(format!("{title} in {}: {width} points", language.tag));
            }
        }
    }
    choose(None);
    assert!(wide.is_empty(), "a tab's texts don't fit: let the row wrap, or shorten them: {wide:#?}");
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}
