# Nanite, Geometry, LOD and Culling Research

## 1. Facts
- Nanite "supports current console and desktop platforms with graphics cards using the latest drivers with DirectX 12 with Shader Model 6 (SM6)" [R29].
- Nanite limitations [R29]: no forward rendering, no MSAA, no lighting channels, no view-specific culling (min screen radius/distance culling), only Opaque and Masked
  materials, no morph targets, WPO "limited", max 16M instances.
- ASA UE 5.8 ships **Nanite Voxels** (`r.Nanite.Voxels.MaxPixelsPerEdge`, `.ViewMeshLODBias.Offset`, `.ShadowLODBias`, `.Streaming.QualityScale.MinQuality`, …)
  and ASA-specific `ark.Nanite.VoxelizePreserveArea.BaseSlotSwap/ModSlotSwap` (L2). Patch 97 says "Foliage and distant vistas are also improved" [R1]. This is
  consistent with Nanite voxel and foliage work, but **ASA has not stated which assets use it.**
- 5.8 foliage types gained "Nanite Pixel Programmable Distance". Skinned meshes gained WPO disable distance and "Disallow Nanite" [R27]. These are asset
  properties (category 4 for vanilla assets).

## 2. What FO can realistically do with packaged mod assets
| Idea | Category | Why |
|---|---|---|
| Re-author vanilla meshes, LODs, or Nanite settings | 4 | No override path |
| Re-author vanilla foliage types or HISM cull distances | 4 | Same |
| Ship FO's own meshes | n/a | FO adds no world content |
| **Runtime Nanite density** `r.Nanite.MaxPixelsPerEdge` (default 1 in stock UE; community uses 4) | 2 | Fewer triangles per pixel. Measure visual impact on rocks and cliffs (scenario C) |
| **Voxel density** `r.Nanite.Voxels.MaxPixelsPerEdge`, `r.Nanite.Voxels.ViewMeshLODBias.Offset` | 2 | New in 5.8; likely affects distant vistas and foliage |
| **Nanite mesh LOD bias** `r.Nanite.ViewMeshLODBias.Offset` | 2 | Coarser clusters |
| **Nanite streaming pool** `r.Nanite.Streaming.StreamingPoolSize` | 2/3 | VRAM lever; probably needs startup (ini → category 3). E-03 checks runtime mutability |
| **Non-Nanite LOD distance** `r.StaticMeshLODDistanceScale`, `r.SkeletalMeshLODBias` | 2 | Creatures and structures are likely non-Nanite skeletal or static meshes. Scenario B/E lever |
| **ASA vertex budget** `ark.DesiredVertexCount` with `ark.VertexCountScaling` | 2 | Tune the game's own controller instead of fighting it (E-07) |
| **Foliage triangle budget** `foliage.MaxTrianglesToRender` | 2 | Community uses 300k–500k; visible thinning risk |
| **Grass** `grass.DensityScale`, `grass.CullDistanceScale` | 2 | Prefer density 0.7–0.8 over removing grass |
| **Culling** `r.HZBOcclusion`, `r.AllowOcclusionQueries` | 2 | Stock defaults are usually right; measure only |
| **Draw-call reduction** | 4 | Instancing, merging, and HLOD of vanilla content are asset/map-level |

## 3. Draw calls and the CPU
ASA scenes with large bases (B) and many creatures (E) are often **CPU/draw-call bound**, and GPU cvars won't help there. FO's benchmark must classify each
scenario as GPU- or CPU-bound first (GPU utilization near 100% vs not) before claiming any lever helps (BENCHMARKING §4).
Animation cost levers (`ark.PostProcessAnimBPLODThreshold`, `ark.DinoIKPerFrameTarget`, L2) are candidates for scenario E. Their semantics are unverified.

## 4. Risks
- Nanite density levers change silhouettes on hero rocks and cliffs, which conflicts with "large environmental" preservation. FO tiers must cap these.
- Fighting `ark.VertexCountScaling` causes oscillation (LOD "breathing"). Detect with frame-time traces and visual review.
