//! Command-line interface: the same engine as the GUI, for scripts and terminals.

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;

use arktimizer_core::catalog::{Catalog, Target, fmt_num};
use arktimizer_core::gpu_db::{self, GpuDb};
use arktimizer_core::hw::{self, MemoryTier};
use arktimizer_core::plan::{self, Applied, Key, Plan};
use arktimizer_core::preset::{Hw, Presets};
use arktimizer_core::{bench, cvars, game, mangohud, profile, steam, util};

#[derive(Parser)]
#[command(
    name = "arktimizer",
    version,
    about = "Arktimizer: graphics settings editor, presets, benchmarks and auto-tune for ARK: Survival Ascended.\nRun without a command to open the GUI."
)]
pub struct Cli {
    /// ASA install folder (default: found through your Steam libraries, or $ARKTIMIZER_GAME_DIR)
    #[arg(long, global = true, value_name = "DIR")]
    pub game_dir: Option<PathBuf>,
    #[command(subcommand)]
    pub cmd: Option<Cmd>,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// Open the graphical interface (the default)
    Gui {
        /// Developer aid: save a PNG of the window after it settles, then quit
        #[arg(long, value_name = "PNG")]
        screenshot: Option<PathBuf>,
        /// Page to open: overview, presets, editor, explorer, launch, bench, tune, history
        #[arg(long)]
        page: Option<String>,
        /// Category to open in the editor
        #[arg(long)]
        category: Option<String>,
        /// Open with this preset loaded and its review dialog showing
        #[arg(long, value_name = "PRESET")]
        preview: Option<String>,
        /// With --screenshot: scroll to the end of the page first
        #[arg(long)]
        scroll_end: bool,
        /// With --screenshot: scroll this far down first, 0 (top) to 1 (end)
        #[arg(long, value_name = "0..1")]
        scroll: Option<f32>,
    },
    /// Show your GPU, VRAM, CPU, RAM and power state
    Detect,
    /// Show the ASA install, build and your current graphics settings
    Game,
    /// Recommend a starting preset for this machine
    Recommend {
        #[arg(long, default_value_t = 60.0)]
        target_fps: f64,
        /// Estimate at native resolution instead of with DLSS/FSR Balanced upscaling
        #[arg(long)]
        native: bool,
    },
    /// List, inspect, preview or apply presets
    #[command(subcommand)]
    Preset(PresetCmd),
    /// Search the settings catalog
    Catalog {
        /// Category id (display, lighting, shadows, ...)
        #[arg(long)]
        category: Option<String>,
        /// Text to search in keys, labels and descriptions
        search: Option<String>,
        /// Print the whole catalog as a Markdown reference (research/SETTINGS_CATALOG.md is made with this)
        #[arg(long)]
        markdown: bool,
    },
    /// Set one setting on top of what Arktimizer has applied (key from the catalog, or any cvar in the game binary)
    Set { key: String, value: String },
    /// Return one setting to its value from before Arktimizer
    Unset { key: String },
    /// Show what Arktimizer has applied
    Status,
    /// Undo everything Arktimizer applied
    Revert,
    /// Show the game's Steam launch options (read-only)
    Launch,
    /// Benchmark setup, logging, and analysis
    #[command(subcommand)]
    Bench(BenchCmd),
    /// Console-variable names in the game binary
    #[command(subcommand)]
    Cvars(CvarsCmd),
    /// The open-source frame-generation layers (OpenFG, FrameFlux): show, install or update, remove
    #[command(subcommand)]
    Layers(LayersCmd),
    /// Send a benchmark, preset or problem to the project: writes a report folder and opens a pre-filled GitHub issue.
    /// Nothing is sent until you press Submit on GitHub.
    Share {
        #[command(subcommand)]
        what: ShareCmd,
        /// Print the link instead of opening the browser and the folder
        #[arg(long, global = true)]
        print: bool,
    },
}

#[derive(Subcommand)]
pub enum ShareCmd {
    /// A benchmark capture: its results, the settings it measured and your hardware (default: the newest capture)
    Bench { log: Option<PathBuf> },
    /// One of your saved presets, by name
    Preset { name: String },
    /// A problem report with your system details filled in
    Bug,
}

#[derive(Subcommand)]
pub enum LayersCmd {
    /// Show whether OpenFG and FrameFlux are installed
    List,
    /// Install a layer for your user, or update it: openfg (built from source) or frameflux (prebuilt)
    Install { layer: String },
    /// Remove a layer installed by Arktimizer or Steamtimizer
    Remove { layer: String },
}

#[derive(Subcommand)]
pub enum PresetCmd {
    /// List presets
    List,
    /// Show what a preset sets on this machine
    Show {
        id: String,
        #[command(flatten)]
        tune: TuneArgs,
    },
    /// Preview what applying a preset would change (writes nothing)
    Diff {
        id: String,
        #[command(flatten)]
        tune: TuneArgs,
    },
    /// Apply a preset (backs up both files first; the game must be closed)
    Apply {
        id: String,
        #[command(flatten)]
        tune: TuneArgs,
    },
    /// List a preset's fine-tune dimensions, their levels and the estimated cost of each
    Tune { id: String },
    /// Save what Arktimizer has applied now as your own preset
    Save { name: String },
}

/// Fine-tuning on top of a ladder preset.
#[derive(clap::Args, Debug, Default)]
pub struct TuneArgs {
    /// Sub-level: low (every dimension one step down), medium (the preset as designed), medhigh (the best-value half of high), high, or a step count like -2
    #[arg(long)]
    pub sub: Option<String>,
    /// Set one dimension, e.g. --dim shadows=low --dim clouds=3 (see `preset tune <id>`)
    #[arg(long = "dim")]
    pub dims: Vec<String>,
}

#[derive(Subcommand)]
pub enum BenchCmd {
    /// Write Arktimizer's MangoHud config and print the Steam launch option for logging
    Setup {
        #[arg(long, default_value_t = 60)]
        seconds: u32,
        /// Also start a capture by itself this many seconds after the game starts (0 = hotkey only)
        #[arg(long, default_value_t = 0)]
        autostart: u32,
    },
    /// Log GPU VRAM, clocks, power and temperature every 500 ms until Ctrl+C (NVIDIA)
    Log {
        label: String,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Summarize MangoHud CSV logs (default: Arktimizer's log folder)
    Summary {
        logs: Vec<PathBuf>,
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
pub enum CvarsCmd {
    /// Report which names are compiled into ArkAscended.exe (proves the name exists, not that it works)
    Verify {
        #[arg(long)]
        exe: Option<PathBuf>,
        /// List file, one name per line (default: every Engine.ini setting in Arktimizer's catalog)
        #[arg(long)]
        list: Option<PathBuf>,
    },
    /// List every console variable in the installed binary, optionally filtered
    List { filter: Option<String> },
}

fn layers_cmd(c: LayersCmd) -> Result<()> {
    use arktimizer_core::fglayers::{self, Tool};
    let tool = |s: &str| Tool::parse(s).ok_or_else(|| anyhow::anyhow!("unknown layer \"{s}\"; one of: openfg, frameflux"));
    match c {
        LayersCmd::List => {
            for t in Tool::ALL {
                println!("{t} ({}, {})", t.license(), t.url());
                println!("  {}", fglayers::state(t).describe());
                if !fglayers::state(t).installed() {
                    println!("  install: arktimizer layers install {}  ({})", t.id(), t.how());
                }
            }
        }
        LayersCmd::Install { layer } => {
            let t = tool(&layer)?;
            let r = fglayers::install(t, "Arktimizer", &mut |s| println!("{s}…"))?;
            println!("{t} {} installed: {}", r.version, r.library.display());
        }
        LayersCmd::Remove { layer } => {
            let t = tool(&layer)?;
            if !fglayers::state(t).installed() {
                println!("{t} isn't installed.");
                return Ok(());
            }
            fglayers::uninstall(t)?;
            println!("{t} removed.");
        }
    }
    Ok(())
}

struct Ctx {
    cat: Catalog,
    presets: Presets,
}

fn ctx() -> Result<Ctx> {
    let cat = Catalog::builtin()?;
    let presets = Presets::builtin(&cat)?;
    Ok(Ctx { cat, presets })
}

pub fn run(cmd: Cmd, gd: Option<&Path>) -> Result<()> {
    match cmd {
        Cmd::Gui { .. } => unreachable!("handled by main"),
        Cmd::Detect => detect(),
        Cmd::Game => game_info(gd),
        Cmd::Recommend { target_fps, native } => recommend(gd, target_fps, native),
        Cmd::Preset(c) => preset_cmd(c, gd),
        Cmd::Catalog { category, search, markdown } => {
            if markdown { catalog_markdown() } else { catalog(category, search) }
        }
        Cmd::Set { key, value } => set(gd, &key, Some(&value)),
        Cmd::Unset { key } => set(gd, &key, None),
        Cmd::Status => status(gd),
        Cmd::Layers(c) => layers_cmd(c),
        Cmd::Revert => {
            let g = game::locate(gd)?;
            let c = ctx()?;
            if Applied::load()?.is_none() {
                println!("Arktimizer has nothing applied.");
                return Ok(());
            }
            report(plan::apply(&g, &c.cat, &Plan::default(), "revert")?);
            println!("Reverted everything Arktimizer applied.");
            Ok(())
        }
        Cmd::Launch => {
            let opts = steam::launch_options();
            if opts.is_empty() {
                println!("No Steam launch options found for ARK (Steam userdata not found, or ARK never started).");
            }
            for (id, o) in opts {
                println!("Steam account {id}: {}", if o.is_empty() { "(empty)".into() } else { o });
            }
            Ok(())
        }
        Cmd::Bench(BenchCmd::Setup { seconds, autostart }) => bench_setup(seconds, autostart),
        Cmd::Bench(BenchCmd::Log { label, out_dir }) => bench_log(&label, out_dir),
        Cmd::Bench(BenchCmd::Summary { logs, gpu }) => {
            let logs = if logs.is_empty() {
                mangohud::list_logs(&mangohud::log_dir()).into_iter().map(|l| l.path).collect()
            } else {
                logs
            };
            if logs.is_empty() {
                bail!("no logs given and none in {}", mangohud::log_dir().display());
            }
            bench::summary(&logs, gpu.as_deref())
        }
        Cmd::Bench(BenchCmd::Compare { base, test }) => bench::compare(&base, &test),
        Cmd::Share { what, print } => share(what, print, gd),
        Cmd::Cvars(CvarsCmd::Verify { exe, list }) => cvars_verify(gd, exe, list),
        Cmd::Cvars(CvarsCmd::List { filter }) => {
            let g = game::locate(gd)?;
            let (names, ver) = cvars::cached_names(&g.exe())?;
            let f = filter.map(|f| f.to_ascii_lowercase());
            let shown: Vec<&String> = names.iter().filter(|n| f.as_ref().is_none_or(|f| n.to_ascii_lowercase().contains(f))).collect();
            for n in &shown {
                println!("{n}");
            }
            eprintln!("{} of {} names (engine {})", shown.len(), names.len(), ver.unwrap_or_else(|| "unknown".into()));
            Ok(())
        }
    }
}

fn report(r: plan::Report) {
    for w in &r.warnings {
        println!("note: {w}");
    }
    for b in &r.backups {
        println!("backup: {}", b.display());
    }
    for w in &r.written {
        println!("wrote:  {}", w.display());
    }
    if r.written.is_empty() {
        println!("No file needed changing.");
    }
}

fn hw_for_presets() -> (hw::Hardware, Hw) {
    let h = hw::detect();
    let g = h.primary_gpu();
    let p = Hw { vram_mib: g.map(|g| g.vram_mib), nvidia: g.is_some_and(|g| g.vendor == "NVIDIA") };
    (h, p)
}

fn detect() -> Result<()> {
    let h = hw::detect();
    if h.gpus.is_empty() {
        println!("GPU:   none detected (nvidia-smi missing, or no GPU reporting VRAM)");
    }
    let db = GpuDb::builtin()?;
    for g in &h.gpus {
        let score = db.lookup(&g.name).map(|e| format!(", Arktimizer score {}", e.score)).unwrap_or_default();
        println!(
            "GPU:   {} ({}), {} MiB VRAM{}{score}",
            g.name,
            g.vendor,
            g.vram_mib,
            g.driver.as_ref().map(|d| format!(", driver {d}")).unwrap_or_default()
        );
    }
    if let Some(c) = &h.cpu {
        println!("CPU:   {c} ({} threads)", h.cpu_threads.unwrap_or(0));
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
        println!("\nVRAM tier: {}", MemoryTier::from_vram_mib(g.vram_mib).label());
    }
    Ok(())
}

fn game_info(gd: Option<&Path>) -> Result<()> {
    let g = game::locate(gd)?;
    let c = ctx()?;
    println!("Install:    {}", g.root.display());
    match &g.build_id {
        Some(b) if b == game::EVIDENCE_BUILD => println!("Build:      {b} (matches Arktimizer's evidence build)"),
        Some(b) => println!("Build:      {b} (Arktimizer's evidence is from build {}; run `cvars verify`)", game::EVIDENCE_BUILD),
        None => println!("Build:      unknown"),
    }
    println!("Engine.ini: {}", g.engine_ini().display());
    let pids = game::running_pids();
    println!("Running:    {}", if pids.is_empty() { "no".into() } else { format!("yes (pid {pids:?})") });
    let gus = g.game_user_settings();
    if gus.exists() {
        println!("\nGraphics settings (GameUserSettings.ini; only allowlisted graphics keys are read):");
        for (k, v) in game::graphics_settings(&gus, &c.cat)? {
            println!("  {k} = {v}");
        }
    }
    Ok(())
}

fn recommend(gd: Option<&Path>, target: f64, native: bool) -> Result<()> {
    let c = ctx()?;
    let (h, ph) = hw_for_presets();
    let db = GpuDb::builtin()?;
    // The player's resolution, if the game is installed and has been run once.
    let current = game::locate(gd).ok().and_then(|g| plan::current_values(&g, &c.cat).ok()).unwrap_or_default();
    let dim = |k: &str| current.get(&Key::gus(arktimizer_core::catalog::GUS_MAIN, k)).and_then(|v| v.parse::<u32>().ok());
    let (w, hgt) = (dim("ResolutionSizeX"), dim("ResolutionSizeY"));
    let (factor, basis) = if native {
        let (w, hgt) = (w.filter(|v| *v >= 320).unwrap_or(1920), hgt.filter(|v| *v >= 320).unwrap_or(1080));
        (gpu_db::resolution_factor(w, hgt), format!("{w}×{hgt} native"))
    } else {
        gpu_db::upscaled_basis(w, hgt)
    };
    let mut r = gpu_db::recommend(&db, &c.presets, &h, target, factor, &arktimizer_core::measured::load(&c.presets));
    let nvidia = ph.nvidia;
    r.notes.extend(arktimizer_core::measured::menu_notes(|k| current.get(&Key::gus(arktimizer_core::catalog::GUS_MAIN, k)).or_else(|| current.get(&Key::gus("Startup", k))).cloned(), nvidia));
    let p = c.presets.get(&r.preset_id).context("preset")?;
    println!("Starting point for {target:.0} fps: {} ({})", p.name, p.tag);
    println!("{}", p.summary);
    if !r.estimates.is_empty() {
        if r.estimates.iter().any(|e| e.source != gpu_db::Source::Table) {
            println!("\nFrom your own captures, at your current resolution, upscaler and frame generation:");
        } else {
            println!("\nRough estimate at {basis} (benchmark to confirm):");
        }
        for e in &r.estimates {
            let src = match e.source {
                gpu_db::Source::Measured(n) => format!("measured, {n} capture{}", if n == 1 { "" } else { "s" }),
                gpu_db::Source::Scaled => "scaled from your captures".into(),
                gpu_db::Source::Table => "GPU table".into(),
            };
            println!("  {:<11} ~{:>3.0} fps   {src}", e.preset_id, e.fps);
        }
    }
    for n in &r.notes {
        println!("\n- {n}");
    }
    println!("\nPreview: arktimizer preset diff {}\nApply:   arktimizer preset apply {}", p.id, p.id);
    Ok(())
}

/// A preset id, or a legacy profile name (profiles/*.ini), as a plan.
fn preset_plan_tuned(c: &Ctx, id: &str, h: Hw, t: &TuneArgs) -> Result<(Plan, String)> {
    if let Some(p) = c.presets.get(id) {
        if t.sub.is_none() && t.dims.is_empty() {
            return Ok((c.presets.resolve(&c.cat, p, h), p.name.clone()));
        }
        let tuning = arktimizer_core::tuning::Tuning::builtin(&c.cat)?;
        let levels = tuning.parse_levels(&p.id, t.sub.as_deref(), &t.dims)?;
        return Ok((tuning.plan_for(&c.cat, &c.presets, p, h, &levels), tuning.label(p, &levels)));
    }
    if t.sub.is_some() || !t.dims.is_empty() {
        anyhow::bail!("fine-tuning works on the ladder presets only");
    }
    let (mine, _) = arktimizer_core::userpreset::list(&c.cat);
    if let Some(u) = mine.into_iter().find(|u| u.name.eq_ignore_ascii_case(id)) {
        return Ok((u.plan, u.name));
    }
    let prof = profile::load(id).with_context(|| format!("no preset, saved preset or profile named {id}"))?;
    let mut plan = Plan::default();
    for s in prof.settings {
        plan.set(Key::engine(&s.key), s.value);
    }
    Ok((plan, prof.name))
}

fn print_changes(changes: &[plan::Change]) {
    if changes.is_empty() {
        println!("No changes.");
        return;
    }
    println!("| file | key | now | after |\n|---|---|---|---|");
    for ch in changes {
        println!(
            "| {} | {} | {} | {} |",
            ch.key.file.file_name(),
            ch.key.name,
            ch.before.as_deref().unwrap_or("(not set)"),
            ch.after.as_deref().unwrap_or("(not set)")
        );
    }
}

fn preset_cmd(cmd: PresetCmd, gd: Option<&Path>) -> Result<()> {
    let c = ctx()?;
    let (_, h) = hw_for_presets();
    match cmd {
        PresetCmd::List => {
            println!("| id | name | tag | ladder | needs VRAM |\n|---|---|---|---|---|");
            for p in &c.presets.presets {
                let v = if p.min_vram_mib > 0 { format!("{} GB", arktimizer_core::hw::nominal_gb(p.min_vram_mib)) } else { "-".into() };
                println!("| {} | {} | {} | {} | {v} |", p.id, p.name, p.tag, if p.ladder { "yes" } else { "no" });
            }
            for p in profile::builtin() {
                println!("| {} | {} | legacy profile | no | {} |", p.name, p.name, p.memory_tier.label());
            }
            let (mine, bad) = arktimizer_core::userpreset::list(&c.cat);
            for u in mine {
                println!("| \"{}\" | {} | yours, {} settings | no | - |", u.name, u.name, u.plan.len());
            }
            for b in bad {
                eprintln!("skipped {b}");
            }
            Ok(())
        }
        PresetCmd::Save { name } => {
            let plan = plan::Applied::load()?.map(|a| a.plan()).unwrap_or_default();
            let path = arktimizer_core::userpreset::save(&name, "", &plan, &c.cat)?;
            println!("Saved {} settings as \"{name}\": {}", plan.len(), path.display());
            Ok(())
        }
        PresetCmd::Tune { id } => {
            let p = c.presets.get(&id).with_context(|| format!("no preset {id}"))?;
            let tuning = arktimizer_core::tuning::Tuning::builtin(&c.cat)?;
            let base = tuning.base_levels(&p.id);
            println!("Fine-tune dimensions for {} (▶ = the preset as designed; cost in Potato-frame units):\n", p.name);
            for d in &tuning.dims {
                println!("{} ({})  {}", d.name, d.id, d.desc);
                for (i, l) in d.levels.iter().enumerate() {
                    let mark = if base[&d.id] == i { "▶" } else { " " };
                    let dc = l.cost - d.levels[base[&d.id]].cost;
                    println!("  {mark} {i} {:<40} {:+.2}", l.name, dc);
                }
                println!();
            }
            for s in ["low", "medhigh", "high"] {
                let lv = tuning.sub_levels(&p.id, s).expect("known sub-level");
                println!("Sub-level {s}: {:+.2} ({})", tuning.cost_delta(&p.id, &lv), tuning.describe(&p.id, &lv));
            }
            println!("\nExample: arktimizer preset diff {} --sub high --dim lighting=off", p.id);
            Ok(())
        }
        PresetCmd::Show { id, tune } => {
            let (plan, name) = preset_plan_tuned(&c, &id, h, &tune)?;
            println!("{name} on this machine ({} settings):", plan.len());
            for (k, v) in &plan.values {
                let label = match k.file {
                    plan::FileKind::Engine => c.cat.engine(&k.name).map(|s| s.label.clone()),
                    plan::FileKind::Gus => c.cat.gus(&k.name).map(|s| s.label.clone()),
                };
                println!("  {:<22} {:<48} = {v}", k.file.file_name(), format!("{} ({})", k.name, label.unwrap_or_default()));
            }
            Ok(())
        }
        PresetCmd::Diff { id, tune } => {
            let g = game::locate(gd)?;
            let (plan, name) = preset_plan_tuned(&c, &id, h, &tune)?;
            let (changes, warnings) = plan::preview(&g, &plan)?;
            println!("Preview of {name}:\n");
            print_changes(&changes);
            for w in warnings {
                println!("note: {w}");
            }
            Ok(())
        }
        PresetCmd::Apply { id, tune } => {
            let g = game::locate(gd)?;
            let (plan, name) = preset_plan_tuned(&c, &id, h, &tune)?;
            let (changes, _) = plan::preview(&g, &plan)?;
            print_changes(&changes);
            report(plan::apply(&g, &c.cat, &plan, &name)?);
            println!("Applied {name}. Undo: arktimizer revert");
            Ok(())
        }
    }
}

fn catalog(category: Option<String>, search: Option<String>) -> Result<()> {
    let c = ctx()?;
    let q = search.map(|s| s.to_ascii_lowercase());
    for s in &c.cat.settings {
        if category.as_ref().is_some_and(|cat| &s.category != cat) {
            continue;
        }
        if let Some(q) = &q {
            let hay = format!("{} {} {}", s.key, s.label, s.desc).to_ascii_lowercase();
            if !hay.contains(q) {
                continue;
            }
        }
        let range = match (s.min, s.max) {
            (Some(a), Some(b)) => format!(" [{}..{}]", fmt_num(a), fmt_num(b)),
            _ => String::new(),
        };
        let opts = if s.options.is_empty() {
            String::new()
        } else {
            format!(" {{{}}}", s.options.iter().map(|(v, l)| format!("{v}={l}")).collect::<Vec<_>>().join(", "))
        };
        println!(
            "{} [{}] {}  ({:?}{range}{opts}; cost {}/3, VRAM {}/3, visual {}/3; {}){}",
            s.key,
            s.target.label(),
            s.label,
            s.kind,
            s.perf,
            s.vram,
            s.visual,
            s.evidence,
            if s.myth { " MYTH" } else { "" }
        );
        println!("    {}", s.desc);
    }
    Ok(())
}

fn catalog_markdown() -> Result<()> {
    use arktimizer_core::catalog::CATEGORIES;
    let cat = Catalog::builtin()?;
    let cell = |t: &str| t.replace('|', "\\|").replace('\n', " ");
    let ev = |e: &str| {
        e.split('+')
            .map(|p| match p {
                "binary" | "asa" => "in ASA binary",
                "ue" => "UE5 docs",
                "proton" => "Proton docs",
                "community" => "players",
                "absent" => "absent from binary",
                o => o,
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let values = |s: &arktimizer_core::catalog::Setting| -> String {
        if !s.options.is_empty() {
            return s.options.iter().map(|(v, l)| format!("{v} {l}")).collect::<Vec<_>>().join(" · ");
        }
        match (s.min, s.max) {
            (Some(a), Some(b)) => format!("{}…{}", fmt_num(a), fmt_num(b)),
            _ => format!("{:?}", s.kind).to_ascii_lowercase(),
        }
    };
    println!("# Arktimizer settings catalog\n");
    println!("Generated by `arktimizer catalog --markdown` from `app/core/data/*.toml`. Do not edit by hand.\n");
    println!("Every Engine.ini name below is checked against ASA's own binary by the test `engine_names_exist_in_local_binary`");
    println!("(build 26821536, engine 5.8.3). Cost, VRAM and Look are 0-3 estimates; measure on your own machine.\n");
    let n = |t: Target| cat.settings.iter().filter(|s| s.target == t).count();
    println!(
        "{} Engine.ini console variables · {} GameUserSettings.ini keys · {} launch arguments · {} environment variables and wrappers\n",
        cat.settings.iter().filter(|s| matches!(s.target, Target::Engine)).count(),
        cat.settings.iter().filter(|s| matches!(s.target, Target::Gus(_))).count(),
        n(Target::Launch),
        n(Target::Env)
    );
    for c in CATEGORIES {
        let rows: Vec<_> = cat.ini_settings().filter(|s| s.category == c.id).collect();
        if rows.is_empty() {
            continue;
        }
        println!("## {}\n\n{}\n", c.label, c.blurb);
        println!("| Setting | Key | File | Values | Cost | VRAM | Look | Evidence | What it does |");
        println!("|---|---|---|---|---|---|---|---|---|");
        for s in rows {
            let mut desc = cell(&s.desc);
            if let Some(w) = &s.warn {
                desc.push_str(&format!(" **Warning:** {}", cell(w)));
            }
            println!(
                "| {}{} | `{}` | {} | {} | {} | {} | {} | {} | {} |",
                cell(&s.label),
                if s.advanced { " (adv.)" } else { "" },
                s.key,
                s.target.label(),
                cell(&values(s)),
                s.perf,
                s.vram,
                s.visual,
                ev(&s.evidence),
                desc
            );
        }
        println!();
    }
    for (title, t) in [("Launch arguments", Target::Launch), ("Linux, Proton and driver environment", Target::Env)] {
        println!("## {title}\n");
        println!("| Setting | Key | Values | Evidence | What it does |");
        println!("|---|---|---|---|---|");
        for s in cat.settings.iter().filter(|s| s.target == t) {
            let label = if s.myth { format!("**Myth:** {}", cell(&s.label)) } else { cell(&s.label) };
            let gpu = s.gpu.as_deref().filter(|g| *g != "any").map(|g| format!(" ({g} only)")).unwrap_or_default();
            println!("| {label}{gpu} | `{}` | {} | {} | {} |", s.key, cell(&values(s)), ev(&s.evidence), cell(&s.desc));
        }
        println!();
    }
    Ok(())
}

fn set(gd: Option<&Path>, key: &str, value: Option<&str>) -> Result<()> {
    let g = game::locate(gd)?;
    let c = ctx()?;
    let mut plan = Applied::load()?.map(|a| a.plan()).unwrap_or_default();
    let k = if let Some(s) = c.cat.gus(key) {
        Key::gus(s.section(), &s.key)
    } else if let Some(s) = c.cat.engine(key) {
        Key::engine(&s.key)
    } else if c.cat.settings.iter().any(|s| s.key.eq_ignore_ascii_case(key) && !s.target.is_ini()) {
        bail!("{key} is a launch option or environment variable: use the GUI's Launch page or Steam's launch options");
    } else if !arktimizer_core::cvars::is_cvar_shaped(key) {
        bail!("{key} is not a console variable, and not one of the graphics keys Arktimizer may change in GameUserSettings.ini");
    } else {
        let (names, _) = cvars::cached_names(&g.exe())?;
        let Some(n) = names.iter().find(|n| n.eq_ignore_ascii_case(key)) else {
            bail!("{key} is neither in Arktimizer's catalog nor in this game's binary");
        };
        println!("note: {n} is not in Arktimizer's catalog; it exists in the game binary, but Arktimizer has no evidence it does anything.");
        Key::engine(n)
    };
    match value {
        Some(v) => {
            let v = match c.cat.settings.iter().find(|s| s.key == k.name && s.target.is_ini()) {
                Some(s) => s.validate(v)?,
                None => v.trim().to_string(),
            };
            plan.set(k, v);
        }
        None => {
            if plan.remove(&k).is_none() {
                println!("{key} is not set by Arktimizer.");
                return Ok(());
            }
        }
    }
    let label = Applied::load()?.map(|a| a.label).filter(|l| !l.is_empty()).unwrap_or_else(|| "custom".into());
    let label = if label.ends_with("(edited)") || label == "custom" { label } else { format!("{label} (edited)") };
    report(plan::apply(&g, &c.cat, &plan, &label)?);
    Ok(())
}

fn status(gd: Option<&Path>) -> Result<()> {
    let g = game::locate(gd)?;
    let Some(a) = Applied::load()? else {
        println!("Arktimizer has nothing applied to {}.", g.root.display());
        return Ok(());
    };
    let docs = plan::Docs::read(&g)?;
    println!("Applied: {} at {} ({} settings)", a.label, a.applied_at, a.entries.len());
    for e in &a.entries {
        let now = docs.get(&e.key);
        let flag = if now.as_deref() == Some(e.value.as_str()) { "" } else { "  <- changed since (by you or the game)" };
        println!(
            "  {:<20} {} = {} (was {}){flag}",
            e.key.file.file_name(),
            e.key.name,
            e.value,
            e.previous.as_deref().unwrap_or("not set")
        );
    }
    Ok(())
}

fn bench_setup(seconds: u32, autostart: u32) -> Result<()> {
    let conf = mangohud::write_config(seconds, autostart)?;
    if !mangohud::mangohud_installed() {
        println!("Warning: MangoHud does not seem to be installed (Arch: pacman -S mangohud).\n");
    }
    let mut l = steam::LaunchLine::default();
    for (k, v) in mangohud::launch_env() {
        l.set_env(&k, Some(&v));
    }
    println!("Wrote {}\n", conf.display());
    println!("Steam -> ARK: Survival Ascended -> Properties -> Launch Options. Add before %command%:\n");
    println!("{}\n", l.render());
    println!("In game press Left Shift + F2: MangoHud logs {seconds} s and stops by itself.");
    println!("Logs: {}", mangohud::log_dir().display());
    Ok(())
}

fn bench_log(label: &str, out_dir: Option<PathBuf>) -> Result<()> {
    if label.is_empty() || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        bail!("label may only contain letters, digits, '_' and '-'");
    }
    let dir = out_dir.unwrap_or_else(|| mangohud::bench_dir().join("gpu"));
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
    if !status.success() && status.code().is_some() {
        bail!("nvidia-smi exited with {status}");
    }
    Ok(())
}

fn cvars_verify(gd: Option<&Path>, exe: Option<PathBuf>, list: Option<PathBuf>) -> Result<()> {
    let (exe, build_id) = match exe {
        Some(e) => (e, None),
        None => {
            let g = game::locate(gd)?;
            (g.exe(), g.build_id.clone())
        }
    };
    let names: Vec<String> = match list {
        Some(l) => cvars::read_list(&l)?,
        None => ctx()?.cat.settings.iter().filter(|s| s.target == Target::Engine).map(|s| s.key.clone()).collect(),
    };
    eprintln!("Scanning {} ...", exe.display());
    let s = cvars::scan(&exe)?;
    let missing = cvars::report(&exe, &names, &s, build_id.as_deref());
    if !missing.is_empty() {
        std::process::exit(2);
    }
    Ok(())
}

fn share(what: ShareCmd, print: bool, gd: Option<&Path>) -> Result<()> {
    use arktimizer_core::share;
    let c = ctx()?;
    let hw = hw::detect();
    let g = game::locate(gd).ok();
    let report = match what {
        ShareCmd::Bench { log } => {
            let log = match log {
                Some(l) => l,
                None => mangohud::list_logs(&mangohud::log_dir())
                    .into_iter()
                    .next()
                    .map(|l| l.path)
                    .with_context(|| format!("no benchmark captures in {}", mangohud::log_dir().display()))?,
            };
            let tuning = arktimizer_core::tuning::Tuning::builtin(&c.cat)?;
            let gpu = hw.primary_gpu();
            let preset_hw = Hw { vram_mib: gpu.map(|g| g.vram_mib), nvidia: gpu.is_some_and(|g| g.vendor == "NVIDIA") };
            share::benchmark(&share::BenchInput {
                log: &log,
                cat: &c.cat,
                presets: &c.presets,
                tuning: &tuning,
                preset_hw,
                hw: &hw,
                game: g.as_ref(),
            })?
        }
        ShareCmd::Preset { name } => {
            let (mine, _) = arktimizer_core::userpreset::list(&c.cat);
            let u = mine.iter().find(|u| u.name.eq_ignore_ascii_case(&name)).with_context(|| {
                let names: Vec<&str> = mine.iter().map(|u| u.name.as_str()).collect();
                format!("no saved preset named \"{name}\" (yours: {})", if names.is_empty() { "none".into() } else { names.join(", ") })
            })?;
            share::preset(u, &hw, g.as_ref())?
        }
        ShareCmd::Bug => share::bug(&hw, g.as_ref()),
    };
    let w = report.write()?;
    println!("Report folder: {}", w.folder.display());
    for (_, name) in &report.files {
        println!("  attach: {name}");
    }
    if !w.left_out.is_empty() {
        println!("Too long for the link (paste from report.md): {}", w.left_out.join(", "));
    }
    if print {
        println!("\n{}", w.url);
    } else {
        let _ = util::open(w.folder.as_os_str());
        util::open_url(&w.url).context("opening the browser (run again with --print to get the link)")?;
        println!("Opened the issue form in your browser. Check it, drag the files above into it, then press Submit.");
    }
    Ok(())
}
