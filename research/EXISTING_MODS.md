# Existing ASA Optimization Projects: Verified Survey

**Research date:** 2026-12-04. Evidence grades follow research/REFERENCES.md (A/B read, C snippet-only, X failed, L local).
**Rule:** nothing here is copied into FO. These projects are studied so FO can learn from them and stay compatible. No code or assets are reused.

## 0. Identification against the project brief

The brief listed six names "that may not identify the correct projects". Results:

| Name in brief | Actual project found | Type | Evidence |
|---|---|---|---|
| Perfect Balance – Ultimate Optimization | "Perfect Balance - Ultimate Optimization for ARK Survival Ascended (Engine.ini)" by **kwantiz**, Nexus ASA #18 | **Engine.ini / console string** (not a DevKit mod) | C (Nexus 403) |
| Ultimate Engine Tweaks | "Ultimate Engine Tweaks (Anti-Stutters - More Performance - Lower Latency - Better Clarity - Lossless)" v2.5 by **P40L0**, Nexus ASA #17 | **Engine.ini** | B (GamePressure mirror) / X (Nexus) |
| Lily's optimization/tweaking mod | **Lily's Tweaker** by **DelilahEve**, CurseForge #939688 | **DevKit mod**: runtime command runner | B + **L** (installed locally) |
| RE-ARK | **Not found.** Searched "RE-ARK", "REARK", and "RE ARK" combined with reshade/mod/config. Results were only generic ReShade presets | — | — |
| ARK SGSF | **ARK SGSF (Sweet Graphics Stable FPS) DLSS 5 (OPTIONAL)** by **Greenlance94**, Nexus ASA #19 | **Engine.ini** (per description) | C |
| MAV's Zero Lag | **MAV'S Zero Lag** by **mavslab**, CurseForge #1691167 | **DevKit mod**: runtime visual tuning | B |
| *(discovered)* | **A Simple Performance Mod (60 fps)** by **jberr98**, CurseForge #949310 | **DevKit mod**: runtime command runner | B + **L** (installed locally) |
| *(discovered)* | **FPS Boost WS** by **ARKWS**, CurseForge #1426000 | DevKit mod (mechanism undisclosed) | B |
| *(discovered)* | **UltimateGraphicOptimizerandCompressor** by **Gliese_Regulus**, CurseForge #936868 | DevKit mod with UI (mechanism undisclosed) | B |

**Key finding:** the ASA "optimization" ecosystem splits into **(a) Engine.ini configs** distributed off-CurseForge (category 3, external
configuration) and **(b) DevKit mods that apply console variables at runtime** (category 1). **No project found ships optimized textures, meshes or
materials for vanilla content.** That agrees with the DevKit research: there is no documented asset-override path.

## 1. Per-project detail

### 1.1 A Simple Performance Mod (60 fps): jberr98, #949310 [R17], L3
- **Updated:** listing "Last Update May 26, 2025"; main file dated Nov 3, 2026. Cross-platform. **1,207,459 downloads.** License: **All Rights Reserved**.
- **Mechanism:** a mod level (`TestMapArea_ConsoleCommands.umap`) runs commands when the mod loads. "Relaunch the game and the changes will be reverted." Must be on the server, or used in single-player.
- **Applied on all platforms:** `r.VolumetricCloud 0`, `r.Nanite.MaxPixelsPerEdge 4`, `foliage.MaxTrianglesToRender 500000`.
- **Console only** ("Not applied to PC to not override settings"): `sg.GlobalIlluminationQuality 2`, `sg.ResolutionQuality 80`, `sg.AntiAliasingQuality 1`, `sg.ShadowQuality 2`, `sg.ShadingQuality 1`, `sg.PostProcessQuality 1`, `sg.FoliageQuality 1`, `sg.EffectsQuality 1`, `sg.ReflectionQuality 1`, `sg.TextureQuality 2`, `r.Vsync 1`, `r.Lumen.ScreenProbeGather.RadianceCache.ProbeResolution 16`, `r.ScreenPercentage 50`, `r.DynamicRes.MinScreenPercentage 50 (60 on XSS)`, `r.DynamicRes.MaxScreenPercentage 50 (60 on XSS)`.
- Engine.ini: no. Assets: no (a level only). Texture streaming: no. Lumen: yes (console). Nanite: yes. Shadows: console only. Foliage: yes. GPU targeting: none (platform split only).
- **Claims:** "Aims at 40-60 fps on PS5 and XSX without heavily sacrificing visuals." **No benchmarks.** Unverified.
- **Lesson:** respecting the player's own PC menu settings (not overriding `sg.*` on PC) is good practice that FO adopts (principle P4).

### 1.2 Lily's Tweaker: DelilahEve, #939688 [R18], L3, L4
- **Updated:** 2025-05-26 (created 2023-11-18). ~721,664 downloads. License: not shown on the mirror; CurseForge page not read.
- **Mechanism:** user-configurable auto-run commands executed on join or single-player load. In-game UMG editor (F5 / double-tap Y). Commands stored as CSV in a client-side GVAS SaveGame (`SaveStateAutoRunCommands_C`, verified locally). Multiple command profiles. "Does not grant access to admin/cheat commands". Crossplay compatible.
- **Suggested commands** ("some proven to improve your fps"): `r.VolumetricCloud 0`, `r.EyeAdaptationQuality 0`, `foliage.MaxTrianglesToRender 300000`, `r.VolumetricFog 0`, `r.Streaming.PoolSize 0`, `r.Nanite.MaxPixelsPerEdge 4`, `r.DynamicGlobalIlluminationMethod 0`, `r.Lumen.ScreenProbeGather.RadianceCache.ProbeResolution 16`, `r.Water.SingleLayer.Reflection 0`, `r.grass.DensityQualityLevel 0`, `Grass.enable 0`.
- **Claims:** "Improve FPS". No benchmarks.
- **Critique:**
  - `r.Streaming.PoolSize 0` means an **unlimited** pool per Epic's documentation [R30]. On a 4 GB GPU that invites VRAM oversubscription and stutter, the opposite of FO's goal.
  - `r.DynamicGlobalIlluminationMethod 0` turns Lumen GI off entirely, and `Grass.enable 0` removes grass. Both conflict with FO's fidelity goal.
- **Lesson:** the generic *runtime command runner with a UI and profiles* is a proven, popular pattern. FO's value-add has to be **curated, measured, tiered** values, not the runner itself.

### 1.3 MAV'S Zero Lag: mavslab, #1691167 [R19]
- **Updated:** listing Sep 13, 2026; a file dated Oct 16, 2026. ~4,037 downloads. Cross-platform. **All Rights Reserved.**
- **Mechanism:** applies a profile automatically at world init. "Reduces or disables selected high-cost visual effects such as volumetric clouds, volumetric fog, bloom, motion blur, depth of field, lens flares, chromatic aberration, selected shadow effects, excessive foliage density, grass density". A server-side RAM framework is "being developed" and is not enabled.
- No cvars named. Lumen, Nanite, and texture streaming not mentioned. No GPU targeting. No benchmarks. "Further retail and cross-platform validation in progress".

### 1.4 FPS Boost WS: ARKWS, #1426000 [R20]
- ~16,947 downloads. "Better FPS & Less Stutter", "PvP Friendly … performance only", crossplay. **No mechanism, settings, or benchmarks disclosed.** All Rights Reserved. Video and gallery not reviewed.

### 1.5 UltimateGraphicOptimizerandCompressor: Gliese_Regulus, #936868 [R21]
- ~5,848 downloads. "Enhance the graphics environment … ensure smooth operation on low-spec PCs." UI from the Esc menu (formerly F8). Broke after a base-game update, fixed 2025-11-21. The author warns "the official tools become unstable with each update". No settings or benchmarks disclosed. All Rights Reserved.
- **Lesson:** game updates do break optimization mods (risk R-03).

### 1.6 Ultimate Engine Tweaks: P40L0, Nexus #17 [R23], GamePressure mirror [R24]
- v2.5, "Last Update: June 27, 2026" (mirror). Custom **Engine.ini** copied to `ShooterGame\Saved\Config\Windows` (or `WinGDK` for the Microsoft Store version) and set **read-only**. Two variants: "VRR" and "No VRR".
- Stated goals: reduce stutter, improve performance and latency, improve clarity, remove film grain and chromatic aberration, tune DLSS/FSR/AA, reduce ghosting. "without sacrificing visual quality". **No cvars listed in the description I could read. No numbers. No benchmarks.**
- "DO NOT USE TOGETHER WITH OTHER "OPTIMIZATION" mods". No license shown. Patreon-linked.
- **Note:** the description predates UE 5.8 (June 2026 vs Nov 2026). UE 5.5-era tweaks may not apply, or may misbehave, on 5.8.

### 1.7 Perfect Balance: kwantiz, Nexus #18 [R22] (snippets only)
- Engine.ini, or the same settings pasted into the console. Uploaded 10 Jul 2026; last update 20 Aug 2026 (another listing says 16 Jul).
- The author states it was built "with the assistance of ChatGPT and Grok" and is "AI-verified as the ideal UE5 optimization". The page itself says the Engine.ini method "doesn't work for many". A user comment advises setting `r.Streaming.PoolSize` according to the card's VRAM. Tested with "DLSS Enabler" (a third-party tool, not evaluated; any DLL-injection tool is outside FO's format).
- **Claims are unverified, and the AI-generated provenance is a red flag:** generated configs frequently contain non-existent or obsolete cvars. FO's `verify_cvars.sh` exists to prevent exactly that.

### 1.8 ARK SGSF: Greenlance94, Nexus #19 [R25] (snippets only)
- Uploaded 13 Aug 2026, updated 10 Sep 2026 (pre-UE 5.8). Aims at a "more realistic" look *and* stable FPS: shadows with less flicker, Lumen lighting, cave darkness, optimized clouds, AO, texture streaming. Title includes "DLSS 5 (OPTIONAL)". The meaning and legitimacy of that label are unverified. Contents not read.

## 2. Comparison matrix

Legend: ✔ yes · ✖ no · ? undisclosed/unknown · (c) console only.

| Project | Delivery | Engine.ini | Runtime cvars | Assets | Tex streaming | Lumen | Nanite | Shadows | Foliage/grass | Clouds/fog | GPU targeting | Benchmarks | License |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A Simple Performance Mod | CF mod | ✖ | ✔ | ✖ | ✖ | (c) | ✔ | (c) | ✔ | clouds ✔ | ✖ | ✖ | ARR |
| Lily's Tweaker | CF mod | ✖ | ✔ (user-defined) | ✖ | suggests PoolSize 0 | suggests | suggests | ✖ | suggests | suggests | ✖ | ✖ | ? |
| MAV'S Zero Lag | CF mod | ✖ | ✔ (implied) | ✖ | ? | ? | ? | "selected" | ✔ | ✔ | ✖ | ✖ | ARR |
| FPS Boost WS | CF mod | ? | ? | ? | ? | ? | ? | ? | ? | ? | ✖ | ✖ | ARR |
| UltimateGraphicOptimizer… | CF mod | ? | ? | ? | ? | ? | ? | ? | ? | ? | ✖ | ✖ | ARR |
| Ultimate Engine Tweaks | Nexus ini | ✔ | via ini | ✖ | ? | ? | ? | ? | ? | ? | VRR variant only | ✖ | none shown |
| Perfect Balance | Nexus ini | ✔ | ✔ (console paste) | ✖ | PoolSize by VRAM | ? | ? | ? | ? | ? | manual (PoolSize) | ✖ | ? |
| ARK SGSF | Nexus ini | ✔ (likely) | ? | ✖ | ✔ (claimed) | ✔ | ? | ✔ | ? | clouds ✔ | ✖ | ✖ | ? |

**Not one project publishes reproducible benchmarks.** Every performance claim in the ecosystem is **unverified**.

## 3. Synthesis

### Useful techniques (independently re-implementable; techniques and cvar names are not copyrightable)
1. Runtime cvar application from a Blueprint mod at session start (proven by ~1.9M combined downloads).
2. Client-side persistence of user choices in a mod SaveGame, plus an in-game UI to choose them.
3. Not overriding the player's PC `sg.*` menu choices (A Simple Performance Mod's PC policy).
4. Sizing `r.Streaming.PoolSize` to the card's VRAM (Perfect Balance comment) rather than "0" (unlimited).
5. Targeting known heavy hitters: volumetric clouds and fog, Lumen radiance-cache resolution, Nanite pixels-per-edge, foliage triangle budget.

### Redundant techniques
- `r.VolumetricCloud 0` appears in four of the projects (and in the reference user's own console history). Disabling clouds is the community's default lever, but it is a visible fidelity loss. FO prefers to *reduce cloud cost* (`r.VolumetricCloud.ViewRaySampleMaxCount`, etc.) before removing clouds.
- `r.Nanite.MaxPixelsPerEdge 4` and `r.Lumen.ScreenProbeGather.RadianceCache.ProbeResolution 16` repeat across mods.

### Conflicting configurations
- **Runtime mods vs Engine.ini configs:** console-set cvars have higher priority than ini-set values in UE, so a runtime mod silently overrides an ini tweak for the same cvar. Users stacking both get unpredictable results. FO must **detect and report** (not fight) conflicting values (FO-Core requirement C-07).
- **Multiple runtime mods:** last writer wins, and the order depends on mod load order.
- **Lily's `r.Streaming.PoolSize 0` vs any VRAM-sized pool.**
- **UE 5.5-era configs (all three Nexus configs predate v97) vs UE 5.8:** cvars renamed or removed in 5.8 (for example `r.Material.StripUnusedDefaultTextures` is absent in ASA's binary even though secondary 5.8 sources list it) do nothing silently.

### Risky optimizations
| Setting | Why risky |
|---|---|
| `r.Streaming.PoolSize 0` | Unlimited pool → VRAM oversubscription on low-VRAM GPUs. |
| `r.Streaming.FullyLoadUsedTextures 1`, negative `r.Streaming.MipBias` | Increase VRAM demand (seen in the reference user's console history). |
| `r.DynamicGlobalIlluminationMethod 0` | Removes Lumen GI → large change in lighting atmosphere. Violates FO's philosophy. |
| `Grass.enable 0`, aggressive `foliage.MaxTrianglesToRender` | Missing or popping vegetation. Also a **gameplay-visibility advantage in PvP** (fairness concern; see KNOWN_LIMITATIONS). |
| `r.VolumetricFog 0` | Affects atmosphere and visibility (PvP fairness again). |
| Read-only Engine.ini | Stops the game from writing settings and can survive updates in a broken state. |
| AI-generated configs | May include invented or obsolete cvars. |

### Unverified performance claims
All of them: "40-60 fps on PS5/XSX", "Improve FPS", "Better FPS & Less Stutter", "More Performance - Lower Latency … Lossless", "AI-verified … ideal".
FO will not repeat or rely on any of these.

### Features FO can independently implement
| Feature | FO module | Category |
|---|---|---|
| Curated, **VRAM-tiered** runtime profiles with values justified by FO's own benchmarks | FO-Profiles | 1 (mechanism) / 2 (values) |
| Cvar **verification** (name exists in current build; value read back after apply) | FO-Core | 1–2 |
| **Revert to baseline** in-session and on uninstall (runtime-only changes never touch user files) | FO-Core | 1 |
| Conflict detection (report cvars already set by another source) | FO-Core | 2 |
| Optional automatic tier suggestion via `GetGPUMemoryGB` | FO-Profiles | 2 (E-01) |
| Fidelity-preserving alternatives to "turn it off" (sample counts and resolutions instead of disabling) | FO-Visuals / FO-Environment | 2 |
| Published, reproducible benchmark data | benchmarks/ | — |
