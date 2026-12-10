//! The Adjust tab, headless (`egui_kittest`): an output opened from the tab and previewed, a radial mask added from
//! the menu and its center dragged on the image, a brush mask painted by dragging and the stroke undone from the
//! keyboard, the output compared with itself before its adjustments, and everything reset; the output turned, mirrored,
//! straightened and cropped, with masks painted where they show. Stacking runs on the CPU, the view without a GPU
//! renderer.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::{app, drop_files, frames, until};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use florastack_app::FloraStackApp;
use florastack_engine::adjust::Shape;

/// The masks of the output open for adjusting, as the project holds them.
fn masks(app: &FloraStackApp) -> Vec<florastack_engine::adjust::Mask> {
    let id = app.adjust.output.unwrap();
    let project = app.shell.engine().project().unwrap();
    let output = project.outputs.iter().find(|o| o.id().get() == id).unwrap();
    output.adjustments.as_ref().map(|a| serde_json::from_value::<florastack_engine::adjust::Settings>(a.clone()).unwrap().masks).unwrap_or_default()
}

/// Drags the pointer from `from` to `to` with the left button, in `steps` moves.
fn drag(harness: &mut Harness<'_, FloraStackApp>, from: egui::Pos2, to: egui::Pos2, steps: usize) {
    harness.event(Event::PointerMoved(from));
    harness.step();
    harness.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    harness.step();
    for i in 1..=steps {
        #[allow(clippy::cast_precision_loss)] // A few steps.
        let t = i as f32 / steps as f32;
        harness.event(Event::PointerMoved(from + (to - from) * t));
        harness.step();
    }
    harness.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    harness.step();
}

#[test]
fn masks_are_added_moved_painted_and_undone_from_the_tab() {
    let (dir, mut harness) = app("adjust-tab");
    drop_files(&mut harness, &frames(&dir.join("photos")));
    until(&mut harness, "the frames", |app| app.shell.frames.len() == 4);
    harness.get_by_label("Align").click();
    until(&mut harness, "the alignment", |app| app.aligned() && !app.shell.busy());
    harness.get_by_label("Stack frames").click();
    until(&mut harness, "the output", |app| app.shell.outputs.len() == 1 && !app.shell.busy());

    // The tab opens the output on its own and shows its preview.
    harness.get_by_label("Adjust").click();
    until(&mut harness, "the output's preview", |app| app.adjust.is_shown() && !app.shell.busy());

    // A radial gradient from the menu, selected; its center dragged to the left.
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Radial gradient").click();
    harness.run_steps(2);
    until(&mut harness, "the mask", |app| masks(app).len() == 1 && !app.shell.busy());
    assert_eq!(harness.state().adjust.selected, Some(masks(harness.state())[0].id));
    let image = harness.state().adjust.image_rect.unwrap();
    drag(&mut harness, image.center(), image.center() - egui::vec2(image.width() * 0.25, 0.0), 6);
    until(&mut harness, "the center moved", |app| {
        matches!(masks(app)[0].components[0].shape, Shape::Radial { center, .. } if center[0] < 0.4) && !app.shell.busy()
    });
    assert_eq!(harness.state().shell.engine().undo_label(), Some("Set mask"), "the whole drag is one step");

    // A brush mask, painted by dragging across the image; undone from the keyboard.
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Brush").click();
    harness.run_steps(2);
    until(&mut harness, "the brush mask", |app| masks(app).len() == 2 && !app.shell.busy());
    let image = harness.state().adjust.image_rect.unwrap();
    let start = image.left_center() + egui::vec2(image.width() * 0.2, 0.0);
    drag(&mut harness, start, start + egui::vec2(image.width() * 0.5, 10.0), 8);
    let strokes = |app: &FloraStackApp| {
        masks(app).iter().flat_map(|m| &m.components).map(|c| if let Shape::Brush { strokes } = &c.shape { strokes.len() } else { 0 }).sum::<usize>()
    };
    until(&mut harness, "the stroke", |app| strokes(app) == 1 && !app.shell.busy());
    assert_eq!(harness.state().shell.engine().undo_label(), Some("Brush stroke"));
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    until(&mut harness, "the undo", |app| strokes(app) == 0);

    // Before: the output without its adjustments, at the preview's size.
    harness.get_by_label("Before").click();
    until(&mut harness, "the before picture", |app| app.shell.engine().adjust().is_some_and(|v| v.before().is_some()) && !app.shell.busy());

    // Reset all: no masks, one step that undo takes back.
    harness.get_by_label("Reset all").click();
    until(&mut harness, "the reset", |app| masks(app).is_empty());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    until(&mut harness, "the reset undone", |app| masks(app).len() == 2);
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_ai_mask_asks_for_the_model_it_needs() {
    let (dir, mut harness) = app("adjust-tab-ai");
    drop_files(&mut harness, &frames(&dir.join("photos")));
    until(&mut harness, "the frames", |app| app.shell.frames.len() == 4);
    harness.get_by_label("Align").click();
    until(&mut harness, "the alignment", |app| app.aligned() && !app.shell.busy());
    harness.get_by_label("Stack frames").click();
    until(&mut harness, "the output", |app| app.shell.outputs.len() == 1 && !app.shell.busy());
    harness.get_by_label("Adjust").click();
    until(&mut harness, "the output's preview", |app| app.adjust.is_shown() && !app.shell.busy());

    // Subject (AI): a mask waiting for its first click, and, without the model, how to get it.
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Subject (AI)").click();
    harness.run_steps(2);
    until(&mut harness, "the AI mask", |app| masks(app).len() == 1);
    assert!(matches!(harness.state().adjust.ai_pending, Some(florastack_app::adjust_tab::AiPending::Clicks(_))));
    harness.get_by_label("Choose the model's folder…");
    harness.get_by_label("Download page");
    // Background (AI) is the same selection, inverted.
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Background (AI)").click();
    harness.run_steps(2);
    until(&mut harness, "the second AI mask", |app| masks(app).len() == 2);
    assert!(masks(harness.state())[1].invert);
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_export_tab_shows_the_output_with_its_adjustments() {
    let (dir, mut harness) = app("adjust-tab-export");
    drop_files(&mut harness, &frames(&dir.join("photos")));
    until(&mut harness, "the frames", |app| app.shell.frames.len() == 4);
    harness.get_by_label("Align").click();
    until(&mut harness, "the alignment", |app| app.aligned() && !app.shell.busy());
    harness.get_by_label("Stack frames").click();
    until(&mut harness, "the output", |app| app.shell.outputs.len() == 1 && !app.shell.busy());
    let id = harness.state().shell.outputs[0].id;
    let shown = |app: &FloraStackApp| app.loading.as_ref().map(|(path, ..)| path.clone());
    // Without edits, the output's own image.
    harness.get_by_label("Export").click();
    harness.state_mut().select(florastack_app::app::Selection::Output(id));
    until(&mut harness, "the plain output", |app| app.loading.is_none() && app.rendering.is_none() && !app.viewer.is_empty());
    // Adjusted: the render, made and loaded.
    harness.state_mut().shell.run("adjust.set", florastack_engine::json!({ "output": id, "adjustments": { "global": { "exposure": 1.0 } } }));
    until(&mut harness, "the render asked for", |app| {
        app.rendering.is_some() || shown(app).is_some_and(|p| p.display().to_string().contains("result-"))
    });
    until(&mut harness, "the render shown", |app| app.rendering.is_none() && app.loading.is_none() && !app.shell.busy());
    let rendered = harness.state().shell.engine().project().unwrap().outputs[0].maps.keys().any(|k| k.as_str() == "result");
    assert!(rendered, "kept as the output's result map");
    let adjusted = harness.state().viewer.images()[0].unwrap().rgba.clone();
    // Compared with another output, first or second, it shows rendered too.
    harness.state_mut().shell.run("stack.pyramid", florastack_engine::json!({}));
    until(&mut harness, "the second output", |app| app.shell.outputs.len() == 2 && !app.shell.busy());
    let other = harness.state().shell.outputs[1].id;
    for (pair, slot) in [((id, other), 0), ((other, id), 1)] {
        harness.state_mut().select(florastack_app::app::Selection::Compare(pair.0, pair.1));
        // (Without the render, the plain output would show there, and this would time out.)
        until(&mut harness, "the adjusted output compared as rendered", |app| {
            app.viewer.is_comparing() && app.viewer.images()[slot].is_some_and(|image| image.rgba == adjusted)
        });
    }
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_view_zooms_into_a_window_of_the_output_and_pans() {
    let (dir, mut harness) = app("adjust-tab-zoom");
    drop_files(&mut harness, &frames(&dir.join("photos")));
    until(&mut harness, "the frames", |app| app.shell.frames.len() == 4);
    harness.get_by_label("Align").click();
    until(&mut harness, "the alignment", |app| app.aligned() && !app.shell.busy());
    harness.get_by_label("Stack frames").click();
    until(&mut harness, "the output", |app| app.shell.outputs.len() == 1 && !app.shell.busy());
    harness.get_by_label("Adjust").click();
    until(&mut harness, "the output's preview", |app| app.adjust.is_shown() && !app.shell.busy());
    let (width, height) = harness.state().shell.engine().adjust().unwrap().size();
    let (fitted, _) = harness.state().adjust.view();
    let image = harness.state().adjust.image_rect.unwrap();

    // Zoomed in about the image's center, past the fitted size: the engine renders a window of a larger preview.
    harness.event(Event::PointerMoved(image.center()));
    for _ in 0..12 {
        harness.event(Event::Zoom(1.25));
        harness.step();
    }
    until(&mut harness, "the zoomed preview", |app| app.adjust.zoomed().is_some() && !app.shell.busy());
    let (zoom, center) = harness.state().adjust.view();
    assert!(zoom > 4.0 * fitted, "{zoom} against {fitted}");
    let placement = harness.state().adjust.zoomed().unwrap();
    assert!(placement.full.0 > width / 2 && placement.full.0 <= width, "{placement:?} of {width}");
    assert!((center.x - width as f32 / 2.0).abs() < 2.0 && (center.y - height as f32 / 2.0).abs() < 2.0, "{center:?}");

    // Panned with the right button: the view's center moves the other way.
    let pane = harness.state().adjust.image_rect.unwrap().intersect(image);
    let from = pane.center();
    harness.event(Event::PointerMoved(from));
    harness.step();
    harness.event(Event::PointerButton { pos: from, button: PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    harness.step();
    for i in 1..=5 {
        harness.event(Event::PointerMoved(from + egui::vec2(-8.0 * i as f32, 0.0)));
        harness.step();
    }
    harness.event(Event::PointerButton {
        pos: from - egui::vec2(40.0, 0.0),
        button: PointerButton::Secondary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.step();
    let (zoom, panned) = harness.state().adjust.view();
    // 40 points to the left, less what egui takes before a drag starts: the center moves right by most of 40 points
    // in output pixels.
    let ppp = harness.ctx.pixels_per_point();
    assert!(panned.x - center.x > 0.5 * 40.0 * ppp / zoom, "{panned:?} after {center:?}, at {zoom}");
    assert!((panned.y - center.y).abs() < 1e-3);

    // A brush stroke painted at the view's center lands at the output's point there.
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Brush").click();
    harness.run_steps(2);
    until(&mut harness, "the brush mask", |app| masks(app).len() == 1 && !app.shell.busy());
    let middle = harness.state().adjust.image_rect.unwrap().intersect(image).center();
    let (_, at) = harness.state().adjust.view();
    drag(&mut harness, middle, middle + egui::vec2(4.0, 0.0), 2);
    until(&mut harness, "the stroke", |app| masks(app).first().is_some_and(|m| !m.components.is_empty()) && !app.shell.busy());
    let Shape::Brush { strokes } = &masks(harness.state())[0].components[0].shape else { panic!("a brush") };
    let first = strokes[0].points[0];
    let expected = [f64::from(at.x) / width as f64, f64::from(at.y) / height as f64];
    // Within a few output pixels: the pointer is a point or two off the pane's center.
    assert!((first[0] - expected[0]).abs() < 0.02 && (first[1] - expected[1]).abs() < 0.02, "{first:?} against {expected:?}");

    // A double click fits the output in the view again (once the stroke's click, a short drag, is past the time two
    // clicks make a double click in).
    harness.event(Event::PointerMoved(middle));
    for _ in 0..12 {
        harness.step();
    }
    // The test's clock moves a quarter of a second a frame, and its clicks come a frame or two apart: more than the
    // 0.3 seconds two clicks make a double click in, which this test lengthens.
    harness.ctx.options_mut(|o| o.input_options.max_double_click_delay = 2.0);
    for _ in 0..2 {
        harness.event(Event::PointerButton { pos: middle, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        harness.event(Event::PointerButton { pos: middle, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        harness.step();
    }
    until(&mut harness, "the fitted view", |app| app.adjust.zoomed().is_none() && !app.shell.busy());
    assert!((harness.state().adjust.view().0 - fitted).abs() < 1e-3);
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

/// The geometry of the output open for adjusting, as the project holds it.
fn geometry(app: &FloraStackApp) -> florastack_engine::adjust::Geometry {
    let id = app.adjust.output.unwrap();
    let project = app.shell.engine().project().unwrap();
    let output = project.outputs.iter().find(|o| o.id().get() == id).unwrap();
    output
        .adjustments
        .as_ref()
        .map(|a| serde_json::from_value::<florastack_engine::adjust::Settings>(a.clone()).unwrap().geometry)
        .unwrap_or_default()
}

/// The size of the picture the view shows, once no preview is wanted or rendering.
fn shown_size(app: &FloraStackApp) -> Option<(usize, usize)> {
    let layout = app.shell.engine().adjust()?.layout()?;
    (!app.shell.busy()).then(|| (layout.width(), layout.height()))
}

/// The app with an output stacked and shown in the Adjust tab.
fn adjusting(name: &str) -> (std::path::PathBuf, Harness<'static, FloraStackApp>) {
    adjusting_with(name, frames)
}

/// [`adjusting`], on the frames `write` writes into a folder.
fn adjusting_with(name: &str, write: impl Fn(&std::path::Path) -> Vec<std::path::PathBuf>) -> (std::path::PathBuf, Harness<'static, FloraStackApp>) {
    let (dir, mut harness) = app(name);
    let files = write(&dir.join("photos"));
    let count = files.len();
    drop_files(&mut harness, &files);
    until(&mut harness, "the frames", move |app| app.shell.frames.len() == count);
    harness.get_by_label("Align").click();
    until(&mut harness, "the alignment", |app| app.aligned() && !app.shell.busy());
    harness.get_by_label("Stack frames").click();
    until(&mut harness, "the output", |app| app.shell.outputs.len() == 1 && !app.shell.busy());
    harness.get_by_label("Adjust").click();
    until(&mut harness, "the output's preview", |app| app.adjust.is_shown() && !app.shell.busy());
    (dir, harness)
}

#[test]
fn the_output_is_turned_mirrored_and_cropped_from_the_tab() {
    let (dir, mut harness) = adjusting("adjust-tab-crop");
    let (w, h) = harness.state().shell.engine().adjust().unwrap().size();
    // Turned and mirrored by the buttons, each an undo step; the view shows the new shape.
    harness.get_by_label("Rotate right").click();
    until(&mut harness, "the turned picture", |app| geometry(app).turns == 1 && shown_size(app) == Some((h, w)));
    let image = harness.state().adjust.image_rect.unwrap();
    assert!(image.height() > image.width(), "{image:?}");
    harness.get_by_label("Mirror horizontally").click();
    until(&mut harness, "the mirroring", |app| geometry(app).mirror && shown_size(app) == Some((h, w)));
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    until(&mut harness, "the mirroring undone", |app| !geometry(app).mirror && !app.shell.busy());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    until(&mut harness, "the turn undone", |app| geometry(app).is_neutral() && shown_size(app) == Some((w, h)));
    harness.get_by_label("Rotate right").click();
    until(&mut harness, "turned again", |app| shown_size(app) == Some((h, w)));

    // The crop tool: the whole image, with a frame whose corner is dragged, twice: two steps.
    harness.get_by_label("Crop").click();
    until(&mut harness, "the crop tool", |app| app.adjust.cropping && !app.shell.busy());
    let image = harness.state().adjust.image_rect.unwrap();
    drag(&mut harness, image.min, image.min + image.size() * egui::vec2(0.25, 0.25), 6);
    until(&mut harness, "the crop", |app| geometry(app).crop.is_some() && !app.shell.busy());
    let first = geometry(harness.state()).crop.unwrap();
    for (edge, expected) in first.iter().zip([0.25, 0.25, 1.0, 1.0]) {
        assert!((edge - expected).abs() < 0.02, "{first:?}");
    }
    drag(&mut harness, image.max, image.max - image.size() * egui::vec2(0.25, 0.0), 6);
    until(&mut harness, "the second drag", |app| geometry(app).crop.is_some_and(|c| c[2] < 0.8) && !app.shell.busy());
    assert_eq!(harness.state().shell.engine().undo_label(), Some("Crop and straighten"));
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    until(&mut harness, "the second drag undone", |app| geometry(app).crop == Some(first));
    // Inside the frame, the drag moves it.
    let from = image.min + image.size() * 0.6;
    drag(&mut harness, from, from - image.size() * egui::vec2(0.1, 0.1), 6);
    until(&mut harness, "the frame moved", |app| geometry(app).crop.is_some_and(|c| c[0] < 0.2) && !app.shell.busy());
    let moved = geometry(harness.state()).crop.unwrap();
    assert!(((moved[2] - moved[0]) - (first[2] - first[0])).abs() < 1e-3, "{moved:?} after {first:?}");
    // Enter leaves the tool: the cropped image, at its size.
    harness.key_press(Key::Enter);
    let (turned_w, turned_h) = (h as f64, w as f64);
    until(&mut harness, "the cropped picture", |app| {
        !app.adjust.cropping
            && shown_size(app).is_some_and(|(cw, ch)| {
                (cw as f64 - turned_w * (moved[2] - moved[0])).abs() < 2.0 && (ch as f64 - turned_h * (moved[3] - moved[1])).abs() < 2.0
            })
    });

    // Before shows the output as stacked; a crop's picture comes back after.
    harness.get_by_label("Before").click();
    until(&mut harness, "before", |app| {
        app.adjust.image_rect.is_some_and(|r| (r.width() / r.height() - w as f32 / h as f32).abs() < 0.01) && !app.shell.busy()
    });
    harness.get_by_label("Before").click();
    until(&mut harness, "after", |app| app.adjust.image_rect.is_some_and(|r| r.width() < r.height()) && !app.shell.busy());

    // Escape leaves the tool as well, and Reset all takes the crop and the turn back.
    harness.get_by_label("Crop").click();
    until(&mut harness, "the crop tool again", |app| app.adjust.cropping && shown_size(app) == Some((h, w)));
    harness.key_press(Key::Escape);
    until(&mut harness, "left", |app| !app.adjust.cropping && !app.shell.busy());
    harness.get_by_label("Reset all").click();
    until(&mut harness, "the reset", |app| geometry(app).is_neutral() && shown_size(app) == Some((w, h)));
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_ratio_is_kept_while_the_frame_is_dragged() {
    let (dir, mut harness) = adjusting("adjust-tab-ratio");
    let (w, h) = harness.state().shell.engine().adjust().unwrap().size();
    harness.get_by_label("Crop").click();
    until(&mut harness, "the crop tool", |app| app.adjust.cropping && !app.shell.busy());
    harness.get_by_label("Ratio").click();
    harness.run_steps(2);
    harness.get_by_label("1 : 1").click();
    let sides = move |app: &FloraStackApp| geometry(app).crop.map(|c| ((c[2] - c[0]) * w as f64, (c[3] - c[1]) * h as f64));
    until(&mut harness, "a square", |app| sides(app).is_some_and(|(a, b)| (a - b).abs() < 0.01 * a) && !app.shell.busy());
    let image = harness.state().adjust.image_rect.unwrap();
    let crop = geometry(harness.state()).crop.unwrap();
    #[allow(clippy::cast_possible_truncation)] // A point on screen.
    let corner = image.min + image.size() * egui::vec2(crop[2] as f32, crop[3] as f32);
    let before = sides(harness.state()).unwrap();
    drag(&mut harness, corner, corner - image.size() * 0.3, 6);
    until(&mut harness, "a smaller square", move |app| sides(app).is_some_and(|(a, _)| a < 0.9 * before.0) && !app.shell.busy());
    let (a, b) = sides(harness.state()).unwrap();
    assert!((a - b).abs() < 0.01 * a, "{a} x {b}");
    harness.get_by_label("Reset crop").click();
    until(&mut harness, "the whole image", |app| geometry(app).is_neutral());
    harness.get_by_label("Done").click();
    until(&mut harness, "left", |app| !app.adjust.cropping && !app.shell.busy());
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

/// Two frames of 1500 x 1125 pixels: large enough that a preview with costly adjustments takes the app many frames.
fn large_frames(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let (w, h) = (1500_u32, 1125_u32);
    std::fs::create_dir_all(folder).unwrap();
    (0..2)
        .map(|focus| {
            let mut pixels = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    let (u, v) = (x / 5, y / 5);
                    let detail = if x * 2 / w == focus { (x / 2 + y / 2) % 2 * 65 } else { 32 };
                    let sample = u8::try_from(60 + (u * 7 + v * 13 + (u * v) % 29) % 60 + detail).unwrap();
                    pixels.extend_from_slice(&[sample, sample.saturating_add(7), sample.saturating_sub(9)]);
                }
            }
            let path = folder.join(format!("large {focus}.png"));
            let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), w, h);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
            path
        })
        .collect()
}

/// Until the whole output's picture came, the crop tool drew its frame by the cropped one's place and scale: a corner
/// dragged inward then made the crop larger.
#[test]
fn the_crop_tool_waits_for_the_whole_picture() {
    let (dir, mut harness) = adjusting_with("adjust-tab-crop-early", large_frames);
    let id = harness.state().adjust.output.unwrap();
    let (w, h) = harness.state().shell.engine().adjust().unwrap().size();
    let crop = [0.25, 0.25, 0.75, 0.75];
    let set = florastack_engine::json!({ "output": id, "adjustments": {
        "global": { "clarity": 50.0, "dehaze": 40.0, "texture": 40.0 }, "geometry": { "crop": crop } } });
    harness.state_mut().shell.run("adjust.set", set);
    until(&mut harness, "the cropped picture", |app| shown_size(app).is_some_and(|s| s.0 < w * 3 / 4));
    harness.get_by_label("Crop").click();
    harness.step();
    // The cropped picture's corner, dragged a tenth inward and held there until the whole picture is shown.
    let image = harness.state().adjust.image_rect.unwrap();
    let corner = image.max - egui::vec2(3.0, 3.0);
    let inward = corner - image.size() * 0.1;
    harness.event(Event::PointerMoved(corner));
    harness.step();
    harness.event(Event::PointerButton { pos: corner, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    harness.step();
    for t in [0.25, 0.5, 0.75, 1.0] {
        harness.event(Event::PointerMoved(corner + (inward - corner) * t));
        harness.step();
    }
    until(&mut harness, "the whole picture", |app| shown_size(app) == Some((w, h)));
    harness.event(Event::PointerMoved(inward - egui::vec2(1.0, 1.0)));
    harness.step();
    harness.event(Event::PointerButton { pos: inward, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    harness.step();
    assert_eq!(geometry(harness.state()).crop, Some(crop), "no drag began on the picture from before");
    // On the whole picture, the frame's corner is where the crop's is, and follows the pointer.
    let image = harness.state().adjust.image_rect.unwrap();
    let corner = image.min + image.size() * 0.75;
    drag(&mut harness, corner, corner - image.size() * 0.1, 6);
    let dragged = geometry(harness.state()).crop.unwrap();
    for (edge, expected) in dragged.iter().zip([0.25, 0.25, 0.65, 0.65]) {
        assert!((edge - expected).abs() < 0.02, "{dragged:?}");
    }
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn another_output_is_cropped_freely_whatever_ratio_the_last_one_kept() {
    let (dir, mut harness) = adjusting("adjust-tab-ratio-kept");
    let first = harness.state().adjust.output.unwrap();
    harness.get_by_label("Crop").click();
    until(&mut harness, "the crop tool", |app| app.adjust.cropping && !app.shell.busy());
    harness.get_by_label("Ratio").click();
    harness.run_steps(2);
    harness.get_by_label("1 : 1").click();
    until(&mut harness, "a square", |app| geometry(app).crop.is_some() && !app.shell.busy());
    harness.state_mut().shell.run("stack.pyramid", florastack_engine::json!({}));
    until(&mut harness, "the second output", |app| app.shell.outputs.len() == 2 && !app.shell.busy());
    let second = harness.state().shell.outputs.iter().map(|o| o.id).find(|id| *id != first).unwrap();
    harness.state_mut().shell.run("adjust.open", florastack_engine::json!({ "output": second }));
    until(&mut harness, "the second output open", |app| app.adjust.output == Some(second) && app.adjust.is_shown() && !app.shell.busy());
    harness.get_by_label("Crop").click();
    until(&mut harness, "the crop tool again", |app| app.adjust.cropping && !app.shell.busy());
    let image = harness.state().adjust.image_rect.unwrap();
    let side = image.right_center();
    drag(&mut harness, side, side - egui::vec2(image.width() * 0.1, 0.0), 6);
    let crop = geometry(harness.state()).crop.unwrap();
    for (edge, expected) in crop.iter().zip([0.0, 0.0, 0.9, 1.0]) {
        assert!((edge - expected).abs() < 0.02, "only the right side moves: {crop:?}");
    }
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

/// A straighten drag whose button was let go on another tab kept its start, which the slider's next change went back to.
#[test]
fn a_straighten_drag_left_for_another_tab_is_forgotten() {
    use florastack_app::prefs::Tab;
    let (dir, mut harness) = adjusting("adjust-tab-straighten-left");
    let id = harness.state().adjust.output.unwrap();
    harness.state_mut().shell.run("adjust.crop", florastack_engine::json!({ "output": id, "rect": [0.05, 0.05, 0.95, 0.9] }));
    until(&mut harness, "the crop", |app| app.adjust.settings.geometry.crop.is_some() && !app.shell.busy());
    let slider = harness.get_by_role_and_label(egui::accesskit::Role::Slider, "Straighten").rect().center();
    harness.event(Event::PointerMoved(slider));
    harness.step();
    harness.event(Event::PointerButton { pos: slider, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    harness.step();
    for i in 1..=4 {
        harness.event(Event::PointerMoved(slider + egui::vec2(4.0 * i as f32, 0.0)));
        harness.step();
    }
    assert!(geometry(harness.state()).angle > 1.0, "the slider was dragged");
    harness.state_mut().set_tab(Tab::Export);
    harness.run_steps(2);
    harness.event(Event::PointerButton { pos: slider, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    harness.run_steps(2);
    harness.state_mut().set_tab(Tab::Adjust);
    until(&mut harness, "the tab again", |app| !app.shell.busy());
    let crop = [0.4, 0.4, 0.6, 0.6];
    harness.state_mut().shell.run("adjust.crop", florastack_engine::json!({ "output": id, "rect": crop, "angle": 0.0 }));
    until(&mut harness, "the newer crop", |app| app.adjust.settings.geometry.crop == Some(crop) && !app.shell.busy());
    harness.get_by_role_and_label(egui::accesskit::Role::Slider, "Straighten").focus();
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    let nudged = geometry(harness.state());
    assert!(nudged.angle > 0.0, "{nudged:?}");
    let [left, _, right, _] = nudged.crop.unwrap();
    assert!(right - left < 0.21, "the newer crop, not the abandoned drag's: {nudged:?}");
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn masks_land_where_they_are_painted_on_a_turned_and_cropped_output() {
    let (dir, mut harness) = adjusting("adjust-tab-turned-masks");
    let id = harness.state().adjust.output.unwrap();
    let (w, h) = harness.state().shell.engine().adjust().unwrap().size();
    let set = florastack_engine::json!({ "output": id, "adjustments": { "geometry": { "turns": 1, "crop": [0.0, 0.5, 1.0, 1.0] } } });
    harness.state_mut().shell.run("adjust.set", set);
    until(&mut harness, "the turned half", |app| shown_size(app) == Some((h, w / 2)));
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Brush").click();
    harness.run_steps(2);
    until(&mut harness, "the brush mask", |app| masks(app).len() == 1 && !app.shell.busy());
    // Painted a quarter across and half down what is shown: three quarters down the turned output, which shows the
    // stacked one's point (x, y) at (1 - y, x).
    let image = harness.state().adjust.image_rect.unwrap();
    let at = image.min + image.size() * egui::vec2(0.25, 0.5);
    drag(&mut harness, at, at + egui::vec2(12.0, 0.0), 3);
    let strokes = |app: &FloraStackApp| masks(app)[0].components.iter().any(|c| matches!(&c.shape, Shape::Brush { strokes } if !strokes.is_empty()));
    until(&mut harness, "the stroke", move |app| strokes(app) && !app.shell.busy());
    let Shape::Brush { strokes } = &masks(harness.state())[0].components[0].shape else { panic!("a brush") };
    let [x, y] = strokes[0].points[0];
    assert!((x - 0.75).abs() < 0.02 && (y - 0.75).abs() < 0.05, "({x}, {y})");
    let [_, last] = *strokes[0].points.last().unwrap();
    assert!(last < y, "to the right on screen is up the stacked output");
    // An ellipse's center is dragged to the middle of what is shown.
    harness.get_by_label("Add mask").click();
    harness.run_steps(2);
    harness.get_by_label("Radial gradient").click();
    until(&mut harness, "the ellipse", |app| masks(app).len() == 2 && !app.shell.busy());
    // Its center, the stacked output's, is at the top edge of the half shown.
    let top = image.center_top() + egui::vec2(0.0, 2.0);
    drag(&mut harness, top, image.center(), 6);
    until(&mut harness, "the center moved", |app| {
        matches!(masks(app)[1].components[0].shape, Shape::Radial { center, .. } if (center[0] - 0.75).abs() < 0.03 && (center[1] - 0.5).abs() < 0.03)
            && !app.shell.busy()
    });
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn straightening_there_and_back_in_one_drag_gives_the_crop_back() {
    let (dir, mut harness) = adjusting("adjust-tab-straighten");
    let id = harness.state().adjust.output.unwrap();
    let crop = florastack_engine::json!({ "output": id, "rect": [0.05, 0.05, 0.95, 0.9] });
    harness.state_mut().shell.run("adjust.crop", crop);
    until(&mut harness, "the crop", |app| app.adjust.settings.geometry.crop.is_some() && !app.shell.busy());
    let start = geometry(harness.state());
    let slider = harness.get_by_role_and_label(egui::accesskit::Role::Slider, "Straighten").rect();
    let middle = slider.center();
    let pointer = |harness: &mut Harness<'_, FloraStackApp>, at: egui::Pos2| {
        harness.event(Event::PointerMoved(at));
        harness.step();
    };
    let button = |harness: &mut Harness<'_, FloraStackApp>, at: egui::Pos2, pressed: bool| {
        harness.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.step();
    };
    pointer(&mut harness, middle);
    button(&mut harness, middle, true);
    for i in 1..=6 {
        pointer(&mut harness, middle + egui::vec2(5.0 * i as f32, 0.0));
    }
    let turned = geometry(harness.state());
    let side = |c: [f64; 4]| c[2] - c[0];
    assert!(turned.angle > 10.0 && side(turned.crop.unwrap()) < 0.9 * side(start.crop.unwrap()), "{turned:?}");
    for i in (0..=6).rev() {
        pointer(&mut harness, middle + egui::vec2(5.0 * i as f32, 0.0));
    }
    let back = geometry(harness.state());
    assert!(back.angle.abs() < 2.0, "{back:?}");
    assert!((side(back.crop.unwrap()) - side(start.crop.unwrap())).abs() < 0.05, "{back:?} after {start:?}");
    // Let go further out: one step for the whole drag.
    let end = middle + egui::vec2(20.0, 0.0);
    pointer(&mut harness, end);
    button(&mut harness, end, false);
    until(&mut harness, "the straightened picture", |app| geometry(app).angle > 5.0 && !app.shell.busy());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    until(&mut harness, "the whole drag undone", |app| geometry(app) == start && !app.shell.busy());
    // Nothing was rendered at full size for the viewer, which the tab hides, until the tab is left.
    let rendered = |app: &FloraStackApp| app.shell.engine().project().unwrap().outputs[0].maps.keys().any(|k| k.as_str() == "result");
    assert!(!rendered(harness.state()));
    harness.get_by_label("Export").click();
    until(&mut harness, "the cropped output in the viewer", |app| rendered(app) && app.loading.is_none() && !app.shell.busy());
    let shown = harness.state().viewer.images()[0].map(|i| (i.width, i.height)).unwrap();
    let (w, h) = harness.state().shell.engine().adjust().unwrap().size();
    assert!(shown.0 < w && shown.1 < h, "{shown:?} of {w} x {h}");
    assert!(harness.state().shell.notices.iter().all(|n| !n.error), "{:?}", harness.state().shell.notices);
    drop(harness);
    let _ = std::fs::remove_dir_all(dir);
}
