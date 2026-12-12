//! Starts the FloraStack desktop app (`florastack_app`): its log on standard error, at the level `FLORASTACK_LOG`
//! names (`warn` by default), and the files given on the command line opened (a project) or added as frames.
//!
//! In the browser build (`cargo xtask web`) this does nothing: the page calls the module's `start` export
//! (`florastack_app::web::start`) once the module is loaded, and every worker loads the same module.
//!
//! Release builds are Windows GUI programs, so that no console window opens with the app (and closing one doesn't
//! end it). They have no console of their own: their standard output and error reach whatever the launcher
//! redirects them to, such as a pipe or a file, and nothing otherwise. Debug builds keep the console, for the log.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::process::ExitCode;

#[cfg(not(target_arch = "wasm32"))]
use clap::Parser;
#[cfg(not(target_arch = "wasm32"))]
use florastack_app::{Options, run};
#[cfg(not(target_arch = "wasm32"))]
use florastack_engine::branding;
#[cfg(not(target_arch = "wasm32"))]
use tracing_subscriber::filter::LevelFilter;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Parser)]
#[command(name = branding::GUI_BINARY, version)]
struct Arguments {
    /// Enable authenticated loopback JSON control (off by default).
    #[arg(long, requires = "control_token_file")]
    control: bool,
    /// File containing a random 32-256 character token; keep it private.
    #[arg(long, requires = "control")]
    control_token_file: Option<PathBuf>,
    /// Loopback port (0 asks the OS for an unused port; printed to stderr).
    #[arg(long, default_value_t = 0, requires = "control")]
    control_port: u16,
    /// What control clients may do: read (queries only), project (also change the open project) or full (also
    /// write files outside it: exports, presets, new projects, screenshots).
    #[arg(long, default_value = "full", requires = "control")]
    control_access: florastack_engine::automation::Access,
    /// Render the full UI offscreen, without a window (requires a usable GPU or software adapter).
    #[arg(long, requires = "control")]
    headless: bool,
    /// The offscreen UI's language, English unless given (the window follows the system's, or the one chosen in it).
    #[arg(long, requires = "headless", value_name = "TAG", value_parser = florastack_app::i18n::LANGUAGES.map(|l| l.tag))]
    language: Option<String>,
    /// Folder for unnamed projects (useful for isolated control sessions).
    #[arg(long)]
    temporary_projects: Option<PathBuf>,
    #[arg(long, default_value_t = 1200, value_parser = clap::value_parser!(u32).range(800..=4096))]
    width: u32,
    #[arg(long, default_value_t = 720, value_parser = clap::value_parser!(u32).range(500..=4096))]
    height: u32,
    files: Vec<PathBuf>,
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    // In the macOS app, before any thread starts: may start the app again with the bundled camera drivers' folders.
    #[cfg(all(feature = "gphoto", target_os = "macos"))]
    if let Err(e) = florastack_engine::capture::gphoto::prepare_bundled_drivers() {
        eprintln!("{}: camera control can't find its drivers: {e}", branding::DISPLAY_NAME);
    }
    let level = std::env::var("FLORASTACK_LOG").ok().and_then(|l| l.parse::<LevelFilter>().ok()).unwrap_or(LevelFilter::WARN);
    tracing_subscriber::fmt().with_max_level(level).with_writer(std::io::stderr).init();
    let args = Arguments::parse();
    let mut options = Options::standard(args.files);
    if let Some(folder) = args.temporary_projects {
        options.engine.temporary_projects = Some(folder);
    }
    let result = if args.control {
        let headless = args.headless.then_some(([args.width, args.height], args.language));
        control_run(options, args.control_port, args.control_token_file.as_deref(), args.control_access, headless)
    } else {
        run(options).map_err(|e| e.to_string())
    };
    // No GPU work may be in flight when the process ends.
    #[cfg(not(target_arch = "wasm32"))]
    florastack_engine::end_gpu_work(std::time::Duration::from_secs(2));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {e}", branding::DISPLAY_NAME);
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn control_run(
    options: Options,
    port: u16,
    file: Option<&std::path::Path>,
    access: florastack_engine::automation::Access,
    headless: Option<([u32; 2], Option<String>)>,
) -> Result<(), String> {
    let file = file.ok_or("--control requires --control-token-file")?;
    let token = florastack_engine::control::read_token(file).map_err(|e| e.to_string())?;
    if let Some((size, language)) = headless {
        return florastack_app::offscreen::run(options, port, token, access, size, language);
    }
    eframe::run_native(
        branding::DISPLAY_NAME,
        florastack_app::native_options(),
        Box::new(move |cc| {
            let mut app = florastack_app::FloraStackApp::new(cc, options);
            let address = app.enable_control(&cc.egui_ctx, port, token, access)?;
            eprintln!("control: {address}");
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}
