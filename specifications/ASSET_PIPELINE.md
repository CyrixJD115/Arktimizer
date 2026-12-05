# Asset Pipeline Specification (v0.1)

## 1. Status
A conventional ASA mod **cannot replace vanilla assets** (research/DEVKIT_CAPABILITIES.md §3, category 4). FO therefore has **no shipped asset
pipeline** for vanilla content. This document defines (a) the small set of assets FO *does* ship and (b) the research-only metadata pipeline.

## 2. Assets FO ships
| Asset | Purpose |
|---|---|
| PrimalGameData / ModDataAsset | Mod registration [R3] |
| FO_Singleton (Blueprint) | Apply, revert, validate |
| FO_SaveGame (Blueprint SaveGame) | Client-local persistence |
| FO_ProfileTable (DataTable) | Profile rows |
| W_FO_Settings (UMG) | UI |
| Icon and preview image | CurseForge listing (preview 1982×1000 [DevKit UGC Settings]) |

Rules: no third-party assets. No ASE/ATLAS/DLC art needed. Minimal size (FO should be well under 10 MB cooked; it has no textures beyond its icon).

## 3. Change control
- Every profile row change → entry in `CHANGELOG.md` + the benchmark record that justifies it (dev rule 6).
- "Original vs optimized" comparisons (dev rule 7) are kept as **screenshot pairs and metric deltas** in `benchmarks/SCREENSHOTS/` and `benchmarks/RESULTS/`.
  FO modifies settings, not assets, so the "original" is the vanilla-settings capture.
- Every release: rerun `tools/verify_cvars.sh` against the current game build and commit the report (C-08). After any ASA engine upgrade, recook and
  re-verify before re-publishing (R-03).

## 4. Research-only metadata pipeline (only if D-006 is approved)
```
copy of game paks (read-only) → CUE4Parse/FModel (ASA mode) → export METADATA ONLY
  → research/data/texture_inventory_<build>.csv  (path hash, LOD group, format, dims, mips, NeverStream, VT)
  → research/data/scalability_<build>.md         (summarized sg.* mappings)
  → research/data/device_profiles_<build>.md     (profile names + TextureLODGroups summary)
```
No extracted content is ever committed or redistributed. Asset paths may be included for analysis, but no binary data.
