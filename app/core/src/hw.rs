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
    pub cpu_threads: Option<usize>,
    pub ram_mib: Option<u64>,
    pub has_battery: bool,
    pub on_ac: Option<bool>,
}

impl Hardware {
    /// The GPU Arktimizer tunes for: the first NVIDIA GPU, otherwise the one with the most VRAM.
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

/// Marketed card size for a VRAM threshold or a reported size (cards report a little under what they are sold as).
pub fn nominal_gb(mib: u64) -> u64 {
    match mib {
        0..=4096 => 4,
        4097..=5120 => 5,
        5121..=6144 => 6,
        6145..=8192 => 8,
        8193..=10240 => 10,
        10241..=12288 => 12,
        12289..=16384 => 16,
        _ => mib.div_ceil(1024),
    }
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
    let cpu_threads = std::thread::available_parallelism().ok().map(|n| n.get());
    Hardware { gpus, cpu: cpu_model(), cpu_threads, ram_mib: ram_mib(), has_battery, on_ac }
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

/// AMD and Intel GPUs from sysfs (those that report dedicated VRAM), named from the system's pci.ids when available.
fn amd_gpus_sysfs() -> Vec<Gpu> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else { return Vec::new() };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let dev = e.path().join("device");
        let vendor_id = fs::read_to_string(dev.join("vendor")).unwrap_or_default().trim().to_string();
        let vendor = match vendor_id.as_str() {
            "0x1002" => "AMD",
            "0x8086" => "Intel",
            _ => continue,
        };
        let Some(bytes) = fs::read_to_string(dev.join("mem_info_vram_total"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
        else {
            continue;
        };
        let device_id = fs::read_to_string(dev.join("device")).unwrap_or_default().trim().to_string();
        let pretty = pci_name(&vendor_id, &device_id).unwrap_or_else(|| format!("{vendor} GPU ({name})"));
        out.push(Gpu { name: pretty, vram_mib: bytes / (1024 * 1024), driver: None, vendor });
    }
    out
}

/// Device name from pci.ids, e.g. "Navi 23 [Radeon RX 6600/6600 XT/6600M]".
fn pci_name(vendor: &str, device: &str) -> Option<String> {
    let (v, d) = (vendor.trim_start_matches("0x").to_ascii_lowercase(), device.trim_start_matches("0x").to_ascii_lowercase());
    let text = ["/usr/share/hwdata/pci.ids", "/usr/share/misc/pci.ids", "/usr/share/pci.ids"]
        .iter()
        .find_map(|p| fs::read_to_string(p).ok())?;
    let mut in_vendor = false;
    for line in text.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if !line.starts_with('\t') {
            in_vendor = line.to_ascii_lowercase().starts_with(&v);
            continue;
        }
        if in_vendor && !line.starts_with("\t\t") {
            let l = line.trim_start();
            if l.to_ascii_lowercase().starts_with(&d) {
                return Some(l[d.len()..].trim().to_string());
            }
        }
    }
    None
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

/// On Intel hybrid CPUs (performance + efficiency cores), the logical CPUs of the performance cores, from
/// `/sys/devices/cpu_core/cpus`. `None` on CPUs without efficiency cores.
pub fn performance_cpus() -> Option<Vec<u32>> {
    if !std::path::Path::new("/sys/devices/cpu_atom/cpus").exists() {
        return None;
    }
    parse_cpu_list(std::fs::read_to_string("/sys/devices/cpu_core/cpus").ok()?.trim())
}

/// Parse a kernel CPU list such as `0-7,10,12-13`.
pub fn parse_cpu_list(s: &str) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    for part in s.split(',').filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => out.extend(a.trim().parse::<u32>().ok()?..=b.trim().parse::<u32>().ok()?),
            None => out.push(part.trim().parse().ok()?),
        }
    }
    (!out.is_empty()).then_some(out)
}

/// `WINE_CPU_TOPOLOGY` value that shows the game only these CPUs.
pub fn wine_topology(cpus: &[u32]) -> String {
    format!("{}:{}", cpus.len(), cpus.iter().map(u32::to_string).collect::<Vec<_>>().join(","))
}

#[cfg(test)]
mod topology_tests {
    #[test]
    fn cpu_lists() {
        assert_eq!(super::parse_cpu_list("0-3,8,10-11"), Some(vec![0, 1, 2, 3, 8, 10, 11]));
        assert_eq!(super::parse_cpu_list("x"), None);
        assert_eq!(super::wine_topology(&[0, 1, 2, 3]), "4:0,1,2,3");
    }
}
