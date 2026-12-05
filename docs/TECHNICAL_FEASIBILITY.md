# Technical Feasibility Report (FO-00 final)

**Date:** 2026-12-05 · **Game:** ASA v97, Steam build 26821536, UE `5.8.3-841608+++ARK1+Rel-1.97` · **Reference GPU:** RTX 3050 Laptop 4 GB
**Method:** desk research (graded sources, research/REFERENCES.md) + read-only inspection of the local install (research/LOCAL_INSTALL_INSPECTION.md).
**Not done in FO-00:** installing or opening the DevKit, running the game with changes, or any benchmark. **No performance result exists yet.**

## 1. Executive summary
1. ASA mods are **Blueprint/content UE plugins**, cloud-cooked by CurseForge. There is **no native code** and **no documented way to replace vanilla assets**.
   Asset-level texture, mesh, and foliage optimization of vanilla content (much of the original vision) is **not achievable as a conventional mod** (category 4).
2. The proven mechanism in the ecosystem is **runtime console variables applied by a Blueprint mod**. Mods with ~1.9M combined downloads use it, and two are
   installed on the reference machine. The UE 5.8 systems FO wants to steer (texture streaming budget, VSM, Lumen and Lumen Lite, Nanite and voxels, foliage, clouds
   and fog) expose **registered cvars in ASA's shipping binary**: 131 of 133 candidates verified (L2). Whether each one is *settable* in Shipping is untested (E-03).
3. ASA ships features FO can build on: **Lumen Lite** (UE 5.8, Beta; "enabled with select PC graphics settings" [R1]), an internal **vertex-count scaling**
   controller, internal **GPU memory ratings**, and a `GetGPUMemoryGB` UFunction that may allow VRAM-tier suggestion (E-01).
4. **Reach is structurally limited:** mods load only where the session or server runs them. FO helps single-player users fully, and multiplayer users
   only on servers that add FO.
5. **No existing project publishes benchmarks.** A measured, tiered, reversible, honest optimizer is a real gap.
6. **Blocker:** the DevKit is Windows/Epic-only and needs 1.2–1.5 TB of SSD space. The reference machine runs Linux, so T-001 must be resolved before FO-01 prototyping.

## 2. Feature classification
Categories (brief §3): **1** supported by conventional modding · **2** potentially supported, needs testing · **3** requires external configuration ·
**4** requires engine-level access · **5** impossible or impractical. "Evidence" cites research/REFERENCES.md.

### 2.1 Delivery and platform
| Feature | Cat. | Evidence / reason | Closest legitimate alternative |
|---|---|---|---|
| Blueprint mod packaged in the DevKit, cloud-cooked, published on CurseForge | 1 | [R5][R6][R14], L3 | — |
| Native C++ plugin, DLL, injector, modified exe, runtime hooks | 4 (and excluded by brief) | No documented native path; cloud cooker; L3 | Blueprint + cvars |
| Run on servers that don't list FO | 5 | Server-driven mod loading [R39][R15] | Make FO safe for admins to add (consent-first, server-neutral) |
| Single-player / non-dedicated | 1 | Mods usable in single-player [R17][R15] | — |
| Console platforms | out of scope (PC first) | Cross-platform needs certification review [R6] | Later |

### 2.2 Runtime control
| Feature | Cat. | Evidence / reason |
|---|---|---|
| Apply cvars at session start from Blueprint | 1 (mechanism) | [R17][R18], L3 |
| Specific cvar actually takes effect in Shipping | 2 | Registered (L2); cheat/read-only flags unknown → E-03 |
| Read cvar values back (verify, revert, conflict detection) | 2 | Kismet getter names in binary (L2) → E-04 |
| Persist the player's choice client-side | 1 | Mod GVAS SaveGames observed and parsed (L4) |
| In-game settings UI | 1 | UMG in installed mods (L3) |
| Override the player's `sg.*` choices | 1 (possible) but **not used by default** | D-005 |
| Startup-only cvars (e.g. possibly the Nanite streaming pool) | 3 | Require ini or command line → documented guidance only |
| Device-profile switching (`dp.Override`) for class-level texture biasing | 2 | cvar registered (L2); profiles unknown → E-08, D-006 |

### 2.3 Textures and VRAM
| Feature | Cat. | Evidence / reason | Alternative |
|---|---|---|---|
| Texture pool sized per VRAM tier | 2 | `r.Streaming.PoolSize` etc. registered; [R30] | — |
| Screen-size cap, per-texture bias, hidden-primitive scaling, amortized streaming | 2 | Registered; [R30] | — |
| Selective preservation of creature skin and faces vs clutter | 2 (via device profiles) / 4 (per asset) | Texture groups exist (L2); no per-asset runtime control | Class-level via `dp.Override` if suitable profiles exist |
| Texture variants, recompression (BC changes), mip stripping, resolution reduction of vanilla textures | **4** | No override path (DEVKIT_CAPABILITIES §3) | Runtime residency budgets |
| Official HQ-texture selective download | 3 | DevKit changelog [R10] | Document for 4 GB users |
| Virtual-texture residency tuning | 2 | `ark.RVTHeightPreload*`, `r.VT.*` (L2) | — |

### 2.4 Geometry and environment
| Feature | Cat. | Evidence / reason |
|---|---|---|
| Nanite and voxel density, LOD biases | 2 | Registered (L2) |
| Tune ASA's vertex-count controller | 2 | `ark.VertexCountScaling`/`DesiredVertexCount` (L2); semantics unverified → E-07 |
| Foliage triangle budget, grass density and cull distance | 2 | Registered; used by community mods [R17][R18] |
| Re-author vanilla meshes, LODs, foliage types, HISM settings, shadow casting per asset | **4** | No override path |
| Optimized copy of vanilla maps as a mod map | **5** | Size, licensing, adoption, maintenance (DEVKIT_CAPABILITIES §5) |
| Draw-call reduction (merging, instancing, HLOD) of vanilla content | **4** | Asset/map-level |

### 2.5 Lighting and atmosphere
| Feature | Cat. | Evidence / reason |
|---|---|---|
| Lumen Lite as the "fidelity-restoring" option on 4 GB | 2 | [R1][R27]; cvars registered (L2) → E-11 |
| Lumen and Lumen Lite internal tuning | 2 | Registered (L2) |
| VSM resolution, page cap, ray counts | 2 | Registered (L2) |
| Cloud and fog sampling reduction | 2 | Registered (L2) |
| Material simplification of vanilla materials | **4** | Asset-level |
| Changing the rendering pipeline or shaders | **4** | Engine-level |

### 2.6 Hardware tiers
| Feature | Cat. | Evidence / reason |
|---|---|---|
| Manual two-axis tier selection | 1 | UI + SaveGame |
| VRAM-based tier *suggestion* | 2 | `GetGPUMemoryGB` name in binary (L2) → E-01 |
| Automatic GPU model or generation detection | 2→5 | No demonstrated API; DLSS-support getters are a possible proxy |
| DLSS on GTX; DLSS Frame Generation on RTX 20/30 | **5** | Hardware (Tensor cores, Optical Flow generation) [R33] |
| Per-GPU separate mods | rejected | Brief §6; the two-axis design covers it |

### 2.7 Measurement
| Feature | Cat. | Evidence / reason |
|---|---|---|
| FPS, 1% lows, frame times on Linux/Proton | 1 (external tools) | MangoHud present (L5) |
| Dedicated VRAM, clocks, power, temperature | 1 (external tools) | nvidia-smi present (L5) |
| CapFrameX, GPU-Z, Nsight on Windows | 1 on Windows | Requires the Windows setup (T-015) |
| UE `stat` and profiling in Shipping | 2 | Often compiled out → E-10 |
| RenderDoc / Nsight Graphics frame capture | 2/5 | Likely blocked or unsafe with BattlEye; only in offline single-player with anti-cheat off, if the EULA permits. **Not planned** |

## 3. Major technical risks (top 6; full register in planning/RISKS.md)
R-07 DevKit access (blocker) · R-02 cvars may be inert in Shipping · R-04 reach limited to servers running FO · R-03 engine updates break mods ·
R-06 measurement noise and Proton vs Windows · R-16 single-GPU testing.

## 4. Dependencies
DevKit (Windows + Epic + ≥1.5 TB SSD) · CurseForge account and cloud cooker · a legally installed ASA for testing · MangoHud/nvidia-smi (Linux) or
CapFrameX/GPU-Z (Windows) · community testers for 6–16 GB tiers.

## 5. The answer

**What can we actually build as a conventional ASA mod that measurably improves performance while preserving high visual quality?**

A small, client-side Blueprint mod that, with the player's consent, applies **two-axis (VRAM tier × performance tier) profiles of runtime
console variables**, chosen from levers verified to exist in ASA's UE 5.8 build and **admitted only when FO's own benchmarks show a benefit**:
- **VRAM:** texture-streaming pool sized to the card instead of "unlimited", mip demand capped to the real render resolution, per-texture bias under
  pressure, amortized streaming for steadier 1% lows, and VSM page budgets.
- **GPU time:** cheaper volumetric cloud and fog sampling, VSM resolution and ray-count tuning, Nanite/voxel density, foliage and grass budgets,
  and tuning of ASA's own vertex-count controller.
- **Fidelity:** an evidence-based recommendation to use **Lumen Lite** instead of no GI on low-end GPUs (if E-11 confirms it fits). This could *raise*
  visual quality on the 4 GB reference compared with today's all-Low preset.
- It is reversible, persists the player's choice locally, verifies every setting it applies, reports conflicts, and makes no unmeasured claims.

Whether these levers *measurably* help on ASA is **not yet known**. The mechanism is proven and the levers exist, but no FO benchmark has been run.
FO-01 exists to find out, and a negative result will be published as one.

**What parts of the original vision are not possible without external configuration or engine-level access?**
- **Engine-level / impossible for a conventional mod (category 4–5):** texture variants, recompression, mip stripping, or per-asset resolution reduction of
  vanilla textures; re-authoring vanilla meshes, LODs, Nanite settings, foliage types, or materials; per-asset shadow-casting changes; draw-call reduction
  through merging or instancing; any change to the rendering pipeline, texture streamer, or memory manager; native plugins; DLSS on GTX and DLSS frame
  generation on RTX 20/30; running on servers that don't include FO.
- **External configuration only (category 3):** startup-only cvars via Engine.ini or the command line, NVIDIA driver settings and the NVIDIA App DLSS override,
  and the official high-resolution texture download option. FO will **document** these as optional user guidance but never automate them (D-001).
- **Unproven until tested (category 2):** automatic VRAM detection (`GetGPUMemoryGB`), class-level texture preservation via device profiles, and the runtime
  mutability of every individual cvar.

## 6. Recommendation
**Proceed to FO-01 under the re-scoped plan (D-009).** First, resolve T-001 (DevKit access) and build the benchmark harness and variance baseline (T-002 to T-004). Then the
minimal FO-Core prototype (T-006) answers E-01, E-03, E-04, and E-05, which decide whether the runtime approach is viable on the current build. **Go/no-go point:** if E-03 shows
the streaming, VSM, and Lumen cvars are inert from a mod in Shipping, FO's core premise fails, and the project should pivot to documentation of category-3 guidance
(with the owner's agreement, since that changes the deliverable).
