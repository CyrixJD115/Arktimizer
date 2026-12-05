//! The player's own MangoHud captures, matched to the ladder preset that was applied when each was taken.
//!
//! Arktimizer refuses to write while ARK runs, so the last apply recorded in `history.tsv` before a capture finished is the configuration that
//! capture measured. Captures taken with no Arktimizer preset applied, with an edited or Auto-Tune refine configuration, or before a preset's
//! `revised` time are ignored.

use crate::bench::{self, MIN_FRAMES};
use crate::mangohud;
use crate::plan::{self, HistoryEntry};
use crate::preset::Presets;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// Logs read at most, newest first. Older captures rarely describe the current game build or driver.
const MAX_LOGS: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Measurement {
    pub preset_id: String,
    /// Median of the matching captures' average fps.
    pub avg_fps: f64,
    /// Median of their 1% lows.
    pub low1: f64,
    pub captures: usize,
    /// Captures left out because they ran far below the others of the same preset (see `consistent`).
    pub outliers: usize,
}

/// Captures of one configuration that disagree by more than this factor point at a launch problem, not the settings.
pub const INCONSISTENT_RATIO: f64 = 1.6;

/// `(avg_fps, low1)` pairs of one configuration, with launches that ran far slower than the best ones removed.
///
/// On the owner's laptop the same Potato settings measured 94 and 43 fps on two launches; GPU power showed frame generation
/// running on one and not the other. A median of the two (68) describes neither. When the spread exceeds `INCONSISTENT_RATIO`,
/// Arktimizer keeps the captures within 25% of the fastest and reports how many it left out.
pub fn consistent(runs: &[(f64, f64)]) -> (Vec<(f64, f64)>, usize) {
    let max = runs.iter().map(|r| r.0).fold(0.0, f64::max);
    let min = runs.iter().map(|r| r.0).fold(f64::INFINITY, f64::min);
    if runs.len() < 2 || max <= min * INCONSISTENT_RATIO {
        return (runs.to_vec(), 0);
    }
    let kept: Vec<(f64, f64)> = runs.iter().copied().filter(|r| r.0 >= max * 0.75).collect();
    let dropped = runs.len() - kept.len();
    (kept, dropped)
}

/// Seconds since the Unix epoch for `YYYY-MM-DDTHH:MM:SSZ`.
pub fn parse_utc(s: &str) -> Option<i64> {
    let s = s.strip_suffix('Z')?;
    let (d, t) = s.split_once('T')?;
    let mut d = d.split('-').map(|x| x.parse::<i64>());
    let (y, m, day) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let mut t = t.split(':').map(|x| x.parse::<i64>());
    let (hh, mm, ss) = (t.next()?.ok()?, t.next()?.ok()?, t.next()?.ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&day) {
        return None;
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// Appended to the applied label when Arktimizer changes frame generation: `Potato+ · frame gen FSR FG 2x`.
pub const FRAME_GEN_SUFFIX: &str = " · frame gen ";

/// The ladder preset a history label names: `Low+` or `Auto-Tune: Low+`. Edited or refined configurations name none.
pub fn preset_for_label<'a>(presets: &'a Presets, label: &str) -> Option<&'a crate::preset::Preset> {
    let name = label.strip_prefix("Auto-Tune: ").unwrap_or(label);
    // A frame-generation change keeps the preset's name with a suffix; the capture details record which method ran.
    let name = name.split(FRAME_GEN_SUFFIX).next().unwrap_or(name).trim();
    presets.ladder().into_iter().find(|p| p.name == name)
}

/// Which preset was in effect at `t` (Unix seconds): the newest history entry at or before it, if it names a ladder preset applied
/// after that preset's last revision.
pub fn preset_at(presets: &Presets, history: &[HistoryEntry], t: i64) -> Option<String> {
    let e = history.iter().filter_map(|e| Some((parse_utc(&e.at)?, e))).filter(|(at, _)| *at <= t).max_by_key(|(at, _)| *at)?.1;
    let p = preset_for_label(presets, &e.label)?;
    let revised = p.revised.as_deref().and_then(parse_utc);
    if revised.is_some_and(|r| parse_utc(&e.at).is_some_and(|at| at < r)) {
        return None;
    }
    Some(p.id.clone())
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// Measurements per ladder preset from the captures in `dir`.
pub fn from_logs(presets: &Presets, history: &[HistoryEntry], dir: &Path) -> Vec<Measurement> {
    let mut by: std::collections::BTreeMap<String, Vec<(f64, f64)>> = Default::default();
    for log in mangohud::list_logs(dir).into_iter().take(MAX_LOGS) {
        let Some(t) = log.modified.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs() as i64) else { continue };
        let Some(id) = preset_at(presets, history, t) else { continue };
        let Ok(l) = bench::read_mangohud(&log.path) else { continue };
        if l.frametimes.len() < MIN_FRAMES {
            continue;
        }
        let m = bench::metrics(&l);
        if !m.avg_fps.is_finite() {
            continue;
        }
        by.entry(id).or_default().push((m.avg_fps, m.low1));
    }
    by.into_iter()
        .map(|(preset_id, runs)| {
            let (kept, outliers) = consistent(&runs);
            let mut a: Vec<f64> = kept.iter().map(|r| r.0).collect();
            let mut l: Vec<f64> = kept.iter().map(|r| r.1).collect();
            Measurement { preset_id, captures: a.len(), avg_fps: median(&mut a), low1: median(&mut l), outliers }
        })
        .collect()
}

/// Measurements from Arktimizer's own capture folder and apply history.
pub fn load(presets: &Presets) -> Vec<Measurement> {
    from_logs(presets, &plan::history(), &mangohud::log_dir())
}

/// Notes about menu settings that change what the numbers mean, from `[Startup]`/main GameUserSettings values.
/// `get` returns a key's current value.
pub fn menu_notes(get: impl Fn(&str) -> Option<String>, nvidia: bool) -> Vec<String> {
    let mut notes = Vec::new();
    let num = |k: &str| get(k).and_then(|v| v.trim().parse::<f64>().ok());
    if num("FrameGenerationMethod").is_some_and(|m| m > 0.0) && num("FrameMultiplier").is_none_or(|x| x > 1.0) {
        notes.push(
            "Frame generation looks enabled in the game menu. MangoHud counts generated frames, so measured fps is roughly double \
             the frames actually rendered, and the game responds at the lower rate."
                .into(),
        );
    }
    if get("FSRQualityMode").is_some_and(|v| v.trim() == "4") && num("EnableDLSS").is_none_or(|d| d < 1.0) {
        let mut n = String::from(
            "FSR is on Ultra Performance, which renders at a third of your resolution on each axis. ASA's heaviest work barely shrinks with \
             resolution, so Performance or Balanced usually costs little and looks far sharper: worth one capture to compare.",
        );
        if nvidia {
            n.push_str(" On an RTX card, DLSS at the same scale looks better than FSR (needs PROTON_ENABLE_NVAPI=1).");
        }
        notes.push(n);
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    fn h(at: &str, label: &str) -> HistoryEntry {
        HistoryEntry { at: at.into(), label: label.into(), settings: 1, files: String::new() }
    }

    #[test]
    fn half_speed_launches_are_set_aside() {
        let (kept, out) = consistent(&[(94.0, 60.0), (43.0, 38.0)]);
        assert_eq!((kept, out), (vec![(94.0, 60.0)], 1));
        let (kept, out) = consistent(&[(88.0, 50.0), (80.0, 45.0)]);
        assert_eq!((kept.len(), out), (2, 0));
    }

    #[test]
    fn utc_parsing() {
        assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_utc("2026-12-05T17:28:00Z"), Some(1_796_491_680));
        assert_eq!(parse_utc("2026-13-05T17:28:00Z"), None);
    }

    #[test]
    fn captures_match_the_last_apply_and_respect_revisions() {
        let cat = Catalog::builtin().unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        // history() returns newest first; order must not matter.
        let hist = vec![h("2026-12-05T18:00:00Z", "Low+ (edited)"), h("2026-12-05T17:50:00Z", "Auto-Tune: Potato"), h("2026-12-05T17:25:10Z", "Auto-Tune: Low+")];
        let t = |s| parse_utc(s).unwrap();
        assert_eq!(preset_at(&ps, &hist, t("2026-12-05T17:20:00Z")), None, "before any apply");
        assert_eq!(preset_at(&ps, &hist, t("2026-12-05T17:27:00Z")), None, "Low+ was revised after this apply");
        assert_eq!(preset_at(&ps, &hist, t("2026-12-05T17:55:00Z")).as_deref(), Some("potato"));
        assert_eq!(preset_at(&ps, &hist, t("2026-12-05T18:10:00Z")), None, "edited configuration");
    }
}
