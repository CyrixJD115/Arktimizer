# Texture & VRAM Optimization Research

## 1. Four different "sizes" (do not conflate)

| Quantity | What it is | Can FO change it? |
|---|---|---|
| **Compressed disk size** | Bytes in `.ucas` after Oodle (lossless, CPU-side) | No. Irrelevant to VRAM |
| **Decompressed (cooked) size** | GPU-format bytes per mip: BC1 = 0.5 B/texel, BC3/BC5/BC7 = 1 B/texel, uncompressed RGBA8 = 4 B/texel; a full mip chain adds ≈ +33% | No (cooked format is fixed; category 4) |
| **GPU residency** | Which mips of each texture are actually in VRAM right now | **Yes, indirectly.** Streaming pool size, mip bias, screen-size caps |
| **Streaming pool allocation** | The budget the streamer tries to stay within (`r.Streaming.PoolSize`) plus non-streamed textures (UI, NeverStream, cubemaps [R30]) | **Yes.** Runtime cvars |

A texture with a smaller file on disk does not necessarily use less VRAM (Oodle ratio ≠ BC ratio), and a smaller pool does not necessarily mean less
VRAM use if NeverStream or non-texture allocations dominate. Every VRAM claim must be **measured** (dedicated VRAM via nvidia-smi/NVML), not inferred.

Worked example (generic arithmetic): a 4096² BC7 texture = 16 MiB for mip 0, ≈ 21.3 MiB with the full chain. Dropping one mip (to 2048²) saves ≈ 16 MiB,
which is 75% of that texture. On a 4 GB card, removing the top mip of the ~100 largest resident 4K textures is worth ~1.6 GB. That is why *which*
textures lose their top mip matters more than *how many*.

## 2. What FO cannot do (category 4)
- Re-encode vanilla textures (BC7→BC1, etc.), strip mips, or downscale specific vanilla texture assets. There is no override path (DEVKIT_CAPABILITIES §3).
- Change a vanilla texture's LOD group, `NeverStream` flag, or virtual-texture setting.
- Pick textures one at a time ("keep this dino's skin, drop that pebble") at runtime. No per-asset runtime API in Blueprint is known.

## 3. What FO can try (categories 1–2), in order of expected value

| # | Lever | Cvars (all registered, L2) | Hypothesis | Risk |
|---|---|---|---|---|
| T1 | **Budget the pool to the VRAM tier** instead of 0/unlimited or oversized | `r.Streaming.PoolSize`, `r.Streaming.LimitPoolSizeToVRAM` | Stops oversubscription stutter on 4 GB; the streamer drops mips by priority instead of the driver paging memory | Too small → blur and pop-in. Must be measured |
| T2 | **Per-texture bias under pressure** | `r.Streaming.UsePerTextureBias`, `r.Streaming.MipBias` (≥0 only) | Lets the streamer bias less important textures first rather than globally blurring | Effect size unknown in ASA |
| T3 | **Cap effective screen size** | `r.Streaming.MaxEffectiveScreenSize` | With 50–67% render scale plus an upscaler, textures sized for native 1080p+ are wasted. Capping mip demand to the *internal* resolution saves VRAM with little visible loss | Must verify interaction with DLSS/FSR mip-bias handling |
| T4 | **Hidden-primitive scaling** | `r.Streaming.HiddenPrimitiveScale` | Occluded components want fewer mips (bases with many interior pieces, scenario B) | Pop-in when turning corners |
| T5 | **Smooth streaming instead of bursts** | `r.Streaming.AmortizeCPUToGPUCopy`, `r.Streaming.MaxNumTexturesToStreamPerFrame`, `r.Streaming.FramesForFullUpdate` | Fewer frame-time spikes during traversal (1% lows) | Slower sharpening after teleport |
| T6 | **Avoid VRAM-inflating settings** | `r.Streaming.FullyLoadUsedTextures 0`, `r.Streaming.Boost ≤ 1` | Removes self-inflicted pressure | None. These are defaults |
| T7 | **Selective preservation via device profile** | `dp.Override <profile>` | If ASA ships device profiles whose `TextureLODGroups` bias World/Effects more than Character, switching profile gives *class-level* selectivity (keep creature/character skin, reduce world clutter) | Profile names and contents unknown (packed ini; D-006). May reset other cvars |
| T8 | **Texture-group quality level** | `r.TextureGroup.QualityLevel`, `r.TextureGroup.MaxQualityLevel` | UE 5.x optional-mip quality levels. Semantics in ASA unknown (5.8 moved some of this into device profiles [R27]) | Unknown |
| T9 | **Virtual texture residency** | `ark.RVTHeightPreload*`, `ark.VT.ForceContinuousUpdates.*`, `r.VT.*` | Tune RVT memory and pop-in after travel | ASA-specific, undocumented |

## 4. Preservation priorities and how FO approximates them

| Must preserve | Mechanism FO can use | Confidence |
|---|---|---|
| Creature skin, character faces | Character texture groups (`TEXTUREGROUP_Character*` exist in the binary) under T7. Otherwise rely on screen-size-driven streaming (close creatures get high mips) | Low until E-08 |
| Important terrain surfaces | Landscape uses RVT/VT and is excluded from `r.Streaming.MipBias` per Epic ("no effect on terrain and landscape" [R30]). A mip bias therefore mostly spares terrain, which is helpful | Medium |
| Large environmental textures | Screen-size priority keeps near and large surfaces sharp; T3 caps only beyond the internal resolution | Medium |
| Visually prominent materials | No asset-level control; depends on T7 | Low |

| Can be reduced more | Mechanism |
|---|---|
| Small environmental objects, distant geometry | Natural streamer behavior plus T1/T2 (small on screen → low mips) |
| Repeated decorative assets | T4 (hidden), T2 |
| Less noticeable texture sets | T7 if a suitable device profile exists |

## 5. Experiments (feed planning/TASKS.md)
- **E-12 Pool sweep:** on scenarios A/B/C, sweep `r.Streaming.PoolSize` ∈ {default, 1000, 1400, 1800, 2200} MB on 4 GB. Record dedicated VRAM, 1% lows,
  and a blur/pop-in score from screenshots. Find the knee of the curve.
- **E-13 Screen-size cap:** at the user's real render scale (50%) with FSR/TSR, compare `r.Streaming.MaxEffectiveScreenSize` {0, 1080, 720} for VRAM and visual delta.
- **E-08 Device profiles:** read the profile list (D-006 or in-game `dp.LogActiveDeviceProfile`). Test `dp.Override` and capture per-group results.
- **E-14 Per-texture bias:** `r.Streaming.UsePerTextureBias 1` vs 0 under a constrained pool.

## 6. Out of scope (and why)
- Texture packs / HD/LQ texture variants: no override path (category 4). Note that ASA already offers a selective "High Resolution Textures" download
  option (DevKit changelog [R10]). FO should **document** that official option for 4 GB users as an external, legitimate measure (category 3).
