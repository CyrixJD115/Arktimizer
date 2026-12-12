//! The iced GUI: state, messages and the application shell. Pages live in `pages/`.

mod chart;
mod pages;
pub mod style;
mod widgets;

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use iced::widget::{button, column, container, opaque, row, scrollable, space, stack, text};
use iced::{Alignment, Element, Length, Subscription, Task, Theme, window};

use arktimizer_core::autotune::{Candidate, Goal, Tuner};
use arktimizer_core::bench::{self, Metrics};
use arktimizer_core::catalog::{Catalog, Target};
use arktimizer_core::game::{self, Game};
use arktimizer_core::gpu_db::{self, GpuDb, Recommendation};
use arktimizer_core::hw::{self, Hardware};
use arktimizer_core::plan::{self, Applied, Change, Key, Plan};
use arktimizer_core::preset::{Hw, Presets};
use arktimizer_core::steam::{self, LaunchLine};
use arktimizer_core::fglayers::{self, Tool};
use arktimizer_core::{cvars, mangohud, util};

use style::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Presets,
    Editor,
    Explorer,
    Launch,
    Bench,
    Tune,
    FrameGen,
    History,
}

impl Page {
    pub const ALL: [Page; 9] = [
        Page::Overview,
        Page::Presets,
        Page::Editor,
        Page::Explorer,
        Page::FrameGen,
        Page::Launch,
        Page::Bench,
        Page::Tune,
        Page::History,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Presets => "Presets",
            Page::Editor => "Settings editor",
            Page::Explorer => "All console variables",
            Page::Launch => "Launch & Proton",
            Page::Bench => "Benchmark",
            Page::Tune => "Auto-Tune",
            Page::FrameGen => "Frame generation",
            Page::History => "Backups & history",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "Your hardware, your game, and where to start",
            Page::Presets => "From bare bones to beyond the in-game menu",
            Page::Editor => "Every documented setting, with cost, VRAM and visual impact",
            Page::Explorer => "Every console variable compiled into your copy of the game",
            Page::Launch => "Launch arguments, Proton and Linux variables, and the myths to skip",
            Page::Bench => "Measure frame rate, 1% lows, frame times and VRAM with MangoHud",
            Page::Tune => "Let Arktimizer find the best-looking settings that hold your frame-rate target",
            Page::FrameGen => "Pick a method and a multiplier: the game's own, or Lossless Scaling and open-source layers",
            Page::History => "Everything Arktimizer changed, every backup, and one-click undo",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Page::Overview => "◆",
            Page::Presets => "▤",
            Page::Editor => "≡",
            Page::Explorer => "⌕",
            Page::Launch => "▶",
            Page::Bench => "◔",
            Page::Tune => "✦",
            Page::FrameGen => "⧉",
            Page::History => "↺",
        }
    }

    fn parse(s: &str) -> Option<Page> {
        Some(match s.to_ascii_lowercase().as_str() {
            "overview" => Page::Overview,
            "presets" => Page::Presets,
            "editor" | "settings" => Page::Editor,
            "explorer" | "cvars" => Page::Explorer,
            "launch" => Page::Launch,
            "bench" | "benchmark" => Page::Bench,
            "tune" | "autotune" => Page::Tune,
            "framegen" | "fg" | "frame-generation" => Page::FrameGen,
            "history" | "backups" => Page::History,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    All,
    Engine,
    Menu,
}

/// Progress of an OpenFG / FrameFlux install or removal running in the background.
#[derive(Debug, Clone)]
pub enum ToolEvent {
    Step(String),
    /// Ok: what's installed now ("" after a removal).
    Done(Result<String, String>),
}

#[derive(Debug, Clone)]
pub enum Message {
    Nav(Page),
    Tick,
    DismissToast,
    // editor
    Category(String),
    Search(String),
    /// Jump to the editor with this setting searched.
    Find(String),
    ShowAdvanced(bool),
    ChangedOnly(bool),
    SourceFilter(Source),
    Set(Key, String),
    Unset(Key),
    TextEdit(Key, String),
    TextCommit(Key),
    DiscardDraft,
    Review,
    CloseReview,
    CloseReviewTo(Page),
    ConfirmApply,
    RevertAll,
    // presets
    SelectPreset(String),
    PresetShowAll(bool),
    TuneSub(&'static str),
    // frame generation
    FgMethod(arktimizer_core::framegen::Method),
    FgMult(u32),
    FgFlow(f64),
    FgPerf(bool),
    FgCap(bool),
    FgHud(bool),
    FgRefresh(u32),
    FgApply,
    FgUseWrapper(bool),
    FgDetect,
    /// Install (or update) / remove an open-source layer, and its progress.
    FgToolInstall(Tool),
    FgToolRemove(Tool),
    FgToolEvent(Tool, ToolEvent),
    TuneDim(String, usize),
    TuneLoad,
    LoadPreset(String),
    // explorer
    Scan,
    Scanned(Result<(Vec<String>, Option<String>), String>),
    ExplorerSearch(String),
    ExplorerPrefix(Option<&'static str>),
    ExplorerValue(String, String),
    ExplorerAdd(String),
    // launch
    EnvSet(String, Option<String>),
    Wrapper(String, bool),
    ArgSet(String, Option<String>),
    RemoveMyths,
    Reapply,
    SaveName(String),
    SaveUserPreset,
    LoadUserPreset(PathBuf),
    DeleteUserPreset(PathBuf),
    ExecCmds(String),
    ExecFromPlan,
    BenchEnv(bool),
    LoadSteam(usize),
    Copy(String),
    LaunchGame,
    // bench
    WriteMangoConfig,
    RefreshLogs,
    SelectLog(PathBuf),
    SetBase(Option<PathBuf>),
    BenchSeconds(u32),
    BenchAutostart(u32),
    BenchSetupOpen(bool),
    BenchDetailsOpen(bool),
    Notify(bool),
    TuneAutolaunch(bool),
    Open(PathBuf),
    // tune
    TuneTarget(f64),
    TuneLow(f64),
    TuneRefine(usize),
    TuneStart,
    TuneStop(bool),
    // history
    Restore(PathBuf),
    Reload,
    /// Write a report folder and open a pre-filled GitHub issue (nothing is sent until the player submits it).
    Share(ShareWhat),
    // dev
    Shot(window::Screenshot),
}

#[derive(Debug, Clone)]
pub enum ShareWhat {
    Bench(PathBuf),
    Preset(PathBuf),
    Bug,
}

pub struct Options {
    pub screenshot: Option<PathBuf>,
    pub page: Option<String>,
    pub category: Option<String>,
    pub preview: Option<String>,
    /// Screenshot mode: scroll the page to its end first.
    /// With a screenshot: how far down to scroll first (0 top, 1 end).
    pub scroll: Option<f32>,
    pub game_dir: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Info,
    Ok,
    Error,
}

pub struct Review {
    pub changes: Vec<Change>,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct LogRow {
    pub path: PathBuf,
    pub name: String,
    pub modified: SystemTime,
    pub metrics: Option<Metrics>,
    pub error: Option<String>,
    pub frametimes: Arc<Vec<f32>>,
    /// MangoHud's system row: cpu, gpu, driver, kernel, ram, cpuscheduler.
    pub system: Vec<(String, String)>,
    pub sensors: bench::Sensors,
    /// What Arktimizer recorded about the configuration this capture measured.
    pub context: Option<arktimizer_core::capture::Context>,
    /// The last Arktimizer apply before the capture, for captures without recorded details.
    pub applied_before: Option<plan::HistoryEntry>,
}

pub struct TuneSession {
    pub tuner: Tuner,
    pub ladder: Vec<(String, String, Plan)>,
    pub tuning: arktimizer_core::tuning::Tuning,
    /// The VRAM cap's scalability limits, re-applied after fine-tuning.
    pub max_sg: BTreeMap<String, u8>,
    pub before: Plan,
    pub before_label: String,
    pub step_started: SystemTime,
    pub status: String,
    pub captured_while_running: bool,
    pub error: Option<String>,
}

impl TuneSession {
    pub fn describe(&self, c: &Candidate) -> String {
        let (id, base) = (&self.ladder[c.base].0, &self.ladder[c.base].1);
        if c.upgrades.is_empty() {
            base.clone()
        } else {
            let ups: Vec<String> = c.upgrades.iter().map(|u| self.tuning.upgrade_label(id, u)).collect();
            format!("{base} + {}", ups.join(", "))
        }
    }

    fn plan_for(&self, cat: &Catalog, c: &Candidate) -> Plan {
        let (id, _, plan) = &self.ladder[c.base];
        self.tuning.candidate_plan(cat, plan, id, &c.upgrades, &self.max_sg)
    }
}

pub struct App {
    pub cat: Catalog,
    pub presets: Presets,
    pub gpu_db: GpuDb,
    pub hw: Hardware,
    pub preset_hw: Hw,
    pub game: Option<Game>,
    pub game_error: Option<String>,
    pub running: bool,
    pub page: Page,
    pub rec: Recommendation,
    /// What the estimate assumes (resolution and upscaling).
    pub rec_basis: String,

    pub current: BTreeMap<Key, String>,
    pub applied: Option<Applied>,
    pub draft: Plan,
    pub draft_label: String,
    pub review: Option<Review>,

    pub category: String,
    pub search: String,
    pub show_advanced: bool,
    pub changed_only: bool,
    pub source: Source,
    pub text_edits: HashMap<Key, String>,

    pub selected_preset: Option<String>,
    /// Presets page: the full list of what the selected preset writes.
    pub preset_all_open: bool,
    pub tuning: arktimizer_core::tuning::Tuning,
    /// Ladder preset the fine-tuner works on, and the level chosen in each dimension.
    pub tune_preset: String,
    pub tune_levels: BTreeMap<String, usize>,
    /// The player picked a preset or level in the fine-tuner; stop following the recommendation.
    pub tune_touched: bool,

    pub cvar_names: Option<Arc<Vec<String>>>,
    pub engine_version: Option<String>,
    pub scanning: bool,
    pub scan_error: Option<String>,
    pub explorer_search: String,
    pub explorer_prefix: Option<&'static str>,
    pub explorer_values: HashMap<String, String>,

    pub launch: LaunchLine,
    pub steam_options: Vec<(String, String)>,
    pub bench_env: bool,

    pub logs: Vec<LogRow>,
    log_cache: HashMap<PathBuf, LogRow>,
    pub selected_log: Option<PathBuf>,
    pub base_log: Option<PathBuf>,
    pub bench_seconds: u32,
    pub bench_autostart: u32,
    /// Benchmark page: the setup steps (open by default only until the first capture) and the selected run's details.
    pub bench_setup_open: bool,
    pub bench_details_open: bool,
    pub notify: bool,
    /// The newest complete capture already announced (so each one is announced once).
    announced_log: Option<PathBuf>,

    pub tune: Option<TuneSession>,
    pub tune_autolaunch: bool,
    pub fg: arktimizer_core::framegen::Choice,
    pub fg_installed: arktimizer_core::framegen::Installed,
    /// OpenFG / FrameFlux install state, and the install or removal running now with its latest step.
    pub fg_layers: Vec<(Tool, fglayers::State)>,
    pub fg_tool_busy: Option<(Tool, String)>,

    pub user_presets: Vec<arktimizer_core::userpreset::UserPreset>,
    pub user_preset_errors: Vec<String>,
    pub save_name: String,
    pub tune_target: f64,
    pub tune_low: f64,
    pub tune_refine: usize,

    pub backups: Vec<plan::BackupFile>,
    pub history: Vec<plan::HistoryEntry>,

    pub toast: Option<(String, ToastKind, Instant)>,
    screenshot: Option<PathBuf>,
    scroll: Option<f32>,
    ticks: u32,
}

pub fn run(opts: Options) -> iced::Result {
    let fast = opts.screenshot.is_some();
    iced::application(move || App::boot(&opts), App::update, App::view)
        .title(|app: &App| match &app.tune {
            Some(t) if !t.tuner.is_done() => "Arktimizer — Auto-Tune running".to_string(),
            _ => "Arktimizer".to_string(),
        })
        .theme(|_: &App| style::theme())
        .subscription(move |app: &App| app.subscription(fast))
        .window(iced::window::Settings {
            size: iced::Size::new(1380.0, 880.0),
            icon: iced::window::icon::from_file_data(include_bytes!("../../../../assets/arktimizer-icon-256.png"), None).ok(),
            ..Default::default()
        })
        .centered()
        .antialiasing(true)
        .run()
}

impl App {
    /// Remember the app's preferences; `rewrite_config` also refreshes Arktimizer's MangoHud config if it exists.
    fn save_prefs(&mut self, rewrite_config: bool) {
        let p = arktimizer_core::prefs::Prefs {
            bench_seconds: self.bench_seconds,
            bench_autostart: self.bench_autostart,
            tune_target: self.tune_target,
            tune_low: self.tune_low,
            tune_refine: self.tune_refine,
            tune_autolaunch: self.tune_autolaunch,
            notify: self.notify,
            framegen: self.fg.clone(),
        };
        if let Err(e) = p.save() {
            self.toast(format!("Could not save preferences: {e:#}"), ToastKind::Error);
        }
        if rewrite_config
            && mangohud::config_path().exists()
            && let Err(e) = mangohud::write_config(self.bench_seconds, self.bench_autostart)
        {
            self.toast(format!("{e:#}"), ToastKind::Error);
        }
    }

    /// Announce a capture that just finished (desktop notification), once per capture.
    /// Whether ARK's Steam launch options already run Arktimizer's launch wrapper.
    pub fn steam_uses_wrapper(&self) -> bool {
        self.steam_options
            .iter()
            .any(|(_, o)| arktimizer_core::steam::LaunchLine::parse(o).wrappers.iter().any(|w| arktimizer_core::framegen::is_wrapper(w)))
    }

    /// Frame generation: the layer variables go to Arktimizer's launch wrapper at once; the game's own setting goes through Review.
    fn apply_frame_gen(&mut self) -> Task<Message> {
        use arktimizer_core::framegen::{self as fg, Method};
        let c = self.fg.clone();
        let env = c.layer_env(self.fg_installed.lsfg_dll.as_deref());
        let layer = !fg::info(c.method).in_game;
        if layer || fg::env_path().exists() {
            match fg::write_wrapper(&env, c.hud_counts_generated) {
                Ok(p) => {
                    let w = p.display().to_string();
                    if layer && !self.launch.has_wrapper(&w) {
                        self.launch.set_wrapper(&w, true);
                    }
                }
                Err(e) => {
                    self.toast(format!("Could not write Arktimizer's launch wrapper: {e:#}"), ToastKind::Error);
                    return Task::none();
                }
            }
        }
        // The game's own setting: change only what differs from the files.
        let mut draft = self.applied_plan();
        let mut changed = false;
        for (k, v) in c.game_values() {
            let Some(s) = self.cat.gus(k) else { continue };
            let key = Key::gus(s.section(), &s.key);
            if self.current.get(&key).map(|x| x.trim()) != Some(v.as_str()) {
                draft.set(key, v);
                changed = true;
            }
        }
        let what = if c.effective() <= 1 { "off".to_string() } else { format!("{} {}x", fg::info(c.method).short, c.effective()) };
        if !changed {
            let msg = if layer && !self.steam_uses_wrapper() {
                format!("Frame generation set to {what}. Copy your launch options into Steam once (Launch & Proton page) so the wrapper runs.")
            } else {
                format!("Frame generation set to {what}. It takes effect the next time ARK starts.")
            };
            self.toast(msg, ToastKind::Ok);
            return Task::none();
        }
        let base = self.applied.as_ref().map(|a| a.label.clone()).unwrap_or_default();
        let base = base.split(arktimizer_core::measured::FRAME_GEN_SUFFIX).next().unwrap_or("").to_string();
        self.draft = draft;
        self.draft_label = if base.is_empty() { format!("Frame generation {what}") } else { format!("{base}{}{what}", arktimizer_core::measured::FRAME_GEN_SUFFIX) };
        self.text_edits.clear();
        if c.method == Method::Off {
            let _ = fg::write_wrapper(&[], false);
        }
        self.update(Message::Review)
    }

    /// Save what unrecorded captures measured (see `arktimizer_core::capture`), while the files still show it.
    fn record_captures(&self, files: &[mangohud::LogFile]) {
        if let Some(g) = &self.game {
            let paths: Vec<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
            arktimizer_core::capture::record_pending(g, &self.cat, &paths);
        }
    }

    fn announce_new_capture(&mut self) {
        let since = SystemTime::now() - Duration::from_secs(600);
        let Some(log) = mangohud::newest_complete_since(&mangohud::log_dir(), since, Duration::from_secs(4)) else { return };
        if self.announced_log.as_ref() == Some(&log.path) {
            return;
        }
        self.record_captures(&mangohud::list_logs(&mangohud::log_dir()));
        let first = self.announced_log.is_none() && self.ticks < 8;
        self.announced_log = Some(log.path.clone());
        // A new capture may measure a ladder preset: refresh the estimates that use it.
        self.recompute_recommendation();
        if first || !self.notify {
            return; // a capture that already existed when Arktimizer started
        }
        let body = if self.tune.as_ref().is_some_and(|t| !t.tuner.is_done()) {
            "Capture saved. Quit ARK so Auto-Tune can apply the next settings."
        } else {
            "Capture saved. Open the Benchmark page to see the result."
        };
        arktimizer_core::prefs::notify("Benchmark capture finished", body);
    }

    /// Keys Arktimizer applied whose value in the files is no longer Arktimizer's (changed in the menu, by hand, or by the game rewriting
    /// its files on exit): `(key, Arktimizer's value, value now)`.
    pub fn drifted(&self) -> Vec<(Key, String, Option<String>)> {
        let Some(a) = &self.applied else { return Vec::new() };
        // A record from another install (a second Steam library, a moved game) says nothing about this one.
        if self.game.as_ref().is_none_or(|g| g.engine_ini() != a.engine_ini) {
            return Vec::new();
        }
        a.entries
            .iter()
            .filter_map(|e| {
                let now = self.current.get(&e.key);
                (now != Some(&e.value)).then(|| (e.key.clone(), e.value.clone(), now.cloned()))
            })
            .collect()
    }

    fn refresh_user_presets(&mut self) {
        let (ok, bad) = arktimizer_core::userpreset::list(&self.cat);
        self.user_presets = ok;
        self.user_preset_errors = bad;
    }

    /// Arktimizer's Engine.ini settings (the current draft) as `-ExecCmds` console commands: `r.A 1, r.B 2`.
    pub fn exec_cmds_from_draft(&self) -> String {
        self.draft
            .values
            .iter()
            .filter(|(k, _)| k.file == plan::FileKind::Engine)
            .map(|(k, v)| format!("{} {v}", k.name))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Catalog keys of launch options in the builder that do nothing for ASA.
    pub fn myths_in_line(&self) -> Vec<String> {
        self.cat
            .launch_settings()
            .chain(self.cat.env_settings())
            .filter(|s| s.myth)
            .filter(|s| self.launch.arg_value(&s.key).is_some() || self.launch.env_value(&s.key).is_some())
            .map(|s| s.key.clone())
            .collect()
    }

    fn boot(opts: &Options) -> (Self, Task<Message>) {
        let prefs = arktimizer_core::prefs::Prefs::load();
        let cat = Catalog::builtin().expect("built-in catalog");
        let presets = Presets::builtin(&cat).expect("built-in presets");
        let tuning = arktimizer_core::tuning::Tuning::builtin(&cat).expect("built-in fine-tune data");
        let gpu_db = GpuDb::builtin().expect("built-in GPU table");
        let hw = hw::detect();
        let g = hw.primary_gpu();
        let preset_hw = Hw { vram_mib: g.map(|g| g.vram_mib), nvidia: g.is_some_and(|g| g.vendor == "NVIDIA") };
        let (game, game_error) = match game::locate(opts.game_dir.as_deref()) {
            Ok(g) => (Some(g), None),
            Err(e) => (None, Some(format!("{e:#}"))),
        };
        let rec = gpu_db::recommend(&gpu_db, &presets, &hw, 60.0, gpu_db::resolution_factor(1920, 1080), &[]);
        let rec_id = rec.preset_id.clone();
        let steam_options = steam::launch_options();
        let launch = steam_options.first().map(|(_, o)| LaunchLine::parse(&util::modernize_launch_options(o))).unwrap_or_default();
        let mut app = App {
            cat,
            presets,
            gpu_db,
            hw,
            preset_hw,
            game,
            game_error,
            running: !game::running_pids().is_empty(),
            page: opts.page.as_deref().and_then(Page::parse).unwrap_or(Page::Overview),
            rec,
            rec_basis: String::new(),
            current: BTreeMap::new(),
            applied: None,
            draft: Plan::default(),
            draft_label: String::new(),
            review: None,
            category: opts.category.clone().unwrap_or_else(|| "display".into()),
            search: String::new(),
            show_advanced: false,
            changed_only: false,
            source: Source::All,
            text_edits: HashMap::new(),
            selected_preset: None,
            preset_all_open: false,
            tune_levels: tuning.base_levels(&rec_id),
            tune_preset: rec_id,
            tune_touched: false,
            tuning,
            cvar_names: None,
            engine_version: None,
            scanning: false,
            scan_error: None,
            explorer_search: String::new(),
            explorer_prefix: None,
            explorer_values: HashMap::new(),
            launch,
            steam_options,
            bench_env: false,
            logs: Vec::new(),
            log_cache: HashMap::new(),
            selected_log: None,
            base_log: None,
            bench_seconds: prefs.bench_seconds,
            bench_autostart: prefs.bench_autostart,
            bench_setup_open: false,
            bench_details_open: false,
            notify: prefs.notify,
            announced_log: None,
            tune_autolaunch: prefs.tune_autolaunch,
            user_presets: Vec::new(),
            user_preset_errors: Vec::new(),
            save_name: String::new(),
            tune: None,
            tune_target: prefs.tune_target,
            tune_low: prefs.tune_low,
            tune_refine: prefs.tune_refine,
            fg: {
                let mut c = prefs.framegen.clone();
                if c.refresh == 0 {
                    c.refresh = arktimizer_core::framegen::detect_refresh().unwrap_or(60);
                }
                c
            },
            fg_installed: arktimizer_core::framegen::detect(),
            fg_layers: Tool::ALL.into_iter().map(|t| (t, fglayers::state(t))).collect(),
            fg_tool_busy: None,
            backups: Vec::new(),
            history: Vec::new(),
            toast: None,
            screenshot: opts.screenshot.clone(),
            scroll: opts.scroll,
            ticks: 0,
        };
        app.bench_env = app.launch.env_value("MANGOHUD_CONFIGFILE").is_some();
        app.reload();
        if !app.fg.chosen {
            let (m, x) = pages::framegen::now(&app);
            app.fg.method = m;
            app.fg.multiplier = x.max(2);
        }
        app.selected_preset = Some(app.rec.preset_id.clone());
        app.refresh_logs();
        if app.selected_log.is_none() {
            app.selected_log = app.logs.first().map(|l| l.path.clone());
        }
        if let Some(id) = &opts.preview {
            let _ = app.update(Message::LoadPreset(id.clone()));
        }
        let task = if app.page == Page::Explorer { app.start_scan() } else { Task::none() };
        (app, task)
    }

    /// Re-read the game's files and Arktimizer's records.
    fn reload(&mut self) {
        self.applied = Applied::load().unwrap_or(None);
        if let Some(g) = &self.game {
            match plan::current_values(g, &self.cat) {
                Ok(v) => self.current = v,
                Err(e) => self.toast(format!("Could not read the game's settings: {e:#}"), ToastKind::Error),
            }
        }
        self.draft = self.applied.as_ref().map(Applied::plan).unwrap_or_default();
        self.draft_label = self.applied.as_ref().map(|a| a.label.clone()).unwrap_or_default();
        self.text_edits.clear();
        self.backups = plan::list_backups();
        self.history = plan::history();
        // The estimate depends on the resolution in the files just read.
        self.recompute_recommendation();
        self.refresh_user_presets();
    }

    /// Estimate at the user's own output resolution, assuming DLSS/FSR Balanced (1.7x per axis), the setting Arktimizer
    /// recommends for ASA on mid-range GPUs.
    fn recompute_recommendation(&mut self) {
        let main = arktimizer_core::catalog::GUS_MAIN;
        let dim = |k: &str| self.current.get(&Key::gus(main, k)).and_then(|v| v.parse::<u32>().ok());
        let (factor, basis) = gpu_db::upscaled_basis(dim("ResolutionSizeX"), dim("ResolutionSizeY"));
        let measured = arktimizer_core::measured::load(&self.presets);
        self.rec = gpu_db::recommend(&self.gpu_db, &self.presets, &self.hw, 60.0, factor, &measured);
        // The menu's own notes (FSR mode, frame generation) are shown once, by the Overview's "What Arktimizer sees" card.
        if !self.tune_touched && self.presets.get(&self.rec.preset_id).is_some() {
            self.tune_preset = self.rec.preset_id.clone();
            self.tune_levels = self.tuning.base_levels(&self.tune_preset);
        }
        self.rec_basis = basis;
    }

    pub fn applied_plan(&self) -> Plan {
        self.applied.as_ref().map(Applied::plan).unwrap_or_default()
    }

    /// Keys whose Arktimizer value would change on apply: `(key, applied value, draft value)`.
    pub fn pending(&self) -> Vec<(Key, Option<String>, Option<String>)> {
        let applied = self.applied_plan();
        let mut out = Vec::new();
        for (k, v) in &self.draft.values {
            if applied.get(k) != Some(v) {
                out.push((k.clone(), applied.get(k).cloned(), Some(v.clone())));
            }
        }
        for (k, v) in &applied.values {
            if self.draft.get(k).is_none() {
                out.push((k.clone(), Some(v.clone()), None));
            }
        }
        out
    }

    /// The value a key will have after applying the draft (None = not set / game default).
    pub fn effective(&self, k: &Key) -> Option<String> {
        if let Some(v) = self.draft.get(k) {
            return Some(v.clone());
        }
        if let Some(a) = &self.applied
            && let Some(e) = a.entries.iter().find(|e| &e.key == k) {
                return e.previous.clone();
            }
        self.current.get(k).cloned()
    }

    fn share(&mut self, what: ShareWhat) {
        use arktimizer_core::share;
        let report = match what {
            ShareWhat::Bench(log) => share::benchmark(&share::BenchInput {
                log: &log,
                cat: &self.cat,
                presets: &self.presets,
                tuning: &self.tuning,
                preset_hw: self.preset_hw,
                hw: &self.hw,
                game: self.game.as_ref(),
            }),
            ShareWhat::Preset(path) => match self.user_presets.iter().find(|u| u.path == path) {
                Some(u) => share::preset(u, &self.hw, self.game.as_ref()),
                None => Err(anyhow::anyhow!("that preset is gone; refresh the Presets page")),
            },
            ShareWhat::Bug => Ok(share::bug(&self.hw, self.game.as_ref())),
        };
        let written = report.and_then(|r| Ok((r.write()?, r.files.len())));
        match written {
            Ok((w, files)) => {
                let _ = arktimizer_core::util::open(w.folder.as_os_str());
                let attach = if files > 0 { " Drag the files from the folder that opened into the form," } else { "" };
                match arktimizer_core::util::open_url(&w.url) {
                    Ok(_) => self.toast(
                        format!("GitHub's form opened in your browser with the report filled in.{attach} check it, then press Submit. Nothing is sent before that."),
                        ToastKind::Ok,
                    ),
                    Err(e) => self.toast(
                        format!("Could not open the browser ({e}). The link is in open-this-link.txt in {}", w.folder.display()),
                        ToastKind::Error,
                    ),
                }
            }
            Err(e) => self.toast(format!("Could not prepare the report: {e:#}"), ToastKind::Error),
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>, kind: ToastKind) {
        self.toast = Some((msg.into(), kind, Instant::now()));
    }

    fn mark_edited(&mut self) {
        if self.draft_label.is_empty() {
            self.draft_label = "Custom".into();
        } else if !self.draft_label.ends_with("(edited)") && self.draft_label != "Custom" {
            self.draft_label = format!("{} (edited)", self.draft_label);
        }
    }

    pub fn key_for(&self, s: &arktimizer_core::catalog::Setting) -> Option<Key> {
        match &s.target {
            Target::Engine => Some(Key::engine(&s.key)),
            Target::Gus(sec) => Some(Key::gus(sec, &s.key)),
            _ => None,
        }
    }

    /// Install (or update) or remove OpenFG / FrameFlux on a worker thread, reporting each step.
    fn run_fg_tool(&mut self, t: Tool, remove: bool) -> Task<Message> {
        if self.fg_tool_busy.is_some() {
            return Task::none();
        }
        self.fg_tool_busy = Some((t, if remove { "Removing…".into() } else { "Starting…".into() }));
        let (tx, rx) = iced::futures::channel::mpsc::unbounded();
        std::thread::spawn(move || {
            let r = if remove {
                fglayers::uninstall(t).map(|_| String::new())
            } else {
                let step = tx.clone();
                fglayers::install(t, "Arktimizer", &mut |s| {
                    let _ = step.unbounded_send(ToolEvent::Step(s.to_string()));
                })
                .map(|r| r.version)
            };
            let _ = tx.unbounded_send(ToolEvent::Done(r.map_err(|e| format!("{e:#}"))));
        });
        Task::run(rx, move |ev| Message::FgToolEvent(t, ev))
    }

    fn start_scan(&mut self) -> Task<Message> {
        let Some(g) = &self.game else { return Task::none() };
        if self.scanning || self.cvar_names.is_some() {
            return Task::none();
        }
        self.scanning = true;
        let exe = g.exe();
        let (tx, rx) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(cvars::cached_names(&exe).map_err(|e| format!("{e:#}")));
        });
        Task::perform(async move { rx.await.unwrap_or_else(|_| Err("scan thread stopped".into())) }, Message::Scanned)
    }

    pub fn refresh_logs(&mut self) {
        let files = mangohud::list_logs(&mangohud::log_dir());
        self.record_captures(&files);
        let history = plan::history();
        let mut rows = Vec::new();
        for f in files.into_iter().take(200) {
            let cached = self
                .log_cache
                .get(&f.path)
                .filter(|r| r.modified == f.modified && (r.context.is_some() || !arktimizer_core::capture::sidecar(&f.path).exists()))
                .cloned();
            let row = cached.unwrap_or_else(|| {
                let name = f.path.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                match bench::read_mangohud(&f.path) {
                    Ok(log) => LogRow {
                        metrics: (log.frametimes.len() >= 2).then(|| bench::metrics(&log)),
                        error: None,
                        frametimes: Arc::new(log.frametimes.iter().map(|x| *x as f32).collect()),
                        sensors: bench::sensors(&log),
                        system: log.system,
                        context: arktimizer_core::capture::load(&f.path),
                        applied_before: f
                            .modified
                            .duration_since(std::time::UNIX_EPOCH)
                            .ok()
                            .and_then(|d| arktimizer_core::capture::apply_before(&history, d.as_secs() as i64))
                            .cloned(),
                        path: f.path.clone(),
                        name,
                        modified: f.modified,
                    },
                    Err(e) => LogRow {
                        path: f.path.clone(),
                        name,
                        modified: f.modified,
                        metrics: None,
                        error: Some(format!("{e:#}")),
                        frametimes: Arc::new(Vec::new()),
                        system: Vec::new(),
                        sensors: Default::default(),
                        context: None,
                        applied_before: None,
                    },
                }
            });
            self.log_cache.insert(f.path.clone(), row.clone());
            rows.push(row);
        }
        self.logs = rows;
    }

    fn subscription(&self, fast: bool) -> Subscription<Message> {
        iced::time::every(Duration::from_millis(if fast { 250 } else { 1000 })).map(|_| Message::Tick)
    }

    fn apply_plan(&mut self, plan: &Plan, label: &str) -> Result<plan::Report, String> {
        let Some(g) = &self.game else { return Err("ARK: Survival Ascended was not found".into()) };
        plan::apply(g, &self.cat, plan, label).map_err(|e| format!("{e:#}"))
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Nav(p) => {
                self.page = p;
                if p == Page::Bench {
                    self.refresh_logs();
                }
                if p == Page::Presets {
                    self.refresh_user_presets();
                }
                if p == Page::History {
                    self.backups = plan::list_backups();
                    self.history = plan::history();
                }
                if p == Page::Explorer {
                    return self.start_scan();
                }
            }
            Message::Tick => return self.tick(),
            Message::DismissToast => self.toast = None,
            Message::Category(c) => {
                self.category = c;
                self.search.clear();
            }
            Message::Search(s) => self.search = s,
            Message::Find(s) => {
                self.search = s;
                self.changed_only = false;
                self.source = Source::All;
                self.page = Page::Editor;
            }
            Message::ShowAdvanced(b) => self.show_advanced = b,
            Message::ChangedOnly(b) => self.changed_only = b,
            Message::SourceFilter(s) => self.source = s,
            Message::Set(k, v) => {
                self.text_edits.remove(&k);
                self.draft.set(k, v);
                self.mark_edited();
            }
            Message::Unset(k) => {
                self.text_edits.remove(&k);
                self.draft.remove(&k);
                self.mark_edited();
            }
            Message::TextEdit(k, v) => {
                self.text_edits.insert(k, v);
            }
            Message::TextCommit(k) => {
                if let Some(v) = self.text_edits.remove(&k) {
                    let setting =
                        self.cat.settings.iter().find(|s| s.key.eq_ignore_ascii_case(&k.name) && s.target.is_ini());
                    let checked = match setting {
                        Some(s) => s.validate(&v).map_err(|e| format!("{e:#}")),
                        None => Ok(v.trim().to_string()),
                    };
                    match checked {
                        Ok(v) if v.is_empty() => {
                            self.draft.remove(&k);
                        }
                        Ok(v) => {
                            self.draft.set(k, v);
                            self.mark_edited();
                        }
                        Err(e) => self.toast(e, ToastKind::Error),
                    }
                }
            }
            Message::DiscardDraft => {
                self.draft = self.applied_plan();
                self.draft_label = self.applied.as_ref().map(|a| a.label.clone()).unwrap_or_default();
                self.text_edits.clear();
            }
            Message::Review => {
                let Some(g) = &self.game else {
                    self.toast("ARK: Survival Ascended was not found", ToastKind::Error);
                    return Task::none();
                };
                self.review = Some(match self.draft.check(&self.cat).and_then(|_| plan::preview(g, &self.draft)) {
                    Ok((changes, warnings)) => Review { changes, warnings, error: None },
                    Err(e) => Review { changes: Vec::new(), warnings: Vec::new(), error: Some(format!("{e:#}")) },
                });
            }
            Message::CloseReview => self.review = None,
            Message::CloseReviewTo(p) => {
                self.review = None;
                self.page = p;
                self.changed_only = p == Page::Editor;
            }
            Message::ConfirmApply => {
                let draft = self.draft.clone();
                let label = if self.draft_label.is_empty() { "Custom".to_string() } else { self.draft_label.clone() };
                match self.apply_plan(&draft, &label) {
                    Ok(r) => {
                        let n = r.written.len();
                        self.review = None;
                        self.reload();
                        let msg = if draft.is_empty() {
                            "Reverted: the game's files are back to how they were before Arktimizer.".to_string()
                        } else if n == 0 {
                            "Nothing needed changing.".to_string()
                        } else {
                            format!("Applied {label}: {} settings in {n} file(s). Backups saved. Start ARK to see it.", draft.len())
                        };
                        self.toast(msg, ToastKind::Ok);
                    }
                    Err(e) => {
                        if let Some(r) = &mut self.review {
                            r.error = Some(e.clone());
                        }
                        self.toast(e, ToastKind::Error);
                    }
                }
            }
            Message::SaveName(n) => self.save_name = n,
            Message::SaveUserPreset => {
                let name = self.save_name.trim().to_string();
                match arktimizer_core::userpreset::save(&name, "", &self.draft, &self.cat) {
                    Ok(_) => {
                        self.toast(format!("Saved \"{name}\" to your presets."), ToastKind::Ok);
                        self.save_name.clear();
                        self.refresh_user_presets();
                    }
                    Err(e) => self.toast(format!("{e:#}"), ToastKind::Error),
                }
            }
            Message::LoadUserPreset(path) => {
                if let Some(u) = self.user_presets.iter().find(|u| u.path == path).cloned() {
                    self.draft = u.plan;
                    self.draft_label = u.name;
                    self.text_edits.clear();
                    return self.update(Message::Review);
                }
            }
            Message::DeleteUserPreset(path) => {
                match arktimizer_core::userpreset::delete(&path) {
                    Ok(()) => self.toast("Preset deleted.", ToastKind::Info),
                    Err(e) => self.toast(format!("{e:#}"), ToastKind::Error),
                }
                self.refresh_user_presets();
            }
            Message::Reapply => {
                let Some(a) = self.applied.clone() else { return Task::none() };
                if self.running {
                    self.toast("Quit ARK first: it rewrites its settings files when it exits.", ToastKind::Error);
                    return Task::none();
                }
                match self.apply_plan(&a.plan(), &a.label) {
                    Ok(_) => {
                        self.reload();
                        self.toast(format!("Re-applied {}.", a.label), ToastKind::Ok);
                    }
                    Err(e) => self.toast(e, ToastKind::Error),
                }
            }
            Message::RevertAll => {
                self.draft = Plan::default();
                self.draft_label = "Revert".into();
                return self.update(Message::Review);
            }
            Message::SelectPreset(id) => {
                if self.presets.get(&id).is_some_and(|p| p.ladder) && self.tune_preset != id {
                    self.tune_touched = true;
                    self.tune_levels = self.tuning.base_levels(&id);
                    self.tune_preset = id.clone();
                }
                self.selected_preset = Some(id);
            }
            Message::PresetShowAll(v) => self.preset_all_open = v,
            Message::FgMethod(m) => {
                self.fg.method = m;
                self.fg.chosen = true;
                self.save_prefs(false);
            }
            Message::FgMult(x) => {
                self.fg.multiplier = x.clamp(1, arktimizer_core::framegen::MAX_MULTIPLIER);
                self.fg.chosen = true;
                self.save_prefs(false);
            }
            Message::FgFlow(f) => {
                self.fg.flow_scale = f;
                self.save_prefs(false);
            }
            Message::FgPerf(b) => {
                self.fg.performance = b;
                self.save_prefs(false);
            }
            Message::FgHud(b) => {
                self.fg.hud_counts_generated = b;
                self.save_prefs(false);
                // Rewrite the wrapper's file at once if a layer is already set up, so this takes effect on the next launch.
                if !arktimizer_core::framegen::info(self.fg.method).in_game && arktimizer_core::framegen::env_path().exists() {
                    let env = self.fg.layer_env(self.fg_installed.lsfg_dll.as_deref());
                    if let Err(e) = arktimizer_core::framegen::write_wrapper(&env, b) {
                        self.toast(format!("{e:#}"), ToastKind::Error);
                    }
                }
            }
            Message::FgCap(b) => {
                self.fg.cap_rendered = b;
                self.save_prefs(false);
            }
            Message::FgRefresh(hz) => {
                self.fg.refresh = hz;
                self.save_prefs(false);
            }
            Message::FgDetect => {
                self.fg_installed = arktimizer_core::framegen::detect();
                self.fg_layers = Tool::ALL.into_iter().map(|t| (t, fglayers::state(t))).collect();
                if let Some(hz) = arktimizer_core::framegen::detect_refresh() {
                    self.fg.refresh = hz;
                    self.save_prefs(false);
                }
                self.steam_options = steam::launch_options();
            }
            Message::FgToolInstall(t) => return self.run_fg_tool(t, false),
            Message::FgToolRemove(t) => return self.run_fg_tool(t, true),
            Message::FgToolEvent(t, ToolEvent::Step(s)) => self.fg_tool_busy = Some((t, s)),
            Message::FgToolEvent(t, ToolEvent::Done(r)) => {
                self.fg_tool_busy = None;
                self.fg_layers = Tool::ALL.into_iter().map(|t| (t, fglayers::state(t))).collect();
                self.fg_installed = arktimizer_core::framegen::detect();
                match r {
                    Ok(v) if v.is_empty() => self.toast(format!("{t} removed."), ToastKind::Ok),
                    Ok(v) => self.toast(format!("{t} {v} is installed. Pick it under Method."), ToastKind::Ok),
                    Err(e) => self.toast(format!("{t}: {e}"), ToastKind::Error),
                }
            }
            Message::FgUseWrapper(on) => {
                let w = arktimizer_core::framegen::wrapper_path().display().to_string();
                self.launch.set_wrapper(&w, on);
                if on {
                    for v in arktimizer_core::framegen::LAYER_VARS {
                        self.launch.set_env(v, None);
                    }
                }
            }
            Message::FgApply => return self.apply_frame_gen(),
            Message::TuneSub(s) => {
                self.tune_touched = true;
                if let Some(l) = self.tuning.sub_levels(&self.tune_preset, s) {
                    self.tune_levels = l;
                }
            }
            Message::TuneDim(d, l) => {
                self.tune_touched = true;
                self.tune_levels.insert(d, l);
            }
            Message::TuneLoad => {
                if let Some(p) = self.presets.get(&self.tune_preset) {
                    self.draft = self.tuning.plan_for(&self.cat, &self.presets, p, self.preset_hw, &self.tune_levels);
                    self.draft_label = self.tuning.label(p, &self.tune_levels);
                    self.text_edits.clear();
                    return self.update(Message::Review);
                }
            }
            Message::LoadPreset(id) => {
                if let Some(p) = self.presets.get(&id) {
                    self.draft = self.presets.resolve(&self.cat, p, self.preset_hw);
                    self.draft_label = p.name.clone();
                    self.text_edits.clear();
                    return self.update(Message::Review);
                }
            }
            Message::Scan => {
                self.cvar_names = None;
                self.scan_error = None;
                return self.start_scan();
            }
            Message::Scanned(r) => {
                self.scanning = false;
                match r {
                    Ok((names, ver)) => {
                        self.cvar_names = Some(Arc::new(names));
                        self.engine_version = ver;
                    }
                    Err(e) => self.scan_error = Some(e),
                }
            }
            Message::ExplorerSearch(s) => self.explorer_search = s,
            Message::ExplorerPrefix(p) => self.explorer_prefix = p,
            Message::ExplorerValue(n, v) => {
                self.explorer_values.insert(n, v);
            }
            Message::ExplorerAdd(name) => {
                let v = self.explorer_values.get(&name).cloned().unwrap_or_default();
                if v.trim().is_empty() {
                    self.toast(format!("Type a value for {name} first"), ToastKind::Error);
                    return Task::none();
                }
                let v = match self.cat.engine(&name) {
                    Some(s) => match s.validate(&v) {
                        Ok(v) => v,
                        Err(e) => {
                            self.toast(format!("{e:#}"), ToastKind::Error);
                            return Task::none();
                        }
                    },
                    None => v.trim().to_string(),
                };
                self.draft.set(Key::engine(&name), v.clone());
                self.mark_edited();
                self.toast(format!("{name} = {v} added to your pending changes"), ToastKind::Info);
            }
            Message::EnvSet(k, v) => self.launch.set_env(&k, v.as_deref().filter(|v| !v.is_empty())),
            Message::Wrapper(w, on) => self.launch.set_wrapper(&w, on),
            Message::ArgSet(k, v) => self.launch.set_arg(&k, v.as_deref()),
            Message::RemoveMyths => {
                for k in self.myths_in_line() {
                    self.launch.set_arg(&k, None);
                    self.launch.set_env(&k, None);
                }
            }
            Message::ExecFromPlan => {
                let cmds = self.exec_cmds_from_draft();
                if cmds.is_empty() {
                    self.toast("No Engine.ini settings in Arktimizer's draft yet: pick a preset or edit settings first.", ToastKind::Info);
                } else {
                    self.launch.set_arg("-ExecCmds=", Some(&cmds));
                    self.toast("Filled -ExecCmds from Arktimizer's Engine.ini settings. Copy the line into Steam.", ToastKind::Ok);
                }
            }
            Message::ExecCmds(s) => {
                let v = s.trim().to_string();
                self.launch.set_arg("-ExecCmds=", (!v.is_empty()).then_some(v.as_str()));
            }
            Message::BenchEnv(on) => {
                self.bench_env = on;
                for (k, v) in mangohud::launch_env() {
                    self.launch.set_env(&k, on.then_some(v.as_str()));
                }
                if on
                    && let Err(e) = mangohud::write_config(self.bench_seconds, self.bench_autostart) {
                        self.toast(format!("{e:#}"), ToastKind::Error);
                    }
            }
            Message::LoadSteam(i) => {
                if let Some((_, o)) = self.steam_options.get(i) {
                    self.launch = LaunchLine::parse(&util::modernize_launch_options(o));
                    self.bench_env = self.launch.env_value("MANGOHUD_CONFIGFILE").is_some();
                }
            }
            Message::Copy(s) => {
                self.toast("Copied. Paste it into Steam → ARK → Properties → Launch Options.", ToastKind::Ok);
                return iced::clipboard::write(s);
            }
            Message::LaunchGame => match steam::launch_game() {
                Ok(()) => self.toast("Asked Steam to start ARK.", ToastKind::Info),
                Err(e) => self.toast(format!("{e:#}"), ToastKind::Error),
            },
            Message::WriteMangoConfig => match mangohud::write_config(self.bench_seconds, self.bench_autostart) {
                Ok(p) => self.toast(format!("Wrote {}", p.display()), ToastKind::Ok),
                Err(e) => self.toast(format!("{e:#}"), ToastKind::Error),
            },
            Message::RefreshLogs => self.refresh_logs(),
            Message::SelectLog(p) => self.selected_log = Some(p),
            Message::SetBase(p) => self.base_log = p,
            Message::BenchSetupOpen(v) => self.bench_setup_open = v,
            Message::BenchDetailsOpen(v) => self.bench_details_open = v,
            Message::BenchSeconds(s) => {
                self.bench_seconds = s;
                self.save_prefs(true);
            }
            Message::BenchAutostart(s) => {
                self.bench_autostart = s;
                self.save_prefs(true);
            }
            Message::Notify(on) => {
                self.notify = on;
                self.save_prefs(false);
            }
            Message::TuneAutolaunch(on) => {
                self.tune_autolaunch = on;
                self.save_prefs(false);
            }
            Message::Share(what) => self.share(what),
            Message::Open(p) => {
                let _ = std::fs::create_dir_all(&p);
                if let Err(e) = arktimizer_core::util::open(p.as_os_str()) {
                    self.toast(format!("Could not open {}: {e}", p.display()), ToastKind::Error);
                }
            }
            Message::TuneTarget(v) => {
                self.tune_target = v;
                self.save_prefs(false);
            }
            Message::TuneLow(v) => {
                self.tune_low = v;
                self.save_prefs(false);
            }
            Message::TuneRefine(n) => {
                self.tune_refine = n;
                self.save_prefs(false);
            }
            Message::TuneStart => self.tune_start(),
            Message::TuneStop(restore) => {
                if let Some(t) = self.tune.take() {
                    if restore {
                        match self.apply_plan(&t.before.clone(), &t.before_label.clone()) {
                            Ok(_) => self.toast("Auto-Tune stopped; your previous settings are back.", ToastKind::Info),
                            Err(e) => self.toast(e, ToastKind::Error),
                        }
                    } else {
                        self.toast("Auto-Tune closed; the current settings stay applied.", ToastKind::Info);
                    }
                    self.reload();
                }
            }
            Message::Restore(path) => {
                let Some(g) = &self.game else { return Task::none() };
                if let Some(b) = self.backups.iter().find(|b| b.path == path).cloned() {
                    match plan::restore_backup(g, &b) {
                        Ok(t) => {
                            self.reload();
                            self.toast(format!("Restored {}", t.display()), ToastKind::Ok);
                        }
                        Err(e) => self.toast(format!("{e:#}"), ToastKind::Error),
                    }
                }
            }
            Message::Reload => {
                self.reload();
                self.steam_options = steam::launch_options();
                self.toast("Re-read the game's settings and Arktimizer's records.", ToastKind::Info);
            }
            Message::Shot(s) => {
                if let Some(path) = self.screenshot.take() {
                    if let Err(e) = save_png(&path, &s) {
                        eprintln!("screenshot failed: {e:#}");
                    } else {
                        eprintln!("saved {}", path.display());
                    }
                    return iced::exit();
                }
            }
        }
        Task::none()
    }

    fn tick(&mut self) -> Task<Message> {
        self.ticks += 1;
        if let Some((_, _, at)) = &self.toast
            && at.elapsed() > Duration::from_secs(6) {
                self.toast = None;
            }
        if self.screenshot.is_some() {
            // let layout and fonts settle, then capture
            if (5..=9).contains(&self.ticks)
                && let Some(y) = self.scroll
            {
                let offset = iced::widget::operation::RelativeOffset { x: None, y: Some(y.clamp(0.0, 1.0)) };
                return iced::widget::operation::snap_to("main-scroll", offset);
            }
            if self.ticks == 12 {
                return window::latest().and_then(window::screenshot).map(Message::Shot);
            }
            return Task::none();
        }
        if self.ticks.is_multiple_of(2) {
            self.running = !game::running_pids().is_empty();
            if self.running || self.announced_log.is_none() {
                self.announce_new_capture();
            }
        }
        if self.page == Page::Bench && self.ticks.is_multiple_of(5) {
            self.refresh_logs();
        }
        if self.tune.as_ref().is_some_and(|t| !t.tuner.is_done()) && self.ticks.is_multiple_of(2) {
            self.tune_poll();
        }
        Task::none()
    }

    fn tune_start(&mut self) {
        if self.game.is_none() {
            self.toast("ARK: Survival Ascended was not found", ToastKind::Error);
            return;
        }
        if self.running {
            self.toast("Quit ARK first: Auto-Tune changes settings between runs.", ToastKind::Error);
            return;
        }
        if let Err(e) = mangohud::write_config(self.bench_seconds, self.bench_autostart) {
            self.toast(format!("{e:#}"), ToastKind::Error);
            return;
        }
        let vram = self.preset_hw.vram_mib;
        let ladder: Vec<(String, String, Plan)> = self
            .presets
            .usable_ladder(vram)
            .into_iter()
            .map(|p| (p.id.clone(), p.name.clone(), self.presets.resolve(&self.cat, p, self.preset_hw)))
            .collect();
        if ladder.is_empty() {
            self.toast("No presets fit this GPU's VRAM", ToastKind::Error);
            return;
        }
        // Upgrades per preset: fine-tune steps and nicer tweaks, best visual value per cost first; savings for the cheapest.
        let order: Vec<Vec<String>> = ladder.iter().map(|(id, _, _)| self.tuning.refine_order(id)).collect();
        let rescue = self.tuning.rescue_order(&ladder[0].0);
        let max_sg = self.presets.cap_for(vram).map(|c| c.max_sg.clone()).unwrap_or_default();
        let start = ladder.iter().position(|(id, _, _)| *id == self.rec.preset_id).unwrap_or(0);
        let goal = Goal {
            target_fps: self.tune_target,
            low_ratio: self.tune_low,
            vram_limit_mib: vram.map(|v| v as f64 * 0.95),
            max_refine: self.tune_refine,
        };
        let tuner = Tuner::new(goal, ladder.len(), start, order, rescue);
        let mut session = TuneSession {
            tuner,
            ladder,
            tuning: self.tuning.clone(),
            max_sg,
            before: self.applied_plan(),
            before_label: self.applied.as_ref().map(|a| a.label.clone()).unwrap_or_default(),
            step_started: SystemTime::now(),
            status: String::new(),
            captured_while_running: false,
            error: None,
        };
        let cand = session.tuner.candidate().expect("fresh tuner has a candidate");
        let plan = session.plan_for(&self.cat, &cand);
        let label = format!("Auto-Tune: {}", session.describe(&cand));
        match self.apply_plan(&plan, &label) {
            Ok(_) => {
                session.status = format!("Applied {}. Launch ARK and capture a run.", session.describe(&cand));
                self.tune = Some(session);
                self.reload();
            }
            Err(e) => self.toast(e, ToastKind::Error),
        }
    }

    fn tune_poll(&mut self) {
        let running = self.running;
        let cat = &self.cat;
        let Some(t) = &mut self.tune else { return };
        let Some(log) = mangohud::newest_complete_since(&mangohud::log_dir(), t.step_started, Duration::from_secs(4)) else {
            return;
        };
        if running {
            if !t.captured_while_running {
                t.captured_while_running = true;
                t.status = "Run captured. Quit ARK to continue (Arktimizer can only change settings while the game is closed).".into();
            }
            return;
        }
        let metrics = match bench::read_mangohud(&log.path) {
            Ok(l) if l.frametimes.len() >= 2 => bench::metrics(&l),
            Ok(_) => {
                t.error = Some(format!("{} has no frames; capture again", log.path.display()));
                t.step_started = SystemTime::now();
                return;
            }
            Err(e) => {
                t.error = Some(format!("{e:#}"));
                t.step_started = SystemTime::now();
                return;
            }
        };
        t.error = None;
        t.captured_while_running = false;
        let cand = t.tuner.candidate().expect("active tuner");
        let verdict = t.tuner.report(metrics);
        let what = t.describe(&cand);
        let result = if verdict.pass { "met the goal".to_string() } else { format!("missed: {}", verdict.reasons.join("; ")) };
        if verdict.retry {
            // Same configuration again: nothing to apply, just a fresh launch.
            t.status = format!("{what}: {}", verdict.reasons.first().cloned().unwrap_or_default());
            t.step_started = SystemTime::now();
            self.refresh_logs();
            if self.tune_autolaunch
                && let Err(e) = steam::launch_game()
            {
                self.toast(format!("{e:#}"), ToastKind::Error);
            }
            return;
        }
        let next = t.tuner.candidate();
        let more = next.is_some();
        let (plan, label, status) = match next {
            Some(c) => {
                let p = t.plan_for(cat, &c);
                let d = t.describe(&c);
                (p, format!("Auto-Tune: {d}"), format!("{what} {result}. Next: {d}. Launch ARK and capture again."))
            }
            None => {
                let best = t.tuner.best();
                let d = t.describe(&best);
                let msg = if t.tuner.found_passing() {
                    format!("Done. Best settings that hold {:.0} fps: {d}. They are applied.", t.tuner.goal.target_fps)
                } else {
                    format!("Done. Nothing reached {:.0} fps; the cheapest preset ({d}) is applied. Lower the target or use DLSS/FSR.", t.tuner.goal.target_fps)
                };
                (t.plan_for(cat, &best), format!("Auto-Tune result: {d}"), msg)
            }
        };
        t.status = status;
        t.step_started = SystemTime::now();
        let r = self.apply_plan(&plan, &label);
        let applied = r.is_ok();
        if let Err(e) = r
            && let Some(t) = &mut self.tune {
                t.error = Some(e);
            }
        self.reload();
        self.refresh_logs();
        if more && applied && self.tune_autolaunch {
            match steam::launch_game() {
                Ok(()) => {
                    if let Some(t) = &mut self.tune {
                        t.status.push_str(" Arktimizer asked Steam to start ARK.");
                    }
                }
                Err(e) => self.toast(format!("{e:#}"), ToastKind::Error),
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let header = row![
            column![
                text(self.page.label()).size(26).font(HEAVY),
                text(self.page.subtitle()).size(14).color(MUTED),
            ]
            .spacing(4),
            space::horizontal(),
            widgets::game_status(self),
        ]
        .align_y(Alignment::Center);

        let main: Element<'_, Message> = if self.page == Page::Editor {
            // the editor manages its own scrolling (category list + settings list)
            column![header, pages::editor::view(self)]
                .spacing(18)
                .padding(iced::Padding { top: 24.0, right: 28.0, bottom: 0.0, left: 28.0 })
                .into()
        } else {
            let body: Element<'_, Message> = match self.page {
                Page::Overview => pages::overview::view(self),
                Page::Presets => pages::presets::view(self),
                Page::Explorer => pages::explorer::view(self),
                Page::Launch => pages::launch::view(self),
                Page::Bench => pages::bench::view(self),
                Page::Tune => pages::tune::view(self),
                Page::FrameGen => pages::framegen::view(self),
                Page::History | Page::Editor => pages::history::view(self),
            };
            let scroll = scrollable(container(body).padding(iced::Padding { top: 4.0, right: 28.0, bottom: 120.0, left: 0.0 }))
                .id("main-scroll")
                .height(Length::Fill)
                .width(Length::Fill);
            column![container(header).padding(iced::Padding { top: 0.0, right: 28.0, bottom: 0.0, left: 0.0 }), scroll]
                .spacing(18)
                .padding(iced::Padding { top: 24.0, right: 0.0, bottom: 0.0, left: 28.0 })
                .into()
        };

        let mut layers: Vec<Element<'_, Message>> = vec![main];
        let pending = self.pending();
        if !pending.is_empty() && self.review.is_none() {
            layers.push(
                container(widgets::pending_bar(self, pending.len()))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_y(Alignment::End)
                    .align_x(Alignment::Center)
                    .padding(20)
                    .into(),
            );
        }
        if let Some((msg, kind, _)) = &self.toast {
            layers.push(
                container(widgets::toast(msg, *kind))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::End)
                    .align_y(Alignment::Start)
                    .padding(iced::Padding { top: 20.0, right: 24.0, bottom: 0.0, left: 0.0 })
                    .into(),
            );
        }
        let content: Element<'_, Message> = stack(layers).width(Length::Fill).height(Length::Fill).into();
        let shell = row![widgets::sidebar(self), content];
        let base: Element<'_, Message> = container(shell).width(Length::Fill).height(Length::Fill).into();
        match &self.review {
            Some(r) => stack![
                base,
                opaque(
                    container(pages::review::view(self, r))
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .center(Length::Fill)
                        .style(modal_backdrop)
                )
            ]
            .into(),
            None => base,
        }
    }
}

/// Clickable button helper used across pages.
pub fn btn<'a>(
    label: impl text::IntoFragment<'a>,
    msg: Option<Message>,
    style: fn(&Theme, button::Status) -> button::Style,
) -> button::Button<'a, Message> {
    button(text(label).size(14).font(BOLD)).padding([8, 14]).style(style).on_press_maybe(msg)
}

fn save_png(path: &std::path::Path, s: &window::Screenshot) -> anyhow::Result<()> {
    let f = std::fs::File::create(path)?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), s.size.width, s.size.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header()?;
    w.write_image_data(&s.rgba)?;
    Ok(())
}
