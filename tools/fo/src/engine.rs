//! Applying and reverting a profile in the user's Engine.ini `[SystemSettings]`.
//!
//! Safety rules:
//! - refuse while the game is running;
//! - back up the whole file before every write (to the state dir, never the repo);
//! - touch only the keys the profile names, and remember each key's previous value so revert restores it exactly;
//! - on revert, leave alone any key the user changed after FO set it;
//! - write atomically (temp file + rename).

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};

use crate::ini::IniDoc;
use crate::profile::{Profile, SECTION};
use crate::util::{state_dir, utc_file_stamp, utc_iso};

const KEEP_BACKUPS: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: String,
    pub value: String,
    pub previous: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Applied {
    pub profile: String,
    pub engine_ini: PathBuf,
    pub applied_at: String,
    /// FO created the [SystemSettings] section (and maybe a blank separator line before it).
    pub created_section: bool,
    pub added_separator: bool,
    pub entries: Vec<Entry>,
}

fn state_file() -> PathBuf {
    state_dir().join("applied.state")
}

impl Applied {
    fn serialize(&self) -> String {
        let mut s = format!(
            "# Fidelity Optimizer: profile applied to Engine.ini. Used by 'fo ini revert'. Do not edit.\nprofile\t{}\nengine_ini\t{}\napplied_at\t{}\ncreated_section\t{}\nadded_separator\t{}\n",
            self.profile,
            self.engine_ini.display(),
            self.applied_at,
            u8::from(self.created_section),
            u8::from(self.added_separator)
        );
        for e in &self.entries {
            match &e.previous {
                Some(p) => s.push_str(&format!("set\t{}\t{}\t1\t{}\n", e.key, e.value, p)),
                None => s.push_str(&format!("set\t{}\t{}\t0\t\n", e.key, e.value)),
            }
        }
        s
    }

    fn deserialize(text: &str) -> Result<Self> {
        let mut a = Applied {
            profile: String::new(),
            engine_ini: PathBuf::new(),
            applied_at: String::new(),
            created_section: false,
            added_separator: false,
            entries: Vec::new(),
        };
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                ["profile", v] => a.profile = v.to_string(),
                ["engine_ini", v] => a.engine_ini = PathBuf::from(v),
                ["applied_at", v] => a.applied_at = v.to_string(),
                ["created_section", v] => a.created_section = *v == "1",
                ["added_separator", v] => a.added_separator = *v == "1",
                ["set", k, v, has, prev] => a.entries.push(Entry {
                    key: k.to_string(),
                    value: v.to_string(),
                    previous: (*has == "1").then(|| prev.to_string()),
                }),
                _ => bail!("unreadable line in FO state file: {line:?}"),
            }
        }
        Ok(a)
    }

    pub fn load() -> Result<Option<Self>> {
        match fs::read_to_string(state_file()) {
            Ok(t) => Ok(Some(Self::deserialize(&t).with_context(|| format!("reading {}", state_file().display()))?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).context("reading FO state file"),
        }
    }
}

/// Undo an applied profile inside `doc`. Returns warnings about keys the user changed since.
pub fn revert_in_doc(doc: &mut IniDoc, a: &Applied) -> Vec<String> {
    let mut warnings = Vec::new();
    for e in &a.entries {
        let current = doc.get(SECTION, &e.key);
        if current.as_deref() != Some(e.value.as_str()) {
            warnings.push(format!(
                "{} is {} now, not FO's {}; left as you set it",
                e.key,
                current.as_deref().unwrap_or("absent"),
                e.value
            ));
            continue;
        }
        match &e.previous {
            Some(p) => doc.set(SECTION, &e.key, p),
            None => {
                doc.remove(SECTION, &e.key);
            }
        }
    }
    if a.created_section {
        doc.remove_section_if_empty(SECTION, a.added_separator);
    }
    warnings
}

/// Apply `profile` to `doc`, recording each key's previous value.
pub fn apply_in_doc(doc: &mut IniDoc, profile: &Profile, engine_ini: &Path) -> Applied {
    let created_section = !doc.has_section(SECTION);
    let added_separator = created_section && doc.create_section(SECTION);
    let entries = profile
        .settings
        .iter()
        .map(|s| {
            let previous = doc.get(SECTION, &s.key);
            doc.set(SECTION, &s.key, &s.value);
            Entry { key: s.key.clone(), value: s.value.clone(), previous }
        })
        .collect();
    Applied {
        profile: profile.name.clone(),
        engine_ini: engine_ini.to_path_buf(),
        applied_at: utc_iso(),
        created_section,
        added_separator,
        entries,
    }
}

pub fn read_or_empty(path: &Path) -> Result<IniDoc> {
    if path.exists() { IniDoc::read(path) } else { Ok(IniDoc::empty()) }
}

/// `(key, before, after)` for every [SystemSettings] key that differs.
pub fn diff(before: &IniDoc, after: &IniDoc) -> Vec<(String, Option<String>, Option<String>)> {
    let b = before.section_entries(SECTION);
    let a = after.section_entries(SECTION);
    let mut keys: Vec<String> = Vec::new();
    for (k, _) in b.iter().chain(a.iter()) {
        if !keys.iter().any(|x| x.eq_ignore_ascii_case(k)) {
            keys.push(k.clone());
        }
    }
    keys.into_iter()
        .filter_map(|k| {
            let bv = before.get(SECTION, &k);
            let av = after.get(SECTION, &k);
            (bv != av).then_some((k, bv, av))
        })
        .collect()
}

pub fn check_writable(path: &Path) -> Result<()> {
    if let Ok(m) = fs::metadata(path) {
        if m.permissions().readonly() {
            bail!("{} is read-only. Make it writable first (chmod u+w), or edit it by hand.", path.display());
        }
    }
    Ok(())
}

pub fn backup(path: &Path) -> Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let dir = state_dir().join("backups");
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    // The file as it was before FO first touched it: kept forever, never pruned.
    let original = dir.join("Engine.ini.original.bak");
    if !original.exists() {
        fs::copy(path, &original).with_context(|| format!("backing up to {}", original.display()))?;
    }
    let stamp = utc_file_stamp();
    let dest = (0..)
        .map(|n| dir.join(if n == 0 { format!("Engine.ini.{stamp}.bak") } else { format!("Engine.ini.{stamp}-{n}.bak") }))
        .find(|p| !p.exists())
        .expect("unbounded range");
    fs::copy(path, &dest).with_context(|| format!("backing up to {}", dest.display()))?;
    prune_backups(&dir);
    Ok(Some(dest))
}

fn prune_backups(dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n.starts_with("Engine.ini.2") && n.ends_with(".bak")
            })
        })
        .collect();
    files.sort(); // names embed a sortable UTC stamp
    if files.len() > KEEP_BACKUPS {
        for old in &files[..files.len() - KEEP_BACKUPS] {
            let _ = fs::remove_file(old);
        }
    }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let tmp = path.with_extension("ini.fo-tmp");
    fs::write(&tmp, bytes).with_context(|| format!("writing {}", tmp.display()))?;
    fs::rename(&tmp, path).with_context(|| format!("replacing {}", path.display()))?;
    Ok(())
}

pub fn save_state(a: &Applied) -> Result<()> {
    fs::create_dir_all(state_dir())?;
    fs::write(state_file(), a.serialize()).context("writing FO state file")
}

pub fn clear_state() -> Result<()> {
    match fs::remove_file(state_file()) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context("removing FO state file"),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(pairs: &[(&str, &str)]) -> Profile {
        let mut t = String::from("; name: t\n; memory_tier: 4GB\n; perf_tier: Balanced\n; status: provisional\n[SystemSettings]\n");
        for (k, v) in pairs {
            t.push_str(&format!("{k}={v}\n"));
        }
        Profile::parse(&t, "t").unwrap()
    }

    #[test]
    fn apply_then_revert_restores_original_bytes() {
        let orig = b";METADATA=x\r\n[SystemSettings]\r\nr.User=1\r\nr.B=5\r\n\r\n[Other]\r\nk=v\r\n";
        let mut doc = IniDoc::parse_bytes(orig).unwrap();
        let a = apply_in_doc(&mut doc, &profile(&[("r.B", "6"), ("r.New", "2")]), Path::new("/x"));
        assert_eq!(a.entries[0].previous.as_deref(), Some("5"));
        assert_eq!(a.entries[1].previous, None);
        assert!(!a.created_section);
        let back = Applied::deserialize(&a.serialize()).unwrap();
        assert_eq!(back.entries, a.entries);
        assert!(revert_in_doc(&mut doc, &back).is_empty());
        assert_eq!(doc.to_bytes(), orig);
    }

    #[test]
    fn revert_keeps_user_edits_and_removes_created_section() {
        let orig = b"[Core.System]\r\nPaths=a\r\n";
        let mut doc = IniDoc::parse_bytes(orig).unwrap();
        let a = apply_in_doc(&mut doc, &profile(&[("r.A", "1")]), Path::new("/x"));
        assert!(a.created_section);
        let mut edited = doc.clone();
        edited.set(SECTION, "r.A", "3");
        assert_eq!(revert_in_doc(&mut edited, &a).len(), 1);
        assert!(revert_in_doc(&mut doc, &a).is_empty());
        assert_eq!(doc.to_bytes(), orig);
    }
}
