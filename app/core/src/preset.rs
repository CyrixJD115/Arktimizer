//! Presets (bare bones to beyond the menu) and the VRAM caps applied on top of them.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;

use crate::catalog::Catalog;
use crate::hw::MemoryTier;
use crate::plan::{Key, Plan};

const PRESETS_TOML: &str = include_str!("../data/presets.toml");

/// The eleven scalability groups the game menu exposes.
pub const SG_GROUPS: &[&str] = &[
    "sg.ViewDistanceQuality",
    "sg.AntiAliasingQuality",
    "sg.ShadowQuality",
    "sg.GlobalIlluminationQuality",
    "sg.ReflectionQuality",
    "sg.PostProcessQuality",
    "sg.TextureQuality",
    "sg.EffectsQuality",
    "sg.FoliageQuality",
    "sg.ShadingQuality",
    "sg.LandscapeQuality",
];

#[derive(Clone, Debug, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub tag: String,
    pub ladder: bool,
    pub summary: String,
    pub sg: u8,
    #[serde(default)]
    pub min_vram_mib: u64,
    #[serde(default)]
    pub gus: BTreeMap<String, String>,
    #[serde(default)]
    pub engine: BTreeMap<String, String>,
    #[serde(default)]
    pub nvidia: BTreeMap<String, String>,
    /// UTC time (`YYYY-MM-DDTHH:MM:SSZ`) the definition last changed meaningfully; captures before it measured something else.
    #[serde(default)]
    pub revised: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Cap {
    pub tier: String,
    #[serde(default)]
    pub max_sg: BTreeMap<String, u8>,
    #[serde(default)]
    pub engine: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct File {
    preset: Vec<Preset>,
    cap: Vec<Cap>,
}

pub struct Presets {
    pub presets: Vec<Preset>,
    pub caps: Vec<Cap>,
}

/// What a preset resolves to on given hardware.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hw {
    pub vram_mib: Option<u64>,
    pub nvidia: bool,
}

impl Presets {
    pub fn builtin(cat: &Catalog) -> Result<Self> {
        let f: File = toml::from_str(PRESETS_TOML).context("presets.toml")?;
        let p = Presets { presets: f.preset, caps: f.cap };
        p.check(cat)?;
        Ok(p)
    }

    fn check(&self, cat: &Catalog) -> Result<()> {
        for p in &self.presets {
            if p.sg > 4 {
                bail!("preset {}: sg level {} out of range", p.id, p.sg);
            }
            for (k, v) in p.engine.iter().chain(&p.nvidia) {
                let s = cat.engine(k).with_context(|| format!("preset {}: {k} is not in the catalog", p.id))?;
                s.validate(v).with_context(|| format!("preset {}", p.id))?;
            }
            for (k, v) in &p.gus {
                let s = cat.gus(k).with_context(|| format!("preset {}: {k} is not in the catalog", p.id))?;
                s.validate(v).with_context(|| format!("preset {}", p.id))?;
            }
        }
        for c in &self.caps {
            if MemoryTier::parse(&c.tier).is_none() {
                bail!("cap tier {} unknown", c.tier);
            }
            for k in c.engine.keys() {
                cat.engine(k).with_context(|| format!("cap {}: {k} not in catalog", c.tier))?;
            }
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&Preset> {
        self.presets.iter().find(|p| p.id == id)
    }

    pub fn ladder(&self) -> Vec<&Preset> {
        self.presets.iter().filter(|p| p.ladder).collect()
    }

    pub fn cap_for(&self, vram_mib: Option<u64>) -> Option<&Cap> {
        let tier = MemoryTier::from_vram_mib(vram_mib?);
        self.caps.iter().find(|c| MemoryTier::parse(&c.tier) == Some(tier))
    }

    /// The full plan for preset `p` on `hw`: scalability groups, GUS keys and Engine.ini keys, with VRAM caps applied.
    pub fn resolve(&self, cat: &Catalog, p: &Preset, hw: Hw) -> Plan {
        let mut plan = Plan::default();
        let mut levels: BTreeMap<String, u8> = SG_GROUPS.iter().map(|g| (g.to_string(), p.sg)).collect();
        for (k, v) in &p.gus {
            if let Some(l) = k.starts_with("sg.").then(|| v.parse::<u8>().ok()).flatten() {
                levels.insert(k.clone(), l);
            }
        }
        let cap = self.cap_for(hw.vram_mib);
        if let Some(cap) = cap {
            for (g, max) in &cap.max_sg {
                if let Some(l) = levels.get_mut(g) {
                    *l = (*l).min(*max);
                }
            }
        }
        for (g, l) in levels {
            plan.set(Key::gus("ScalabilityGroups", &g), l.to_string());
        }
        for (k, v) in &p.gus {
            if k.starts_with("sg.") {
                continue;
            }
            let s = cat.gus(k).expect("checked");
            plan.set(Key::gus(s.section(), &s.key), v.clone());
            // The game stores distance-field AO under two keys; keep them in step.
            if k == "bUseDFAO" && !p.gus.contains_key("bUseDistanceFieldAmbientOcclusion") {
                plan.set(Key::gus(s.section(), "bUseDistanceFieldAmbientOcclusion"), v.clone());
            }
        }
        if let Some(cap) = cap {
            for (k, v) in &cap.engine {
                plan.set(Key::engine(k), v.clone());
            }
        }
        for (k, v) in &p.engine {
            // Caps win over presets for VRAM safety, except where the preset is stricter (a smaller page pool).
            let key = Key::engine(k);
            match (plan.get(&key), cap.and_then(|c| c.engine.get(k))) {
                (Some(_), Some(capv)) => {
                    let (a, b) = (v.parse::<f64>().ok(), capv.parse::<f64>().ok());
                    if let (Some(a), Some(b)) = (a, b)
                        && a < b {
                            plan.set(key, v.clone());
                        }
                }
                _ => plan.set(key, v.clone()),
            }
        }
        if hw.nvidia {
            for (k, v) in &p.nvidia {
                plan.set(Key::engine(k), v.clone());
            }
        }
        plan
    }

    /// Ladder presets the hardware has the VRAM for.
    pub fn usable_ladder(&self, vram_mib: Option<u64>) -> Vec<&Preset> {
        self.ladder().into_iter().filter(|p| vram_mib.is_none_or(|v| v >= p.min_vram_mib)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_parse_and_resolve_with_caps() {
        let cat = Catalog::builtin().unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        assert!(ps.ladder().len() >= 6);
        let epic = ps.get("epic").unwrap();
        let four = ps.resolve(&cat, epic, Hw { vram_mib: Some(4096), nvidia: true });
        assert_eq!(four.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).map(String::as_str), Some("1"));
        assert_eq!(four.get(&Key::gus("ScalabilityGroups", "sg.FoliageQuality")).map(String::as_str), Some("3"));
        assert_eq!(four.get(&Key::engine("r.Streaming.LimitPoolSizeToVRAM")).map(String::as_str), Some("1"));
        let big = ps.resolve(&cat, epic, Hw { vram_mib: Some(16384), nvidia: true });
        assert_eq!(big.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).map(String::as_str), Some("3"));
        // Low+ raises textures to Medium while the rest stay Low, and keeps Lumen GI off.
        let lp = ps.resolve(&cat, ps.get("lowplus").unwrap(), Hw::default());
        assert_eq!(lp.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).map(String::as_str), Some("1"));
        assert_eq!(lp.get(&Key::gus("ScalabilityGroups", "sg.GlobalIlluminationQuality")).map(String::as_str), Some("0"));
        assert_eq!(lp.get(&Key::engine("r.DynamicGlobalIlluminationMethod")).map(String::as_str), Some("0"));
        // NVIDIA-only keys are skipped elsewhere.
        let comp = ps.get("competitive").unwrap();
        assert!(ps.resolve(&cat, comp, Hw { vram_mib: None, nvidia: false }).get(&Key::engine("t.Streamline.Reflex.Enable")).is_none());
        let top = |mib| ps.usable_ladder(Some(mib)).last().unwrap().id.clone();
        assert_eq!(top(4096), "low");
        assert_eq!(top(5120), "lowplus");
        assert_eq!(top(6144), "medium");
        assert_eq!(top(8192), "high");
        assert_eq!(top(10240), "epic");
        assert_eq!(top(12288), "ultraplus");
        assert_eq!(top(16384), "cinematic");
    }

    #[test]
    fn stricter_preset_value_beats_cap() {
        let cat = Catalog::builtin().unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        let plan = ps.resolve(&cat, ps.get("lowplus").unwrap(), Hw { vram_mib: Some(4096), nvidia: true });
        assert_eq!(plan.get(&Key::engine("r.Shadow.Virtual.MaxPhysicalPages")).map(String::as_str), Some("2048"));
    }
}
