# Baseline

**Status: no baseline measurements exist yet.** They are produced in FO-01 (T-004) following docs/BENCHMARKING.md.
This file records the *reference environment* and the settings baselines to be measured.

## Reference machine (observed 2026-12-04, L5)
| Item | Value |
|---|---|
| GPU | NVIDIA GeForce RTX 3050 Laptop GPU (GA107M), 4096 MiB |
| iGPU | Intel Alder Lake-P GT1 UHD (hybrid graphics: confirm the game runs on the dGPU) |
| NVIDIA driver | 620.73.04 (Linux) |
| Power limit | `nvidia-smi` reports `[N/A]`. TGP must be taken from the OEM spec and observed `power.draw` |
| CPU | 12th Gen Intel Core i5-12450H (12 threads) |
| RAM | 32 GB (31 GiB usable) + 32 GB zram swap |
| OS | Arch Linux, kernel 7.3.6; game via Steam Proton (Proton 11.0 / Experimental / Hotfix installed; version used must be recorded per run) |
| Storage | ASA on a SATA SSD (`/mnt/gamingex`, ext4) |
| Tools available | MangoHud, gamescope, nvidia-smi |
| Game | Steam build 26821536, UE 5.8.3 `ARK1+Rel-1.97` |

## Baselines to measure (T-004)
| ID | Settings | Purpose |
|---|---|---|
| BL-1 "Player current" | The owner's current settings: all `sg.*` 0 except Shadow 1 and Reflection 1; ScreenPercentage 50%; FSR; frame generation **off for core runs** (on in a separate run) | Real-world starting point |
| BL-2 "Vanilla Medium" | In-game Medium preset, 1080p internal, upscaler off | Fidelity target that FO tries to make affordable |
| BL-3 "Vanilla Medium + Lumen Lite check" | BL-2 with `sg.GlobalIlluminationQuality 1` (if Medium doesn't already map to it) | E-11 anchor |

Each baseline × scenarios A–E × ≥3 runs (5 for E-19 variance).
