//! Benchmark logs: MangoHud per-frame CSVs and the nvidia-smi logger. Port of tools/bench/summarize.py and gpu_log.sh.
//!
//! Definitions (docs/BENCHMARKING.md §1):
//!   1% low   = 1000 / (99th percentile frame time in ms)
//!   0.1% low = 1000 / (99.9th percentile frame time in ms)

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let k = (sorted.len() - 1) as f64 * p / 100.0;
    let lo = k.floor() as usize;
    let hi = (lo + 1).min(sorted.len() - 1);
    sorted[lo] + (sorted[hi] - sorted[lo]) * (k - lo as f64)
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// Sample standard deviation (n-1), as Python's statistics.stdev.
fn stdev(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
}

/// Population standard deviation, as Python's statistics.pstdev.
fn pstdev(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
}

fn median(sorted: &[f64]) -> f64 {
    percentile(sorted, 50.0)
}

pub struct Log {
    pub name: String,
    pub frametimes: Vec<f64>,
    pub vram: Vec<f64>,
    /// MangoHud's system row (`os`, `cpu`, `gpu`, `ram`, `kernel`, `driver`, `cpuscheduler`), when the log has one.
    pub system: Vec<(String, String)>,
    /// Per-frame sensor columns kept for the capture details (see `SENSOR_COLUMNS`).
    pub sensors: Vec<(String, Vec<f64>)>,
}

/// MangoHud columns Arktimizer summarises per capture: GPU and CPU load, power, temperature and clocks, and RAM.
pub const SENSOR_COLUMNS: &[&str] =
    &["gpu_load", "gpu_power", "gpu_temp", "gpu_core_clock", "gpu_mem_clock", "cpu_load", "cpu_power", "cpu_temp", "cpu_mhz", "ram_used"];

/// Median sensor readings of a capture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sensors {
    pub values: Vec<(String, f64)>,
}

impl Sensors {
    pub fn get(&self, k: &str) -> Option<f64> {
        self.values.iter().find(|(n, _)| n == k).map(|(_, v)| *v)
    }
}

pub fn sensors(log: &Log) -> Sensors {
    let values = log
        .sensors
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| {
            let mut s = v.clone();
            s.sort_by(f64::total_cmp);
            (k.clone(), median(&s))
        })
        .collect();
    Sensors { values }
}

/// Read a MangoHud CSV: skip the system-info rows, find the header row that starts with `fps`.
pub fn read_mangohud(path: &Path) -> Result<Log> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut lines = text.lines();
    let mut system = Vec::new();
    let mut prev: Option<Vec<String>> = None;
    let header: Vec<String> = loop {
        let Some(l) = lines.next() else {
            bail!("{}: no MangoHud data header (a row starting with 'fps')", path.display());
        };
        let cols: Vec<String> = l.split(',').map(|c| c.trim().to_string()).collect();
        if cols.first().is_some_and(|c| c == "fps") {
            break cols;
        }
        // The system row follows a header row that starts with `os`.
        if let Some(h) = prev.take().filter(|h| h.first().is_some_and(|c| c == "os")) {
            system = h.into_iter().zip(cols.iter().cloned()).filter(|(_, v)| !v.is_empty()).collect();
        } else {
            prev = Some(cols);
        }
    };
    let idx = |name: &str| header.iter().position(|h| h == name);
    let (fps_i, ft_i, vram_i) = (idx("fps").unwrap_or(0), idx("frametime"), idx("gpu_vram_used"));
    let sensor_idx: Vec<(usize, &str)> = SENSOR_COLUMNS.iter().filter_map(|c| Some((idx(c)?, *c))).collect();
    let mut log = Log {
        name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        frametimes: Vec::new(),
        vram: Vec::new(),
        system,
        sensors: sensor_idx.iter().map(|(_, c)| (c.to_string(), Vec::new())).collect(),
    };
    for l in lines {
        let row: Vec<&str> = l.split(',').collect();
        if row.len() < header.len() {
            continue;
        }
        let ft = match ft_i {
            Some(i) => row[i].trim().parse::<f64>().ok(),
            None => row[fps_i].trim().parse::<f64>().ok().filter(|f| *f > 0.0).map(|f| 1000.0 / f),
        };
        if let Some(ft) = ft.filter(|t| *t > 0.0 && t.is_finite()) {
            log.frametimes.push(ft);
        }
        if let Some(v) = vram_i.and_then(|i| row[i].trim().parse::<f64>().ok()) {
            log.vram.push(v);
        }
        for (n, (i, _)) in sensor_idx.iter().enumerate() {
            if let Some(v) = row[*i].trim().parse::<f64>().ok().filter(|v| v.is_finite()) {
                log.sensors[n].1.push(v);
            }
        }
    }
    Ok(log)
}

/// `memory.used` column (MiB) from an nvidia-smi CSV written by `fo bench log`.
pub fn read_gpu_log(path: &Path) -> Result<Vec<f64>> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut lines = text.lines();
    let header = lines.next().context("empty GPU log")?;
    let idx = header
        .split(',')
        .position(|h| h.trim().starts_with("memory.used"))
        .context("GPU log has no memory.used column")?;
    Ok(lines.filter_map(|l| l.split(',').nth(idx)?.trim().parse().ok()).collect())
}

#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub frames: usize,
    pub seconds: f64,
    pub avg_fps: f64,
    pub low1: f64,
    pub low01: f64,
    pub ft_stdev: f64,
    pub over33: usize,
    pub over50: usize,
    pub vram_med: Option<f64>,
    pub vram_p99: Option<f64>,
}

pub const MIN_FRAMES: usize = 100;

pub fn metrics(log: &Log) -> Metrics {
    let ft = &log.frametimes;
    let mut s = ft.clone();
    s.sort_by(f64::total_cmp);
    let total_ms: f64 = ft.iter().sum();
    let mut vs = log.vram.clone();
    vs.sort_by(f64::total_cmp);
    Metrics {
        frames: ft.len(),
        seconds: total_ms / 1000.0,
        avg_fps: if total_ms > 0.0 { ft.len() as f64 / (total_ms / 1000.0) } else { f64::NAN },
        low1: 1000.0 / percentile(&s, 99.0),
        low01: 1000.0 / percentile(&s, 99.9),
        ft_stdev: pstdev(ft),
        over33: ft.iter().filter(|t| **t > 33.3).count(),
        over50: ft.iter().filter(|t| **t > 50.0).count(),
        vram_med: (!vs.is_empty()).then(|| median(&vs)),
        vram_p99: (!vs.is_empty()).then(|| percentile(&vs, 99.0)),
    }
}

fn opt(v: Option<f64>) -> String {
    v.map_or("—".into(), |x| format!("{x:.2}"))
}

/// Load logs, print the per-run table, and return the metrics of the usable runs.
fn table(files: &[impl AsRef<Path>]) -> Result<Vec<Metrics>> {
    println!("| run | frames | sec | avg FPS | 1% low | 0.1% low | ft stdev ms | >33ms | >50ms | VRAM med | VRAM p99 |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    let mut runs = Vec::new();
    for f in files {
        let log = read_mangohud(f.as_ref())?;
        if log.frametimes.len() < MIN_FRAMES {
            println!("| {} | too few frames ({}), skipped |", log.name, log.frametimes.len());
            continue;
        }
        let m = metrics(&log);
        println!(
            "| {} | {} | {:.0} | {:.1} | {:.1} | {:.1} | {:.2} | {} | {} | {} | {} |",
            log.name, m.frames, m.seconds, m.avg_fps, m.low1, m.low01, m.ft_stdev, m.over33, m.over50, opt(m.vram_med), opt(m.vram_p99)
        );
        runs.push(m);
    }
    Ok(runs)
}

type Getter = fn(&Metrics) -> Option<f64>;
const KEYS: &[(&str, Getter, bool)] = &[
    // (name, getter, higher_is_better)
    ("avg_fps", |m| Some(m.avg_fps), true),
    ("low1", |m| Some(m.low1), true),
    ("low01", |m| Some(m.low01), true),
    ("ft_stdev", |m| Some(m.ft_stdev), false),
    ("over33", |m| Some(m.over33 as f64), false),
    ("over50", |m| Some(m.over50 as f64), false),
    ("vram_p99", |m| m.vram_p99, false),
];

fn values(runs: &[Metrics], g: Getter) -> Vec<f64> {
    runs.iter().filter_map(g).collect()
}

pub fn summary(files: &[impl AsRef<Path>], gpu: Option<&Path>) -> Result<()> {
    let runs = table(files)?;
    if runs.len() > 1 {
        println!("\nAcross runs (mean ± stdev; coefficient of variation in brackets):");
        for (name, g, _) in KEYS {
            let v = values(&runs, *g);
            if v.len() < 2 {
                continue;
            }
            let (m, sd) = (mean(&v), stdev(&v));
            let cov = if m != 0.0 { format!(" [{:.1}%]", 100.0 * sd / m) } else { String::new() };
            println!("  {name:9} {m:8.2} ± {sd:.2}{cov}");
        }
    }
    if let Some(g) = gpu {
        let mut mem = read_gpu_log(g)?;
        mem.sort_by(f64::total_cmp);
        if let Some(max) = mem.last() {
            println!(
                "\nnvidia-smi dedicated VRAM (MiB): median {:.0}, p99 {:.0}, max {:.0}  ({} samples, whole session)",
                median(&mem),
                percentile(&mem, 99.0),
                max,
                mem.len()
            );
        }
    }
    Ok(())
}

/// Minimum detectable effect for one metric: 2 × the larger run-to-run stdev, and never below 3 % of the baseline
/// (docs/BENCHMARKING.md; replaced by the E-19 variance result once it exists).
fn mde(base: &[f64], test: &[f64]) -> f64 {
    (2.0 * stdev(base).max(stdev(test))).max(0.03 * mean(base).abs())
}

pub fn compare(base: &[impl AsRef<Path>], test: &[impl AsRef<Path>]) -> Result<()> {
    println!("## Baseline");
    let b = table(base)?;
    println!("\n## Test");
    let t = table(test)?;
    if b.len() < 2 || t.len() < 2 {
        bail!("need at least 2 usable runs on each side to tell a change from noise (3 is better)");
    }
    println!("\n## Verdict (change must exceed max(2 × run-to-run stdev, 3 % of baseline))\n");
    println!("| metric | baseline | test | change | noise threshold | verdict |");
    println!("|---|---|---|---|---|---|");
    for (name, g, higher_better) in KEYS {
        let (bv, tv) = (values(&b, *g), values(&t, *g));
        if bv.len() < 2 || tv.len() < 2 {
            continue;
        }
        let (bm, tm) = (mean(&bv), mean(&tv));
        let delta = tm - bm;
        let threshold = mde(&bv, &tv);
        let pct = if bm != 0.0 { format!(" ({:+.1}%)", 100.0 * delta / bm) } else { String::new() };
        let verdict = if delta.abs() <= threshold {
            "within noise"
        } else if (delta > 0.0) == *higher_better {
            "**better**"
        } else {
            "**worse**"
        };
        println!("| {name} | {bm:.2} | {tm:.2} | {delta:+.2}{pct} | ±{threshold:.2} | {verdict} |");
    }
    println!("\nNumbers are half the answer: compare the screenshots too (docs/BENCHMARKING.md §6).");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_matches_python_definition() {
        let v = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(percentile(&v, 50.0), 2.5);
        assert_eq!(percentile(&v, 100.0), 4.0);
        assert!((percentile(&v, 99.0) - 3.97).abs() < 1e-9);
    }
}
