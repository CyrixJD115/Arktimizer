# FO-Visuals Specification (v0.1)

Scope: GI, reflections, shadows, AO, atmosphere, post. Runtime levers plus recommendations. Material changes to vanilla assets are category 4.

| ID | Requirement | Levers | Evidence |
|---|---|---|---|
| VI-01 | **Lumen Lite recommendation:** measure GI 0/1/2 on the reference device. If GI 1 fits the tier budget, the FO UI recommends it with the measured cost. FO does not force it (D-005). | `sg.GlobalIlluminationQuality`, `sg.ReflectionQuality` (player-owned) | E-11 |
| VI-02 | Lumen Lite / Lumen internal tuning per performance tier (only if VI-01 shows headroom is needed). | `r.Lumen.IrradianceFieldGather.*`, `r.Lumen.ScreenProbeGather.*`, `r.Lumen.Reflections.*` | E-11 |
| VI-03 | VSM cost and VRAM control: resolution LOD bias and physical page cap per memory tier. No shadow corruption allowed in scenarios A–E. | `r.Shadow.Virtual.ResolutionLodBias*`, `r.Shadow.Virtual.MaxPhysicalPages`, `r.Shadow.Virtual.SMRT.*` | E-17 |
| VI-04 | Clouds and fog: reduce sampling before removal. Removal (`r.VolumetricCloud 0`, `r.VolumetricFog 0`) only in the Entry tier and labeled "visible change". | `r.VolumetricCloud.ViewRaySampleMaxCount`, `r.VolumetricFog.GridPixelSize`, `r.VolumetricFog.GridSizeZ`, `r.SkyAtmosphere.SampleCountMax` | E-16 |
| VI-05 | Never use `r.DynamicGlobalIlluminationMethod 0` or hardware RT toggles in profiles. | — | Lint |
| VI-06 | Optional "preference" toggles (chromatic aberration, grain, motion blur, DOF) are separated from performance profiles and labeled accordingly. | `r.SceneColorFringeQuality`, `r.Tonemapper.GrainQuantization`, `r.MotionBlurQuality`, `r.DepthOfFieldQuality` | n/a |
| VI-07 | Upscaler and frame-gen guidance per GPU generation, as text only; FO does not change them. | — | NVIDIA_COMPATIBILITY.md |
