//! Frame generation: the game's own (FSR or DLSS, set in GameUserSettings.ini) or a Vulkan layer that works on any game
//! (lsfg-vk with Lossless Scaling, OpenFG, FrameFlux), set with environment variables at launch.
//!
//! Layers are enabled through Arktimizer's launch wrapper (`arktimizer-launch`, a small shell script Arktimizer writes into its state folder). Steam's
//! launch options name the wrapper once; Arktimizer then changes the method and multiplier by rewriting `launch.env`, without
//! touching Steam's files. The wrapper only sets environment variables and starts the game: nothing runs inside the game
//! besides the layer the player installed.
//!
//! Sources (2026-12-05): lsfg-vk v2.0.0 docs (lsfg-vk.dev: configuration options, environment variables, pacing modes,
//! troubleshooting), OpenFG README (github.com/sky-is-green/openfg), FrameFlux README (github.com/Project-BIG-official/FrameFlux),
//! AMD's FSR Unreal plugin guide (gpuopen.com/learn/ue-fsr).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::util::{home, state_dir};

/// How generated frames are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    #[default]
    Off,
    /// The game's FSR frame generation (`FrameGenerationMethod=1`). Any GPU, no extra software.
    GameFsr,
    /// The game's DLSS frame generation (`FrameGenerationMethod=2`). RTX 40 and newer only; 3x and 4x need RTX 50.
    GameDlss,
    /// lsfg-vk: Lossless Scaling's frame generation as a Vulkan layer. Needs Lossless Scaling (paid, Steam) and lsfg-vk.
    Lsfg,
    /// OpenFG: open-source Vulkan layer using AMD's MIT-licensed FidelityFX optical flow. Preview.
    OpenFg,
    /// FrameFlux: open-source Vulkan presentation layer. Experimental, no published test results.
    FrameFlux,
}

pub struct MethodInfo {
    pub method: Method,
    pub name: &'static str,
    pub short: &'static str,
    /// Highest multiplier the method supports (Arktimizer's own cap is `MAX_MULTIPLIER`).
    pub max: u32,
    pub in_game: bool,
    pub what: &'static str,
    pub needs: &'static str,
}

/// The highest multiplier Arktimizer offers. Above 4x even good frame generation shows visible artifacts; past 10x it is meaningless
/// on any display that exists.
pub const MAX_MULTIPLIER: u32 = 10;

pub const METHODS: &[MethodInfo] = &[
    MethodInfo {
        method: Method::Off,
        name: "Off",
        short: "Off",
        max: 1,
        in_game: true,
        what: "Every frame you see is a rendered frame. Lowest input lag.",
        needs: "",
    },
    MethodInfo {
        method: Method::GameFsr,
        name: "Game's FSR frame generation",
        short: "FSR FG",
        max: 2,
        in_game: true,
        what: "Built into ASA, no extra software. AMD FSR 3 inserts one generated frame per rendered frame (2x). Works on any GPU and \
               does not need FSR upscaling.",
        needs: "Nothing: the setting goes into GameUserSettings.ini.",
    },
    MethodInfo {
        method: Method::GameDlss,
        name: "Game's DLSS frame generation",
        short: "DLSS FG",
        max: 4,
        in_game: true,
        what: "Built into ASA. NVIDIA DLSS frame generation: 2x on RTX 40, up to 4x (multi frame generation) on RTX 50.",
        needs: "RTX 40 or newer, and PROTON_ENABLE_NVAPI=1. Not available on RTX 30 or older.",
    },
    MethodInfo {
        method: Method::Lsfg,
        name: "Lossless Scaling (lsfg-vk)",
        short: "LSFG",
        max: MAX_MULTIPLIER,
        in_game: false,
        what: "Lossless Scaling's frame generation (LSFG 3.1) as a Vulkan layer. Works on any GPU, also with in-game upscaling. \
               Paced by V-Sync: it works best when rendered fps × multiplier equals your refresh rate exactly.",
        needs: "Lossless Scaling bought on Steam (switch it to the 'lsfg-vk' beta branch) and lsfg-vk v2 installed (Arch: yay -S lsfg-vk).",
    },
    MethodInfo {
        method: Method::OpenFg,
        name: "OpenFG (open source)",
        short: "OpenFG",
        max: 4,
        in_game: false,
        what: "Free, MIT-licensed Vulkan layer using AMD's FidelityFX optical flow; no Lossless Scaling needed. Preview release, \
               tested by its author on AMD RDNA3; NVIDIA is expected to work but unconfirmed.",
        needs: "OpenFG, which Arktimizer can build and install for you (below), or from github.com/sky-is-green/openfg.",
    },
    MethodInfo {
        method: Method::FrameFlux,
        name: "FrameFlux (open source)",
        short: "FrameFlux",
        max: 6,
        in_game: false,
        what: "Free, LGPL Vulkan presentation layer. Experimental: its README claims DX12 via vkd3d-proton but publishes no test results.",
        needs: "FrameFlux, which Arktimizer can download and install for you (below), or from github.com/Project-BIG-official/FrameFlux.",
    },
];

pub fn info(m: Method) -> &'static MethodInfo {
    METHODS.iter().find(|i| i.method == m).expect("every method is listed")
}

/// The player's frame-generation choice, kept in Arktimizer's preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub method: Method,
    /// Displayed frames per rendered frame (1 = off). Clamped to the method's maximum when used.
    pub multiplier: u32,
    /// lsfg-vk: motion resolution scale, 0.25-1.0. Lower is faster and blurrier.
    pub flow_scale: f64,
    /// lsfg-vk / OpenFG / FrameFlux: the lighter model.
    pub performance: bool,
    /// Cap the rendered frame rate at refresh ÷ multiplier (vkd3d-proton's limiter), which V-Sync-paced layers need.
    pub cap_rendered: bool,
    /// Display refresh rate in Hz (0 = detect at startup).
    pub refresh: u32,
    /// The player has chosen on the Frame generation page; until then Arktimizer shows what runs now.
    pub chosen: bool,
    /// Load MangoHud below the frame-generation layer so its overlay and logs count the generated frames too.
    pub hud_counts_generated: bool,
}

impl Default for Choice {
    fn default() -> Self {
        Choice { method: Method::Off, multiplier: 2, flow_scale: 1.0, performance: false, cap_rendered: true, refresh: 0, chosen: false, hud_counts_generated: true }
    }
}

impl Choice {
    /// The multiplier actually used: 1 when off, otherwise clamped to what the method supports.
    pub fn effective(&self) -> u32 {
        match self.method {
            Method::Off => 1,
            m => self.multiplier.clamp(1, info(m).max),
        }
    }

    /// Rendered-frame cap for V-Sync pacing: refresh ÷ multiplier, rounded down (none when off or not wanted).
    pub fn rendered_cap(&self) -> Option<u32> {
        let m = self.effective();
        (self.cap_rendered && m > 1 && !info(self.method).in_game && self.refresh > 0).then(|| (self.refresh / m).max(1))
    }

    /// `[Startup]` GameUserSettings values for the game's own frame generation. Layers turn the game's off, so frames are not
    /// generated twice.
    pub fn game_values(&self) -> Vec<(&'static str, String)> {
        let (method, mult) = match self.method {
            Method::GameFsr => (1, self.effective()),
            Method::GameDlss => (2, self.effective()),
            _ => (0, 1),
        };
        // A multiplier of 1 means no generated frames: store the method as off, and leave the menu's multiplier alone.
        if method == 0 || mult <= 1 {
            return vec![("FrameGenerationMethod", "0".to_string())];
        }
        vec![("FrameGenerationMethod", method.to_string()), ("FrameMultiplier", mult.to_string())]
    }

    /// Environment variables for the chosen layer (empty for the game's own methods and Off).
    pub fn layer_env(&self, lsfg_dll: Option<&Path>) -> Vec<(String, String)> {
        let m = self.effective();
        let mut env: Vec<(String, String)> = Vec::new();
        let mut put = |k: &str, v: String| env.push((k.to_string(), v));
        if m <= 1 {
            return env;
        }
        match self.method {
            Method::Lsfg => {
                // Config-free mode: everything comes from the environment, so no profile has to name ArkAscended.exe.
                put("LSFGVK_ENV", "1".into());
                if let Some(d) = lsfg_dll {
                    put("LSFGVK_DLL_PATH", d.display().to_string());
                }
                put("LSFGVK_MULTIPLIER", m.to_string());
                put("LSFGVK_FLOW_SCALE", format!("{:.2}", self.flow_scale.clamp(0.25, 1.0)));
                if self.performance {
                    put("LSFGVK_PERFORMANCE_MODE", "1".into());
                }
            }
            Method::OpenFg => {
                put("OPENFG_ENABLE", "1".into());
                put("OPENFG_MULTIPLIER", m.to_string());
                if self.performance {
                    put("OPENFG_PERFORMANCE_MODE", "1".into());
                }
                if self.cap_rendered && self.refresh > 0 {
                    put("OPENFG_MAX_PRESENTED_FPS", self.refresh.to_string());
                }
            }
            Method::FrameFlux => {
                put("ENABLE_FRAMEFLUX", "1".into());
                put("FRAMEFLUX_MULTIPLIER", m.to_string());
                put("FRAMEFLUX_PROFILE", if self.performance { "performance" } else { "quality" }.into());
                if self.cap_rendered && self.refresh > 0 {
                    put("FRAMEFLUX_TARGET_FPS", self.refresh.to_string());
                }
            }
            _ => return env,
        }
        if let Some(cap) = self.rendered_cap()
            && self.method == Method::Lsfg
        {
            put("VKD3D_FRAME_RATE", cap.to_string());
        }
        env
    }
}

/// MangoHud's Vulkan layer name, as its manifest declares it.
pub const MANGOHUD_LAYER: &str = "VK_LAYER_MANGOHUD_overlay_x86_64";

/// Marker Arktimizer's wrapper exports when it moved MangoHud below the frame-generation layer (recorded with captures).
pub const HUD_MARKER: &str = "ARKTIMIZER_MANGOHUD_BELOW_FG";
/// The marker's name before the rename (captures recorded then still carry it).
pub const OLD_HUD_MARKER: &str = "FO_MANGOHUD_BELOW_FG";

/// Shell lines for the wrapper: when MangoHud is on (`MANGOHUD=1`), enable it as an explicit layer instead. The Vulkan loader
/// puts implicit layers (lsfg-vk, OpenFG, FrameFlux) above explicit ones, so MangoHud then sits between the frame-generation layer
/// and the driver and sees every presented frame, generated ones included. With `MANGOHUD=1` it is implicit too, and which of
/// the two loads first is not defined (lsfg-vk's docs: "a (kind of) random order").
pub fn hud_reorder_lines() -> String {
    format!(
        "if [ \"${{MANGOHUD:-0}}\" = 1 ]; then\n  unset MANGOHUD\n  export VK_INSTANCE_LAYERS=\"{MANGOHUD_LAYER}${{VK_INSTANCE_LAYERS:+:$VK_INSTANCE_LAYERS}}\"\n  export {HUD_MARKER}=1\nfi\n"
    )
}

/// How a choice fits the display for a given rendered frame rate (before any cap).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// Rendered fps after Arktimizer's rendered-fps cap (lsfg-vk), or as given.
    pub rendered: f64,
    /// Frames shown per second.
    pub shown: f64,
    /// The rendered rate is held at refresh ÷ multiplier.
    pub capped: bool,
    /// More frames than the display shows (uncapped methods only).
    pub over: bool,
    /// Short of the display: the rendered rate does not reach the cap (V-Sync-paced layers then repeat frames unevenly).
    pub under: bool,
    /// The smallest multiplier that still fills the display at this rendered rate, with 5% headroom; fewer generated frames
    /// mean fewer artifacts and less lag. `None` when frame generation is off.
    pub suggested: Option<u32>,
}

pub fn fit(c: &Choice, rendered: f64) -> Fit {
    let m = c.effective();
    let refresh = c.refresh.max(1) as f64;
    let info = info(c.method);
    let cap = c.rendered_cap().map(|x| x as f64);
    let (r, shown) = match cap {
        Some(cap) => (rendered.min(cap), rendered.min(cap) * m as f64),
        // OpenFG and FrameFlux are told the refresh rate and stop generating beyond it.
        None if !info.in_game && c.cap_rendered && m > 1 => (rendered, (rendered * m as f64).min(refresh)),
        None => (rendered, rendered * m as f64),
    };
    let suggested = (m > 1).then(|| (2..=info.max).find(|k| rendered * 0.95 * *k as f64 >= refresh).unwrap_or(info.max));
    Fit {
        rendered: r,
        shown,
        capped: cap.is_some_and(|cap| rendered >= cap),
        over: m > 1 && shown > refresh * 1.02,
        under: m > 1 && !info.in_game && shown < refresh * 0.95,
        suggested,
    }
}

/// Every variable Arktimizer's frame-generation choice may set, so switching methods clears the old ones.
pub const LAYER_VARS: &[&str] = &[
    "LSFGVK_ENV",
    "LSFGVK_DLL_PATH",
    "LSFGVK_MULTIPLIER",
    "LSFGVK_FLOW_SCALE",
    "LSFGVK_PERFORMANCE_MODE",
    "OPENFG_ENABLE",
    "OPENFG_MULTIPLIER",
    "OPENFG_PERFORMANCE_MODE",
    "OPENFG_MAX_PRESENTED_FPS",
    "ENABLE_FRAMEFLUX",
    "FRAMEFLUX_MULTIPLIER",
    "FRAMEFLUX_PROFILE",
    "FRAMEFLUX_TARGET_FPS",
    "VKD3D_FRAME_RATE",
];

/// Frame generation described by a set of game values and launch variables: `(method, multiplier)`.
/// Layer variables win over the game's own setting (a layer generates on top of whatever the game presents).
pub fn active(get: impl Fn(&str) -> Option<String>, env: &BTreeMap<String, String>) -> (Method, u32) {
    let num = |v: Option<&String>| v.and_then(|v| v.trim().parse::<u32>().ok());
    // lsfg-vk v2 (LSFGVK_*) and v1 (ENABLE_LSFG / LSFG_MULTIPLIER).
    if env.contains_key("LSFGVK_ENV") || env.contains_key("LSFGVK_PROFILE") || env.get("ENABLE_LSFG").is_some_and(|v| v != "0") {
        let m = num(env.get("LSFGVK_MULTIPLIER")).or(num(env.get("LSFG_MULTIPLIER"))).unwrap_or(2);
        return (Method::Lsfg, m);
    }
    if env.get("OPENFG_ENABLE").is_some_and(|v| v != "0") {
        return (Method::OpenFg, num(env.get("OPENFG_MULTIPLIER")).unwrap_or(2));
    }
    if env.get("ENABLE_FRAMEFLUX").is_some_and(|v| v != "0" && v != "off") {
        return (Method::FrameFlux, num(env.get("FRAMEFLUX_MULTIPLIER")).unwrap_or(2));
    }
    let g = |k: &str| get(k).and_then(|v| v.trim().parse::<f64>().ok());
    let mult = g("FrameMultiplier").map(|x| x as u32).filter(|x| *x >= 1).unwrap_or(2);
    match g("FrameGenerationMethod").map(|x| x as u32) {
        Some(1) if mult > 1 => (Method::GameFsr, mult),
        Some(2) if mult > 1 => (Method::GameDlss, mult),
        _ => (Method::Off, 1),
    }
}

/// What is installed for the layer methods.
#[derive(Clone, Debug, Default)]
pub struct Installed {
    pub lsfg_layer: bool,
    /// lsfg-vk.dll (Lossless Scaling's `lsfg-vk` branch) or Lossless.dll (older builds; lsfg-vk v2 accepts both names).
    pub lsfg_dll: Option<PathBuf>,
    pub openfg: bool,
    pub frameflux: bool,
}

fn layer_dirs() -> Vec<PathBuf> {
    let h = home();
    let mut v = vec![
        PathBuf::from("/usr/share/vulkan/implicit_layer.d"),
        PathBuf::from("/etc/vulkan/implicit_layer.d"),
        PathBuf::from("/usr/local/share/vulkan/implicit_layer.d"),
        h.join(".local/share/vulkan/implicit_layer.d"),
    ];
    if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
        v.push(PathBuf::from(x).join("vulkan/implicit_layer.d"));
    }
    v
}

fn layer_present(needle: &str) -> bool {
    layer_dirs().iter().any(|d| {
        fs::read_dir(d).is_ok_and(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().to_ascii_lowercase().contains(needle)))
    })
}

pub fn detect() -> Installed {
    let lsfg_dll = crate::game::steam_libraries().into_iter().find_map(|lib| {
        let d = lib.join("steamapps/common/Lossless Scaling");
        ["lsfg-vk.dll", "Lossless.dll"].iter().map(|n| d.join(n)).find(|p| p.is_file())
    });
    use crate::fglayers::{Tool, state};
    Installed {
        lsfg_layer: layer_present("lsfg"),
        lsfg_dll,
        openfg: state(Tool::OpenFg).installed(),
        frameflux: state(Tool::FrameFlux).installed(),
    }
}

impl Installed {
    pub fn ready(&self, m: Method) -> Result<(), String> {
        match m {
            Method::Lsfg if !self.lsfg_layer && self.lsfg_dll.is_none() => {
                Err("Neither lsfg-vk nor Lossless Scaling was found.".into())
            }
            Method::Lsfg if !self.lsfg_layer => Err("Lossless Scaling is installed, but the lsfg-vk layer is not.".into()),
            Method::Lsfg if self.lsfg_dll.is_none() => {
                Err("lsfg-vk is installed, but Lossless Scaling (its lsfg-vk.dll) was not found in your Steam libraries.".into())
            }
            Method::OpenFg if !self.openfg => Err("The OpenFG layer was not found.".into()),
            Method::FrameFlux if !self.frameflux => Err("The FrameFlux layer was not found.".into()),
            _ => Ok(()),
        }
    }
}

/// The display refresh rate, best effort: Hyprland, then xrandr. `None` when neither answers.
pub fn detect_refresh() -> Option<u32> {
    let run = |cmd: &str, args: &[&str]| std::process::Command::new(cmd).args(args).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string());
    let mut best: Option<f64> = None;
    if let Some(t) = run("hyprctl", &["monitors"]) {
        for l in t.lines() {
            // "	1920x1080@143.88000 at 0x0"
            if let Some(hz) = l.split_whitespace().next().and_then(|w| w.split_once('@')).and_then(|(_, hz)| hz.parse::<f64>().ok()) {
                best = Some(best.map_or(hz, |b: f64| b.max(hz)));
            }
        }
    }
    if best.is_none()
        && let Some(t) = run("xrandr", &["--current"])
    {
        for l in t.lines().filter(|l| l.contains('*')) {
            for w in l.split_whitespace().filter(|w| w.contains('*')) {
                if let Ok(hz) = w.trim_end_matches(['*', '+']).parse::<f64>() {
                    best = Some(best.map_or(hz, |b: f64| b.max(hz)));
                }
            }
        }
    }
    best.map(|hz| hz.round() as u32).filter(|hz| (24..=1000).contains(hz))
}

/// A launch-options word that runs Arktimizer's wrapper (also under its name and folder from before the rename).
pub fn is_wrapper(word: &str) -> bool {
    let w = word.trim_matches(['"', '\'']);
    w.ends_with("arktimizer-launch") || w.ends_with("fidelity-optimizer/fo-launch")
}

pub fn wrapper_path() -> PathBuf {
    state_dir().join("arktimizer-launch")
}

pub fn env_path() -> PathBuf {
    state_dir().join("launch.env")
}

/// A value safe to write unquoted into a shell file, or `None`.
fn shell_safe(v: &str) -> Option<String> {
    v.chars().all(|c| c.is_ascii_alphanumeric() || "._-/+:= ,".contains(c)).then(|| format!("'{v}'"))
}

/// Write Arktimizer's launch wrapper and the variables it exports. Returns the wrapper's path, for Steam's launch options:
/// `<path> %command%`.
pub fn write_wrapper(env: &[(String, String)], hud_below_fg: bool) -> anyhow::Result<PathBuf> {
    use anyhow::Context;
    fs::create_dir_all(state_dir())?;
    let mut lines = String::from("# Written by Arktimizer: frame-generation settings for the next ARK launch.\n");
    for (k, v) in env {
        anyhow::ensure!(k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'), "bad variable name {k}");
        let v = shell_safe(v).with_context(|| format!("{k}: value has characters Arktimizer will not put in a shell file"))?;
        lines.push_str(&format!("export {k}={v}\n"));
    }
    if hud_below_fg && !env.is_empty() {
        lines.push_str("# Show generated frames in MangoHud: load it below the frame-generation layer.\n");
        lines.push_str(&hud_reorder_lines());
    }
    fs::write(env_path(), lines)?;
    let script = format!(
        "#!/bin/sh\n\
         # Arktimizer launch wrapper. Steam runs: arktimizer-launch <game command>.\n\
         # It exports the frame-generation variables chosen in Arktimizer (launch.env next to this file), then starts the game.\n\
         # It changes nothing else. Remove it from ARK's launch options to stop using it.\n\
         [ -r '{env}' ] && . '{env}'\n\
         exec \"$@\"\n",
        env = env_path().display()
    );
    let p = wrapper_path();
    fs::write(&p, script)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755))?;
    }
    Ok(p)
}

/// The variables the wrapper currently exports (empty when it has never been written).
pub fn wrapper_env() -> BTreeMap<String, String> {
    let Ok(t) = fs::read_to_string(env_path()) else { return BTreeMap::new() };
    let mut m: BTreeMap<String, String> = t
        .lines()
        .filter_map(|l| l.strip_prefix("export "))
        .filter_map(|l| l.split_once('='))
        .filter(|(k, _)| !k.starts_with("VK_INSTANCE_LAYERS"))
        .map(|(k, v)| (k.to_string(), v.trim_matches('\'').to_string()))
        .collect();
    // The reorder block only takes effect when MangoHud is on; record it as applying (Arktimizer's captures always have MangoHud on).
    m.retain(|k, _| k != HUD_MARKER);
    if t.contains(&format!("export {HUD_MARKER}=1")) || t.contains(&format!("export {OLD_HUD_MARKER}=1")) {
        m.insert(HUD_MARKER.into(), "1".into());
    }
    m
}

/// Whether MangoHud's numbers include generated frames, for a capture with frame generation `(method, multiplier)`,
/// launch variables `env` and average `avg_fps`. `None` when it cannot be told.
pub fn hud_counts_generated(method: Method, mult: u32, env: &BTreeMap<String, String>, avg_fps: f64) -> Option<bool> {
    if method == Method::Off || mult <= 1 {
        return Some(false);
    }
    if info(method).in_game {
        // The game presents its generated frames itself, so every layer sees them (the owner's FSR captures: ~2x the rendered rate).
        return Some(true);
    }
    if env.contains_key(HUD_MARKER) || env.contains_key(OLD_HUD_MARKER) || env.get("VK_INSTANCE_LAYERS").is_some_and(|v| v.contains("MANGOHUD")) {
        return Some(true);
    }
    // With a rendered-fps cap, an average near the cap is the rendered rate; well above it, MangoHud saw generated frames.
    let cap = env.get("VKD3D_FRAME_RATE").and_then(|v| v.parse::<f64>().ok()).filter(|c| *c > 0.0)?;
    Some(avg_fps > cap * 1.25)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipliers_clamp_per_method_and_layers_disable_the_games_own() {
        let mut c = Choice { method: Method::GameFsr, multiplier: 10, ..Default::default() };
        assert_eq!(c.effective(), 2);
        assert_eq!(c.game_values()[0], ("FrameGenerationMethod", "1".to_string()));
        c.method = Method::GameDlss;
        assert_eq!(c.effective(), 4);
        c.method = Method::Lsfg;
        c.refresh = 144;
        assert_eq!(c.effective(), 10);
        assert_eq!(c.game_values()[0].1, "0", "a layer turns the game's frame generation off");
        c.multiplier = 3;
        let env: BTreeMap<_, _> = c.layer_env(Some(Path::new("/x/lsfg-vk.dll"))).into_iter().collect();
        assert_eq!(env["LSFGVK_MULTIPLIER"], "3");
        assert_eq!(env["VKD3D_FRAME_RATE"], "48");
        // The owner's first lsfg-vk session: 4x, cap 36, MangoHud above the layer showed "30 something".
        let mut e4 = env.clone();
        e4.insert("VKD3D_FRAME_RATE".into(), "36".into());
        assert_eq!(hud_counts_generated(Method::Lsfg, 4, &e4, 34.0), Some(false));
        assert_eq!(hud_counts_generated(Method::Lsfg, 4, &e4, 140.0), Some(true));
        e4.insert(HUD_MARKER.into(), "1".into());
        assert_eq!(hud_counts_generated(Method::Lsfg, 4, &e4, 34.0), Some(true));
        assert!(hud_reorder_lines().contains("VK_INSTANCE_LAYERS=\"VK_LAYER_MANGOHUD_overlay_x86_64${VK_INSTANCE_LAYERS:+:$VK_INSTANCE_LAYERS}\""));
        assert_eq!(active(|_| None, &env), (Method::Lsfg, 3));
        c.multiplier = 1;
        assert!(c.layer_env(None).is_empty(), "1x is off");
        let game = |k: &str| match k {
            "FrameGenerationMethod" => Some("1".to_string()),
            "FrameMultiplier" => Some("2".to_string()),
            _ => None,
        };
        assert_eq!(active(game, &BTreeMap::new()), (Method::GameFsr, 2));
    }

    #[test]
    fn fit_respects_the_cap_and_suggests_the_fewest_generated_frames() {
        // The owner's setup: lsfg-vk 4x at 144 Hz, cap 36. Rendering ~49 fps: capped at 36, shown exactly 144, 3x would do.
        let c = Choice { method: Method::Lsfg, multiplier: 4, refresh: 144, ..Default::default() };
        let f = fit(&c, 49.0);
        assert!(f.capped && !f.over && !f.under, "{f:?}");
        assert_eq!((f.rendered, f.shown), (36.0, 144.0));
        assert_eq!(f.suggested, Some(4), "49 × 0.95 × 3 = 139.7 falls short of 144");
        assert_eq!(fit(&c, 55.0).suggested, Some(3));
        // Rendering only 30: short of the 36 cap, so the display is not filled.
        let f = fit(&c, 30.0);
        assert!(f.under && !f.capped && f.shown == 120.0, "{f:?}");
        // The game's FSR 2x has no cap: 98 rendered would be 196 shown on a 144 Hz display.
        let g = Choice { method: Method::GameFsr, multiplier: 2, refresh: 144, ..Default::default() };
        assert!(fit(&g, 98.0).over);
        assert!(!fit(&g, 60.0).over);
    }

    #[test]
    fn wrapper_values_are_shell_safe() {
        assert!(shell_safe("/home/a/.local/share/Steam/steamapps/common/Lossless Scaling/lsfg-vk.dll").is_some());
        assert!(shell_safe("1; rm -rf ~").is_none());
        assert!(shell_safe("$(x)").is_none());
    }
}
