//! `fo`: the Fidelity Optimizer companion tool for ARK: Survival Ascended (Linux + Proton first).
//!
//! It works only outside the game process: it reads your hardware, analyses benchmark logs, checks cvar names
//! against the game binary, and applies or reverts FO profiles in Engine.ini (with backups). It never injects
//! anything into the game, never touches the game binary, and never reads or prints passwords or server addresses.

mod bench;
mod cvars;
mod engine;
mod game;
mod hw;
mod ini;
mod profile;
mod util;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;

use hw::MemoryTier;
use profile::{PerfTier, Profile, SECTION, Status};

#[derive(Parser)]
#[command(name = "fo", version, about = "Fidelity Optimizer companion for ARK: Survival Ascended", long_about = None)]
struct Cli {
    /// ASA install folder (default: found through your Steam libraries, or $FO_GAME_DIR)
    #[arg(long, global = true, value_name = "DIR")]
    game_dir: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show your GPU, VRAM, CPU, RAM and power state, and the FO memory tier they map to
    Detect,
    /// Show the ASA install, build, config paths, and your current graphics menu settings
    Game,
    /// Pick the profile that fits this machine
    Recommend {
        /// How much to favor frame rate over looks
        #[arg(long, value_enum, default_value = "balanced")]
        perf: PerfTier,
    },
    /// List or inspect FO profiles
    #[command(subcommand)]
    Profile(ProfileCmd),
    /// Apply, preview or revert an FO profile in Engine.ini
    #[command(subcommand)]
    Ini(IniCmd),
    /// Benchmark setup, logging, and analysis
    #[command(subcommand)]
    Bench(BenchCmd),
    /// Check console-variable names against the game binary
    #[command(subcommand)]
    Cvars(CvarsCmd),
}

#[derive(Subcommand)]
enum ProfileCmd {
    /// List built-in profiles
    List,
    /// Show a profile's settings and why each one is there
    Show { profile: String },
}

#[derive(Subcommand)]
enum IniCmd {
    /// Show Engine.ini's [SystemSettings] and whether an FO profile is applied
    Status,
    /// Preview what `apply` would change (writes nothing)
    Diff { profile: String },
    /// Apply a profile (backs up Engine.ini first; the game must be closed)
    Apply {
        profile: String,
        /// Skip checking the profile's cvar names against the game binary
        #[arg(long)]
        skip_verify: bool,
    },
    /// Undo the applied profile and restore your previous values
    Revert,
}

#[derive(Subcommand)]
enum BenchCmd {
    /// Print the Steam launch option that turns on FO's MangoHud logging
    Setup,
    /// Log GPU VRAM, clocks, power and temperature every 500 ms until Ctrl+C
    Log {
        /// Label for the file name, e.g. session01
        label: String,
        /// Output folder (default: benchmarks/RESULTS/raw in the FO repo)
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Summarize MangoHud CSV logs (repeat runs of one test)
    Summary {
        #[arg(required = true)]
        logs: Vec<PathBuf>,
        /// nvidia-smi CSV from `fo bench log`
        #[arg(long)]
        gpu: Option<PathBuf>,
    },
    /// Compare baseline runs with test runs and say whether the change beats run-to-run noise
    Compare {
        #[arg(long, num_args = 1.., required = true)]
        base: Vec<PathBuf>,
        #[arg(long, num_args = 1.., required = true)]
        test: Vec<PathBuf>,
    },
}

#[derive(Subcommand)]
enum CvarsCmd {
    /// Report which cvar names are compiled into ArkAscended.exe (proves the name exists, not that it works)
    Verify {
        /// Game binary (default: the located install's ArkAscended.exe)
        #[arg(long)]
        exe: Option<PathBuf>,
        /// List file, one name per line (default: tools/cvar_candidates.txt)
        #[arg(long, conflicts_with = "profile")]
        list: Option<PathBuf>,
        /// Check a profile's cvars instead of a list
        #[arg(long)]
        profile: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    let gd = cli.game_dir.as_deref();
    match cli.cmd {
        Cmd::Detect => detect(),
        Cmd::Game => game_info(gd),
        Cmd::Recommend { perf } => recommend(perf),
        Cmd::Profile(ProfileCmd::List) => profile_list(),
        Cmd::Profile(ProfileCmd::Show { profile }) => profile_show(&profile::load(&profile)?),
        Cmd::Ini(c) => ini_cmd(c, gd),
        Cmd::Bench(BenchCmd::Setup) => bench_setup(),
        Cmd::Bench(BenchCmd::Log { label, out_dir }) => bench_log(&label, out_dir),
        Cmd::Bench(BenchCmd::Summary { logs, gpu }) => bench::summary(&logs, gpu.as_deref()),
        Cmd::Bench(BenchCmd::Compare { base, test }) => bench::compare(&base, &test),
        Cmd::Cvars(CvarsCmd::Verify { exe, list, profile }) => cvars_verify(gd, exe, list, profile),
    }
}

// ---------------------------------------------------------------- detect / game / recommend

fn detect() -> Result<()> {
    let h = hw::detect();
    if h.gpus.is_empty() {
        println!("GPU:   none detected (nvidia-smi missing or failed). FO targets NVIDIA GPUs.");
    }
    for g in &h.gpus {
        println!(
            "GPU:   {} ({}), {} MiB VRAM{}",
            g.name,
            g.vendor,
            g.vram_mib,
            g.driver.as_ref().map(|d| format!(", driver {d}")).unwrap_or_default()
        );
    }
    if let Some(c) = &h.cpu {
        println!("CPU:   {c}");
    }
    if let Some(r) = h.ram_mib {
        println!("RAM:   {:.1} GiB", r as f64 / 1024.0);
    }
    if h.has_battery {
        let power = match h.on_ac {
            Some(true) => "on AC power",
            Some(false) => "ON BATTERY: plug in before benchmarking or playing",
            None => "power source unknown",
        };
        println!("Power: laptop, {power}");
    }
    if let Some(g) = h.primary_gpu() {
        let tier = MemoryTier::from_vram_mib(g.vram_mib);
        println!("\nFO memory tier: {}", tier.label());
        if g.vram_mib < 3584 {
            println!("Note: under 3.5 GB of VRAM is below ASA's minimum; FO's 4GB profiles are the closest fit but are not tested there.");
        }
        if g.vendor == "NVIDIA" && g.name.contains("RTX") {
            println!("Tip: your RTX GPU supports DLSS Super Resolution. Compare it with FSR at the same internal resolution.");
        }
    }
    Ok(())
}

fn game_info(gd: Option<&Path>) -> Result<()> {
    let g = game::locate(gd)?;
    println!("Install:    {}", g.root.display());
    match &g.build_id {
        Some(b) if b == game::EVIDENCE_BUILD => println!("Build:      {b} (matches FO's cvar evidence)"),
        Some(b) => println!(
            "Build:      {b} (FO's cvar evidence is from build {}; re-run `fo cvars verify` after updates)",
            game::EVIDENCE_BUILD
        ),
        None => println!("Build:      unknown (no Steam app manifest found)"),
    }
    println!("Engine.ini: {}", g.engine_ini().display());
    let pids = game::running_pids();
    println!("Running:    {}", if pids.is_empty() { "no".into() } else { format!("yes (pid {pids:?})") });
    let gus = g.game_user_settings();
    if gus.exists() {
        println!("\nGraphics menu settings (GameUserSettings.ini; only graphics keys are read):");
        for (k, v) in game::graphics_settings(&gus)? {
            println!("  {k} = {v}");
        }
    }
    Ok(())
}

fn recommend(perf: PerfTier) -> Result<()> {
    let h = hw::detect();
    let gpu = h.primary_gpu().context("no GPU detected; cannot pick a memory tier (FO targets NVIDIA, which needs nvidia-smi)")?;
    let tier = MemoryTier::from_vram_mib(gpu.vram_mib);
    println!("{} with {} MiB → memory tier {}, performance tier {}", gpu.name, gpu.vram_mib, tier.label(), perf.label());
    let all = profile::builtin();
    let mut fits: Vec<&Profile> = all.iter().filter(|p| p.memory_tier == tier).collect();
    // measured beats provisional; an exact performance tier beats a neighbour
    fits.sort_by_key(|p| (p.status != Status::Measured, p.perf_tier != perf));
    match fits.first() {
        None => println!("\nNo FO profile for {} yet. FO only ships values it has measured on that tier.", tier.label()),
        Some(p) => {
            println!("\nRecommended: {}  ({})", p.name, p.summary);
            if p.perf_tier != perf {
                println!("Closest match: no {} profile for {} yet; this one is {}.", perf.label(), tier.label(), p.perf_tier.label());
            }
            if p.status == Status::Provisional {
                println!("Status: PROVISIONAL, a starting point to test, not a measured result.");
                println!("To make it measured: run benchmarks/SESSION_01_PLAN.md, then `fo bench compare`.");
            }
            println!("\nPreview:  fo ini diff {}\nApply:    fo ini apply {}\nUndo:     fo ini revert", p.name, p.name);
        }
    }
    if h.has_battery && h.on_ac == Some(false) {
        println!("\nYou are on battery. Laptop GPUs lose a lot of performance unplugged.");
    }
    Ok(())
}

// ---------------------------------------------------------------- profiles

fn status_label(s: Status) -> &'static str {
    match s {
        Status::Provisional => "provisional (not benchmarked)",
        Status::Measured => "measured",
    }
}

fn profile_list() -> Result<()> {
    println!("| profile | memory tier | performance tier | status | settings |");
    println!("|---|---|---|---|---|");
    for p in profile::builtin() {
        println!("| {} | {} | {} | {} | {} |", p.name, p.memory_tier.label(), p.perf_tier.label(), status_label(p.status), p.settings.len());
    }
    Ok(())
}

fn profile_show(p: &Profile) -> Result<()> {
    println!("{}: {} / {}, {}", p.name, p.memory_tier.label(), p.perf_tier.label(), status_label(p.status));
    if !p.summary.is_empty() {
        println!("{}", p.summary);
    }
    println!();
    for s in &p.settings {
        println!("{} = {}", s.key, s.value);
        if !s.note.is_empty() {
            println!("    {}", s.note);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- Engine.ini

fn fmt_opt(v: &Option<String>) -> String {
    v.clone().unwrap_or_else(|| "(not set)".into())
}

fn print_diff(changes: &[(String, Option<String>, Option<String>)]) {
    if changes.is_empty() {
        println!("No changes: Engine.ini already has these values.");
        return;
    }
    println!("| [{SECTION}] key | now | after |");
    println!("|---|---|---|");
    for (k, b, a) in changes {
        println!("| {k} | {} | {} |", fmt_opt(b), fmt_opt(a));
    }
}

/// Fails if the profile names a cvar the game binary doesn't contain.
fn verify_profile_against_game(p: &Profile, g: &game::Game) -> Result<()> {
    let exe = g.exe();
    if !exe.exists() {
        bail!("cannot verify cvar names: {} not found (use --skip-verify to apply anyway)", exe.display());
    }
    let s = cvars::scan(&exe)?;
    let missing: Vec<&str> = p.settings.iter().filter(|x| !s.has(&x.key)).map(|x| x.key.as_str()).collect();
    if !missing.is_empty() {
        bail!(
            "these cvars are not in this game build: {}. The profile needs updating for this build (or use --skip-verify).",
            missing.join(", ")
        );
    }
    println!("Verified: all {} cvar names exist in this game build.", p.settings.len());
    Ok(())
}

fn ini_cmd(c: IniCmd, gd: Option<&Path>) -> Result<()> {
    let g = game::locate(gd)?;
    let path = g.engine_ini();
    let applied = engine::Applied::load()?;
    if let Some(a) = &applied {
        if a.engine_ini != path {
            bail!(
                "FO's record says profile '{}' was applied to {}, not to {}. Revert it there first (fo --game-dir … ini revert).",
                a.profile,
                a.engine_ini.display(),
                path.display()
            );
        }
    }
    match c {
        IniCmd::Status => {
            println!("Engine.ini: {}", path.display());
            let doc = engine::read_or_empty(&path)?;
            let entries = doc.section_entries(SECTION);
            if entries.is_empty() {
                println!("[{SECTION}]: empty or absent");
            } else {
                println!("[{SECTION}]:");
                for (k, v) in &entries {
                    println!("  {k}={v}");
                }
            }
            match &applied {
                None => println!("\nFO profile applied: none"),
                Some(a) => {
                    println!("\nFO profile applied: {} (at {})", a.profile, a.applied_at);
                    let lost: Vec<&str> = a
                        .entries
                        .iter()
                        .filter(|e| doc.get(SECTION, &e.key).as_deref() != Some(e.value.as_str()))
                        .map(|e| e.key.as_str())
                        .collect();
                    if !lost.is_empty() {
                        println!(
                            "Warning: {} no longer hold FO's values. If you didn't edit them, the game rewrote Engine.ini (worth noting for experiment E-15).",
                            lost.join(", ")
                        );
                    }
                }
            }
            Ok(())
        }
        IniCmd::Diff { profile } => {
            let p = profile::load(&profile)?;
            let before = engine::read_or_empty(&path)?;
            let mut after = before.clone();
            if let Some(a) = &applied {
                engine::revert_in_doc(&mut after, a);
            }
            engine::apply_in_doc(&mut after, &p, &path);
            println!("Preview of `fo ini apply {}` on {}:\n", p.name, path.display());
            print_diff(&engine::diff(&before, &after));
            Ok(())
        }
        IniCmd::Apply { profile, skip_verify } => {
            let p = profile::load(&profile)?;
            game::ensure_not_running()?;
            engine::check_writable(&path)?;
            if !skip_verify {
                verify_profile_against_game(&p, &g)?;
            }
            let before = engine::read_or_empty(&path)?;
            let mut after = before.clone();
            if let Some(a) = &applied {
                for w in engine::revert_in_doc(&mut after, a) {
                    println!("note: {w}");
                }
            }
            let rec = engine::apply_in_doc(&mut after, &p, &path);
            let changes = engine::diff(&before, &after);
            print_diff(&changes);
            if changes.is_empty() && applied.as_ref().is_some_and(|a| a.profile == p.name) {
                return Ok(());
            }
            if let Some(b) = engine::backup(&path)? {
                println!("\nBackup: {}", b.display());
            }
            engine::write_atomic(&path, &after.to_bytes())?;
            engine::save_state(&rec)?;
            println!("Applied '{}' to {}.", p.name, path.display());
            if p.status == Status::Provisional {
                println!("This profile is PROVISIONAL (not benchmarked). Benchmark it against your baseline before keeping it.");
            }
            println!("Check in game: open the console and type a cvar name (e.g. {}) to see its value. Undo: fo ini revert", p.settings[0].key);
            Ok(())
        }
        IniCmd::Revert => {
            let Some(a) = applied else {
                println!("No FO profile is applied. Nothing to revert.");
                return Ok(());
            };
            game::ensure_not_running()?;
            engine::check_writable(&path)?;
            let before = engine::read_or_empty(&path)?;
            let mut after = before.clone();
            for w in engine::revert_in_doc(&mut after, &a) {
                println!("note: {w}");
            }
            print_diff(&engine::diff(&before, &after));
            if let Some(b) = engine::backup(&path)? {
                println!("\nBackup: {}", b.display());
            }
            engine::write_atomic(&path, &after.to_bytes())?;
            engine::clear_state()?;
            println!("Reverted '{}'.", a.profile);
            Ok(())
        }
    }
}

// ---------------------------------------------------------------- bench

fn repo_path(rel: &str) -> Result<PathBuf> {
    let root = util::repo_root().context("FO repository not found (run fo from inside it, or pass an explicit path)")?;
    Ok(root.join(rel))
}

fn bench_setup() -> Result<()> {
    let conf = repo_path("tools/bench/MangoHud-FO.conf")?;
    if !conf.exists() {
        bail!("{} not found", conf.display());
    }
    if Command::new("mangohud").arg("--version").output().is_err() && !Path::new("/usr/bin/mangohud").exists() {
        println!("Warning: MangoHud does not seem to be installed (pacman -S mangohud).\n");
    }
    println!("Steam → ARK: Survival Ascended → Properties → Launch Options. Keep what's there and put this before %command%:\n");
    println!("MANGOHUD_CONFIGFILE=\"{}\" mangohud %command%\n", conf.display());
    println!("In game: stand still at the test spot and press Left Shift + F2. MangoHud logs 60 s and stops by itself.");
    println!("Logs land in benchmarks/RESULTS/raw/. Run `fo bench log <label>` in a terminal at the same time for VRAM/clock/power data.");
    println!("Then: fo bench summary <logs…> --gpu <gpu.csv>   and   fo bench compare --base <…> --test <…>");
    Ok(())
}

fn bench_log(label: &str, out_dir: Option<PathBuf>) -> Result<()> {
    if label.is_empty() || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        bail!("label may only contain letters, digits, '_' and '-'");
    }
    let dir = match out_dir {
        Some(d) => d,
        None => repo_path("benchmarks/RESULTS/raw")?,
    };
    std::fs::create_dir_all(&dir)?;
    let out = dir.join(format!("{}_{label}_gpu.csv", util::utc_file_stamp()));
    let file = File::create(&out).with_context(|| format!("creating {}", out.display()))?;
    println!("Logging GPU to {} (Ctrl+C to stop)", out.display());
    let status = Command::new("nvidia-smi")
        .args([
            "--query-gpu=timestamp,memory.used,memory.total,utilization.gpu,clocks.gr,clocks.mem,power.draw,temperature.gpu,pstate,clocks_event_reasons.active",
            "--format=csv,nounits",
            "-lms",
            "500",
        ])
        .stdout(file)
        .status()
        .context("running nvidia-smi")?;
    // Ctrl+C ends nvidia-smi with a signal; that is the normal way to stop.
    if !status.success() && status.code().is_some() {
        bail!("nvidia-smi exited with {status}");
    }
    Ok(())
}

// ---------------------------------------------------------------- cvars

fn cvars_verify(gd: Option<&Path>, exe: Option<PathBuf>, list: Option<PathBuf>, profile: Option<String>) -> Result<()> {
    let build_id;
    let exe = match exe {
        Some(e) => {
            build_id = None;
            e
        }
        None => {
            let g = game::locate(gd)?;
            build_id = g.build_id.clone();
            g.exe()
        }
    };
    let names: Vec<String> = match (list, profile) {
        (_, Some(p)) => profile::load(&p)?.settings.into_iter().map(|s| s.key).collect(),
        (Some(l), None) => cvars::read_list(&l)?,
        (None, None) => cvars::read_list(&repo_path("tools/cvar_candidates.txt")?)?,
    };
    eprintln!("Scanning {} …", exe.display());
    let s = cvars::scan(&exe)?;
    cvars::report(&exe, &names, &s, build_id.as_deref());
    Ok(())
}
