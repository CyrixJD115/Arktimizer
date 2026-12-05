//! The app's own preferences (capture length, Auto-Tune goal, …), kept in Arktimizer's state folder. Never game data.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::util::state_dir;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// MangoHud capture length in seconds.
    pub bench_seconds: u32,
    /// Start a capture by itself this many seconds after the game starts (0 = only with the hotkey).
    pub bench_autostart: u32,
    pub tune_target: f64,
    pub tune_low: f64,
    pub tune_refine: usize,
    /// Auto-Tune starts ARK by itself for the next run once the previous one is measured.
    pub tune_autolaunch: bool,
    /// Desktop notification when a capture finishes.
    pub notify: bool,
    /// Frame-generation method and multiplier chosen on the Frame generation page.
    pub framegen: crate::framegen::Choice,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            bench_seconds: 60,
            bench_autostart: 0,
            tune_target: 60.0,
            tune_low: 0.6,
            tune_refine: 3,
            tune_autolaunch: false,
            notify: true,
            framegen: Default::default(),
        }
    }
}

fn path() -> PathBuf {
    state_dir().join("gui.toml")
}

impl Prefs {
    /// Load, falling back to defaults for a missing or unreadable file (and clamping values to sane ranges).
    pub fn load() -> Prefs {
        let mut p: Prefs = fs::read_to_string(path()).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default();
        p.bench_seconds = p.bench_seconds.clamp(10, 600);
        p.bench_autostart = p.bench_autostart.min(1800);
        p.tune_target = p.tune_target.clamp(20.0, 360.0);
        p.tune_low = p.tune_low.clamp(0.2, 1.0);
        p.tune_refine = p.tune_refine.min(12);
        p.framegen.multiplier = p.framegen.multiplier.clamp(1, crate::framegen::MAX_MULTIPLIER);
        p.framegen.flow_scale = p.framegen.flow_scale.clamp(0.25, 1.0);
        p.framegen.refresh = p.framegen.refresh.min(1000);
        p
    }

    pub fn save(&self) -> anyhow::Result<()> {
        fs::create_dir_all(state_dir())?;
        fs::write(path(), toml::to_string(self)?)?;
        Ok(())
    }
}

/// Show a desktop notification (best effort: silently does nothing without `notify-send`).
pub fn notify(title: &str, body: &str) {
    let _ = std::process::Command::new("notify-send")
        .args(["--app-name=Arktimizer", "--icon=applications-games", title, body])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_and_out_of_range_files_load() {
        let p: Prefs = toml::from_str("bench_seconds = 5\ntune_target = 999.0").unwrap();
        assert_eq!(p.tune_refine, 3);
        let t = toml::to_string(&p).unwrap();
        assert!(t.contains("bench_seconds = 5"));
        let mut c = p.clone();
        c.bench_seconds = c.bench_seconds.clamp(10, 600);
        assert_eq!(c.bench_seconds, 10);
    }
}
