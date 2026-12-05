# FO-Profiles Specification (v0.1)

## 1. Two independent axes (brief §6)

**Memory tier** (controls VRAM-bound levers: texture pool, VSM pages, Nanite streaming): `4GB`, `6GB`, `8GB`, `12GB`, `16GB+`.
**Performance tier** (controls GPU-time levers: Lumen internals, shadow rays, clouds and fog sampling, foliage and Nanite density): `Entry`, `Balanced`, `Performance`, `High Fidelity`.

Effective profile = `MemoryTier[m] ⊕ PerformanceTier[p]`. Each cvar belongs to exactly one axis, so the axes never fight over the same cvar.
This gives 20 combinations from 9 small tables, not 20 hand-made presets.

> Naming note: "Performance" as a *tier* means "favor frame rate"; "Entry" means "lowest-end GPUs, accepts visible changes";
> "High Fidelity" means "only the near-invisible savings". Order from most to least aggressive: Entry > Performance > Balanced > High Fidelity.

## 2. Selection mechanism
| Step | Behavior | Category |
|---|---|---|
| 1 | Player opens the FO UI and picks a memory tier and a performance tier. | 1 |
| 2 | If `GetGPUMemoryGB` is callable (E-01), pre-select the memory tier as a **suggestion** labeled "detected: X GB". | 2 |
| 3 | Choice persisted in `FO_SaveGame` (client-local). | 1 |
| 4 | No automatic GPU-model detection is claimed (D-003). | — |

## 3. Profile tables: **all values are TBD**
Values are deliberately **not filled in**. Every value must come from an FO benchmark record (C-09). The table shape is fixed now so that FO-01
experiments fill known slots.

### 3.1 Memory-tier table
| cvar | 4GB | 6GB | 8GB | 12GB | 16GB+ | Experiment |
|---|---|---|---|---|---|---|
| `r.Streaming.PoolSize` | TBD | TBD | TBD | TBD | game default | E-12 |
| `r.Streaming.LimitPoolSizeToVRAM` | TBD | TBD | TBD | default | default | E-12 |
| `r.Streaming.MaxEffectiveScreenSize` | TBD | TBD | default | default | default | E-13 |
| `r.Streaming.UsePerTextureBias` | TBD | TBD | TBD | default | default | E-14 |
| `r.Shadow.Virtual.MaxPhysicalPages` | TBD | TBD | default | default | default | E-17 |
| `r.Nanite.Streaming.StreamingPoolSize` | TBD (may be startup-only) | TBD | default | default | default | E-03/E-18 |

### 3.2 Performance-tier table
| cvar | Entry | Performance | Balanced | High Fidelity | Experiment |
|---|---|---|---|---|---|
| `ark.DesiredVertexCount` | TBD | TBD | TBD | default | E-07 |
| `foliage.MaxTrianglesToRender` | TBD | TBD | default | default | Scenario A |
| `grass.DensityScale` | TBD | TBD | default | default | Scenario A |
| `r.Nanite.MaxPixelsPerEdge` | TBD | TBD | TBD | default | E-18 |
| `r.Nanite.Voxels.MaxPixelsPerEdge` | TBD | TBD | TBD | default | E-18 |
| `r.Shadow.Virtual.ResolutionLodBiasDirectional` | TBD | TBD | TBD | default | E-17 |
| `r.Shadow.Virtual.SMRT.RayCountDirectional` | TBD | TBD | default | default | E-17 |
| `r.VolumetricCloud.ViewRaySampleMaxCount` | TBD | TBD | TBD | default | E-16 |
| `r.VolumetricFog.GridPixelSize` | TBD | TBD | TBD | default | E-16 |
| `r.Lumen.IrradianceFieldGather.ProbeResolution` (only if GI=1) | TBD | TBD | default | default | E-11 |
| `r.VolumetricCloud` (removal) | 0 *only if* E-16 shows sampling reduction is insufficient | default | default | default | E-16 |

"default" = FO does not touch the cvar.

## 4. Compatibility documentation
Each (GPU, memory tier, performance tier) combination that has been benchmarked is listed in `docs/COMPATIBILITY.md` with a link to its result file.
Untested combinations are listed as **untested**, never as "supported".
