//! The alignment commands on synthetic stacks written as frame files: `align.run` orders the stack from its narrow
//! end, flags the frames focused off the scene, and records the run in the project, as one undo step that survives a
//! save; `align.info` frames the stored alignment three ways; `align.sortByScale` restores a shuffled stack and is
//! undone whole; `align.setMaster` makes a frame the master, rebasing the stored alignment; stacks that can't be
//! aligned change nothing; and with alignment turned off the frames are used as shot.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::path::{Path, PathBuf};

use common::{TempDir, breathing, config, path_list, run, state, synthetic_frames};
use florastack_engine::{CommandError, Engine, Value, json};

fn quoted(path: &Path) -> String {
    serde_json::to_string(&path.display().to_string()).unwrap()
}

/// An engine with a new project in `dir` holding `files`, in that order; and the frames' ids.
fn project_with(dir: &Path, files: &[PathBuf]) -> (Engine, Vec<u64>) {
    std::fs::create_dir_all(dir).unwrap();
    let mut engine = Engine::new(config(dir));
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Stack", "folder": {} }}"#, quoted(dir)));
    let added = run(&mut engine, "project.addFrames", &format!(r#"{{ "paths": [{}] }}"#, path_list(files)));
    let ids: Vec<u64> = added["added"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(ids.len(), files.len(), "{added}");
    (engine, ids)
}

fn ids_of(value: &Value) -> Vec<u64> {
    value.as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()
}

#[test]
fn aligning_orders_the_stack_from_its_narrow_end_and_flags_frames_out_of_focus() {
    let dir = TempDir::new("align-run");
    // Nine frames focused every quarter from 0.75 in front of the scene to 0.25 behind it, each 1% larger than the one
    // before: the last is the narrow end, and the first two, blurred by 4 pixels or more everywhere, have nothing in
    // focus.
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(9, 0.01, Some((-0.75, 1.25)), 3));
    let (mut engine, ids) = project_with(dir.path(), &files);
    let before = state(&engine);
    let aligned = run(&mut engine, "align.run", "{}");
    println!("{aligned}");
    assert_eq!((aligned["master"].as_u64(), &aligned["narrowEnd"], &aligned["start"]), (Some(ids[8]), &json!("last"), &json!("last")));
    assert_eq!(ids_of(&aligned["order"]), ids.iter().rev().copied().collect::<Vec<_>>(), "processed from the narrow end");
    let out_of_focus = ids_of(&aligned["outOfFocus"]);
    assert!(out_of_focus.contains(&ids[0]) && out_of_focus.contains(&ids[1]), "{aligned}");
    assert!(out_of_focus.iter().all(|id| [ids[0], ids[1], ids[2], ids[8]].contains(id)), "{aligned}");
    assert_eq!(aligned["rejected"], json!([]));

    // The frame list shows the flags, for the user to disable the frames.
    let listed = run(&mut engine, "project.frames", "{}");
    let frames = listed["frames"].as_array().unwrap();
    assert!(frames.iter().all(|f| f["aligned"] == true), "{listed}");
    assert!(frames[0]["flags"].as_array().unwrap().contains(&json!("out-of-focus")), "{listed}");
    assert_eq!(frames[4]["flags"], json!([]));
    assert!(frames[4]["sharpFraction"].as_f64().unwrap() > 0.01);

    // The stored alignment, framed three ways.
    let info = run(&mut engine, "align.info", "{}");
    let r = &info["run"];
    assert_eq!(
        (&info["aligned"], &info["framing"], r["master"].as_u64(), &r["width"], &r["height"]),
        (&json!(true), &json!("narrow"), Some(ids[8]), &json!(160), &json!(120))
    );
    let framing = |name: &str| r["framings"].as_array().unwrap().iter().find(|f| f["framing"] == name).unwrap().clone();
    assert_eq!(framing("narrow"), json!({ "framing": "narrow", "width": 160, "height": 120, "toMaster": [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] }));
    let (wide, common) = (framing("wide"), framing("common"));
    assert!(wide["width"].as_u64().unwrap() > 170 && wide["height"].as_u64().unwrap() > 125, "{wide}");
    assert!(common["width"].as_u64().unwrap() <= 160 && common["width"].as_u64().unwrap() > 150, "{common}");
    let infos = r["frames"].as_array().unwrap();
    assert_eq!(infos.len(), 9);
    assert_eq!((&infos[8]["status"], &infos[8]["scale"]), (&json!("master"), &json!(1.0)));
    assert!(infos[..8].iter().all(|f| f["scale"].as_f64().unwrap() < 1.0 && f["status"] == "aligned"), "every other frame sees more: {info}");

    // One undo step; saved and reopened, it is all there.
    let after = state(&engine);
    run(&mut engine, "edit.undo", "{}");
    assert_eq!(state(&engine), before);
    assert_eq!(run(&mut engine, "align.info", "{}")["aligned"], false);
    run(&mut engine, "edit.redo", "{}");
    assert_eq!(state(&engine), after);
    run(&mut engine, "project.save", "{}");
    let path = engine.project_path().unwrap().to_path_buf();
    run(&mut engine, "project.close", "{}");
    run(&mut engine, "project.open", &format!(r#"{{ "path": {} }}"#, quoted(&path)));
    assert_eq!(run(&mut engine, "align.info", "{}"), info);

    // The framing follows the settings at once, with no new alignment.
    run(&mut engine, "align.set", r#"{ "framing": "wide" }"#);
    assert_eq!(run(&mut engine, "align.info", "{}")["framing"], "wide");

    // The flagged frames disabled and the stack aligned again: they lose their alignment.
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": {}, "enabled": false }}"#, json!(out_of_focus)));
    let again = run(&mut engine, "align.run", "{}");
    assert!(ids_of(&again["order"]).iter().all(|id| !out_of_focus.contains(id)), "{again}");
    let listed = run(&mut engine, "project.frames", "{}");
    for f in listed["frames"].as_array().unwrap() {
        let disabled = out_of_focus.contains(&f["id"].as_u64().unwrap());
        assert_eq!(f["aligned"] == false, disabled, "{f}");
    }
}

#[test]
fn sorting_by_scale_restores_a_shuffled_stack_in_one_undo_step() {
    let dir = TempDir::new("align-sort");
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(8, 0.02, None, 4));
    let shuffled = [5, 2, 7, 0, 3, 6, 1, 4];
    let (mut engine, ids) = project_with(dir.path(), &shuffled.map(|i| files[i].clone()));
    // A frame that isn't enabled keeps its place.
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": false }}"#, ids[4]));
    let before = state(&engine);
    let sorted = run(&mut engine, "align.sortByScale", "{}");
    println!("{sorted}");
    let order = ids_of(&sorted["frameOrder"]);
    let names: Vec<usize> = order.iter().map(|id| shuffled[ids.iter().position(|i| i == id).unwrap()]).collect();
    assert_eq!(names[4], 3, "the disabled frame stays where it was: {names:?}");
    let enabled: Vec<usize> = names.iter().copied().filter(|&n| n != 3).collect();
    let forward = [0, 1, 2, 4, 5, 6, 7];
    assert!(enabled == forward || enabled.iter().rev().copied().eq(forward), "{names:?}");
    let project_order: Vec<u64> = engine.project().unwrap().frames.iter().map(|f| f.id().get()).collect();
    assert_eq!(project_order, order);
    let info = run(&mut engine, "align.info", "{}");
    assert_eq!(info["run"]["frames"].as_array().unwrap().len(), 7, "the enabled frames are aligned");
    assert_eq!(sorted["rejected"], json!([]));

    // The new order and the alignment are one step.
    let after = state(&engine);
    let history = run(&mut engine, "edit.history", "{}");
    assert_eq!(history["undo"][0]["command"], "align.sortByScale");
    run(&mut engine, "edit.undo", "{}");
    assert_eq!(state(&engine), before, "the shuffled order, unaligned");
    run(&mut engine, "edit.redo", "{}");
    assert_eq!(state(&engine), after);
}

#[test]
fn stacks_that_cant_be_aligned_or_sorted_change_nothing() {
    let dir = TempDir::new("align-errors");
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Empty", "folder": {} }}"#, quoted(dir.path())));
    for name in ["align.run", "align.sortByScale"] {
        let e = engine.dispatch_json(name, "{}").unwrap_err();
        assert_eq!(e.code(), "unavailable", "{name}: {e}");
        assert!(e.to_string().contains("enabled frames"), "{e}");
    }
    run(&mut engine, "project.close", r#"{ "discardChanges": true }"#);

    // Frames too small to align, and a frame of another size.
    let fixture = common::fixture_project(&dir.path().join("fixture"));
    run(&mut engine, "project.open", &format!(r#"{{ "path": {} }}"#, quoted(&fixture.path)));
    let before = state(&engine);
    let job = common::job_of(engine.dispatch_json("align.run", "{}").unwrap());
    let e = engine.wait(job).unwrap_err();
    assert_eq!(e.code(), "align", "{e}");
    assert!(e.to_string().contains("too small"), "{e}");
    assert_eq!(state(&engine), before);
    run(&mut engine, "project.close", r#"{ "discardChanges": true }"#);

    let mut files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(4, 0.0, None, 5));
    files.extend(synthetic_frames(dir.path(), "other", 100, 80, &breathing(1, 0.0, None, 6)));
    let (mut engine, ids) = project_with(&dir.path().join("sizes"), &files);
    let job = common::job_of(engine.dispatch_json("align.run", "{}").unwrap());
    let e = engine.wait(job).unwrap_err();
    assert_eq!(e.code(), "unavailable", "{e}");
    assert!(e.to_string().contains(&format!("frame {}", ids[4])) && e.to_string().contains("100x80"), "{e}");
    assert!(engine.project().unwrap().alignment.is_none());

    // Frames that don't breathe can't be sorted by scale; one frame can't be sorted at all.
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": false }}"#, ids[4]));
    let before = state(&engine);
    let steps = run(&mut engine, "edit.history", "{}")["undo"].as_array().unwrap().len();
    let job = common::job_of(engine.dispatch_json("align.sortByScale", "{}").unwrap());
    let e = engine.wait(job).unwrap_err();
    assert_eq!(e.code(), "align", "{e}");
    assert!(e.to_string().contains("too little to sort"), "{e}");
    assert_eq!(state(&engine), before);
    assert_eq!(run(&mut engine, "edit.history", "{}")["undo"].as_array().unwrap().len(), steps);
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}, {}, {}], "enabled": false }}"#, ids[1], ids[2], ids[3]));
    assert_eq!(engine.dispatch_json("align.sortByScale", "{}").unwrap_err().code(), "unavailable");
}

#[test]
fn a_cancelled_alignment_changes_nothing() {
    let dir = TempDir::new("align-cancel");
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(6, 0.01, None, 7));
    let (mut engine, _) = project_with(dir.path(), &files);
    let before = state(&engine);
    let steps = run(&mut engine, "edit.history", "{}")["undo"].as_array().unwrap().len();
    for name in ["align.run", "align.sortByScale"] {
        let job = common::job_of(engine.dispatch_json(name, "{}").unwrap());
        // Cancelling wins over a job that finishes anyway: its commit is dropped.
        assert!(engine.cancel(job));
        assert!(matches!(engine.wait(job), Err(CommandError::Cancelled)), "{name}");
        assert_eq!(state(&engine), before, "{name}");
        assert_eq!(run(&mut engine, "edit.history", "{}")["undo"].as_array().unwrap().len(), steps);
    }
}

#[test]
fn settings_merge_and_are_checked() {
    let dir = TempDir::new("align-settings");
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Settings", "folder": {} }}"#, quoted(dir.path())));
    assert_eq!(run(&mut engine, "align.get", "{}")["settings"]["framing"], "narrow");
    run(&mut engine, "align.set", r#"{ "rotation": false, "framing": "common" }"#);
    let s = run(&mut engine, "align.set", r#"{ "reverse_order": true }"#)["settings"].clone();
    assert_eq!(
        (&s["rotation"], &s["framing"], &s["reverse_order"], &s["automatic_order"]),
        (&json!(false), &json!("common"), &json!(true), &json!(true))
    );
    for bad in [r#"{ "framing": "widest" }"#, r#"{ "min_sharp_fraction": 2 }"#, r#"{ "max_shift": 500 }"#, r#"{ "rotaton": false }"#] {
        assert_eq!(engine.dispatch_json("align.set", bad).unwrap_err().code(), "params", "{bad}");
    }
    assert_eq!(run(&mut engine, "align.reset", "{}")["settings"], serde_json::to_value(florastack_engine::AlignSettings::default()).unwrap());
    assert!(engine.project().unwrap().preferences.group(florastack_engine::model::Group::Align).is_empty());
}

/// The names of the stages a job went through, from the engine's events.
fn stages(events: &std::sync::mpsc::Receiver<florastack_engine::Event>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for event in events.try_iter() {
        if let florastack_engine::Event::Job { job } = event
            && let Some(stage) = job.progress.stage.clone().filter(|s| seen.last() != Some(s))
        {
            seen.push(stage);
        }
    }
    seen
}

#[test]
fn a_stack_out_of_order_is_reported_and_sorted_by_the_scales_it_was_aligned_with() {
    let dir = TempDir::new("align-out-of-order");
    // As a camera's focus stacking mode may shoot: the frame at the focus point first, then from the nearest on.
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(8, 0.01, None, 4));
    let shot = [3, 0, 1, 2, 4, 5, 6, 7];
    let (mut engine, ids) = project_with(dir.path(), &shot.map(|i| files[i].clone()));
    let aligned = run(&mut engine, "align.run", "{}");
    println!("{aligned}");
    assert_eq!((ids_of(&aligned["outOfOrder"]), &aligned["rejected"], &aligned["reordered"]), (vec![ids[0]], &json!([]), &json!(false)));
    let info = run(&mut engine, "align.info", "{}");
    assert_eq!((ids_of(&info["run"]["outOfOrder"]), &info["run"]["stale"]), (vec![ids[0]], &json!([])));

    // The run has the scales: sorting reads the frames once, to align them in their new order.
    let events = engine.subscribe();
    let sorted = run(&mut engine, "align.sortByScale", "{}");
    assert_eq!(stages(&events), ["Aligning frames"], "no measuring pass");
    let names: Vec<usize> = ids_of(&sorted["frameOrder"]).iter().map(|id| shot[ids.iter().position(|i| i == id).unwrap()]).collect();
    assert_eq!(names, [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!((&sorted["outOfOrder"], &sorted["rejected"]), (&json!([]), &json!([])));
    assert_eq!(run(&mut engine, "align.info", "{}")["run"]["outOfOrder"], json!([]));
    assert_eq!(run(&mut engine, "edit.history", "{}")["undo"][0]["command"], "align.sortByScale");

    // A run that no longer fits the project isn't trusted for its scales: sorting measures them again.
    run(&mut engine, "align.set", r#"{ "rotation": false }"#);
    let events = engine.subscribe();
    let again = run(&mut engine, "align.sortByScale", "{}");
    assert_eq!(stages(&events), ["Measuring scales", "Aligning frames"]);
    assert_eq!(again["frameOrder"], sorted["frameOrder"]);
}

#[test]
#[allow(clippy::too_many_lines)] // One change after another to the same project.
fn an_alignment_that_no_longer_fits_the_project_says_why_and_a_new_order_reads_no_frame() {
    let dir = TempDir::new("align-stale");
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(7, 0.01, None, 9));
    // The same stack aligned from the other end at once, to compare with.
    let (mut reversed, _) = project_with(&dir.path().join("reversed"), &files[..6]);
    run(&mut reversed, "align.set", r#"{ "reverse_order": true }"#);
    let expected = run(&mut reversed, "align.run", "{}");
    let expected_info = run(&mut reversed, "align.info", "{}");

    let (mut engine, ids) = project_with(&dir.path().join("stale"), &files);
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": false }}"#, ids[6]));
    let aligned = run(&mut engine, "align.run", "{}");
    assert_eq!((aligned["master"].as_u64(), &aligned["start"]), (Some(ids[5]), &json!("last")), "{aligned}");
    let stale = |engine: &mut Engine| run(engine, "align.info", "{}")["run"]["stale"].clone();
    assert_eq!(stale(&mut engine), json!([]));

    // The framing never makes it stale; another setting does, and stacking says so too.
    run(&mut engine, "align.set", r#"{ "framing": "wide" }"#);
    assert_eq!(stale(&mut engine), json!([]));
    assert!(run(&mut engine, "stack.preview", "{}").get("staleAlignment").is_none());
    run(&mut engine, "align.set", r#"{ "rotation": false }"#);
    assert_eq!(stale(&mut engine), json!(["settings"]));
    assert_eq!(run(&mut engine, "stack.preview", "{}")["staleAlignment"], json!(["settings"]));
    run(&mut engine, "align.set", r#"{ "rotation": true, "framing": "narrow" }"#);
    assert_eq!(stale(&mut engine), json!([]), "set back, it fits again");
    // The develop settings.
    run(&mut engine, "develop.set", r#"{ "exposure": 1.0 }"#);
    assert_eq!(stale(&mut engine), json!(["develop"]));
    run(&mut engine, "develop.set", r#"{ "exposure": 0.0 }"#);
    assert_eq!(stale(&mut engine), json!([]));
    // A frame enabled since isn't in the run; disabled again, the run is whole. A frame of the run disabled is only
    // left out of the stack.
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": true }}"#, ids[6]));
    assert_eq!(stale(&mut engine), json!(["frames"]));
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}, {}], "enabled": false }}"#, ids[6], ids[2]));
    assert_eq!(stale(&mut engine), json!([]));
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": true }}"#, ids[2]));

    // Only the processing order: `align.run` orders the run again, with the frames' files gone.
    run(&mut engine, "align.set", r#"{ "reverse_order": true }"#);
    assert_eq!(stale(&mut engine), json!(["order"]));
    for file in &files {
        std::fs::remove_file(file).unwrap();
    }
    let before = state(&engine);
    let frames_before = run(&mut engine, "align.info", "{}")["run"]["frames"].clone();
    let events = engine.subscribe();
    let reordered = run(&mut engine, "align.run", "{}");
    println!("{reordered}");
    assert_eq!(stages(&events), ["Ordering the stack"]);
    assert_eq!(reordered["reordered"], true);
    for key in ["master", "narrowEnd", "start", "order", "outOfFocus", "moved", "rejected", "outOfOrder"] {
        assert_eq!(reordered[key], expected[key], "{key}");
    }
    assert_eq!(reordered["master"].as_u64(), Some(ids[0]), "the wide end's frame");
    let info = run(&mut engine, "align.info", "{}");
    assert_eq!(info["run"]["stale"], json!([]));
    let (ours, theirs) = (info["run"]["frames"].as_array().unwrap(), expected_info["run"]["frames"].as_array().unwrap());
    assert_eq!(ours.len(), 6);
    let numbers = |v: &Value| -> Vec<f64> { v.as_array().unwrap().iter().flat_map(|r| r.as_array().unwrap()).map(|n| n.as_f64().unwrap()).collect() };
    for (k, (a, b)) in ours.iter().zip(theirs).enumerate() {
        // Rebased twice instead of once: the same but for rounding.
        for key in ["scale", "rotation", "gain", "score"] {
            assert!((a[key].as_f64().unwrap() - b[key].as_f64().unwrap()).abs() < 1e-9, "frame {k}, {key}: {a} {b}");
        }
        assert!(numbers(&a["transform"]).iter().zip(numbers(&b["transform"])).all(|(x, y)| (x - y).abs() < 1e-7), "frame {k}: {a} {b}");
        for key in ["status", "flags", "sharpFraction", "reference"] {
            assert_eq!(a[key], b[key], "frame {k}, {key}");
        }
        // What moved in a frame against its neighbor is kept as it was measured.
        assert_eq!(a.get("motion"), frames_before[k].get("motion"), "frame {k}");
    }
    // The aligned previews are on the new master's canvas, and it is all one undo step.
    let aligned_previews = |engine: &Engine| -> Vec<Option<String>> {
        engine.project().unwrap().frames.iter().map(|f| f.aligned_preview.as_ref().and_then(|p| p.key.clone())).collect()
    };
    let now = aligned_previews(&engine);
    assert!(now[..6].iter().all(Option::is_some), "{now:?}");
    run(&mut engine, "edit.undo", "{}");
    assert_eq!(state(&engine), before);
    assert!(aligned_previews(&engine)[1..6].iter().zip(&now[1..6]).all(|(a, b)| a != b), "another canvas");
    // Nothing has changed since it was ordered again: `align.run` aligns anew, and finds the files gone.
    run(&mut engine, "edit.redo", "{}");
    let job = common::job_of(engine.dispatch_json("align.run", "{}").unwrap());
    assert!(engine.wait(job).is_err(), "it reads the frames");
}

#[test]
fn a_master_chosen_by_hand_is_kept_by_every_alignment_and_a_stored_one_is_rebased_onto_it() {
    let dir = TempDir::new("align-master");
    // Each frame 1% larger than the one before: the last is the narrow end, whose frame the processing order makes the
    // master.
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(7, 0.01, None, 5));
    let (mut engine, ids) = project_with(dir.path(), &files);
    let info = |engine: &mut Engine| run(engine, "align.info", "{}");

    // Chosen before the stack is aligned, it applies when it is.
    let set = run(&mut engine, "align.setMaster", &format!(r#"{{ "frame": {} }}"#, ids[2]));
    assert_eq!((set["chosenMaster"].as_u64(), set.get("master"), &set["reordered"]), (Some(ids[2]), None, &json!(false)), "{set}");
    assert_eq!(info(&mut engine)["chosenMaster"].as_u64(), Some(ids[2]));
    let aligned = run(&mut engine, "align.run", "{}");
    assert_eq!((aligned["master"].as_u64(), &aligned["masterChosen"], &aligned["start"]), (Some(ids[2]), &json!(true), &json!("last")), "{aligned}");
    let stored = info(&mut engine);
    assert_eq!((&stored["run"]["masterChosen"], &stored["run"]["stale"]), (&json!(true), &json!([])));
    let frame = |info: &Value, id: u64| info["run"]["frames"].as_array().unwrap().iter().find(|f| f["frame"].as_u64() == Some(id)).unwrap().clone();
    assert_eq!((&frame(&stored, ids[2])["status"], &frame(&stored, ids[2])["gain"]), (&json!("master"), &json!(1.0)));
    // Narrow framing still keeps the narrow end's field of view and pixel grid.
    let narrow = stored["run"]["framings"].as_array().unwrap().iter().find(|f| f["framing"] == "narrow").unwrap().clone();
    assert_eq!((&narrow["width"], &narrow["height"]), (&json!(160), &json!(120)));
    let filmstrip = run(&mut engine, "filmstrip.list", "{}");
    let masters: Vec<u64> =
        filmstrip["frames"].as_array().unwrap().iter().filter(|f| f["master"] == true).map(|f| f["frame"].as_u64().unwrap()).collect();
    assert_eq!(masters, [ids[2]]);

    // A disabled frame, or one that isn't in the project, can't be made the master; nothing changes.
    let before = state(&engine);
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": false }}"#, ids[1]));
    let refused = engine.dispatch("align.setMaster", json!({ "frame": ids[1] })).unwrap_err();
    assert_eq!(refused.code(), "unavailable", "{refused}");
    assert_eq!(engine.dispatch("align.setMaster", json!({ "frame": 9999 })).unwrap_err().code(), "notFound");
    run(&mut engine, "edit.undo", "{}");
    assert_eq!(state(&engine), before);

    // Another frame chosen: the stored run is rebased onto it, with the frames' files gone, in one undo step.
    for file in &files {
        std::fs::remove_file(file).unwrap();
    }
    let events = engine.subscribe();
    let set = run(&mut engine, "align.setMaster", &format!(r#"{{ "frame": {} }}"#, ids[4]));
    assert_eq!(stages(&events), ["Ordering the stack"]);
    assert_eq!((set["master"].as_u64(), &set["reordered"]), (Some(ids[4]), &json!(true)), "{set}");
    let rebased = info(&mut engine);
    assert_eq!((rebased["run"]["master"].as_u64(), &rebased["run"]["stale"]), (Some(ids[4]), &json!([])));
    assert_eq!(&frame(&rebased, ids[4])["transform"], &json!([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]));
    // Each frame's scale relative to the new master is its old one divided by the master's.
    let scale = |info: &Value, id: u64| frame(info, id)["scale"].as_f64().unwrap();
    for &id in &ids {
        let expected = scale(&stored, id) / scale(&stored, ids[4]);
        assert!((scale(&rebased, id) - expected).abs() < 1e-9, "frame {id}: {} for {expected}", scale(&rebased, id));
    }
    assert_eq!(run(&mut engine, "filmstrip.list", "{}")["stale"], 0, "the aligned previews are on the new master's canvas");

    // Letting the processing order choose again: the narrow end's frame.
    let automatic = run(&mut engine, "align.setMaster", r#"{ "frame": null }"#);
    assert_eq!((automatic["master"].as_u64(), &automatic["chosenMaster"]), (Some(ids[6]), &json!(null)), "{automatic}");
    assert_eq!(info(&mut engine)["run"]["masterChosen"], false);
    let unchanged = state(&engine);
    run(&mut engine, "align.setMaster", r#"{ "frame": null }"#);
    assert_eq!(state(&engine), unchanged, "the same choice again changes nothing");
    run(&mut engine, "edit.undo", "{}");
    assert_eq!(info(&mut engine)["run"]["master"].as_u64(), Some(ids[4]));
}

#[test]
fn alignment_turned_off_uses_the_frames_as_shot() {
    let dir = TempDir::new("align-as-shot");
    // A breathing stack, 1% larger every frame: aligned, the last frame would be the narrow end and the master.
    let files = synthetic_frames(dir.path(), "stack", 160, 120, &breathing(5, 0.01, None, 7));
    let (mut engine, ids) = project_with(dir.path(), &files);
    run(&mut engine, "align.set", r#"{ "enabled": false }"#);
    assert_eq!(run(&mut engine, "align.get", "{}")["settings"]["enabled"], false);
    let before = state(&engine);
    let shot = run(&mut engine, "align.run", "{}");
    println!("{shot}");
    assert_eq!(
        (&shot["asShot"], shot["master"].as_u64(), &shot["start"], &shot["narrowEnd"]),
        (&json!(true), Some(ids[0]), &json!("first"), &Value::Null)
    );
    assert_eq!(ids_of(&shot["order"]), ids);
    for key in ["outOfFocus", "moved", "offTrend", "rejected", "outOfOrder"] {
        assert_eq!(shot[key], json!([]), "{key}: {shot}");
    }
    // One undo step.
    let after = state(&engine);
    run(&mut engine, "edit.undo", "{}");
    assert_eq!(state(&engine), before);
    run(&mut engine, "edit.redo", "{}");
    assert_eq!(state(&engine), after);

    // Every frame at the identity, with gain 1, and the whole frame whatever the framing.
    let info = run(&mut engine, "align.info", "{}");
    let r = &info["run"];
    assert_eq!((&r["stale"], &r["settings"]["enabled"]), (&json!([]), &json!(false)), "{info}");
    for f in r["frames"].as_array().unwrap() {
        assert_eq!((&f["transform"], &f["gain"], &f["flags"]), (&json!([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]), &json!(1.0), &json!([])), "{f}");
    }
    for f in r["framings"].as_array().unwrap() {
        assert_eq!((&f["width"], &f["height"]), (&json!(160), &json!(120)), "{f}");
    }
    let listed = run(&mut engine, "project.frames", "{}");
    assert!(listed["frames"].as_array().unwrap().iter().all(|f| f["aligned"] == true && f["preview"] == true), "{listed}");

    // Stacked as shot: nothing warped, so every frame covers the whole canvas.
    let stacked = run(&mut engine, "stack.average", r#"{ "name": "As shot", "radius": 1.0, "smoothing": 1.0 }"#);
    assert_eq!((stacked["width"].as_u64(), stacked["height"].as_u64(), stacked["uncovered"].as_u64()), (Some(160), Some(120), Some(0)), "{stacked}");

    // The estimates' settings don't apply as shot, and changing them leaves the run fitting; the order does apply.
    run(&mut engine, "align.set", r#"{ "max_shift": 2.0, "rotation": false, "min_score": 0.9 }"#);
    assert_eq!(run(&mut engine, "align.info", "{}")["run"]["stale"], json!([]));
    run(&mut engine, "align.set", r#"{ "reverse_order": true }"#);
    assert_eq!(run(&mut engine, "align.info", "{}")["run"]["stale"], json!(["order"]));
    let reordered = run(&mut engine, "align.run", "{}");
    assert_eq!((&reordered["reordered"], &reordered["asShot"], reordered["master"].as_u64()), (&json!(true), &json!(true), Some(ids[4])));

    // Turning alignment on (back at the defaults) makes the run stale, and aligning measures the breathing.
    run(&mut engine, "align.reset", "{}");
    assert_eq!(run(&mut engine, "align.info", "{}")["run"]["stale"], json!(["settings"]));
    let aligned = run(&mut engine, "align.run", "{}");
    assert_eq!((&aligned["asShot"], aligned["master"].as_u64(), &aligned["narrowEnd"]), (&json!(false), Some(ids[4]), &json!("last")));

    // Sorting by scale needs alignment.
    run(&mut engine, "align.set", r#"{ "enabled": false }"#);
    let e = engine.dispatch_json("align.sortByScale", "{}").unwrap_err();
    assert!(e.code() == "unavailable" && e.to_string().contains("alignment is turned off"), "{e}");

    // Frames of different sizes can't be used as shot either: the odd one is named.
    let mut files = synthetic_frames(dir.path(), "same", 160, 120, &breathing(3, 0.0, None, 8));
    files.extend(synthetic_frames(dir.path(), "odd", 100, 80, &breathing(1, 0.0, None, 9)));
    let (mut engine, ids) = project_with(&dir.path().join("sizes"), &files);
    run(&mut engine, "align.set", r#"{ "enabled": false }"#);
    let job = common::job_of(engine.dispatch_json("align.run", "{}").unwrap());
    let e = engine.wait(job).unwrap_err();
    assert_eq!(e.code(), "unavailable", "{e}");
    assert!(e.to_string().contains(&format!("frame {}", ids[3])) && e.to_string().contains("100x80"), "{e}");
    assert!(engine.project().unwrap().alignment.is_none());
}
