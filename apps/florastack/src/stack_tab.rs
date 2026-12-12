//! The Stack tab, in the right panel: the workflow (add frames, align with each frame's quality, stack), the settings
//! always on screen (the method, radius and smoothing, the alignment's terms, the framing) with an Advanced section for
//! the rest, the depth map's contrast-threshold step, and the outputs with their parameters, two of which can be
//! compared. Every setting has a tooltip that says what it does and when to change it, and a "?" that opens its section
//! of `book/src/user/stack-tab.md`, bundled with the app, in a window (`help.rs`). Settings change through `stack.set`
//! and `align.set` (a slider's drag is one undo step), and
//! each change of a stacking setting asks for a quarter-scale preview once the frames are aligned, beside any full
//! stack still running.

use egui::{Response, RichText};
use florastack_engine::{JobId, JobState, Value, json};

use crate::actions::Action;
use crate::app::{FloraStackApp, Selection};
use crate::i18n::{tr, tr_args};
use crate::prefs::{Compare, Method};

/// The docs page online, at a section: the help window's link to the whole guide.
pub fn docs_url(anchor: &str) -> String {
    docs_url_in(&crate::i18n::language(), anchor)
}

/// [`docs_url`] in the language `tag`: its translation of the page, or the English one.
pub fn docs_url_in(tag: &str, anchor: &str) -> String {
    format!("{}/blob/main/{}#{anchor}", env!("CARGO_PKG_REPOSITORY"), crate::help::page_path(tag))
}

/// A "?" after a setting: its section of the docs, opened in the help window from the copy the app carries.
fn learn_more(ui: &mut egui::Ui, anchor: &str) {
    let response = ui.add(egui::Button::new(RichText::new("?").small()).small()).on_hover_text(tr("learn-more"));
    if response.clicked() {
        crate::help::open(ui.ctx(), anchor);
    }
}

/// A setting's row: the control `add` draws, with the tooltip `tip`, then its "?". The control's response.
fn row(ui: &mut egui::Ui, tip: &str, anchor: &str, add: impl FnOnce(&mut egui::Ui) -> Response) -> Response {
    ui.horizontal(|ui| {
        let response = add(ui).on_hover_text(tr(tip));
        learn_more(ui, anchor);
        response
    })
    .inner
}

/// A setting's texts: its label's key, its tooltip's key and its section of the docs.
type Texts<'a> = (&'a str, &'a str, &'a str);

/// Changes one stacking setting (`stack.set`; with `drag`, one undo step for a slider's whole drag), keeping the
/// settings the command returns.
fn set_stack(app: &mut FloraStackApp, group: &str, key: &str, value: &Value, drag: bool) {
    let coalesce = drag.then(|| format!("stack.set {group}.{key}"));
    if let Some(result) = app.shell.run_with("stack.set", json!({ group: { key: value } }), coalesce) {
        app.shell.stack_settings = result["settings"].clone();
    }
    // With both methods chosen, only the one whose setting this is needs a new preview.
    app.preview_only = match group {
        "depth_map" => Some("depth-map"),
        "pyramid" => Some("pyramid"),
        _ => None,
    };
}

/// Changes alignment settings (`align.set`; with `drag`, one undo step for a slider's whole drag), keeping the
/// settings the command returns.
fn set_align(app: &mut FloraStackApp, patch: Value, drag: Option<&str>) {
    app.preview_only = None;
    let coalesce = drag.map(|key| format!("align.set {key}"));
    if let Some(result) = app.shell.run_with("align.set", patch, coalesce) {
        app.shell.align_settings = result["settings"].clone();
    }
}

/// Whether a slider's change is done: its drag ended, or a click or a key changed it.
fn settled(response: &Response) -> bool {
    response.drag_stopped() || (response.changed() && !response.dragged())
}

/// A slider for a numeric stacking setting; a preview follows when the change is done.
fn stack_slider(app: &mut FloraStackApp, ui: &mut egui::Ui, (group, key): (&str, &str), range: std::ops::RangeInclusive<f64>, texts: Texts<'_>) {
    let (label, tip, anchor) = texts;
    let logarithmic = *range.end() / range.start().max(1e-9) > 1000.0;
    let mut value = app.shell.stack_settings[group][key].as_f64().unwrap_or(*range.start());
    let response = row(ui, tip, anchor, |ui| ui.add(egui::Slider::new(&mut value, range).logarithmic(logarithmic).text(tr(label))));
    if response.changed() {
        set_stack(app, group, key, &json!(value), true);
    }
    if settled(&response) {
        app.preview_if_aligned();
    }
}

/// A choice among a stacking setting's named values, as radio buttons.
fn stack_choice(app: &mut FloraStackApp, ui: &mut egui::Ui, setting: (&str, &str), options: &[(&str, &str)], texts: Texts<'_>) {
    let options: Vec<(Value, &str)> = options.iter().map(|(value, option)| (json!(value), *option)).collect();
    stack_pick(app, ui, setting, &options, texts);
}

/// A choice among a stacking setting's values, of any type, as radio buttons.
fn stack_pick(app: &mut FloraStackApp, ui: &mut egui::Ui, (group, key): (&str, &str), options: &[(Value, &str)], texts: Texts<'_>) {
    let (label, tip, anchor) = texts;
    let current = app.shell.stack_settings[group][key].clone();
    let mut picked = None;
    // On as many lines as the options need: in some languages they are too long for the panel, which would widen.
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(label));
        for (value, option) in options {
            let response = ui.radio(current == *value, tr(option)).on_hover_text(tr(tip));
            if response.clicked() && current != *value {
                picked = Some(value.clone());
            }
        }
        learn_more(ui, anchor);
    });
    if let Some(value) = picked {
        set_stack(app, group, key, &value, false);
        app.preview_if_aligned();
    }
}

/// A checkbox for a stacking setting that is on or off.
fn stack_toggle(app: &mut FloraStackApp, ui: &mut egui::Ui, (group, key): (&str, &str), texts: Texts<'_>) {
    let (label, tip, anchor) = texts;
    let mut on = app.shell.stack_settings[group][key].as_bool().unwrap_or(false);
    let response = row(ui, tip, anchor, |ui| ui.checkbox(&mut on, tr(label)));
    if response.changed() {
        set_stack(app, group, key, &json!(on), false);
        app.preview_if_aligned();
    }
}

/// A checkbox for alignment settings: on when every one of `keys` is.
fn align_toggle(app: &mut FloraStackApp, ui: &mut egui::Ui, keys: &[&str], texts: Texts<'_>, enabled: bool) {
    let (label, tip, anchor) = texts;
    let mut on = keys.iter().all(|k| app.shell.align_settings[*k].as_bool().unwrap_or(false));
    let response = row(ui, tip, anchor, |ui| ui.add_enabled(enabled, egui::Checkbox::new(&mut on, tr(label))));
    if response.changed() {
        let patch: serde_json::Map<String, Value> = keys.iter().map(|k| ((*k).to_owned(), json!(on))).collect();
        set_align(app, Value::Object(patch), None);
    }
}

/// A slider for a numeric alignment setting.
fn align_slider(app: &mut FloraStackApp, ui: &mut egui::Ui, key: &str, range: std::ops::RangeInclusive<f64>, texts: Texts<'_>, enabled: bool) {
    let (label, tip, anchor) = texts;
    let mut value = app.shell.align_settings[key].as_f64().unwrap_or(*range.start());
    let response = row(ui, tip, anchor, |ui| ui.add_enabled(enabled, egui::Slider::new(&mut value, range).text(tr(label))));
    if response.changed() {
        set_align(app, json!({ key: value }), Some(key));
    }
}

/// What can wait for the frames to be checked, with alignment turned off ([`FloraStackApp::as_shot_first`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The contrast threshold's picture, while its step is open.
    Threshold,
    Preview,
    Stack,
}

/// What follows an `align.run` that checks the frames, in the order it was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AfterAlign {
    pub job: JobId,
    pub then: Vec<Next>,
}

/// Draws the Stack tab.
pub fn show(app: &mut FloraStackApp, ui: &mut egui::Ui) {
    ui.heading(tr("tab-stack"));
    if !app.has_project() {
        ui.label(tr("stack-no-project"));
        return;
    }
    workflow(app, ui);
    if app.threshold_step {
        threshold_step(app, ui);
    }
    ui.separator();
    settings(app, ui);
    ui.separator();
    outputs(app, ui);
}

/// The three steps: frames, alignment with its quality, and stacking.
fn workflow(app: &mut FloraStackApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let frames = app.shell.frames.len();
    let aligning = app.shell.running(&["align.run", "align.sortByScale"]);
    let stacking = app.shell.running(&["stack.average", "stack.pyramid", "stack.depthMap", "stack.wavelet", "stack.slabbed"]);
    egui::Grid::new("workflow").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label(RichText::new(tr_args("step-frames", &[("count", frames.into())])).strong());
        if ui.button(Action::AddFrames.label()).clicked() {
            app.perform(&ctx, Action::AddFrames);
        }
        ui.end_row();
        ui.label(RichText::new(tr("step-align")).strong());
        ui.horizontal(|ui| {
            let free = !aligning && !stacking;
            let was_off = app.alignment_off();
            align_toggle(app, ui, &["enabled"], ("align-enabled", "tip-align-enabled", "skipping-alignment"), free);
            // The threshold step shows the frames as they will be stacked.
            if app.threshold_step && !was_off && app.alignment_off() {
                app.measure_threshold();
            }
            let (label, tip) = if app.alignment_off() { ("stack-check-frames", "tip-check-frames") } else { ("stack-align", "tip-align") };
            if ui.add_enabled(frames > 0 && free, egui::Button::new(tr(label))).on_hover_text(tr(tip)).clicked() {
                app.perform(&ctx, Action::Align);
            }
        });
        ui.end_row();
        ui.label(RichText::new(tr("step-stack")).strong());
        ui.horizontal(|ui| {
            let aligned = app.stackable();
            if ui.add_enabled(aligned, egui::Button::new(tr("stack-preview"))).on_hover_text(tr("tip-preview")).clicked() {
                app.perform(&ctx, Action::Preview);
            }
            // A stack can be queued while another runs; the threshold step stands in for the button while it is open.
            let button = egui::Button::new(tr("stack-run"));
            if ui.add_enabled(aligned && !aligning && !app.threshold_step, button).on_hover_text(tr("tip-stack")).clicked() {
                app.perform(&ctx, Action::Stack);
            }
        });
        ui.end_row();
    });
    alignment_status(app, ui);
    if app.shell.preview.is_some() && ui.selectable_label(app.selection == Selection::Preview, tr("stack-show-preview")).clicked() {
        app.select(Selection::Preview);
    }
}

/// How alignment went: how many frames are aligned, flagged and rejected; why the alignment no longer fits the
/// project, as the engine tells it (`align.info`'s `stale`); and the frames that aren't in the order of their
/// magnification, with the command that sorts them.
fn alignment_status(app: &mut FloraStackApp, ui: &mut egui::Ui) {
    let frames = &app.shell.frames;
    let enabled = frames.iter().filter(|f| f.enabled).count();
    let aligned = frames.iter().filter(|f| f.enabled && f.alignment.is_some()).count();
    let off = app.alignment_off();
    if aligned == 0 {
        ui.weak(tr(if off { "align-off" } else { "align-none" }));
        return;
    }
    let as_shot = app.shell.alignment["run"]["settings"]["enabled"] == false;
    if off && !app.needs_as_shot_run() {
        ui.weak(tr_args("align-as-shot", &[("count", aligned.into())]));
        return;
    }
    if off {
        // Preview and Stack check the frames again first, so nothing needs the user's attention.
        ui.weak(tr("align-off"));
        return;
    }
    if as_shot {
        // Alignment was turned on again: the frames have only been checked.
        ui.colored_label(ui.visuals().warn_fg_color, tr("align-changed"));
        return;
    }
    let flagged = frames.iter().filter(|f| f.enabled && !f.flags.is_empty()).count();
    let rejected = frames.iter().filter(|f| f.alignment.as_ref().is_some_and(|a| a["status"] == "rejected")).count();
    ui.weak(tr_args(
        "align-summary",
        &[("aligned", aligned.into()), ("count", enabled.into()), ("flagged", flagged.into()), ("rejected", rejected.into())],
    ));
    let warn = ui.visuals().warn_fg_color;
    let run = &app.shell.alignment["run"];
    let stale = |reason: &str| run["stale"].as_array().is_some_and(|s| s.iter().any(|r| r == reason));
    // The first that applies: each of them is cured by aligning again.
    if stale("frames") && aligned < enabled {
        ui.colored_label(warn, tr_args("align-missing", &[("count", (enabled - aligned).into())]));
    } else if let Some(key) = [
        ("frames", "align-moved"),
        ("settings", "align-changed"),
        ("develop", "align-develop-changed"),
        ("defects", "align-defects-changed"),
        ("order", "align-order-changed"),
    ]
    .iter()
    .find(|(reason, _)| stale(reason))
    .map(|(_, key)| *key)
    {
        ui.colored_label(warn, tr(key));
    }
    let out_of_order = run["outOfOrder"].as_array().map_or(0, Vec::len);
    if out_of_order > 0 {
        ui.colored_label(warn, tr_args("align-out-of-order", &[("count", out_of_order.into())]));
        let free = !app.shell.running(&[
            "align.run",
            "align.sortByScale",
            "stack.average",
            "stack.pyramid",
            "stack.depthMap",
            "stack.wavelet",
            "stack.slabbed",
        ]);
        if ui.add_enabled(free, egui::Button::new(tr("align-sort"))).on_hover_text(tr("tip-align-sort")).clicked() {
            app.shell.run("align.sortByScale", json!({}));
        }
    }
}

/// The settings: the method, radius and smoothing, the alignment's terms and the framing, then the Advanced section.
fn settings(app: &mut FloraStackApp, ui: &mut egui::Ui) {
    if app.shell.stack_settings.is_null() || app.shell.align_settings.is_null() {
        return;
    }
    ui.label(RichText::new(tr("stack-method")).strong());
    for method in Method::ALL {
        let tip = match method {
            Method::Pyramid => "tip-method-pyramid",
            Method::DepthMap => "tip-method-depth-map",
            Method::Average => "tip-method-average",
            Method::Wavelet => "tip-method-wavelet",
            Method::Both => "tip-method-both",
        };
        let response = row(ui, tip, "method", |ui| ui.radio(app.prefs.method == method, tr(method.label_key())));
        if response.clicked() && app.prefs.method != method {
            app.set_method(method);
            app.preview_only = None;
            app.preview_if_aligned();
        }
    }
    ui.add_space(6.0);
    // Radius and smoothing are the weighted average's and the depth map's; the pyramid and the wavelet method have none.
    let group = match app.prefs.method {
        Method::Average => Some("average"),
        Method::DepthMap | Method::Both => Some("depth_map"),
        Method::Pyramid | Method::Wavelet => None,
    };
    if let Some(group) = group {
        let smoothing = if group == "depth_map" { 256.0 } else { 64.0 };
        stack_slider(app, ui, (group, "radius"), 0.0..=64.0, ("setting-radius", "tip-radius", "radius"));
        stack_slider(app, ui, (group, "smoothing"), 0.0..=smoothing, ("setting-smoothing", "tip-smoothing", "smoothing"));
    } else {
        let tip = if app.prefs.method == Method::Wavelet { "tip-radius-wavelet" } else { "tip-radius-pyramid" };
        ui.add_enabled_ui(false, |ui| {
            let (mut radius, mut smoothing) = (0.0, 0.0);
            row(ui, tip, "radius", |ui| ui.add(egui::Slider::new(&mut radius, 0.0..=64.0).text(tr("setting-radius"))));
            row(ui, tip, "smoothing", |ui| ui.add(egui::Slider::new(&mut smoothing, 0.0..=64.0).text(tr("setting-smoothing"))));
        });
    }
    ui.add_space(6.0);
    // Alignment settings can't change while alignment or a stack reads them.
    let free = !app.shell.running(&["align.run", "stack.average", "stack.pyramid", "stack.depthMap", "stack.wavelet", "stack.slabbed"]);
    // With alignment turned off nothing is estimated, so the terms and their limits don't apply.
    let estimating = free && !app.alignment_off();
    ui.label(RichText::new(tr("align-terms")).strong());
    align_toggle(app, ui, &["shift_x", "shift_y"], ("align-shift", "tip-align-shift", "alignment"), estimating);
    align_toggle(app, ui, &["scale"], ("align-scale", "tip-align-scale", "alignment"), estimating);
    align_toggle(app, ui, &["rotation"], ("align-rotation", "tip-align-rotation", "alignment"), estimating);
    align_toggle(app, ui, &["brightness"], ("align-brightness", "tip-align-brightness", "alignment"), estimating);
    align_toggle(app, ui, &["white_balance"], ("align-white-balance", "tip-align-white-balance", "alignment"), estimating);
    ui.add_space(6.0);
    let framing = app.shell.align_settings["framing"].as_str().unwrap_or("narrow").to_owned();
    let mut picked = None;
    ui.label(RichText::new(tr("setting-framing")).strong());
    for (value, label, tip) in [
        ("narrow", "framing-narrow", "tip-framing-narrow"),
        ("wide", "framing-wide", "tip-framing-wide"),
        ("common", "framing-common", "tip-framing-common"),
    ] {
        let response = row(ui, tip, "framing", |ui| ui.add_enabled(free, egui::RadioButton::new(framing == value, tr(label))));
        if response.clicked() && framing != value {
            picked = Some(value);
        }
    }
    if let Some(value) = picked {
        set_align(app, json!({ "framing": value }), None);
        app.preview_if_aligned();
    }
    ui.add_space(6.0);
    egui::CollapsingHeader::new(tr("advanced")).id_salt("advanced").show(ui, |ui| advanced(app, ui, free));
}

/// Everything else: the methods' other settings, and alignment's.
fn advanced(app: &mut FloraStackApp, ui: &mut egui::Ui, free: bool) {
    let method = app.prefs.method;
    if matches!(method, Method::Pyramid | Method::Both) {
        ui.label(RichText::new(tr("method-pyramid")).strong());
        stack_slider(app, ui, ("pyramid", "grit"), 0.0..=1.0, ("setting-grit", "tip-grit", "grit"));
        stack_slider(app, ui, ("pyramid", "range_limit"), 0.0..=1.0, ("setting-range-limit", "tip-range-limit", "range-limit"));
        stack_slider(app, ui, ("pyramid", "levels"), 0.0..=10.0, ("setting-levels", "tip-levels", "levels"));
        let tones = [("compress", "tone-compress"), ("clip", "tone-clip"), ("keep", "tone-keep")];
        stack_choice(app, ui, ("pyramid", "tone"), &tones, ("setting-tone", "tip-tone", "tone"));
        let decisions = [("luminance", "decisions-luminance"), ("channels", "decisions-channels")];
        stack_choice(app, ui, ("pyramid", "decisions"), &decisions, ("setting-decisions", "tip-decisions", "decisions"));
    }
    if method == Method::Wavelet {
        ui.label(RichText::new(tr("method-wavelet")).strong());
        stack_slider(app, ui, ("wavelet", "grit"), 0.0..=1.0, ("setting-grit", "tip-grit", "grit"));
        stack_slider(app, ui, ("wavelet", "noise_floor"), 0.0..=2.0, ("setting-noise-floor", "tip-noise-floor", "noise-floor"));
        stack_slider(app, ui, ("wavelet", "range_limit"), 0.0..=1.0, ("setting-range-limit", "tip-range-limit", "range-limit"));
        stack_slider(app, ui, ("wavelet", "levels"), 0.0..=10.0, ("setting-levels", "tip-levels", "levels"));
        let tones = [("compress", "tone-compress"), ("clip", "tone-clip"), ("keep", "tone-keep")];
        stack_choice(app, ui, ("wavelet", "tone"), &tones, ("setting-tone", "tip-tone", "tone"));
        let windows = [(json!(3), "window-small"), (json!(5), "window-large")];
        stack_pick(app, ui, ("wavelet", "window"), &windows, ("setting-window", "tip-window", "window"));
        let lowpass = [("focus", "lowpass-focus"), ("average", "lowpass-average"), ("select", "lowpass-select")];
        stack_choice(app, ui, ("wavelet", "lowpass"), &lowpass, ("setting-lowpass", "tip-lowpass", "coarse-tones"));
        let banks = [("bior22", "wavelet-bior22"), ("db2", "wavelet-db2")];
        stack_choice(app, ui, ("wavelet", "wavelet"), &banks, ("setting-wavelet", "tip-wavelet", "filter"));
        stack_toggle(app, ui, ("wavelet", "consistency"), ("setting-consistency", "tip-consistency", "consistency"));
    }
    if method == Method::Average {
        ui.label(RichText::new(tr("method-average")).strong());
        stack_slider(app, ui, ("average", "power"), 0.5..=4.0, ("setting-power", "tip-power", "power"));
    }
    if method.uses_depth() {
        ui.label(RichText::new(tr("method-depth-map")).strong());
        ui.weak(tr("threshold-when-stacking"));
    }
    ui.add_space(4.0);
    ui.label(RichText::new(tr("align-heading")).strong());
    let estimating = free && !app.alignment_off();
    align_toggle(app, ui, &["refine"], ("align-refine", "tip-align-refine", "refine"), estimating);
    align_slider(app, ui, "max_shift", 0.0..=50.0, ("align-max-shift", "tip-align-limits", "limits"), estimating);
    align_slider(app, ui, "max_scale", 0.0..=50.0, ("align-max-scale", "tip-align-limits", "limits"), estimating);
    align_slider(app, ui, "max_rotation", 0.0..=45.0, ("align-max-rotation", "tip-align-limits", "limits"), estimating);
    align_slider(app, ui, "min_score", 0.0..=1.0, ("align-min-score", "tip-align-min-score", "match-score"), estimating);
    align_toggle(app, ui, &["reject"], ("align-reject", "tip-align-reject", "reject"), estimating);
    align_slider(app, ui, "resolution", 64.0..=16384.0, ("align-resolution", "tip-align-resolution", "resolution"), estimating);
    align_toggle(app, ui, &["automatic_order"], ("align-automatic-order", "tip-align-automatic-order", "order"), free);
    align_toggle(app, ui, &["reverse_order"], ("align-reverse-order", "tip-align-reverse-order", "order"), free);
    align_slider(app, ui, "min_sharp_fraction", 0.0..=1.0, ("align-min-sharp", "tip-align-min-sharp", "out-of-focus"), estimating);
    align_slider(app, ui, "min_motion", 0.1..=100.0, ("align-min-motion", "tip-align-min-motion", "motion"), estimating);
    align_toggle(app, ui, &["detect_defects"], ("align-detect-defects", "tip-align-detect-defects", "defects"), free);
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.small_button(tr("stack-reset")).clicked()
            && let Some(result) = app.shell.run("stack.reset", json!({}))
        {
            app.shell.stack_settings = result["settings"].clone();
            app.preview_if_aligned();
        }
        if ui.add_enabled(free, egui::Button::new(tr("align-reset")).small()).clicked()
            && let Some(result) = app.shell.run("align.reset", json!({}))
        {
            app.shell.align_settings = result["settings"].clone();
        }
    });
}

/// The depth map's contrast threshold, before the stack: its mode and value over a live picture of what falls below
/// it, then Continue.
fn threshold_step(app: &mut FloraStackApp, ui: &mut egui::Ui) {
    egui::Frame::group(ui.style()).fill(ui.visuals().faint_bg_color).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("threshold-title")).strong());
            learn_more(ui, "contrast-threshold");
        });
        ui.label(tr("threshold-text"));
        let depth = app.shell.stack_settings["depth_map"].clone();
        let mode = depth["threshold"].as_str().unwrap_or("auto").to_owned();
        let shown = app.shell.threshold.clone();
        let measuring = app.after_align.is_some() || app.shell.running(&["stack.threshold"]);
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [("auto", "threshold-auto"), ("percentile", "threshold-percentile"), ("level", "threshold-level")] {
                if ui.radio(mode == value, tr(label)).on_hover_text(tr("tip-threshold-mode")).clicked() && mode != value {
                    // The new mode starts where the threshold is now, so that the picture stays as it was.
                    match (value, &shown) {
                        ("percentile", Some(s)) => {
                            set_stack(app, "depth_map", "percentile", &json!((s["below"].as_f64().unwrap_or(0.3) * 100.0).round()), false);
                        }
                        ("level", Some(s)) => set_stack(app, "depth_map", "level", &s["level"], false),
                        _ => {}
                    }
                    set_stack(app, "depth_map", "threshold", &json!(value), false);
                    changed = true;
                }
            }
        });
        let slider = match mode.as_str() {
            "percentile" => Some(("percentile", 0.0..=100.0, false)),
            "level" => Some(("level", 1e-5..=0.1, true)),
            _ => None,
        };
        if let Some((key, range, logarithmic)) = slider {
            let mut value = depth[key].as_f64().unwrap_or(*range.start());
            let label = if key == "percentile" { "threshold-percentile" } else { "threshold-level" };
            let response = ui.add(egui::Slider::new(&mut value, range).logarithmic(logarithmic).text(tr(label))).on_hover_text(tr("tip-threshold"));
            if response.changed() {
                set_stack(app, "depth_map", key, &json!(value), true);
                changed = true;
            }
        }
        if changed {
            app.measure_threshold();
        }
        match (&shown, measuring) {
            (Some(s), false) => {
                let below = (s["below"].as_f64().unwrap_or(0.0) * 100.0).round();
                ui.weak(tr_args("threshold-below", &[("share", below.into())]));
            }
            _ => {
                ui.weak(tr("threshold-measuring"));
            }
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(shown.is_some(), egui::Button::new(tr("threshold-continue"))).clicked() {
                app.stack_now();
            }
            if ui.button(tr("cancel")).clicked() {
                app.cancel_threshold();
            }
        });
    });
}

/// A number as short text: at most three decimals, no trailing zeros.
fn short(v: f64) -> String {
    let text = format!("{v:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// What an output was made with, in a line: its method and main parameters.
pub fn made_with(method: &str, parameters: &Value) -> String {
    let (label, keys): (&str, &[(&str, &str)]) = match method {
        "average" => ("method-average", &[("radius", "setting-radius"), ("smoothing", "setting-smoothing"), ("power", "setting-power")]),
        "pyramid" => ("method-pyramid", &[("grit", "setting-grit"), ("rangeLimit", "setting-range-limit")]),
        "depth-map" => ("method-depth-map", &[("radius", "setting-radius"), ("smoothing", "setting-smoothing")]),
        "wavelet" => (
            "method-wavelet",
            &[("grit", "setting-grit"), ("noiseFloor", "setting-noise-floor"), ("rangeLimit", "setting-range-limit"), ("window", "setting-window")],
        ),
        other => return other.to_owned(),
    };
    let mut parts = vec![tr(label)];
    for (key, name) in keys {
        if let Some(v) = parameters[*key].as_f64() {
            parts.push(format!("{} {}", crate::i18n::in_sentence(&tr(name)), short(v)));
        }
    }
    if method == "depth-map" {
        match parameters["threshold"].as_str() {
            Some("percentile") => {
                parts.push(tr_args("made-percentile", &[("value", short(parameters["percentile"].as_f64().unwrap_or(0.0)).into())]));
            }
            Some("level") => parts.push(tr_args("made-level", &[("value", short(parameters["level"].as_f64().unwrap_or(0.0)).into())])),
            _ => parts.push(tr("made-auto")),
        }
    }
    parts.join(" · ")
}

/// The outputs, oldest first: each with what it was made with, to show it or to pick it for comparing.
pub fn outputs(app: &mut FloraStackApp, ui: &mut egui::Ui) {
    if app.shell.outputs.is_empty() {
        return;
    }
    ui.label(RichText::new(tr("outputs-heading")).strong());
    for output in app.shell.outputs.clone() {
        ui.horizontal(|ui| {
            let mut picked = app.compare.contains(&output.id);
            if ui.checkbox(&mut picked, tr("output-compare")).on_hover_text(tr("tip-compare")).changed() {
                app.pick_compare(output.id);
            }
            let selected = app.selection == Selection::Output(output.id);
            let parameters = serde_json::to_string_pretty(&output.parameters).unwrap_or_default();
            if ui.selectable_label(selected, &output.name).on_hover_text(parameters).clicked() {
                app.select(Selection::Output(output.id));
            }
        });
        ui.weak(made_with(&output.method, &output.parameters));
    }
    if app.compare.len() == 2 {
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [(Compare::Split, "compare-split"), (Compare::SideBySide, "compare-side")] {
                if ui.radio(app.prefs.compare == mode, tr(label)).clicked() {
                    app.prefs.compare = mode;
                    app.viewer.set_compare(mode);
                }
            }
        });
    } else if app.shell.outputs.len() > 1 {
        ui.weak(tr("compare-hint"));
    }
}

impl FloraStackApp {
    /// Whether the project's frames are aligned: what stacking and previews need.
    pub fn aligned(&self) -> bool {
        self.shell.engine().project().is_some_and(|p| p.alignment.is_some())
    }

    /// Whether alignment is turned off (the `enabled` setting): the frames are used as shot.
    pub fn alignment_off(&self) -> bool {
        self.shell.align_settings["enabled"] == false
    }

    /// Whether the stack can be previewed and stacked: it is aligned, or alignment is turned off and it has frames,
    /// since `align.run` then only checks them first.
    pub fn stackable(&self) -> bool {
        self.aligned() || (self.alignment_off() && self.shell.frames.iter().any(|f| f.enabled))
    }

    /// Whether Preview, Stack and the threshold's picture run `align.run` first: alignment is turned off, which makes
    /// that run quick, and the project holds no run that fits it, such as one made before alignment was turned off
    /// (`align.info`'s `stale`, which is read again only once the change is: the run's own `enabled` tells until then).
    pub fn needs_as_shot_run(&self) -> bool {
        let run = &self.shell.alignment["run"];
        let fits = self.aligned() && run["settings"]["enabled"] == false && run["stale"].as_array().is_some_and(Vec::is_empty);
        self.alignment_off() && !fits
    }

    /// Runs `align.run` before `next`, which follows once it ends ([`FloraStackApp::after_alignment`]), when
    /// [`FloraStackApp::needs_as_shot_run`]; whether it did. What already waits for that run still follows it, in the
    /// order it was asked for.
    pub fn as_shot_first(&mut self, next: Next) -> bool {
        if !self.needs_as_shot_run() {
            return false;
        }
        // When the run can't start, the engine's message says why, and nothing follows.
        let Some(job) = self.shell.join_or_start("align.run", json!({})) else { return true };
        match &mut self.after_align {
            Some(after) if after.job == job => {
                if !after.then.contains(&next) {
                    after.then.push(next);
                }
            }
            after => *after = Some(AfterAlign { job, then: vec![next] }),
        }
        true
    }

    /// Does what waited for an `align.run`, in the order it was asked for, once that run is done; when it failed or was
    /// cancelled, the engine's message says so and nothing follows.
    pub fn after_alignment(&mut self) {
        if self.shell.running(&["align.run"]) {
            return;
        }
        let Some(AfterAlign { job, then }) = self.after_align.take() else { return };
        if self.shell.engine().job(job).is_none_or(|j| j.state != JobState::Done) || self.needs_as_shot_run() {
            return;
        }
        for next in &then {
            match next {
                // Stacking closes the step, and leaves its picture nothing to show.
                Next::Threshold if self.threshold_step && !then.contains(&Next::Stack) => self.measure_threshold(),
                Next::Threshold => {}
                Next::Preview => self.preview(),
                Next::Stack => self.stack(),
            }
        }
    }

    /// Asks for the contrast threshold's picture, of the frames as they will be stacked.
    pub fn measure_threshold(&mut self) {
        if !self.as_shot_first(Next::Threshold) {
            self.shell.run("stack.threshold", json!({}));
        }
    }

    /// Asks for a preview of the current method, when the frames are aligned; while the threshold step is open, the
    /// threshold's picture follows instead.
    pub fn preview_if_aligned(&mut self) {
        if self.threshold_step {
            self.measure_threshold();
        } else if self.aligned() {
            self.preview();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outputs_say_what_they_were_made_with() {
        let average = made_with("average", &json!({ "radius": 2.0, "smoothing": 8.0, "power": 3.0, "framing": "narrow" }));
        assert_eq!(average, "Weighted average · radius 2 · smoothing 8 · power 3");
        let depth = made_with("depth-map", &json!({ "radius": 2.5, "smoothing": 8.0, "threshold": "percentile", "percentile": 40.0 }));
        assert_eq!(depth, "Depth map · radius 2.5 · smoothing 8 · fills 40%");
        assert_eq!(made_with("pyramid", &json!({ "grit": 0.25, "rangeLimit": 1.0 })), "Pyramid · grit 0.25 · range limit 1");
        let wavelet = made_with("wavelet", &json!({ "grit": 0.5, "noiseFloor": 0.4, "rangeLimit": 1.0, "window": 3 }));
        assert_eq!(wavelet, "Wavelet · grit 0.5 · noise floor 0.4 · range limit 1 · window 3");
        assert_eq!(made_with("slab", &json!({})), "slab", "an unknown method shows as its name");
        assert!(docs_url_in("en-US", "radius").ends_with("/blob/main/book/src/user/stack-tab.md#radius"));
        assert!(docs_url_in("es", "radius").ends_with("/blob/main/book/i18n/es/src/user/stack-tab.md#radius"));
    }

    #[test]
    fn every_learn_more_link_has_its_section_in_the_docs() {
        let docs = crate::help::STACK_TAB;
        let sections: Vec<String> = docs.lines().filter_map(|l| l.strip_prefix("## ")).map(crate::help::anchor).collect();
        let source = include_str!("stack_tab.rs");
        // A setting's section is the literal after its tooltip's key, or the one `learn_more` and `row` are given.
        let mut anchors: Vec<&str> = source
            .split("\"tip-")
            .skip(1)
            .filter_map(|piece| piece.split_once('"').and_then(|(_, rest)| rest.strip_prefix(", \"")).and_then(|rest| rest.split('"').next()))
            .collect();
        for call in ["learn_more(ui, \"", "row(ui, tip, \""] {
            anchors.extend(source.split(call).skip(1).filter_map(|piece| piece.split('"').next()));
        }
        let anchors: Vec<&str> = anchors.into_iter().filter(|a| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase() || c == '-')).collect();
        assert!(anchors.len() > 20, "{anchors:?}");
        for a in &anchors {
            assert!(sections.iter().any(|s| s == a), "book/src/user/stack-tab.md has no section for #{a}: {sections:?}");
            assert!(crate::help::section(docs, a).is_some_and(|(_, text)| !text.is_empty()), "the help window finds #{a}");
        }
        // Every translation has every section, and its links to its sections lead somewhere.
        for t in crate::help::TRANSLATED {
            let ids: Vec<String> = t.page.lines().filter_map(|l| l.strip_prefix("## ")).map(|l| crate::help::heading(l).1).collect();
            for a in &anchors {
                assert!(crate::help::section(t.page, a).is_some_and(|(_, text)| !text.is_empty()), "the {} page has no section for #{a}", t.tag);
            }
            for target in t.page.split("](#").skip(1).filter_map(|piece| piece.split(')').next()) {
                assert!(ids.iter().any(|s| s == target), "the {} page links to #{target}, which has no section", t.tag);
            }
        }
        // The page's own links to its sections lead somewhere too.
        for target in docs.split("](#").skip(1).filter_map(|piece| piece.split(')').next()) {
            assert!(sections.iter().any(|s| s == target), "a link to #{target}, which has no section");
        }
    }
}
