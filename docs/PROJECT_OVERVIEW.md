# Project Overview

**Arktimizer (FO)** is an open-source project to improve frame consistency, reduce stutter, and reduce VRAM pressure in
*ARK: Survival Ascended* on NVIDIA GPUs, while preserving as much of the game's visual quality as possible.

**It is not** another low-end preset that switches off everything attractive. Core philosophy: *optimize what is expensive, not everything
that looks good* (docs/OPTIMIZATION_PHILOSOPHY.md).

## Target
| | |
|---|---|
| Game | ARK: Survival Ascended v97+ (Unreal Engine 5.8.3, Studio Wildcard branch) |
| Format | Conventional ASA mod built in the official DevKit and distributed via CurseForge (D-001) |
| Platform | PC first (Windows client; Linux/Proton users included) |
| Hardware focus | NVIDIA, GTX 900 → RTX 50 (support only where tested) |
| Reference device | RTX 3050 Laptop GPU, 4 GB VRAM |

## What FO-00 established (see docs/TECHNICAL_FEASIBILITY.md)
- FO can be built as a **runtime-profile mod**: Blueprint logic applying verified console variables in two tiers (VRAM × performance), with a UI,
  local persistence, readback verification, and one-click revert.
- **Asset-level optimization of vanilla content is not possible** for a conventional mod (no override path). The modules were re-scoped accordingly (D-009).
- No existing ASA optimization project publishes benchmarks. FO's distinguishing feature is **measured, reproducible evidence**.

## Modules (logical, one installable mod)
FO-Core · FO-Textures (residency budget) · FO-Environment (foliage, geometry, vertex budget) · FO-Visuals (Lumen/Lumen Lite, VSM, atmosphere) · FO-Profiles (two-axis tiers).

## Where to read next
- docs/TECHNICAL_FEASIBILITY.md: what is and isn't possible, with the final answer
- docs/ARCHITECTURE.md: how it fits together
- planning/TASKS.md: what happens next (FO-01)
- research/EXISTING_MODS.md: what others did and what we learned
