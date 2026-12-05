# ASA DevKit: Capabilities and Restrictions (FO-00 research)

**Status:** desk research plus local inspection. **The DevKit itself has not been installed or opened** (see devkit/DEVELOPMENT_SETUP.md).
Every statement is tagged with its evidence. Anything marked *unverified* must be confirmed inside the DevKit during FO-01.

## 1. What the DevKit is

| Fact | Evidence |
|---|---|
| A customised Unreal Editor ("a streamlined Unreal Engine 5 Editor version") distributed through the Epic Games Launcher, **Windows only** | [R2], [R14], [R4] |
| Needs **1.2–1.5 TB** of free space; SSD "more than just a recommendation" | [R4] |
| Ships as a "Stable Editor" (latest known-good) and a "Beta Editor" | [R4] |
| Engine: DevKit changelog has "Updated Unreal Engine to 5.8" (PTB 588.2.313.831037) and later builds "in parity with the live game" (95.14.339.837548). Live game exe reports 5.8.3. | [R10], L1 |
| No official CPU/GPU/RAM requirements found; Epic store page returned 403 | [R4], [R16] |

## 2. How a mod is built, cooked and shipped

| Fact | Evidence |
|---|---|
| "All ASA mods are now plugins." Created from templates in the editor's UGC menu | [R5]; L3 (installed mods are `.uplugin` + IoStore containers) |
| A mod's game-data class must contain "PrimalGameData" in its name and inherit `PrimalGameData_ARKNX_BP`. Values are inserted through a `ModDataAsset` | [R3], [R2] |
| **Cooking is cloud-only** ("no longer done on your local machine"), run by CurseForge, because console cooking needs proprietary platform SDKs | [R6] |
| Upload: `UGC -> Share Mod`. PC-only builds publish quickly; cross-platform builds get manual review for platform certification | [R6], [R14] |
| Testing: unpublished builds via `-mods=<id>-dev`, plus up to 5 tester accounts; "Don't use unpublished versions on player servers." | [R7] |
| Mods cooked for an older engine can be rejected: the binary contains `ark.Mods.RejectModsCookedForPreviousEngineVersions` ("Rejects mods whose packages were cooked by an older engine version than this build"). The DevKit changelog repeatedly asks for **recooks** after engine/shader changes | L2, [R10] |

## 3. Can a mod… ?

| Capability | Answer | Evidence / reasoning | FO category |
|---|---|---|---|
| Contain **native C++** / DLLs | **No (treat as unavailable).** No official page documents native modules for mods. Mods are content plugins cooked by a cloud service that cannot compile arbitrary native code for consoles. Installed mods contain no binaries. The project brief also forbids it. | [R5], [R6], L3 | 4 |
| Run **Blueprint** logic on the client | **Yes.** Installed mods run Blueprint buffs, singletons, widgets, and level scripts | L3, [R17], [R18] | 1 |
| Execute **console commands / set cvars** at runtime on the client | **Yes, in practice.** Two of the most-downloaded mods do exactly this (A Simple Performance Mod: 1.2M downloads; Lily's Tweaker: ~720K). Not documented officially. Per-cvar effect, cheat flags, and server acceptance must be tested | [R17], [R18], L3 | 1 (mechanism) / 2 (per cvar) |
| **Read** cvar values | **Likely.** Kismet `GetConsoleVariable{Int,Float,Bool,String}Value` names are in the binary | L2 | 2 (E-04) |
| Read **GPU VRAM** | **Possibly.** `GetGPUMemoryGB` is a UFunction name among ASA's user-settings functions. Whether it is `BlueprintCallable` in the DevKit is unknown | L2 | 2 (E-01) |
| Persist **client-local settings** | **Yes.** Mods write GVAS `SaveGame` slots on the client (Lily's Tweaker `SaveStateAutoRunCommands_C`) | L4 | 1 |
| Show a **settings UI** | **Yes.** UMG widgets in installed mods; Lily's opens with F5 / a radial menu | L3, [R18] | 1 |
| **Override/replace vanilla textures, meshes, materials** (by path) | **No documented mechanism.** Docs describe only targeted hooks: sparse-data instance overrides for "a few properties", structure variants, anim-montage overrides, loading-screen movie override. Mod content is cooked into the mod's own container under `/<ModName>/`. Nothing documents shadowing `/Game/...` packages | [R8], [R9], [R10], L3 | 4 |
| Override **rendering-relevant properties** of vanilla actors via Sparse Data Overrides | **Unknown.** The list of supported properties is not published ("we will add more over time") | [R8] | 2 (E-09) |
| Ship **optimized copies** of vanilla assets and use them in a *mod map* | Technically plausible for a custom map mod, but impractical (see §5) | [R3], [R13] | 5 |
| Load on a server **without** the server running it | **No.** Clients download and activate the mods the server/session advertises | [R39], [R15] (grade C) | — (structural limitation) |
| Use HTTP / external services | Only through the audited Blueprint Secure Networking interface. FO does not need this | [R11] | n/a |

## 4. Rules that apply to FO

From the CurseForge moderation guidelines [R13] and the DevKit docs [R3]:
- Must not present itself as official or endorsed by Studio Wildcard.
- Must not include third-party IP. Using ASE assets is allowed (except Aquatica; the documents conflict on ATLAS); DLC art needs ownership enforcement.
- Analytics require an opt-out. **FO collects no telemetry** (decision D-004).
- No paid features.
- Console builds are capped at 5 GB. FO is PC-only initially (Windows client, including Proton users).

## 5. Why "optimized copies of vanilla assets" is impractical (category 5)

1. **No redirect mechanism:** vanilla maps reference `/Game/...` assets. A copy inside a mod has a different path, so vanilla content keeps loading the original.
   Replacing references would mean shipping a re-authored copy of the *map* itself.
2. **Size and licensing:** the base install is ~287 GB of content. Wildcard forbids re-uploading official DLC maps [R3].
3. **Adoption:** a different map is a different game world. Server owners and players would have to migrate saves.
4. **Maintenance:** every ASA content patch would need re-porting, and every engine upgrade needs a recook (R-03).

**Closest legitimate alternative:** steer the engine's *existing* LOD, streaming, and scalability systems at runtime through cvars
(FO-Textures, FO-Environment, FO-Visuals). This reduces the work spent on vanilla assets without replacing them.

## 6. Open questions for FO-01 (to be answered inside the DevKit)

| ID | Question | Experiment |
|---|---|---|
| Q1 | Is `ShooterGameUserSettings::GetGPUMemoryGB` callable from a mod Blueprint? What does it return on 4 GB / 6 GB / 8 GB GPUs, and laptop vs desktop? | E-01 |
| Q2 | Which candidate cvars are cheat-flagged or read-only in Shipping? Does `ExecuteConsoleCommand` from a mod succeed on a dedicated server without admin? | E-03 |
| Q3 | What are ASA's real `sg.*` mappings and device profiles? | E-02, D-006 |
| Q4 | Is there any official asset-override or redirect mechanism not covered by the public docs? Ask in the official DevKit Discord/forum | T-005 |
| Q5 | What is the earliest point in a session where a mod can apply cvars (main menu, or only after world load)? | E-05 |
| Q6 | Does the DevKit run on Linux through Wine/Proton (Heroic), or is a Windows machine required? | T-001 |
