# References

All sources consulted during FO-00 (research window: 2026-12-04/05). Other documents cite these by ID, e.g. `[R6]`.

**Evidence grades** (used throughout the project):

| Grade | Meaning |
|---|---|
| **A — Primary, read** | Official Studio Wildcard / Epic / NVIDIA / CurseForge page, fetched and read in full or in relevant part. |
| **B — Secondary, read** | Third-party page (wiki, blog, mod page, news) fetched and read. |
| **C — Snippet only** | Seen only as a search-engine summary; the page itself was not read (blocked or not fetched). Must be re-verified before being relied on. |
| **L — Local observation** | Observed directly on the reference machine (files, binary strings, configs). Reproducible with the commands in `research/LOCAL_INSTALL_INSPECTION.md`. |
| **X — Failed** | Page could not be accessed. Listed so nobody assumes it was read. |

## Studio Wildcard / DevKit / CurseForge (official)

| ID | Source | Grade | Notes |
|---|---|---|---|
| R1 | ARK wiki, Patch 97.0 — https://ark.wiki.gg/wiki/ARK:_Survival_Ascended/Patch/97.0 | B | Community transcription of official v97 notes. "Upgraded to Unreal Engine 5.8 … Lumen Lite is currently enabled with select PC graphics settings". Availability Nov 6, 2026. |
| R2 | ARK wiki, Mod:DevKit — https://ark.wiki.gg/wiki/Mod:DevKit | B | DevKit = UE editor build on Epic Store, Windows only. Last edited 2024-03-16. |
| R3 | DevKit Docs — Additional Information — https://devkit.studiowildcard.com/getting-started/additional-information | A | PrimalGameData naming rule; ASE/ATLAS asset-use permissions; DLC art rules. |
| R4 | DevKit Docs — Installing the DevKit — https://devkit.studiowildcard.com/getting-started/installing-the-devkit | A | Epic Games Launcher; "1.2TB to 1.5TB of drive space"; SSD required; Stable and Beta editors. |
| R5 | DevKit Docs — Creating New Mods — https://devkit.studiowildcard.com/getting-started/creating-new-mods | A | "All ASA mods are now plugins." |
| R6 | DevKit Docs — Cooking & Publishing — https://devkit.studiowildcard.com/getting-started/cooking-publishing | A | Cooking is cloud-only via CurseForge; cross-platform builds get manual review. |
| R7 | DevKit Docs — Testing — https://devkit.studiowildcard.com/getting-started/testing | A | Unpublished builds via `-mods=<id>-dev`; up to 5 tester accounts. |
| R8 | DevKit Docs — Sparse Data & Instance Overrides — https://devkit.studiowildcard.com/systems-tools/sparse-data-instance-overrides | A | Per-instance overrides of sparse-data properties; "only a few properties are supported". |
| R9 | DevKit Docs — Mod Structure Integration — https://devkit.studiowildcard.com/guides/mod-structure-integration | A | Structure variants / additional structures via PGD. |
| R10 | DevKit Docs — Changelog — https://devkit.studiowildcard.com/changelog | A | "Updated Unreal Engine to 5.8" (PTB 588.2.313.831037); recook notes; HQ-texture selective download note. No dates on entries. |
| R11 | DevKit Docs — Blueprint Secure Networking — https://devkit.studiowildcard.com/systems-tools/blueprint-secure-networking | A | HTTP from Blueprint requires audited interface. |
| R12 | DevKit Docs — Lighting Exposure & Emission Debug — https://devkit.studiowildcard.com/systems-tools/lighting-atmosphere/lighting-exposure-and-emission-debug | A | Exposure tooling only; no Lumen/Nanite content. |
| R13 | CurseForge — Moderation Guidelines for ASA — https://support.curseforge.com/support/solutions/articles/9000232898-moderation-guidelines-for-ark-survival-ascended | A | Asset-use, IP, analytics opt-out, no paywalls, console 5 GB cap. Last modified 2026-01-01. |
| R14 | CurseForge — ASA Creators Getting Started — https://support.curseforge.com/support/solutions/articles/9000232897-ark-survival-ascended-creators-getting-started | A | "a streamlined Unreal Engine 5 Editor version"; cloud cooking for all platforms. |
| R15 | CurseForge — How to install ASA mods in-game — https://support.curseforge.com/support/solutions/articles/9000232983-how-to-install-ark-survival-ascended-mods-in-game | C | Mods installed via in-game browser; single-player mods require a new game. |
| R16 | Epic Games Store — ARK DevKit — https://store.epicgames.com/p/ark-survival-ascended--devkit | X | HTTP 403. System requirements and version not obtained. |

## Existing optimization projects

| ID | Source | Grade | Notes |
|---|---|---|---|
| R17 | A Simple Performance Mod (60 fps), jberr98, CurseForge #949310 — https://www.curseforge.com/ark-survival-ascended/mods/a-simple-performance-mod | B | Full cvar list read; All Rights Reserved. |
| R18 | Lily's Tweaker, DelilahEve, #939688 (arkcodes.com mirror) — https://arkcodes.com/mods/939688/ | B | Mirror of CurseForge data; CurseForge page itself not read. |
| R19 | MAV'S Zero Lag, mavslab, #1691167 — https://www.curseforge.com/projects/1691167 | B | Names effects, not cvars; All Rights Reserved. |
| R20 | FPS Boost WS, ARKWS, #1426000 — https://www.curseforge.com/projects/1426000 | B | No mechanism described; All Rights Reserved. |
| R21 | UltimateGraphicOptimizerandCompressor, Gliese_Regulus, #936868 — https://www.curseforge.com/ark-survival-ascended/mods/ultimategraphicoptimizerandcompressor | B | No settings listed; All Rights Reserved. |
| R22 | Perfect Balance – Ultimate Optimization (Engine.ini), kwantiz, Nexus ASA #18 — https://www.nexusmods.com/asksurvivalevolved/mods/18 | X / C | Nexus returned HTTP 403; content known only from search snippets. |
| R23 | Ultimate Engine Tweaks, P40L0, Nexus ASA #17 — https://www.nexusmods.com/asksurvivalevolved/mods/17 | X | HTTP 403. |
| R24 | Ultimate Engine Tweaks v2.5 (GamePressure mirror) — https://www.gamepressure.com/download/ark-survival-ascended-ultimate-engine-tweaks-anti-stutters-more-/z215750 | B | Description only; no cvars listed; no license shown. |
| R25 | ARK SGSF (Sweet Graphics Stable FPS), Greenlance94, Nexus ASA #19 — https://www.nexusmods.com/asksurvivalevolved/mods/19 | C | Known from search snippets only. |
| R26 | "RE-ARK" | — | **Not located** under any spelling searched (RE-ARK, REARK, RE ARK + reshade/mod/config). See EXISTING_MODS.md. |

## Unreal Engine 5.8 rendering

| ID | Source | Grade | Notes |
|---|---|---|---|
| R27 | Tom Looman — UE 5.8 Performance Highlights — https://tomlooman.com/unreal-engine-5-8-performance-highlights/ | B | Lumen Lite, MegaLights, VSM, PSO changes; quotes Epic notes. |
| R28 | StraySpark — Lumen vs Lumen Lite in UE 5.8 — https://www.strayspark.studio/blog/lumen-vs-lumen-lite-ue5-8-performance | B | Qualitative only; explicitly gives no ms numbers. |
| R29 | Epic — Nanite Virtualized Geometry (5.9 doc version) — https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine | A | Requires DX12 + SM6; feature limitations. |
| R30 | Epic — Texture Streaming Configuration (5.9 doc version) — https://dev.epicgames.com/documentation/en-us/unreal-engine/texture-streaming-configuration-in-unreal-engine | A | r.Streaming.* cvar semantics. |
| R31 | Epic — UE 5.8 Release Notes — https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-8-release-notes | X | URL now serves 5.9 stub; 5.8 notes not obtained. |
| R32 | Guru3D / WCCFTech / OC3D news on Lumen Lite (search results) | C | "about twice as fast as Lumen High Quality"; tied to Medium GI. |

## NVIDIA

| ID | Source | Grade | Notes |
|---|---|---|---|
| R33 | NVIDIA DLSS technology page / DLSS 4.5 campaign — https://www.nvidia.com/en-us/geforce/technologies/dlss/ , https://www.nvidia.com/en-us/geforce/campaigns/rtx-50-series-dlss-4-5/ | C | Feature-by-generation table (checkmarks not captured in snippet text). |
| R34 | NVIDIA — "DLSS 4 with Multi Frame Generation … Available Now" — https://www.nvidia.com/en-us/geforce/news/dlss-4-multi-frame-generation-out-now/ | C | Search summary associated ARK: Lost Colony with DLSS 4 MFG; not verified on page. |
| R35 | Tom's Hardware — 580 driver branch last for Maxwell/Pascal/Volta — https://www.tomshardware.com/pc-components/gpu-drivers/nvidia-to-axe-maxwell-pascal-and-volta-gpus-with-end-of-driver-support-580-series-drivers-will-be-the-last-to-support-gtx-900-and-1000-cards | C | NVIDIA quote: "The release 580 series will be the last to support GPUs based on the Maxwell, Pascal, and Volta architectures." |

## Game requirements, community, and context

| ID | Source | Grade | Notes |
|---|---|---|---|
| R36 | SystemRequirementsLab — ASA — https://www.systemrequirementslab.com/requirements/ark-survival-ascended/22953 | C | Min GPU GTX 1080 / RX 5600 XT; VRAM figure inconsistent between sites. Verify on Steam store. |
| R37 | Sportskeeda — "ASA is getting an official low-spec mode" (2025) — https://www.sportskeeda.com/mmo/ark-survival-ascended-low-spec-mode-performance | C | Announced plan; shipping not confirmed. |
| R38 | Steam discussion — ASA low-quality graphics thread — https://steamcommunity.com/app/2399830/discussions/0/596278967606981991/ | C | Community launch option `-ark.vertexcountscale=0` (corroborates the vertex-count system, see L2). |
| R39 | gameserverhosting.co.uk — ASA mods explained — https://gameserverhosting.co.uk/ark/ark-survival-ascended-mods-explained/ | C | Client downloads and activates the mods the server advertises. |
| R40 | Studio Wildcard on X — UE 5.8 date post — https://x.com/survivetheark/status/2118130725501153695 | C | "Unreal Engine 5.8 upgrade … scheduled to launch on Friday, Nov. 6". |

## Tooling (research-only; see research/TOOLING.md)

| ID | Source | Grade | Notes |
|---|---|---|---|
| R41 | trumank/uesave-rs — https://github.com/trumank/uesave-rs | A (repo read) | GVAS `.sav` read/write library + CLI; LICENSE file present. Published crate `uesave_cli` 0.7.1 tested locally. |
| R42 | oMaN-Rod/uesave-rs (fork) — https://github.com/oMaN-Rod/uesave-rs | A (repo read) | Branches `palworld`, `pluggable-game-support`: per-game codec registry; optional `oodle` feature via `ooz-rs`. No LICENSE detected by GitHub. |
| R43 | zao/pyooz — https://github.com/zao/pyooz | A (repo read) | Python bindings to ooz decompressor. No LICENSE file found. Last push 2023-01. |
| R44 | powzix/ooz — https://github.com/powzix/ooz | A (repo read) | Open-source Kraken/Mermaid/Selkie/Leviathan decompressor; README warns "not fuzz safe". No LICENSE file found. |
| R45 | palworld-save-pal/ooz-rs — https://github.com/palworld-save-pal/ooz-rs | A (repo read) | Rust bindings to ooz (used by R42). No license detected. |
| R46 | trumank/repak — https://github.com/trumank/repak | A (repo read) | `.pak` library/CLI (MIT). Oodle via `oodle_loader`, which downloads Epic's `oo2core_9_win64.dll` from a third-party GitHub mirror. |
| R47 | trumank/retoc — https://github.com/trumank/retoc | A (repo read) | IoStore (`.utoc/.ucas`) pack/unpack; uses the same `oodle_loader`. |
| R48 | FabianFG/CUE4Parse — https://github.com/FabianFG/CUE4Parse | A (repo read) | Apache-2.0. Contains explicit `GAME_ARKSurvivalAscended` handling (custom pak-info size, +8 bytes). |
| R49 | 4sval/FModel — https://github.com/4sval/FModel | A (repo read) | GPL-3.0 GUI over CUE4Parse. |
| R50 | ASA world-save parsers: Kakoen/ark-sa-save-tools, K07H/ASA-Save-Inspector, flintthatchwood/AsaSavegameToolkit (MIT) | B (metadata only) | Parse SQLite `.ark` world saves. Code not reviewed. |

## Local observations (reference machine)

| ID | What | Where documented |
|---|---|---|
| L1 | Installed ASA build: Steam buildid 26821536; `ArkAscended.exe` engine string `5.8.3-841608+++ARK1+Rel-1.97`; IoStore paks; earlier crash context (Aug 2026) shows `5.5.4-825875+++ARK1+Rel-1.91` | research/LOCAL_INSTALL_INSPECTION.md |
| L2 | Console-variable inventory of the shipping binary (131 of 133 FO candidates registered; ASA-specific `ark.*` cvars) | research/data/CVAR_CHECK_build26821536.md, research/data/ARK_CVARS.md |
| L3 | Installed mod layout and manifests (LilysTweaker, PerformanceMod) | research/LOCAL_INSTALL_INSPECTION.md |
| L4 | GVAS SaveGame files written by mods; uesave round-trip test | research/TOOLING.md |
| L5 | Reference hardware: RTX 3050 Laptop GPU 4 GB, i5-12450H, 32 GB RAM, Arch Linux + Proton, hybrid Intel/NVIDIA graphics | benchmarks/BASELINE.md |
