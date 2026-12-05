# Test Session 01: "Keep the look, find the cost"

**Goal:** decide what "good-looking" means for you, measure it on the 4 GB laptop, then test optimizations that keep fog, god rays, clouds and
lighting **present** but cheaper. No mod or DevKit needed. Everything here is typed into the in-game console and resets when you restart the game.

**Time:** about 1.5–2 hours. You can stop after any step; each step stands on its own.

---

## 0. One-time setup (5 min)

Build the companion tool once: `cargo build --release --manifest-path tools/fo/Cargo.toml`, and use `tools/fo/target/release/fo`
(below just `fo`). `fo detect` should report your RTX 3050 Laptop GPU on AC power. `fo bench setup` prints the launch option below.

1. Steam → ARK: Survival Ascended → Properties → Launch Options (keep anything already there and add this before `%command%`):
   ```
   MANGOHUD_CONFIGFILE="/home/cyrixjd115/Dev/Dev/Coding_Projects/ARK Fidelity Optimizer/tools/bench/MangoHud-FO.conf" mangohud %command%
   ```
2. Laptop on AC power. Close the browser and other heavy apps.
3. In a terminal, before launching the game (leave it running until you quit):
   ```
   cd "/home/cyrixjd115/Dev/Dev/Coding_Projects/ARK Fidelity Optimizer"
   fo bench log session01
   ```
4. In-game graphics menu for all test runs: **V-Sync off**, **frame generation off** (frame-gen results get measured separately later).

**Capturing a run:** stand still at the test spot, don't touch mouse or keys, press **Left Shift + F2**. MangoHud records 60 s and stops by itself
(the log lands in `benchmarks/RESULTS/raw/`). Wait about 10 s between runs. Do **3 runs per test**.
**Screenshot** each test (Steam F12) from the same spot for visual comparison.

## 1. Pick your "target look" (15 min)

Single-player, The Island. Choose the settings you'd *like* to play at: the look you don't consider "shit". A reasonable starting point:
- Overall around **Medium**, with **Global Illumination = Medium** (1), which in UE 5.8 should be **Lumen Lite**, the cheaper GI.
  ASA says it's "enabled with select PC graphics settings", so check that the lighting actually changes.
- Volumetric fog and clouds **on**.
- Upscaler: you have an RTX card, so **try DLSS Super Resolution** (Quality or Balanced) instead of FSR at 50%. DLSS often looks clearly better at the
  same internal resolution. Compare both if the menu allows.

Write down every menu setting (or copy the `[ScalabilityGroups]` block from GameUserSettings.ini **without** the server/password lines).

## 2. Record the game's current values (10 min)

Open the console. Typing a cvar name **alone** prints its current value. Record these at your target settings:
```
r.Streaming.PoolSize
r.Streaming.LimitPoolSizeToVRAM
r.Streaming.MaxEffectiveScreenSize
r.VolumetricFog.GridPixelSize
r.VolumetricFog.GridSizeZ
r.VolumetricCloud.ViewRaySampleMaxCount
r.LightShaftQuality
r.Shadow.Virtual.ResolutionLodBiasDirectional
r.Shadow.Virtual.MaxPhysicalPages
r.Nanite.MaxPixelsPerEdge
foliage.MaxTrianglesToRender
ark.VertexCountScaling
ark.DesiredVertexCount
```
If a command says unknown or does nothing, write that down too. That's real data (E-03).

## 3. Baseline at the target look (10 min)

Pick **one** spot in dense jungle (scenario A). Note your coordinates (`ccc` in console) so you can come back.
3 runs (Shift+F2) plus one screenshot. **This is the number everything else is compared to.**

## 4. Texture pool (the stutter/VRAM test) (25 min)

For each value: type the command, wait 30 s for streaming to settle, then 3 runs plus a screenshot.
```
r.Streaming.PoolSize 1000
r.Streaming.PoolSize 1400
r.Streaming.PoolSize 1800
r.Streaming.PoolSize 2200
```
Then type the original value from step 2 to restore it.
What to look for: VRAM near 4.0 GB plus bad 0.1% lows means oversubscription. A blurry ground or creature means the pool is too small.

**Don't use** `r.Streaming.FullyLoadUsedTextures 1`, a negative `r.Streaming.MipBias`, `r.Streaming.Boost` above 1, or `PoolSize 0`.
These are in your console history, and on 4 GB they make VRAM pressure worse.

## 5. Keep fog and god rays, make them cheaper (20 min)

Let **F** = your recorded `GridPixelSize` and **Z** = your recorded `GridSizeZ`.
```
r.VolumetricFog.GridPixelSize <2×F>      (e.g. 8 → 16)
```
3 runs plus a screenshot. Then add:
```
r.VolumetricFog.GridSizeZ <Z/2>          (e.g. 128 → 64)
```
3 runs plus a screenshot. Compare the screenshots: are the fog and the god rays through the trees still there? Do they look soft or blocky?
Restore both values afterward.

## 6. Clouds cheaper, not removed (15 min)

Go somewhere with open sky (scenario C), do a baseline (3 runs), then:
```
r.VolumetricCloud.ViewRaySampleMaxCount <half of recorded value>
```
3 runs plus a screenshot. Then restore.

## 6b. Does ASA read Engine.ini at all? (10 min, decides the whole Engine.ini track: E-15)

Quit the game. In a terminal: `fo ini apply 4gb-starter`. Launch, open the console, and type `r.VolumetricFog.GridSizeZ`.
- It prints **64**: ASA honors Engine.ini. Do 3 runs plus a screenshot at the jungle spot (that's the starter profile's benchmark).
- It prints something else: ASA ignores or overrides it. Write that down; it's an important result.

After quitting, `fo ini status` shows whether the game rewrote the file. Then `fo ini revert` (game closed) before step 7.

## 7. What does Lumen Lite cost? (15 min)

Back at the jungle spot: switch Global Illumination **Medium → Low** in the menu, 3 runs plus a screenshot, then switch back.
That tells us exactly what the nicer lighting costs on your card.

---

## After the session

Summarize each test's 3 logs, and compare each test with its baseline:
```
fo bench summary benchmarks/RESULTS/raw/<the 3 baseline files>.csv --gpu benchmarks/RESULTS/raw/<stamp>_session01_gpu.csv
fo bench compare --base <3 baseline csv> --test <3 test csv>      # says better / worse / within noise for each metric
```
Or just tell me where the files are and I'll analyze them all and write the result records.

**Keep a short note per test** (what you typed, what you saw). Your eye is half the measurement: "god rays look worse" counts as data.
