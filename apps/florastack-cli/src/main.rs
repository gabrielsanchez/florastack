//! The CLI parses arguments, dispatches registry commands and presents their results and progress.

mod args;
mod client;
mod mcp;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use florastack_engine::{BitDepth, Format, OutputSpec, Registry, Value, branding, json};

use args::{AlignTerm, Cli, Command, Depth, Method, ProjectCommand, RunArgs, StackArgs};
use client::{Client, Failure, path_text, print_json, report_error};

fn main() -> ExitCode {
    // Inside the macOS app, before any thread starts: may start again with the bundled camera drivers' folders.
    #[cfg(all(feature = "gphoto", target_os = "macos"))]
    if let Err(e) = florastack_engine::capture::gphoto::prepare_bundled_drivers() {
        eprintln!("{}: camera control can't find its drivers: {e}", branding::DISPLAY_NAME);
    }
    let arguments = args::normalize_drop(std::env::args_os().collect());
    let json_progress = arguments.iter().take_while(|arg| *arg != "--").any(|arg| arg == "--json-progress");
    let cli = match Cli::try_parse_from(arguments) {
        Ok(cli) => cli,
        Err(error) => {
            if error.use_stderr() && json_progress {
                report_error(&Failure::usage(error.to_string()), true);
            } else {
                let _ = error.print();
            }
            return if error.use_stderr() { ExitCode::from(2) } else { ExitCode::SUCCESS };
        }
    };
    let json_progress = cli.json_progress;
    let result = execute(cli);
    // No GPU work may be in flight when the process ends.
    florastack_engine::end_gpu_work(std::time::Duration::from_secs(2));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            report_error(&failure, json_progress);
            ExitCode::from(failure.exit)
        }
    }
}

fn execute(cli: Cli) -> Result<(), Failure> {
    if matches!(cli.command, Command::Commands) {
        return print_json(&Registry::standard().list());
    }
    let root = std::path::absolute(cli.temporary_projects.unwrap_or_else(|| std::env::temp_dir().join(branding::APP_ID).join("projects")))?;
    path_text(&root)?;
    let trash = cli.trash_folder.as_deref().map(std::path::absolute).transpose()?;
    let cleanup = Cleanup { budget_mb: cli.temporary_budget.0, own_trash: trash.is_some() };
    let mut client = Client::new(root, trash, cli.json_progress, cli.device.device());
    // What crashed runs left of the tiles they spilled goes first, as when the desktop app starts. A run that can't
    // clean up still does its work.
    let _ = client.engine.dispatch("cache.removeAbandoned", json!({}));
    if let Command::Mcp { connect, token_file, access } = &cli.command {
        return mcp::serve(client.into_engine(), connect.as_deref(), token_file.as_deref(), *access);
    }
    let result = match cli.command {
        Command::Stack(args) => stack(&mut client, &args, cleanup),
        Command::Batch(args) => queue(&mut client, "batch.run", &args.input, &args.out, &args.processing, json!({})),
        Command::Watch(args) => {
            let input = std::path::absolute(&args.folder)?;
            let out = args.out.unwrap_or_else(|| {
                let mut name = input.file_name().unwrap_or_default().to_os_string();
                name.push("-stacked");
                input.with_file_name(name)
            });
            // Each capture is one watch.run; the next one joins the ones before it in the same destination.
            let mut made: u32 = 0;
            loop {
                let append = args.append || made > 0;
                let params = json!({"idleSeconds": args.idle, "settleMs": args.settle_ms, "pollMs": args.poll_ms, "append": append});
                let result = queue(&mut client, "watch.run", &input, &out, &args.processing, params);
                made = made.saturating_add(1);
                if result.is_err() || made == args.captures {
                    break result;
                }
                client.reporter.clear_bar()?;
            }
        }
        Command::Run(args) => run(&mut client, &args),
        Command::Reproduce { sidecar, out, overwrite } => {
            let result =
                client.run("export.reproduce", json!({"sidecar": path_text(&sidecar)?, "folder": path_text(&out)?, "overwrite": overwrite}))?;
            print_json(&result)
        }
        Command::Project { command } => project(&mut client, command, cleanup),
        Command::Commands | Command::Mcp { .. } => Ok(()),
    };
    client.reporter.clear_bar()?;
    result
}

fn queue(client: &mut Client, command: &str, input: &Path, output: &Path, options: &args::QueueOptions, mut params: Value) -> Result<(), Failure> {
    params["input"] = json!(path_text(input)?);
    params["output"] = json!(path_text(output)?);
    params["preset"] = json!(path_text(&options.preset)?);
    params["method"] = json!(options.method.name());
    params["template"] = json!(options.template);
    params["restart"] = json!(options.restart);
    let result = client.run(command, params)?;
    print_json(&result)?;
    if result.get("failed").and_then(Value::as_u64).is_some_and(|n| n > 0) {
        return Err(Failure::new(1, "batch", "some stacks failed; see summary.csv for details"));
    }
    Ok(())
}

/// How the unnamed projects are kept within their disk budget.
#[derive(Clone, Copy)]
struct Cleanup {
    /// The disk budget in MiB, if any.
    budget_mb: Option<u64>,
    /// Whether they go to a folder given with `--trash-folder` rather than the system's trash.
    own_trash: bool,
}

/// Moves the unnamed projects beyond the disk budget to the trash, the least recently used first, and returns the
/// folders moved. Nothing here fails the run, whose work is done: what can't be moved is a warning.
fn keep_within_budget(client: &mut Client, cleanup: Cleanup) -> Result<Vec<Value>, Failure> {
    let Some(budget_mb) = cleanup.budget_mb else { return Ok(Vec::new()) };
    let found = match client.run("project.findOrphans", json!({ "budgetMb": budget_mb })) {
        Ok(found) => found,
        Err(failure) => {
            client.reporter.warning(&format!("the unnamed projects could not be kept within their disk budget: {}", failure.info.message))?;
            return Ok(Vec::new());
        }
    };
    let paths: Vec<&Value> = found.get("orphans").and_then(Value::as_array).into_iter().flatten().filter_map(|o| o.get("path")).collect();
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    // From a removable or network drive the system may delete instead of keeping: that is for the user to decide.
    if let Some(drive @ ("removable" | "network")) = found.get("drive").and_then(Value::as_str)
        && !cleanup.own_trash
    {
        client.reporter.warning(&format!(
            "{} unnamed projects are beyond the disk budget, but the temporary-projects folder is on a {drive} drive, where the \
             system may delete what is moved to the trash: `project clean-orphans` moves them anyway, `--trash-folder` somewhere else",
            paths.len()
        ))?;
        return Ok(Vec::new());
    }
    let result = match client.run("project.trashOrphans", json!({ "paths": paths, "budgetMb": budget_mb })) {
        Ok(result) => result,
        Err(failure) => {
            client.reporter.warning(&format!("the unnamed projects beyond the disk budget were not moved: {}", failure.info.message))?;
            return Ok(Vec::new());
        }
    };
    for failed in result.get("failed").and_then(Value::as_array).into_iter().flatten() {
        client.reporter.warning(failed.get("reason").and_then(Value::as_str).unwrap_or("an unnamed project was not moved to the trash"))?;
    }
    Ok(result.get("trashed").and_then(Value::as_array).cloned().unwrap_or_default())
}

fn stack(client: &mut Client, args: &StackArgs, cleanup: Cleanup) -> Result<(), Failure> {
    let paths = args.files.iter().map(|p| path_text(p)).collect::<Result<Vec<_>, _>>()?;
    path_text(&args.out)?;
    client.run("project.new", json!({}))?;
    if let Some(preset) = &args.preset {
        let preset = path_text(preset)?;
        let params = match preset.strip_prefix("builtin:") {
            Some(id) => json!({ "builtin": id }),
            None => json!({ "path": preset }),
        };
        client.run("preset.apply", params)?;
    }
    let mut align = json!({});
    if let Some(terms) = &args.align {
        align = json!({
            "enabled": true,
            "shift_x": terms.contains(&AlignTerm::Shift), "shift_y": terms.contains(&AlignTerm::Shift),
            "scale": terms.contains(&AlignTerm::Scale), "rotation": terms.contains(&AlignTerm::Rotation),
            "brightness": terms.contains(&AlignTerm::Brightness), "white_balance": terms.contains(&AlignTerm::WhiteBalance)
        });
    }
    if args.no_align {
        align["enabled"] = json!(false);
    }
    if let Some(crop) = args.crop {
        align["framing"] = json!(crop.name());
    }
    if align.as_object().is_some_and(|m| !m.is_empty()) {
        client.run("align.set", align)?;
    }
    if args.raw_wb.is_some() {
        client.run("develop.set", json!({ "white_balance": "as-shot" }))?;
    }
    let added = client.run("project.addFrames", json!({ "paths": paths }))?;
    if let Some(skipped) = added.get("skipped").and_then(Value::as_array) {
        for skip in skipped {
            client.reporter.warning(&format!(
                "{}: {}",
                skip.get("path").and_then(Value::as_str).unwrap_or("input"),
                skip.get("reason").and_then(Value::as_str).unwrap_or("not added")
            ))?;
        }
        if !skipped.is_empty() {
            return Err(Failure::new(1, "frame", "some inputs were not added; fix the reported inputs before stacking"));
        }
    }
    if added.get("added").and_then(Value::as_array).is_none_or(Vec::is_empty) {
        return Err(Failure::new(1, "frame", "no input frames were found"));
    }
    if let Some(mask) = &args.dust_mask {
        client.run("defects.import", json!({ "path": path_text(mask)? }))?;
    }
    client.run("align.run", json!({}))?;
    let methods: &[Method] = match args.method {
        Method::Both => &[Method::Pyramid, Method::Depthmap],
        Method::Pyramid => &[Method::Pyramid],
        Method::Depthmap => &[Method::Depthmap],
        Method::Average => &[Method::Average],
        Method::Wavelet => &[Method::Wavelet],
    };
    let mut written = Vec::new();
    for &method in methods {
        let stacked = if let Some(slab) = args.slab {
            client.run(
                "stack.slabbed",
                json!({
                    "slabSize": slab.size, "overlap": slab.overlap,
                    "slabs": { "method": method.name() }, "final": { "method": method.name() }
                }),
            )?
        } else {
            client.run(method.command(), json!({}))?
        };
        let output =
            stacked.get("output").and_then(Value::as_u64).ok_or_else(|| Failure::new(1, "internal", "the stacking command returned no output ID"))?;
        let path = if args.method == Method::Both { method_path(&args.out, method) } else { args.out.clone() };
        let mut spec = OutputSpec::new(Format::Tiff).map_err(|e| Failure::new(1, "codec", e.to_string()))?;
        spec.depth = match args.depth {
            Depth::U16 => BitDepth::U16,
            Depth::F32 => BitDepth::F32,
        };
        let saved = client.run("output.save", json!({ "output": output, "path": path_text(&path)?, "spec": spec }))?;
        if let Some(warnings) = saved.get("warnings").and_then(Value::as_array) {
            for warning in warnings.iter().filter_map(Value::as_str) {
                client.reporter.warning(warning)?;
            }
        }
        written.push(json!({ "method": method.name(), "stack": stacked, "file": saved }));
    }
    client.run("project.save", json!({}))?;
    let project = client.engine.project_path().map(Path::to_path_buf);
    client.run("project.close", json!({}))?;
    let trashed = keep_within_budget(client, cleanup)?;
    print_json(&json!({ "outputs": written, "project": project, "trashed": trashed }))
}

fn method_path(path: &Path, method: Method) -> PathBuf {
    let mut stem = path.file_stem().unwrap_or_default().to_os_string();
    stem.push(match method {
        Method::Depthmap => "-depthmap",
        _ => "-pyramid",
    });
    let mut result = path.with_file_name(stem);
    result.set_extension(path.extension().unwrap_or_else(|| std::ffi::OsStr::new("tif")));
    result
}

fn run(client: &mut Client, args: &RunArgs) -> Result<(), Failure> {
    if !args.params.is_empty() && args.params.len() != args.commands.len() {
        return Err(Failure::usage("give one --params per --cmd, or omit all --params to use {} for every command"));
    }
    client.run("project.open", json!({ "path": path_text(&args.project)? }))?;
    for (i, command) in args.commands.iter().enumerate() {
        let params = args.params.get(i).map_or("{}", String::as_str);
        let result = client.run_json(command, params)?;
        print_json(&json!({ "command": command, "result": result }))?;
    }
    if client.engine.is_dirty() {
        client.run("project.save", json!({}))?;
    }
    client.run("project.close", json!({}))?;
    Ok(())
}

fn project(client: &mut Client, command: ProjectCommand, cleanup: Cleanup) -> Result<(), Failure> {
    let result = match command {
        ProjectCommand::New { name, folder } => {
            let params = if let Some(name) = name {
                let folder = folder.unwrap_or(std::env::current_dir()?);
                json!({ "name": name, "folder": path_text(&folder)? })
            } else {
                json!({})
            };
            let result = client.run("project.new", params)?;
            client.run("project.close", json!({}))?;
            result
        }
        ProjectCommand::Info { project } => {
            client.run("project.open", json!({ "path": path_text(&project)?, "readOnly": true }))?;
            let result = client.run("project.info", json!({}))?;
            client.run("project.close", json!({}))?;
            result
        }
        ProjectCommand::CleanOrphans { days, dry_run } => {
            let mut params = json!({ "days": days });
            if let Some(budget_mb) = cleanup.budget_mb {
                params["budgetMb"] = json!(budget_mb);
            }
            let found = client.run("project.findOrphans", params.clone())?;
            let any = found.get("orphans").and_then(Value::as_array).is_some_and(|o| !o.is_empty());
            if let Some(drive @ ("removable" | "network")) = found.get("drive").and_then(Value::as_str)
                && any
            {
                client.reporter.warning(&format!(
                    "the temporary-projects folder is on a {drive} drive: the system may delete what is moved to the trash from there instead of keeping it"
                ))?;
            }
            if dry_run {
                found
            } else {
                let paths: Vec<&Value> = found.get("orphans").and_then(Value::as_array).into_iter().flatten().filter_map(|o| o.get("path")).collect();
                if paths.is_empty() {
                    json!({ "trashed": [], "failed": [] })
                } else {
                    params["paths"] = json!(paths);
                    let result = client.run("project.trashOrphans", params)?;
                    if result.get("failed").and_then(Value::as_array).is_some_and(|f| !f.is_empty()) {
                        print_json(&result)?;
                        return Err(Failure::new(1, "project", "some orphaned projects could not be moved to the trash"));
                    }
                    result
                }
            }
        }
    };
    print_json(&result)
}
