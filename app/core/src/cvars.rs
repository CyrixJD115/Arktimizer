//! Check that console-variable names are compiled into the game binary. Port of tools/verify_cvars.sh.
//!
//! Proves: the name exists as a UTF-16 string in ArkAscended.exe (UE registers cvar names as TEXT() literals).
//! Does NOT prove: that it is settable in Shipping (cheat flag), settable at runtime (read-only flag), or useful.
//! Read-only: never modifies the binary.

use anyhow::{Context, Result};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub struct Strings {
    pub all: Vec<String>,
    lower: HashSet<String>,
    pub engine_version: Option<String>,
}

const MIN_LEN: usize = 4;

/// Equivalent of `strings -n 4 -e l`: runs of printable ASCII stored as UTF-16LE, scanned at both byte alignments.
pub fn scan(path: &Path) -> Result<Strings> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mut all = Vec::new();
    for align in 0..2 {
        let mut cur = String::new();
        let mut i = align;
        while i + 1 < bytes.len() {
            let (lo, hi) = (bytes[i], bytes[i + 1]);
            if hi == 0 && (lo == b'\t' || (0x20..0x7f).contains(&lo)) {
                cur.push(lo as char);
            } else {
                if cur.len() >= MIN_LEN {
                    all.push(std::mem::take(&mut cur));
                }
                cur.clear();
            }
            i += 2;
        }
        if cur.len() >= MIN_LEN {
            all.push(cur);
        }
    }
    let lower = all.iter().map(|s| s.trim().to_ascii_lowercase()).collect();
    let engine_version = all.iter().find(|s| looks_like_engine_version(s)).cloned();
    Ok(Strings { all, lower, engine_version })
}

/// `5.8.3-841608+++ARK1+Rel-1.97`
fn looks_like_engine_version(s: &str) -> bool {
    let Some((ver, rest)) = s.split_once('-') else { return false };
    let parts: Vec<&str> = ver.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && rest.split_once("+++").is_some_and(|(cl, _)| !cl.is_empty() && cl.bytes().all(|b| b.is_ascii_digit()))
}

impl Strings {
    pub fn has(&self, name: &str) -> bool {
        self.lower.contains(&name.trim().to_ascii_lowercase())
    }

    /// Up to 3 cvar-shaped strings that contain `name`, for "did you mean".
    pub fn similar(&self, name: &str) -> Vec<String> {
        let needle = name.to_ascii_lowercase();
        let mut out: Vec<String> = self
            .all
            .iter()
            .filter(|s| s.to_ascii_lowercase().contains(&needle))
            .filter(|s| {
                let mut it = s.splitn(2, '.');
                let (a, b) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
                !a.is_empty()
                    && a.chars().all(|c| c.is_ascii_alphabetic())
                    && !b.is_empty()
                    && b.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
            })
            .cloned()
            .collect();
        out.sort();
        out.dedup();
        out.truncate(3);
        out
    }
}

/// Console-variable prefixes worth listing in the browser (rendering, engine, game).
const PREFIXES: &[&str] = &[
    "r", "rhi", "sg", "t", "fx", "s", "ark", "foliage", "grass", "au", "a", "p", "net", "gc", "d3d12", "vulkan",
    "niagara", "lumen", "nanite", "streaming", "landscape", "shadow", "tick", "slate", "ui", "physics", "chaos", "camera",
];

impl Strings {
    /// Every cvar-shaped string (`prefix.Name...`) with a known prefix, sorted and de-duplicated.
    pub fn cvar_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .all
            .iter()
            .map(|s| s.trim())
            .filter(|s| is_cvar_shaped(s))
            .map(str::to_string)
            .collect();
        v.sort_by_key(|a| a.to_ascii_lowercase());
        v.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        v
    }
}

pub fn is_cvar_shaped(s: &str) -> bool {
    if s.len() < 4 || s.len() > 96 || s.ends_with('.') || s.contains("..") {
        return false;
    }
    let Some((pre, rest)) = s.split_once('.') else { return false };
    PREFIXES.iter().any(|p| p.eq_ignore_ascii_case(pre))
        && rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
        // file names and asset paths are not cvars
        && !rest.to_ascii_lowercase().ends_with(".usf")
        && !rest.to_ascii_lowercase().ends_with(".ush")
        && !rest.to_ascii_lowercase().ends_with(".ini")
        && !rest.to_ascii_lowercase().ends_with(".dll")
}

/// The cvar names of the installed binary, cached in Arktimizer's state dir by size and modification time (scanning reads
/// the whole executable). Never copied anywhere else: the list is derived from the user's own game files.
pub fn cached_names(exe: &Path) -> Result<(Vec<String>, Option<String>)> {
    let meta = fs::metadata(exe).with_context(|| format!("reading {}", exe.display()))?;
    let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let dir = crate::util::state_dir().join("cvars");
    let cache = dir.join(format!("{}-{mtime}.txt", meta.len()));
    if let Ok(text) = fs::read_to_string(&cache) {
        let mut lines = text.lines();
        let version = lines.next().and_then(|l| l.strip_prefix("# engine ")).map(str::to_string).filter(|v| !v.is_empty());
        return Ok((lines.map(str::to_string).collect(), version));
    }
    let strings = scan(exe)?;
    let names = strings.cvar_names();
    let _ = fs::create_dir_all(&dir).and_then(|_| {
        // only the newest cache is kept
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let _ = fs::remove_file(e.path());
            }
        }
        fs::write(&cache, format!("# engine {}\n{}\n", strings.engine_version.clone().unwrap_or_default(), names.join("\n")))
    });
    Ok((names, strings.engine_version))
}

/// Names from a list file: one per line, `#` comments and blank lines ignored.
pub fn read_list(path: &Path) -> Result<Vec<String>> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(text
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

/// Print a Markdown report. Returns the names that were not found.
pub fn report(exe: &Path, names: &[String], strings: &Strings, build_id: Option<&str>) -> Vec<String> {
    let size = fs::metadata(exe).map(|m| m.len()).unwrap_or(0);
    println!("# cvar registration check\n");
    println!("- Binary: `{}` ({size} bytes)", exe.file_name().map(|n| n.to_string_lossy()).unwrap_or_default());
    println!("- Steam build: `{}`", build_id.unwrap_or("unknown"));
    println!("- Engine version string: `{}`", strings.engine_version.as_deref().unwrap_or("unknown"));
    println!("- Generated: {} by `fo cvars verify`\n", crate::util::utc_iso());
    println!("| cvar | registered (exact, case-insensitive) |");
    println!("|---|---|");
    let mut missing = Vec::new();
    for n in names {
        if strings.has(n) {
            println!("| `{n}` | yes |");
        } else {
            let sim = strings.similar(n);
            let hint = if sim.is_empty() {
                String::new()
            } else {
                format!(" (similar: {})", sim.iter().map(|s| format!("`{s}`")).collect::<Vec<_>>().join(", "))
            };
            println!("| `{n}` | **NO**{hint} |");
            missing.push(n.clone());
        }
    }
    println!("\nRegistered: {}. Not found: {}.", names.len() - missing.len(), missing.len());
    missing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_version_shape() {
        assert!(looks_like_engine_version("5.8.3-841608+++ARK1+Rel-1.97"));
        assert!(!looks_like_engine_version("5.8-1+++x"));
        assert!(!looks_like_engine_version("r.Streaming.PoolSize"));
        assert!(is_cvar_shaped("r.Lumen.AsyncCompute"));
        assert!(is_cvar_shaped("ark.settings.RateGPUMemory"));
        assert!(!is_cvar_shaped("r.Foo bar"));
        assert!(!is_cvar_shaped("Engine.ini"));
        assert!(!is_cvar_shaped("r.Common.ush"));
    }
}
