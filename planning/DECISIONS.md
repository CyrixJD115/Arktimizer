# Decision Log

Format: ID · date · status (proposed / accepted / superseded / rejected) · decision · rationale.
"Owner" means the project owner (repository owner). Decisions marked *proposed* need the owner's confirmation.

### D-001 · 2026-12-05 · accepted, amended by D-014
**FO remains a conventional ASA DevKit mod.** No injector, DLL, or modified executable. *(Amended 2026-12-05 by D-014: an out-of-process companion tool is now allowed.)* Category 3 items (Engine.ini, driver settings,
official HQ-texture option) appear only as **optional user documentation**, never automated by FO.
*Rationale:* project brief §3 ("Do not silently change the project's intended format").

### D-002 · 2026-12-05 · accepted
**Runtime-only, reversible changes.** FO sets session cvars via Blueprint and never writes user configuration files.
*Rationale:* dev rule 5; runtime cvars are discarded on relaunch [R17], so uninstalling FO leaves no trace.

### D-003 · 2026-12-05 · accepted
**Tier selection is manual** until E-01 demonstrates a supported VRAM query (`GetGPUMemoryGB`). Even then, detection only *suggests* a tier.
*Rationale:* brief §6 ("Do not claim automatic hardware detection unless a supported mechanism is demonstrated").

### D-004 · 2026-12-05 · accepted
**No telemetry, analytics, or network calls.** *Rationale:* privacy; avoids the CurseForge analytics opt-out obligation [R13]; avoids Blueprint Secure Networking complexity [R11].

### D-005 · 2026-12-05 · accepted
**FO does not override the player's `sg.*` scalability choices by default.** It recommends (with measured costs) and applies only with explicit opt-in.
*Rationale:* respects player choice; mirrors A Simple Performance Mod's PC policy [R17]; avoids fighting the settings menu.

### D-006 · 2026-12-05 · **proposed (owner decision needed)**
**Research-only inspection of ASA pak metadata** with CUE4Parse/FModel (ASA-aware, Apache-2.0/GPL-3.0), and optionally ooz-based Oodle decompression
(pyooz / ooz-rs, suggested by the owner), to read ASA's scalability and device-profile ini files and build a texture metadata inventory.
Conditions: (1) the ASA EULA permits it (T-005); (2) read-only, against a copy; (3) metadata only, nothing extracted is committed or redistributed;
(4) no proprietary Oodle DLL downloaded from unofficial mirrors; (5) unlicensed repos (ooz, pyooz, ooz-rs) are run but never vendored. Record commit hashes.
*Rationale:* FO-Profiles and FO-Textures otherwise rest on stock-UE assumptions about ASA's scalability and texture groups (TOOLING.md §4).
*Fallback if rejected:* in-game readback only (E-02, E-08).

### D-007 · 2026-12-05 · **superseded by D-016 (GPL-3.0)**
**License: MIT** for this repository's documentation, scripts, and FO's own Blueprint sources. It does not cover any Studio Wildcard content, and
CurseForge distribution of the cooked mod is additionally subject to Wildcard/CurseForge terms. *Rationale:* simple and permissive for an open-source
research project. *Alternative:* MPL-2.0 or GPL-3.0 if the owner wants derivative works to stay open.

### D-008 · 2026-12-05 · accepted
**Measurement platform:** early measurements on the reference laptop under Arch Linux + Proton (the owner's real platform, with MangoHud/nvidia-smi).
Results are labeled `proton`. Release claims for Windows require Windows measurements (T-015).

### D-009 · 2026-12-05 · accepted (supersedes the brief's asset-centric module scope)
**FO-Textures and FO-Environment become runtime-budget modules**, because vanilla asset replacement is category 4 (R-01). The FO-01 milestone is re-scoped
from "texture optimization prototype" (assets) to "texture residency/budget prototype" (runtime). FO-02 "asset replacement feasibility" stays as a formal,
hands-on confirmation gate. Expected outcome: negative, but it must be tested in the DevKit rather than assumed.

### D-010 · 2026-12-05 · accepted
**Repository root = the workspace folder** (not a nested `FidelityOptimizer/` subfolder). `prompt.txt` stays at the root as the master specification.
Added folders beyond the suggested layout: `tools/` (verification tooling) and `research/data/` (generated evidence).

### D-011 · 2026-12-05 · accepted
**Cvar admission rule:** a cvar may appear in a shipped profile only if it (1) passes `verify_cvars.sh` on the target build, (2) passes E-03 mutability on
that build, and (3) has a benchmark record showing benefit ≥ the minimum detectable effect from E-19 with acceptable visual delta.

### D-012 · 2026-12-05 · **proposed (owner raised it; conditions below)**
**Static reverse-engineering of ASA's binary with REA** (the reverse-engineering MCP tools available in this environment), to read cvar registration
sites: **default values and flags** (`ECVF_Cheat`, `ECVF_ReadOnly`, scalability-group membership) and the behavior of ASA-specific `ark.*` cvars
(vertex-count scaling, GPU memory rating, `GetGPUMemoryGB`). This answers much of E-03, E-01 and E-07 without the DevKit.
Conditions: (1) **static analysis of a copy** of `ArkAscended.exe` only. **Never attach to, inject into, or debug the running game** (BattlEye; ban risk;
also outside FO's format). (2) The output is facts (names, defaults, flags, short descriptions), never decompiled code committed to the repo.
(3) Subject to the same EULA check as D-006 (T-005). (4) Findings are labeled "static evidence" and still confirmed in-game before being relied on.

### D-013 · 2026-12-05 · accepted (owner, 2026-12-05)
**Two delivery tracks, sharing one evidence base.** (a) *FO Engine.ini profile*: a documented, user-applied config built only from settings that won
FO benchmarks (category 3; works on any server; covers startup-only settings). (b) *FO mod*: the conventional DevKit mod (D-001), built once
the values are proven and DevKit access exists. Track (a) comes first because it needs no DevKit. This does not change D-001: the mod stays the
primary product, and the ini track is the documented category-3 guidance, upgraded to a maintained, tested artifact.

### D-014 · 2026-12-05 · accepted (owner decision)
**FO gets a companion tool, `fo`, written in Rust** (`tools/fo/`). It runs only outside the game process: hardware detection and tier suggestion,
benchmark setup/logging/analysis, cvar-name verification, and **applying/reverting FO profiles in the user's Engine.ini `[SystemSettings]`**.
This amends D-001 (companion app now allowed) and D-002 for the Engine.ini track only (FO may write that one section, on explicit command).
Safety rules, all enforced in code: refuses while the game runs; backs up Engine.ini before every write (state dir, never the repo; the first-ever
copy is kept forever); touches only the keys the profile names and restores each previous value exactly on revert; leaves alone values the user
changed after FO set them; verifies cvar names against the installed `ArkAscended.exe` before applying; never writes `sg.*` menu settings (D-005);
never reads or prints anything from `GameUserSettings.ini` outside an allowlist of graphics keys, and never reads `PrimalConsole.ini`.
**Still excluded:** DLL injection, hooking, or any code inside the game process (BattlEye, EULA). Profiles stay `provisional` until every value has a
benchmark record (D-011). *Rationale:* owner direction ("I want my codes to be in Rust"); the Engine.ini track (D-013) needs no DevKit and works on any server.

### D-015 · 2026-12-05 · accepted (owner direction: "rust-first GUI tool … going beyond what the in-game is able to do")
**The companion tool becomes a GUI-first desktop app, `fidelity-optimizer` (`app/`, Rust + iced 0.14), and supersedes `tools/fo`.**
It extends D-014 in two ways:
(1) **It may write `GameUserSettings.ini`**, but only graphics keys on the catalog allowlist (`app/core/data/gus.toml`: the eleven `sg.*`
scalability groups, the ShooterGame graphics booleans and sliders, and the upscaler keys in `[Startup]`). Every other line in that file
(server history, passwords, keybindings) stays byte-for-byte as it was. `Plan::check` enforces this in code: it rejects non-allowlisted
GameUserSettings keys, `sg.*` keys aimed at Engine.ini, and malformed names. This supersedes D-014's "never writes `sg.*`" for the app only,
because the presets have to set menu levels to reach every level from bare bones to beyond-the-menu.
(2) **Nothing is written without an explicit review.** The GUI keeps a draft; "Review & apply" shows every key with its current and new values,
and only then writes. Presets, the editor, the console-variable explorer and Auto-Tune all go through this one transaction. It reverts the
previously applied plan in memory, applies the new one, backs up each file (0600, kept outside the repo, with a `.original.bak` never pruned),
writes atomically, and records history. An empty plan is a full revert, and a revert restores the files byte-for-byte (tested on a synthetic
install).
Unchanged from D-014: it refuses to write while ARK runs; it never edits Steam's files (launch options are built for the player to paste);
it never reads `PrimalConsole.ini` or console history; there is no injection or in-process code (BattlEye). Benchmarks run through MangoHud only.
The console-variable explorer lists names scanned at runtime from the player's own `ArkAscended.exe`; FO does not redistribute that list.
Profiles and presets stay `provisional` until benchmark records back them (D-011).

### D-016 · 2026-12-05 · accepted
**Name and license.** The project is renamed **Arktimizer** (repository https://github.com/CyrixJD115/Arktimizer; binary `arktimizer`,
crates `arktimizer` and `arktimizer-core`, state folder `~/.local/state/arktimizer`, migrated once from `fidelity-optimizer` with links
left behind for launch options already pasted into Steam). The owner created the repository under **GPL-3.0**, which replaces the
proposed MIT license (D-007). The README and the app say it is an unofficial fan project, not affiliated with Studio Wildcard, and
use no official logos or art.

### D-017 · 2026-12-08 · accepted (owner: "built on GitHub, published on GitHub, then released on Nexus Mods"; Windows experimental, Linux first)
**Releases are built and published by CI from a version tag.** `tools/release.py prepare X.Y.Z` bumps `app/Cargo.toml`, `Cargo.lock`
and turns the Unreleased CHANGELOG sections into `## [X.Y.Z]`; pushing tag `vX.Y.Z` runs `.github/workflows/release.yml`: tests, a Linux
AppImage built on the oldest supported Ubuntu (the binary links only glibc), a portable Windows exe, a GitHub release with the
CHANGELOG notes, then new versions of the two existing Nexus Mods files through the Nexus upload API (previous versions archived).
**Linux is the supported build** (Nexus main file, sets the mod's version). **Windows is experimental** (Nexus optional file, "EXPERIMENTAL"
in every name and description) until someone tests it against ARK on real Windows. Pre-releases (`X.Y.Z-beta.N`) skip Nexus.
Details: docs/RELEASING.md.

### D-018 · 2026-12-08 · accepted (owner chose in-app Share + GitHub issue forms over a hosted upload endpoint)
**Players share benchmarks, presets and problems through GitHub issues, started from the app; Arktimizer itself sends nothing.**
"Share this run" (Benchmark), "Share" (Presets), "Report a problem" (sidebar) and `arktimizer share bench|preset|bug` write a folder
(`<state>/share/<time>-<kind>/`: `report.md`, the files to attach, the link) and open a pre-filled issue form (`.github/ISSUE_TEMPLATE/`);
the player reads it, attaches the files and submits. No server to run or pay for, no keys in the app, no spam endpoint, and the player
sees every byte before it is public. The report holds the version, OS, hardware, game build and, for benchmarks, the results and the
graphics settings measured; the home folder is replaced with `~` in everything written (a capture's details include the lsfg-vk DLL
path). Rejected: a hosted endpoint (cost, abuse handling, and data leaving the machine without the player seeing it).
