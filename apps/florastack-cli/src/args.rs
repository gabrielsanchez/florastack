//! Argument syntax and its translation to command parameters.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand, ValueEnum};
use florastack_engine::{Device, branding};

pub const EXIT_CODES: &str =
    "Exit codes: 0 success (including help/version); 1 processing or I/O failure; 2 invalid arguments or command parameters; 130 cancelled.";

fn examples(lines: &[&str]) -> String {
    let mut text = String::from("Examples:\n");
    for line in lines {
        let line = line.replace("{project}", branding::PROJECT_EXTENSION);
        let _ = writeln!(text, "  {} {line}", branding::CLI_BINARY);
    }
    text.push('\n');
    text.push_str(EXIT_CODES);
    text
}

#[derive(Debug, Parser)]
#[command(name = branding::CLI_BINARY, version, about = "Align and focus-stack photos.",
    after_help = examples(&["stack photos --out result.tif", "commands", "project --help"]))]
pub struct Cli {
    /// Emit engine events and diagnostics as JSON lines on stderr.
    #[arg(long, global = true)]
    pub json_progress: bool,
    /// Folder for unnamed projects (default: the system temporary folder / app ID / projects).
    #[arg(long, global = true, value_name = "FOLDER")]
    pub temporary_projects: Option<PathBuf>,
    /// The most disk the unnamed projects may take, in GiB, or `off`. After `stack`, the least recently used beyond it
    /// move to the trash, whatever their age; the newest always stays.
    #[arg(long, global = true, value_name = "GIB", default_value = "10", value_parser = parse_budget)]
    pub temporary_budget: Budget,
    /// Move cleaned-up unnamed projects into this folder, on the same drive, instead of the system's trash.
    #[arg(long, global = true, value_name = "FOLDER")]
    pub trash_folder: Option<PathBuf>,
    /// Which device stacks: auto (the GPU when a hardware adapter passes its self-test, else the CPU), cpu, or gpu
    /// (software adapters such as lavapipe and WARP too).
    #[arg(long, global = true, value_enum, default_value = "auto")]
    pub device: DeviceArg,
    #[command(subcommand)]
    pub command: Command,
}

/// A disk budget in MiB, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget(pub Option<u64>);

/// The largest budget, in GiB: 1 PiB, as the engine allows.
const MAX_BUDGET_GIB: f64 = 1_048_576.0;

fn parse_budget(text: &str) -> Result<Budget, String> {
    if text.eq_ignore_ascii_case("off") {
        return Ok(Budget(None));
    }
    let gib: f64 = text.trim().parse().map_err(|_| format!("`{text}` is neither a size in GiB nor `off`"))?;
    if !(0.0..=MAX_BUDGET_GIB).contains(&gib) {
        return Err(format!("the budget is from 0 to {MAX_BUDGET_GIB} GiB, or `off`"));
    }
    // In range and not NaN (`contains` is false for NaN), so the MiB fit a u64 exactly enough.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let mib = (gib * 1024.0).round() as u64;
    Ok(Budget(Some(mib)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DeviceArg {
    Auto,
    Cpu,
    Gpu,
}

impl DeviceArg {
    pub fn device(self) -> Device {
        match self {
            Self::Auto => Device::Auto,
            Self::Cpu => Device::Cpu,
            Self::Gpu => Device::Gpu,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Serve every registry command as an MCP tool over stdio (stdout is protocol-only).
    #[command(after_help = examples(&["mcp", "mcp --access project", "mcp --connect 127.0.0.1:49152 --token-file control-token"]))]
    Mcp {
        /// Bridge to a desktop control listener, e.g. 127.0.0.1:49152. Otherwise run headless.
        #[arg(long, requires = "token_file")]
        connect: Option<String>,
        /// File containing the desktop's control token.
        #[arg(long, requires = "connect")]
        token_file: Option<PathBuf>,
        /// What MCP clients may do: read (queries only), project (also change the open project) or full (also
        /// write files outside it: exports, presets, new projects). Only the tools of that level are listed. Bridged
        /// to a desktop app, its own --control-access applies as well.
        #[arg(long, default_value = "full")]
        access: florastack_engine::automation::Access,
    },
    /// Align, stack and export files or the image files directly in a folder.
    #[command(after_help = examples(&[
        "stack photos --method pyramid --out result.tif",
        "stack frame1.tif frame2.tif --method both --out result.tif --crop common",
        "stack photos --slab 15:5 --align shift,scale --preset macro.toml --out result.tif"
    ]))]
    Stack(StackArgs),
    /// Queue stack folders, or auto-split a folder of frames, with one saved project per stack.
    #[command(after_help = examples(&["batch --in stacks --out results --preset macro.toml", "batch --in photos --out results --preset macro.toml --method depthmap"]))]
    Batch(BatchArgs),
    /// Capture arriving files, update a preview and finalize after a quiet period.
    #[command(after_help = examples(&[
        "watch capture --preset macro.toml",
        "watch capture --out results --preset macro.toml --idle 10",
        "watch capture --preset macro.toml --captures 0"
    ]))]
    Watch(WatchArgs),
    /// Open a project and dispatch commands in order, waiting for each job.
    #[command(after_help = examples(&[
        "run Bee{project} --cmd align.run --params '{}' --cmd stack.pyramid --params '{}'",
        "run Bee{project} --cmd project.info"
    ]))]
    Run(RunArgs),
    /// Recompute an export from its sidecar, verifying the original input hashes.
    #[command(after_help = examples(&["reproduce result.tif.json --out reproduced"]))]
    Reproduce {
        /// The JSON sidecar next to an exported image.
        sidecar: PathBuf,
        /// New destination folder.
        #[arg(long)]
        out: PathBuf,
        /// Replace destination files if they exist.
        #[arg(long)]
        overwrite: bool,
    },
    /// Print every registered command, help text and JSON parameter/result schema as JSON.
    #[command(after_help = examples(&["commands > commands.json"]))]
    Commands,
    /// Create, inspect and clean up projects.
    #[command(after_help = examples(&["project new Bee --folder .", "project info Bee{project}", "project clean-orphans --dry-run"]))]
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
}

#[derive(Debug, Args)]
pub struct BatchArgs {
    /// Folder of stack folders, or one flat folder to auto-split.
    #[arg(long = "in", value_name = "FOLDER")]
    pub input: PathBuf,
    /// Destination for TIFFs, saved projects and summary.csv; existing entries are refused.
    #[arg(long, value_name = "FOLDER")]
    pub out: PathBuf,
    #[command(flatten)]
    pub processing: QueueOptions,
}

#[derive(Debug, Args)]
pub struct WatchArgs {
    /// Folder where the tethering application writes frames.
    pub folder: PathBuf,
    /// Destination (default: a sibling folder named <capture-folder>-stacked).
    #[arg(long, value_name = "FOLDER")]
    pub out: Option<PathBuf>,
    /// Finalize after this many seconds without new or changed frames.
    #[arg(long, alias = "timeout", default_value = "5")]
    pub idle: f64,
    /// Require unchanged file size and modification time for this many milliseconds before decoding.
    #[arg(long, default_value = "1000")]
    pub settle_ms: u64,
    /// Maximum milliseconds between directory scans, in addition to filesystem events.
    #[arg(long, default_value = "250")]
    pub poll_ms: u64,
    /// How many captures to make before exiting, each after the one before goes quiet; 0 keeps watching until the
    /// process is stopped.
    #[arg(long, default_value = "1", value_name = "N")]
    pub captures: u32,
    /// Add to the earlier captures of this folder in the destination, leaving out their frames.
    #[arg(long)]
    pub append: bool,
    #[command(flatten)]
    pub processing: QueueOptions,
}

#[derive(Debug, Args)]
pub struct QueueOptions {
    /// TOML preset, including depth-map contrast thresholds and the output's format; or a built-in one as
    /// `builtin:<id>` (insect-macro, product-shot, landscape, microscope).
    #[arg(long, value_name = "PRESET")]
    pub preset: PathBuf,
    /// Stacking method (one output per stack).
    #[arg(long, default_value = "pyramid", value_parser = parse_queue_method)]
    pub method: Method,
    /// TIFF filename: {stack}, {method}, {range}, {first}, {last}, {date} (UTC), {params}.
    #[arg(long, default_value = "{stack}-{method}-{range}.tif")]
    pub template: String,
    /// Discard the work an interrupted run left in the destination instead of resuming it.
    #[arg(long)]
    pub restart: bool,
}

fn parse_queue_method(value: &str) -> Result<Method, String> {
    match value {
        "pyramid" => Ok(Method::Pyramid),
        "depthmap" => Ok(Method::Depthmap),
        "average" => Ok(Method::Average),
        "wavelet" => Ok(Method::Wavelet),
        _ => Err("expected pyramid, depthmap, average or wavelet".into()),
    }
}

#[derive(Debug, Args)]
pub struct StackArgs {
    /// Input files in focus order, or folders (files directly inside, sorted by name).
    #[arg(required = true, num_args = 1.., value_name = "FILES_OR_FOLDER")]
    pub files: Vec<PathBuf>,
    /// Both writes <stem>-pyramid.tif and <stem>-depthmap.tif.
    #[arg(long, value_enum, default_value = "pyramid")]
    pub method: Method,
    /// Destination TIFF file; existing files are refused.
    #[arg(long, value_name = "FILE")]
    pub out: PathBuf,
    /// Stack overlapping slabs, then their results, using the selected method at both stages.
    #[arg(long, value_parser = parse_slab, value_name = "SIZE:OVERLAP")]
    pub slab: Option<Slab>,
    /// Terms to correct (replaces the preset's switches, and turns alignment on); omit to keep preset/engine defaults.
    #[arg(long, value_enum, value_delimiter = ',', num_args = 1, value_name = "TERMS", conflicts_with = "no_align")]
    pub align: Option<Vec<AlignTerm>>,
    /// Stack the frames as shot, without aligning them: for frames already aligned, or shot with nothing moving.
    #[arg(long)]
    pub no_align: bool,
    /// Output framing; omit to keep the preset/engine default.
    #[arg(long, value_enum)]
    pub crop: Option<Crop>,
    /// Layer a TOML preset, or a built-in one as `builtin:<id>`, before explicit options.
    #[arg(long, value_name = "PRESET")]
    pub preset: Option<PathBuf>,
    /// Use the camera's white balance for the whole RAW stack.
    #[arg(long, value_enum)]
    pub raw_wb: Option<RawWb>,
    /// TIFF sample depth.
    #[arg(long, value_enum, default_value = "16")]
    pub depth: Depth,
    /// Sensor defect mask: black spots on white, at the input frames' size.
    #[arg(long, value_name = "FILE")]
    pub dust_mask: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Method {
    Pyramid,
    Depthmap,
    Average,
    Wavelet,
    Both,
}

impl Method {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pyramid => "pyramid",
            Self::Depthmap => "depth-map",
            Self::Average => "average",
            Self::Wavelet => "wavelet",
            Self::Both => "both",
        }
    }

    pub fn command(self) -> &'static str {
        match self {
            Self::Pyramid | Self::Both => "stack.pyramid",
            Self::Depthmap => "stack.depthMap",
            Self::Average => "stack.average",
            Self::Wavelet => "stack.wavelet",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AlignTerm {
    Shift,
    Scale,
    Rotation,
    Brightness,
    WhiteBalance,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Crop {
    Narrow,
    Wide,
    Common,
}

impl Crop {
    pub fn name(self) -> &'static str {
        match self {
            Self::Narrow => "narrow",
            Self::Wide => "wide",
            Self::Common => "common",
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RawWb {
    Asshot,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Depth {
    #[value(name = "16")]
    U16,
    #[value(name = "32f")]
    F32,
}

#[derive(Debug, Clone, Copy)]
pub struct Slab {
    pub size: usize,
    pub overlap: usize,
}

fn parse_slab(text: &str) -> Result<Slab, String> {
    let bad = || "expected SIZE:OVERLAP, with 2 <= SIZE <= 100000 and 0 <= OVERLAP < SIZE".to_owned();
    let (size, overlap) = text.split_once(':').ok_or_else(bad)?;
    let slab = Slab { size: size.parse().map_err(|_| bad())?, overlap: overlap.parse().map_err(|_| bad())? };
    if !(2..=100_000).contains(&slab.size) || slab.overlap >= slab.size {
        return Err(bad());
    }
    Ok(slab)
}

#[derive(Debug, Args)]
pub struct RunArgs {
    /// Project folder or its project.json.
    pub project: PathBuf,
    /// Registered command, repeatable; commands run in the order given.
    #[arg(long = "cmd", required = true, action = clap::ArgAction::Append)]
    pub commands: Vec<String>,
    /// JSON object for the corresponding --cmd; give one per command, or omit all for {}.
    #[arg(long, action = clap::ArgAction::Append)]
    pub params: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum ProjectCommand {
    /// Create a named project, or an unnamed temporary project when NAME is omitted.
    #[command(after_help = examples(&["project new Bee --folder photos", "project new"]))]
    New {
        /// Project name (the engine appends the project-folder extension).
        name: Option<String>,
        /// Parent directory for a named project.
        #[arg(long, requires = "name")]
        folder: Option<PathBuf>,
    },
    /// Describe a project without taking its editing lock.
    #[command(after_help = examples(&["project info Bee{project}"]))]
    Info { project: PathBuf },
    /// Move closed, unnamed projects that are old or beyond --temporary-budget to the operating system's trash.
    #[command(after_help = examples(&[
        "project clean-orphans --dry-run",
        "project clean-orphans --days 30",
        "project clean-orphans --temporary-budget 2 --trash-folder old-projects"
    ]))]
    CleanOrphans {
        /// Minimum age in days since last use.
        #[arg(long, default_value = "30", value_parser = clap::value_parser!(u32).range(0..=36_500))]
        days: u32,
        /// List candidates without moving them.
        #[arg(long)]
        dry_run: bool,
    },
}

/// File-only invocations (including Windows Explorer drops) use the normal stack parser and defaults.
pub fn normalize_drop(mut args: Vec<OsString>) -> Vec<OsString> {
    let paths = args.get(1..).unwrap_or_default();
    if paths.is_empty() || !paths.iter().all(|p| Path::new(p).is_file()) {
        return args;
    }
    let Some(first) = paths.first() else { return args };
    let first = Path::new(first);
    let mut name = first.file_stem().unwrap_or_default().to_os_string();
    name.push("-stacked.tif");
    let out = first.with_file_name(name);
    args.insert(1, OsString::from("stack"));
    // End option parsing before dropped filenames, which can themselves begin with a hyphen.
    let mut output_arg = OsString::from("--out=");
    output_arg.push(out);
    args.splice(2..2, [output_arg, OsString::from("--")]);
    args
}
