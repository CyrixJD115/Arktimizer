//! Plans and transactions: Arktimizer's overrides across Engine.ini and GameUserSettings.ini, applied and reverted as one.
//!
//! Model: the game's files as they were before Arktimizer = "original". Arktimizer keeps exactly one applied plan on top of it, recorded
//! in a state file with every key's previous value. Applying a new plan first takes the old one off (in memory), then
//! puts the new one on, and writes each file once. An empty plan is a full revert.
//!
//! Safety rules (D-014, D-015):
//! - refuse while the game is running (it rewrites GameUserSettings.ini on exit);
//! - back up each file before every write, to the private state dir (0600: GameUserSettings.ini holds server passwords);
//! - touch only the keys the plan names; in GameUserSettings.ini only allowlisted graphics keys;
//! - on revert, leave alone any key the user changed after Arktimizer set it;
//! - write atomically (temp file + rename), keeping the file's permissions.

use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::catalog::{Catalog, ENGINE_SECTION};
use crate::game::{self, Game};
use crate::ini::IniDoc;
use crate::util::{state_dir, utc_file_stamp, utc_iso};

const KEEP_BACKUPS: usize = 30;
const STATE_FILE: &str = "applied-v2.state";
const HISTORY_FILE: &str = "history.tsv";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FileKind {
    Engine,
    Gus,
}

impl FileKind {
    fn code(self) -> &'static str {
        match self {
            FileKind::Engine => "E",
            FileKind::Gus => "G",
        }
    }
    fn from_code(s: &str) -> Option<Self> {
        match s {
            "E" => Some(FileKind::Engine),
            "G" => Some(FileKind::Gus),
            _ => None,
        }
    }
    pub fn file_name(self) -> &'static str {
        match self {
            FileKind::Engine => "Engine.ini",
            FileKind::Gus => "GameUserSettings.ini",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    pub file: FileKind,
    pub section: String,
    pub name: String,
}

impl Key {
    pub fn engine(name: &str) -> Self {
        Key { file: FileKind::Engine, section: ENGINE_SECTION.to_string(), name: name.to_string() }
    }
    pub fn gus(section: &str, name: &str) -> Self {
        Key { file: FileKind::Gus, section: section.to_string(), name: name.to_string() }
    }
}

/// Desired Arktimizer overrides. Keys absent from the plan keep (or return to) their original values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub values: BTreeMap<Key, String>,
}

impl Plan {
    pub fn set(&mut self, k: Key, v: String) {
        self.values.insert(k, v);
    }
    pub fn get(&self, k: &Key) -> Option<&String> {
        self.values.get(k)
    }
    pub fn remove(&mut self, k: &Key) -> Option<String> {
        self.values.remove(k)
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Reject anything that cannot be written safely: unknown GUS keys, sg.* in Engine.ini, malformed names or values.
    pub fn check(&self, cat: &Catalog) -> Result<()> {
        let allow: BTreeSet<(String, String)> =
            cat.gus_allowlist().into_iter().map(|(s, k)| (s.to_ascii_lowercase(), k.to_ascii_lowercase())).collect();
        for (k, v) in &self.values {
            if v.contains(['\n', '\r', '\t']) {
                bail!("{}: values must be one line without tabs", k.name);
            }
            match k.file {
                FileKind::Engine => {
                    if !valid_cvar_name(&k.name) {
                        bail!("{:?} is not a console-variable name", k.name);
                    }
                    if k.name.to_ascii_lowercase().starts_with("sg.") {
                        bail!("{}: scalability groups belong in GameUserSettings.ini (D-005)", k.name);
                    }
                }
                FileKind::Gus => {
                    if !allow.contains(&(k.section.to_ascii_lowercase(), k.name.to_ascii_lowercase())) {
                        bail!("{} [{}] is not an allowlisted graphics key; Arktimizer will not write it", k.name, k.section);
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn valid_cvar_name(k: &str) -> bool {
    !k.is_empty()
        && k.len() < 128
        && k.contains('.')
        && k.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && k.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: Key,
    pub value: String,
    pub previous: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Applied {
    pub label: String,
    pub applied_at: String,
    pub engine_ini: PathBuf,
    pub gus_ini: PathBuf,
    /// Sections Arktimizer created, with whether a blank separator line was added before each.
    pub created: Vec<(FileKind, String, bool)>,
    pub entries: Vec<Entry>,
}

fn state_file() -> PathBuf {
    state_dir().join(STATE_FILE)
}

impl Applied {
    fn serialize(&self) -> String {
        let mut s = format!(
            "# Arktimizer: settings Arktimizer applied, with the values they replaced. Used to revert. Do not edit.\nversion\t2\nlabel\t{}\napplied_at\t{}\nengine_ini\t{}\ngus_ini\t{}\n",
            self.label.replace(['\t', '\n'], " "),
            self.applied_at,
            self.engine_ini.display(),
            self.gus_ini.display()
        );
        for (f, sec, sep) in &self.created {
            s.push_str(&format!("created\t{}\t{}\t{}\n", f.code(), sec, u8::from(*sep)));
        }
        for e in &self.entries {
            let (has, prev) = match &e.previous {
                Some(p) => ("1", p.as_str()),
                None => ("0", ""),
            };
            s.push_str(&format!("set\t{}\t{}\t{}\t{}\t{}\t{}\n", e.key.file.code(), e.key.section, e.key.name, e.value, has, prev));
        }
        s
    }

    fn deserialize(text: &str) -> Result<Self> {
        let mut a = Applied::default();
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                ["version", v] if *v == "2" => {}
                ["version", v] => bail!("unsupported Arktimizer state version {v}"),
                ["label", v] => a.label = v.to_string(),
                ["applied_at", v] => a.applied_at = v.to_string(),
                ["engine_ini", v] => a.engine_ini = PathBuf::from(v),
                ["gus_ini", v] => a.gus_ini = PathBuf::from(v),
                ["created", fk, sec, sep] => {
                    let fk = FileKind::from_code(fk).context("bad file code")?;
                    a.created.push((fk, sec.to_string(), *sep == "1"));
                }
                ["set", fk, sec, k, v, has, prev] => a.entries.push(Entry {
                    key: Key { file: FileKind::from_code(fk).context("bad file code")?, section: sec.to_string(), name: k.to_string() },
                    value: v.to_string(),
                    previous: (*has == "1").then(|| prev.to_string()),
                }),
                _ => bail!("unreadable line in Arktimizer state file: {line:?}"),
            }
        }
        Ok(a)
    }

    pub fn load() -> Result<Option<Self>> {
        match fs::read_to_string(state_file()) {
            Ok(t) => Ok(Some(Self::deserialize(&t).with_context(|| format!("reading {}", state_file().display()))?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).context("reading Arktimizer state file"),
        }
    }

    /// The plan this state represents.
    pub fn plan(&self) -> Plan {
        Plan { values: self.entries.iter().map(|e| (e.key.clone(), e.value.clone())).collect() }
    }
}

/// The two documents Arktimizer edits, in memory.
#[derive(Clone)]
pub struct Docs {
    pub engine: IniDoc,
    pub gus: Option<IniDoc>,
}

impl Docs {
    pub fn read(game: &Game) -> Result<Self> {
        let engine = if game.engine_ini().exists() { IniDoc::read(&game.engine_ini())? } else { IniDoc::empty() };
        let gus = if game.game_user_settings().exists() { Some(IniDoc::read(&game.game_user_settings())?) } else { None };
        Ok(Docs { engine, gus })
    }

    fn doc(&self, f: FileKind) -> Option<&IniDoc> {
        match f {
            FileKind::Engine => Some(&self.engine),
            FileKind::Gus => self.gus.as_ref(),
        }
    }

    fn doc_mut(&mut self, f: FileKind) -> Option<&mut IniDoc> {
        match f {
            FileKind::Engine => Some(&mut self.engine),
            FileKind::Gus => self.gus.as_mut(),
        }
    }

    pub fn get(&self, k: &Key) -> Option<String> {
        self.doc(k.file)?.get(&k.section, &k.name)
    }
}

/// Take an applied plan off `docs`. Returns warnings about keys the user changed since.
pub fn revert_in_docs(docs: &mut Docs, a: &Applied) -> Vec<String> {
    let mut warnings = Vec::new();
    for e in a.entries.iter().rev() {
        let Some(doc) = docs.doc_mut(e.key.file) else { continue };
        let current = doc.get(&e.key.section, &e.key.name);
        if current.as_deref() != Some(e.value.as_str()) {
            warnings.push(format!(
                "{} is {} now, not Arktimizer's {}; left as you set it",
                e.key.name,
                current.as_deref().unwrap_or("absent"),
                e.value
            ));
            continue;
        }
        match &e.previous {
            Some(p) => doc.set(&e.key.section, &e.key.name, p),
            None => {
                doc.remove(&e.key.section, &e.key.name);
            }
        }
    }
    for (f, sec, sep) in a.created.iter().rev() {
        if let Some(doc) = docs.doc_mut(*f) {
            doc.remove_section_if_empty(sec, *sep);
        }
    }
    warnings
}

/// Put `plan` on `docs`, recording previous values.
/// Sections Arktimizer created while applying: `(file, section, blank line added before it)`.
pub type Created = Vec<(FileKind, String, bool)>;

pub fn apply_in_docs(docs: &mut Docs, plan: &Plan) -> Result<(Created, Vec<Entry>)> {
    let mut created = Vec::new();
    let mut entries = Vec::new();
    for (k, v) in &plan.values {
        let Some(doc) = docs.doc_mut(k.file) else {
            bail!("GameUserSettings.ini does not exist yet. Start ARK once so it creates its settings, then apply again.");
        };
        if !doc.has_section(&k.section) {
            let sep = doc.create_section(&k.section);
            created.push((k.file, k.section.clone(), sep));
        }
        let previous = doc.get(&k.section, &k.name);
        doc.set(&k.section, &k.name, v);
        entries.push(Entry { key: k.clone(), value: v.clone(), previous });
    }
    Ok((created, entries))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub key: Key,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Compute the documents after replacing the applied plan with `plan`, without writing anything.
pub fn stage(game: &Game, plan: &Plan) -> Result<(Docs, Docs, Applied, Vec<String>)> {
    let before = Docs::read(game)?;
    let mut docs = before.clone();
    let mut warnings = Vec::new();
    if let Some(old) = Applied::load()? {
        if old.engine_ini != game.engine_ini() {
            warnings.push(format!(
                "Arktimizer's last apply was to a different install ({}); its record was set aside",
                old.engine_ini.display()
            ));
        } else {
            warnings.extend(revert_in_docs(&mut docs, &old));
        }
    }
    let (created, entries) = apply_in_docs(&mut docs, plan)?;
    let applied = Applied {
        label: String::new(),
        applied_at: utc_iso(),
        engine_ini: game.engine_ini(),
        gus_ini: game.game_user_settings(),
        created,
        entries,
    };
    Ok((before, docs, applied, warnings))
}

/// Every key whose value would change if `plan` replaced the applied plan.
pub fn preview(game: &Game, plan: &Plan) -> Result<(Vec<Change>, Vec<String>)> {
    let (before, after, _, warnings) = stage(game, plan)?;
    let mut keys: BTreeSet<Key> = plan.values.keys().cloned().collect();
    if let Some(old) = Applied::load()? {
        keys.extend(old.entries.into_iter().map(|e| e.key));
    }
    let changes = keys
        .into_iter()
        .filter_map(|k| {
            let (b, a) = (before.get(&k), after.get(&k));
            (b != a).then_some(Change { key: k, before: b, after: a })
        })
        .collect();
    Ok((changes, warnings))
}

#[derive(Debug, Default)]
pub struct Report {
    pub warnings: Vec<String>,
    pub backups: Vec<PathBuf>,
    pub written: Vec<PathBuf>,
    pub entries: usize,
}

/// Replace the applied plan with `plan` on disk. An empty plan reverts everything.
pub fn apply(game: &Game, cat: &Catalog, plan: &Plan, label: &str) -> Result<Report> {
    plan.check(cat)?;
    game::ensure_not_running()?;
    let (before, after, mut applied, warnings) = stage(game, plan)?;
    applied.label = label.to_string();
    let mut report = Report { warnings, entries: applied.entries.len(), ..Default::default() };
    let pairs = [
        (FileKind::Engine, game.engine_ini(), Some(&before.engine), Some(&after.engine)),
        (FileKind::Gus, game.game_user_settings(), before.gus.as_ref(), after.gus.as_ref()),
    ];
    for (kind, path, b, a) in pairs {
        let (Some(b), Some(a)) = (b, a) else { continue };
        let new = a.to_bytes();
        let unchanged = if path.exists() { b.to_bytes() == new } else { new.is_empty() };
        if unchanged {
            continue;
        }
        check_writable(&path)?;
        if let Some(bk) = backup(&path, kind)? {
            report.backups.push(bk);
        }
        write_atomic(&path, &new)?;
        report.written.push(path);
    }
    if applied.entries.is_empty() {
        clear_state()?;
    } else {
        save_state(&applied)?;
    }
    let _ = append_history(label, applied.entries.len(), &report.written);
    Ok(report)
}

/// Current values of every catalog INI setting plus any other Engine.ini [SystemSettings] key.
/// From GameUserSettings.ini only allowlisted keys are read out.
pub fn current_values(game: &Game, cat: &Catalog) -> Result<BTreeMap<Key, String>> {
    let docs = Docs::read(game)?;
    let mut out = BTreeMap::new();
    for (k, v) in docs.engine.section_entries(ENGINE_SECTION) {
        out.insert(Key::engine(&k), v);
    }
    if let Some(gus) = &docs.gus {
        for (sec, k) in cat.gus_allowlist() {
            if let Some(v) = gus.get(&sec, &k) {
                out.insert(Key::gus(&sec, &k), v);
            }
        }
    }
    Ok(out)
}

pub fn check_writable(path: &Path) -> Result<()> {
    if let Ok(m) = fs::metadata(path)
        && m.permissions().readonly() {
            bail!(
                "{} is read-only (some guides tell you to lock it). Make it writable first (chmod u+w), or edit it by hand.",
                path.display()
            );
        }
    Ok(())
}

pub fn backup_dir() -> PathBuf {
    state_dir().join("backups")
}

fn private_dir(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

fn private_copy(from: &Path, to: &Path) -> Result<()> {
    let bytes = fs::read(from).with_context(|| format!("reading {}", from.display()))?;
    let mut o = fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o.open(to).with_context(|| format!("creating {}", to.display()))?;
    f.write_all(&bytes).with_context(|| format!("writing {}", to.display()))?;
    Ok(())
}

pub fn backup(path: &Path, kind: FileKind) -> Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let dir = backup_dir();
    private_dir(&dir)?;
    let name = kind.file_name();
    // The file as it was before Arktimizer first touched it: kept forever, never pruned.
    let original = dir.join(format!("{name}.original.bak"));
    if !original.exists() {
        private_copy(path, &original)?;
    }
    let stamp = utc_file_stamp();
    let dest = (0..)
        .map(|n| dir.join(if n == 0 { format!("{name}.{stamp}.bak") } else { format!("{name}.{stamp}-{n}.bak") }))
        .find(|p| !p.exists())
        .expect("unbounded range");
    private_copy(path, &dest)?;
    prune_backups(&dir, name);
    Ok(Some(dest))
}

fn prune_backups(dir: &Path, name: &str) {
    let prefix = format!("{name}.2");
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&prefix) && n.to_string_lossy().ends_with(".bak")))
        .collect();
    files.sort();
    if files.len() > KEEP_BACKUPS {
        for old in &files[..files.len() - KEEP_BACKUPS] {
            let _ = fs::remove_file(old);
        }
    }
}

#[derive(Clone, Debug)]
pub struct BackupFile {
    pub path: PathBuf,
    pub kind: FileKind,
    pub original: bool,
    pub size: u64,
}

pub fn list_backups() -> Vec<BackupFile> {
    let Ok(rd) = fs::read_dir(backup_dir()) else { return Vec::new() };
    let mut out: Vec<BackupFile> = rd
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            let kind = if n.starts_with("Engine.ini.") {
                FileKind::Engine
            } else if n.starts_with("GameUserSettings.ini.") {
                FileKind::Gus
            } else {
                return None;
            };
            n.ends_with(".bak").then(|| BackupFile {
                original: n.contains(".original."),
                size: e.metadata().map(|m| m.len()).unwrap_or(0),
                path: e.path(),
                kind,
            })
        })
        .collect();
    out.sort_by(|a, b| b.original.cmp(&a.original).then(b.path.cmp(&a.path)));
    out
}

/// Put a backup back in place (after backing up the current file). Clears Arktimizer's applied record, since it no longer matches.
pub fn restore_backup(game: &Game, b: &BackupFile) -> Result<PathBuf> {
    game::ensure_not_running()?;
    let target = match b.kind {
        FileKind::Engine => game.engine_ini(),
        FileKind::Gus => game.game_user_settings(),
    };
    check_writable(&target)?;
    let bytes = fs::read(&b.path).with_context(|| format!("reading {}", b.path.display()))?;
    backup(&target, b.kind)?;
    write_atomic(&target, &bytes)?;
    clear_state()?;
    let _ = append_history(&format!("restored {}", b.path.file_name().unwrap_or_default().to_string_lossy()), 0, std::slice::from_ref(&target));
    Ok(target)
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let tmp = path.with_extension("ini.fo-tmp");
    fs::write(&tmp, bytes).with_context(|| format!("writing {}", tmp.display()))?;
    if let Ok(m) = fs::metadata(path) {
        let _ = fs::set_permissions(&tmp, m.permissions());
    }
    fs::rename(&tmp, path).with_context(|| format!("replacing {}", path.display()))?;
    Ok(())
}

fn save_state(a: &Applied) -> Result<()> {
    private_dir(&state_dir())?;
    fs::write(state_file(), a.serialize()).context("writing Arktimizer state file")
}

pub fn clear_state() -> Result<()> {
    match fs::remove_file(state_file()) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context("removing Arktimizer state file"),
        _ => Ok(()),
    }
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub at: String,
    pub label: String,
    pub settings: usize,
    pub files: String,
}

fn append_history(label: &str, n: usize, files: &[PathBuf]) -> Result<()> {
    private_dir(&state_dir())?;
    let names: Vec<String> = files.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()).collect();
    let mut f = fs::OpenOptions::new().create(true).append(true).open(state_dir().join(HISTORY_FILE))?;
    writeln!(f, "{}\t{}\t{}\t{}", utc_iso(), label.replace(['\t', '\n'], " "), n, names.join(","))?;
    Ok(())
}

pub fn history() -> Vec<HistoryEntry> {
    let Ok(t) = fs::read_to_string(state_dir().join(HISTORY_FILE)) else { return Vec::new() };
    let mut v: Vec<HistoryEntry> = t
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 4).then(|| HistoryEntry {
                at: f[0].to_string(),
                label: f[1].to_string(),
                settings: f[2].parse().unwrap_or(0),
                files: f[3].to_string(),
            })
        })
        .collect();
    v.reverse();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn docs(engine: &[u8], gus: &[u8]) -> Docs {
        Docs { engine: IniDoc::parse_bytes(engine).unwrap(), gus: Some(IniDoc::parse_bytes(gus).unwrap()) }
    }

    const ENG: &[u8] = b";METADATA=(Diff=true)\r\n[Core.System]\r\nPaths=a\r\n";
    const GUS: &[u8] = b"[/Script/ShooterGame.ShooterGameUserSettings]\r\nbUseSSAO=True\r\nServerPassword=hunter2\r\n\r\n[ScalabilityGroups]\r\nsg.TextureQuality=3\r\n";

    #[test]
    fn apply_then_revert_is_byte_identical_across_files() {
        let mut d = docs(ENG, GUS);
        let mut plan = Plan::default();
        plan.set(Key::engine("r.VolumetricCloud"), "0".into());
        plan.set(Key::gus("ScalabilityGroups", "sg.TextureQuality"), "1".into());
        plan.set(Key::gus(crate::catalog::GUS_MAIN, "bUseSSAO"), "False".into());
        let (created, entries) = apply_in_docs(&mut d, &plan).unwrap();
        assert_eq!(created.len(), 1);
        let a = Applied { label: "t".into(), created, entries, ..Default::default() };
        let back = Applied::deserialize(&a.serialize()).unwrap();
        assert_eq!(back.entries, a.entries);
        assert_eq!(d.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).as_deref(), Some("1"));
        assert!(revert_in_docs(&mut d, &back).is_empty());
        assert_eq!(d.engine.to_bytes(), ENG);
        assert_eq!(d.gus.unwrap().to_bytes(), GUS);
    }

    #[test]
    fn reapply_replaces_previous_plan() {
        let mut d = docs(ENG, GUS);
        let mut p1 = Plan::default();
        p1.set(Key::engine("r.A.B"), "1".into());
        p1.set(Key::engine("r.C.D"), "2".into());
        let (created, entries) = apply_in_docs(&mut d, &p1).unwrap();
        let a1 = Applied { created, entries, ..Default::default() };
        // second plan: drops r.A.B, changes r.C.D
        revert_in_docs(&mut d, &a1);
        let mut p2 = Plan::default();
        p2.set(Key::engine("r.C.D"), "3".into());
        let (created, entries) = apply_in_docs(&mut d, &p2).unwrap();
        assert_eq!(d.get(&Key::engine("r.A.B")), None);
        assert_eq!(entries[0].previous, None);
        let a2 = Applied { created, entries, ..Default::default() };
        revert_in_docs(&mut d, &a2);
        assert_eq!(d.engine.to_bytes(), ENG);
    }

    #[test]
    fn reapply_after_drift_restores_fo_values_and_latest_user_choice() {
        let mut d = docs(ENG, GUS);
        let mut p = Plan::default();
        p.set(Key::engine("r.VolumetricCloud"), "0".into());
        p.set(Key::gus("ScalabilityGroups", "sg.TextureQuality"), "1".into());
        let (created, entries) = apply_in_docs(&mut d, &p).unwrap();
        let a1 = Applied { created, entries, ..Default::default() };
        // The game drops Arktimizer's Engine.ini key on exit; the player picks High textures in the menu.
        d.engine.remove(ENGINE_SECTION, "r.VolumetricCloud");
        d.gus.as_mut().unwrap().set("ScalabilityGroups", "sg.TextureQuality", "2");
        // Re-apply the same plan.
        assert_eq!(revert_in_docs(&mut d, &a1).len(), 2, "both drifted keys are reported and left alone");
        let (created, entries) = apply_in_docs(&mut d, &p).unwrap();
        assert_eq!(d.get(&Key::engine("r.VolumetricCloud")).as_deref(), Some("0"));
        assert_eq!(d.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).as_deref(), Some("1"));
        // A later full revert returns to the player's latest menu choice, and Engine.ini to its original bytes.
        let a2 = Applied { created, entries, ..Default::default() };
        assert!(revert_in_docs(&mut d, &a2).is_empty());
        assert_eq!(d.engine.to_bytes(), ENG);
        assert_eq!(d.get(&Key::gus("ScalabilityGroups", "sg.TextureQuality")).as_deref(), Some("2"));
    }

    #[test]
    fn plan_check_blocks_non_graphics_gus_keys() {
        let cat = Catalog::builtin().unwrap();
        let mut p = Plan::default();
        p.set(Key::gus(crate::catalog::GUS_MAIN, "ServerPassword"), "x".into());
        assert!(p.check(&cat).is_err());
        let mut p = Plan::default();
        p.set(Key::engine("sg.TextureQuality"), "1".into());
        assert!(p.check(&cat).is_err());
        let mut p = Plan::default();
        p.set(Key::engine("r.Foo Bar"), "1".into());
        assert!(p.check(&cat).is_err());
        let mut p = Plan::default();
        p.set(Key::engine("r.Any.Real.Cvar"), "1".into());
        p.set(Key::gus("ScalabilityGroups", "sg.ShadowQuality"), "2".into());
        p.check(&cat).unwrap();
    }
}
