//! The settings catalog: every setting Arktimizer knows how to show and edit, with its type, range, cost and evidence.
//!
//! The data lives in `core/data/*.toml` and is compiled into the binary.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::HashMap;

pub const GUS_MAIN: &str = "/Script/ShooterGame.ShooterGameUserSettings";
pub const ENGINE_SECTION: &str = "SystemSettings";

const ENGINE_TOML: &str = include_str!("../data/engine.toml");
const GUS_TOML: &str = include_str!("../data/gus.toml");
const LAUNCH_TOML: &str = include_str!("../data/launch.toml");
const ENV_TOML: &str = include_str!("../data/env.toml");

/// Which file (or launch line) a setting lives in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// Engine.ini `[SystemSettings]`.
    Engine,
    /// GameUserSettings.ini, in the given section.
    Gus(String),
    /// A launch argument after `%command%`.
    Launch,
    /// An environment variable or wrapper before `%command%`.
    Env,
}

impl Target {
    pub fn label(&self) -> &'static str {
        match self {
            Target::Engine => "Engine.ini",
            Target::Gus(_) => "GameUserSettings.ini",
            Target::Launch => "Launch option",
            Target::Env => "Linux / Proton",
        }
    }
    pub fn is_ini(&self) -> bool {
        matches!(self, Target::Engine | Target::Gus(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Bool,
    Int,
    Float,
    Enum,
    Text,
    Flag,
    Wrapper,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Setting {
    #[serde(rename = "k")]
    pub key: String,
    #[serde(rename = "c")]
    pub category: String,
    #[serde(rename = "l")]
    pub label: String,
    #[serde(rename = "t")]
    pub kind: Kind,
    #[serde(rename = "d")]
    pub default: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    #[serde(rename = "o", default)]
    pub options: Vec<(String, String)>,
    /// Performance cost 0-3.
    #[serde(rename = "p", default)]
    pub perf: u8,
    /// VRAM impact 0-3.
    #[serde(rename = "v", default)]
    pub vram: u8,
    /// Visual impact 0-3.
    #[serde(rename = "q", default)]
    pub visual: u8,
    #[serde(rename = "ev")]
    pub evidence: String,
    pub desc: String,
    pub note: Option<String>,
    pub warn: Option<String>,
    #[serde(rename = "adv", default)]
    pub advanced: bool,
    #[serde(default)]
    pub startup: bool,
    #[serde(default)]
    pub myth: bool,
    /// GameUserSettings section (short names: "ScalabilityGroups", "Startup").
    sec: Option<String>,
    /// Env vars: "nvidia" | "amd" | "any".
    pub gpu: Option<String>,
    #[serde(skip, default = "default_target")]
    pub target: Target,
}

fn default_target() -> Target {
    Target::Engine
}

#[derive(Deserialize)]
struct File {
    s: Vec<Setting>,
}

impl Setting {
    /// The GameUserSettings section, for GUS settings.
    pub fn section(&self) -> &str {
        match &self.target {
            Target::Gus(s) => s,
            Target::Engine => ENGINE_SECTION,
            _ => "",
        }
    }

    pub fn is_gus_bool(&self) -> bool {
        matches!(self.target, Target::Gus(_)) && self.kind == Kind::Bool
    }

    /// Render a boolean the way the target file spells it.
    pub fn bool_text(&self, on: bool) -> &'static str {
        match (self.is_gus_bool(), on) {
            (true, true) => "True",
            (true, false) => "False",
            (false, true) => "1",
            (false, false) => "0",
        }
    }

    /// Parse a boolean as either file spells it.
    pub fn parse_bool(v: &str) -> Option<bool> {
        match v.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "on" | "yes" => Some(true),
            "0" | "false" | "off" | "no" => Some(false),
            _ => None,
        }
    }

    pub fn option_label(&self, value: &str) -> Option<&str> {
        self.options.iter().find(|(v, _)| v == value.trim()).map(|(_, l)| l.as_str())
    }

    /// Check (and normalize) a value typed or chosen for this setting.
    pub fn validate(&self, value: &str) -> Result<String> {
        let v = value.trim();
        match self.kind {
            Kind::Bool => match Self::parse_bool(v) {
                Some(b) => Ok(self.bool_text(b).to_string()),
                None => bail!("{} expects on/off", self.key),
            },
            Kind::Int => {
                let n: i64 = v.parse().with_context(|| format!("{} expects a whole number", self.key))?;
                self.check_range(n as f64)?;
                Ok(n.to_string())
            }
            Kind::Float => {
                let n: f64 = v.parse().with_context(|| format!("{} expects a number", self.key))?;
                if !n.is_finite() {
                    bail!("{} expects a finite number", self.key);
                }
                self.check_range(n)?;
                Ok(fmt_num(n))
            }
            Kind::Enum => {
                if self.options.iter().any(|(o, _)| o == v) {
                    Ok(v.to_string())
                } else {
                    bail!("{} accepts {}", self.key, self.options.iter().map(|(o, _)| o.as_str()).collect::<Vec<_>>().join(", "))
                }
            }
            Kind::Text | Kind::Flag | Kind::Wrapper => {
                if v.contains(['\n', '\r']) {
                    bail!("{}: value must be on one line", self.key);
                }
                Ok(v.to_string())
            }
        }
    }

    fn check_range(&self, n: f64) -> Result<()> {
        // Ranges are the slider range; typed values may go a little further but not to absurd values.
        let span = match (self.min, self.max) {
            (Some(a), Some(b)) => (b - a).abs().max(1.0),
            _ => return Ok(()),
        };
        let (lo, hi) = (self.min.unwrap() - span, self.max.unwrap() + span * 4.0);
        if n < lo || n > hi {
            bail!("{} = {} is far outside the sensible range {}..{}", self.key, fmt_num(n), fmt_num(self.min.unwrap()), fmt_num(self.max.unwrap()));
        }
        Ok(())
    }
}

/// `1.50` -> `1.5`, `2.0` -> `2`.
pub fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    let s = format!("{n:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
    pub blurb: &'static str,
}

pub const CATEGORIES: &[Category] = &[
    Category { id: "display", label: "Display & upscaling", blurb: "Resolution scale, anti-aliasing, DLSS/FSR, sharpening" },
    Category { id: "framerate", label: "Frame rate & latency", blurb: "Frame caps, V-Sync, Reflex, frame generation" },
    Category { id: "lighting", label: "Lighting & GI", blurb: "Lumen global illumination, ambient occlusion, sky light" },
    Category { id: "shadows", label: "Shadows", blurb: "Virtual shadow maps, soft shadows, shadow distance" },
    Category { id: "reflections", label: "Reflections", blurb: "Lumen and screen-space reflections" },
    Category { id: "textures", label: "Textures & VRAM", blurb: "Texture pool, streaming, filtering" },
    Category { id: "geometry", label: "Geometry & LOD", blurb: "View distance, Nanite, level of detail, materials" },
    Category { id: "foliage", label: "Foliage & grass", blurb: "Grass, bushes, trees and their interaction" },
    Category { id: "atmosphere", label: "Sky, clouds & fog", blurb: "Volumetric clouds and fog, light shafts" },
    Category { id: "water", label: "Water", blurb: "Water reflections, refraction, underwater" },
    Category { id: "effects", label: "Effects", blurb: "Particles, footprints, insects, paintings" },
    Category { id: "post", label: "Post-processing", blurb: "Bloom, motion blur, depth of field, grain" },
    Category { id: "ark", label: "ARK-specific", blurb: "ASA's own controllers and toggles" },
    Category { id: "performance", label: "Engine & threading", blurb: "Shader caches, async compute, loading" },
];

pub struct Catalog {
    pub settings: Vec<Setting>,
    index: HashMap<(u8, String), usize>,
}

fn target_rank(t: &Target) -> u8 {
    match t {
        Target::Engine => 0,
        Target::Gus(_) => 1,
        Target::Launch => 2,
        Target::Env => 3,
    }
}

impl Catalog {
    pub fn builtin() -> Result<Self> {
        let mut settings = Vec::new();
        for (name, text, target) in [
            ("engine.toml", ENGINE_TOML, 0u8),
            ("gus.toml", GUS_TOML, 1),
            ("launch.toml", LAUNCH_TOML, 2),
            ("env.toml", ENV_TOML, 3),
        ] {
            let f: File = toml::from_str(text).with_context(|| format!("catalog {name}"))?;
            for mut s in f.s {
                s.target = match target {
                    0 => Target::Engine,
                    1 => Target::Gus(match s.sec.as_deref() {
                        None => GUS_MAIN.to_string(),
                        Some(short) => short.to_string(),
                    }),
                    2 => Target::Launch,
                    _ => Target::Env,
                };
                settings.push(s);
            }
        }
        let mut index = HashMap::new();
        for (i, s) in settings.iter().enumerate() {
            if index.insert((target_rank(&s.target), s.key.to_ascii_lowercase()), i).is_some() {
                bail!("catalog: duplicate key {}", s.key);
            }
            if s.kind == Kind::Enum && s.options.is_empty() {
                bail!("catalog: enum {} has no options", s.key);
            }
            if s.target.is_ini() && !CATEGORIES.iter().any(|c| c.id == s.category) {
                bail!("catalog: {} has unknown category {}", s.key, s.category);
            }
        }
        Ok(Catalog { settings, index })
    }

    pub fn engine(&self, key: &str) -> Option<&Setting> {
        self.index.get(&(0, key.to_ascii_lowercase())).map(|i| &self.settings[*i])
    }

    pub fn gus(&self, key: &str) -> Option<&Setting> {
        self.index.get(&(1, key.to_ascii_lowercase())).map(|i| &self.settings[*i])
    }

    pub fn ini_settings(&self) -> impl Iterator<Item = &Setting> {
        self.settings.iter().filter(|s| s.target.is_ini())
    }

    pub fn launch_settings(&self) -> impl Iterator<Item = &Setting> {
        self.settings.iter().filter(|s| s.target == Target::Launch)
    }

    pub fn env_settings(&self) -> impl Iterator<Item = &Setting> {
        self.settings.iter().filter(|s| s.target == Target::Env)
    }

    /// GUS `(section, key)` pairs Arktimizer may read and write. Nothing else in GameUserSettings.ini is ever read out.
    pub fn gus_allowlist(&self) -> Vec<(String, String)> {
        self.settings
            .iter()
            .filter_map(|s| match &s.target {
                Target::Gus(sec) => Some((sec.clone(), s.key.clone())),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_parses_and_is_consistent() {
        let c = Catalog::builtin().unwrap();
        assert!(c.ini_settings().count() > 150, "{}", c.ini_settings().count());
        for s in &c.settings {
            if let (Some(a), Some(b)) = (s.min, s.max) {
                assert!(a < b, "{} min >= max", s.key);
            }
            assert!(s.perf <= 3 && s.vram <= 3 && s.visual <= 3, "{} badge out of range", s.key);
            if let Some(d) = &s.default
                && s.kind != Kind::Text {
                    s.validate(d).unwrap_or_else(|e| panic!("default of {}: {e}", s.key));
                }
            if s.target == Target::Engine {
                assert!(s.key.contains('.'), "{} is not cvar-shaped", s.key);
                assert!(!s.key.starts_with("sg."), "{}: sg.* belongs in GameUserSettings", s.key);
            }
        }
        assert!(c.engine("R.VOLUMETRICCLOUD").is_some());
        assert_eq!(c.gus("sg.TextureQuality").unwrap().section(), "ScalabilityGroups");
        assert_eq!(c.gus("bUseSSAO").unwrap().section(), GUS_MAIN);
    }

    #[test]
    fn validation_normalizes() {
        let c = Catalog::builtin().unwrap();
        let ssao = c.gus("bUseSSAO").unwrap();
        assert_eq!(ssao.validate("1").unwrap(), "True");
        assert_eq!(c.engine("r.VolumetricCloud").unwrap().validate("true").unwrap(), "1");
        assert_eq!(c.engine("r.ViewDistanceScale").unwrap().validate("1.50").unwrap(), "1.5");
        assert!(c.engine("r.ViewDistanceScale").unwrap().validate("abc").is_err());
        assert!(c.engine("r.ViewDistanceScale").unwrap().validate("1000").is_err());
        assert!(c.engine("r.AntiAliasingMethod").unwrap().validate("3").is_err());
    }

    /// Every Engine.ini name in the catalog must exist in the installed game binary (when the game is installed here).
    #[test]
    fn gus_keys_exist_in_local_binary() {
        // Menu keys are reflected property names, stored as plain ASCII (unlike cvar names, which are UTF-16).
        let Ok(game) = crate::game::locate(None) else { return };
        let Ok(bytes) = std::fs::read(game.exe()) else { return };
        let mut ascii = std::collections::HashSet::new();
        let mut cur = Vec::new();
        for &b in &bytes {
            if b.is_ascii_alphanumeric() || b == b'_' || b == b'.' {
                cur.push(b);
            } else {
                if cur.len() >= 4 {
                    ascii.insert(String::from_utf8_lossy(&cur).to_ascii_lowercase());
                }
                cur.clear();
            }
        }
        // [Startup] keys are read by name through the config system, so they appear as UTF-16 text instead.
        let Ok(utf16) = crate::cvars::scan(&game.exe()) else { return };
        let c = Catalog::builtin().unwrap();
        let missing: Vec<&str> = c
            .settings
            .iter()
            .filter(|s| matches!(s.target, Target::Gus(_)) && !s.key.starts_with("sg."))
            .filter(|s| !ascii.contains(&s.key.to_ascii_lowercase()) && !utf16.has(&s.key))
            .map(|s| s.key.as_str())
            .collect();
        assert!(missing.is_empty(), "GameUserSettings keys not in this build: {missing:?}");
    }

    #[test]
    fn engine_names_exist_in_local_binary() {
        let Ok(game) = crate::game::locate(None) else { return };
        let Ok(strings) = crate::cvars::scan(&game.exe()) else { return };
        let c = Catalog::builtin().unwrap();
        let missing: Vec<&str> =
            c.settings.iter().filter(|s| s.target == Target::Engine && !strings.has(&s.key)).map(|s| s.key.as_str()).collect();
        assert!(missing.is_empty(), "catalog cvars not in this build: {missing:?}");
        // Launch arguments: those marked as verified must exist; those marked absent must not. The linker may store
        // a string as the tail of a longer one ("ResY=" inside "pResY="), so a match may be a suffix.
        let lower: Vec<String> = strings.all.iter().map(|s| s.trim().to_ascii_lowercase()).collect();
        let found = |w: &str| {
            let w = w.to_ascii_lowercase();
            lower.iter().any(|s| s == &w || s.ends_with(&format!("{w}=")) || s.ends_with(&w) && s.len() > w.len() && !s.as_bytes()[s.len() - w.len() - 1].is_ascii_alphanumeric())
        };
        for s in c.settings.iter().filter(|s| s.target == Target::Launch) {
            let word = s.key.trim_start_matches('-').trim_end_matches('=');
            match s.evidence.split('+').next() {
                Some("binary") => assert!(found(word), "launch argument {} not found in this build", s.key),
                // "-high" is a generic word ("High" exists as a UI string); "-maxMem=" stands for several non-UE options.
                Some("absent") if !matches!(s.key.as_str(), "-high" | "-maxMem=") => {
                    assert!(!found(word), "launch argument {} is marked absent but exists", s.key)
                }
                _ => {}
            }
        }
    }
}
