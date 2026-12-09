//! Sharing with the project: benchmark runs, presets and bug reports go to Arktimizer's GitHub issues.
//!
//! Arktimizer never uploads anything by itself. It writes a folder holding a readable report and the files worth attaching,
//! and builds a link to a pre-filled GitHub issue form (`.github/ISSUE_TEMPLATE/`). The player reads the report, drags the
//! files in and presses Submit. No server, no keys, nothing sent without the player seeing it.
//!
//! What a report contains: Arktimizer's version, OS, GPU, VRAM, driver, CPU, RAM, the game build, and for a benchmark the
//! capture's results and the graphics settings it measured. Never paths under the home folder, server names, passwords or
//! console history: the capture details (`capture.rs`) and preset files (`userpreset.rs`) are already limited to graphics keys.

use anyhow::{Context as _, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::bench;
use crate::capture;
use crate::catalog::Catalog;
use crate::game::Game;
use crate::hw::Hardware;
use crate::plan;
use crate::preset::{Hw, Presets};
use crate::tuning::Tuning;
use crate::userpreset::UserPreset;
use crate::util::{state_dir, utc_file_stamp};

/// `https://github.com/CyrixJD115/Arktimizer`, from Cargo.toml.
pub const REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// GitHub answers 414 above about 8 KB of URL; stay well below.
const MAX_URL: usize = 7000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Benchmark,
    Preset,
    Bug,
}

impl Kind {
    /// The issue form in `.github/ISSUE_TEMPLATE/`.
    pub fn template(self) -> &'static str {
        match self {
            Kind::Benchmark => "benchmark.yml",
            Kind::Preset => "preset.yml",
            Kind::Bug => "bug.yml",
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Kind::Benchmark => "benchmark",
            Kind::Preset => "preset",
            Kind::Bug => "bug",
        }
    }

    fn heading(self) -> &'static str {
        match self {
            Kind::Benchmark => "Arktimizer benchmark report",
            Kind::Preset => "Arktimizer preset",
            Kind::Bug => "Arktimizer problem report",
        }
    }
}

/// One submission: the issue title, the form fields (by the form's field `id`) and the files to attach.
#[derive(Clone, Debug)]
pub struct Report {
    pub kind: Kind,
    pub title: String,
    /// `(field id, heading, value)`, in form order.
    pub fields: Vec<(&'static str, &'static str, String)>,
    /// `(source file, name in the share folder)`.
    pub files: Vec<(PathBuf, String)>,
}

/// What `Report::write` produced.
#[derive(Clone, Debug)]
pub struct Written {
    pub folder: PathBuf,
    pub url: String,
    /// Fields too long for the link: the form says "see report.md" for them.
    pub left_out: Vec<&'static str>,
}

impl Report {
    /// The whole report as Markdown (`report.md` in the share folder).
    pub fn markdown(&self) -> String {
        let mut s = format!("# {}\n\n**{}**\n", self.kind.heading(), self.title);
        for (_, heading, value) in &self.fields {
            let _ = write!(s, "\n## {heading}\n\n{}\n", value.trim_end());
        }
        if !self.files.is_empty() {
            s.push_str("\n## Files to attach\n\n");
            for (_, name) in &self.files {
                let _ = writeln!(s, "- `{name}`");
            }
        }
        s
    }

    /// The link to a new issue with this report's form pre-filled. Fields that would push the link past GitHub's limit are
    /// left for `report.md`; their names are returned.
    pub fn issue_url(&self) -> (String, Vec<&'static str>) {
        let mut url = format!("{REPO_URL}/issues/new?template={}&title={}", self.kind.template(), encode(&self.title));
        let mut left_out = Vec::new();
        for (id, _, value) in &self.fields {
            let part = format!("&{id}={}", encode(value));
            if url.len() + part.len() <= MAX_URL {
                url.push_str(&part);
            } else {
                left_out.push(*id);
                url.push_str(&format!("&{id}={}", encode("(Too long for the link: paste it from report.md in the folder Arktimizer opened.)")));
            }
        }
        (url, left_out)
    }

    /// Write `report.md` and copies of the files to a new folder under `<state>/share/`, and build the issue link.
    pub fn write(&self) -> Result<Written> {
        self.write_to(&share_dir())
    }

    pub fn write_to(&self, base: &Path) -> Result<Written> {
        let folder = base.join(format!("{}-{}", utc_file_stamp(), self.kind.slug()));
        fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
        let home = crate::util::home();
        for (src, name) in &self.files {
            let bytes = fs::read(src).with_context(|| format!("reading {}", src.display()))?;
            // Text files get the home folder replaced (it holds the user name); anything else is copied as it is.
            let out = match String::from_utf8(bytes) {
                Ok(t) => redact_home(&t, &home).into_bytes(),
                Err(e) => e.into_bytes(),
            };
            fs::write(folder.join(name), out).with_context(|| format!("writing {name}"))?;
        }
        let r = self.redacted(&home);
        let (url, left_out) = r.issue_url();
        fs::write(folder.join("report.md"), r.markdown()).context("writing report.md")?;
        fs::write(folder.join("open-this-link.txt"), format!("{url}\n")).context("writing the link")?;
        Ok(Written { folder, url, left_out })
    }
}

impl Report {
    fn redacted(&self, home: &Path) -> Report {
        let mut r = self.clone();
        r.title = redact_home(&r.title, home);
        for f in &mut r.fields {
            f.2 = redact_home(&f.2, home);
        }
        r
    }
}

/// Replace the home folder (which holds the user name) with `~`, in both slash styles.
pub fn redact_home(text: &str, home: &Path) -> String {
    let h = home.to_string_lossy().trim_end_matches(['/', '\\']).to_string();
    if h.len() < 2 {
        return text.to_string();
    }
    let mut out = text.replace(&h, "~");
    for v in [h.replace('\\', "/"), h.replace('/', "\\"), h.replace('\\', "\\\\")] {
        if v != h {
            out = out.replace(&v, "~");
        }
    }
    out
}

/// Where share folders go: `~/.local/state/arktimizer/share` (Windows: `%LOCALAPPDATA%\arktimizer\share`).
pub fn share_dir() -> PathBuf {
    state_dir().join("share")
}

/// Percent-encode for a URL query value (RFC 3986 unreserved characters stay as they are).
pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3 / 2);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// GitHub only takes some file types as attachments (.csv, .txt, .md, .zip, …, not .toml): add `.txt` to the rest.
fn attachable(name: &str) -> String {
    const OK: &[&str] = &[".csv", ".txt", ".log", ".md", ".json", ".zip", ".png", ".jpg", ".jpeg", ".gif", ".webm", ".mp4"];
    if OK.iter().any(|x| name.to_ascii_lowercase().ends_with(x)) { name.to_string() } else { format!("{name}.txt") }
}

fn os_name() -> String {
    if cfg!(windows) {
        return "Windows".into();
    }
    let pretty = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string())))
        .unwrap_or_else(|| std::env::consts::OS.into());
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").map(|k| k.trim().to_string()).unwrap_or_default();
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let mut s = pretty;
    if !kernel.is_empty() {
        let _ = write!(s, ", kernel {kernel}");
    }
    if !session.is_empty() {
        let _ = write!(s, ", {session}");
    }
    s
}

/// How this copy was installed, worded as the bug form's "Build" choices.
pub fn build_kind() -> &'static str {
    if cfg!(windows) {
        "Windows exe (experimental)"
    } else if std::env::var_os("APPIMAGE").is_some() {
        "Linux AppImage"
    } else {
        "Built from source"
    }
}

/// The machine, as lines of `- **Label:** value`.
pub fn system_text(hw: &Hardware, game: Option<&Game>) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "- **Arktimizer:** {VERSION} ({})", build_kind());
    let _ = writeln!(s, "- **OS:** {}", os_name());
    if hw.gpus.is_empty() {
        let _ = writeln!(s, "- **GPU:** not detected");
    }
    for g in &hw.gpus {
        let _ = writeln!(
            s,
            "- **GPU:** {} · {:.1} GB VRAM{}",
            g.name,
            g.vram_mib as f64 / 1024.0,
            g.driver.as_deref().map(|d| format!(" · driver {d}")).unwrap_or_default()
        );
    }
    let _ = writeln!(
        s,
        "- **CPU:** {}{}",
        hw.cpu.as_deref().unwrap_or("not detected"),
        hw.cpu_threads.map(|t| format!(" ({t} threads)")).unwrap_or_default()
    );
    if let Some(r) = hw.ram_mib {
        let _ = writeln!(s, "- **RAM:** {:.0} GB", r as f64 / 1024.0);
    }
    let _ = writeln!(s, "- **Laptop:** {}", if hw.has_battery { "yes" } else { "no" });
    let _ = writeln!(
        s,
        "- **Game build:** {}",
        match game {
            Some(g) => g.build_id.clone().unwrap_or_else(|| "unknown".into()),
            None => "ARK not found".into(),
        }
    );
    s
}

fn gpu_title(hw: &Hardware) -> String {
    hw.primary_gpu().map(|g| format!("{} {:.0} GB", g.name, g.vram_mib as f64 / 1024.0)).unwrap_or_else(|| "unknown GPU".into())
}

/// Everything the benchmark form needs about one MangoHud capture.
pub struct BenchInput<'a> {
    pub log: &'a Path,
    pub cat: &'a Catalog,
    pub presets: &'a Presets,
    pub tuning: &'a Tuning,
    pub preset_hw: Hw,
    pub hw: &'a Hardware,
    pub game: Option<&'a Game>,
}

pub fn benchmark(i: &BenchInput) -> Result<Report> {
    let log = bench::read_mangohud(i.log)?;
    anyhow::ensure!(log.frametimes.len() >= 2, "this capture has no frames");
    let m = bench::metrics(&log);
    let sensors = bench::sensors(&log);
    let ctx = capture::load(i.log);
    let history = plan::history();
    let fallback = fs::metadata(i.log)
        .ok()
        .and_then(|md| md.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| capture::apply_before(&history, d.as_secs() as i64).cloned());
    let d = capture::describe(ctx.as_ref(), fallback.as_ref(), i.cat, i.presets, i.tuning, i.preset_hw);
    let (rendered, shown, counted) = d.rates(m.avg_fps);

    let mut system = system_text(i.hw, i.game);
    if !log.system.is_empty() {
        let row: Vec<String> = log.system.iter().map(|(k, v)| format!("{k} {v}")).collect();
        let _ = writeln!(system, "- **MangoHud saw:** {}", row.join(" · "));
    }

    let mut settings = String::new();
    let _ = writeln!(settings, "- **Settings:** {}", d.settings);
    let _ = writeln!(settings, "- **Preset:** {}", d.preset.as_deref().unwrap_or("none (custom or menu settings)"));
    let tuned = if !d.recorded {
        "not recorded for this run".to_string()
    } else if d.tuned.is_empty() {
        "none: every area as the preset".to_string()
    } else {
        d.tuned.iter().map(|(a, l)| format!("{a}: {l}")).collect::<Vec<_>>().join(", ")
    };
    let _ = writeln!(settings, "- **Fine-tuning:** {tuned}");
    for (k, v) in &d.rows {
        let _ = writeln!(settings, "- **{k}:** {v}");
    }

    let gb = |v: f64| format!("{:.2} GB", crate::autotune::vram_mib(v) / 1024.0);
    let mut results = String::new();
    let _ = writeln!(results, "| Metric | Value |\n|---|---|");
    let _ = writeln!(results, "| Average | {:.1} fps |", m.avg_fps);
    if counted.is_some() {
        let _ = writeln!(results, "| Rendered / shown | {rendered:.1} / {shown:.1} fps |");
    }
    let _ = writeln!(results, "| 1% low | {:.1} fps |", m.low1);
    let _ = writeln!(results, "| 0.1% low | {:.1} fps |", m.low01);
    let _ = writeln!(results, "| Frame-time spread | {:.1} ms |", m.ft_stdev);
    let _ = writeln!(results, "| Frames over 33 / 50 ms | {} / {} |", m.over33, m.over50);
    if let (Some(med), Some(p99)) = (m.vram_med, m.vram_p99) {
        let _ = writeln!(results, "| VRAM median / p99 | {} / {} |", gb(med), gb(p99));
    }
    let _ = writeln!(results, "| Length | {} frames, {:.0} s |", m.frames, m.seconds);
    for (k, label) in [("gpu_load", "GPU load"), ("cpu_load", "CPU load"), ("gpu_power", "GPU power"), ("gpu_temp", "GPU temperature")] {
        if let Some(v) = sensors.get(k) {
            let unit = match k {
                "gpu_power" => " W",
                "gpu_temp" => " °C",
                _ => " %",
            };
            let _ = writeln!(results, "| {label} (median) | {v:.0}{unit} |");
        }
    }

    let stem = i.log.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "capture.csv".into());
    let mut files = vec![(i.log.to_path_buf(), attachable(&stem))];
    let side = capture::sidecar(i.log);
    if side.is_file() {
        let n = side.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        files.push((side, attachable(&n)));
    }
    let label = d.preset.clone().unwrap_or_else(|| d.settings.split(" (applied ").next().unwrap_or(&d.settings).to_string());
    Ok(Report {
        kind: Kind::Benchmark,
        title: format!("[Benchmark] {} · {label} · {:.0} fps avg", gpu_title(i.hw), m.avg_fps),
        fields: vec![
            ("system", "System", system),
            ("settings", "Settings measured", settings),
            ("results", "Results", results),
        ],
        files,
    })
}

/// A saved preset, with the machine it was made on.
pub fn preset(u: &UserPreset, hw: &Hardware, game: Option<&Game>) -> Result<Report> {
    let text = fs::read_to_string(&u.path).with_context(|| format!("reading {}", u.path.display()))?;
    let name = u.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "preset.toml".into());
    let mut about = format!("- **Settings:** {}\n", u.plan.len());
    if !u.note.trim().is_empty() {
        let _ = writeln!(about, "- **Note:** {}", u.note.trim());
    }
    if !u.saved_at.is_empty() {
        let _ = writeln!(about, "- **Saved:** {}", u.saved_at);
    }
    Ok(Report {
        kind: Kind::Preset,
        title: format!("[Preset] {} ({})", u.name.trim(), gpu_title(hw)),
        fields: vec![
            ("preset", "Preset file", format!("```toml\n{}\n```", text.trim_end())),
            ("about", "About the preset", about),
            ("system", "Made on", system_text(hw, game)),
        ],
        files: vec![(u.path.clone(), attachable(&name))],
    })
}

/// A problem report with the machine filled in; the player writes what went wrong.
pub fn bug(hw: &Hardware, game: Option<&Game>) -> Report {
    Report {
        kind: Kind::Bug,
        title: "[Bug] ".into(),
        fields: vec![("system", "System", system_text(hw, game)), ("build", "Build", build_kind().into())],
        files: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw() -> Hardware {
        Hardware {
            gpus: vec![crate::hw::Gpu { name: "NVIDIA GeForce RTX 3050 Laptop GPU".into(), vram_mib: 4096, driver: Some("580.1".into()), vendor: "NVIDIA" }],
            cpu: Some("Test CPU".into()),
            cpu_threads: Some(12),
            ram_mib: Some(16384),
            has_battery: true,
            on_ac: Some(true),
        }
    }

    #[test]
    fn redacts_the_home_folder() {
        let h = Path::new("/home/alice");
        assert_eq!(redact_home("p = \"/home/alice/x\" q=/home/alicex", h), "p = \"~/x\" q=~x");
        let w = Path::new(r"C:\Users\Alice");
        assert_eq!(redact_home(r"C:\Users\Alice\a C:/Users/Alice/b C:\\Users\\Alice\\c", w), r"~\a ~/b ~\\c");
    }

    #[test]
    fn encodes_query_values() {
        assert_eq!(encode("a b&c=d/ü"), "a%20b%26c%3Dd%2F%C3%BC");
        assert_eq!(encode("v1.0-x_y~"), "v1.0-x_y~");
    }

    #[test]
    fn issue_link_prefills_the_form_and_stays_short() {
        let mut r = bug(&hw(), None);
        let (url, left) = r.issue_url();
        assert!(url.starts_with(&format!("{REPO_URL}/issues/new?template=bug.yml&title=%5BBug%5D%20")), "{url}");
        assert!(url.contains("&system=") && url.contains("RTX%203050"), "{url}");
        assert!(left.is_empty());
        r.fields.push(("logs", "Logs", "x".repeat(20_000)));
        let (url, left) = r.issue_url();
        assert!(url.len() <= MAX_URL + 200, "{}", url.len());
        assert_eq!(left, vec!["logs"]);
    }

    #[test]
    fn writes_a_folder_with_attachable_files() {
        let tmp = std::env::temp_dir().join(format!("arktimizer-share-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let src = tmp.join("x.fo.toml");
        let home = crate::util::home();
        fs::write(&src, format!("LSFGVK_DLL_PATH = \"{}/Steam/lsfg-vk.dll\"\n", home.display())).unwrap();
        let mut r = bug(&hw(), None);
        r.files.push((src, attachable("x.fo.toml")));
        let w = r.write_to(&tmp.join("out")).unwrap();
        let copied = fs::read_to_string(w.folder.join("x.fo.toml.txt")).unwrap();
        assert_eq!(copied, "LSFGVK_DLL_PATH = \"~/Steam/lsfg-vk.dll\"\n");
        assert!(fs::read_to_string(w.folder.join("report.md")).unwrap().contains("`x.fo.toml.txt`"));
        assert_eq!(attachable("ArkAscended_1.csv"), "ArkAscended_1.csv");
        let _ = fs::remove_dir_all(&tmp);
    }
}
