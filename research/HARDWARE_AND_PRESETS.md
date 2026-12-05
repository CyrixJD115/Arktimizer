# Hardware, presets and Auto-Tune

*How the Arktimizer app chooses a starting point, what each preset does, and how Auto-Tune measures its way to the best settings.
Updated 2026-12-05. Every number here is a **starting point**: Arktimizer's own benchmark records always override it (D-011).*

## The preset ladder

Presets are full descriptions: applying one sets every key it names, and returns any key an earlier Arktimizer preset set to its
pre-Arktimizer value. Data: `app/core/data/presets.toml`. Exact keys and values: `arktimizer preset show <id>`.

| Preset | Menu level (`sg.*`) | Hidden below | Idea |
|---|---|---|---|
| Potato | 0 Low | | The lowest settings the game accepts: no clouds, volumetric fog, GI or dynamic shadows; thinned grass. For very weak GPUs and handhelds. |
| **Potato+** | 0 Low | | Potato with the atmosphere put back: clouds (64 samples) and volumetric fog on a coarse grid, god rays. Still no GI or dynamic shadows. The owner's 60 fps pick. |
| Low | 0 Low | | All Low, but clouds and fog are kept at reduced quality so the sky still looks like ARK. |
| **Low+** | 0 Low, textures/effects/post 1 | | Built for 4 GB cards: Low groups with Medium textures, effects and post-processing, clouds (128 samples), fog, god rays and SSAO. Lumen GI is forced off. Revised 2026-12-05, see below. |
| Medium | 1 Medium | | All Medium, with cheaper cloud and fog grids and a foliage triangle budget that players report as invisible. |
| High | 2 High | 5.5 GB | All High, plus Lumen async compute and 16x anisotropic filtering. |
| Epic | 3 Epic | 7 GB | The menu's maximum, plus 16x AF and light sharpening. |
| Ultra+ | 3 Epic + Engine.ini | 10 GB | **Beyond the menu:** longer view and foliage distances, sharper sun shadows and Nanite detail, finer volumetric fog. |
| Cinematic | 3 Epic + ASA cinematic lighting + Engine.ini | 12 GB | For screenshots and video, not play: `bCinematicLightingMode`, very long view distances, near-maximum cloud samples. |
| Competitive clarity | 1 | | Side preset. Clean, low-latency image: no motion blur, DoF, grain, flares or chromatic aberration; sharpened; Reflex on NVIDIA. |
| Battery saver | 0 | | Side preset. Low settings, 40 fps cap, idles when alt-tabbed. |

Scalability level 4 (Cinematic) exists in UE5 but the ASA menu stops at 3 (Epic). The presets stay at 3 and go further with
Engine.ini values; the editor can set any group to 4 by hand and marks it "Beyond menu".

### VRAM caps

A cap is applied on top of any preset. The user can still override each value by hand in the editor.

| VRAM | Caps |
|---|---|
| 4 GB | Textures ≤ Medium, shadows ≤ High, GI ≤ High; `r.Streaming.LimitPoolSizeToVRAM=1`; `r.Shadow.Virtual.MaxPhysicalPages=2048` (a preset with a smaller pool keeps its own) |
| 6 GB | Textures ≤ High; `r.Streaming.LimitPoolSizeToVRAM=1` |
| 8 GB | Textures ≤ High |

*Why textures:* on 4 GB cards, High and Epic textures plus Nanite, Lumen and the shadow page pool leave too little VRAM, and on Linux
vkd3d-proton adds some overhead on top. When the pool overflows, textures stream in and out every frame. The result is stutter and blurry surfaces, which look worse than Medium textures that fit.

## How the starting point is chosen

`arktimizer recommend`, the Overview page and Auto-Tune all use `core/src/gpu_db.rs`:

1. **GPU score.** About 120 GPUs (`data/gpus.toml`) are scored relative to a GTX 1060 6 GB = 100. The scores are rounded from public
   relative-performance charts (TechPowerUp's GPU database). The detected name is matched by its longest known pattern; AMD and Intel
   names come from `pci.ids`. Laptop parts get their own entries, because their power limits put them well below the desktop chip
   with the same name (for example, the RTX 3050 Laptop scores 105 and the desktop RTX 3050 scores 125).
2. **FPS per preset.** Each ladder preset has an expected frame rate for a score of 100 at 1080p native (Potato 40, Potato+ 31, Low 22,
   Low+ 18.5, Medium 11.5 … Cinematic 2.1). The ratios between presets come from the owner's captures (below); the absolute level is
   set between those and published ASA results.
3. **Your captures win.** Arktimizer matches each MangoHud capture to the ladder preset applied when it was taken (the last entry in
   `history.tsv` before it ended; Arktimizer cannot write while ARK runs). A measured preset shows its median fps; the others are scaled from the
   nearest measured preset by the table's ratio. Measurements already include the player's resolution, upscaler, frame generation and
   CPU, so no resolution or CPU factor is applied to them. Captures from before a preset's `revised` time, of an edited configuration, or
   with no Arktimizer preset applied are ignored. Code: `core/src/measured.rs`.
4. **Resolution.** Table-only estimates scale by `(1080p pixels / render pixels)^0.5`, well below linear, because much of ASA's frame cost does not scale
   with resolution. The render resolution is the player's own (`ResolutionSizeX/Y` from GameUserSettings.ini) divided by 1.7 per axis
   (DLSS/FSR Balanced). `recommend --native` estimates without upscaling.
5. **Ceilings and factors.** CPU cap: 45 fps with 4 threads or fewer, 75 fps with 8 or fewer, 120 fps otherwise. ASA is CPU-bound in large bases.
   A laptop on battery gets a 0.6 factor.
6. **Pick.** The highest usable preset whose estimate is at least **10% above** the target (a measured preset only needs to reach it). The margin is there because the table is coarse,
   and a preset that only just averages the target drops below it in busy scenes.

### The owner's first captures (2026-12-05)

RTX 3050 Laptop 4 GB, i5-12450H, 1920×1008, FSR Ultra Performance with frame generation on in the game menu (MangoHud's fps then
includes generated frames). Each capture lasted 60 s.

| Configuration | Avg fps | 1% low | Frames over 33 ms | Note |
|---|---|---|---|---|
| The owner's own menu settings (all groups Low) | 37 and 62 | 19 and 22 | 104 and 102 | two scenes |
| Old Low+ (all groups Medium, Lumen GI left on) | 24 | 9 | 1,115 of 1,450 | VRAM pinned at 4.00 GB |
| Potato | 94 | 60 | 7 of 5,602 | frame-time stdev 2.2 ms |

What changed because of them: Arktimizer's original table estimated ~79 fps for the old Low+ and picked it. The rebuilt Low+ forces Lumen GI
off and keeps the menu groups on Low; Potato+ was added between Potato and Low for the look the owner asked for (clouds, fog and god
rays) without Lumen; the table ratios and the resolution exponent (0.7 → 0.5) were corrected. With the captures loaded, Arktimizer now picks
Potato+ for 60 fps (~73 fps scaled from Potato) and scales the old Low+'s level (Medium) to ~27 fps, close to the 24 fps measured.
Captures of the new presets will replace these scaled numbers.

## Auto-Tune: dynamic benchmarking

`core/src/autotune.rs` is a pure state machine (unit-tested). The GUI applies each candidate, the player runs a capture, and Arktimizer reads
the result back in.

- **Goal:** an average-FPS target, a 1% low of at least *x*% of the target, and a VRAM limit (95% of the card, using the 99th-percentile
  VRAM from the MangoHud log).
- **Search:** binary search over the usable ladder, starting from the recommendation. It then refines: it raises single menu groups
  toward the next preset (textures first, then anti-aliasing, post-processing, …) and keeps each raise that still passes.
- **Each run:** Arktimizer applies the plan → the player starts ARK at a fixed test spot → presses Left Shift + F2 → MangoHud logs for the set time
  → the player quits. Arktimizer notices the new complete log, scores it, and applies the next candidate. At the end it applies the best passing plan.
  A typical session is about 6 runs of 60 seconds.
- **Hands-free options:** the capture can start by itself a set time after ARK starts (MangoHud `autostart_log`, Benchmark page), a desktop
  notification says when to quit, and Auto-Tune can start ARK again through Steam for the next run. Quitting the game stays with the
  player: killing it from outside could lose single-player progress, and the game writes its ini files on exit.
- **Metrics** (Benchmark page): average, 1% and 0.1% lows, frame-time standard deviation, stutter count (frames over 50 ms and over 33 ms),
  VRAM median and p99. A run can be compared against a baseline as an overlaid frame-time chart.

Arktimizer cannot benchmark inside the game by itself. Doing so would mean injecting code into the game process, which is excluded under BattlEye
(D-012, D-014). Captures therefore run through MangoHud, which is an overlay layer and does not touch the game's code.

## Sources

- GameGPU ASA GPU/CPU tests: https://en.gamegpu.com/test-gpu/mmorpg-onlajn-igry/ark-survival-ascended-test-gpu-cpu and the v39 retest
  https://en.gamegpu.com/test-gpu/mmorpg-onlajn-igry/ark-survival-ascended-client-v39-4-server-v39-6-test-gpu-cpu
- TechPowerUp GPU database (relative performance): https://www.techpowerup.com/gpu-specs/
- ARK status performance-settings guide: https://arkstatus.com/settings-performance?lang=en
- Hone.gg ASA settings guide: https://hone.gg/blog/ark-survival-settings/
- Sportskeeda RTX 3060 settings: https://www.sportskeeda.com/gaming-tech/best-ark-survival-ascended-graphics-settings-nvidia-rtx-3060-rtx-3060-ti
- Epic: Lumen performance guide https://dev.epicgames.com/documentation/en-us/unreal-engine/lumen-performance-guide-for-unreal-engine ,
  virtual shadow maps https://dev.epicgames.com/documentation/unreal-engine/virtual-shadow-maps-in-unreal-engine ,
  console variables reference https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-console-variables-reference
- ProtonDB hardware spread: [LINUX_PROTON.md](LINUX_PROTON.md)

## Fine-tuner and launch-to-launch variance (2026-12-05)

The owner's second session: Potato+ measured 88.4 fps twice, and Potato measured 43 fps on the next launch, after 94 fps earlier.
Settings that cost less cannot halve the frame rate, so the launch differed, not the settings:

| Capture | Avg fps | Frame time (median) | GPU load | GPU power | fps per watt |
|---|---|---|---|---|---|
| Potato, first launch | 93.7 | 10.4 ms | 92% | 58.6 W | 1.60 |
| Potato+ (two launches) | 88.4 | 9.8-10.0 ms | 88-89% | 56 W | 1.56-1.58 |
| Potato, later launch | 43.0 | 22.8 ms | 97% | 41.3 W | 1.04 |

With frame generation on in the menu, MangoHud counts generated frames. About 45 frames per second were rendered in all four runs;
on the slow launch frame generation did not double them. The frame-time pattern cannot tell the two apart (FSR paces generated frames
evenly), but output per GPU watt can on one machine. Arktimizer now (a) leaves such captures out of its estimates and says so, and
(b) has Auto-Tune capture a configuration again when it runs far slower (1.6x) than an earlier run of settings that cost at least as much.
Toggling frame generation off and on in the menu is the first thing to try when a launch runs at half speed.

The fine-tuner (`core/data/tuning.toml`) puts every ladder preset on 13 per-area scales. Shift 0 is the preset exactly; sub-levels
move every area one step. Level costs are rough Potato-frame units (Lumen GI ~0.9, virtual shadow maps ~0.25-0.95, clouds 0.08-0.7,
fog 0.04-0.35, god rays 0.03-0.05) and are only used for estimates until captures replace them; Auto-Tune orders its steps by
visual value per cost.

**Med-High** (added 2026-12-05): from the preset, raise areas in order of visual value per frame cost and stop once about half of
the full High step's cost is spent. It differs from High whenever High raises two or more areas, and skips the expensive steps
(Lumen, virtual shadow maps, dense clouds) first.
