# UE 5.8 Engine Systems in the Context of ASA

Scope: the systems FO can influence, **as they exist in ASA's shipping build** (UE 5.8.3, `ARK1+Rel-1.97`, L1).
Generic UE knowledge is labeled as such. ASA-specific behavior is unverified until benchmarked (dev rule 2).

## 1. How FO can touch the engine at all

| Lever | Who controls it | Persistence | FO access |
|---|---|---|---|
| **Scalability groups** (`sg.*`, 12 groups found in binary) | Player (settings menu) → `GameUserSettings.ini` | Saved | Read: yes (likely). Write: possible but **FO policy is not to override** the player's `sg.*` on PC (P4) |
| **Individual cvars** set at runtime (`ExecuteConsoleCommand`) | Any Blueprint, console | **Session only.** Reverted on relaunch [R17] | Category 1 mechanism; per-cvar effect is category 2 |
| **Engine.ini `[SystemSettings]`** and other ini sections | User files | Saved | Category 3 (external configuration). FO never writes user files (dev rule 5) |
| **Device profiles** (`dp.Override` exists) | Engine config (packed) | Session | Category 2 (E-08). Profile names and contents unknown (packed ini, see TOOLING.md) |
| **ASA vertex-count scaling** (`ark.VertexCountScaling`, `ark.DesiredVertexCount`, `ark.VC_*`) | Game code | Session (cvars) | Category 2 (E-07) |
| **Upscalers / frame generation** (DLSS, FSR, TSR) | Player menu | Saved | Read-only for FO; recommendations only |
| **Cooked assets** (textures, meshes, materials, foliage types) | Studio Wildcard | Pak | **Category 4**: no override path |

### Cvar priority (generic UE behavior, to be confirmed in ASA)
UE resolves cvar values by "set-by" priority. Roughly from low to high: Constructor < Scalability < GameSetting < ProjectSetting <
SystemSettingsIni < DeviceProfile < GameOverride < ConsoleVariablesIni < Commandline < Code < Console. A value set from the console (which
`ExecuteConsoleCommand` uses) normally outranks ini and scalability values. Two consequences:
1. A runtime mod overrides Engine.ini tweaks for the same cvar (a conflict source; see EXISTING_MODS §3).
2. When the player later changes an `sg.*` group in the menu, the scalability system may **not** restore a cvar that FO set with higher priority.
   FO must re-apply or re-validate after settings changes (FO-Core requirement C-05, experiment E-06).

### Shipping-build caveats (generic UE)
- Cvars flagged `ECVF_Cheat` are not settable in Shipping builds. Cvars flagged `ECVF_ReadOnly` cannot change after startup.
  The name being present in the binary proves neither way (verify_cvars.sh header).
- Many `stat` commands are compiled out of Shipping builds, so profiling must rely on external tools (BENCHMARKING.md).

## 2. Texture streaming (summary; detail in TEXTURE_OPTIMIZATION.md)
Epic [R30]: `r.Streaming.PoolSize` sets the texture pool in MB (0 = unlimited). `r.Streaming.LimitPoolSizeToVRAM` caps it to available GPU memory.
`r.Streaming.MipBias` and `r.Streaming.UsePerTextureBias` drop mips under budget pressure. `r.Streaming.MaxEffectiveScreenSize` caps the screen size used for
mip selection. `r.Streaming.HiddenPrimitiveScale` scales wanted resolution for occluded components. The pool holds "UI textures, NeverStream textures, cubemaps
and streaming textures". All of these are registered in ASA (L2). **VRAM is not just textures:** Nanite streaming pool, VSM physical pages, Lumen
surface cache, render targets, and the swapchain/upscaler buffers all compete for the same 4 GB.

## 3. Lumen (detail in LIGHTING_OPTIMIZATION.md)
- UE 5.8 adds **Lumen Lite**: "a new medium-quality setting for Global Illumination using Irradiance Fields with Probe Occlusion supported by Lumen",
  enabled at GI/Reflection quality Medium (`sg.GlobalIlluminationQuality 1`, `sg.ReflectionQuality 1`) and labeled **Beta** by Epic [R27]. Claimed
  "twice as fast as Lumen high quality" (Epic's claim, quoted in [R27, R32]; not verified for ASA).
- ASA v97 notes: "Lumen Lite is currently enabled with select PC graphics settings, with broader support planned soon." [R1]
- ASA's binary contains the `r.Lumen.IrradianceFieldGather.*` family (≈25 cvars). That confirms the Lumen Lite code path ships in ASA (L2).
- The reference user runs `sg.GlobalIlluminationQuality 0`. Whether level 1 (Lumen Lite) is affordable on 4 GB is **the single most promising
  fidelity-restoring experiment** (E-11).

## 4. Nanite (detail in NANITE_RESEARCH.md)
Requires DX12 + SM6 [R29]. UE 5.8 ASA ships Nanite Voxels (`r.Nanite.Voxels.*`, `ark.Nanite.VoxelizePreserveArea.*`) and Nanite foliage-related
cvars (`r.Nanite.Foliage`). Runtime levers: `r.Nanite.MaxPixelsPerEdge` (triangle density), `r.Nanite.ViewMeshLODBias.Offset`,
`r.Nanite.Streaming.StreamingPoolSize` (likely startup-only; E-03), `r.Nanite.Voxels.MaxPixelsPerEdge`.

## 5. Shadows
Virtual Shadow Maps (`r.Shadow.Virtual.Enable` registered). Levers: `r.Shadow.Virtual.ResolutionLodBiasDirectional/Local`, `r.Shadow.Virtual.MaxPhysicalPages`
(VRAM), SMRT ray and sample counts, cache settings, `r.Shadow.Virtual.DeferredInvalidationBudget` (5.8 [R27]). Also `bDistanceFieldShadowing` in ASA settings.

## 6. Foliage, grass and view distance
`foliage.MaxTrianglesToRender`, `foliage.LODDistanceScale`, `foliage.DensityScale`, `grass.DensityScale`, `grass.CullDistanceScale`, `r.grass.DensityQualityLevel`,
`r.ViewDistanceScale`, `r.StaticMeshLODDistanceScale`, `r.SkeletalMeshLODBias`. **ASA already modulates `r.ViewDistanceScale` and `foliage.LODDistanceScale`
dynamically** through its vertex-count scaling system (`ark.VC_ViewDistanceModulation`, `ark.VC_LODDistanceModulation`; L2). FO must not set these two
cvars blindly. It should work *through* `ark.DesiredVertexCount` instead, or it will fight the game's own controller (E-07).

## 7. Atmosphere: clouds, fog, sky, water
`r.VolumetricCloud` (+ `.ViewRaySampleMaxCount`), `r.VolumetricFog` (+ `.GridPixelSize`, `.GridSizeZ`), `r.SkyAtmosphere.SampleCountMax`,
`r.Lumen.HeightFogOnGI`, `r.Water.SingleLayer.Reflection`. All registered. Historical ASA settings name `TrueSkyQuality`, but whether trueSKY is still
used in the 5.8 build is unverified. Volumetric clouds are a cvar-controllable UE system.

## 8. Upscaling, frame generation and latency (player-controlled)
Packaged plugins: NVIDIA DLSS + Streamline, AMD FSR, FSR3 marketplace plugin (L1). Cvars `r.NGX.DLSS.Enable`, `r.Streamline.DLSSG.Enable`,
`r.FidelityFX.FSR.Enabled`, `r.TSR.*` are registered. ASA user settings expose `SuperResolutionSystem`, `FrameGenerationMethod`, `FrameGenerationMultiplier`,
`GetReflexSupported`, and others. UE 5.8 adds Dynamic Resolution support on PC for DX12/Vulkan [R27]. **FO does not change upscaler selection.** It documents
per-generation availability (NVIDIA_COMPATIBILITY.md) and benchmarks *with* the player's upscaler choice recorded.

## 9. Shader compilation / PSO stutter
`r.PSOPrecaching` and `r.ShaderPipelineCache.Enabled` are registered. 5.8 allows "Shader PSO precache to fail gracefully" [R27]. First-run stutter on
Proton is also affected by vkd3d-proton's pipeline cache (`vkd3d-proton.cache` present in the install, L1). **Benchmarks must state shader-cache state**
(cold vs warm) or results will not be comparable (BENCHMARKING.md).
