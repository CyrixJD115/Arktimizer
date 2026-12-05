//! Arktimizer profiles: `profiles/*.ini` files with a metadata header and a `[SystemSettings]` block.
//! The repository's profiles are compiled into the binary, so `fo` works when copied anywhere.

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

use crate::hw::MemoryTier;

pub const SECTION: &str = "SystemSettings";

const BUILTIN: &[(&str, &str)] = &[("4gb-starter", include_str!("../../../profiles/4gb-starter.ini"))];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerfTier {
    Entry,
    Performance,
    Balanced,
    HighFidelity,
}

impl PerfTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Entry => "Entry",
            Self::Performance => "Performance",
            Self::Balanced => "Balanced",
            Self::HighFidelity => "High Fidelity",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().replace([' ', '-', '_'], "").as_str() {
            "entry" => Some(Self::Entry),
            "performance" => Some(Self::Performance),
            "balanced" => Some(Self::Balanced),
            "highfidelity" => Some(Self::HighFidelity),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not benchmarked: a starting point to test, not a result (D-011).
    Provisional,
    /// Every value has a benchmark record.
    Measured,
}

#[derive(Clone, Debug)]
pub struct Setting {
    pub key: String,
    pub value: String,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub memory_tier: MemoryTier,
    pub perf_tier: PerfTier,
    pub status: Status,
    pub summary: String,
    pub settings: Vec<Setting>,
}

fn valid_cvar_name(k: &str) -> bool {
    k.contains('.') && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

impl Profile {
    pub fn parse(text: &str, origin: &str) -> Result<Self> {
        let (mut name, mut mem, mut perf, mut status, mut summary) = (None, None, None, None, String::new());
        let mut settings = Vec::new();
        let mut in_section = false;
        let mut note: Vec<String> = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            let at = || format!("{origin}:{}", n + 1);
            if line.is_empty() {
                note.clear();
                continue;
            }
            if let Some(c) = line.strip_prefix(';') {
                let c = c.trim();
                if !in_section {
                    if let Some((k, v)) = c.split_once(':') {
                        let v = v.trim().to_string();
                        match k.trim() {
                            "name" => name = Some(v),
                            "memory_tier" => mem = Some(MemoryTier::parse(&v).with_context(|| format!("{}: bad memory_tier {v:?}", at()))?),
                            "perf_tier" => perf = Some(PerfTier::parse(&v).with_context(|| format!("{}: bad perf_tier {v:?}", at()))?),
                            "status" => {
                                status = Some(match v.as_str() {
                                    "provisional" => Status::Provisional,
                                    "measured" => Status::Measured,
                                    _ => bail!("{}: status must be provisional or measured", at()),
                                })
                            }
                            "summary" => summary = v,
                            _ => {}
                        }
                    }
                } else {
                    note.push(c.to_string());
                }
                continue;
            }
            if line.starts_with('[') {
                if !line.eq_ignore_ascii_case(&format!("[{SECTION}]")) {
                    bail!("{}: profiles may only contain a [{SECTION}] section", at());
                }
                in_section = true;
                continue;
            }
            if !in_section {
                bail!("{}: setting outside [{SECTION}]", at());
            }
            let (k, v) = line.split_once('=').with_context(|| format!("{}: expected key=value", at()))?;
            let (k, v) = (k.trim(), v.trim());
            if !valid_cvar_name(k) {
                bail!("{}: {k:?} is not a console-variable name", at());
            }
            if k.to_ascii_lowercase().starts_with("sg.") {
                bail!("{}: {k} is a menu (scalability) setting; Arktimizer leaves those to the game menu (D-005)", at());
            }
            if v.is_empty() || v.contains('\t') {
                bail!("{}: bad value for {k}", at());
            }
            if settings.iter().any(|s: &Setting| s.key.eq_ignore_ascii_case(k)) {
                bail!("{}: {k} appears twice", at());
            }
            settings.push(Setting { key: k.to_string(), value: v.to_string(), note: note.join(" ") });
            note.clear();
        }
        let p = Profile {
            name: name.with_context(|| format!("{origin}: missing '; name:'"))?,
            memory_tier: mem.with_context(|| format!("{origin}: missing '; memory_tier:'"))?,
            perf_tier: perf.with_context(|| format!("{origin}: missing '; perf_tier:'"))?,
            status: status.with_context(|| format!("{origin}: missing '; status:'"))?,
            summary,
            settings,
        };
        if p.settings.is_empty() {
            bail!("{origin}: profile has no settings");
        }
        Ok(p)
    }
}

pub fn builtin() -> Vec<Profile> {
    BUILTIN
        .iter()
        .map(|(id, text)| Profile::parse(text, &format!("builtin:{id}")).expect("built-in profile must parse (checked by tests)"))
        .collect()
}

/// A built-in profile name, or a path to a profile file.
pub fn load(name_or_path: &str) -> Result<Profile> {
    let p = Path::new(name_or_path);
    if name_or_path.contains('/') || name_or_path.ends_with(".ini") {
        let text = fs::read_to_string(p).with_context(|| format!("reading profile {}", p.display()))?;
        return Profile::parse(&text, name_or_path);
    }
    builtin()
        .into_iter()
        .find(|pr| pr.name.eq_ignore_ascii_case(name_or_path))
        .with_context(|| {
            let names: Vec<String> = builtin().iter().map(|p| p.name.clone()).collect();
            format!("no profile named {name_or_path:?}. Built-in: {}", names.join(", "))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_parse() {
        assert!(!builtin().is_empty());
    }

    #[test]
    fn rejects_sg_and_bad_names() {
        let head = "; name: t\n; memory_tier: 4GB\n; perf_tier: Balanced\n; status: provisional\n[SystemSettings]\n";
        assert!(Profile::parse(&format!("{head}sg.ShadowQuality=1\n"), "t").is_err());
        assert!(Profile::parse(&format!("{head}notacvar=1\n"), "t").is_err());
        let ok = Profile::parse(&format!("{head}; why\nr.X=1\n"), "t").unwrap();
        assert_eq!(ok.settings[0].note, "why");
    }
}
