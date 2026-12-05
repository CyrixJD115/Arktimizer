# Tasks & Experiments

Status values: `todo` · `doing` · `blocked` · `done`. Priority: **P0** blocks everything after it; P1 is the FO-01 core; P2 is valuable but deferrable.

## FO-00 (complete: 2026-12-05)
| ID | Task | Status |
|---|---|---|
| T-000a | Inspect workspace and local ASA install (read-only) | done → research/LOCAL_INSTALL_INSPECTION.md |
| T-000b | Establish repository structure | done |
| T-000c | DevKit capability research | done (desk research only; DevKit not installed) → research/DEVKIT_CAPABILITIES.md |
| T-000d | Existing-project survey and matrix | done → research/EXISTING_MODS.md |
| T-000e | Cvar inventory and verification tool | done → tools/verify_cvars.sh, research/data/ |
| T-000f | Architecture, roadmap, specs, risks | done |
| T-000g | Research tooling evaluation (uesave-rs, ooz/pyooz, CUE4Parse) | done → research/TOOLING.md |
| T-000h | Feasibility report | done → docs/TECHNICAL_FEASIBILITY.md |

## FO-01: prioritized task list

### P0: unblockers (do first, in this order)
| ID | Task | Output | Depends |
|---|---|---|---|
| **T-001** | **Get a working DevKit environment.** Option A: Windows install (native or a dual-boot partition) with ≥1.5 TB SSD [R4]. Option B (try first, cheap): Epic DevKit through Heroic/Wine/Proton on the Linux reference machine. Record exactly what works. | devkit/DEVELOPMENT_SETUP.md updated with results | — |
| **T-002** (done 2026-12-05: tools/bench/) | **Benchmark harness on the reference machine:** MangoHud frame-time logging config, `nvidia-smi` 1 Hz VRAM/clock/power/temperature logger, run-sheet template, results folder convention. | `tools/bench/` scripts + benchmarks/RESULTS/README.md | — |
| **T-003** | **Create the five benchmark saves** (single-player, The Island unless noted): fixed time of day and weather via admin commands, camera path or fixed viewpoints. Document each with an ASA save parser (TOOLING §5). | benchmarks/TEST_SCENARIOS.md filled in; saves archived outside git (size) with SHA-256 recorded | T-002 |
| **T-004 / E-19** | **Measure run-to-run variance**: 5 runs × scenario on unchanged settings. Defines the minimum detectable effect. | benchmarks/RESULTS/variance_* | T-002, T-003 |
| **T-017** (done 2026-12-05: tools/fo/) | **`fo` companion tool (Rust, D-014):** detect, game, recommend, profile, ini apply/diff/revert/status, bench setup/log/summary/compare, cvars verify. Ports of verify_cvars.sh and summarize.py checked for identical output on build 26821536. 11 unit tests. | `tools/fo/` | — |
| **T-018** (done 2026-12-05: app/) | **GUI app `fidelity-optimizer` (Rust + iced, D-015)**, superseding T-017's `tools/fo`: Overview with hardware-based recommendation; 10 presets (Potato → Cinematic, plus Competitive and Battery) with VRAM caps; settings editor over a catalog of 364 settings (297 ini, 37 launch arguments, 30 Linux variables) with cost/VRAM/look ratings and evidence; console-variable explorer from the local binary; launch-option builder with myth detection; MangoHud benchmark page with frame-time chart and baseline comparison; Auto-Tune; backups and history. 25 core tests. | `app/`, research/SETTINGS_CATALOG.md, LINUX_PROTON.md, HARDWARE_AND_PRESETS.md | T-017 |
| **T-019** | **Owner's first measured session with the app:** turn on FO benchmark logging, capture a baseline at a fixed spot, apply Low+, capture again, then run Auto-Tune at 60 fps. Commit the CSV summaries to benchmarks/RESULTS/. | benchmarks/RESULTS/ | T-018 |
| **T-005** | **Ask upstream:** (a) Studio Wildcard / DevKit community: is there any supported vanilla asset override? Are client-side cvar changes from mods acceptable policy-wise? (b) Read the ASA EULA for asset-inspection terms (gates D-006). | planning/DECISIONS.md updates | — |

### P1: FO-01 core (runtime-budget prototype)
| ID | Task / Experiment | Output | Depends |
|---|---|---|---|
| **T-006** | **Minimal FO-Core prototype** in the DevKit: PGD + singleton applying a hard-coded cvar list at world load, readback (C-02/C-03), SaveGame, Revert, log. **Prototype only, not the full mod.** Test with `-mods=<id>-dev` [R7]. | DevKit project (outside this repo or in `devkit/` as text exports) | T-001 |
| **E-01** | Is `GetGPUMemoryGB` (ASA user settings) callable from a mod Blueprint? Return values on the 4 GB reference (and any other GPU available). | DECISIONS D-003 update | T-006 |
| **E-03** | For every cvar in `tools/cvar_candidates.txt` that a profile might use: is it settable at runtime in Shipping (readback after set)? In single-player, and on an unofficial dedicated server without admin? | research/data/CVAR_MUTABILITY_<build>.md | T-006 |
| **E-04** | Blueprint readback via `GetConsoleVariable{Int,Float,Bool,String}Value`. | Same | T-006 |
| **E-05** | Earliest apply point; re-apply needs on map travel, respawn, and settings apply. | FO_CORE §3 confirmed | T-006 |
| **E-06** | Precedence: change `sg.*` in the menu after FO applied; check which FO cvars survive. Revert correctness. | FO_CORE C-05 detail | T-006 |
| **E-02** | Capture ASA's effective `sg.*` → cvar mappings: for each group and level, read the managed cvars (console or prototype). | research/data/SCALABILITY_<build>.md | T-006 or console |
| **E-12** | Texture pool sweep (TEXTURE_OPTIMIZATION §5). | Results + FO_PROFILES 4GB pool value | T-004 |
| **E-13** | `r.Streaming.MaxEffectiveScreenSize` at 50% render scale. | Results | T-004 |
| **E-14** | `r.Streaming.UsePerTextureBias` under a constrained pool. | Results | T-004 |
| **E-11** | Lumen Lite: GI 0 vs 1 vs 2 on scenarios A/B/C/D, 4 GB. | Results + VI-01 recommendation | T-004 |
| **T-014** | Visual comparison method: fixed-view screenshot pairs, NVIDIA FLIP and SSIM scores, a 0–3 blur/pop-in rubric, and a blind A/B protocol. | docs/BENCHMARKING.md §6 tooling finalized | T-002 |

### P2: valuable, deferrable
| ID | Task / Experiment | Depends |
|---|---|---|
| T-011 | Research-only pak metadata inspection with CUE4Parse/FModel: scalability ini, device profiles, texture inventory (TOOLING §4). **Only if D-006 is approved.** | T-005 |
| E-07 | `ark.VertexCountScaling` / `ark.DesiredVertexCount`: defaults, behavior, interaction with `r.ViewDistanceScale`. | T-006 |
| E-08 | Device profiles: list (`dp.LogActiveDeviceProfile`), test `dp.Override`, measure per-texture-group effects. | T-011 helps |
| E-09 | Enumerate Sparse Data Override properties in the DevKit (any rendering-relevant?). | T-001 |
| E-10 | Profiling availability in Shipping: which `stat` commands work; what `ark.ShowUI` does. | — |
| E-15 | Does ASA honor user `Engine.ini` `[SystemSettings]` on UE 5.8? (Documentation for category 3 guidance only.) | T-004 |
| E-16 | Clouds and fog sampling vs removal. | T-004 |
| E-17 | VSM levers incl. `MaxPhysicalPages` VRAM effect. | T-004 |
| E-18 | Nanite and voxel density levers. | T-004 |
| T-015 | Proton-vs-Windows parity: repeat the baseline on Windows (same hardware if dual-boot) to bound Proton's effect on results. | T-001 |
| T-016 | Generator: profile tables (Markdown) → CSV for DataTable import. | T-006 |

## FO-01 exit criteria
See planning/MILESTONES.md FO-01.
