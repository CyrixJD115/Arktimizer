# NVIDIA GPU Compatibility Research

## 1. Ground rules
- ASA's published minimum GPU is **GTX 1080 / RX 5600 XT** [R36] (snippet grade; verify on the Steam store page). Anything below is
  **below the game's minimum**, and FO can make no promises there.
- Identical VRAM ≠ identical capability (brief §2). Memory bus, bandwidth, architecture, Tensor/RT cores, and laptop power limits all differ.
- No support claim is made for any GPU until it appears in `docs/COMPATIBILITY.md` **with a benchmark record** (dev rule 13).

## 2. Architecture feature matrix
DLSS rows come from NVIDIA's DLSS pages [R33] (snippet grade: the table checkmarks were not captured in text, so the mapping is inferred and must be re-verified
on the live page). Architecture facts are generally known public specifications.

| Series | Architecture | DX12 / SM6 (Nanite, Lumen) | Tensor cores → DLSS Super Resolution / DLAA / Ray Reconstruction | DLSS Frame Generation | DLSS Multi Frame Gen | HW ray tracing | FSR / TSR (generic) | Driver status |
|---|---|---|---|---|---|---|---|---|
| GTX 900 | Maxwell | DX12 yes; SM6 via driver. Nanite/Lumen feasibility on Maxwell **unverified** | ✖ | ✖ | ✖ | ✖ | ✔ | **580 branch is the last** to support Maxwell [R35]: no new Game Ready drivers after it |
| GTX 10 | Pascal | Yes | ✖ | ✖ | ✖ | ✖ (no RT cores) | ✔ | **Same: 580 is last** [R35] |
| GTX 16 | Turing (no RT/Tensor) | Yes | ✖ | ✖ | ✖ | ✖ | ✔ | Supported |
| RTX 20 | Turing | Yes | ✔ | ✖ | ✖ | ✔ | ✔ | Supported |
| RTX 30 | Ampere | Yes | ✔ | ✖ | ✖ | ✔ | ✔ | Supported |
| RTX 40 | Ada | Yes | ✔ | ✔ | ✖ | ✔ | ✔ | Supported |
| RTX 50 | Blackwell | Yes | ✔ | ✔ | ✔ (DLSS 4/4.5) | ✔ | ✔ | Supported |

**DLSS vs generic upscaling:** DLSS Super Resolution requires Tensor cores (RTX only). FSR and TSR run on any DX12 GPU, including GTX. AMD FSR frame
generation is vendor-agnostic, but its availability in ASA's menu per GPU is unverified. ASA ships DLSS, Streamline, and FSR plugins (L1).
"ARK: Lost Colony" was associated with DLSS 4 Multi Frame Generation in NVIDIA's announcement [R34] (snippet grade).
The reference RTX 3050 Laptop therefore has DLSS SR but **no DLSS frame generation**. Its current `FrameGenerationMethod=1` is therefore a non-DLSS method (enum mapping unverified).

## 3. VRAM tiers (examples by commonly published specs; verify per SKU)

| FO memory tier | Example NVIDIA GPUs (desktop / laptop) | ASA internal rating (inferred from `ark.settings.GPUMemory.Cutoff*` help text, L2) |
|---|---|---|
| **4 GB** | GTX 970 (3.5+0.5), GTX 980, GTX 1050 Ti, GTX 1650 / 1650 SUPER; RTX 3050 Laptop 4 GB (reference), GTX 1650 Laptop | low (< 7.5 GB) |
| **6 GB** | GTX 980 Ti, GTX 1060 6 GB, GTX 1660 / Ti / SUPER, RTX 2060 6 GB, RTX 3050 6 GB; RTX 3060 Laptop, RTX 4050 Laptop, RTX 2060 Laptop | low (< 7.5 GB) |
| **8 GB** | GTX 1070 / 1080, RTX 2060 SUPER / 2070 / 2080, RTX 3050 8 GB / 3060 Ti / 3070 / 3070 Ti, RTX 4060 / 4060 Ti 8 GB, RTX 5060 / 5060 Ti 8 GB; RTX 3070 Laptop, RTX 4060 / 4070 Laptop, RTX 5060 / 5070 Laptop | medium (7.5–11.5 GB) |
| **12 GB** | RTX 2060 12 GB, RTX 3060 12 GB, RTX 3080 12 GB / 3080 Ti, RTX 4070 / SUPER / Ti, RTX 5070; RTX 4080 Laptop, RTX 5070 Ti Laptop | high (≥ 11.5 GB) |
| **16 GB+** | RTX 4060 Ti 16 GB, RTX 4070 Ti SUPER, RTX 4080 / SUPER, RTX 4090 (24), RTX 3090 / Ti (24), RTX 5060 Ti 16 GB, RTX 5070 Ti, RTX 5080, RTX 5090 (32); RTX 4090 Laptop (16), RTX 5080 / 5090 Laptop | high |

Interesting alignment: ASA's own memory ratings appear to bucket at ~7.5 GB and ~11.5 GB. FO's 5-tier memory axis is finer at the bottom (4 / 6 / 8), which is
exactly where ASA's single "low" bucket lumps very different cards together. That is a justification for FO's existence. **Inference from binary strings; confirm with E-01/E-02.**

## 4. Laptop vs desktop
- Laptop GPUs share names with desktop parts but have configurable power limits (TGP). The same "RTX 3050 Laptop" can perform very differently across
  chassis. FO benchmark records **must capture** TGP and power-limit readings (nvidia-smi `power.limit`, which reported `[N/A]` on the reference laptop;
  use NVIDIA's spec sheet or the OEM page plus observed `power.draw` under load), clocks, temperature, and AC vs battery.
- Thermal throttling makes long runs drift. BENCHMARKING.md requires a warm-up and repeated runs.
- **Hybrid graphics (Optimus/PRIME):** the reference laptop has Intel UHD + NVIDIA. Benchmarks must confirm the game is on the dGPU
  (Proton: check `RHI.AdapterName` in the log or the MangoHud GPU name).
- Laptop VRAM is often smaller than the desktop part with the same name (e.g. RTX 4080 Laptop 12 GB vs desktop 16 GB).

## 5. Can FO select a tier automatically?
| Mechanism | Evidence | Category |
|---|---|---|
| Read VRAM through ASA's `GetGPUMemoryGB` | UFunction name in binary among ASA settings functions (L2) | 2 (E-01) |
| Read adapter name | `RHI.AdapterName` appears as a crash-context key, not shown to be a cvar; `GetConsoleVariableStringValue` exists | 2/5 (E-04) |
| Engine hardware benchmark (`RunHardwareBenchmark`, `ApplyHardwareBenchmarkResults`) | Names in binary. Those apply `sg.*` (P4 conflict). Can a mod read the scores? | 2 |
| Detect GPU **generation** or Tensor cores | ASA exposes `GetSupportedSuperResolutionQualityLevels` / `GetReflexSupported` (names only). DLSS availability is a proxy for RTX | 2 |

**Policy (D-003):** until E-01 is demonstrated, FO **asks the player** to pick a memory tier (with a suggestion if detection works). It never claims automatic detection.

## 6. Generation-specific notes for profiles
- **GTX 900/10 (Maxwell/Pascal):** below or at minimum spec; drivers frozen at 580. FO offers the Entry tier "as is". No compatibility claim.
- **GTX 16:** no DLSS → FSR/TSR guidance; otherwise like Pascal-class performance.
- **RTX 20/30:** DLSS SR available. No DLSS FG; FSR FG may be available. The reference device is here.
- **RTX 40/50:** DLSS FG / MFG available. Frame generation adds VRAM use (an extra overhead on 8 GB cards), which must be measured.
