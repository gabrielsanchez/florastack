//! Batch/capture acceptance tests through the registry, using synthetic frame files and real slow writes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

use florastack_engine::{DevelopSettings, Dispatched, Engine, Event, ReadOptions, branding, json};

fn preset(root: &Path) -> String {
    let path = root.join("preset.toml");
    std::fs::write(&path, "[stack.depth_map]\nthreshold = 'percentile'\npercentile = 42\n").unwrap();
    path.display().to_string()
}

#[test]
fn three_synthetic_stacks_have_projects_outputs_and_csv() {
    let dir = common::TempDir::new("batch-three");
    let input = dir.path().join("input");
    for (i, name) in ["bee", "flower", "wasp"].iter().enumerate() {
        common::synthetic_frames(&input, name, 80, 64, &common::breathing(3, 0.005, None, i as u64));
    }
    let mut engine = Engine::new(common::config(dir.path()));
    let result = engine
        .run(
            "batch.run",
            json!({"input": input, "output": dir.path().join("out"), "preset": preset(dir.path()), "method": "depth-map",
        "template": "{stack}-{method}-{range}-{date}-{params}.tif"}),
        )
        .unwrap();
    assert_eq!(result["failed"], 0, "{result}");
    assert_eq!(result["stacks"].as_array().unwrap().len(), 3);
    let csv = std::fs::read_to_string(result["summary"].as_str().unwrap()).unwrap();
    assert_eq!(csv.lines().count(), 4);
    assert!(csv.starts_with("stack,frames,method,time,warnings"));
    for entry in result["stacks"].as_array().unwrap() {
        assert_eq!(entry["frames"], 3);
        assert_eq!(entry["method"], "depth-map");
        assert!(entry["time"].as_f64().unwrap() > 0.0);
        let output = Path::new(entry["output"].as_str().unwrap());
        assert!(output.is_file());
        assert!(output.file_name().unwrap().to_str().unwrap().contains("percentile-42"));
        let mut reader = florastack_engine::frames::FrameReader::new(DevelopSettings::default(), ReadOptions::default());
        let image = reader.read(&std::fs::read(output).unwrap(), florastack_engine::Quality::Output).unwrap().image;
        assert!(image.as_raw().iter().all(|v| v.is_finite()));
        engine.run("project.open", json!({"path": entry["project"]})).unwrap();
        assert_eq!(engine.project().unwrap().frames.len(), 3);
        assert_eq!(engine.run("stack.get", json!({})).unwrap()["settings"]["depth_map"]["percentile"], 42.0);
        // Relocating the staged project must preserve references to input frames and cached results.
        engine.run("align.run", json!({})).unwrap();
        engine.run("project.close", json!({"discardChanges": true})).unwrap();
    }
    let before = std::fs::read(result["summary"].as_str().unwrap()).unwrap();
    assert!(engine.run("batch.run", json!({"input": input, "output": dir.path().join("out"), "preset": preset(dir.path())})).is_err());
    assert_eq!(std::fs::read(result["summary"].as_str().unwrap()).unwrap(), before);
}

#[test]
fn flat_folder_auto_splits_and_a_failed_entry_does_not_stop_the_queue() {
    let dir = common::TempDir::new("batch-split");
    let flat = dir.path().join("flat");
    common::synthetic_frames(dir.path(), "flat", 72, 56, &common::breathing(3, 0.0, None, 1));
    // A dimension change is an unambiguous boundary.
    let second = common::synthetic_frames(dir.path(), "second", 80, 64, &common::breathing(3, 0.0, None, 2));
    for (i, path) in second.iter().enumerate() {
        std::fs::copy(path, flat.join(format!("next-{i}.tif"))).unwrap();
    }
    let mut engine = Engine::new(common::config(dir.path()));
    let result = engine
        .run(
            "batch.run",
            json!({"input": flat, "output": dir.path().join("split"), "preset": preset(dir.path()),
        "split": {"minSimilarity": -1, "maxScaleStep": 50, "maxShift": 50}}),
        )
        .unwrap();
    assert_eq!(result["failed"], 0, "{result}");
    assert_eq!(result["stacks"].as_array().unwrap().len(), 2, "{result}");

    let input = dir.path().join("folders");
    common::synthetic_frames(&input, "a,good", 72, 56, &common::breathing(2, 0.0, None, 3));
    std::fs::create_dir(input.join("b-empty")).unwrap();
    common::synthetic_frames(&input, "c-good", 72, 56, &common::breathing(2, 0.0, None, 4));
    let result = engine.run("batch.run", json!({"input": input, "output": dir.path().join("partial"), "preset": preset(dir.path())})).unwrap();
    assert_eq!(result["failed"], 1);
    assert!(result["stacks"][0]["output"].is_string());
    assert!(result["stacks"][1]["error"].as_str().unwrap().contains("no frames"));
    assert!(result["stacks"][2]["output"].is_string());
}

#[test]
fn watch_retries_slow_files_and_publishes_incremental_previews() {
    let dir = common::TempDir::new("watch-slow");
    let source = common::synthetic_frames(dir.path(), "source", 80, 64, &common::breathing(3, 0.005, None, 8));
    let input = dir.path().join("capture");
    std::fs::create_dir(&input).unwrap();
    let bytes: Vec<_> = source.iter().map(|p| std::fs::read(p).unwrap()).collect();
    let first = input.join("frame-0.tif");
    // Leave an incomplete TIFF unchanged longer than settleMs: stability alone must never admit it.
    std::fs::write(&first, bytes[0].get(..16).unwrap()).unwrap();
    let mut engine = Engine::new(common::config(dir.path()));
    let events = engine.subscribe();
    let Dispatched::Started(id) = engine
        .dispatch_json(
            "watch.run",
            &json!({"input": input, "output": dir.path().join("out"), "preset": preset(dir.path()),
        "settleMs": 80, "pollMs": 20, "idleSeconds": 3, "method": "depth-map"})
            .to_string(),
        )
        .unwrap()
    else {
        panic!("expected job")
    };
    let deadline = Instant::now() + Duration::from_millis(250);
    while Instant::now() < deadline {
        engine.poll();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(engine.job(id).unwrap().preview.is_none(), "truncated file must not enter a preview");
    let (preview_tx, preview_rx) = std::sync::mpsc::channel();
    let writer = std::thread::spawn(move || {
        for (i, bytes) in bytes.iter().enumerate() {
            let path = input.join(format!("frame-{i}.tif"));
            let mut file = std::fs::File::create(&path).unwrap();
            for chunk in bytes.chunks(bytes.len().div_ceil(4)) {
                file.write_all(chunk).unwrap();
                file.flush().unwrap();
                std::thread::sleep(Duration::from_millis(45));
            }
            drop(file);
            // Synchronize the next capture with the observed preview, rather than assuming machine speed.
            assert_eq!(preview_rx.recv_timeout(Duration::from_secs(15)).unwrap(), i + 1);
        }
        std::fs::write(input.join("broken.tif"), b"not a complete image").unwrap();
        std::fs::write(input.join("ignored.part"), b"temporary camera file").unwrap();
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut previews = Vec::new();
    let mut acknowledged = 0;
    while !engine.job(id).unwrap().state.is_finished() && Instant::now() < deadline {
        engine.poll();
        for event in events.try_iter() {
            if let Event::Job { job } = event
                && let Some(preview) = job.preview
            {
                previews.push(preview.frames);
                if preview.frames > acknowledged {
                    preview_tx.send(preview.frames).unwrap();
                    acknowledged = preview.frames;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !engine.job(id).unwrap().state.is_finished() {
        engine.cancel(id);
        panic!("watch timed out");
    }
    writer.join().unwrap();
    let result = engine.wait(id).unwrap();
    assert_eq!(result["stacks"][0]["frames"], 3, "{result}");
    assert_eq!(result["failed"], 0, "{result}");
    assert!(previews.contains(&1) && previews.contains(&2) && previews.contains(&3), "{previews:?}");
    assert!(engine.job(id).unwrap().preview.as_ref().is_some_and(|p| Path::new(&p.path).is_file()));
    assert!(result["stacks"][0]["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().contains("broken.tif")));
    engine.run("project.open", json!({"path": result["stacks"][0]["project"]})).unwrap();
    assert_eq!(engine.project().unwrap().frames.len(), 3);
    assert_eq!(engine.run("stack.get", json!({})).unwrap()["settings"]["depth_map"]["percentile"], 42.0);
    engine.run("project.close", json!({})).unwrap();
}

#[test]
fn watch_can_be_cancelled_before_the_first_frame_without_publishing() {
    let dir = common::TempDir::new("watch-cancel");
    let input = dir.path().join("capture");
    let output = dir.path().join("out");
    std::fs::create_dir(&input).unwrap();
    let mut engine = Engine::new(common::config(dir.path()));
    let Dispatched::Started(id) = engine.dispatch("watch.run", json!({"input": input, "output": output, "preset": preset(dir.path())})).unwrap()
    else {
        panic!("expected job")
    };
    std::thread::sleep(Duration::from_millis(100));
    assert!(engine.cancel(id));
    assert!(matches!(engine.wait(id), Err(florastack_engine::CommandError::Cancelled)));
    assert!(!output.join("summary.csv").exists());
    if output.exists() {
        assert!(!std::fs::read_dir(&output).unwrap().flatten().any(|e| e.path().is_dir()));
    }
    assert!(!output.join(format!("capture-capture{}", branding::PROJECT_EXTENSION)).exists());
}

#[test]
fn output_cannot_feed_back_into_the_capture() {
    let dir = common::TempDir::new("watch-recursion");
    let input = dir.path().join("capture");
    std::fs::create_dir(&input).unwrap();
    let mut engine = Engine::new(common::config(dir.path()));
    let error = engine.run("watch.run", json!({"input": input, "output": input.join("out"), "preset": preset(dir.path())})).unwrap_err();
    assert!(error.info().message.contains("outside"));
}

#[test]
fn a_batch_takes_a_built_in_preset_and_exports_as_a_preset_says() {
    let dir = common::TempDir::new("batch-presets");
    let input = dir.path().join("input");
    common::synthetic_frames(&input, "moth", 80, 64, &common::breathing(3, 0.005, None, 4));
    let mut engine = Engine::new(common::config(dir.path()));
    // A built-in preset, by its id: its output settings make a 16-bit ProPhoto TIFF.
    let result = engine.run("batch.run", json!({"input": input, "output": dir.path().join("built-in"), "preset": "builtin:landscape"})).unwrap();
    assert_eq!(result["failed"], 0, "{result}");
    let output = Path::new(result["stacks"][0]["output"].as_str().unwrap());
    let decoded = florastack_codecs::read_file(output, &ReadOptions::default()).unwrap();
    assert_eq!(decoded.info.bits_per_sample, 16);
    assert_eq!(decoded.profile.unwrap().named, Some(florastack_codecs::NamedSpace::ProPhoto));
    engine.run("project.open", json!({"path": result["stacks"][0]["project"]})).unwrap();
    assert_eq!(engine.run("stack.get", json!({})).unwrap()["settings"]["depth_map"]["percentile"], 40.0);
    engine.run("project.close", json!({"discardChanges": true})).unwrap();
    // A file whose output is an 8-bit PNG with the depth map alongside: the template's extension gives way.
    let preset = dir.path().join("png.toml");
    std::fs::write(&preset, "[output]\nformat = 'png'\ndepth = 'u8'\ndepth_map = true\n").unwrap();
    let result = engine
        .run(
            "batch.run",
            json!({"input": input, "output": dir.path().join("png"), "preset": preset, "method": "depth-map", "template": "{stack}-{method}.tif"}),
        )
        .unwrap();
    assert_eq!(result["failed"], 0, "{result}");
    let output = Path::new(result["stacks"][0]["output"].as_str().unwrap());
    assert_eq!(output.file_name().unwrap().to_string_lossy(), "moth-depth-map.png");
    assert_eq!(florastack_codecs::read_file(output, &ReadOptions::default()).unwrap().info.bits_per_sample, 8);
    assert!(output.with_file_name("moth-depth-map-depth.tif").is_file(), "the depth map is published with it");
    assert_eq!(
        engine
            .dispatch_json("batch.run", &json!({"input": input, "output": dir.path().join("x"), "preset": "builtin:nope"}).to_string())
            .unwrap_err()
            .code(),
        "params"
    );
}

/// The parameters of a quick watch of `input` into `output`, with the template `result.tif`.
fn quick_watch(dir: &Path, input: &Path, output: &Path) -> florastack_engine::Value {
    json!({"input": input, "output": output, "preset": preset(dir), "template": "result.tif", "idleSeconds": 0.3, "settleMs": 50, "pollMs": 20})
}

#[test]
fn a_capture_an_error_stopped_keeps_its_frames_and_resumes() {
    let dir = common::TempDir::new("watch-resume");
    let frames = common::synthetic_frames(dir.path(), "capture", 80, 64, &common::breathing(3, 0.005, None, 9));
    let input = dir.path().join("capture");
    let output = dir.path().join("out");
    std::fs::create_dir_all(&output).unwrap();
    // The output's name is taken, which the capture finds only once it has its frames.
    std::fs::write(output.join("result.tif"), b"taken").unwrap();
    let params = quick_watch(dir.path(), &input, &output);
    let mut engine = Engine::new(common::config(dir.path()));
    engine.run("watch.run", params.clone()).unwrap_err();
    let journal = output.join(".queue").join("journal.json");
    assert!(journal.is_file(), "the frames taken stay for a resume");
    // Another setting can't resume it.
    let mut other = params.clone();
    other["method"] = json!("average");
    let e = engine.run("watch.run", other).unwrap_err();
    assert!(e.to_string().contains("other settings"), "{e}");
    assert!(journal.is_file());

    std::fs::remove_file(output.join("result.tif")).unwrap();
    let result = engine.run("watch.run", params.clone()).unwrap();
    assert_eq!((result["resumed"].as_u64(), result["stacks"][0]["frames"].as_u64()), (Some(3), Some(3)), "{result}");
    assert!(output.join("result.tif").is_file() && !output.join(".queue").exists());
    let ledger: florastack_engine::Value = serde_json::from_slice(&std::fs::read(output.join("captures.json")).unwrap()).unwrap();
    assert_eq!(ledger["captures"][0]["frames"].as_array().unwrap().len(), 3, "{ledger}");

    // A frame rewritten since the interruption can't be resumed; restarting takes the capture afresh.
    let output = dir.path().join("again");
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("result.tif"), b"taken").unwrap();
    let params = quick_watch(dir.path(), &input, &output);
    engine.run("watch.run", params.clone()).unwrap_err();
    std::fs::remove_file(output.join("result.tif")).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    // Written again with its own bytes: only its time changes.
    std::fs::write(&frames[0], std::fs::read(&frames[0]).unwrap()).unwrap();
    let e = engine.run("watch.run", params.clone()).unwrap_err();
    assert!(e.to_string().contains("changed since"), "{e}");
    let mut restart = params;
    restart["restart"] = json!(true);
    let result = engine.run("watch.run", restart).unwrap();
    assert_eq!((result["resumed"].as_u64(), result["stacks"][0]["frames"].as_u64()), (Some(0), Some(3)), "{result}");
}

#[test]
fn another_capture_joins_the_earlier_ones_with_append() {
    let dir = common::TempDir::new("watch-append");
    common::synthetic_frames(dir.path(), "capture", 80, 64, &common::breathing(3, 0.005, None, 10));
    let input = dir.path().join("capture");
    let output = dir.path().join("out");
    let mut params = quick_watch(dir.path(), &input, &output);
    params["template"] = json!("{stack}.tif");
    let mut engine = Engine::new(common::config(dir.path()));
    let first = engine.run("watch.run", params.clone()).unwrap();
    assert_eq!(first["stacks"][0]["stack"], "capture-capture", "{first}");

    // The next stack, shot into the same folder.
    let next = common::synthetic_frames(dir.path(), "next", 80, 64, &common::breathing(2, 0.005, None, 11));
    for (i, path) in next.iter().enumerate() {
        std::fs::copy(path, input.join(format!("next-{i}.tif"))).unwrap();
    }
    assert!(engine.run("watch.run", params.clone()).is_err(), "without append, an output with a summary is refused");
    params["append"] = json!(true);
    let second = engine.run("watch.run", params).unwrap();
    assert_eq!(second["stacks"][0]["stack"], "capture-capture-2", "{second}");
    assert_eq!(second["stacks"][0]["frames"], 2, "only the new frames: {second}");
    assert!(output.join("capture-capture-2.tif").is_file() && output.join("capture-capture.tif").is_file());
    let csv = std::fs::read_to_string(output.join("summary.csv")).unwrap();
    assert_eq!(csv.lines().count(), 3, "{csv}");
    let ledger: florastack_engine::Value = serde_json::from_slice(&std::fs::read(output.join("captures.json")).unwrap()).unwrap();
    let frames: Vec<usize> = ledger["captures"].as_array().unwrap().iter().map(|c| c["frames"].as_array().unwrap().len()).collect();
    assert_eq!(frames, [3, 2], "{ledger}");
    assert!(ledger["captures"][1]["frames"].as_array().unwrap().iter().all(|f| f.as_str().unwrap().starts_with("next-")));
}

/// Whether the project at `path` holds an alignment run made as shot: alignment off, every transform the identity.
fn aligned_as_shot(engine: &mut Engine, path: &florastack_engine::Value) -> bool {
    engine.run("project.open", json!({"path": path})).unwrap();
    let info = engine.run("align.info", json!({})).unwrap();
    engine.run("project.close", json!({"discardChanges": true})).unwrap();
    let frames = info["run"]["frames"].as_array().unwrap();
    info["run"]["settings"]["enabled"] == false
        && !frames.is_empty()
        && frames.iter().all(|f| f["transform"] == json!([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]) && f["gain"] == 1.0)
}

#[test]
fn a_preset_with_alignment_off_stacks_batches_and_captures_as_shot() {
    let dir = common::TempDir::new("batch-as-shot");
    let preset = dir.path().join("as-shot.toml");
    std::fs::write(&preset, "[align]\nenabled = false\n").unwrap();
    let input = dir.path().join("input");
    common::synthetic_frames(&input, "bee", 80, 64, &common::breathing(3, 0.0, None, 11));
    let mut engine = Engine::new(common::config(dir.path()));
    let result = engine.run("batch.run", json!({"input": input, "output": dir.path().join("out"), "preset": preset})).unwrap();
    assert_eq!(result["failed"], 0, "{result}");
    assert!(Path::new(result["stacks"][0]["output"].as_str().unwrap()).is_file());
    assert!(aligned_as_shot(&mut engine, &result["stacks"][0]["project"]), "{result}");

    // A capture extends its run as shot, a frame at a time.
    let capture = input.join("bee");
    let output = dir.path().join("captured");
    let mut params = quick_watch(dir.path(), &capture, &output);
    params["preset"] = json!(preset);
    let result = engine.run("watch.run", params).unwrap();
    assert_eq!((result["failed"].as_u64(), result["stacks"][0]["frames"].as_u64()), (Some(0), Some(3)), "{result}");
    assert!(aligned_as_shot(&mut engine, &result["stacks"][0]["project"]), "{result}");
}
