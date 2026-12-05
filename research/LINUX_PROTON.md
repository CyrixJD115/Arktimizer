# ASA on Linux: ProtonDB, Proton, launch options and myths

*Research for the Arktimizer companion app's Launch & Proton page. Updated 2026-12-05 (ASA build 26821536, UE 5.8.3).*

ASA has no native Linux build. It runs through Proton: its **DirectX 12** renderer is translated to Vulkan by **vkd3d-proton**
(not DXVK, which only covers DX9 to DX11). BattlEye's Proton support is enabled for ASA, so official servers work on Linux.

## What ProtonDB reports say

Source: the public ProtonDB report dump (`bdefore/protondb-data`, ODbL), filtered to app 2399830. Arktimizer keeps only the aggregates
below, not the reports themselves. The dump contains **99 reports**, written between Oct 2023 and Aug 2026.

| | Reports | "Works" verdict | Reported performance problems |
|---|---|---|---|
| All | 99 | 78 (79%) | 20 of 86 that answered |
| AMD GPUs (including Steam Deck) | 61 | 48 (79%) | 14 of 55 |
| NVIDIA GPUs | 31 | 26 (84%) | 6 of 27 |
| Intel Arc | 5 | n/a | n/a |

- **Hardware:** the most common GPUs are the Steam Deck APU (13), RTX 3060 Ti (7), RTX 3060 (3), and RX 7900 XT, RTX 4080, 4090, 2060 Super
  and 3090 (2 each). Most reporters have 32 GB of RAM (42 reports); 16 GB is next (26). ASA's own minimum is 16 GB.
- **Proton:** 30 reports use GE-Proton (versions 8-21 through 11-1), 36 official Proton and 20 Proton Experimental.
- **Problems mentioned in notes:** low FPS (about a third of reports), crashes (29), FSR (8), BattlEye (6), frame generation (5).
  Shader-compile stutter and VRAM come up less often than on Windows forums.

### Launch options players use (39 reports listed them)

| Option | Reports | Verdict (Arktimizer) |
|---|---|---|
| `gamemoderun` | 15 | Real. Feral GameMode: CPU governor and scheduling. Small but safe gain on laptops and CPU-bound scenes. |
| `mangohud` / `MANGOHUD=1` | 16 | Real. Overlay and logging; Arktimizer uses it for benchmarking, with its own config. |
| `-useallavailablecores` | 7 | **Myth.** The string is not in ASA's binary. It was an ARK: Survival Evolved (UE4) option. |
| `-high` | 5 | **Myth for ASA.** It sets the Windows process priority class; under Proton it changes nothing measurable. |
| `PROTON_USE_NTSYNC=1` | 5 | Real (Proton 10+ / GE-Proton 10-9+ with the `ntsync` kernel module). Can smooth CPU-heavy frames. |
| `PROTON_ENABLE_WAYLAND=1` | 5 | Real (Proton 10+). Native Wayland window; can help HDR and frame pacing, and can break some overlays. |
| `PROTON_ENABLE_NVAPI=1` | 4 | Real, NVIDIA only. Needed for DLSS, DLSS frame generation and Reflex. Recent Proton turns it on by default for many games. |
| `PROTON_HIDE_NVIDIA_GPU=1` | 4 | Real but harmful on NVIDIA: it hides the GPU, so DLSS disappears. Only meant for games that misdetect NVIDIA. |
| `-forcenovsync` | 4 | **Myth.** Not in ASA's binary. Turn V-Sync off in the game menu (`bUseVSync=False`). |
| `-maxMem=`, `-malloc=`, `-cpuCount=`, `-exThreads=` | 2-3 | **Myths.** Source-engine or ARK: SE options; absent from ASA. |
| `-NOVERIFYGC` (Survival Evolved guides) | 0 | **Myth.** Present in the binary, but GC verification is a development-build check that shipping builds already skip. |
| `-dx11` / `-d3d11` / `-dxlevel` | 2-3 | **Harmful or ignored.** ASA's renderer is DX12/SM6 only; at best ignored, at worst the game fails to start. |
| `DXVK_ASYNC=1`, `DXVK_FILTER_DEVICE_NAME` | 2 | **No effect.** DXVK only; ASA runs on vkd3d-proton. |
| `WINE_FULLSCREEN_FSR=1` | 2 | **Obsolete.** GE-Proton's FSR 1 hack. ASA has FSR 3 and DLSS built in. |
| `VKD3D_CONFIG=` | 2 | Real, vkd3d-proton tuning flags. Arktimizer lists the safe ones. |
| `RADV_PERFTEST=` | 2 | Real, AMD (RADV) only. |
| `ENABLE_HDR_WSI=1`, `DXVK_HDR=1` | 2 | Real. HDR with Wayland (needs a compositor that supports it). |

Arktimizer checks every launch argument it lists against `ArkAscended.exe`. The test `engine_names_exist_in_local_binary` fails if an
argument marked "found in binary" is missing, or if one marked "absent" turns up in a new build. The owner's own Steam launch options
included `-useallavailablecores` and `-forcenovsync`; the Launch page now flags both and removes them with one click.

## Verified launch arguments (found in ASA's binary)

`-dx12`, `-nosplash`, `-ExecCmds="…"` (console commands at startup), `-graphicsadapter=N`, `-preferNvidia`/`-preferAMD`/`-preferIntel`,
`-noraytracing`, `-NOSCREENMESSAGES`, `-ResX=`/`-ResY=`, `-windowed`/`-fullscreen`,
`-corelimit=`/`-physicalcorelimit=`, `-USEHYPERTHREADING`, `-culture=`, `-nohmd`, `-clearPSODriverCache`, `-NoTextureStreaming`, `-nosound`,
and debug switches (`-onethread`, `-norhithread`, `-d3ddebug`) that Arktimizer lists only so people can recognise and avoid them.
Full table: [SETTINGS_CATALOG.md](SETTINGS_CATALOG.md#launch-arguments).

## Environment variables Arktimizer offers

| Variable | Effect | Applies to |
|---|---|---|
| `PROTON_ENABLE_NVAPI=1` | DLSS, frame generation, Reflex | NVIDIA |
| `PROTON_ENABLE_NGX_UPDATER=1` | Lets the driver fetch newer DLSS models | NVIDIA |
| `DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE=on` + `…_RENDER_PRESET_SELECTION=render_preset_k` | Driver-level DLSS preset override through dxvk-nvapi (the Linux stand-in for NVIDIA App's override) | NVIDIA |
| `__GL_SHADER_DISK_CACHE_SIZE=10737418240`, `__GL_SHADER_DISK_CACHE_SKIP_CLEANUP=1` | Keeps the NVIDIA shader cache large and stops the driver pruning it. ASA's pipeline cache runs to several GB, so the default size causes recompile stutter after every cleanup. | NVIDIA |
| `__NV_PRIME_RENDER_OFFLOAD=1`, `__VK_LAYER_NV_optimus=NVIDIA_only` | Forces the discrete GPU on hybrid laptops | NVIDIA laptops |
| `VKD3D_FILTER_DEVICE_NAME=` | Picks the GPU for vkd3d-proton (the DX12 equivalent of DXVK's filter) | any |
| `VKD3D_CONFIG=` | vkd3d-proton feature flags | any |
| `RADV_PERFTEST=` | Mesa RADV feature flags | AMD |
| `PROTON_USE_NTSYNC=1` | NT sync primitives in the kernel | any (kernel 6.14+) |
| `PROTON_ENABLE_WAYLAND=1`, `ENABLE_HDR_WSI=1` | Wayland window, HDR | any |
| `gamemoderun`, `game-performance` | CPU governor / power profile wrappers | any |
| `VKD3D_FRAME_RATE`, `VKD3D_SWAPCHAIN_PRESENT_MODE` | Frame cap and present mode (Immediate, Mailbox, FIFO, FIFO relaxed) inside vkd3d-proton | any |
| `VKD3D_VULKAN_DEVICE`, `VKD3D_SHADER_CACHE_PATH` | GPU by index; where the pipeline cache lives (`0` disables it) | any |
| `PROTON_NO_FSYNC`, `PROTON_NO_ESYNC`, `WINE_DISABLE_VULKAN_OPWR` | Troubleshooting: sync primitives; Wayland one-frame-late workaround | any |
| `WINE_CPU_TOPOLOGY=8:0,…,7` | Shows the game only the listed CPUs. On Intel hybrid CPUs (the owner's i5-12450H: P-core threads 0-7, E-cores 8-11) Arktimizer offers a P-cores-only value | any |

`VKD3D_CONFIG` flags worth knowing (vkd3d-proton README): `no_upload_hvv` (do not use resizable BAR for uploads: trades GPU speed for
VRAM), `force_static_cbv` (an NVIDIA speed hack the README itself calls unsafe), `single_queue` (no async compute or transfer queues;
troubleshooting), `nodxr`/`dxr` (ray tracing). The README says most of these variables are for debugging and may change between versions.

## Notes for 4 GB NVIDIA laptops (the owner's RTX 3050 Laptop)

- vkd3d-proton adds some VRAM overhead compared with Windows, so 4 GB cards hit the limit sooner. Arktimizer's 4 GB cap keeps textures at Medium,
  sets `r.Streaming.LimitPoolSizeToVRAM=1` and shrinks the virtual-shadow-map page pool.
- Use DLSS (Balanced or Performance) rather than FSR Ultra Performance: on an RTX card it looks much sharper at a similar cost.
  This needs `PROTON_ENABLE_NVAPI=1`.
- On battery, the GPU power limit drops sharply. Arktimizer's recommendation applies a 0.6 factor and offers the Battery preset.

## Sources

- ProtonDB, ASA page: https://www.protondb.com/app/2399830. Report dump: https://github.com/bdefore/protondb-data (ODbL).
- vkd3d-proton environment variables and VKD3D_CONFIG flags: https://github.com/HansKristian-Work/vkd3d-proton/blob/master/README.md
- Proton runtime config options (10.0): https://github.com/ValveSoftware/Proton/blob/proton_10.0/README.md
- dxvk-nvapi driver settings (DLSS overrides): https://github.com/jp7677/dxvk-nvapi/wiki/Passing-driver-settings
- GE-Proton 10-9 (NTSYNC, FSR 4 upgrade): https://www.gamingonlinux.com/2025/07/ge-proton-10-9-released-with-ntsync-and-fsr4-upgrade-support/
- NVIDIA shader-cache cleanup causing stutter: https://forums.developer.nvidia.com/t/pre-compiled-shader-cache-cleaned-by-nvidia-driver-causing-stutter-when-launching-vulkan-apps/336196
- NVIDIA driver gaming notes (620 series): https://docs.nvidia.com/datacenter/tesla/driver-installation-guide/620/gaming.html
- Steam ASA performance discussions: https://steamcommunity.com/app/2399830/discussions/0/4338734234985666584/ ,
  https://steamcommunity.com/app/2399830/discussions/0/4343239199137965627/
- Steam guides with player-tested Engine.ini values: https://steamcommunity.com/sharedfiles/filedetails/?id=3330671687 ,
  https://steamcommunity.com/sharedfiles/filedetails/?id=3759223333
- Local evidence: string scan of `ArkAscended.exe` (build 26821536), performed by `arktimizer cvars` and the catalog tests.
