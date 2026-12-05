# Research Tooling: save files, Oodle, and pak inspection

FO ships as a conventional DevKit mod. **None of the tools below are shipped with, linked into, or required by the mod.**
They are optional **research and QA aids** for the developer's machine. Their use is governed by decision D-006 (planning/DECISIONS.md).

## 1. Two formats that are easy to confuse

| Format | Where in ASA | Compression | Relevant tools |
|---|---|---|---|
| **GVAS SaveGame** (`.sav`) | `ShooterGame/Saved/SaveGames/**.sav`, written by the game and by mods via `SaveGameToSlot` | None in the observed ASA files | uesave-rs [R41], fork [R42] |
| **World save** (`.ark`) | `ShooterGame/Saved/SavedArksLocal/<Map>/<Map>.ark` | File is **SQLite 3** (header `SQLite format 3`); object blobs inside | ASA world-save parsers [R50] |
| **Game content** (`.pak`, `.utoc/.ucas`) | `ShooterGame/Content/Paks/` | **Oodle** (pak footer) | CUE4Parse/FModel [R48, R49], repak/retoc [R46, R47], ooz [R44] |

## 2. GVAS saves and uesave-rs: verified useful (2026-12-04)

**Test performed (grade L):** installed the published `uesave_cli` 0.7.1 crate into the session scratchpad (not system-wide) and ran it
read-only against copies of the reference machine's save files:

| File | `uesave to-json` | `uesave test-resave` (byte-exact round-trip) |
|---|---|---|
| `LilysTweakerAutoRunCommands.sav` (mod SaveGame) | OK; save class `/LilysTweaker/Assets/SaveStateAutoRunCommands.SaveStateAutoRunCommands_C`; properties `AutoRunCommands`, `Profile1` | OK |
| `LilysTweakerSuggestedCommands.sav` | OK | OK |
| `CyberStructures_Settings.sav` (mod) | OK | OK |
| `DinoDepotModCache.sav` (mod) | OK | OK |
| `ToolSelector26.sav` (mod) | OK | OK |
| `Save_CFCoreUI.sav` (CurseForge UI) | OK | OK |
| `MenuPlayerLocalData.arkprofile.sav` (ASA native) | — | **FAILED** at offset 729 (ASA custom serialization) |

Headers report `engine_version 5.5.4 / ++ARK1+Rel-1.91`: these files were written before the UE 5.8 update, and the game still reads them.

**What this proves for FO:**
1. A Blueprint mod **can persist per-client settings locally** with a mod-defined `SaveGame` class. Lily's Tweaker does exactly this.
   That makes it feasible for FO-Profiles to remember the user's chosen tier between sessions (category 1, pending a DevKit build).
2. uesave-rs is a good **QA tool for FO's own save file**. FO-01 can use it to assert in CI-like checks that the FO settings save
   contains the expected schema and version, and to migrate or inspect it without launching the game.

**The oMaN-Rod fork [R42]** adds a pluggable per-game codec registry (branch `pluggable-game-support`) and an optional `oodle` feature
backed by `ooz-rs` [R45], used for Palworld's Oodle-compressed saves. ASA's mod saves are uncompressed, so **upstream uesave already suffices
for ASA mod saves.** The fork's game-plugin design is a good template if FO ever needs an ASA-specific codec (for example for
`.arkprofile.sav`), but that is not needed for the mod's roadmap.

## 3. Oodle: what ooz / pyooz / ooz-rs are, and what they are not

- **powzix/ooz** [R44] is an open-source reimplementation of Oodle's Kraken/Mermaid/Selkie/Leviathan *decompressors*
  (compression requires Epic's DLL). Its README warns "not fuzz safe, so please trust the input".
- **zao/pyooz** [R43] is a set of Python bindings to ooz. **palworld-save-pal/ooz-rs** [R45] is a set of Rust bindings to ooz.
- **Licensing:** none of these three repositories has a LICENSE file that GitHub detects (checked 2026-12-04). Without a license,
  no rights to reuse or redistribute are granted. FO may *run* them locally for research but must **not vendor, fork into, or
  redistribute** them. If one is ever used, the exact commit hash and the license situation must be recorded in DECISIONS.md.
- **repak/retoc** [R46, R47] obtain Oodle by downloading Epic's proprietary `oo2core_9_win64.dll` from a third-party GitHub mirror.
  FO policy: **do not download proprietary binaries from unofficial mirrors.** Prefer the ooz path, or an Oodle DLL obtained
  legitimately (for example from a UE install whose EULA the developer has accepted).

## 4. Pak inspection: CUE4Parse / FModel recognize ASA

CUE4Parse [R48] (Apache-2.0) contains explicit ASA handling: `GAME_ARKSurvivalAscended` selects a custom `FPakInfo` size
(`SizeARKSurvivalAscended = Size8a + 8 // additional 8 bytes`). FModel [R49] (GPL-3.0) is the GUI on top of it. These are the most
mature route to **read-only** inspection of ASA content. Not yet tried in FO-00, pending decision D-006.

**Why FO would want this (research value):**
1. Read ASA's **actual** `DefaultScalability.ini` / `BaseScalability.ini`. Then FO knows exactly what each `sg.*` level sets, instead of
   assuming stock UE 5.8 mappings. This feeds FO-Profiles directly.
2. Read ASA's **device profiles** and `TextureLODGroups` (per-group `LODBias`, `MaxLODSize`, `MipGenSettings`). This is the
   prerequisite for experiment E-08 (selective texture preservation via `dp.Override`).
3. Build a **texture inventory**: per-texture dimensions, pixel format (BC1/BC3/BC5/BC7…), LOD group, mip count, `NeverStream`, and
   virtual-texture flag. This tells FO-Textures which classes of asset dominate the streaming pool, without guessing.

**Constraints, all mandatory:**
- Metadata only. Extracted textures, meshes, or other content are never committed to this repository or redistributed.
- Read-only against a *copy* of the user's legally installed game. Never modify the install.
- Respect the Wildcard/ASA EULA and the CurseForge moderation rules [R13]. If the EULA forbids this kind of inspection, D-006 is rejected
  and FO falls back to in-game readback only (E-02).
- Output is summarized in `research/data/` as tables of counts, sizes, and formats.

## 5. ASA world-save parsers (benchmark reproducibility)

`.ark` world saves are SQLite. Third-party parsers exist [R50]: Kakoen/ark-sa-save-tools, K07H/ASA-Save-Inspector, and
flintthatchwood/AsaSavegameToolkit (MIT). **Use for FO:** document the *content* of each benchmark save (structure count, creature count,
map, game version), so scenarios B and E are reproducible and anyone can verify they are testing the same scene.
Code has not been reviewed. Review before running.

**Do-not-use:** GitHub searches also returned repositories titled "ARK Survival Ascended Cheats and Hacks Guide … Tools" and a templated
"{title} … Save Editor". These are typical malware-lure patterns. Do not download or run them.

## 6. Tools that *are* in this repository

| Tool | Purpose | Status |
|---|---|---|
| `tools/verify_cvars.sh` | Verifies every candidate cvar name is registered in the current `ArkAscended.exe`. Enforces "never invent console variables". | Working; output in `research/data/CVAR_CHECK_build26821536.md` |
| `tools/cvar_candidates.txt` | Master list of every cvar FO research references | 133 entries |
