//! Arktimizer for ARK: Survival Ascended: a graphics settings editor, presets, benchmarks and auto-tune.
//!
//! GUI first: run with no arguments for the window, or with a subcommand for the CLI.
//! Arktimizer works only outside the game: it edits config files (with backups), reads benchmark logs and the game binary's
//! strings. It never injects into, attaches to, or modifies the game process or its binaries.

// Windows: a GUI program, so double-clicking it opens no console window. Command-line use attaches to the terminal it was
// started from (see `attach_console`).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
mod gui;

use clap::Parser;

fn main() {
    #[cfg(windows)]
    attach_console();
    // Behave like a normal Unix tool when piped into `head` and the like: exit quietly instead of panicking.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let cli = cli::Cli::parse();
    // Renamed from Fidelity Optimizer: move its data folder once, leaving links for paths already in Steam.
    if let Some(msg) = arktimizer_core::util::migrate_state() {
        eprintln!("{msg}");
    }
    let gd = cli.game_dir.clone();
    match cli.cmd {
        None => run_gui(gui::Options { screenshot: None, page: None, category: None, preview: None, scroll: None, game_dir: gd }),
        Some(cli::Cmd::Gui { screenshot, page, category, preview, scroll_end, scroll }) => {
            let scroll = if scroll_end { Some(1.0) } else { scroll };
            run_gui(gui::Options { screenshot, page, category, preview, scroll, game_dir: gd })
        }
        Some(cmd) => {
            if let Err(e) = cli::run(cmd, gd.as_deref()) {
                eprintln!("error: {e:#}");
                std::process::exit(1);
            }
        }
    }
}

fn run_gui(opts: gui::Options) {
    if let Err(e) = gui::run(opts) {
        eprintln!("error: could not start the window: {e}");
        eprintln!("Tip: every feature is also available as a command; see `arktimizer --help`.");
        std::process::exit(1);
    }
}

/// Windows: write command-line output to the terminal Arktimizer was started from. A GUI-subsystem program gets no console of
/// its own; started by double-click there is no parent console and this does nothing.
#[cfg(windows)]
fn attach_console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
