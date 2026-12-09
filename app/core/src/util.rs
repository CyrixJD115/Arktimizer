//! Small helpers: timestamps without external crates, repo and state locations.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Days since 1970-01-01 -> (year, month, day). Howard Hinnant's civil_from_days.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn now_parts() -> (i64, u32, u32, u64, u64, u64) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (y, mo, d) = civil_from_days((secs / 86_400) as i64);
    let rem = secs % 86_400;
    (y, mo, d, rem / 3600, (rem % 3600) / 60, rem % 60)
}

/// `2026-12-05T14:32:07Z`
pub fn utc_iso() -> String {
    let (y, mo, d, h, mi, s) = now_parts();
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// `2026-12-05_143207` (UTC), safe for file names.
pub fn utc_file_stamp() -> String {
    let (y, mo, d, h, mi, s) = now_parts();
    format!("{y:04}-{mo:02}-{d:02}_{h:02}{mi:02}{s:02}")
}

pub fn home() -> PathBuf {
    env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// Steam install folders to look in: the Linux locations (native, ~/.steam links, Flatpak) or, on Windows, the default
/// install folder and the registry's SteamPath.
pub fn steam_roots() -> Vec<PathBuf> {
    let h = home();
    let mut v = vec![
        h.join(".local/share/Steam"),
        h.join(".steam/steam"),
        h.join(".steam/root"),
        h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    if cfg!(windows) {
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Some(pf) = env::var_os(var) {
                v.push(PathBuf::from(pf).join("Steam"));
            }
        }
        if let Some(p) = windows_steam_path() {
            v.insert(0, p);
        }
    }
    v
}

/// `HKCU\Software\Valve\Steam\SteamPath`, read with `reg query` (no extra crates).
fn windows_steam_path() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let out = std::process::Command::new("reg").args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find(|l| l.contains("SteamPath"))?;
    let path = line.split("REG_SZ").nth(1)?.trim();
    (!path.is_empty()).then(|| PathBuf::from(path.replace('/', "\\")))
}

/// Open a folder or URL with the desktop's default handler.
pub fn open(target: &std::ffi::OsStr) -> std::io::Result<std::process::Child> {
    if cfg!(windows) {
        std::process::Command::new("explorer").arg(target).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(target).spawn()
    }
}

/// Open a web link in the default browser. On Windows `explorer <url>` can cut long links, so this uses the URL protocol handler.
pub fn open_url(url: &str) -> std::io::Result<std::process::Child> {
    if cfg!(windows) {
        std::process::Command::new("rundll32").arg("url.dll,FileProtocolHandler").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    }
}

/// Where Arktimizer keeps its own state (applied-profile record, Engine.ini backups).
/// Never inside the repository: backups contain the user's full Engine.ini.
/// The state folder's name before the project was renamed to Arktimizer.
pub const OLD_STATE_NAME: &str = "fidelity-optimizer";

/// Move the state folder from its pre-rename name (`fidelity-optimizer`) to `arktimizer`, once, and leave links behind so
/// paths already pasted into Steam's launch options (the launch wrapper, the MangoHud config) keep working.
/// Returns what happened, for a one-time notice; `None` when there was nothing to move.
pub fn migrate_state() -> Option<String> {
    let new = state_dir();
    let old = new.with_file_name(OLD_STATE_NAME);
    if new.exists() || !old.is_dir() || fs::symlink_metadata(&old).is_ok_and(|m| m.file_type().is_symlink()) {
        return None;
    }
    fs::rename(&old, &new).ok()?;
    let renames = [("arktimizer-launch", "fo-launch"), ("bench/MangoHud-Arktimizer.conf", "bench/MangoHud-FO.conf")];
    for (to, from) in renames {
        let (from, to) = (new.join(from), new.join(to));
        if from.is_file() && !to.exists() && fs::rename(&from, &to).is_ok() {
            link(&to, &from);
        }
    }
    // The wrapper sources launch.env by absolute path; point it at the new folder (the old path also still works through the link).
    if let Ok(t) = fs::read_to_string(new.join("arktimizer-launch")) {
        let _ = fs::write(new.join("arktimizer-launch"), t.replace(&old.display().to_string(), &new.display().to_string()));
    }
    link(&new, &old);
    Some(format!("Moved Arktimizer's data from {} to {} (the old path still works).", old.display(), new.display()))
}

/// Launch options written before the rename, with Arktimizer's paths under their new names. The old paths keep working
/// through the links `migrate_state` leaves, but a line copied from the builder should carry the new ones.
pub fn modernize_launch_options(line: &str) -> String {
    line.replace(&format!("{OLD_STATE_NAME}/fo-launch"), "arktimizer/arktimizer-launch")
        .replace(&format!("{OLD_STATE_NAME}/bench/MangoHud-FO.conf"), "arktimizer/bench/MangoHud-Arktimizer.conf")
        .replace(&format!("/{OLD_STATE_NAME}/"), "/arktimizer/")
}

#[cfg(unix)]
fn link(target: &Path, at: &Path) {
    let _ = std::os::unix::fs::symlink(target, at);
}

#[cfg(not(unix))]
fn link(_: &Path, _: &Path) {}

pub fn state_dir() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| if cfg!(windows) { env::var_os("LOCALAPPDATA").map(PathBuf::from) } else { None })
        .unwrap_or_else(|| home().join(".local/state"));
    base.join("arktimizer")
}

fn is_repo_root(p: &Path) -> bool {
    p.join("planning/DECISIONS.md").is_file() && p.join("benchmarks").is_dir()
}

/// The Arktimizer repository root, found by walking up from the current directory, then from the binary's location.
pub fn repo_root() -> Option<PathBuf> {
    let mut starts = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        starts.push(cwd);
    }
    if let Ok(exe) = env::current_exe() {
        starts.push(exe);
    }
    for start in starts {
        for dir in start.ancestors() {
            if is_repo_root(dir) {
                return Some(dir.to_path_buf());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modernizes_pre_rename_launch_paths() {
        let old = "MANGOHUD=1 MANGOHUD_CONFIGFILE=/home/a/.local/state/fidelity-optimizer/bench/MangoHud-FO.conf /home/a/.local/state/fidelity-optimizer/fo-launch %command%";
        assert_eq!(
            modernize_launch_options(old),
            "MANGOHUD=1 MANGOHUD_CONFIGFILE=/home/a/.local/state/arktimizer/bench/MangoHud-Arktimizer.conf /home/a/.local/state/arktimizer/arktimizer-launch %command%"
        );
        assert_eq!(modernize_launch_options("gamemoderun %command% -nosplash"), "gamemoderun %command% -nosplash");
    }
}
