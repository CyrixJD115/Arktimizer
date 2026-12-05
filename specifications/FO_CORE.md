# FO-Core Specification (v0.1, draft for FO-01)

FO-Core holds the shared foundations. All other modules are data that FO-Core applies. Requirement IDs (C-xx) are referenced by tests and tasks.

## 1. Mod structure (DevKit plugin)
```
FidelityOptimizer/                       (UGC plugin created from the DevKit mod template)
  PrimalGameData_BP_FidelityOptimizer    (name MUST contain "PrimalGameData", inherit PrimalGameData_ARKNX_BP [R3])
  ModDataAsset_FidelityOptimizer
  Core/
    FO_Singleton            Blueprint actor or buff: lifecycle, apply/revert, logging
    FO_SaveGame             SaveGame subclass: chosen tiers, schema version, opt-outs
    FO_CvarSpec             Struct: Name, Value, Module, Tier mask, Category, ExperimentRef, Notes
    FO_ProfileTable         DataTable of FO_CvarSpec rows (generated from specifications/, see §6)
  UI/
    W_FO_Settings           UMG: tier pickers, status, "revert", "apply", diagnostics
```
Exact class names are provisional until confirmed in the DevKit (T-006).

## 2. Requirements

| ID | Requirement | Category | Verified by |
|---|---|---|---|
| C-01 | FO applies cvars **only on the local client** and only for the current session. It never writes `Engine.ini`, `GameUserSettings.ini`, or any user file (dev rule 5). | 1 | Code review; file-hash check before/after a session |
| C-02 | Before applying, FO records each target cvar's current value (`GetConsoleVariable*Value`). It can restore them exactly ("Revert"). | 2 (E-04) | Automated readback test |
| C-03 | After applying, FO reads each value back and logs `requested`, `effective`, and `status` (applied / ignored / unknown). Ignored cvars (cheat/read-only) are reported, not hidden. | 2 | E-03 |
| C-04 | FO does **nothing** until the player has chosen tiers at least once (consent-first). This holds even when a server admin installed the mod for everyone. | 1 | UI test |
| C-05 | FO re-validates its cvars after events that can reset them: map travel, settings-menu apply, respawn (to be enumerated in E-05/E-06). | 2 | E-06 |
| C-06 | FO does not set `sg.*` groups unless the player explicitly opts in (P4 / D-005). | 1 | Code review |
| C-07 | FO detects a pre-existing non-default value on a cvar it manages (from Engine.ini or another mod). It shows the conflict and lets the player keep the existing value. | 2 | Test with a known Engine.ini override |
| C-08 | Every cvar in the profile table must pass `tools/verify_cvars.sh` against the target game build. CI-style check before every release. | 1 | Script output committed in `research/data/` |
| C-09 | Each profile row carries `ExperimentRef` → the benchmark record that justifies it. Rows without evidence are **Experimental** and hidden behind an "experimental" toggle (dev rule 12). | 1 | Table lint |
| C-10 | No network calls, no telemetry, no analytics (D-004). | 1 | Code review |
| C-11 | Must not affect gameplay or server state. Client-visual only. No replication of FO state. | 1 | Code review; dedicated-server test |
| C-12 | A diagnostics panel shows the game build, engine string, FO version, chosen tiers, VRAM (if E-01 succeeds), and per-cvar status. It can export a text report for bug reports and benchmark records. | 2 | UI test |
| C-13 | Save schema is versioned. Unknown or newer versions are ignored safely. The file is inspectable with uesave (TOOLING §2). | 1 | uesave round-trip test |

## 3. Lifecycle (target behavior, confirm in E-05)
1. Session start → load `FO_SaveGame`. If missing, show a non-blocking prompt ("Fidelity Optimizer installed: choose profile").
2. On world ready → snapshot baseline values → apply the profile → read back → log.
3. On settings change / map travel → re-validate (C-05).
4. On "Revert" or "Disable FO" → restore the snapshot.
5. On quit → nothing persists except the SaveGame (runtime cvars are discarded by the engine).

## 4. Interaction with other mods and configs
- Coexists with Lily's Tweaker and similar runners. Users are warned that both may set the same cvar (C-07).
- Engine.ini tweaks: FO reports them as conflicts and never edits them.

## 5. Failure behavior
- If a cvar is missing in a future build (renamed/removed), FO skips it and reports it. One missing cvar does not abort the profile.
- If the engine version string changes from the one the profile was validated on, FO shows "profile validated on build X; current build Y — results may differ".

## 6. Source of truth for profile data
The human-readable source of every row lives in `specifications/FO_PROFILES.md` (tables). It is transcribed into the DevKit DataTable. A future tool
(T-016) may generate a CSV for DataTable import, which avoids manual transcription errors.
