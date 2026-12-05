//! What a benchmark capture measured: the settings, fine-tuning, frame generation and launch environment in effect,
//! saved next to the MangoHud log as `<log>.fo.toml`.
//!
//! Arktimizer refuses to write while ARK runs, so the configuration on disk when a capture finishes is the one it measured, as long as
//! Arktimizer has applied nothing since. Arktimizer records it then: when it notices a new capture, and for any unrecorded capture with no
//! Arktimizer apply after it. Older captures fall back to the apply history's label.
//!
//! Only graphics values are kept (the catalog's GameUserSettings allowlist and Engine.ini [SystemSettings]) plus launch
//! variables with known graphics, Proton or frame-generation prefixes. Never server names, passwords or console history.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::catalog::Catalog;
use crate::framegen;
use crate::game::Game;
use crate::measured::parse_utc;
use crate::plan::{self, FileKind, HistoryEntry, Key};
use crate::preset::Presets;
use crate::tuning::Tuning;
use crate::util::utc_iso;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Context {
    /// UTC time Arktimizer recorded this.
    pub recorded: String,
    /// The last Arktimizer apply before the capture (history label), if any.
    pub label: String,
    pub applied_at: String,
    /// Settings on disk: `engine:<name>` or `gus:<section>:<name>`.
    pub values: BTreeMap<String, String>,
    /// Launch variables in effect (Steam launch options and Arktimizer's launch wrapper), filtered to graphics-related names.
    pub launch: BTreeMap<String, String>,
    /// Launch wrappers such as gamemoderun.
    pub wrappers: Vec<String>,
}

const LAUNCH_PREFIXES: &[&str] =
    &["PROTON_", "VKD3D_", "DXVK_", "LSFGVK_", "LSFG_", "ENABLE_LSFG", "OPENFG_", "ENABLE_FRAMEFLUX", "FRAMEFLUX_", "WINE_CPU_TOPOLOGY", "__GL_", "__NV_", "RADV_", "MANGOHUD", "VK_INSTANCE_LAYERS", "ARKTIMIZER_MANGOHUD", "FO_MANGOHUD"];

fn launch_var_kept(k: &str) -> bool {
    k != "MANGOHUD_CONFIGFILE" && LAUNCH_PREFIXES.iter().any(|p| k.starts_with(p))
}

pub fn key_string(k: &Key) -> String {
    match k.file {
        FileKind::Engine => format!("engine:{}", k.name),
        FileKind::Gus => format!("gus:{}:{}", k.section, k.name),
    }
}

/// `<dir>/ArkAscended_….csv` -> `<dir>/ArkAscended_….fo.toml`
pub fn sidecar(log: &Path) -> PathBuf {
    log.with_extension("fo.toml")
}

pub fn load(log: &Path) -> Option<Context> {
    toml::from_str(&fs::read_to_string(sidecar(log)).ok()?).ok()
}

fn mtime_secs(p: &Path) -> Option<i64> {
    Some(fs::metadata(p).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64)
}

/// The newest history entry at or before `t`.
pub fn apply_before(history: &[HistoryEntry], t: i64) -> Option<&HistoryEntry> {
    history.iter().filter_map(|e| Some((parse_utc(&e.at)?, e))).filter(|(at, _)| *at <= t).max_by_key(|(at, _)| *at).map(|(_, e)| e)
}

/// Read what is in effect now, as a Context.
pub fn current(game: &Game, cat: &Catalog, history: &[HistoryEntry], t: i64) -> anyhow::Result<Context> {
    let values = plan::current_values(game, cat)?.iter().map(|(k, v)| (key_string(k), v.clone())).collect();
    let mut launch = BTreeMap::new();
    let mut wrappers = Vec::new();
    if let Some((_, opts)) = crate::steam::launch_options().into_iter().next() {
        let line = crate::steam::LaunchLine::parse(&opts);
        let uses_wrapper = line.wrappers.iter().any(|w| crate::framegen::is_wrapper(w));
        for (k, v) in &line.env {
            if launch_var_kept(k) {
                launch.insert(k.clone(), v.clone());
            }
        }
        if uses_wrapper {
            launch.extend(framegen::wrapper_env());
        }
        wrappers = line.wrappers.iter().map(|w| if crate::framegen::is_wrapper(w) { "arktimizer-launch".to_string() } else { w.clone() }).collect();
    }
    let e = apply_before(history, t);
    Ok(Context {
        recorded: utc_iso(),
        label: e.map(|e| e.label.clone()).unwrap_or_default(),
        applied_at: e.map(|e| e.at.clone()).unwrap_or_default(),
        values,
        launch,
        wrappers,
    })
}

/// Record every unrecorded capture in `logs` (newest first) that no Arktimizer apply has followed. Returns how many were recorded.
pub fn record_pending(game: &Game, cat: &Catalog, logs: &[PathBuf]) -> usize {
    let history = plan::history();
    let last_apply = history.iter().filter_map(|e| parse_utc(&e.at)).max();
    let mut n = 0;
    for log in logs.iter().take(20) {
        if sidecar(log).exists() {
            continue;
        }
        let Some(t) = mtime_secs(log) else { continue };
        if last_apply.is_some_and(|a| a > t) {
            break; // this and every older capture predate an apply: the files no longer show what they measured
        }
        let Ok(ctx) = current(game, cat, &history, t) else { break };
        if let Ok(text) = toml::to_string(&ctx)
            && fs::write(sidecar(log), text).is_ok()
        {
            n += 1;
        }
    }
    n
}

/// One line of the capture details: `(label, value)`.
pub type Detail = (&'static str, String);

/// Everything Arktimizer can say about a capture's configuration, for the Benchmark page.
#[derive(Clone, Debug, Default)]
pub struct Described {
    pub settings: String,
    /// The ladder preset the label names.
    pub preset: Option<String>,
    /// Fine-tuning per area that differs from the preset: `(area, level)`.
    pub tuned: Vec<(String, String)>,
    pub frame_gen: (framegen::Method, u32),
    /// Launch variables in effect (for telling what MangoHud counted).
    pub launch: BTreeMap<String, String>,
    pub rows: Vec<Detail>,
    /// Whether the full settings were recorded (false: only the apply history's label is known).
    pub recorded: bool,
}

impl Described {
    /// `(rendered fps, shown fps, what MangoHud counted)` for a capture averaging `avg_fps`.
    pub fn rates(&self, avg_fps: f64) -> (f64, f64, Option<bool>) {
        let (m, x) = self.frame_gen;
        let x = x.max(1) as f64;
        match framegen::hud_counts_generated(m, x as u32, &self.launch, avg_fps) {
            Some(true) => (avg_fps / x, avg_fps, Some(true)),
            Some(false) => (avg_fps, avg_fps * x, Some(false)),
            None => (avg_fps, avg_fps, None),
        }
    }
}

/// The preset a history label names (`Auto-Tune: Potato+ · High`, `Low+ (tuned)`, …).
pub fn preset_in_label<'a>(presets: &'a Presets, label: &str) -> Option<&'a crate::preset::Preset> {
    let name = label.strip_prefix("Auto-Tune: ").unwrap_or(label);
    let name = name.split(" · ").next().unwrap_or(name);
    let name = name.split(" (").next().unwrap_or(name).trim();
    presets.ladder().into_iter().find(|p| p.name == name)
}

pub fn describe(
    ctx: Option<&Context>,
    fallback: Option<&HistoryEntry>,
    cat: &Catalog,
    presets: &Presets,
    tuning: &Tuning,
    hw: crate::preset::Hw,
) -> Described {
    let mut d = Described::default();
    let Some(ctx) = ctx else {
        d.settings = match fallback {
            Some(e) => format!("{} (applied {})", e.label, e.at.replace('T', " ").trim_end_matches('Z')),
            None => "Your own settings (before any Arktimizer apply)".into(),
        };
        d.preset = fallback.and_then(|e| preset_in_label(presets, &e.label)).map(|p| p.name.clone());
        return d;
    };
    d.recorded = true;
    d.settings = if ctx.label.is_empty() { "Your own settings (nothing applied by Arktimizer yet)".into() } else { ctx.label.clone() };
    let get_key = |k: &Key| ctx.values.get(&key_string(k)).cloned();
    let gus = |name: &str| cat.gus(name).and_then(|s| get_key(&Key::gus(s.section(), &s.key)));
    let preset = preset_in_label(presets, &ctx.label);
    d.preset = preset.map(|p| p.name.clone());
    if let Some(p) = preset {
        // An area is "as the preset" when its keys hold what the preset itself resolves to on this hardware; otherwise name the
        // fine-tuning level whose values match, or call it custom (a menu or editor change).
        let as_preset = presets.resolve(cat, p, hw);
        for dim in &tuning.dims {
            let keys: Vec<Key> = dim.levels[0].set.keys().filter(|k| !k.starts_with("sg.")).filter_map(|k| crate::tuning::key_for(cat, k)).collect();
            let same = |a: Option<String>, b: Option<&String>| a.as_deref().map(str::trim) == b.map(|s| s.trim());
            if keys.iter().all(|k| same(get_key(k), as_preset.get(k))) {
                continue;
            }
            let found = dim.levels.iter().position(|l| {
                l.set.iter().filter(|(k, _)| !k.starts_with("sg.")).all(|(k, v)| {
                    let Some(key) = crate::tuning::key_for(cat, k) else { return false };
                    let now = get_key(&key);
                    if v == "-" { now.is_none() || same(now, as_preset.get(&key)) } else { now.as_deref().map(str::trim) == Some(v.as_str()) }
                })
            });
            let level = found.map(|i| dim.levels[i].name.clone()).unwrap_or_else(|| "custom".into());
            d.tuned.push((dim.name.clone(), level));
        }
    }
    d.frame_gen = framegen::active(|k| gus(k), &ctx.launch);
    d.launch = ctx.launch.clone();
    let rows = &mut d.rows;
    let (m, x) = d.frame_gen;
    rows.push((
        "Frame generation",
        if m == framegen::Method::Off { "Off".into() } else { format!("{} {x}x", framegen::info(m).short) },
    ));
    let upscaler = if gus("EnableDLSS").is_some_and(|v| v.trim() == "1" || v.eq_ignore_ascii_case("true")) {
        format!("DLSS (mode {})", gus("DLSSQualityMode").unwrap_or_else(|| "?".into()))
    } else if let Some(v) = gus("FSRQualityMode") {
        let label = cat.gus("FSRQualityMode").and_then(|s| s.option_label(v.trim()).map(str::to_string)).unwrap_or(v);
        format!("FSR {label}")
    } else {
        "Not recorded".into()
    };
    rows.push(("Upscaler", upscaler));
    if let Some(sp) = gus("ScreenPercentage") {
        rows.push(("Resolution scale", sp));
    }
    if let (Some(x), Some(y)) = (gus("ResolutionSizeX"), gus("ResolutionSizeY")) {
        rows.push(("Resolution", format!("{x}×{y}")));
    }
    let vsync = gus("bUseVSync").map(|v| if v.eq_ignore_ascii_case("true") { "on" } else { "off" });
    let limit = gus("FrameRateLimit").and_then(|v| v.trim().parse::<f64>().ok()).map(|f| if f <= 0.0 { "none".to_string() } else { format!("{f:.0} fps") });
    if vsync.is_some() || limit.is_some() {
        rows.push(("V-Sync / frame limit", format!("{} / {}", vsync.unwrap_or("?"), limit.unwrap_or_else(|| "?".into()))));
    }
    let interesting: Vec<String> = ctx
        .launch
        .iter()
        .filter(|(k, _)| !k.starts_with("MANGOHUD") && !k.contains("DLL_PATH") && !k.starts_with("FO_") && !k.starts_with("ARKTIMIZER_"))
        .map(|(k, v)| format!("{k}={v}"))
        .chain(ctx.wrappers.iter().cloned())
        .collect();
    rows.push(("Launch options", if interesting.is_empty() { "none that affect graphics".into() } else { interesting.join("  ") }));
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_preset_fine_tuning_and_frame_generation() {
        let cat = Catalog::builtin().unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        let t = Tuning::builtin(&cat).unwrap();
        let p = ps.get("potatoplus").unwrap();
        let mut levels = t.base_levels("potatoplus");
        let shadows = t.dims.iter().position(|d| d.id == "shadows").unwrap();
        *levels.get_mut("shadows").unwrap() += 1;
        let plan = t.plan_for(&cat, &ps, p, crate::preset::Hw::default(), &levels);
        let mut values: BTreeMap<String, String> = plan.values.iter().map(|(k, v)| (key_string(k), v.clone())).collect();
        values.insert(key_string(&Key::gus("Startup", "FrameGenerationMethod")), "1".into());
        values.insert(key_string(&Key::gus("Startup", "FSRQualityMode")), "4".into());
        let ctx = Context { label: t.label(p, &levels), values, ..Default::default() };
        let d = describe(Some(&ctx), None, &cat, &ps, &t, crate::preset::Hw::default());
        assert_eq!(d.preset.as_deref(), Some("Potato+"));
        assert_eq!(d.tuned.len(), 1, "{:?}", d.tuned);
        assert_eq!(d.tuned[0].0, t.dims[shadows].name);
        assert_eq!(d.frame_gen, (framegen::Method::GameFsr, 2), "FrameMultiplier missing reads as 2x");
        assert!(d.rows.iter().any(|(k, v)| *k == "Upscaler" && v.contains("Ultra Performance")));
        assert_eq!(preset_in_label(&ps, "Auto-Tune: Low+ · Med-High").map(|p| p.id.as_str()), Some("lowplus"));
        assert!(launch_var_kept("PROTON_ENABLE_NVAPI") && !launch_var_kept("SOME_TOKEN") && !launch_var_kept("MANGOHUD_CONFIGFILE"));
    }
}
