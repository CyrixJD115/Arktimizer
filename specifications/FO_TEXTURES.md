# FO-Textures Specification (v0.1)

**Scope change from the original vision (see D-009):** asset-level texture work (variants, recompression, per-asset resolution reduction) is
**category 4**, because a conventional ASA mod cannot replace vanilla textures (research/DEVKIT_CAPABILITIES.md §3). FO-Textures is therefore
a **runtime texture-residency budget** module. The original asset ideas are kept as research items only (§4).

## 1. Requirements

| ID | Requirement | Levers | Evidence needed |
|---|---|---|---|
| TX-01 | Per memory tier, define a texture pool budget that keeps total dedicated VRAM below the tier ceiling (target: ≤ 90% of physical VRAM at the 99th percentile in scenarios A–E). | `r.Streaming.PoolSize`, `r.Streaming.LimitPoolSizeToVRAM` | E-12 |
| TX-02 | Never set `r.Streaming.PoolSize 0` (unlimited) or `r.Streaming.FullyLoadUsedTextures 1`, and never a negative `r.Streaming.MipBias`, on tiers ≤ 8 GB. | — | Lint |
| TX-03 | Cap mip demand to the effective render resolution when the player uses a render scale below 100% or an upscaler. | `r.Streaming.MaxEffectiveScreenSize` | E-13 |
| TX-04 | Under pool pressure, prefer per-texture bias over global blur. | `r.Streaming.UsePerTextureBias`, `r.Streaming.MipBias` ≥ 0 | E-14 |
| TX-05 | Reduce streaming-induced frame spikes (1% lows) without visibly slower sharpening than vanilla (pop-in score must not regress by more than one rubric step). | `r.Streaming.AmortizeCPUToGPUCopy`, `r.Streaming.MaxNumTexturesToStreamPerFrame`, `r.Streaming.FramesForFullUpdate` | E-12 traces |
| TX-06 | *(Experimental)* Class-level preservation (Character > World) via device profile switching if ASA ships suitable profiles. | `dp.Override` | E-08, D-006 |
| TX-07 | *(Experimental)* Hidden-primitive mip reduction for dense bases. | `r.Streaming.HiddenPrimitiveScale` | Scenario B |

## 2. Acceptance metrics
- **VRAM:** p99 dedicated VRAM reported per scenario (nvidia-smi/NVML). Reported as observed values, never promised.
- **Stutter:** 1% low FPS and the count of frames > 50 ms.
- **Visual:** paired screenshots (baseline vs FO) at fixed camera positions, plus FLIP/SSIM scores, plus a 0–3 human rubric for blur and pop-in
  on the preserved classes (creature skin, faces, terrain, large surfaces).

## 3. Interaction with the official HQ-texture option
The DevKit changelog references a selective "High Resolution Textures" download [R10]. FO docs should tell 4 GB users how to check whether it is installed.
That is an external, official measure (category 3), and FO does not automate it. Whether its presence changes VRAM use on this build: **unverified**, needs a test.

## 4. Research-only items (category 4; never shipped)
- Texture inventory by LOD group, format, and size (requires D-006 pak metadata inspection). The purpose is understanding where the pool goes, not replacement.
- BC format and mip-count analysis of vanilla assets. Same purpose.
