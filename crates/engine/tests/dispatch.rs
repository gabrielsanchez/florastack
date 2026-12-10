//! Dispatching commands from JSON: every registered command runs from JSON text, as the CLI's `run --cmd`, the
//! control channel and the MCP server send it, and does what its help says.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use common::{TempDir, config, fixture_project, frame_files, run};
use florastack_engine::{CommandError, Engine, Event, Registry, Value, json};

/// Runs commands and remembers which.
struct Calls<'a> {
    engine: &'a mut Engine,
    names: BTreeSet<String>,
}

impl Calls<'_> {
    fn run(&mut self, name: &str, params: &str) -> Value {
        self.names.insert(name.to_owned());
        run(self.engine, name, params)
    }

    /// Runs a command that must fail here, and its error.
    fn fails(&mut self, name: &str, params: &str) -> CommandError {
        self.names.insert(name.to_owned());
        match self.engine.dispatch_json(name, params) {
            Ok(florastack_engine::Dispatched::Started(job)) => self.engine.wait(job).unwrap_err(),
            Ok(florastack_engine::Dispatched::Done(v)) => panic!("{name} {params}: {v}"),
            Err(e) => e,
        }
    }
}

fn quoted(path: &Path) -> String {
    serde_json::to_string(&path.display().to_string()).unwrap()
}

#[test]
#[allow(clippy::too_many_lines)] // One walk through every command, in the order a user would run them.
fn every_command_dispatches_from_json() {
    let dir = TempDir::new("every");
    let frames_dir = dir.path().join("frames");
    frame_files(dir.path(), 3);
    let fixture = fixture_project(&dir.path().join("fixture"));
    let mut engine = Engine::new(config(dir.path()));
    let mut calls = Calls { engine: &mut engine, names: BTreeSet::new() };

    assert_eq!(calls.run("project.findOrphans", "{}")["orphans"], json!([]));
    let created = calls.run("project.new", &format!(r#"{{ "name": "Wasp", "folder": {} }}"#, quoted(dir.path())));
    assert_eq!(created["name"], "Wasp");
    assert_eq!(calls.run("project.info", "")["frames"], 0, "empty parameters are none");
    calls.run("project.rename", r#"{ "name": "Wasp, side" }"#);
    let added = calls.run("project.addFrames", &format!(r#"{{ "paths": [{}] }}"#, quoted(&frames_dir)));
    let ids: Vec<u64> = added["added"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(ids.len(), 3, "{added}");
    let listed = calls.run("project.frames", "{}");
    assert!(listed["frames"][0]["path"].as_str().unwrap().ends_with("frame-00.tif"), "{listed}");
    assert!(listed["frames"][0]["hash"].as_str().unwrap().starts_with("sha256:"));
    let order = calls.run("project.moveFrames", &format!(r#"{{ "frames": [{}], "to": 0 }}"#, ids[2]));
    assert_eq!(order["order"], json!([ids[2], ids[0], ids[1]]));
    assert_eq!(calls.run("project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": false }}"#, ids[0]))["changed"], 1);
    assert_eq!(calls.run("project.removeFrames", &format!(r#"{{ "frames": [{}] }}"#, ids[1]))["changed"], 1);
    assert_eq!(calls.run("develop.get", "{}")["settings"]["exposure"], 0.0);
    assert_eq!(calls.run("develop.set", r#"{ "exposure": 1.0, "noise_reduction": { "color": 0.25 } }"#)["settings"]["exposure"], 1.0);
    let preset = dir.path().join("mine.toml");
    let saved = calls.run("preset.save", &format!(r#"{{ "path": {}, "name": "Mine", "groups": ["develop"] }}"#, quoted(&preset)));
    assert_eq!(saved["groups"], json!(["develop"]));
    let read = calls.run("preset.read", &format!(r#"{{ "path": {} }}"#, quoted(&preset)));
    assert_eq!(read["name"], "Mine");
    assert_eq!(read["preferences"]["develop"]["exposure"], 1.0);
    calls.run("develop.reset", "{}");
    assert_eq!(calls.run("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset)))["groups"], json!(["develop"]));
    assert_eq!(calls.run("develop.get", "{}")["settings"]["noise_reduction"]["color"], 0.25);
    let history = calls.run("edit.history", "{}");
    assert_eq!(history["undo"][0]["label"], "Apply preset");
    assert_eq!(history["undo"][0]["command"], "preset.apply");
    assert_eq!(calls.run("edit.undo", "{}")["label"], "Apply preset");
    assert_eq!(calls.run("edit.redo", "{}")["label"], "Apply preset");
    let jobs = calls.run("job.list", "{}");
    assert_eq!(jobs["jobs"][0]["command"], "project.addFrames");
    assert_eq!(jobs["jobs"][0]["state"], "done");
    assert_eq!(calls.run("job.cancel", r#"{ "job": 999 }"#)["cancelled"], false);
    // The test engines stack on the CPU (common::config); tests/compute.rs stacks on the GPU.
    let info = calls.run("compute.info", "{}");
    assert_eq!((&info["preference"], &info["device"]), (&json!("cpu"), &json!("cpu")), "{info}");
    assert!(info["reason"].as_str().unwrap().contains("`cpu`"), "{info}");
    let set = calls.run("compute.set", r#"{ "budgetMb": 512, "memoryMb": 768 }"#);
    assert_eq!((&set["preference"], &set["budgetMb"], &set["memory"]["budgetMb"]), (&json!("cpu"), &json!(512), &json!(768)), "{set}");
    // The GPU's self-test, on demand: with the preference `cpu`, it tests `auto`, and the preference stays.
    let tested = calls.run("compute.test", "{}");
    assert_eq!(tested["preference"], "auto", "{tested}");
    assert!(tested["device"] == "gpu" || tested["reason"].is_string(), "{tested}");
    assert_eq!(calls.run("compute.info", "{}")["preference"], "cpu");
    assert_eq!(calls.run("project.checkFrames", "{}")["frames"], json!([]), "every frame's file is the one added");
    assert!(calls.run("cache.removeAbandoned", "{}")["removed"].is_array());
    let caches = calls.run("cache.info", "{}");
    assert!(caches["project"]["bytes"].is_u64() && caches["tiles"]["folder"].is_string(), "{caches}");
    assert_eq!(caches["retouchSources"]["limit"], 4u64 << 30, "{caches}");
    assert_eq!(calls.run("cache.setSourceLimit", r#"{ "bytes": 1073741824 }"#)["limit"], 1u64 << 30);
    assert_eq!(calls.run("cache.info", "{}")["retouchSources"]["limit"], 1u64 << 30);
    // Presets shipped with FloraStack, applied by id.
    let built_in = calls.run("preset.list", "{}");
    assert_eq!(built_in["presets"].as_array().unwrap().len(), 4, "{built_in}");
    assert_eq!(built_in["presets"][0]["id"], "insect-macro");
    let applied = calls.run("preset.apply", r#"{ "builtin": "landscape", "groups": ["output"] }"#);
    assert_eq!(applied["groups"], json!(["output"]), "{applied}");
    calls.run("edit.undo", "{}");
    // Saved in another folder, a named project is copied there and stays open in the copy.
    let saved = calls.run("project.saveAs", &format!(r#"{{ "folder": {} }}"#, quoted(&dir.path().join("saved"))));
    assert_eq!(saved["moved"], false, "{saved}");
    calls.run("project.save", "{}");
    calls.run("project.close", "{}");

    // Outputs, on a project that has one.
    calls.run("project.open", &format!(r#"{{ "path": {} }}"#, quoted(&fixture.path)));
    let outputs = calls.run("output.list", "{}");
    assert_eq!(outputs["outputs"][0]["name"], "Pyramid");
    assert_eq!(outputs["outputs"][0]["layers"][0]["name"], "Bristles");
    let output = fixture.output.get();
    calls.run("output.rename", &format!(r#"{{ "output": {output}, "name": "Pyramid, final" }}"#));
    let file = dir.path().join("out.tif");
    let spec = r#"{ "format": { "format": "tiff", "compression": "lzw" }, "depth": "u16" }"#;
    let written = calls.run("output.save", &format!(r#"{{ "output": {output}, "path": {}, "spec": {spec} }}"#, quoted(&file)));
    assert_eq!(written["bytes"].as_u64().unwrap(), std::fs::metadata(&file).unwrap().len());
    calls.run("output.remove", &format!(r#"{{ "output": {output} }}"#));
    calls.run("project.close", r#"{ "discardChanges": true }"#);

    // A temporary project, old enough at once with `days: 0`, goes to the trash.
    let temporary = calls.run("project.new", "{}");
    assert_eq!(temporary["temporary"], true);
    calls.run("project.close", "{}");
    let orphans = calls.run("project.findOrphans", r#"{ "days": 0 }"#);
    let path = orphans["orphans"][0]["path"].as_str().unwrap().to_owned();
    let trashed = calls.run("project.trashOrphans", &format!(r#"{{ "paths": [{}], "days": 0 }}"#, serde_json::to_string(&path).unwrap()));
    assert_eq!(trashed["trashed"], json!([path]));
    assert!(dir.path().join("trash").join(Path::new(&path).file_name().unwrap()).is_dir(), "in the trash, not deleted");
    // Beyond a disk budget, whatever their age: the most recently used stays, the older one goes.
    for _ in 0..2 {
        calls.run("project.new", "{}");
        calls.run("project.close", "{}");
    }
    let projects = calls.run("project.findOrphans", r#"{ "days": 0 }"#)["orphans"].as_array().unwrap().clone();
    assert_eq!(projects.len(), 2);
    assert_eq!(calls.run("project.findOrphans", r#"{ "budgetMb": 1 }"#)["orphans"], json!([]), "two empty projects fit in 1 MiB");
    let beyond = calls.run("project.findOrphans", r#"{ "budgetMb": 0 }"#);
    assert_eq!(beyond["orphans"].as_array().unwrap().len(), 1, "{beyond}");
    let least_recent = beyond["orphans"][0]["path"].as_str().unwrap().to_owned();
    let listed = serde_json::to_string(&projects.iter().map(|o| o["path"].clone()).collect::<Vec<_>>()).unwrap();
    let trashed = calls.run("project.trashOrphans", &format!(r#"{{ "paths": {listed}, "budgetMb": 0 }}"#));
    assert_eq!(trashed["trashed"], json!([least_recent]), "{trashed}");
    assert!(trashed["failed"][0]["reason"].as_str().unwrap().ends_with("it was used recently and fits within the disk budget"), "{trashed}");
    calls.run("project.trashOrphans", &format!(r#"{{ "paths": {listed}, "days": 0 }}"#));

    // Alignment, on a stack of frames that can be aligned: six frames, each 2% larger than the one before.
    let stack = common::synthetic_frames(dir.path(), "synthetic", 160, 120, &common::breathing(6, 0.02, None, 2));
    // One stack, found as one: no project needed.
    let found = calls.run("project.findStacks", &format!(r#"{{ "paths": [{}] }}"#, quoted(&dir.path().join("synthetic"))));
    assert_eq!((found["stacks"].as_array().unwrap().len(), found["stacks"][0]["files"].as_array().unwrap().len()), (1, 6), "{found}");
    calls.run("project.new", &format!(r#"{{ "name": "Aligned", "folder": {} }}"#, quoted(dir.path())));
    calls.run("project.addFrames", &format!(r#"{{ "paths": [{}] }}"#, common::path_list(&stack)));
    assert_eq!(calls.run("align.get", "{}")["settings"]["framing"], "narrow");
    assert_eq!(calls.run("align.set", r#"{ "framing": "wide", "rotation": false }"#)["settings"]["framing"], "wide");
    let aligned = calls.run("align.run", "{}");
    assert_eq!((&aligned["narrowEnd"], &aligned["start"]), (&json!("last"), &json!("last")), "{aligned}");
    let info = calls.run("align.info", "{}");
    assert_eq!((&info["aligned"], &info["framing"]), (&json!(true), &json!("wide")));
    assert_eq!(info["run"]["frames"].as_array().unwrap().len(), 6);
    let sorted = calls.run("align.sortByScale", "{}");
    assert_eq!(sorted["frameOrder"].as_array().unwrap().len(), 6, "{sorted}");
    // Another frame made the master: the stored alignment is rebased onto it.
    let master = sorted["master"].as_u64().unwrap();
    let other = sorted["order"].as_array().unwrap().iter().filter_map(serde_json::Value::as_u64).find(|&f| f != master).unwrap();
    let set = calls.run("align.setMaster", &format!(r#"{{ "frame": {other} }}"#));
    assert_eq!((set["master"].as_u64(), &set["reordered"]), (Some(other), &json!(true)), "{set}");
    assert_eq!(calls.run("align.info", "{}")["run"]["masterChosen"], true);
    // Aligning made the filmstrip's previews, as shot and aligned.
    let filmstrip = calls.run("filmstrip.list", "{}");
    assert_eq!((filmstrip["stale"].as_u64(), filmstrip["frames"].as_array().unwrap().len()), (Some(0), 6), "{filmstrip}");
    assert!(Path::new(filmstrip["frames"][0]["alignedPreview"].as_str().unwrap()).is_file(), "{filmstrip}");
    // A defect mask, detected, written out, read back and removed; a new mask makes the previews out of date.
    assert_eq!(calls.run("defects.info", "{}")["mask"], false);
    let detected = calls.run("defects.detect", "{}");
    assert_eq!((&detected["summary"]["source"], &detected["summary"]["width"]), (&json!("detected"), &json!(160)), "{detected}");
    let mask = dir.path().join("mask.png");
    let exported = calls.run("defects.export", &format!(r#"{{ "path": {} }}"#, quoted(&mask)));
    assert_eq!(exported["bytes"].as_u64().unwrap(), std::fs::metadata(&mask).unwrap().len());
    let imported = calls.run("defects.import", &format!(r#"{{ "path": {} }}"#, quoted(&mask)));
    assert_eq!(imported["summary"]["source"], "imported");
    assert_eq!(calls.run("filmstrip.list", "{}")["stale"], 12);
    let updated = calls.run("filmstrip.update", "{}");
    assert_eq!((&updated["previews"], &updated["alignedPreviews"]), (&json!(6), &json!(6)), "{updated}");
    assert_eq!(calls.run("filmstrip.list", "{}")["stale"], 0);
    // Crops at full size of a region of the canvas, each frame's published as it is made; the next call's replace them.
    let first = calls.run("filmstrip.crop", r#"{ "width": 64, "height": 48 }"#);
    assert_eq!((first["frames"].as_array().unwrap().len(), &first["width"], &first["framing"]), (6, &json!(64), &json!("wide")), "{first}");
    let crops = calls.run("filmstrip.crop", r#"{ "center": [0, 0], "width": 32, "height": 32 }"#);
    assert_eq!((&crops["x"], &crops["y"], &crops["height"]), (&json!(0), &json!(0), &json!(32)), "a corner of the canvas: {crops}");
    for (old, new) in first["frames"].as_array().unwrap().iter().zip(crops["frames"].as_array().unwrap()) {
        assert!(!Path::new(old["path"].as_str().unwrap()).exists() && Path::new(new["path"].as_str().unwrap()).is_file());
    }
    assert_eq!(calls.run("defects.clear", "{}")["cleared"], true);
    // Stacking: the settings, a quarter-size preview, and a weighted average, a pyramid and a depth map, which become
    // outputs.
    assert_eq!(calls.run("stack.get", "{}")["settings"]["average"]["radius"], 3.0);
    assert_eq!(calls.run("stack.set", r#"{ "average": { "smoothing": 2.0 } }"#)["settings"]["average"]["smoothing"], 2.0);
    assert!(calls.run("stack.preview", "{}").get("path").is_none(), "kept in memory");
    let preview = calls.run("stack.preview", r#"{ "keepFile": true }"#);
    assert!(Path::new(preview["path"].as_str().unwrap()).is_file(), "{preview}");
    // The depth map's threshold, shown: the first call measures the frames' focus, the next reuses it, and a higher
    // percentile leaves more of the picture below the threshold; each picture replaces the one before.
    let first = calls.run("stack.threshold", r#"{ "threshold": "percentile", "percentile": 20 }"#);
    let second = calls.run("stack.threshold", r#"{ "threshold": "percentile", "percentile": 60 }"#);
    assert_eq!((&first["measured"], &second["measured"]), (&json!(true), &json!(false)), "{first} {second}");
    assert!(second["below"].as_f64().unwrap() > first["below"].as_f64().unwrap() + 0.2, "{first} {second}");
    assert!(Path::new(second["path"].as_str().unwrap()).is_file() && !Path::new(first["path"].as_str().unwrap()).exists());
    let stacked = calls.run("stack.average", r#"{ "name": "Average" }"#);
    assert_eq!((stacked["frames"].as_array().unwrap().len(), &stacked["framing"]), (6, &json!("wide")), "{stacked}");
    assert_eq!(calls.run("output.list", "{}")["outputs"][0]["method"], "average");
    let pyramid = calls.run("stack.pyramid", r#"{ "grit": 0.25 }"#);
    assert_eq!((pyramid["frames"].as_array().unwrap().len(), &pyramid["settings"]["grit"]), (6, &json!(0.25)), "{pyramid}");
    assert_eq!(calls.run("output.list", "{}")["outputs"][1]["method"], "pyramid");
    let depth = calls.run("stack.depthMap", r#"{ "threshold": "percentile", "percentile": 40 }"#);
    assert_eq!((depth["frames"].as_array().unwrap().len(), &depth["settings"]["percentile"]), (6, &json!(40.0)), "{depth}");
    // The blend width where the depth was filled, which the contribution maps take again.
    assert_eq!(calls.run("output.list", "{}")["outputs"][2]["maps"], json!(["confidence", "depth", "depth-blend", "depth-frames"]));
    let preview = calls.run("parallax.preview", &json!({"output":depth["output"],"settings":{"confidence":0.0,"maxSide":64}}).to_string());
    assert!(Path::new(preview["path"].as_str().unwrap()).is_file());
    for (command, extra) in [
        ("parallax.mesh", json!({"format":"obj"})),
        ("parallax.stereo", json!({"mode":"parallel"})),
        ("parallax.animate", json!({"frames":4,"fps":8})),
    ] {
        let mut params = json!({"output":depth["output"],"folder":dir.path().join("parallax"),"settings":{"confidence":0.0,"maxSide":64}});
        params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let exported = calls.run(command, &params.to_string());
        assert!(exported["files"].as_array().unwrap().iter().all(|v| Path::new(v.as_str().unwrap()).is_file()));
    }
    // Exporting the depth map's output: its settings, an estimate of what it writes, then the files, with the maps
    // and the aligned frames alongside.
    assert_eq!(calls.run("export.get", "{}")["settings"]["format"], "tiff");
    let set = calls.run(
        "export.set",
        r#"{ "depth": "u8", "tiff_compression": "none", "template": "{name} {method}", "depth_map": true, "confidence_map": true, "aligned_frames": true }"#,
    );
    assert_eq!((&set["settings"]["depth"], &set["settings"]["metadata"]), (&json!("u8"), &json!(true)), "{set}");
    let estimate = calls.run("export.estimate", &format!(r#"{{ "output": {} }}"#, depth["output"]));
    let measured = calls.run("export.measure", &format!(r#"{{ "output": {} }}"#, depth["output"]));
    assert!(measured["ratio"].as_f64().is_some_and(|r| r > 0.0), "{measured}");
    assert_eq!((&estimate["files"], &estimate["name"]), (&json!(10), &json!("Depth map depth-map.tif")), "{estimate}");
    let exported = calls.run("export.run", &format!(r#"{{ "output": {}, "folder": {} }}"#, depth["output"], quoted(&dir.path().join("exported"))));
    let files = exported["files"].as_array().unwrap();
    assert_eq!(files.len(), 10, "{exported}");
    let sidecar = files.iter().find(|f| f["what"] == "sidecar").unwrap()["path"].clone();
    calls.run("calibration.set", r#"{"profiles":[{"name":"10x","pixelsPerMicrometer":2.5}]}"#);
    assert_eq!(calls.run("calibration.get", "{}")["profiles"][0]["name"], "10x");
    calls.run("annotation.set", &json!({"output":depth["output"],"layers":[{"name":"Label","visible":false,"white":true,"textSize":8,"annotation":{"kind":"text","text":"A","position":[0,0]}}]}).to_string());
    assert_eq!(calls.run("annotation.get", &json!({"output":depth["output"]}).to_string())["layers"][0]["name"], "Label");
    calls.run("export.reproduce", &json!({"sidecar":sidecar,"folder":dir.path().join("reproduced")}).to_string());
    let written: u64 = files.iter().map(|f| f["bytes"].as_u64().unwrap()).sum();
    let estimated = estimate["bytes"].as_u64().unwrap();
    assert!(written.abs_diff(estimated) * 5 < written, "estimated {estimated} bytes, wrote {written}");
    assert_eq!(calls.run("export.reset", "{}")["settings"]["depth"], "u16");
    // Retouching: the depth map tells its sharpest frames; the pyramid maps them, takes a frame and the depth map as
    // sources, and gets a stroke drawn live and committed; closing caches the result, which opening again reads.
    let (target, other, frame) = (pyramid["output"].clone(), depth["output"].clone(), depth["frames"][0].clone());
    let opened = calls.run("retouch.open", &format!(r#"{{ "output": {other} }}"#));
    assert_eq!((&opened["rendered"], &opened["sharpest"]), (&json!("none"), &json!(true)), "{opened}");
    assert!(calls.run("retouch.sharpest", r#"{ "x": 40, "y": 30 }"#)["frame"].is_u64());
    assert_eq!(calls.run("retouch.open", &format!(r#"{{ "output": {target} }}"#))["sharpest"], false);
    assert_eq!(calls.run("retouch.mapFocus", "{}")["frames"], 6);
    assert!(calls.run("retouch.sharpest", r#"{ "x": 40, "y": 30 }"#)["frame"].is_u64());
    assert_eq!(calls.run("retouch.setSource", &format!(r#"{{ "frame": {frame} }}"#))["loaded"], "decoded");
    assert_eq!(calls.run("retouch.setSource", &format!(r#"{{ "output": {other} }}"#))["loaded"], "cache");
    let stroke = format!(
        r#"{{ "brush": "details", "source": {{ "output": {other} }}, "size": 12, "hardness": 0.5, "opacity": 1, "samples": [[20, 20, 1], [60, 40, 1]] }}"#
    );
    assert!(calls.run("retouch.paint", &format!(r#"{{ "begin": true, "stroke": {stroke} }}"#))["region"].is_array());
    assert_eq!(calls.run("retouch.stroke", &format!(r#"{{ "stroke": {stroke} }}"#))["strokes"], 1);
    assert_eq!(calls.run("retouch.cancelPaint", "{}")["cancelled"], false);
    // Every source the strokes need is in memory: nothing to load.
    assert_eq!(calls.run("retouch.repaint", "{}")["loaded"], json!([]));
    let layer = calls.run("retouch.addLayer", &format!(r#"{{ "output": {target}, "name": "Bristles" }}"#))["layer"].clone();
    calls.run("retouch.setLayerVisible", &format!(r#"{{ "output": {target}, "layer": {layer}, "visible": false }}"#));
    calls.run("retouch.removeLayer", &format!(r#"{{ "output": {target}, "layer": {layer} }}"#));
    assert_eq!(calls.run("retouch.close", "{}")["closed"], true);
    assert_eq!(calls.run("retouch.open", &format!(r#"{{ "output": {target} }}"#))["rendered"], "cached", "no recomputation");
    calls.run("retouch.close", "{}");
    // Adjusting: the whole image's settings and masks, each one undo step, previewed in the adjust session.
    let set = calls.run("adjust.set", &format!(r#"{{ "output": {target}, "adjustments": {{ "global": {{ "exposure": 0.3, "clarity": 20 }} }} }}"#));
    assert_eq!((&set["neutral"], &set["adjustments"]["global"]["exposure"]), (&json!(false), &json!(0.3)), "{set}");
    let added = calls.run(
        "adjust.addMask",
        &format!(
            r#"{{ "output": {target}, "mask": {{ "name": "Top", "components": [ {{ "shape": {{ "kind": "linear", "start": [0, 0], "end": [0, 0.5] }} }} ], "adjust": {{ "exposure": -0.5 }} }} }}"#
        ),
    );
    let mask = added["mask"].clone();
    let second = calls.run(
        "adjust.addMask",
        &format!(
            r#"{{ "output": {target}, "mask": {{ "components": [ {{ "shape": {{ "kind": "whole" }} }} ], "adjust": {{ "saturation": -20 }} }} }}"#
        ),
    );
    assert_ne!(second["mask"], mask);
    calls.run(
        "adjust.setMask",
        &format!(
            r#"{{ "output": {target}, "mask": {{ "id": {mask}, "name": "Top", "components": [ {{ "shape": {{ "kind": "radial", "center": [0.5, 0.5], "radius_x": 0.2, "radius_y": 0.2, "angle": 0, "feather": 50 }} }} ], "adjust": {{ "exposure": 0.5 }} }} }}"#
        ),
    );
    let moved = calls.run("adjust.moveMask", &format!(r#"{{ "output": {target}, "mask": {}, "index": 0 }}"#, second["mask"]));
    assert_eq!(moved["adjustments"]["masks"][0]["id"], second["mask"], "{moved}");
    calls.run("adjust.removeMask", &format!(r#"{{ "output": {target}, "mask": {} }}"#, second["mask"]));
    let stroked = calls.run(
        "adjust.stroke",
        &format!(r#"{{ "output": {target}, "mask": {mask}, "stroke": {{ "points": [[0.2, 0.3], [0.4, 0.35]], "size": 0.05 }} }}"#),
    );
    assert_eq!((&stroked["component"], &stroked["strokes"]), (&json!(1), &json!(1)), "a brush component added after the radial one: {stroked}");
    assert_eq!(calls.run("adjust.get", &format!(r#"{{ "output": {target} }}"#))["adjustments"]["masks"].as_array().unwrap().len(), 1);
    // Turned a quarter, mirrored and cropped: the sizes its files have now.
    let turned = calls.run("adjust.rotate", &format!(r#"{{ "output": {target}, "quarterTurns": 1 }}"#));
    assert_eq!((&turned["adjustments"]["geometry"]["turns"], &turned["neutral"]), (&json!(1), &json!(false)), "{turned}");
    let mirrored = calls.run("adjust.mirror", &format!(r#"{{ "output": {target}, "direction": "horizontal" }}"#));
    assert_eq!((&mirrored["width"], &mirrored["height"]), (&turned["width"], &turned["height"]), "{mirrored}");
    let square = calls.run("adjust.crop", &format!(r#"{{ "output": {target}, "aspect": [1, 1] }}"#));
    assert_eq!(square["width"], square["height"], "{square}");
    let opened = calls.run("adjust.open", &format!(r#"{{ "output": {target} }}"#));
    assert!(opened["width"].as_u64().unwrap() > 0, "{opened}");
    assert_eq!(calls.run("adjust.mapDepth", "{}")["measured"], true);
    let previewed = calls.run("adjust.preview", r#"{ "width": 64, "height": 64, "draft": true }"#);
    assert!(previewed["width"].as_u64().unwrap() <= 64, "{previewed}");
    assert!(calls.engine.adjust().unwrap().preview().is_some());
    assert!(calls.run("adjust.sampleColor", r#"{ "x": 0.5, "y": 0.5 }"#)["color"].is_array());
    // AI selections: the model isn't installed here, so they say what they need.
    let model = calls.run("adjust.model", "{}");
    assert_eq!((&model["installed"], &model["bytes"]), (&json!(false), &json!(3_439_938_512u64)), "{model}");
    let e = calls.fails("adjust.setModel", &format!(r#"{{ "folder": {} }}"#, quoted(dir.path())));
    assert!(e.to_string().contains("SAM 3"), "{e}");
    for (name, params) in [
        ("adjust.select", format!(r#"{{ "mask": {mask}, "clicks": [ {{ "at": [0.5, 0.5] }} ] }}"#)),
        ("adjust.describe", format!(r#"{{ "mask": {mask}, "text": "insect" }}"#)),
    ] {
        let e = calls.fails(name, &params);
        assert_eq!(e.code(), "unavailable", "{name}: {e}");
        assert!(e.to_string().contains("huggingface.co/facebook/sam3"), "{name}: {e}");
    }
    assert_eq!(calls.run("adjust.close", "{}")["closed"], true);
    assert_eq!(calls.run("output.render", &format!(r#"{{ "output": {target} }}"#))["how"], "rendered");
    assert_eq!(calls.run("adjust.reset", &format!(r#"{{ "output": {target} }}"#))["neutral"], true);
    // In slabs: three slabs of three frames, sharing one, stacked by pyramid, then by weighted average; each slab is
    // an output of its own, and the final output is made from them.
    let slabbed = calls.run("stack.slabbed", r#"{ "slabSize": 3, "overlap": 1, "final": { "method": "average" } }"#);
    assert_eq!((slabbed["slabs"].as_array().unwrap().len(), &slabbed["finalSettings"]["power"]), (3, &json!(3.0)), "{slabbed}");
    let outputs = calls.run("output.list", "{}");
    let last = outputs["outputs"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((&last["method"], last["outputs"].as_array().unwrap().len()), (&json!("average"), 3), "{last}");
    assert_eq!(outputs["outputs"][3]["method"], "pyramid");
    // The wavelet method, on the CPU only, with a setting of its own.
    let wavelet = calls.run("stack.wavelet", r#"{ "window": 5 }"#);
    assert_eq!((wavelet["frames"].as_array().unwrap().len(), &wavelet["settings"]["window"]), (6, &json!(5)), "{wavelet}");
    let outputs = calls.run("output.list", "{}");
    assert_eq!(outputs["outputs"].as_array().unwrap().last().unwrap()["method"], "wavelet");
    assert_eq!(calls.run("stack.reset", "{}")["settings"]["average"]["smoothing"], 8.0);
    assert_eq!(calls.run("align.reset", "{}")["settings"]["framing"], "narrow");
    calls.run("project.close", r#"{ "discardChanges": true }"#);

    // A cache folder: temporary projects and spilled tiles go there from now on.
    let cache = calls.run("cache.setFolder", &format!(r#"{{ "folder": {} }}"#, quoted(&dir.path().join("cache"))));
    assert!(cache["temporaryProjects"]["folder"].as_str().unwrap().ends_with("projects"), "{cache}");
    assert!(dir.path().join("cache").join("tiles").is_dir());

    // Batch and watch also dispatch from JSON; each owns its project, independently of this session.
    let preset = dir.path().join("batch.toml");
    std::fs::write(&preset, "[stack.depth_map]\nthreshold = 'level'\nlevel = 0.001\n").unwrap();
    for (command, folder, extra) in [("batch.run", "batch-out", ""), ("watch.run", "watch-out", ",\"idleSeconds\":0.1,\"settleMs\":50,\"pollMs\":10")]
    {
        let result = calls.run(
            command,
            &format!(
                r#"{{"input":{},"output":{},"preset":{}{extra}}}"#,
                quoted(&dir.path().join("synthetic")),
                quoted(&dir.path().join(folder)),
                quoted(&preset)
            ),
        );
        assert_eq!(result["failed"], 0, "{result}");
    }
    common::capture::install(calls.engine, stack, None);
    assert!(calls.run("capture.calculate", r#"{"magnification":1,"aperture":4,"pixelPitch":4}"#)["stepMicrometers"].as_f64().unwrap() > 0.0);
    assert!(calls.run("capture.info", "{}")["camera"].is_object());
    calls.run("capture.camera", r#"{"action":"markNear"}"#);
    calls.run("capture.rail", r#"{"action":"move","micrometers":50}"#);
    let capture_input = dir.path().join("managed-input");
    std::fs::create_dir(&capture_input).unwrap();
    let result = calls.run("capture.run", &json!({"watch":{"input":capture_input,"output":dir.path().join("managed-output"),"preset":"builtin:insect-macro","settleMs":50,"pollMs":10},"frames":3,"mode":"rail","trigger":"camera","stepMicrometers":50,"settleMs":0}).to_string());
    assert_eq!(result["stacks"][0]["frames"], 3);
    let all: BTreeSet<String> = Registry::standard().names().into_iter().map(str::to_owned).collect();
    let missed: Vec<&String> = all.difference(&calls.names).collect();
    assert!(missed.is_empty(), "commands this test never dispatched: {missed:?}");
}

#[test]
fn adding_frames_reports_what_it_skips() {
    let dir = TempDir::new("skips");
    let files = frame_files(dir.path(), 2);
    let bogus = dir.path().join("frames").join("notes.tif");
    std::fs::write(&bogus, b"not an image").unwrap();
    std::fs::write(dir.path().join("frames").join("readme.txt"), b"ignored: not a frame file name").unwrap();
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Skips", "folder": {} }}"#, quoted(dir.path())));
    let first = run(&mut engine, "project.addFrames", &format!(r#"{{ "paths": [{}] }}"#, quoted(&files[0])));
    assert_eq!(first["added"].as_array().unwrap().len(), 1);
    let copy = dir.path().join("copy.tif");
    std::fs::copy(&files[0], &copy).unwrap();
    let paths = [&dir.path().join("frames"), &files[1], &copy, &dir.path().join("missing.tif")];
    let list = paths.iter().map(|p| quoted(p)).collect::<Vec<_>>().join(", ");
    let result = run(&mut engine, "project.addFrames", &format!(r#"{{ "paths": [{list}] }}"#));
    assert_eq!(result["added"].as_array().unwrap().len(), 1, "{result}");
    let skipped: Vec<(String, String)> = result["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["path"].as_str().unwrap().to_owned(), s["reason"].as_str().unwrap().to_owned()))
        .collect();
    let reason = |name: &str| skipped.iter().find(|(p, _)| p.ends_with(name)).map_or_else(|| panic!("{name}: {skipped:?}"), |(_, r)| r.as_str());
    assert!(reason("frame-00.tif").contains("in the project already"), "{skipped:?}");
    assert!(reason("notes.tif").contains("format"), "{skipped:?}");
    assert!(reason("frame-01.tif").contains("listed twice"), "{skipped:?}");
    assert!(reason("copy.tif").contains("in the project already"), "the same contents: {skipped:?}");
    assert!(reason("missing.tif").contains("cannot read"), "{skipped:?}");
    assert!(!skipped.iter().any(|(p, _)| p.ends_with("readme.txt")), "a folder adds frame files only");
    assert_eq!(engine.project().unwrap().frames.len(), 2);
}

#[test]
fn outputs_are_saved_with_metadata_and_never_overwritten_by_surprise() {
    let dir = TempDir::new("save");
    let fixture = fixture_project(dir.path());
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.open", &format!(r#"{{ "path": {} }}"#, quoted(&fixture.path)));
    let output = fixture.output.get();
    let file = dir.path().join("bee.jpg");
    let params = |extra: &str| {
        format!(
            r#"{{ "output": {output}, "path": {}, "spec": {{ "format": {{ "format": "jpeg", "quality": 90, "subsampling": "s444" }}, "depth": "u8" }}{extra} }}"#,
            quoted(&file)
        )
    };
    run(&mut engine, "output.save", &params(""));
    let decoded = florastack_codecs::read_file(&file, &florastack_codecs::ReadOptions::default()).unwrap();
    assert_eq!((decoded.image.width(), decoded.image.height()), (12, 8));
    let metadata = florastack_codecs::read_metadata(&std::fs::read(&file).unwrap());
    assert!(metadata.summary().software.as_deref().unwrap().starts_with("FloraStack"), "{:?}", metadata.summary());
    let e = engine.dispatch_json("output.save", &params("")).unwrap_err();
    assert!(e.to_string().contains("overwrite"), "{e}");
    run(&mut engine, "output.save", &params(r#", "overwrite": true"#));
    let e = engine.dispatch_json("output.save", &params(r#", "metadataFrom": 99"#)).unwrap_err();
    assert!(matches!(e, CommandError::NotFound { .. }), "{e}");
    let png16 = format!(
        r#"{{ "output": {output}, "path": {}, "spec": {{ "format": {{ "format": "jpeg", "quality": 90, "subsampling": "s444" }}, "depth": "u16" }} }}"#,
        quoted(&dir.path().join("x.jpg"))
    );
    assert_eq!(engine.dispatch_json("output.save", &png16).unwrap_err().code(), "params", "JPEG has no 16-bit");
    let files: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(!files.iter().any(|f| Path::new(f).extension().is_some_and(|e| e == "part")), "no temporary file is left: {files:?}");
}

#[test]
fn develop_settings_merge_and_are_checked() {
    let dir = TempDir::new("develop");
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Develop", "folder": {} }}"#, quoted(dir.path())));
    run(&mut engine, "develop.set", r#"{ "noise_reduction": { "luminance": 0.1, "color": 0.2 }, "white_balance": "auto" }"#);
    let s = run(&mut engine, "develop.set", r#"{ "noise_reduction": { "color": 0.5 }, "exposure": -1 }"#)["settings"].clone();
    assert_eq!(s["noise_reduction"], json!({ "luminance": f64::from(0.1_f32), "color": 0.5 }), "nested tables merge");
    assert_eq!(s["white_balance"], "auto", "other keys stay");
    let steps = run(&mut engine, "edit.history", "{}")["undo"].as_array().unwrap().len();
    run(&mut engine, "develop.set", r#"{ "exposure": -1 }"#);
    assert_eq!(run(&mut engine, "edit.history", "{}")["undo"].as_array().unwrap().len(), steps, "no change, no step");
    for (bad, field) in [
        (r#"{ "exposure": 11 }"#, "exposure"),
        (r#"{ "exposure": 1e300 }"#, "exposure"),
        (r#"{ "white_balance": { "custom": { "temperature": 100, "tint": 0 } } }"#, "temperature"),
        (r#"{ "noise_reduction": { "color": 2 } }"#, "noise_reduction.color"),
    ] {
        let e = engine.dispatch_json("develop.set", bad).unwrap_err();
        assert_eq!(e.code(), "params", "{bad}: {e}");
        assert!(e.info().message.contains(field), "{bad}: {}", e.info().message);
    }
    for bad in [r#"{ "expsure": 1 }"#, r#"{ "white_balance": { "custom": { "temperature": 5000, "tint": 0, "tnt": 1 } } }"#, r#"{ "exposure": "1" }"#]
    {
        let e = engine.dispatch_json("develop.set", bad).unwrap_err();
        assert!(matches!(e, CommandError::Params { .. }), "{bad}: {e}");
    }
    assert_eq!(run(&mut engine, "develop.get", "{}")["settings"]["exposure"], -1.0, "refused changes changed nothing");
    assert_eq!(run(&mut engine, "develop.reset", "{}")["settings"]["exposure"], 0.0);
}

#[test]
fn presets_are_checked_group_by_group() {
    let dir = TempDir::new("presets");
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Presets", "folder": {} }}"#, quoted(dir.path())));
    let preset = dir.path().join("rail.toml");
    std::fs::write(&preset, "[preset]\nname = \"Rail\"\n\n[develop]\nexposure = 0.5\n\n[output]\nformat = \"jpeg\"\ndepth = \"u16\"\n").unwrap();
    let e = engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).unwrap_err();
    assert_eq!(e.code(), "params");
    assert!(e.info().message.contains("output"), "a 16-bit JPEG: {}", e.info().message);
    assert!(engine.project().unwrap().preferences.is_empty(), "nothing applied");
    let applied = run(&mut engine, "preset.apply", &format!(r#"{{ "path": {}, "groups": ["develop"] }}"#, quoted(&preset)));
    assert_eq!(applied, json!({ "name": "Rail", "groups": ["develop"] }));
    // The output group is checked with the export's settings.
    std::fs::write(&preset, "[output]\nformat = \"png\"\ndepth = \"u16\"\ntemplate = \"{project}\"\n").unwrap();
    assert_eq!(run(&mut engine, "preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset)))["groups"], json!(["output"]));
    assert_eq!(run(&mut engine, "export.get", "{}")["settings"]["format"], "png");
    std::fs::write(&preset, "[output]\ntemplate = \"{nmae}\"\n").unwrap();
    assert_eq!(
        engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).unwrap_err().code(),
        "params",
        "an unknown token"
    );
    std::fs::write(&preset, "[output]\nfromat = \"png\"\n").unwrap();
    assert!(engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).is_err(), "a misspelled key");
    // The align group is checked with florastack-align's settings.
    std::fs::write(&preset, "[align]\nrotation = false\nmax_shift = 2.5\n").unwrap();
    assert_eq!(run(&mut engine, "preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))), json!({ "name": null, "groups": ["align"] }));
    assert_eq!(engine.project().unwrap().preferences.group(florastack_engine::model::Group::Align).get("rotation"), Some(&json!(false)));
    std::fs::write(&preset, "[align]\nmax_shift = 500.0\n").unwrap();
    assert_eq!(engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).unwrap_err().code(), "params");
    std::fs::write(&preset, "[align]\nrotaton = false\n").unwrap();
    assert!(engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).is_err(), "a misspelled key");
    std::fs::write(&preset, "[develop]\nexposure = 50.0\n").unwrap();
    assert_eq!(engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).unwrap_err().code(), "params");
    std::fs::write(&preset, "[develop]\nexposre = 1.0\n").unwrap();
    assert!(engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).is_err(), "a misspelled key");
    // And the stack group with florastack-stack's.
    std::fs::write(&preset, "[stack.average]\nradius = 3.0\n").unwrap();
    assert_eq!(run(&mut engine, "preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset)))["groups"], json!(["stack"]));
    std::fs::write(&preset, "[stack]\nradius = 3.0\n").unwrap();
    assert!(engine.dispatch_json("preset.apply", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).is_err(), "a key of no method");
    let e = engine.dispatch_json("preset.save", &format!(r#"{{ "path": {} }}"#, quoted(&preset))).unwrap_err();
    assert_eq!(e.code(), "unavailable", "{e}: the file exists");
}

#[test]
fn commands_say_what_they_need() {
    let dir = TempDir::new("needs");
    let mut engine = Engine::new(config(dir.path()));
    for name in ["project.info", "project.save", "project.addFrames", "develop.set", "edit.undo", "output.list"] {
        let params = if name == "project.addFrames" { r#"{ "paths": ["a.tif"] }"# } else { "{}" };
        let e = engine.dispatch_json(name, params).unwrap_err();
        assert_eq!(e.code(), "unavailable", "{name}: {e}");
        assert!(e.to_string().contains("no project is open"), "{name}: {e}");
    }
    assert_eq!(run(&mut engine, "project.close", "{}"), json!({ "path": null, "cleaned": 0 }), "closing nothing is fine");
    let fixture = fixture_project(dir.path());
    run(&mut engine, "project.open", &format!(r#"{{ "path": {}, "readOnly": true }}"#, quoted(&fixture.path)));
    let e = engine.dispatch_json("project.rename", r#"{ "name": "x" }"#).unwrap_err();
    assert!(e.to_string().contains("read-only"), "{e}");
    assert_eq!(run(&mut engine, "project.info", "{}")["readOnly"], true);
    let e = engine.dispatch_json("edit.undo", "{}").unwrap_err();
    assert!(e.to_string().contains("read-only"), "{e}");
}

#[test]
fn unsaved_changes_are_never_thrown_away_silently() {
    let dir = TempDir::new("dirty");
    let fixture = fixture_project(dir.path());
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.open", &format!(r#"{{ "path": {} }}"#, quoted(&fixture.path)));
    assert!(!engine.is_dirty());
    run(&mut engine, "project.rename", r#"{ "name": "Changed" }"#);
    assert!(engine.is_dirty());
    for (name, params) in [
        ("project.close", "{}".to_owned()),
        ("project.open", format!(r#"{{ "path": {} }}"#, quoted(&fixture.path))),
        ("project.new", "{}".to_owned()),
    ] {
        let e = engine.dispatch_json(name, &params).unwrap_err();
        assert!(e.to_string().contains("unsaved changes"), "{name}: {e}");
        assert_eq!(engine.project().unwrap().name(), Some("Changed"), "{name} left the project open");
    }
    run(&mut engine, "edit.undo", "{}");
    assert!(!engine.is_dirty(), "undone back to the saved state");
    run(&mut engine, "edit.redo", "{}");
    run(&mut engine, "project.save", "{}");
    assert!(!engine.is_dirty());
    run(&mut engine, "edit.undo", "{}");
    assert!(engine.is_dirty(), "undoing past a save changes the project");
    // Reopening the project that is open closes it first.
    run(&mut engine, "project.open", &format!(r#"{{ "path": {}, "discardChanges": true }}"#, quoted(&fixture.path)));
    assert_eq!(engine.project().unwrap().name(), Some("Changed"), "as saved");
}

#[test]
fn what_commands_do_is_saved() {
    let dir = TempDir::new("saved");
    let fixture = fixture_project(dir.path());
    let mut engine = Engine::new(config(dir.path()));
    run(&mut engine, "project.open", &format!(r#"{{ "path": {} }}"#, quoted(&fixture.path)));
    run(&mut engine, "project.setFramesEnabled", &format!(r#"{{ "frames": [{}], "enabled": false }}"#, fixture.frames[1].get()));
    run(&mut engine, "develop.set", r#"{ "exposure": 0.75 }"#);
    run(&mut engine, "output.rename", &format!(r#"{{ "output": {}, "name": "Final" }}"#, fixture.output.get()));
    run(&mut engine, "project.save", "{}");
    let before = common::state(&engine);
    run(&mut engine, "project.close", "{}");
    run(&mut engine, "project.open", &format!(r#"{{ "path": {} }}"#, quoted(&fixture.path)));
    assert_eq!(common::state(&engine), before);
    assert_eq!(run(&mut engine, "edit.history", "{}")["undo"], json!([]), "the history isn't saved");
}

#[test]
fn events_tell_clients_what_happened() {
    let dir = TempDir::new("events");
    let files = frame_files(dir.path(), 2);
    let mut engine = Engine::new(config(dir.path()));
    let events = engine.subscribe();
    run(&mut engine, "project.new", &format!(r#"{{ "name": "Events", "folder": {} }}"#, quoted(dir.path())));
    let list = files.iter().map(|p| quoted(p)).collect::<Vec<_>>().join(", ");
    run(&mut engine, "project.addFrames", &format!(r#"{{ "paths": [{list}] }}"#));
    run(&mut engine, "develop.set", r#"{ "exposure": 0.5 }"#);
    let got: Vec<Event> = events.try_iter().collect();
    let lines: Vec<String> = got.iter().map(|e| serde_json::to_string(e).unwrap()).collect();
    assert!(matches!(got.first(), Some(Event::Project { .. })), "{lines:#?}");
    let job_states: Vec<String> = got
        .iter()
        .filter_map(|e| if let Event::Job { job } = e { Some(serde_json::to_value(job.state).unwrap().as_str().unwrap().to_owned()) } else { None })
        .collect();
    assert_eq!(job_states.first().map(String::as_str), Some("running"), "{job_states:?}");
    assert_eq!(job_states.last().map(String::as_str), Some("done"), "{job_states:?}");
    let changed: Vec<&Event> = got.iter().filter(|e| matches!(e, Event::Changed { .. })).collect();
    assert!(changed.iter().any(|e| serde_json::to_value(e).unwrap()["aspects"] == json!(["frames"])), "{lines:#?}");
    assert!(changed.iter().any(|e| serde_json::to_value(e).unwrap()["aspects"] == json!(["develop"])), "{lines:#?}");
    let history: Vec<Value> = got.iter().filter(|e| matches!(e, Event::History { .. })).map(|e| serde_json::to_value(e).unwrap()).collect();
    assert_eq!(history.last().unwrap(), &json!({ "event": "history", "undo": "Set develop settings", "dirty": true }));
    for line in &lines {
        let value: Value = serde_json::from_str(line).unwrap();
        assert!(value["event"].is_string(), "every event says what it is: {line}");
    }
    // `filmstrip.update` publishes each frame's preview as it makes it, before the job ends and before the project
    // records the previews.
    run(&mut engine, "filmstrip.update", "{}");
    let got: Vec<Value> = events.try_iter().map(|e| serde_json::to_value(e).unwrap()).collect();
    let partials: Vec<(usize, &Value)> = got.iter().enumerate().filter(|(_, e)| e["event"] == "partial").collect();
    let frames: Vec<u64> = partials.iter().map(|(_, e)| e["item"]["frame"].as_u64().unwrap()).collect();
    assert_eq!(frames.len(), 2, "{got:#?}");
    let done = got.iter().position(|e| e["event"] == "job" && e["job"]["state"] == "done").unwrap();
    for (at, partial) in &partials {
        assert_eq!(partial["command"], "filmstrip.update", "{partial}");
        assert!(Path::new(partial["item"]["preview"].as_str().unwrap()).is_file(), "{partial}");
        assert!(*at < done, "published before the job ended: {got:#?}");
    }
    let listed = run(&mut engine, "filmstrip.list", "{}");
    let previews: Vec<&str> = listed["frames"].as_array().unwrap().iter().map(|f| f["preview"].as_str().unwrap()).collect();
    assert_eq!(previews, partials.iter().map(|(_, e)| e["item"]["preview"].as_str().unwrap()).collect::<Vec<_>>());
}
