# Arktimizer app (`arktimizer`)

A graphics-settings editor for ARK: Survival Ascended that goes beyond the in-game menu. It offers presets from bare bones to cinematic,
302 documented Engine.ini and menu settings, 37 launch arguments, 30 Linux variables, every console variable in your copy of the game, a Linux/Proton launch-option
builder, MangoHud benchmarking and Auto-Tune. It is built in Rust with [iced](https://github.com/iced-rs/iced) and is GUI first; every feature
also works from the command line. Decision record: D-015.

It runs **only outside the game**: there is no injection, no hooks and no changes to the game binary, so BattlEye has nothing to see.
It writes only `Engine.ini` and allowlisted graphics keys in `GameUserSettings.ini`, and only after you review the changes.

```sh
cargo build --release --manifest-path app/Cargo.toml
app/target/release/arktimizer          # opens the GUI
```

## Pages

| Page | What it is for |
|---|---|
| Overview | Your hardware, the game build, a recommended starting preset with FPS estimates (your own captures where you have them, marked measured or scaled), tips based on your current settings, and a warning with Re-apply when Arktimizer's values were changed after applying |
| Presets | A fine-tuner (sub-levels Low/Medium/Med-High/High and 13 areas such as shadows, clouds and fog, on top of any ladder preset), your own saved presets (shareable files), plus Potato → **Potato+** → Low → **Low+** (4 GB) → Medium → High → Epic → Ultra+ → Cinematic, plus Competitive clarity and Battery saver. VRAM caps are applied automatically. |
| Settings editor | 14 categories. Each setting shows its cost, VRAM and look impact, the evidence behind it, and the value in your files. Changes go to a draft first. |
| All console variables | Every cvar name in your `ArkAscended.exe`, scanned on your machine. Add any of them to the draft. |
| Launch & Proton | Builds the Steam launch line: verified arguments, Proton/NVIDIA/AMD variables, wrappers. Flags myths and removes them with one click. Can turn Arktimizer's Engine.ini settings into `-ExecCmds`. |
| Benchmark | Writes Arktimizer's MangoHud config (hotkey or automatic start after a delay, notification when done); shows average, 1%/0.1% lows, stutters, VRAM p99 and a frame-time chart against a baseline |
| Frame generation | Pick a method (the game's FSR or DLSS, or Lossless Scaling via lsfg-vk, OpenFG, FrameFlux) and a multiplier up to 10x. Layers are started by Arktimizer's launch wrapper, so you paste one launch option once. |
| Auto-Tune | Set an FPS target (frame-generation aware), a 1% low ratio and a VRAM limit. Arktimizer searches the presets, then fine-tunes areas and tweaks, re-captures launches that look broken, and keeps the best-looking settings that hold the goal. |
| Backups & history | What Arktimizer changed and the value it replaced; revert everything or restore any backup |

**Sharing:** "Share this run" (Benchmark), "Share" on a saved preset (Presets) and "Report a problem" (sidebar) write a report folder
and open a pre-filled GitHub issue; nothing is sent until the player submits it. See CONTRIBUTING.md.

## Command line

```sh
arktimizer detect                  # GPU, VRAM, CPU, RAM, power
arktimizer game                    # install, build, config paths, current menu levels
arktimizer recommend [--native]    # starting preset (estimates at your resolution with DLSS/FSR Balanced)
arktimizer preset list|show|diff|apply <id or saved name>
arktimizer preset save "My preset"   # save what is applied now
arktimizer preset tune potatoplus     # fine-tune areas and levels for a preset
arktimizer preset apply potatoplus --sub high --dim lighting=off
arktimizer catalog [search] [--category shadows] [--markdown]
arktimizer set r.VolumetricCloud.ViewRaySampleMaxCount 200
arktimizer unset <key> | status | revert
arktimizer bench setup|log|summary|compare
arktimizer cvars verify|list [filter]
arktimizer gui --page editor --category atmosphere   # open on a page
arktimizer share bench [capture.csv]   # share a benchmark run (default: the newest) as a pre-filled GitHub issue
arktimizer share preset "My preset"    # share one of your saved presets
arktimizer share bug [--print]         # report a problem with your system filled in; --print gives the link instead
```

## Safety

- Refuses to write while ARK is running (the game rewrites its ini files on exit).
- One transaction per apply. Arktimizer reverts its previous plan in memory, applies the new plan, and writes each file once, atomically, keeping permissions.
- Backups go to `~/.local/state/arktimizer/backups` (folder 0700, files 0600). The first copy, `*.original.bak`, is never deleted;
  Arktimizer keeps the last 30 per file. A full revert gives byte-identical files.
- In `GameUserSettings.ini` Arktimizer touches only allowlisted graphics keys. Server history, passwords and keybindings are never read out or changed.
- Steam's files are never edited: Arktimizer builds the launch line for you to paste.

## Layout

| Path | Contents |
|---|---|
| `core/data/*.toml` | The catalog (`engine`, `gus`, `launch`, `env`), presets and VRAM caps, the GPU score table |
| `core/src/` | Catalog, presets, the plan/apply/revert transaction, ini parser, Steam VDF and launch line, MangoHud, GPU table and recommendation, Auto-Tune state machine, `share.rs` (reports for GitHub issues) |
| `arktimizer/src/gui/` | iced app: `mod.rs` (state and update), `style.rs`, `widgets.rs`, `chart.rs`, `pages/` |
| `arktimizer/src/cli.rs` | Command line |
| `arktimizer/build.rs` | Windows only: embeds the icon and version details into the exe |
| `packaging/` | Desktop entry, Windows icon, `make-appimage.sh`, the READMEs shipped in release zips |

Install for your user with a menu entry and icon:

```sh
install -Dm755 app/target/release/arktimizer ~/.local/bin/arktimizer
install -Dm644 assets/arktimizer-icon-256.png ~/.local/share/icons/hicolor/256x256/apps/arktimizer.png
install -Dm644 app/packaging/arktimizer.desktop ~/.local/share/applications/arktimizer.desktop
```

Release builds (AppImage, Windows exe) come from CI: `packaging/make-appimage.sh` builds the AppImage locally, see docs/RELEASING.md.

`cargo test` runs 46 tests. Those that need a local ASA install check every catalog cvar, menu key and launch argument against `ArkAscended.exe`.
