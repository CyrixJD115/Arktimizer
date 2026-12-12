# Frame generation for ASA on Linux

*Research for Arktimizer's Frame generation page. 2026-12-05, ASA build 26821536 (UE 5.8.3), owner's RTX 3050 Laptop (4 GB).*

Frame generation shows extra, interpolated frames between rendered ones. It raises the frame rate you see, not the rate the game
simulates or responds at: aiming still feels like the rendered rate, and artifacts grow as the multiplier grows. Below about
40 rendered fps the generated frames smear visibly in fast motion.

## Two routes

| Route | Methods | Extra software | How Arktimizer sets it |
|---|---|---|---|
| **The game's own** (no extra tool) | FSR frame generation, DLSS frame generation | none | `[Startup] FrameGenerationMethod` and `FrameMultiplier` in GameUserSettings.ini, through Review |
| **A Vulkan layer** (any game) | lsfg-vk (Lossless Scaling), OpenFG, FrameFlux | the layer, and for lsfg-vk the paid Lossless Scaling | environment variables exported by Arktimizer's launch wrapper |

The game's own route is the least hassle and the only one with no unknowns for online play. The layer route reaches higher
multipliers and works with any upscaler.

### The game's own

- `FrameGenerationMethod`: 0 off, 1 FSR (seen in the owner's file on an RTX 3050, where DLSS frame generation is not offered),
  2 assumed DLSS. `FrameMultiplier` sits in the main `ShooterGameUserSettings` section (2 in the owner's file).
- FSR 3 frame generation inserts one frame per rendered frame (2x) and runs on any GPU.
- DLSS frame generation needs RTX 40 or newer (2x); DLSS 4 multi frame generation (3x, 4x) needs RTX 50, and `PROTON_ENABLE_NVAPI=1`.
- Engine switches from AMD's FSR Unreal plugin guide are in the catalog: `r.FidelityFX.FI.Enabled`, `AllowAsyncWorkloads`,
  `UIMode` (HUD on generated frames), `OverrideSwapChainDX12` (frame pacing; read at startup).
- Not offered by Arktimizer: **dlssg-open** (github.com/dniminenn/dlssg-open) makes DLSS frame generation run on RTX 30 under Proton by
  replacing `nvcuda.dll` and patching dxvk-nvapi. It modifies files inside the game's Proton prefix and is untested with
  BattlEye, so Arktimizer only mentions it here.

### Vulkan layers

ASA's DX12 renderer runs on vkd3d-proton, which presents through Vulkan, so a Vulkan layer that hooks presentation sees ASA like
any Vulkan game.

| Layer | License | Multipliers | Needs | Status (Dec 2026) |
|---|---|---|---|---|
| **lsfg-vk** v2.0.0 (lsfg-vk.dev) | CC BY-NC-ND 4.0 | 2x and up; no documented maximum (Lossless Scaling itself goes to 20x). Arktimizer offers up to 10x. 1 = bypass | Lossless Scaling on Steam, switched to its `lsfg-vk` beta branch (provides `lsfg-vk.dll`); Vulkan 1.2 | Released 2026-09-05, actively developed; LSFG 3.1 model |
| **OpenFG** (github.com/sky-is-green/openfg) | MIT | 2x, 3x, 4x | nothing proprietary (AMD FidelityFX optical flow, MIT) | v0.1.0-preview1; tested on AMD RDNA3; NVIDIA expected, unconfirmed |
| **FrameFlux** (github.com/Project-BIG-official/FrameFlux) | LGPL-2.1 | 2x-6x | nothing proprietary | v2.1; claims vkd3d-proton DX12 support but publishes no test results |

One-click install (2026-12-11, `core/src/fglayers.rs`, shared with Steamtimizer): FrameFlux's release ships
`PB-FrameFlux-x86-64-v{2,3,4}.tar.gz` (layer `.so`, manifest, LICENSE) with GitHub SHA-256 digests; Arktimizer picks the CPU level,
checks the digest, and writes the manifest with an absolute `library_path` (`enable_environment ENABLE_FRAMEFLUX=1`, as upstream's
`install.sh`). OpenFG's only release (v0.1.0-preview1) has no assets, so the newest `main` commit is built (CMake + Ninja, glslc,
glslangValidator, Python 3; about 40 s on 16 threads) into `~/.local/share/fg-layers/openfg/<commit>`; its manifest has no enable
variable (the layer loads everywhere and stays inactive until `OPENFG_ENABLE=1` or `enabled = true`). Both sources confirm the
variables below (OpenFG `src/config/config.cpp`: multiplier 2-4; FrameFlux `config/settings.cpp`: multiplier 2-6, profile
`quality` or anything else for performance; it writes `frameflux.ini` in the working directory on first start).

How Arktimizer enables each (the variables come from each project's own documentation):

- lsfg-vk, config-free mode: `LSFGVK_ENV=1 LSFGVK_DLL_PATH=<lsfg-vk.dll> LSFGVK_MULTIPLIER=n LSFGVK_FLOW_SCALE=0.25-1.0
  [LSFGVK_PERFORMANCE_MODE=1]`. lsfg-vk paces by V-Sync only ("requires Vsync, otherwise frames will be skipped"), and pacing works
  properly only when the presented rate equals the monitor's refresh, so Arktimizer also caps the rendered rate at refresh ÷ multiplier
  with `VKD3D_FRAME_RATE` (the same approach as community `DXVK_FRAME_RATE=60 LSFG_MULTIPLIER=4` setups). v1's `ENABLE_LSFG` /
  `LSFG_MULTIPLIER` names are recognised in capture details but not written.
- OpenFG: `OPENFG_ENABLE=1 OPENFG_MULTIPLIER=n [OPENFG_PERFORMANCE_MODE=1] [OPENFG_MAX_PRESENTED_FPS=<refresh>]`.
- FrameFlux: `ENABLE_FRAMEFLUX=1 FRAMEFLUX_MULTIPLIER=n FRAMEFLUX_PROFILE=quality|performance [FRAMEFLUX_TARGET_FPS=<refresh>]`.

When a layer is chosen Arktimizer sets the game's own `FrameGenerationMethod=0`, so frames are not generated twice.

### Arktimizer's launch wrapper

Steam's launch options are read-only for Arktimizer (Steam rewrites its files while it runs). Instead Arktimizer writes
`~/.local/state/arktimizer/arktimizer-launch`, a five-line shell script that sources `launch.env` (the variables chosen on the Frame
generation page) and `exec`s the game. The player pastes `…/arktimizer-launch %command%` into Steam once; after that, switching the method or
multiplier in Arktimizer takes effect on the next launch with no Steam change. Arktimizer only writes values made of safe characters into
`launch.env`. For players who prefer no wrapper, the page also copies a launch line with the variables inline.

## Cautions

- **BattlEye.** A Vulkan layer runs inside the game process. MangoHud and the Steam overlay are layers too and are widely used with
  ASA online; no source found confirms or rules out lsfg-vk, OpenFG or FrameFlux with BattlEye. Try in single player first.
- **Benchmarks and the overlay.** lsfg-vk's docs: layers load in a "(kind of) random order"; if MangoHud loads before the
  frame-generation layer it shows only rendered frames. On the owner's machine (`VK_LOADER_DEBUG=layer`, MangoHud 1.3 API layer,
  lsfg-vk 2.0) `MANGOHUD=1` put MangoHud above lsfg-vk. Enabling MangoHud as an explicit layer instead
  (`VK_INSTANCE_LAYERS=VK_LAYER_MANGOHUD_overlay_x86_64`, without `MANGOHUD=1`) put it below lsfg-vk, next to the driver, so it sees
  generated frames: the approach reported in MangoHud issue #1732 and used by the ps5-capture project. Arktimizer's wrapper does this
  when MangoHud is on, and marks captures with `FO_MANGOHUD_BELOW_FG=1`. Sources: https://github.com/flightlessmango/MangoHud/issues/1732,
  https://github.com/junaydirfan/ps5-capture
- **lsfg-vk troubleshooting (its docs):** turn V-Sync on (or off) in the game, try windowed mode on Wayland, disable other layers to
  test, and keep `lsfg-vk.dll` on the home partition if Steam's sandbox hides other drives.

## Capture details

Since 2026-12-05 Arktimizer saves `<capture>.fo.toml` next to each MangoHud log: the Arktimizer label, the graphics values on disk, and launch
variables with graphics/Proton/frame-generation prefixes (never anything else from the launch line, and never server or account
data). It is written when Arktimizer notices the capture, or later for any capture no Arktimizer apply has followed. The Benchmark page shows from
it: preset, fine-tuning per area, frame generation and the rendered rate, upscaler, resolution, V-Sync and frame limit, launch
variables; and from MangoHud's own log: CPU, GPU, driver, kernel, RAM, CPU governor, and median GPU/CPU load, power, temperature
and clock, plus fps per GPU watt (the signal that exposed the owner's half-speed launch).

## Sources

- lsfg-vk: https://lsfg-vk.dev (configuration options, environment variables, pacing modes, troubleshooting, release v2.0.0);
  archived repo https://github.com/PancakeTAS/lsfg-vk; Decky plugin https://github.com/xXJSONDeruloXx/decky-lsfg-vk;
  Bazzite/Decky walkthrough https://gist.github.com/maxim-saplin/57c64695248f8094547f0ece3c6e0c87
- lsfg-vk 1.0 coverage: https://www.gamingonlinux.com/2025/08/lossless-scaling-frame-generation-for-linux-hits-1-0-with-a-new-ui-making-it-easier-than-ever/
- OpenFG: https://github.com/sky-is-green/openfg
- FrameFlux: https://github.com/Project-BIG-official/FrameFlux
- dlssg-open: https://github.com/dniminenn/dlssg-open
- AMD FSR Unreal plugin guide: https://gpuopen.com/learn/ue-fsr/
