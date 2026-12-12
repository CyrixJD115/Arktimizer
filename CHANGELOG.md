# Changelog

All notable changes to this project. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions: `0.x` = pre-release.


## [Unreleased]

### one-click install of OpenFG and FrameFlux (2026-12-11)

- **Frame generation (Linux):** a new "Open-source layers" box under Method installs, updates and removes **OpenFG** and
  **FrameFlux** for your user, no password, in `~/.local/share/fg-layers/`. FrameFlux is the prebuilt layer for your CPU from
  its latest GitHub release, checked against GitHub's SHA-256; OpenFG publishes no binaries, so its newest `main` commit is
  built with CMake (Arktimizer names any missing build tools and the command that installs them). A copy installed some
  other way is detected and left alone. Steamtimizer uses the same folder and code (`core/src/fglayers.rs`), so a layer
  installed by one is seen by the other.
- `arktimizer layers list`, `arktimizer layers install openfg|frameflux` (also updates), `arktimizer layers remove …`.

## [0.3.0] - 2026-12-08

### cleaner pages, Share up front, honest VRAM needs (2026-12-08)

- **Benchmark:** the selected run comes first, with **Share this run on GitHub** next to its title; its details fold behind
  "Details", and the setup steps fold to one line once there are captures ("Show setup" opens them).
- **Presets:** one panel for the selected preset with a single **Review & apply** (it used to have two apply buttons and a
  separate preset dropdown); the 13 fine-tune areas sit in two columns with their descriptions on hover; the list of every key
  a preset writes is behind "Show every setting it writes"; **Your presets** (with **Share on GitHub**) follows right after.
  Tiles lose the "Menu base" and settings-count lines.
- **Launch & Proton:** fixed: launch options from before the rename are loaded with the new arktimizer paths, so the line you
  copy is current and the Frame generation page sees the wrapper. "Steam launch options now" only appears when Steam's line
  differs from the builder's ("Matches Steam" otherwise), and the Steam account number only when there is more than one.
- **Frame generation:** one row of 1x–10x buttons instead of a slider plus buttons; multipliers the method cannot do are greyed out.
- **Overview:** the FSR and frame-generation notes are no longer repeated in the recommendation card (they stay in "What
  Arktimizer sees"); shorter GPU score.
- `arktimizer gui --scroll 0.5 --screenshot x.png` captures the middle of a page (developer aid).
- **VRAM needs raised:** Low+ now needs 5 GB, Medium 6, High 8, Epic 10, Ultra+ 12, Cinematic 16 (they were Low+/Medium
  any, High 6, Epic 8, Ultra+ 10, Cinematic 12). 4 GB cards are steered to Potato, Potato+ and Low, which play well there,
  and 6 GB cards now keep textures at Medium (High textures want about 8 GB). Every preset tile shows what it needs.

## [0.2.0] - 2026-12-08

### releases on GitHub and Nexus Mods, sharing from the app (2026-12-08)

- **Releases build and publish themselves.** `tools/release.py prepare X.Y.Z --commit` bumps the version and dates this file; pushing
  the tag builds a Linux AppImage and a Windows exe, publishes the GitHub release with these notes, then uploads both to Nexus Mods
  as new versions of the existing files (`.github/workflows/release.yml`, docs/RELEASING.md). CI checks every push and pull request.
- **Linux AppImage** (`app/packaging/make-appimage.sh`): one file for any desktop distro and Steam Deck, built on Ubuntu 22.04 so
  older systems run it too; AppImageUpdate can fetch new releases (`.zsync`).
- **Windows build: experimental.** No more console window behind the GUI (started from a terminal, the command line still prints
  there), and the exe carries the icon. Untested against ARK on real Windows; Nexus lists it as an optional file.
- **Share from the app:** "Share this run" on the Benchmark page, "Share" on your saved presets and "Report a problem" in the
  sidebar (and `arktimizer share bench|preset|bug`) write a report folder and open a pre-filled GitHub issue. Nothing is sent until
  you submit it. Reports replace your home folder with `~` (a capture's details include the lsfg-vk DLL path, which holds the user
  name). Issue forms: `.github/ISSUE_TEMPLATE/`.
- CONTRIBUTING.md rewritten around these: what helps most, what a report contains and never contains, what happens to submissions.

### renamed to Arktimizer (2026-12-05)

- **New name: Arktimizer** (formerly Fidelity Optimizer, "FO"). Repository: https://github.com/CyrixJD115/Arktimizer.
  The program is `arktimizer`; the crates are `arktimizer` and `arktimizer-core`; `ARKTIMIZER_GAME_DIR` replaces `FO_GAME_DIR`
  (still read).
- **Data folder moved once** from `~/.local/state/fidelity-optimizer` to `~/.local/state/arktimizer`, with links left at the old
  paths (`fidelity-optimizer`, `fo-launch`, `MangoHud-FO.conf`) so launch options already in Steam keep working. The launch
  wrapper is now `arktimizer-launch`; the Launch page points out old paths in Steam's options.
- **License: GPL-3.0** (the license the repository was created with), replacing the proposed MIT.
- The app and README say "unofficial fan tool, not affiliated with Studio Wildcard".
- **Logo and banner** (`assets/`, generated with Codex's image tool): a raptor claw wrapped around a frame-rate gauge. The app
  window uses the icon; `app/packaging/arktimizer.desktop` adds a menu entry (install steps in app/README.md).

### MangoHud shows generated frames, first Windows groundwork (2026-12-05)

- **MangoHud counts lsfg-vk's generated frames.** With `MANGOHUD=1`, MangoHud and lsfg-vk are both implicit Vulkan layers and the
  loader put MangoHud above lsfg-vk on the owner's machine, so the overlay and captures showed only rendered frames (the "30 something"
  under 4x). FO's launch wrapper now turns `MANGOHUD=1` into `VK_INSTANCE_LAYERS=VK_LAYER_MANGOHUD_overlay_x86_64`; the loader places
  explicit layers below implicit ones, so MangoHud sits between lsfg-vk and the driver. Checked with `VK_LOADER_DEBUG=layer`:
  before, lsfg-vk was inserted next to the driver; after, MangoHud is. Switch: "Show generated frames in MangoHud" (on by default).
- **Fixed: false "more than your display shows" warning.** The Frame generation page judged lsfg-vk 4x at 144 Hz by an old
  Potato+ capture (97.6 fps, taken with the game's FSR 2x) as if it were rendered frames, and ignored the rendered-fps cap
  (36 × 4 = 144 fills the display exactly). It now uses only captures of the settings applied now, applies the cap, and suggests
  the lowest multiplier that fills the display ("3x would also fill it: fewer generated frames").
- The Benchmark page tells rendered from shown fps for layer captures: from the wrapper's marker, or from the rendered-fps cap
  when MangoHud ran above the layer.
- **Windows groundwork (untested on Windows):** the project compiles for Windows; FO's state folder is `%LOCALAPPDATA%`, Steam is
  found through the registry and Program Files, the "ARK is running" safety check uses `tasklist` (it read `/proc` only, so on
  Windows it would have let FO write while the game ran), and folders open in Explorer. Linux-only parts remain: MangoHud
  benchmarks, Proton launch variables, and the Vulkan frame-generation layers (hidden on Windows, which points to the Lossless Scaling app).

### frame generation page, capture details, Med-High (2026-12-05)

- **Frame generation page:** choose a method and a multiplier (1x-10x, capped per method). Methods: the game's own FSR (2x, any GPU)
  and DLSS (RTX 40: 2x, RTX 50: up to 4x), or a Vulkan layer: Lossless Scaling through lsfg-vk v2 (needs the paid Lossless Scaling),
  OpenFG and FrameFlux (both open source). Shows what runs now, the rendered rate behind your newest capture, and whether the shown
  rate fits your display's refresh (detected through Hyprland or xrandr). The game's own setting goes through Review; layers get
  their variables from **FO's launch wrapper** (`fo-launch`): paste it into Steam once, then switch methods here. lsfg-vk also gets
  a rendered-fps cap at refresh ÷ multiplier, which its V-Sync pacing needs. Research: `research/FRAME_GENERATION.md`.
- **Capture details on the Benchmark page:** each run now shows what it measured (FO label, preset, fine-tuning per area, frame
  generation and rendered fps, upscaler, resolution, V-Sync and limit, launch variables) and the machine (CPU, GPU, driver,
  kernel, RAM, CPU governor, median GPU/CPU load, power, temperatures, clocks, fps per GPU watt), with hints such as "the GPU was
  the limit" or "this launch likely ran without frame generation". FO saves this as `<capture>.fo.toml`; older captures show the
  last apply before them.
- **Baseline explained:** "Set baseline" is now "Compare to this", with a sentence saying what it does; the run header names both runs.
- **Med-High sub-level** between Medium and High for every preset: it raises the areas that buy the most look per frame and stops
  at about half of High's cost (Potato+: +0.35 vs +0.71 frame units; Low+: +0.69 vs +1.54, skipping Lumen). GUI button,
  `--sub medhigh` on the command line, listed by `preset tune`.
- Auto-Tune's frame-generation hint and quick targets follow the method and multiplier actually in use.

### fine-tuner, smarter Auto-Tune, frame generation (2026-12-05)

- **Fine-tuner:** 13 areas (lighting, shadows, clouds, fog, god rays and bloom, view distance, foliage, water, reflections, effects,
  textures, post-processing, materials) with ordered levels, layered on any ladder preset. A sub-level moves every area one step:
  "Potato+ · Low", "Potato+" (as designed), "Potato+ · High". Areas can also be set one by one. The Presets page has a Fine-tune panel
  with an fps estimate; the command line has `preset tune <id>` and `--sub low|high` / `--dim shadows=low` on show, diff and apply.
  Data: `core/data/tuning.toml`, checked against the catalog (and so the game binary) by the tests.
- **10 extra tweaks** outside presets and areas (FSR sharpening, cloud shadows, foliage LOD reach, adaptive shadow rays, …).
- **Auto-Tune refines through the fine-tuner:** after picking the preset it raises one area or adds one nicer tweak at a time,
  best look per cost first. If even the cheapest preset misses, it looks for savings instead (cheaper tweaks, then lower areas).
- **Bad launches are captured again:** a run far slower (1.6x) than an earlier run of settings that cost at least as much is treated
  as a bad launch, not a result. On the owner's laptop the same Potato settings measured 94 and 43 fps on two launches; GPU power
  (1.6 vs 1.0 fps per watt) points at frame generation not starting on the slow one. Estimates also leave such captures out and say so.
- **Frame-generation goal:** the Auto-Tune page explains that MangoHud counts generated frames and offers quick targets (60, or
  80/90/120 with frame generation, about 40/45/60 rendered).
- Catalog: AMD's FSR frame-generation switches (`r.FidelityFX.FI.Enabled`, `AllowAsyncWorkloads`, `UIMode`, `OverrideSwapChainDX12`)
  and `r.FidelityFX.FSR.AdjustMipBias`, from AMD's FSR Unreal plugin guide.

### after the owner's first measured session (2026-12-05)

- **Fixed: the estimates were far too optimistic.** FO predicted ~79 fps for Low+ on the owner's RTX 3050 Laptop; it measured 24 fps, with
  1,115 of 1,450 frames over 33 ms. Potato measured 94. The cost table now uses the measured ratio between presets, and the resolution
  effect is smaller (exponent 0.7 → 0.5), because ASA's heaviest work hardly shrinks with resolution.
- **Estimates now come from your own captures.** FO matches each capture to the preset that was applied when it was taken. Measured presets
  show your median fps; the rest are scaled from them. The Overview and `recommend` mark each number as measured, scaled or table.
- **Low+ rebuilt:** Low menu groups with Medium textures, effects and post-processing, clouds, fog, god rays and SSAO, with Lumen GI forced off.
  The old Low+ left every group on Medium with Lumen on. Captures of the old version are ignored for the new one.
- **New Potato+ preset:** Potato with clouds, volumetric fog and god rays back, for 4 GB cards. It is the new 60 fps pick on the owner's laptop.
- The Overview now notes when frame generation is on in the game menu (MangoHud's fps then counts generated frames), and when FSR is on Ultra
  Performance.

### Earlier changes
#### Added
- **`fidelity-optimizer`, the GUI-first FO app** (`app/`, Rust + iced 0.14; decision D-015). Run it with no arguments for the GUI; every
  feature is also a CLI subcommand.
  - **Overview:** detected GPU, VRAM, CPU, RAM and power; the game build; a recommended starting preset with per-preset FPS estimates at your
    resolution with upscaling; insights from your current files (for example FSR Ultra Performance, frame generation, V-Sync, textures above Medium on 4 GB).
  - **Presets:** a ladder of Potato, Low, Low+, Medium, High, Epic, Ultra+ and Cinematic, plus Competitive clarity and Battery saver. VRAM caps
    for 4, 6 and 8 GB cards. NVIDIA-only keys are skipped on other GPUs.
  - **Settings editor:** 297 Engine.ini and menu settings in 14 categories, each with cost, VRAM and look ratings, an evidence label, notes
    and warnings; search and filters for advanced and changed settings. Values are validated.
  - **All console variables:** every cvar name compiled into your `ArkAscended.exe` (about 7,300), scanned locally and cached. Any of them can be added.
  - **Launch & Proton:** a launch-options builder with verified game arguments, Proton/NVIDIA/AMD environment variables and wrappers. It reads
    Steam's current options (read-only) and flags known myths (`-useallavailablecores`, `-forcenovsync`, `DXVK_ASYNC`, …) with one-click removal.
  - **Benchmark:** writes FO's MangoHud config. For each run it shows average, 1% and 0.1% lows, frame-time spread, stutter count and VRAM p99,
    plus a frame-time chart overlaid on a baseline.
  - **Hands-free captures:** MangoHud's `autostart_log` starts a capture by itself a set time after ARK starts (Benchmark page, or
    `bench setup --autostart N`). A desktop notification fires when a capture ends. Auto-Tune can relaunch ARK through Steam for the next run.
    App preferences (capture length, delays, the Auto-Tune goal) persist in `~/.local/state/fidelity-optimizer/gui.toml`.
  - **Your presets:** save the current draft under a name (Presets page, or `preset save NAME` for what is applied). Presets are plain
    TOML files you can share; every load is checked against the allowlist, so a shared file cannot slip in non-graphics keys.
  - **Drift detection:** when the game menu, a hand edit or ARK rewriting its files changes a value FO set, the Overview names it
    and offers a one-click Re-apply; the sidebar shows the count.
  - **`-ExecCmds` from your settings:** one click turns FO's Engine.ini settings into startup console commands. This is a backup route if ARK
    ignores or rewrites Engine.ini.
  - **Auto-Tune:** set an FPS target, a 1% low ratio and a VRAM limit. It binary-searches the preset ladder over real captures, then refines
    single menu groups, and applies the best passing result.
  - **Backups & history:** every applied key with the value it replaced; one-click revert all; restore any backup.
  - Safety: refuses to write while ARK runs; review before every write; GameUserSettings.ini writes are limited to an allowlist; atomic writes;
    private backups; a full revert is byte-identical.
- Research: `research/SETTINGS_CATALOG.md` (generated from the catalog), `research/LINUX_PROTON.md` (ProtonDB analysis of 99 ASA reports,
  launch-option myths), `research/HARDWARE_AND_PRESETS.md` (recommendation model, presets, Auto-Tune).
- Tests check every catalog cvar and launch argument against the local game binary, including that the myths are really absent.
- Catalog batch 2: 36 more Engine.ini settings (TSR history and anti-flicker, Lumen screen traces, radiosity, the global distance field and
  surface cache, SSR/SSAO detail, sun shadow range, CSM resolution, dropping unused mips, Niagara quality, PSO precache strategy,
  pipeline-cache batch sizes, the GC interval, streaming time limits), all verified present in build 26821536.
- Catalog batch 2, outside Engine.ini:
  - 13 GameUserSettings keys found in a real ASA file: foliage interaction distance, the dynamic resolution target, DLSS, frame-gen and
    low-latency menu values (mappings marked unconfirmed), HDR paper white, peak and UI brightness, and the torpor overlay.
  - 8 launch switches: `-preferNvidia`, `-preferAMD`, `-preferIntel`, `-noraytracing`, `-NOSCREENMESSAGES`, plus `-NOVERIFYGC`,
    `-forcelogflush` and `-gpucrashdebugging` marked as myths or debug switches.
  - 8 Proton/vkd3d-proton variables from their READMEs: the vkd3d frame cap, present mode, GPU index and cache path; the fsync/esync and
    Vulkan OPWR troubleshooting switches; `WINE_CPU_TOPOLOGY`, with a one-click "performance cores only" value detected from sysfs on
    Intel hybrid CPUs.
- New test: every GameUserSettings key in the catalog exists in the game binary (reflected property names, or UTF-16 for `[Startup]`).
- Fixed: records from another ARK install no longer show as "changed since"; the sidebar says when the applied record belongs to another install.
- `fo`, the FO companion tool in Rust (`tools/fo/`, decision D-014): hardware detection and memory-tier suggestion, ASA install discovery,
  profile recommendation, Engine.ini profile apply/diff/revert/status with backups and exact restore, MangoHud/nvidia-smi benchmark setup,
  logging, summary and noise-aware A/B comparison, cvar-name verification against `ArkAscended.exe`.
- `profiles/4gb-starter.ini`: first provisional 4 GB profile (3 settings, not benchmarked).
#### Changed
- D-013 (Engine.ini track) accepted; D-001 amended by D-014; D-015 makes the GUI app the companion tool and supersedes `tools/fo`.

## [0.0.0] - 2026-12-05: FO-00 Research & Feasibility
### Added
- Repository foundation: docs/, research/, specifications/, benchmarks/, devkit/, planning/, tools/.
- Technical feasibility report with category 1–5 classification of every proposed feature (docs/TECHNICAL_FEASIBILITY.md).
- Verified survey of existing ASA optimization projects (research/EXISTING_MODS.md).
- DevKit capability research (research/DEVKIT_CAPABILITIES.md) and local install inspection (research/LOCAL_INSTALL_INSPECTION.md).
- `tools/verify_cvars.sh`: cvar-registration check against `ArkAscended.exe`; report for build 26821536 (131/133 registered).
- ASA-specific `ark.*` cvar inventory (research/data/ARK_CVARS.md).
- Research tooling evaluation, including uesave-rs (GVAS round-trip verified on ASA mod saves), ooz/pyooz/ooz-rs, CUE4Parse/FModel (research/TOOLING.md).
- Module specifications, two-axis profile model (values intentionally TBD), benchmarking methodology, roadmap FO-00→FO-07, risks, decisions, FO-01 task list.

### Not included
- No mod implementation and no benchmark results (by design: FO-00 is research only).
