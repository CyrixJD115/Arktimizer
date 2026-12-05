# FO-Environment Specification (v0.1)

Scope: foliage, grass, trees, rocks, water geometry, view and LOD distance, Nanite density. Runtime levers only. Vanilla asset edits are category 4.

| ID | Requirement | Levers (registered, L2) | Evidence |
|---|---|---|---|
| EN-01 | Understand and work **with** ASA's vertex-count scaling controller: document its default target and behavior, then choose per-tier `ark.DesiredVertexCount` instead of overriding `r.ViewDistanceScale` / `foliage.LODDistanceScale` directly. | `ark.VertexCountScaling`, `ark.DesiredVertexCount`, `ark.VC_*` | E-07 |
| EN-02 | Foliage budget per performance tier, with **no visible thinning in the near field (< 30 m)** on scenario A. | `foliage.MaxTrianglesToRender`, `foliage.DensityScale` | Scenario A |
| EN-03 | Grass: reduce density or cull distance before removal. `grass.Enable 0` is never used in default profiles (PvP visibility fairness). | `grass.DensityScale`, `grass.CullDistanceScale`, `r.grass.DensityQualityLevel` | Scenario A/C |
| EN-04 | Nanite density per performance tier, capped so that hero rocks and cliffs at mid distance keep their silhouette (visual review). | `r.Nanite.MaxPixelsPerEdge`, `r.Nanite.ViewMeshLODBias.Offset`, `r.Nanite.Voxels.MaxPixelsPerEdge`, `r.Nanite.Voxels.ViewMeshLODBias.Offset` | E-18 |
| EN-05 | Non-Nanite mesh LOD (structures and creatures) for CPU/GPU relief in scenarios B and E. | `r.StaticMeshLODDistanceScale`, `r.SkeletalMeshLODBias` | Scenario B/E |
| EN-06 | Water: prefer reduced reflection quality over removal. | `r.Water.SingleLayer.Reflection` (removal only in the Entry tier) | Scenario D |
| EN-07 | Streaming hitch smoothing during traversal (research). | `ark.NumMapParticlesToActivatePerFrame`, `r.Streaming.*` | Traversal trace |

Non-goals: changing foliage shadow casting per asset, editing HISM cull distances, regenerating LODs (all category 4).
