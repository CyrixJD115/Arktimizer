//! MangoHud integration: Arktimizer's own config file (the user's global MangoHud config is never touched) and a log watcher.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::util::state_dir;

pub const TOGGLE_KEY: &str = "Shift_L+F2";

pub fn bench_dir() -> PathBuf {
    state_dir().join("bench")
}

pub fn log_dir() -> PathBuf {
    bench_dir().join("logs")
}

pub fn config_path() -> PathBuf {
    bench_dir().join("MangoHud-Arktimizer.conf")
}

pub fn config_text(log_seconds: u32, autostart: u32) -> String {
    let auto = if autostart > 0 {
        format!("# Also starts a capture by itself {autostart} seconds after the game starts.\nautostart_log={autostart}\n")
    } else {
        String::new()
    };
    format!(
        "# Arktimizer benchmark config (written by Arktimizer; your own MangoHud.conf is not used while this is set)\n\
position=top-left\nfont_size=20\nbackground_alpha=0.4\nfps\nframetime\nframe_timing\ngpu_stats\ngpu_temp\ngpu_power\ngpu_core_clock\nvram\nram\ncpu_stats\n\
fps_limit=0\n\
# Press {TOGGLE_KEY} to start a capture; it stops by itself after log_duration seconds.\n\
toggle_logging={TOGGLE_KEY}\nlog_duration={log_seconds}\n{auto}# 0 = log every frame (needed for accurate 1% and 0.1% lows)\nlog_interval=0\noutput_folder={}\n",
        log_dir().display()
    )
}

/// Write Arktimizer's MangoHud config and create the log folder. Returns the config path.
pub fn write_config(log_seconds: u32, autostart: u32) -> Result<PathBuf> {
    fs::create_dir_all(log_dir()).with_context(|| format!("creating {}", log_dir().display()))?;
    let p = config_path();
    fs::write(&p, config_text(log_seconds, autostart)).with_context(|| format!("writing {}", p.display()))?;
    Ok(p)
}

/// The environment to put before `%command%` so MangoHud logs with Arktimizer's config.
pub fn launch_env() -> Vec<(String, String)> {
    vec![("MANGOHUD".into(), "1".into()), ("MANGOHUD_CONFIGFILE".into(), config_path().display().to_string())]
}

pub fn mangohud_installed() -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join("mangohud").is_file()))
        .unwrap_or(false)
        || Path::new("/usr/share/vulkan/implicit_layer.d/MangoHud.x86_64.json").exists()
}

#[derive(Clone, Debug)]
pub struct LogFile {
    pub path: PathBuf,
    pub modified: SystemTime,
    pub size: u64,
}

/// Per-frame CSV logs in `dir` (MangoHud also writes `*_summary.csv`, which is skipped), newest first.
pub fn list_logs(dir: &Path) -> Vec<LogFile> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<LogFile> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let n = p.file_name()?.to_string_lossy().to_string();
            if !n.ends_with(".csv") || n.ends_with("_summary.csv") {
                return None;
            }
            let m = e.metadata().ok()?;
            Some(LogFile { path: p, modified: m.modified().ok()?, size: m.len() })
        })
        .collect();
    v.sort_by_key(|l| std::cmp::Reverse(l.modified));
    v
}

/// A log is complete once MangoHud wrote its summary file, or the file has not grown for `settle`.
pub fn is_complete(log: &LogFile, settle: Duration) -> bool {
    let n = log.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let summary = log.path.with_file_name(n.trim_end_matches(".csv").to_string() + "_summary.csv");
    summary.exists() || log.modified.elapsed().map(|e| e >= settle).unwrap_or(false)
}

/// The newest complete log written after `since`, if any.
pub fn newest_complete_since(dir: &Path, since: SystemTime, settle: Duration) -> Option<LogFile> {
    list_logs(dir).into_iter().find(|l| l.modified > since && l.size > 0 && is_complete(l, settle))
}
