# Architecture

## 1. Shape of the system

FO is a **single client-side Blueprint mod** (a UE plugin cooked by CurseForge) that applies **tiered, evidence-backed runtime console-variable profiles**,
plus a UI and client-local persistence. Engine-level, asset-level, and external-configuration work is out of the shipped product (categories 3–5).

```
                 ┌──────────────────────────── ASA client session ───────────────────────────┐
 player ──UI──►  │  W_FO_Settings (UMG)                                                       │
                 │       │ tier choice                                                        │
                 │       ▼                                                                    │
                 │  FO_SaveGame (GVAS, client-local) ◄──── load/save ────┐                     │
                 │       │                                               │                     │
                 │       ▼                                               │                     │
                 │  FO_Singleton ── snapshot ──► GetConsoleVariable*  ───┤                     │
                 │       │                                               │                     │
                 │       ├── apply ──► ExecuteConsoleCommand("cvar v")   │  session-only cvars │
                 │       ├── readback/verify ──► status log, diagnostics │                     │
                 │       └── revert ──► restore snapshot                 │                     │
                 │                                                                            │
                 │  FO_ProfileTable = MemoryTier[m] ⊕ PerformanceTier[p]  (DataTable)         │
                 └────────────────────────────────────────────────────────────────────────────┘
   Offline (this repo): research → specs → experiments → benchmark records → profile values
                         └ tools/verify_cvars.sh gates every cvar against the current ArkAscended.exe
```

## 2. Logical modules → implementation

| Module | Responsibility | Implementation form | Spec |
|---|---|---|---|
| **FO-Core** | Mod registration, lifecycle, apply/verify/revert, persistence, conflict detection, diagnostics | Blueprints (PGD, singleton, SaveGame), UMG | specifications/FO_CORE.md |
| **FO-Textures** | Texture residency budget per memory tier | DataTable rows (memory axis) | specifications/FO_TEXTURES.md |
| **FO-Environment** | Foliage, grass, Nanite and voxel density, LOD, vertex budget | DataTable rows (performance axis) | specifications/FO_ENVIRONMENT.md |
| **FO-Visuals** | Lumen/Lumen Lite tuning, VSM, clouds and fog, post; GI recommendations | DataTable rows (both axes) + UI text | specifications/FO_VISUALS.md |
| **FO-Profiles** | Two-axis tier model, selection UX, compatibility records | DataTable composition + UI | specifications/FO_PROFILES.md |

These are logical modules inside one installable mod (brief §7).

## 3. Key design choices
1. **Two orthogonal axes.** Each cvar belongs to exactly one axis, so there are no conflicts inside FO (FO_PROFILES §1).
2. **Data, not logic.** Profiles are table rows with provenance (`ExperimentRef`, build validated). The Blueprint logic is generic and small.
3. **Verify after set.** UE silently ignores cheat-flagged or read-only cvars in Shipping. FO reads every value back and reports it.
4. **Consent-first.** When an admin installs FO on a server, nothing changes for a player until that player opts in. This makes FO safe to add to a server's mod list.
5. **No `sg.*` override by default** (D-005), with recommendations instead.
6. **Server-neutral.** No replication, no gameplay state, no server cost (C-11).

## 4. What is deliberately *not* in the architecture
- Asset variants or texture packs (category 4, D-009).
- Engine.ini writers, installers, or companion apps (D-001).
- Hardware detection claims beyond a demonstrated API (D-003).
- Telemetry (D-004).

## 5. Build and release flow
DevKit (Windows) → `UGC → Share Mod` → CurseForge cloud cook → PC-only publish [R6]. Before every release: `tools/verify_cvars.sh` on the current build,
E-03 mutability spot-check, a revert test, and the benchmark records referenced by changed rows.
