//! Fine-tuner: quality dimensions (shadows, fog, clouds, …) layered on top of a preset. Data: `data/tuning.toml`.
//! Shift 0 is always exactly the preset; a dimension only overrides the preset when its level differs from the preset's base.

use crate::catalog::Catalog;
use crate::plan::{Key, Plan};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Add;

#[derive(Clone, Debug, Deserialize)]
pub struct Level {
    pub name: String,
    pub cost: f64,
    pub value: u8,
    pub set: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Dim {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub base: BTreeMap<String, usize>,
    #[serde(rename = "level")]
    pub levels: Vec<Level>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tweak {
    pub key: String,
    pub value: String,
    pub kind: String,
    pub cost: f64,
    pub gain: u8,
    pub why: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tuning {
    #[serde(rename = "dim")]
    pub dims: Vec<Dim>,
    #[serde(rename = "tweak", default)]
    pub tweaks: Vec<Tweak>,
}

/// The catalog key a tuning key names (GameUserSettings first, then Engine.ini).
pub fn key_for(cat: &Catalog, k: &str) -> Option<Key> {
    if let Some(s) = cat.gus(k) {
        return Some(Key::gus(s.section(), &s.key));
    }
    cat.engine(k).map(|s| Key::engine(&s.key))
}

impl Tuning {
    pub fn builtin(cat: &Catalog) -> Result<Self> {
        let t: Tuning = toml::from_str(include_str!("../data/tuning.toml")).context("parsing tuning.toml")?;
        for d in &t.dims {
            let keys: BTreeSet<&String> = d.levels.first().context("dimension without levels")?.set.keys().collect();
            for l in &d.levels {
                if l.set.keys().collect::<BTreeSet<_>>() != keys {
                    bail!("{} / {}: every level must set the same keys", d.id, l.name);
                }
                for k in l.set.keys() {
                    key_for(cat, k).with_context(|| format!("{}: {k} not in catalog", d.id))?;
                }
            }
            if let Some((p, b)) = d.base.iter().find(|(_, b)| **b >= d.levels.len()) {
                bail!("{}: base level {b} for {p} out of range", d.id);
            }
        }
        for tw in &t.tweaks {
            key_for(cat, &tw.key).with_context(|| format!("tweak {} not in catalog", tw.key))?;
        }
        Ok(t)
    }

    pub fn dim(&self, id: &str) -> Option<&Dim> {
        self.dims.iter().find(|d| d.id == id)
    }

    /// The level each dimension is built around for `preset_id` (0 where the preset names none).
    pub fn base_levels(&self, preset_id: &str) -> BTreeMap<String, usize> {
        self.dims.iter().map(|d| (d.id.clone(), d.base.get(preset_id).copied().unwrap_or(0))).collect()
    }

    /// Every dimension shifted by `shift` steps from the preset's base (sub-level Low = -1, Medium = 0, High = +1).
    pub fn shifted(&self, preset_id: &str, shift: i32) -> BTreeMap<String, usize> {
        let base = self.base_levels(preset_id);
        self.dims
            .iter()
            .map(|d| {
                let b = base[&d.id] as i32;
                (d.id.clone(), (b + shift).clamp(0, d.levels.len() as i32 - 1) as usize)
            })
            .collect()
    }

    /// The Med-High sub-level: halfway between the preset (Medium) and High. Starting from the preset, it raises the areas that
    /// buy the most look per frame first, and stops once it has spent about half of what the full High step would cost.
    /// Areas already at their top level are skipped, so it differs from High whenever High raises two or more areas.
    pub fn med_high(&self, preset_id: &str) -> BTreeMap<String, usize> {
        let mut levels = self.base_levels(preset_id);
        let mut steps: Vec<(f64, f64, &str)> = self
            .dims
            .iter()
            .filter_map(|d| {
                let b = levels[&d.id];
                let (cur, next) = (d.levels.get(b)?, d.levels.get(b + 1)?);
                let dc = (next.cost - cur.cost).max(0.0);
                Some((next.value as f64 / dc.add(0.02), dc, d.id.as_str()))
            })
            .collect();
        steps.sort_by(|a, b| b.0.total_cmp(&a.0));
        let budget = steps.iter().map(|s| s.1).sum::<f64>() / 2.0;
        let mut spent = 0.0;
        for (i, (_, dc, id)) in steps.iter().enumerate() {
            // Always take the best step, then keep going while the total stays within half of High's cost.
            if i > 0 && spent + dc > budget + 1e-9 {
                continue;
            }
            spent += dc;
            *levels.get_mut(*id).expect("dim") += 1;
        }
        levels
    }

    /// Levels for a named sub-level: `low`, `medium` (the preset as designed), `medhigh` or `high`.
    pub fn sub_levels(&self, preset_id: &str, sub: &str) -> Option<BTreeMap<String, usize>> {
        Some(match sub.trim().to_ascii_lowercase().replace(['-', ' ', '_', '+'], "").as_str() {
            "low" | "lower" => self.shifted(preset_id, -1),
            "medium" | "med" | "mid" | "0" => self.shifted(preset_id, 0),
            "medhigh" | "mediumhigh" | "mh" => self.med_high(preset_id),
            "high" | "higher" => self.shifted(preset_id, 1),
            _ => return None,
        })
    }

    /// Override `plan` (the resolved preset) for every dimension whose chosen level differs from the preset's base.
    /// `max_sg`: the VRAM cap's scalability limits, re-applied afterwards.
    pub fn apply(&self, cat: &Catalog, plan: &mut Plan, preset_id: &str, levels: &BTreeMap<String, usize>, max_sg: &BTreeMap<String, u8>) {
        let base = self.base_levels(preset_id);
        for d in &self.dims {
            let Some(&l) = levels.get(&d.id) else { continue };
            if base.get(&d.id) == Some(&l) {
                continue;
            }
            let Some(level) = d.levels.get(l) else { continue };
            for (k, v) in &level.set {
                let Some(key) = key_for(cat, k) else { continue };
                let v = match (k.as_str(), max_sg.get(k), v.parse::<u8>()) {
                    (_, Some(max), Ok(n)) if k.starts_with("sg.") => n.min(*max).to_string(),
                    _ => v.clone(),
                };
                if v == "-" {
                    plan.remove(&key);
                } else {
                    plan.set(key, v.clone());
                }
                // The game stores distance-field AO under two keys; keep them in step.
                if k == "bUseDFAO"
                    && let Some(k2) = key_for(cat, "bUseDistanceFieldAmbientOcclusion")
                {
                    plan.set(k2, v);
                }
            }
        }
    }

    /// The preset resolved for this machine with `levels` applied on top.
    pub fn plan_for(&self, cat: &Catalog, presets: &crate::preset::Presets, p: &crate::preset::Preset, hw: crate::preset::Hw, levels: &BTreeMap<String, usize>) -> Plan {
        let mut plan = presets.resolve(cat, p, hw);
        let max_sg = presets.cap_for(hw.vram_mib).map(|c| c.max_sg.clone()).unwrap_or_default();
        self.apply(cat, &mut plan, &p.id, levels, &max_sg);
        plan
    }

    /// Levels from a sub-level (`low`/`medium`/`high`, or a step count such as `-2`) plus per-dimension choices
    /// (`shadows=2` or `shadows=low`, matched against the start of the level name).
    pub fn parse_levels(&self, preset_id: &str, sub: Option<&str>, dims: &[String]) -> Result<BTreeMap<String, usize>> {
        let mut levels = match sub {
            None => self.shifted(preset_id, 0),
            Some(s) => match self.sub_levels(preset_id, s) {
                Some(l) => l,
                None => {
                    let n = s.trim().parse::<i32>().with_context(|| format!("sub-level {s}: use low, medium, medhigh, high or a step count"))?;
                    self.shifted(preset_id, n)
                }
            },
        };
        for d in dims {
            let (id, v) = d.split_once('=').with_context(|| format!("{d}: expected dimension=level"))?;
            let dim = self.dim(id.trim()).with_context(|| format!("no dimension {id}; known: {}", self.dims.iter().map(|d| d.id.as_str()).collect::<Vec<_>>().join(", ")))?;
            let v = v.trim();
            let l = match v.parse::<usize>() {
                Ok(n) if n < dim.levels.len() => n,
                _ => dim
                    .levels
                    .iter()
                    .position(|l| l.name.to_ascii_lowercase().starts_with(&v.to_ascii_lowercase()))
                    .with_context(|| format!("{id}: no level {v}"))?,
            };
            levels.insert(dim.id.clone(), l);
        }
        Ok(levels)
    }

    /// History label: the preset name, "Potato+ · High" for a uniform shift, or "Potato+ (tuned)".
    pub fn label(&self, preset: &crate::preset::Preset, levels: &BTreeMap<String, usize>) -> String {
        if *levels == self.base_levels(&preset.id) {
            return preset.name.clone();
        }
        for (shift, word) in [(-1, "Low"), (1, "High"), (-2, "Lowest"), (2, "Highest")] {
            if *levels == self.shifted(&preset.id, shift) {
                return format!("{} · {word}", preset.name);
            }
        }
        if *levels == self.med_high(&preset.id) {
            return format!("{} · Med-High", preset.name);
        }
        format!("{} (tuned)", preset.name)
    }

    /// Auto-Tune upgrades for `preset_id`, best visual value per frame cost first: one step up in each dimension (`dim:<id>`),
    /// then the "nicer" tweaks (`tweak:<key>`).
    pub fn refine_order(&self, preset_id: &str) -> Vec<String> {
        let base = self.base_levels(preset_id);
        let mut v: Vec<(f64, String)> = self
            .dims
            .iter()
            .filter_map(|d| {
                let b = base[&d.id];
                let (cur, next) = (d.levels.get(b)?, d.levels.get(b + 1)?);
                Some((next.value as f64 / (next.cost - cur.cost).max(0.0).add(0.02), format!("dim:{}", d.id)))
            })
            .collect();
        v.extend(self.tweaks.iter().filter(|t| t.kind == "nicer").map(|t| (t.gain as f64 / t.cost.max(0.0).add(0.02), format!("tweak:{}", t.key))));
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().map(|(_, u)| u).collect()
    }

    /// Savings for the cheapest preset when nothing passes, most frame time saved per visual loss first: the "cheaper" tweaks
    /// (`save:<key>`), then one step down in each dimension that has room (`down:<id>`).
    pub fn rescue_order(&self, preset_id: &str) -> Vec<String> {
        let base = self.base_levels(preset_id);
        let mut v: Vec<(f64, String)> = self.tweaks.iter().filter(|t| t.kind == "cheaper").map(|t| (-t.cost / 0.01, format!("save:{}", t.key))).collect();
        v.extend(self.dims.iter().filter_map(|d| {
            let b = base[&d.id];
            let (cur, prev) = (d.levels.get(b)?, d.levels.get(b.checked_sub(1)?)?);
            Some(((cur.cost - prev.cost) / (cur.value as f64 + 1.0), format!("down:{}", d.id)))
        }));
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().map(|(_, u)| u).collect()
    }

    /// The plan for a preset plus Auto-Tune upgrades (`dim:`, `down:`, `tweak:`, `save:`).
    pub fn candidate_plan(&self, cat: &Catalog, base: &Plan, preset_id: &str, upgrades: &[String], max_sg: &BTreeMap<String, u8>) -> Plan {
        let mut plan = base.clone();
        let mut levels = self.base_levels(preset_id);
        for u in upgrades {
            if let Some(id) = u.strip_prefix("dim:") {
                if let (Some(l), Some(d)) = (levels.get_mut(id), self.dim(id)) {
                    *l = (*l + 1).min(d.levels.len() - 1);
                }
            } else if let Some(id) = u.strip_prefix("down:")
                && let Some(l) = levels.get_mut(id)
            {
                *l = l.saturating_sub(1);
            }
        }
        self.apply(cat, &mut plan, preset_id, &levels, max_sg);
        for u in upgrades {
            if let Some(k) = u.strip_prefix("tweak:").or_else(|| u.strip_prefix("save:"))
                && let (Some(t), Some(key)) = (self.tweaks.iter().find(|t| t.key == k), key_for(cat, k))
            {
                plan.set(key, t.value.clone());
            }
        }
        plan
    }

    /// Readable name of an upgrade, e.g. "Shadows ↑ Low" or "tweak r.FidelityFX.FSR.Sharpness=0.3".
    pub fn upgrade_label(&self, preset_id: &str, u: &str) -> String {
        let base = self.base_levels(preset_id);
        let step = |id: &str, up: bool| {
            self.dim(id)
                .and_then(|d| {
                    let b = base[&d.id];
                    let l = if up { b + 1 } else { b.checked_sub(1)? };
                    Some(format!("{} {} {}", d.name, if up { "↑" } else { "↓" }, d.levels.get(l)?.name))
                })
                .unwrap_or_else(|| u.to_string())
        };
        if let Some(id) = u.strip_prefix("dim:") {
            step(id, true)
        } else if let Some(id) = u.strip_prefix("down:") {
            step(id, false)
        } else if let Some(k) = u.strip_prefix("tweak:").or_else(|| u.strip_prefix("save:")) {
            self.tweaks.iter().find(|t| t.key == k).map(|t| format!("{}={}", t.key, t.value)).unwrap_or_else(|| k.to_string())
        } else {
            u.to_string()
        }
    }

    /// Estimated extra frame cost of `levels` against the preset's base, in Potato-frame units.
    pub fn cost_delta(&self, preset_id: &str, levels: &BTreeMap<String, usize>) -> f64 {
        let base = self.base_levels(preset_id);
        self.dims
            .iter()
            .filter_map(|d| {
                let (b, l) = (base[&d.id], *levels.get(&d.id)?);
                Some(d.levels.get(l)?.cost - d.levels.get(b)?.cost)
            })
            .sum()
    }

    /// Short label for the changes, e.g. "Shadows: Low, Clouds: Medium (128)".
    pub fn describe(&self, preset_id: &str, levels: &BTreeMap<String, usize>) -> String {
        let base = self.base_levels(preset_id);
        let parts: Vec<String> = self
            .dims
            .iter()
            .filter_map(|d| {
                let l = *levels.get(&d.id)?;
                (l != base[&d.id]).then(|| format!("{}: {}", d.name, d.levels[l].name))
            })
            .collect();
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset::{Hw, Presets};

    #[test]
    fn dimensions_validate_cover_the_ladder_and_shift() {
        let cat = Catalog::builtin().unwrap();
        let t = Tuning::builtin(&cat).unwrap();
        let ps = Presets::builtin(&cat).unwrap();
        for d in &t.dims {
            for p in ps.ladder() {
                assert!(d.base.contains_key(&p.id), "{} has no base level for {}", d.id, p.id);
            }
        }
        // Shift 0 leaves the preset untouched.
        let p = ps.get("potatoplus").unwrap();
        let plan = ps.resolve(&cat, p, Hw::default());
        let mut same = plan.clone();
        t.apply(&cat, &mut same, "potatoplus", &t.shifted("potatoplus", 0), &BTreeMap::new());
        assert_eq!(same.values, plan.values);
        // Higher raises shadows from Off to Low, which removes the r.ShadowQuality=0 override, and costs frame time.
        let hi = t.shifted("potatoplus", 1);
        let mut up = plan.clone();
        t.apply(&cat, &mut up, "potatoplus", &hi, &BTreeMap::new());
        assert!(up.get(&Key::engine("r.ShadowQuality")).is_none());
        assert!(t.cost_delta("potatoplus", &hi) > 0.0);
        // VRAM caps still hold.
        let cap = BTreeMap::from([("sg.TextureQuality".to_string(), 1u8)]);
        let mut capped = plan.clone();
        t.apply(&cat, &mut capped, "potatoplus", &t.shifted("potatoplus", 5), &cap);
        assert_eq!(capped.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).map(String::as_str), Some("1"));
        // Auto-Tune orders: cheap, high-value steps first (clouds/fog/god rays/shadows before Lumen), and every name resolves.
        // On Low+ the next lighting step is Lumen (expensive), so it comes after the next shadow step.
        let order = t.refine_order("lowplus");
        let pos = |u: &str| order.iter().position(|x| x == u).unwrap();
        assert!(pos("dim:shadows") < pos("dim:lighting"));
        let order = t.refine_order("potatoplus");
        for u in order.iter().chain(&t.rescue_order("potato")) {
            assert!(!t.upgrade_label("potatoplus", u).contains(':') || u.starts_with("tweak:") || u.starts_with("save:"), "{u}");
        }
        let c = t.candidate_plan(&cat, &plan, "potatoplus", &["dim:clouds".into(), "tweak:r.FidelityFX.FSR.Sharpness".into()], &BTreeMap::new());
        assert_eq!(c.get(&Key::engine("r.VolumetricCloud.ViewRaySampleMaxCount")).map(String::as_str), Some("128"));
        assert_eq!(c.get(&Key::engine("r.FidelityFX.FSR.Sharpness")).map(String::as_str), Some("0.3"));
    }

    #[test]
    fn med_high_sits_between_medium_and_high_for_every_preset() {
        let cat = Catalog::builtin().unwrap();
        let ps = crate::preset::Presets::builtin(&cat).unwrap();
        let t = Tuning::builtin(&cat).unwrap();
        for p in ps.ladder() {
            let (mid, mh, high) = (t.shifted(&p.id, 0), t.med_high(&p.id), t.shifted(&p.id, 1));
            for d in &t.dims {
                assert!(mid[&d.id] <= mh[&d.id] && mh[&d.id] <= high[&d.id], "{} {}", p.id, d.id);
            }
            let (c_mh, c_high) = (t.cost_delta(&p.id, &mh), t.cost_delta(&p.id, &high));
            if mid != high {
                assert!(mh != mid, "{}: Med-High raises at least one area", p.id);
                assert!(c_mh <= c_high + 1e-9, "{}", p.id);
            }
            if t.dims.iter().filter(|d| high[&d.id] > mid[&d.id]).count() >= 2 {
                assert!(mh != high && c_mh < c_high, "{}: Med-High is cheaper than High", p.id);
            }
            assert_eq!(t.sub_levels(&p.id, "med-high"), Some(mh.clone()));
            if mh != mid && mh != high {
                assert!(t.label(p, &mh).ends_with("Med-High"));
            }
        }
    }
}
