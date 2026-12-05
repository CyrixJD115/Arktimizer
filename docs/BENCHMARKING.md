# Benchmarking Methodology

**Rule:** no performance number is published without a result record in `benchmarks/RESULTS/` that someone else could reproduce (dev rules 13–14).

## 1. Metrics
| Metric | Definition | Primary? |
|---|---|---|
| Average FPS | frames / seconds over the capture window | secondary |
| **1% low FPS** | FPS equivalent of the 99th-percentile frame time | **primary** |
| 0.1% low FPS | 99.9th-percentile frame time | primary for stutter |
| **Frame-time consistency** | stdev of frame time; count of frames > 33.3 ms and > 50 ms | **primary** |
| **Dedicated VRAM** | NVML/nvidia-smi `memory.used` for the GPU; report median and **p99** | **primary** |
| System RAM | process RSS (Linux: `/proc/<pid>/status` of the Wine process) or Task Manager commit (Windows) | secondary |
| Loading behavior | time from "Join/Load" click to controllable character (stopwatch or log timestamps); hitch count in the first 60 s | secondary |
| Texture pop-in | time until fixed reference surfaces are sharp after teleport; rubric 0–3 | primary (visual) |
| Visual quality | paired screenshots + FLIP/SSIM + human rubric (§6) | primary (visual) |
| Context | GPU clocks, power draw, temperature, CPU and GPU utilization | required for validity |

## 2. Tools
| Platform | Frame timing | GPU/VRAM | Notes |
|---|---|---|---|
| **Linux/Proton (reference, D-008)** | **MangoHud** (`MANGOHUD_CONFIG=output_folder=…,log_duration=…,autostart_log=…`), CSV per run | `nvidia-smi --query-gpu=timestamp,memory.used,utilization.gpu,clocks.gr,power.draw,temperature.gpu --format=csv -lms 500` | Both installed on the reference machine (L5) |
| Windows | **CapFrameX** (PresentMon-based) | **GPU-Z** sensor log, or nvidia-smi | T-015 |
| Deep GPU profiling | **NVIDIA Nsight Systems** (CPU/GPU timeline) is generally usable on retail games; **Nsight Graphics** and **RenderDoc** need API capture/injection | — | Capture tools that inject into the process may conflict with **BattlEye**. Use only in offline single-player with anti-cheat disabled, if the EULA permits. **Not part of the standard protocol** |
| In-engine | `stat fps`, `stat unit`, `stat gpu` if available in Shipping (E-10) | — | Supplementary only |

## 3. Controlled conditions (fixed for baseline and FO runs)
- Same **game build** (Steam build id + engine string), **driver**, **Proton version** (D-008), and **FO version and profile**.
- Same **save** (SHA-256 recorded), **map**, **spawn/camera position**, **time of day**, **weather** (forced via admin commands; record the commands).
- Same **graphics settings**: export `GameUserSettings.ini` `[ScalabilityGroups]` + upscaler/frame-gen settings into the record (redact non-graphics lines).
- Same **resolution, window mode, frame cap (none), V-Sync off**, and frame generation **off** for core measurements. Frame-gen results are reported separately.
- **Laptop:** AC power; fixed OS power profile; NVIDIA power mode recorded; chassis on a hard surface; ambient temperature noted; 10-minute warm-up.
- **Shader caches:** state whether warm (≥1 prior pass of the same route) or cold. Default: **warm**, because cold-cache stutter is measured separately.
- Background: Steam overlay off, no browser, network-only processes noted.

## 4. Procedure
1. Launch, load the save, wait 60 s after control returns (streaming settles).
2. For each scenario: **3 passes minimum** (5 during E-19), each a 60 s fixed-view capture or a scripted traversal of the same length.
3. Classify the bottleneck: GPU utilization ≥ 95% → GPU-bound; otherwise CPU-bound. **Do not claim GPU-lever wins in CPU-bound scenes.**
4. A/B order alternates (baseline, FO, baseline, FO…) to cancel thermal drift.
5. Compute per-run metrics, then mean ± 95% CI across runs.
6. A change "helps" only if its improvement exceeds the **minimum detectable effect** (2× the run-to-run CI from E-19) **and** passes the visual rubric.

## 5. Result record template (`benchmarks/RESULTS/<date>_<scenario>_<profile>.md`)
```
id: 2026-12-XX_A_4GB-Balanced_v0.1
fo_version / profile:     | game build / engine string:  | driver / proton:
gpu / vram / tgp(W):      | cpu / ram:                    | os:
settings: sg.* …, ScreenPercentage …, upscaler …, framegen off
scenario: A (save sha256 …, viewpoint …, weather cmds …)
cache state: warm | runs: 3 | bottleneck: GPU (util 98%)
results (mean ± CI): avg FPS, 1% low, 0.1% low, >50 ms count, VRAM median/p99, RAM
visual: FLIP mean …, SSIM …, rubric (blur/pop-in/lighting) …, screenshots: ../SCREENSHOTS/…
raw logs: (path or archive hash)
conclusion: helps / no effect / harms (with numbers)
```

## 6. Visual comparison protocol
- **Fixed views:** 3 per scenario (near: creature or character close-up; mid: terrain plus structures; far: vista), captured identically for baseline and FO.
- **Objective:** NVIDIA **FLIP** (open-source perceptual image difference) and SSIM per pair. Report mean and max error regions.
- **Subjective rubric (0 = identical … 3 = obvious):** texture blur on preserved classes; pop-in after teleport; lighting/atmosphere change; shadow artifacts.
- **Blind A/B (FO-04):** randomized pairs, ≥5 viewers where possible.
- Screenshots live in `benchmarks/SCREENSHOTS/<record-id>/` and are kept small (PNG crops plus a downscaled full frame) to limit repo size.

## 7. Scenarios
Defined in `benchmarks/TEST_SCENARIOS.md`: A dense jungle · B large player base · C open landscape · D water and reflections · E creature-heavy.
