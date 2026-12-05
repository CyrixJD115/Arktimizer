//! The player's own presets: a named plan saved as a small, shareable TOML file in Arktimizer's state folder.
//!
//! Files may come from other people, so every load runs `Plan::check`: only console variables and allowlisted graphics keys
//! get through, never anything else from GameUserSettings.ini.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::catalog::Catalog;
use crate::plan::{FileKind, Key, Plan};
use crate::util::{state_dir, utc_iso};

#[derive(Serialize, Deserialize)]
struct File {
    name: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    saved_at: String,
    #[serde(default)]
    set: Vec<Line>,
}

#[derive(Serialize, Deserialize)]
struct Line {
    file: String,
    section: String,
    key: String,
    value: String,
}

#[derive(Clone, Debug)]
pub struct UserPreset {
    pub name: String,
    pub note: String,
    pub saved_at: String,
    pub path: PathBuf,
    pub plan: Plan,
}

pub fn dir() -> PathBuf {
    state_dir().join("presets")
}

fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if s.is_empty() { "preset".into() } else { s.chars().take(60).collect() }
}

pub fn to_text(name: &str, note: &str, plan: &Plan) -> Result<String> {
    let f = File {
        name: name.trim().to_string(),
        note: note.to_string(),
        saved_at: utc_iso(),
        set: plan
            .values
            .iter()
            .map(|(k, v)| Line { file: k.file.file_name().into(), section: k.section.clone(), key: k.name.clone(), value: v.clone() })
            .collect(),
    };
    Ok(format!("# Arktimizer preset. Load it from the Presets page, or share the file.\n{}", toml::to_string(&f)?))
}

pub fn parse(text: &str, cat: &Catalog, path: &Path) -> Result<UserPreset> {
    let f: File = toml::from_str(text).context("not an Arktimizer preset file")?;
    if f.name.trim().is_empty() {
        bail!("the preset has no name");
    }
    let mut plan = Plan::default();
    for l in f.set {
        let file = match l.file.as_str() {
            "Engine.ini" => FileKind::Engine,
            "GameUserSettings.ini" => FileKind::Gus,
            o => bail!("unknown file {o}"),
        };
        plan.set(Key { file, section: l.section, name: l.key }, l.value);
    }
    plan.check(cat).context("this preset contains keys Arktimizer will not write")?;
    Ok(UserPreset { name: f.name, note: f.note, saved_at: f.saved_at, path: path.to_path_buf(), plan })
}

/// Save `plan` as a preset; overwrites a preset with the same name. Returns the file path.
pub fn save(name: &str, note: &str, plan: &Plan, cat: &Catalog) -> Result<PathBuf> {
    if name.trim().is_empty() {
        bail!("give the preset a name");
    }
    if plan.is_empty() {
        bail!("nothing to save: the draft is empty");
    }
    plan.check(cat)?;
    fs::create_dir_all(dir())?;
    let path = dir().join(format!("{}.toml", slug(name)));
    fs::write(&path, to_text(name, note, plan)?).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// Every readable preset in the folder (files that fail to parse are returned as errors, not hidden).
pub fn list(cat: &Catalog) -> (Vec<UserPreset>, Vec<String>) {
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    let Ok(rd) = fs::read_dir(dir()) else { return (ok, bad) };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    paths.sort();
    for p in paths {
        match fs::read_to_string(&p).map_err(anyhow::Error::from).and_then(|t| parse(&t, cat, &p)) {
            Ok(u) => ok.push(u),
            Err(e) => bad.push(format!("{}: {e:#}", p.file_name().unwrap_or_default().to_string_lossy())),
        }
    }
    (ok, bad)
}

pub fn delete(path: &Path) -> Result<()> {
    if path.parent() != Some(dir().as_path()) {
        bail!("not an Arktimizer preset file");
    }
    fs::remove_file(path).with_context(|| format!("deleting {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_rejects_private_keys() {
        let cat = Catalog::builtin().unwrap();
        let mut p = Plan::default();
        p.set(Key::engine("r.VolumetricCloud.ViewRaySampleMaxCount"), "200".into());
        p.set(Key::gus("ScalabilityGroups", "sg.TextureQuality"), "1".into());
        let t = to_text("My \"clouds\" preset", "for 4 GB", &p).unwrap();
        let u = parse(&t, &cat, Path::new("x.toml")).unwrap();
        assert_eq!(u.name, "My \"clouds\" preset");
        assert_eq!(u.plan.values, p.values);
        let evil = "name = \"x\"\n[[set]]\nfile = \"GameUserSettings.ini\"\nsection = \"/Script/ShooterGame.ShooterGameUserSettings\"\nkey = \"ServerPassword\"\nvalue = \"x\"\n";
        assert!(parse(evil, &cat, Path::new("e.toml")).is_err());
        assert_eq!(slug("  Low+ for my 3050!! "), "low-for-my-3050");
    }
}
