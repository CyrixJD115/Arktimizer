//! Rough GPU performance lookup and the hardware-based starting recommendation.
//!
//! The estimate only chooses where to start: Auto-Tune and benchmarks decide. Every number shown from here is labelled
//! as an estimate in the GUI.

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::hw::Hardware;
use crate::preset::{Preset, Presets};

const GPUS_TOML: &str = include_str!("../data/gpus.toml");

#[derive(Clone, Debug, Deserialize)]
pub struct GpuEntry {
    #[serde(rename = "m")]
    pub pattern: String,
    #[serde(rename = "s")]
    pub score: u32,
    pub vram: u64,
}

#[derive(Deserialize)]
struct File {
    gpu: Vec<GpuEntry>,
}

pub struct GpuDb {
    pub gpus: Vec<GpuEntry>,
}

impl GpuDb {
    pub fn builtin() -> Result<Self> {
        let f: File = toml::from_str(GPUS_TOML).context("gpus.toml")?;
        Ok(GpuDb { gpus: f.gpu })
    }

    /// Longest pattern contained in the (normalized) name wins, so "rtx 3050 laptop" beats "rtx 3050".
    pub fn lookup(&self, name: &str) -> Option<&GpuEntry> {
        let n = normalize(name);
        self.gpus.iter().filter(|g| n.contains(&g.pattern)).max_by_key(|g| g.pattern.len())
    }
}

fn normalize(name: &str) -> String {
    let n = name.to_ascii_lowercase().replace(['[', ']', '(', ')', '/', ','], " ");
    let n = n.replace("laptop gpu", "laptop").replace("mobile", "laptop").replace(" max-q", "").replace(" max-p", "");
    n.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Expected average fps at 1080p native for ladder preset `i` per 100 score points. Deliberately rough, derived from
/// published ASA benchmarks (GameGPU: RTX 3070 ~25 fps, RTX 4080 ~60 fps at 1080p Epic native) and scaled down per
/// preset. Benchmarks replace it.
/// Average fps per 100 points of GPU score at native 1080p, per ladder preset. The ratios between presets come from the owner's first
/// captures on an RTX 3050 Laptop 4 GB (2026-12-05): Potato ~3.5x the old Low+ (all groups Medium with Lumen), the game's menu Low about
/// half of Potato. The absolute level is set between that laptop's numbers and public ASA results; your own captures replace it.
const FPS_PER_100: &[(&str, f64)] = &[
    ("potato", 40.0),
    ("potatoplus", 37.5),
    ("low", 22.0),
    ("lowplus", 18.5),
    ("medium", 11.5),
    ("high", 7.5),
    ("epic", 5.2),
    ("ultraplus", 3.7),
    ("cinematic", 2.1),
];

/// A preset's frame time in Potato-frame units (Potato = 1), from the cost table.
pub fn frame_units(preset_id: &str) -> f64 {
    let per = |id: &str| FPS_PER_100.iter().find(|(i, _)| *i == id).map(|(_, f)| *f);
    match (per("potato"), per(preset_id)) {
        (Some(a), Some(b)) if b > 0.0 => a / b,
        _ => 1.0,
    }
}

/// `fps` measured or estimated for a preset, adjusted for fine-tuning that adds `delta` Potato-frame units.
pub fn tuned_fps(fps: f64, preset_id: &str, delta: f64) -> f64 {
    let f = frame_units(preset_id);
    fps * f / (f + delta).max(0.1)
}

#[derive(Clone, Debug)]
pub struct Estimate {
    pub preset_id: String,
    pub fps: f64,
    pub source: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// From the GPU table only.
    Table,
    /// The median of this many of the player's own captures of this preset.
    Measured(usize),
    /// Scaled from the player's captures of another preset by the table's ratio between the two.
    Scaled,
}

#[derive(Clone, Debug)]
pub struct Recommendation {
    pub score: Option<u32>,
    pub matched: Option<String>,
    /// Index into `Presets::usable_ladder`.
    pub start_index: usize,
    pub preset_id: String,
    pub estimates: Vec<Estimate>,
    pub notes: Vec<String>,
}

/// Pixel-count scaling: fps rises a little less than linearly as render resolution falls.
/// The render basis Arktimizer estimates at: the player's own resolution (from GameUserSettings.ini, 1080p if unknown) with
/// DLSS/FSR Balanced (1.7x per axis), since upscaling is how ASA is meant to be played on most hardware.
/// Returns the resolution factor for `recommend` and a short description of the basis.
pub fn upscaled_basis(width: Option<u32>, height: Option<u32>) -> (f64, String) {
    let ok = |v: Option<u32>| v.filter(|v| *v >= 320);
    let (w, h) = (ok(width).unwrap_or(1920), ok(height).unwrap_or(1080));
    let factor = resolution_factor((w as f64 / 1.7) as u32, (h as f64 / 1.7) as u32);
    (factor, format!("{w}×{h} with DLSS/FSR Balanced"))
}

pub fn resolution_factor(render_w: u32, render_h: u32) -> f64 {
    let px = (render_w.max(1) as f64) * (render_h.max(1) as f64);
    // UE5 spends much of ASA's frame on work that barely shrinks with resolution (Lumen's surface cache, shadow pages, cloud
    // marching at a fixed budget, Nanite culling), so fps grows with roughly the square root of the pixel saving.
    (1920.0 * 1080.0 / px).powf(0.5)
}

pub fn recommend(
    db: &GpuDb,
    presets: &Presets,
    hw: &Hardware,
    target_fps: f64,
    res_factor: f64,
    measured: &[crate::measured::Measurement],
) -> Recommendation {
    let gpu = hw.primary_gpu();
    let entry = gpu.and_then(|g| db.lookup(&g.name));
    let vram = gpu.map(|g| g.vram_mib).or(entry.map(|e| e.vram));
    let ladder: Vec<&Preset> = presets.usable_ladder(vram);
    let mut notes = Vec::new();
    let score = entry.map(|e| e.score);
    let mut estimates = Vec::new();
    let mut start = 0usize;
    let per = |id: &str| FPS_PER_100.iter().find(|(i, _)| *i == id).map(|(_, f)| *f).unwrap_or(10.0);
    // CPU ceiling: ASA is heavily CPU-bound in bases; few threads cap the frame rate regardless of the GPU.
    let threads = hw.cpu_threads.unwrap_or(8);
    let cpu_cap: f64 = if threads <= 4 { 45.0 } else if threads <= 8 { 75.0 } else { 120.0 };
    let mine: Vec<(usize, &crate::measured::Measurement)> =
        ladder.iter().enumerate().filter_map(|(i, p)| measured.iter().find(|m| m.preset_id == p.id).map(|m| (i, m))).collect();
    if score.is_some() || !mine.is_empty() {
        let top_measured = mine.iter().map(|(_, m)| m.avg_fps).fold(0.0, f64::max);
        for (i, p) in ladder.iter().enumerate() {
            let (fps, source) = if let Some((_, m)) = mine.iter().find(|(j, _)| *j == i) {
                (m.avg_fps, Source::Measured(m.captures))
            } else if let Some((_, m)) = mine.iter().min_by_key(|(j, _)| j.abs_diff(i)) {
                // Measurements already include this machine's CPU limit, resolution, upscaler and frame generation.
                ((m.avg_fps * per(&p.id) / per(&m.preset_id)).min(cpu_cap.max(top_measured)), Source::Scaled)
            } else {
                let mut fps = per(&p.id) * score.unwrap_or(100) as f64 / 100.0 * res_factor;
                if gpu.is_some_and(|g| g.name.to_ascii_lowercase().contains("laptop")) && hw.on_ac == Some(false) {
                    fps *= 0.6;
                }
                (fps.min(cpu_cap), Source::Table)
            };
            // A 10% margin: estimates are coarse, and a preset that only just averages the target dips below it in busy scenes.
            // A measured preset needs no margin.
            let need = if matches!(source, Source::Measured(_)) { target_fps } else { target_fps * 1.1 };
            if fps >= need {
                start = i;
            }
            estimates.push(Estimate { preset_id: p.id.clone(), fps, source });
        }
        let dropped: usize = mine.iter().map(|(_, m)| m.outliers).sum();
        if dropped > 0 {
            notes.insert(
                0,
                format!(
                    "{dropped} capture{} ran at about half the speed of the same settings on another launch and {} left out. That usually means frame generation did not start that time (toggle it off and on in the menu), or the game was still compiling shaders.",
                    if dropped == 1 { "" } else { "s" },
                    if dropped == 1 { "was" } else { "were" }
                ),
            );
        }
        if !mine.is_empty() {
            let n: usize = mine.iter().map(|(_, m)| m.captures).sum();
            let (what, it) = if n == 1 { ("your capture".to_string(), "it") } else { (format!("your {n} captures"), "them") };
            notes.insert(0, format!("Based on {what}. Presets you have not measured are scaled from {it} by Arktimizer's cost table; capture them to replace the estimate."));
        }
    } else {
        notes.push("Your GPU is not in Arktimizer's table, so the starting point is a guess. Auto-Tune will measure it.".into());
        start = ["lowplus", "low"].iter().find_map(|id| ladder.iter().position(|p| p.id == *id)).unwrap_or(0);
    }
    if let Some(v) = vram
        && v <= 5631 {
            notes.push("4 GB of VRAM: textures are capped at Medium and the texture pool is kept inside VRAM. Use DLSS (or FSR) Quality/Balanced rather than lowering resolution scale.".into());
        }
    if hw.cpu_threads.is_some_and(|t| t <= 8) {
        notes.push("8 or fewer CPU threads: large bases and many tames will be CPU-bound; lower settings will not raise fps there.".into());
    }
    if hw.ram_mib.is_some_and(|r| r < 15_000) {
        notes.push("Less than 16 GB of system RAM: ASA uses 11 to 17 GB; expect stutter while new areas load.".into());
    }
    if hw.on_ac == Some(false) {
        notes.push("Running on battery: plug in before benchmarking, or results will be much lower.".into());
    }
    let preset_id = ladder.get(start).map(|p| p.id.clone()).unwrap_or_else(|| "low".into());
    Recommendation { score, matched: entry.map(|e| e.pattern.clone()), start_index: start, preset_id, estimates, notes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::hw::{Gpu, Hardware};

    #[test]
    fn lookup_prefers_specific_names() {
        let db = GpuDb::builtin().unwrap();
        assert_eq!(db.lookup("NVIDIA GeForce RTX 3050 Laptop GPU").unwrap().pattern, "rtx 3050 laptop");
        assert_eq!(db.lookup("NVIDIA GeForce RTX 3050 Ti Laptop GPU").unwrap().pattern, "rtx 3050 ti laptop");
        assert_eq!(db.lookup("NVIDIA GeForce RTX 4070 Ti SUPER").unwrap().pattern, "rtx 4070 ti super");
        // pci.ids names several models per chip; the slowest one matches, which is the safe side.
        assert_eq!(db.lookup("Navi 23 [Radeon RX 6600/6600 XT/6600M]").unwrap().pattern, "rx 6600");
        assert!(db.lookup("Some Unknown GPU").is_none());
    }

    #[test]
    fn recommends_low_tier_for_4gb_laptop() {
        let cat = Catalog::builtin().unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        let db = GpuDb::builtin().unwrap();
        let hw = Hardware {
            gpus: vec![Gpu { name: "NVIDIA GeForce RTX 3050 Laptop GPU".into(), vram_mib: 4096, driver: None, vendor: "NVIDIA" }],
            cpu: None,
            cpu_threads: Some(12),
            ram_mib: Some(31_000),
            has_battery: true,
            on_ac: Some(true),
        };
        let r = recommend(&db, &ps, &hw, 60.0, resolution_factor(1920, 1080), &[]);
        assert!(["potato", "low", "lowplus"].contains(&r.preset_id.as_str()), "{}", r.preset_id);
        assert!(r.estimates.iter().all(|e| e.preset_id != "epic"), "epic needs more VRAM");
    }

    #[test]
    fn measurements_override_and_scale_the_table() {
        let cat = Catalog::builtin().unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        let db = GpuDb::builtin().unwrap();
        let hw = Hardware {
            gpus: vec![Gpu { name: "NVIDIA GeForce RTX 3050 Laptop GPU".into(), vram_mib: 4096, driver: None, vendor: "NVIDIA" }],
            cpu: None,
            cpu_threads: Some(12),
            ram_mib: Some(31_000),
            has_battery: true,
            on_ac: Some(true),
        };
        let m = crate::measured::Measurement { preset_id: "potato".into(), avg_fps: 94.0, low1: 60.0, captures: 1, outliers: 0 };
        let r = recommend(&db, &ps, &hw, 60.0, resolution_factor(1920, 1080), &[m]);
        let get = |id: &str| r.estimates.iter().find(|e| e.preset_id == id).unwrap();
        assert_eq!(get("potato").source, Source::Measured(1));
        assert_eq!(get("potato").fps, 94.0);
        assert_eq!(get("low").source, Source::Scaled);
        assert!(get("low").fps < 94.0, "{}", get("low").fps);
        assert!(r.estimates.iter().all(|e| e.preset_id != "lowplus" && e.preset_id != "medium"), "Low+ and Medium need more than 4 GB");
        assert!(["potatoplus", "low"].contains(&r.preset_id.as_str()), "{}", r.preset_id);
    }
}
