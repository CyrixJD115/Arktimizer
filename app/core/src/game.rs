//! Locating the ASA install (Steam on Linux), its config files, and whether the game is running.
//!
//! Privacy: GameUserSettings.ini and PrimalConsole.ini hold server addresses and passwords. Arktimizer reads only an
//! allowlist of graphics keys from GameUserSettings.ini and never reads PrimalConsole.ini.

use anyhow::{Result, bail};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::ini::IniDoc;

pub const APP_ID: &str = "2399830";
pub const INSTALL_DIR: &str = "ARK Survival Ascended";
/// The build Arktimizer's cvar evidence was collected on (research/data/CVAR_CHECK_build26821536.md).
pub const EVIDENCE_BUILD: &str = "26821536";

pub struct Game {
    pub root: PathBuf,
    pub build_id: Option<String>,
}

impl Game {
    pub fn exe(&self) -> PathBuf {
        self.root.join("ShooterGame/Binaries/Win64/ArkAscended.exe")
    }
    pub fn config_dir(&self) -> PathBuf {
        self.root.join("ShooterGame/Saved/Config/Windows")
    }
    pub fn engine_ini(&self) -> PathBuf {
        self.config_dir().join("Engine.ini")
    }
    pub fn game_user_settings(&self) -> PathBuf {
        self.config_dir().join("GameUserSettings.ini")
    }
}

/// Find the install: `--game-dir`, then `$ARKTIMIZER_GAME_DIR` (or the older `$FO_GAME_DIR`), then every Steam library.
pub fn locate(override_dir: Option<&Path>) -> Result<Game> {
    let explicit = override_dir.map(Path::to_path_buf).or_else(|| env::var_os("ARKTIMIZER_GAME_DIR").or_else(|| env::var_os("FO_GAME_DIR")).map(PathBuf::from));
    if let Some(root) = explicit {
        if !root.join("ShooterGame").is_dir() {
            bail!("{} does not look like an ASA install (no ShooterGame folder)", root.display());
        }
        // <library>/steamapps/common/<dir> -> <library>/steamapps
        let build_id = root.parent().and_then(Path::parent).and_then(read_build_id);
        return Ok(Game { root, build_id });
    }
    for lib in steam_libraries() {
        let root = lib.join("steamapps/common").join(INSTALL_DIR);
        if root.join("ShooterGame").is_dir() {
            let build_id = read_build_id(&lib.join("steamapps"));
            return Ok(Game { root, build_id });
        }
    }
    bail!("ARK: Survival Ascended was not found in any Steam library. Pass --game-dir \"/path/to/{INSTALL_DIR}\".")
}

fn read_build_id(steamapps: &Path) -> Option<String> {
    let text = fs::read_to_string(steamapps.join(format!("appmanifest_{APP_ID}.acf"))).ok()?;
    vdf_values(&text, "buildid").into_iter().next()
}

pub fn steam_libraries() -> Vec<PathBuf> {
    let roots = crate::util::steam_roots();
    let mut libs: Vec<PathBuf> = Vec::new();
    let mut push = |p: PathBuf| {
        let canon = fs::canonicalize(&p).unwrap_or(p);
        if !libs.contains(&canon) {
            libs.push(canon);
        }
    };
    for root in roots {
        let vdf = root.join("steamapps/libraryfolders.vdf");
        if let Ok(text) = fs::read_to_string(&vdf) {
            for p in vdf_values(&text, "path") {
                push(PathBuf::from(p));
            }
        }
        if root.join("steamapps").is_dir() {
            push(root);
        }
    }
    libs
}

/// Values of `"key"  "value"` lines in a Valve KeyValues text file.
fn vdf_values(text: &str, key: &str) -> Vec<String> {
    let quoted = format!("\"{key}\"");
    text.lines()
        .filter_map(|l| {
            let t = l.trim();
            if !t.to_ascii_lowercase().starts_with(&quoted.to_ascii_lowercase()) {
                return None;
            }
            let parts: Vec<&str> = t.split('"').collect();
            parts.get(3).map(|v| v.replace("\\\\", "\\"))
        })
        .collect()
}

/// PIDs of running ASA processes (Proton shows the Windows exe path in the command line).
pub fn running_pids() -> Vec<u32> {
    if cfg!(windows) {
        return windows_pids();
    }
    let me = std::process::id();
    let Ok(entries) = fs::read_dir("/proc") else { return Vec::new() };
    let mut pids = Vec::new();
    for e in entries.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
        if pid == me {
            continue;
        }
        let Ok(cmdline) = fs::read(e.path().join("cmdline")) else { continue };
        let is_game = cmdline.split(|b| *b == 0).any(|arg| {
            let arg = String::from_utf8_lossy(arg);
            let base = arg.rsplit(['/', '\\']).next().unwrap_or("");
            base.eq_ignore_ascii_case("ArkAscended.exe") || base.eq_ignore_ascii_case("ArkAscended_BE.exe")
        });
        if is_game {
            pids.push(pid);
        }
    }
    pids
}

/// ArkAscended processes on Windows, from `tasklist` (CSV: "Image Name","PID",…).
fn windows_pids() -> Vec<u32> {
    let mut pids = Vec::new();
    for image in ["ArkAscended.exe", "ArkAscended_BE.exe"] {
        let Ok(out) = std::process::Command::new("tasklist").args(["/FI", &format!("IMAGENAME eq {image}"), "/Arktimizer", "CSV", "/NH"]).output() else {
            continue;
        };
        for l in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some(pid) = l.split(',').nth(1).and_then(|p| p.trim_matches('"').parse::<u32>().ok()) {
                pids.push(pid);
            }
        }
    }
    pids
}

pub fn ensure_not_running() -> Result<()> {
    let pids = running_pids();
    if !pids.is_empty() {
        bail!(
            "ARK is running (pid {}). Quit the game first: it reads Engine.ini only at startup and may rewrite it on exit.",
            pids.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
        );
    }
    Ok(())
}

/// `(key, value)` graphics settings from GameUserSettings.ini: only the catalog's allowlisted keys are read out.
pub fn graphics_settings(gus: &Path, cat: &crate::catalog::Catalog) -> Result<Vec<(String, String)>> {
    let doc = IniDoc::read(gus)?;
    Ok(cat.gus_allowlist().into_iter().filter_map(|(sec, k)| doc.get(&sec, &k).map(|v| (k, v))).collect())
}
