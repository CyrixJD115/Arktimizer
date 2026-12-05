# DevKit Development Setup

**Status: not set up.** This is FO-01 blocker T-001 (risk R-07).

## Official requirements (from DevKit docs [R4])
- Epic Games Launcher → "ARK DevKit" (ASA). Stable and Beta editors are offered. Use **Stable** unless a Beta is needed for a game update.
- **1.2–1.5 TB free**, on an SSD ("more than just a recommendation").
- Windows (the DevKit is listed for Windows only [R2]).
- CPU/GPU/RAM requirements: not published on the pages that could be read (Epic store page returned 403 [R16]).
- A CurseForge account linked in the editor, for upload and cloud cooking [R6].

## Reference machine situation
| Item | Value |
|---|---|
| OS | Arch Linux (no Windows install detected) |
| Free space | ~1.8 TB on the NVMe root (btrfs); ~1 TB on `/mnt/gamingex`; a 3.6 TB disk at `/mnt/devex` |
| Epic client | **Heroic** launcher installed; Wine installed |
| GPU | RTX 3050 Laptop 4 GB. Running the UE 5.8 editor *and* the game for testing will be tight on VRAM |

## Options for T-001
| Option | Pros | Cons / unknowns |
|---|---|---|
| A. DevKit via Heroic + Wine/Proton on Linux | No reboot; uses existing disk | **Unsupported and untested.** UE editor under Wine (DX12 → vkd3d) may crash; the cloud-upload widget and login may fail; 1.5 TB download |
| B. Windows install (dual-boot on a spare disk) | Officially supported; also gives Windows benchmark parity (T-015) | Needs a ≥2 TB SSD partition; reboot workflow |
| C. Separate Windows PC | Clean | Hardware availability |

**Recommendation:** try A for at most a short timebox (does the editor open a template mod and reach "Share Mod"?). If it fails, use B. Record results here either way.

## Workflow once working (from official docs)
1. Create a mod from a template (UGC menu) [R5]. Name the PGD `PrimalGameData_BP_FidelityOptimizer` [R3].
2. Develop the Blueprints (see specifications/FO_CORE.md).
3. `UGC → Share Mod` → cloud cook (PC-only first) [R6].
4. Test the unpublished build with `-mods=<id>-dev` on a local or private server, or as a single-player mod [R7]. Add up to 5 tester accounts.
5. Never use unpublished builds on player servers [R7].

## Repository ↔ DevKit
Binary `.uasset` files are not tracked here (see .gitignore). Text exports (DataTable CSV, Blueprint pseudo-code or screenshots) may be committed under `devkit/` for review.
