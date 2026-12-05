//! Hardware detection (read-only): GPU name and VRAM, CPU, RAM, laptop power state.

use std::fs;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct Gpu {
    pub name: String,
    pub vram_mib: u64,
    pub driver: Option<String>,
    pub vendor: &'static str,
}

#[derive(Debug)]
pub struct Hardware {
    pub gpus: Vec<Gpu>,
    pub cpu: Option<String>,
    pub ram_mib: Option<u64>,
    pub has_battery: bool,
    pub on_ac: Option<bool>,
}

impl Hardware {
    /// The GPU FO tunes for: the first NVIDIA GPU, otherwise the one with the most VRAM.
    pub fn primary_gpu(&self) -> Option<&Gpu> {
        self.gpus
            .iter()
            .find(|g| g.vendor == "NVIDIA")
            .or_else(|| self.gpus.iter().max_by_key(|g| g.vram_mib))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryTier {
    Gb4,
    Gb6,
    Gb8,
    Gb12,
    Gb16Plus,
}

impl MemoryTier {
    /// FO_PROFILES §1 memory tiers. Cards reporting slightly under their nominal size still map to it.
    pub fn from_vram_mib(mib: u64) -> Self {
        match mib {
            0..=5631 => Self::Gb4,
            5632..=7167 => Self::Gb6,
            7168..=10239 => Self::Gb8,
            10240..=14335 => Self::Gb12,
            _ => Self::Gb16Plus,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Gb4 => "4GB",
            Self::Gb6 => "6GB",
            Self::Gb8 => "8GB",
            Self::Gb12 => "12GB",
            Self::Gb16Plus => "16GB+",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        let s = s.trim_end_matches('+').trim_end_matches("gb");
        match s {
            "4" => Some(Self::Gb4),
            "6" => Some(Self::Gb6),
            "8" => Some(Self::Gb8),
            "12" => Some(Self::Gb12),
            "16" => Some(Self::Gb16Plus),
            _ => None,
        }
    }
}

pub fn detect() -> Hardware {
    let mut gpus = nvidia_gpus();
    gpus.extend(amd_gpus_sysfs());
    let (has_battery, on_ac) = power_state();
    Hardware { gpus, cpu: cpu_model(), ram_mib: ram_mib(), has_battery, on_ac }
}

fn nvidia_gpus() -> Vec<Gpu> {
    let out = Command::new("nvidia-smi")
        .args(["--query-gpu=name,memory.total,driver_version", "--format=csv,noheader,nounits"])
        .output();
    let Ok(out) = out else { return Vec::new() };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            // name may in theory contain commas, so split from the right
            let mut parts = line.rsplitn(3, ',');
            let driver = parts.next()?.trim().to_string();
            let mem = parts.next()?.trim().parse::<u64>().ok()?;
            let name = parts.next()?.trim().to_string();
            Some(Gpu { name, vram_mib: mem, driver: Some(driver), vendor: "NVIDIA" })
        })
        .collect()
}

fn amd_gpus_sysfs() -> Vec<Gpu> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else { return Vec::new() };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let dev = e.path().join("device");
        let vendor = fs::read_to_string(dev.join("vendor")).unwrap_or_default();
        if vendor.trim() != "0x1002" {
            continue;
        }
        let Some(bytes) = fs::read_to_string(dev.join("mem_info_vram_total"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
        else {
            continue;
        };
        out.push(Gpu { name: format!("AMD GPU ({name})"), vram_mib: bytes / (1024 * 1024), driver: None, vendor: "AMD" });
    }
    out
}

fn cpu_model() -> Option<String> {
    let text = fs::read_to_string("/proc/cpuinfo").ok()?;
    text.lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
}

fn ram_mib() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find(|l| l.starts_with("MemTotal:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024)
}

fn power_state() -> (bool, Option<bool>) {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else { return (false, None) };
    let mut battery = false;
    let mut ac = None;
    for e in entries.flatten() {
        let kind = fs::read_to_string(e.path().join("type")).unwrap_or_default();
        match kind.trim() {
            "Battery" => battery = true,
            "Mains" => {
                let online = fs::read_to_string(e.path().join("online")).unwrap_or_default();
                ac = Some(ac.unwrap_or(false) || online.trim() == "1");
            }
            _ => {}
        }
    }
    (battery, ac)
}
