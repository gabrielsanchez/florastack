//! Hostile parameters (AGENTS.md, Never crash): whatever JSON a client sends, every command answers with a result or
//! an error that says what is wrong, never a panic, and the project stays consistent.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::cell::RefCell;

use common::{TempDir, open_fixture};
use florastack_engine::{Dispatched, Engine, Registry, Value, json};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

#[test]
fn parameters_must_be_an_object() {
    let dir = TempDir::new("objects");
    let (mut engine, _) = open_fixture(dir.path(), Registry::standard());
    for name in Registry::standard().names() {
        for bad in [json!([]), json!(1), json!("x"), json!(true)] {
            let e = engine.dispatch(name, bad.clone()).unwrap_err();
            assert_eq!(e.code(), "params", "{name} {bad}: {e}");
        }
    }
}

#[test]
fn unknown_keys_are_refused_by_every_command() {
    let dir = TempDir::new("unknown-keys");
    let (mut engine, _) = open_fixture(dir.path(), Registry::standard());
    for name in Registry::standard().names() {
        let e = engine.dispatch(name, json!({ "bogus": 1 })).unwrap_err();
        assert_eq!(e.code(), "params", "{name}: {e}");
        assert!(e.info().message.contains("bogus"), "{name}: the error names the key: {}", e.info().message);
    }
}

#[test]
#[allow(clippy::too_many_lines)] // One list of hostile parameters, command by command.
fn hostile_values_are_refused_with_what_is_wrong() {
    let dir = TempDir::new("values");
    let (mut engine, fixture) = open_fixture(dir.path(), Registry::standard());
    let frame = fixture.frames[0].get();
    let many: Vec<u64> = (0..100_001).collect();
    let long = "x".repeat(40 * 1024);
    let cases = [
        ("parallax.mesh", json!({"output":1,"folder":"x\u{0}"})),
        ("parallax.mesh", json!({"output":1,"folder":"x","settings":{"meshSide":usize::MAX}})),
        ("parallax.stereo", json!({"output":1,"folder":"x","settings":{"baseline":1e300}})),
        ("parallax.stereo", json!({"output":1,"folder":"x","settings":{"confidence":-1}})),
        ("parallax.preview", json!({"output":1,"settings":{"maxSide":0}})),
        ("parallax.preview", json!({"output":1,"settings":{"smoothing":1000}})),
        ("parallax.animate", json!({"output":1,"folder":"x","frames":65535})),
        ("parallax.animate", json!({"output":1,"folder":"x","fps":0})),
        ("calibration.set", json!({"profiles":[{"name":"10x","pixelsPerMicrometer":0}]})),
        ("calibration.set", json!({"profiles":[{"name":"10x","pixelsPerMicrometer":1},{"name":"10x","pixelsPerMicrometer":2}]})),
        ("export.set", json!({"pixels_per_micrometer":1e300})),
        ("export.set", json!({"z_step_micrometers":0})),
        ("export.set", json!({"z_origin_micrometers":1e300})),
        ("export.reproduce", json!({"sidecar":"x\u{0}","folder":"out"})),
        (
            "annotation.set",
            json!({"output":fixture.output,"layers":[{"name":"A","visible":true,"white":true,"textSize":0,"annotation":{"kind":"text","text":"A","position":[0,0]}}]}),
        ),
        (
            "annotation.set",
            json!({"output":fixture.output,"layers":[{"name":"A","visible":true,"white":true,"textSize":8,"annotation":{"kind":"text","text":"A","position":[1e300,0]}}]}),
        ),
        ("adjust.set", json!({"output":fixture.output,"adjustments":{"global":{"exposure":6}}})),
        ("adjust.set", json!({"output":fixture.output,"adjustments":{"global":{"contrast":1e300}}})),
        ("adjust.set", json!({"output":fixture.output,"adjustments":{"masks":[{"id":1},{"id":1}]}})),
        ("adjust.set", json!({"output":fixture.output,"adjustments":{"geometry":{"turns":4}}})),
        ("adjust.set", json!({"output":fixture.output,"adjustments":{"geometry":{"angle":1e300}}})),
        ("adjust.set", json!({"output":fixture.output,"adjustments":{"geometry":{"crop":[0.9,0.0,0.1,1.0]}}})),
        ("adjust.rotate", json!({"output":fixture.output,"quarterTurns":4})),
        ("adjust.rotate", json!({"output":fixture.output,"quarterTurns":i64::MIN})),
        ("adjust.mirror", json!({"output":fixture.output,"direction":"diagonal"})),
        ("adjust.crop", json!({"output":fixture.output})),
        ("adjust.crop", json!({"output":fixture.output,"angle":90})),
        ("adjust.crop", json!({"output":fixture.output,"rect":[0.8,0.1,0.2,0.9]})),
        ("adjust.crop", json!({"output":fixture.output,"rect":[0.1,0.1,1e300,0.9]})),
        ("adjust.crop", json!({"output":fixture.output,"rect":[0.5,0.5,0.5,0.5]})),
        ("adjust.crop", json!({"output":fixture.output,"rect":[2.0,2.0,3.0,3.0]})),
        ("adjust.crop", json!({"output":fixture.output,"rect":[0.1,0.1,0.9,0.9],"aspect":[1,1]})),
        ("adjust.crop", json!({"output":fixture.output,"aspect":[1,0]})),
        ("adjust.crop", json!({"output":fixture.output,"aspect":[1e300,1]})),
        (
            "adjust.addMask",
            json!({"output":fixture.output,"mask":{"components":[{"shape":{"kind":"radial","center":[0.5,0.5],"radius_x":-1,"radius_y":0.1,"angle":0,"feather":0}}]}}),
        ),
        ("adjust.addMask", json!({"output":fixture.output,"mask":{"name":long.clone(),"components":[]}})),
        (
            "adjust.addMask",
            json!({"output":fixture.output,"mask":{"components":[{"shape":{"kind":"luminance","low":0.9,"high":0.1,"low_feather":0,"high_feather":0}}]}}),
        ),
        (
            "adjust.addMask",
            json!({"output":fixture.output,"mask":{"components":[{"shape":{"kind":"brush","strokes":[{"points":[[0.5,0.5]],"size":0}]}}]}}),
        ),
        ("adjust.setMask", json!({"output":fixture.output,"mask":{"id":1,"adjust":{"amount":-1}}})),
        ("adjust.stroke", json!({"output":fixture.output,"mask":1,"stroke":{"points":[[0.5,0.5]],"size":2}})),
        ("adjust.stroke", json!({"output":fixture.output,"mask":1,"stroke":{"points":[[1e300,0.5]],"size":0.1}})),
        ("adjust.select", json!({"mask":1,"clicks":[]})),
        ("adjust.select", json!({"mask":1,"clicks":[{"at":[0.5,0.5],"include":false}]})),
        ("adjust.select", json!({"mask":1,"clicks":[{"at":[1e300,0.5]}]})),
        ("adjust.describe", json!({"mask":1,"text":""})),
        ("adjust.describe", json!({"mask":1,"text":long.clone()})),
        ("adjust.setModel", json!({"folder":"x\u{0}"})),
        ("adjust.preview", json!({"width":0,"height":10})),
        ("adjust.preview", json!({"width":10,"height":usize::MAX})),
        ("adjust.preview", json!({"width":10,"height":10,"window":{"x":0,"y":0,"width":0,"height":5}})),
        ("adjust.preview", json!({"width":10,"height":10,"window":{"x":usize::MAX,"y":0,"width":5,"height":5}})),
        ("adjust.sampleColor", json!({"x":f64::MAX,"y":0.5})),
        ("capture.calculate", json!({"magnification":0,"aperture":4,"pixelPitch":4})),
        ("capture.calculate", json!({"magnification":1,"aperture":1e300,"pixelPitch":4})),
        ("capture.calculate", json!({"magnification":1,"aperture":4,"pixelPitch":-1})),
        ("capture.camera", json!({"action":"focus","pulses":i32::MIN})),
        ("capture.camera", json!({"action":"focus","pulses":0})),
        ("capture.camera", json!({"action":"markNear","pulses":1})),
        ("capture.rail", json!({"action":"connect"})),
        ("capture.rail", json!({"action":"move","micrometers":1e300})),
        ("capture.run", json!({"watch":{"input":"x","output":"y","preset":"p"},"frames":0,"mode":"rail","trigger":"camera","stepMicrometers":1})),
        ("capture.run", json!({"watch":{"input":"x","output":"y","preset":"p"},"frames":2,"mode":"lens","trigger":"external"})),
        ("job.cancel", json!({ "job": -1 })),
        ("compute.set", json!({ "device": "fastest" })),
        ("compute.set", json!({ "device": 1 })),
        ("compute.set", json!({ "budgetMb": 1 })),
        ("compute.set", json!({ "budgetMb": -5 })),
        ("compute.set", json!({ "budgetMb": 1e30 })),
        ("compute.set", json!({ "memoryMb": 1 })),
        ("compute.set", json!({ "memoryMb": 1u64 << 40 })),
        ("compute.set", json!({ "tileFolder": "a\u{0}b" })),
        ("compute.test", json!({ "device": "fastest" })),
        ("cache.setFolder", json!({ "folder": "" })),
        ("cache.setSourceLimit", json!({ "bytes": -1 })),
        ("cache.setSourceLimit", json!({ "bytes": u64::MAX })),
        ("cache.setSourceLimit", json!({ "bytes": 1.5 })),
        ("cache.setFolder", json!({ "folder": "a\u{0}b" })),
        ("export.set", json!({ "format": "gif" })),
        ("export.set", json!({ "depth": "u12" })),
        ("export.set", json!({ "format": "jpeg", "depth": "u16" })),
        ("export.set", json!({ "format": "open-exr", "depth": "u8" })),
        ("export.set", json!({ "jpeg_quality": 0 })),
        ("export.set", json!({ "jpeg_quality": 101 })),
        ("export.set", json!({ "metadata_frame": 0 })),
        ("export.set", json!({ "metadata_frame": -1 })),
        ("export.set", json!({ "template": "{nope}" })),
        ("export.set", json!({ "template": "{name" })),
        ("export.set", json!({ "template": "" })),
        ("export.set", json!({ "template": long })),
        ("export.set", json!({ "jpegQuality": 90 })),
        ("export.estimate", json!({ "output": -1 })),
        ("export.estimate", json!({ "output": 1, "settings": { "format": "gif" } })),
        ("export.run", json!({ "output": 1, "folder": "" })),
        ("export.run", json!({ "output": 1, "folder": "a\u{0}b" })),
        ("export.run", json!({ "output": 1, "folder": "x", "settings": { "depth": "u8", "format": "dng" } })),
        ("export.run", json!({ "output": 1, "folder": "x", "overwrite": "yes" })),
        ("batch.run", json!({ "input": "x", "output": "y", "preset": "p", "template": "../{stack}.tif" })),
        ("batch.run", json!({ "input": "x", "output": "y", "preset": "p", "template": "{unknown}.tif" })),
        ("batch.run", json!({ "input": "x", "output": "y", "preset": "p", "split": {"gap": -1} })),
        ("watch.run", json!({ "input": "x", "output": "y", "preset": "p", "idleSeconds": -1 })),
        ("watch.run", json!({ "input": "x", "output": "y", "preset": "p", "idleSeconds": 1e300 })),
        ("watch.run", json!({ "input": "x", "output": "y", "preset": "p", "settleMs": 0 })),
        ("watch.run", json!({ "input": "x", "output": "y", "preset": "p", "pollMs": 0 })),
        ("watch.run", json!({ "input": "x\u{0}", "output": "y", "preset": "p" })),
        ("watch.run", json!({ "input": "x", "output": "y", "preset": "p", "append": "yes" })),
        ("batch.run", json!({ "input": "x", "output": "y", "preset": "p", "restart": 1 })),
        ("job.cancel", json!({ "job": 1.5 })),
        ("job.cancel", json!({ "job": 1e30 })),
        ("project.moveFrames", json!({ "frames": [frame], "to": -1 })),
        ("project.moveFrames", json!({ "frames": [frame], "to": 1e30 })),
        ("project.removeFrames", json!({ "frames": [] })),
        ("project.removeFrames", json!({ "frames": [frame, frame] })),
        ("project.removeFrames", json!({ "frames": many })),
        ("project.saveAs", json!({})),
        ("project.saveAs", json!({ "folder": "" })),
        ("project.saveAs", json!({ "folder": "x\u{0}y" })),
        ("project.saveAs", json!({ "folder": 7 })),
        ("project.rename", json!({ "name": "" })),
        ("project.rename", json!({ "name": "tab\there" })),
        ("project.rename", json!({ "name": "n".repeat(201) })),
        ("project.open", json!({ "path": "a\u{0}b" })),
        ("project.open", json!({ "path": long })),
        ("project.addFrames", json!({ "paths": [] })),
        ("project.findOrphans", json!({ "days": 99_999 })),
        ("project.findOrphans", json!({ "budgetMb": 2_000_000_000_u64 })),
        ("project.findOrphans", json!({ "budgetMb": -1 })),
        ("project.trashOrphans", json!({ "paths": ["x"], "budgetMb": u64::MAX })),
        ("preset.apply", json!({ "path": " " })),
        ("preset.apply", json!({ "path": "p.toml", "groups": ["colour"] })),
        ("preset.apply", json!({})),
        ("preset.apply", json!({ "path": "p.toml", "builtin": "landscape" })),
        ("preset.apply", json!({ "builtin": "../landscape" })),
        ("preset.apply", json!({ "builtin": "" })),
        ("develop.set", json!({ "exposure": 1e300 })),
        ("develop.set", json!({ "exposure": null })),
        ("align.set", json!({ "max_shift": 500 })),
        ("align.set", json!({ "framing": "widest" })),
        ("align.set", json!({ "white_balance": "yes" })),
        ("align.set", json!({ "white_balance": [1.0, 1.0, 1.0] })),
        ("align.set", json!({ "min_sharp_fraction": 2 })),
        ("align.set", json!({ "resolution": 1e30 })),
        ("align.set", json!({ "reverse_order": "yes" })),
        ("align.set", json!({ "max_rotation": null })),
        ("align.set", json!({ "min_motion": 0 })),
        ("align.set", json!({ "min_motion": 1e9 })),
        ("align.set", json!({ "detect_defects": "yes" })),
        ("align.setMaster", json!({ "frame": "first" })),
        ("align.setMaster", json!({ "frame": -1 })),
        ("align.setMaster", json!({ "frame": 1e30 })),
        ("stack.set", json!({ "average": { "radius": -1 } })),
        ("stack.set", json!({ "average": { "smoothing": 1e30 } })),
        ("stack.set", json!({ "average": { "power": 9 } })),
        ("stack.set", json!({ "average": { "radius": "wide" } })),
        ("stack.set", json!({ "average": null })),
        ("stack.set", json!({ "pyramid": { "grit": 0.1 } })),
        ("stack.set", json!({ "pyramid": { "levels": 1e9 } })),
        ("stack.set", json!({ "pyramid": { "tone": "squash" } })),
        ("stack.set", json!({ "pyramid": { "coarse_limit": -3 } })),
        ("stack.set", json!({ "depthmap": {} })),
        ("stack.set", json!({ "depth_map": { "level": -1e30 } })),
        ("stack.set", json!({ "depth_map": { "threshold": "high" } })),
        ("stack.set", json!({ "depth_map": { "threshold": { "level": 1 } } })),
        ("stack.set", json!({ "depth_map": { "radius": 1e9 } })),
        ("stack.depthMap", json!({ "smoothing": 1e30 })),
        ("stack.depthMap", json!({ "percentile": 1e300 })),
        ("stack.depthMap", json!({ "threshold": "otsu" })),
        ("stack.depthMap", json!({ "name": "" })),
        ("stack.preview", json!({ "method": "depth-map", "radius": -1 })),
        ("stack.pyramid", json!({ "grit": -1 })),
        ("stack.pyramid", json!({ "rangeLimit": 1e30 })),
        ("stack.pyramid", json!({ "coarseLimit": 1e12 })),
        ("stack.pyramid", json!({ "levels": -1 })),
        ("stack.pyramid", json!({ "decisions": "hue" })),
        ("stack.pyramid", json!({ "name": "" })),
        ("stack.wavelet", json!({ "window": 1e9 })),
        ("stack.wavelet", json!({ "levels": -1 })),
        ("stack.wavelet", json!({ "grit": f64::MAX })),
        ("stack.wavelet", json!({ "rangeLimit": -1e30 })),
        ("stack.wavelet", json!({ "lowpass": { "focus": 1 } })),
        ("stack.wavelet", json!({ "wavelet": "" })),
        ("stack.wavelet", json!({ "consistency": "yes" })),
        ("stack.wavelet", json!({ "name": "" })),
        ("stack.wavelet", json!({ "noiseFloor": 1e300 })),
        ("stack.wavelet", json!({ "noiseFloor": "high" })),
        ("stack.set", json!({ "wavelet": { "noise_floor": -1e30 } })),
        ("stack.set", json!({ "wavelet": { "window": 0 } })),
        ("stack.set", json!({ "wavelet": { "levels": 1e12 } })),
        ("stack.set", json!({ "wavelet": null })),
        ("stack.preview", json!({ "method": "wavelet", "window": 9 })),
        ("stack.preview", json!({ "method": "wavelet", "smoothing": 2 })),
        ("stack.preview", json!({ "method": "pyramid", "grit": 0.1 })),
        ("stack.preview", json!({ "method": "pyramid", "smoothing": 2 })),
        ("stack.average", json!({ "radius": 1e9 })),
        ("stack.average", json!({ "smoothing": -0.5 })),
        ("stack.average", json!({ "power": 0 })),
        ("stack.average", json!({ "name": "" })),
        ("stack.average", json!({ "name": "a\nb" })),
        ("stack.preview", json!({ "radius": 65 })),
        ("stack.preview", json!({ "power": "high" })),
        ("stack.preview", json!({ "name": "x" })),
        ("stack.preview", json!({ "keepFile": "yes" })),
        ("stack.slabbed", json!({ "slabs": { "keepFile": true } })),
        ("stack.slabbed", json!({ "final": { "keepFile": true } })),
        ("retouch.open", json!({ "output": "x" })),
        ("retouch.setSource", json!({})),
        ("retouch.setSource", json!({ "frame": 1, "output": 2 })),
        ("retouch.sharpest", json!({ "x": "a", "y": 1 })),
        ("retouch.sharpest", json!({ "x": 1 })),
        ("retouch.paint", json!({ "stroke": { "brush": "eraser", "size": 1e9, "hardness": 0, "opacity": 1, "samples": [[0, 0, 1]] } })),
        ("retouch.paint", json!({ "stroke": { "brush": "pixels", "size": 10, "hardness": 0, "opacity": 1, "samples": [[0, 0, 1]] } })),
        ("retouch.stroke", json!({ "stroke": { "brush": "eraser", "size": 10, "hardness": 2, "opacity": 1, "samples": [[0, 0, 1]] } })),
        ("retouch.stroke", json!({ "stroke": { "brush": "eraser", "size": 10, "hardness": 0, "opacity": 1, "samples": [] } })),
        ("retouch.stroke", json!({ "stroke": { "brush": "eraser", "size": 10, "hardness": 0, "opacity": 1, "samples": [[0, 0, 2]] } })),
        ("retouch.stroke", json!({ "stroke": { "brush": "eraser", "size": 10, "hardness": 0, "opacity": 1, "samples": [[0, 0, 1]], "version": 7 } })),
        ("retouch.stroke", json!({ "stroke": { "brush": "smudge", "size": 10, "hardness": 0, "opacity": 1, "samples": [[0, 0, 1]] } })),
        ("retouch.addLayer", json!({ "output": 1, "name": "" })),
        ("retouch.removeLayer", json!({ "output": 1 })),
        ("retouch.setLayerVisible", json!({ "output": 1, "layer": 1 })),
        ("filmstrip.crop", json!({ "width": 8 })),
        ("filmstrip.crop", json!({ "height": 5000 })),
        ("filmstrip.crop", json!({ "center": [1e300, 0] })),
        ("filmstrip.crop", json!({ "center": [1] })),
        ("filmstrip.crop", json!({ "center": "middle" })),
        ("stack.threshold", json!({ "percentile": 101 })),
        ("stack.threshold", json!({ "level": -1 })),
        ("stack.threshold", json!({ "level": "high" })),
        ("stack.threshold", json!({ "radius": 1e9 })),
        ("stack.threshold", json!({ "smoothing": 2 })),
        ("stack.threshold", json!({ "threshold": "otsu" })),
        ("stack.slabbed", json!({ "slabSize": 1 })),
        ("stack.slabbed", json!({ "slabSize": 1e12 })),
        ("stack.slabbed", json!({ "slabSize": 4, "overlap": 4 })),
        ("stack.slabbed", json!({ "overlap": -1 })),
        ("stack.slabbed", json!({ "overlap": 200_000 })),
        ("stack.slabbed", json!({ "slabs": { "method": "pyramid", "grit": 0.1 } })),
        ("stack.slabbed", json!({ "slabs": { "smoothing": 2 } })),
        ("stack.slabbed", json!({ "final": { "power": 2 } })),
        ("stack.slabbed", json!({ "final": { "method": "median" } })),
        ("stack.slabbed", json!({ "final": { "percentile": 1e300 } })),
        ("stack.slabbed", json!({ "slabs": null })),
        ("stack.slabbed", json!({ "reuse": "yes" })),
        ("stack.slabbed", json!({ "name": "" })),
        ("project.findStacks", json!({ "paths": [] })),
        ("project.findStacks", json!({ "paths": ["a\u{0}b"] })),
        ("project.findStacks", json!({ "paths": ["x"], "split": { "minScore": 2 } })),
        ("project.findStacks", json!({ "paths": ["x"], "split": { "gap": -5 } })),
        ("project.findStacks", json!({ "paths": ["x"], "split": { "maxShift": 1e300 } })),
        ("project.findStacks", json!({ "paths": ["x"], "split": { "minSimilarity": -2 } })),
        ("project.findStacks", json!({ "paths": ["x"], "split": { "max_shift": 5 } })),
        ("defects.import", json!({ "path": "" })),
        ("defects.import", json!({ "path": "a\u{0}b" })),
        ("defects.export", json!({ "path": " " })),
        ("defects.export", json!({ "path": "x.png", "overwrite": "yes" })),
        (
            "output.save",
            json!({ "output": 1, "path": "x.jpg", "spec": { "format": { "format": "jpeg", "quality": 0, "subsampling": "s444" }, "depth": "u8" } }),
        ),
        ("output.save", json!({ "output": 1, "path": "x.png", "spec": { "format": { "format": "png" }, "depth": "u12" } })),
        ("output.save", json!({ "output": 1, "path": "x.png", "spec": { "format": { "format": "gif" }, "depth": "u8" } })),
        (
            "output.save",
            json!({ "output": 1, "map": "../depth", "path": "x.tif", "spec": { "format": { "format": "tiff", "compression": "deflate" }, "depth": "u16", "profile": "untagged" } }),
        ),
        (
            "output.save",
            json!({ "output": 1, "map": "depth", "path": "x.tif", "spec": { "format": { "format": "tiff", "compression": "deflate" }, "depth": "u16" } }),
        ),
    ];
    for (name, params) in cases {
        let e = engine.dispatch(name, params.clone()).unwrap_err();
        assert_eq!(e.code(), "params", "{name} {}: {e}", params.to_string().chars().take(100).collect::<String>());
    }
    for (name, params) in [
        ("project.removeFrames", json!({ "frames": [frame, 9999] })),
        ("output.rename", json!({ "output": 9999, "name": "x" })),
        ("adjust.removeMask", json!({ "output": fixture.output, "mask": 99 })),
        ("adjust.get", json!({ "output": 9999 })),
        ("adjust.rotate", json!({ "output": 9999, "quarterTurns": 1 })),
        ("adjust.mirror", json!({ "output": 9999, "direction": "vertical" })),
        ("adjust.crop", json!({ "output": 9999, "whole": true })),
        ("project.moveFrames", json!({ "frames": [9999], "to": 0 })),
        ("align.setMaster", json!({ "frame": 9999 })),
    ] {
        assert_eq!(engine.dispatch(name, params).unwrap_err().code(), "notFound", "{name}");
    }
    assert_eq!(engine.project().unwrap().frames.len(), 3, "nothing changed");
}

#[test]
fn deep_or_huge_json_is_refused() {
    let dir = TempDir::new("deep");
    let mut engine = Engine::new(common::config(dir.path()));
    let deep = "[".repeat(100_000);
    let e = engine.dispatch_json("project.findOrphans", &deep).unwrap_err();
    assert_eq!(e.code(), "params", "{e}");
    let huge = format!(r#"{{ "days": 1, "x": "{}" }}"#, "a".repeat(17 << 20));
    let e = engine.dispatch_json("project.findOrphans", &huge).unwrap_err();
    assert!(e.to_string().contains("parameters"), "{e}");
    assert!(e.info().message.contains("16 MiB"), "{}", e.info().message);
    assert_eq!(engine.dispatch_json("project.findOrphans", "{ not json").unwrap_err().code(), "params");
}

/// Commands left out of arbitrary JSON: they can write outside the test folders or operate real hardware when
/// parameters happen to be valid. Capture actions have dedicated hostile-parameter and mock-device tests.
const WRITES_FILES: [&str; 10] = [
    "project.new",
    "project.trashOrphans",
    "preset.save",
    "output.save",
    "defects.export",
    "batch.run",
    "watch.run",
    "capture.camera",
    "capture.rail",
    "capture.run",
];

fn leaf() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        any::<f64>().prop_filter("JSON numbers are finite", |f| f.is_finite()).prop_map(Value::from),
        "[a-z0-9 ./\\-]{0,12}".prop_map(Value::from),
    ]
}

fn value(keys: Vec<String>) -> impl Strategy<Value = Value> {
    leaf().prop_recursive(3, 32, 4, move |inner| {
        let key = prop_oneof![proptest::sample::select(keys.clone()), "[a-z]{1,8}"];
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
            proptest::collection::btree_map(key, inner, 0..5).prop_map(|m| Value::Object(m.into_iter().collect())),
        ]
    })
}

#[test]
fn arbitrary_json_never_crashes_a_command() {
    let dir = TempDir::new("arbitrary");
    let (engine, _) = open_fixture(dir.path(), Registry::standard());
    let engine = RefCell::new(engine);
    let registry = Registry::standard();
    let names: Vec<&'static str> = registry.names().into_iter().filter(|n| !WRITES_FILES.contains(n)).collect();
    // The parameter names of every command, so that the objects generated often look like real parameters.
    let mut keys: Vec<String> = registry
        .list()
        .iter()
        .flat_map(|c| c.params["properties"].as_object().map(|p| p.keys().cloned().collect::<Vec<_>>()).unwrap_or_default())
        .collect();
    keys.sort();
    keys.dedup();
    let mut runner = TestRunner::new(Config { cases: 300, ..Config::default() });
    let strategy = (
        proptest::sample::select(names),
        prop_oneof![
            value(keys.clone()),
            proptest::collection::btree_map(proptest::sample::select(keys), leaf(), 0..4).prop_map(|m| Value::Object(m.into_iter().collect()))
        ],
    );
    runner
        .run(&strategy, |(name, params)| {
            let mut engine = engine.borrow_mut();
            let outcome = match engine.dispatch(name, params.clone()) {
                Ok(Dispatched::Done(v)) => Ok(v),
                Ok(Dispatched::Started(job)) => engine.wait(job),
                Err(e) => Err(e),
            };
            if let Err(e) = &outcome {
                prop_assert_ne!(e.code(), "internal", "{} {}: {}", name, params, e);
            }
            if let Some(project) = engine.project() {
                prop_assert!(project.validate().is_ok(), "{} {} left the project inconsistent", name, params);
            }
            Ok(())
        })
        .unwrap();
}
