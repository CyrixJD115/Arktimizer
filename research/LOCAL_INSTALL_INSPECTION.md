# Local Install Inspection (FO-00)

**Date:** 2026-12-04. **Method:** read-only inspection of the reference machine's ASA install. Nothing was modified.
Evidence grade **L** (see REFERENCES.md). Install root used below:
`/mnt/gamingex/Steam/steamapps/common/ARK Survival Ascended` (Steam library on Linux, run through Proton).

> **Privacy note:** the user's `PrimalConsole.ini` history and `GameUserSettings.ini` contain server addresses and
> passwords. Those were deliberately **not** copied into this repository. Only graphics settings and `r.*`
> commands are recorded below.

## 1. Game build

| Item | Value | How obtained |
|---|---|---|
| Steam app id | 2399830 | `appmanifest_2399830.acf` |
| Steam build id | 26821536 | `appmanifest_2399830.acf` |
| Install size | 307,915,610,442 bytes (~287 GB of content) | manifest / `du` |
| Executable | `ShooterGame/Binaries/Win64/ArkAscended.exe` (245,095,528 bytes, dated 2026-12-03) | `ls` |
| Engine version string | `5.8.3-841608+++ARK1+Rel-1.97` | UTF-16 strings in the exe |
| Previous engine (Aug 2026 crash report) | `5.5.4-825875+++ARK1+Rel-1.91` | `Saved/Crashes/*/CrashContext.runtime-xml` |
| Container format | IoStore (`.utoc` + `.ucas`) plus legacy `.pak` index; compression method `Oodle` | `Content/Paks/`, pak footer |
| Chunks | `pakchunk0` (≈203 GB `.ucas`), `pakchunk3–10`, `optional` chunks | `ls -la Content/Paks` |
| Bundled engine plugins | `Engine/Plugins/Runtime/Nvidia/{DLSS,StreamlineCore}`, `Runtime/AMD/FSR`, `NNE/NNERuntimeORT` | `ls` |
| Anti-cheat | `Binaries/Win64/BattlEye`, `ArkAscended_BE.exe`; Proton BattlEye Runtime installed | `ls` |

**Conclusion:** the live game is ASA v97 on **Unreal Engine 5.8.3** (Studio Wildcard branch `ARK1+Rel-1.97`), matching [R1].
FO must target 5.8 behavior, not 5.2 or 5.5 behavior from older community guides.

## 2. Config files

`ShooterGame/Saved/Config/Windows/` holds `Engine.ini`, `Game.ini`, `GameUserSettings.ini`, `Input.ini`, `PrimalConsole.ini`
(and a user-made `bak/` folder). `Engine.ini` currently holds only generated `[Core.System] Paths=` entries and
networking state. It has no `[SystemSettings]` tweaks.

The `Paths=` list reveals packaged plugins that are relevant to FO: `Plugins/Marketplace/FSR3`, `Plugins/Runtime/Nvidia/DLSS`,
`Plugins/PCG`, `Plugins/Experimental/ImpostorBaker`, `Plugins/Experimental/VirtualHeightfieldMesh`, `ShooterGame/Plugins/cfcore*` (CurseForge),
and the per-mod content paths described in section 4.

### Reference user's current graphics configuration (baseline context)

From `GameUserSettings.ini` (`[ScalabilityGroups]` and `[/Script/ShooterGame.ShooterGameUserSettings]`):

| Setting | Value | Note |
|---|---|---|
| sg.ResolutionQuality / ViewDistance / AntiAliasing / GlobalIllumination / PostProcess / Texture / Effects / Foliage / Shading / Landscape | 0 | Low |
| sg.ShadowQuality / sg.ReflectionQuality | 1 | |
| ScreenPercentage | 0.5 | 50% internal resolution |
| ResolutionSizeX × Y | 1920 × 1008, FullscreenMode 2 (windowed fullscreen) | |
| SuperResolutionSystem / FSRQualityMode | 1 / 4 | Appears to select FSR; exact enum mapping unverified |
| FrameGenerationMethod / FrameGenerationMultiplier | 1 / 2 | Frame generation on (method enum unverified; DLSS FG is not available on RTX 30) |
| EnableDLSS / DLSSQualityMode | -1 / 0 | |
| bUseDFAO / bUseSSAO / bUseDistanceFieldAmbientOcclusion | False | |
| bDistanceFieldShadowing | True | |
| HighQualityMaterials / HighQualitySurfaces | True | |
| bHighQualityLODs / bExtraLevelStreamingDistance | False | |
| bUseLowQualityLevelStreaming | True | |
| TrueSkyQuality | 0.27 | legacy name; still present |

**Interpretation:** on the 4 GB reference GPU the player currently runs near-minimum settings, with 50% resolution and frame generation on.
That is the gap FO exists to close. Whether the experience can be improved without falling back to this preset is the core question for FO-01.

Console history shows the player has already tried runtime cvars: `r.VolumetricCloud 0/1`, `r.VolumetricFog 0/1`,
`r.Streaming.PoolSize 2048/2500`, `r.Streaming.MipBias -0.5`, `r.Streaming.Boost 1.5`, `r.Streaming.FullyLoadUsedTextures 1`,
`r.ReflectionEnvironment 0`. (Note: `FullyLoadUsedTextures 1` and a negative mip bias *increase* VRAM demand, which is
counter-productive on 4 GB.)

## 3. Scalability configuration is inside compressed paks

The base `pakchunk0-Windows.pak` index is **not encrypted** and lists `BaseScalability.ini`, `DefaultScalability.ini`,
`BaseDeviceProfiles.ini`, `DefaultDeviceProfiles.ini`, `DefaultEngine.ini`, `DefaultGameUserSettings.ini`, and others. A plaintext
search for `[ShadowQuality@…]` sections found nothing, and the pak footer names `Oodle` as the compression method.
**ASA's own `sg.*` → cvar mappings and device profiles (including texture LOD-group biases) therefore could not be read in FO-00.**
Paths forward are in `research/TOOLING.md` (decision D-006) and experiment E-02 (read effective values in-game).

## 4. Installed mods and the mod format

Installed mods live in `ShooterGame/Binaries/Win64/ShooterGame/Mods/83374/<projectId>_<fileId>/<ModName>/`
(83374 is CurseForge's game id for ASA). Each mod is a **UE plugin**:

```
<ModName>/<ModName>.uplugin          # "Category": "UGC", "CanContainContent": true, "SDKVersion": <n>
<ModName>/Content/Paks/Windows/<ModName>ShooterGame-Windows.{pak,utoc,ucas}
<ModName>/Manifest_UFSFiles_Win64.txt  # list of cooked assets in the container
<ModName>/Preview/{preview_image.png,preview_description.txt}
```

This matches "All ASA mods are now plugins" [R5]. The mod's *content* is cooked into its own IoStore container.
Nothing in this structure overrides base-game packages.

### Two installed optimization mods (primary evidence of the technique)

| Mod | Assets in manifest | Evidence of mechanism |
|---|---|---|
| **Lily's Tweaker** (#939688, `SDKVersion` 661598, "Auto run commands.") | `ModDataAsset_LilysTweaker`, `PrimalGameData_BP_LilysTweaker`, `BuffLilysTweaker`, `CommandProfiles`, `SaveStateAutoRunCommands`, `SingletonLilysTweaker`, `SuggestedCommands`, `WidgetConfigureAutoRunCommands`, `WidgetOfferAutoRunSetup` | Blueprint-only: a buff/singleton runs user-configured commands, a UMG widget edits them, and a `SaveGame` class persists them on the client (see TOOLING.md §2). |
| **A Simple Performance Mod** (#949310, by jberr98, `SDKVersion` 488581) | `PrimalGameData_BP_SimplePerformanceMod`, `TestMapArea_ConsoleCommands.umap` | A level containing console commands. Readable fragments of the (partly compressed) container include `r.DynamicRes.MinScreenPercentage 60`, `sg.GlobalIlluminationQuality 2`, `r.Nanite.MaxPixelsPerEdge 4`, and Lumen RadianceCache text, consistent with its public description [R17]. |

Neither mod ships textures, meshes, or materials. **Both are runtime console-command appliers.**

## 5. Console-variable inventory of the shipping binary

`tools/verify_cvars.sh` checks candidate cvar names against the UTF-16 string table of `ArkAscended.exe`.
Result for build 26821536: **131 of 133 candidates are registered.** The two that are not are negative controls taken from
UE 5.8 secondary sources: `r.Material.StripUnusedDefaultTextures` (named in [R27]; absent in ASA) and `r.Lumen.HeightFog`
(ASA has `r.Lumen.HeightFogOnGI` instead). Full table: `research/data/CVAR_CHECK_build26821536.md`.
ASA-specific cvars: `research/data/ARK_CVARS.md`.

Blueprint/reflection function names present in the binary that matter to FO (string evidence only; whether a DevKit Blueprint can call them is
experiment E-01/E-04):

- Kismet: `ExecuteConsoleCommand`, `GetConsoleVariableIntValue`, `GetConsoleVariableFloatValue`, `GetConsoleVariableBoolValue`, `GetConsoleVariableStringValue`
- Game user settings: `GetOverallScalabilityLevel`, `SetOverallScalabilityLevel`, `GetTextureQuality`, `SetTextureQuality`, `GetGlobalIlluminationQuality`, `ApplyHardwareBenchmarkResults`, `GetRecommendedResolutionScale`, `SetToDefaults`
- **ASA user settings (adjacent UFunction names):** `GetGPUMemoryGB`, `GetReflexSupported`, `GetLowLatencySupported`, `GetSupportedFSRQualityModes`, `GetSupportedSuperResolutionQualityLevels`, `GetFSRProviderName`
- Device profiles: `GetActiveDeviceProfileName`; cvars `dp.Override`, `dp.Override.Restore`, `dp.AllowScalabilityGroupsToChangeAtRuntime`
- Texture groups referenced: `TEXTUREGROUP_Character`, `…CharacterNormalMap`, `…CharacterSpecular`, `…World`, `…Vehicle*`, `…Weapon*`, `…Effects`, `…Skybox`, `…UI`, `…Lightmap`

## 6. What this inspection could not establish

- Whether any cvar is **cheat-flagged** (ignored in Shipping) or **read-only** at runtime. Needs in-game testing.
- Whether ASA honors user `Engine.ini` `[SystemSettings]` / `[/Script/Engine.RendererSettings]` on this build.
- Actual VRAM usage per scene. Needs benchmarking (FO-01).
- Anything inside the DevKit. The DevKit is not installed on this machine (Windows/Epic-only; see devkit/DEVELOPMENT_SETUP.md).
