# Lighting, Shadows, Reflections and Atmosphere Research

Philosophy: **do not default to disabling Lumen or reflections** (brief §5). Prefer cheaper *paths* and *sample counts* over turning systems off.

## 1. Global illumination: the Lumen Lite opportunity

| Option | What it is | Expected cost | Visual impact | Status |
|---|---|---|---|---|
| GI off (`sg.GlobalIlluminationQuality 0`; what the reference user runs) | No dynamic GI (UE 5.8 deprecates SSGI [R27]) | Lowest | Flat interiors and caves; loses ASA's lighting atmosphere | Current baseline |
| **Lumen Lite** (`sg.GlobalIlluminationQuality 1` + `sg.ReflectionQuality 1` in stock UE 5.8 [R27]) | Irradiance fields with probe occlusion. Reflections fall back to non-Lumen/SSR | Epic: "twice as fast as Lumen high quality" (vendor claim) | "Coarser or lower-frequency indirect lighting" [R28] | **Beta** in UE 5.8. ASA: "enabled with select PC graphics settings" [R1] |
| Lumen (High/Epic) | Screen probes + radiance cache + surface cache | High | Reference look | — |

**Hypothesis H-L1:** on 4 GB, Lumen Lite at GI=1 restores most of the indirect lighting atmosphere for a modest cost, so FO's 4 GB "Balanced" profile
can recommend GI=1 instead of GI=0. **Unverified.** ASA's actual `sg.GlobalIlluminationQuality@1` mapping is in the packed scalability ini (L1 §3).
Experiment **E-11** measures GI 0 vs 1 vs 2 on scenarios A, B (interior), C, and D.

Because FO does not override the player's `sg.*` (P4), this is delivered as a **recommendation in the FO UI**, with measured cost shown, not as a forced change.

Tunables within Lumen Lite (registered, L2; effect unmeasured): `r.Lumen.IrradianceFieldGather.ProbeResolution`, `.GridResolution`, `.NumClipmaps`,
`.NumProbesToTraceBudget`, `.InterpolateDownsampleFactor`, `.OcclusionProbeResolution`.
Within full Lumen: `r.Lumen.ScreenProbeGather.DownsampleFactor`, `.IntegrateDownsampleFactor` (5.8 removed it from High scalability [R27]),
`.RadianceCache.ProbeResolution` (community value 16 [R17][R18]; default unverified in ASA), `r.LumenScene.SurfaceCache.CardMinResolution`,
`r.Lumen.TraceMeshSDFs`, `r.Lumen.Reflections.DownsampleFactor`, `r.Lumen.Reflections.MaxRoughnessToTrace`.

**Not used by FO:** `r.DynamicGlobalIlluminationMethod 0` (forces GI off) and `r.Lumen.HardwareRayTracing` changes (RTX-only and VRAM-hungry; not a 4 GB lever).

## 2. Reflections
- `sg.ReflectionQuality` is the player's choice. FO-tunable: `r.Lumen.Reflections.MaxRoughnessToTrace` (trace only glossy surfaces), `r.Lumen.Reflections.DownsampleFactor`,
  `r.SSR.Quality`.
- Water: `r.Water.SingleLayer.Reflection 0` removes water reflections (community lever). FO prefers lower reflection resolution over removal. Scenario D measures it.

## 3. Shadows (Virtual Shadow Maps)
| Lever | Expected effect | Risk |
|---|---|---|
| `r.Shadow.Virtual.ResolutionLodBiasDirectional` (+1 / +2) | Lower sun-shadow resolution; large GPU and VRAM win | Softer, blurrier shadow edges |
| `r.Shadow.Virtual.ResolutionLodBiasLocal` | Same for local lights | — |
| `r.Shadow.Virtual.MaxPhysicalPages` | Caps VSM physical page pool (**VRAM**) | Too low → shadow corruption or flicker; must be measured |
| `r.Shadow.Virtual.SMRT.RayCountDirectional`, `.SamplesPerRayDirectional` | Fewer soft-shadow rays | Noisier penumbra |
| `r.Shadow.Virtual.Cache.MaxPageAgeSinceLastRequest`, `r.Shadow.Virtual.DeferredInvalidationBudget` | Cache behavior and invalidation spikes (5.8) | Stale shadows on moving foliage or creatures |
| `r.Shadow.Virtual.Nanite.AllowTessellation{Directional,Local}` (5.8 [R27]) | Skip tessellation in shadow passes | Minor |
| `r.ContactShadows` | Small-scale contact shadows | Minor detail loss |

Foliage shadow casting is often the dominant VSM cost in dense vegetation (scenario A). FO cannot change per-asset `CastShadow` on vanilla foliage (category 4).
Global levers are the only route.

## 4. Ambient occlusion
ASA settings expose `bUseSSAO`, `bUseDFAO`, `bUseDistanceFieldAmbientOcclusion` (L1). Lumen provides its own short-range AO when active. Turning off SSAO
or DFAO is a player choice. FO measures the cost and recommends; it does not force.

## 5. Atmosphere: clouds and fog (the community's #1 lever)
Every community mod disables volumetric clouds (`r.VolumetricCloud 0`). FO's position: clouds are a large part of ASA's look, so **reduce sample cost first**.
| Lever | Expected | Measure |
|---|---|---|
| `r.VolumetricCloud.ViewRaySampleMaxCount` (lower) | Cheaper raymarch | Scenario C (open sky) |
| `r.VolumetricFog.GridPixelSize` (8 → 16) and `r.VolumetricFog.GridSizeZ` (lower) | Cheaper volumetric fog | Scenario A (jungle) |
| `r.SkyAtmosphere.SampleCountMax` | Cheaper sky | Minor |
| `r.VolumetricCloud 0` | Last resort, offered only in the "Entry" performance tier and labeled as a visible change | — |

**PvP fairness:** removing fog or clouds can change visibility. FO's default profiles keep atmosphere *present*.

## 6. Eye adaptation, post-processing
`r.EyeAdaptationQuality`, `r.BloomQuality`, `r.LensFlareQuality`, `r.MotionBlurQuality`, `r.DepthOfFieldQuality`, `r.SceneColorFringeQuality`,
`r.Tonemapper.GrainQuantization` are registered. These are small GPU costs. The ones with art impact (bloom, eye adaptation) stay at the player's choice.
Chromatic aberration (`r.SceneColorFringeQuality`) and grain are user-preference items, not performance items. FO may offer them as optional toggles,
clearly labeled "preference, not performance".
