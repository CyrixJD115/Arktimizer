<p align="center"><img src="assets/arktimizer-banner.png" alt="Arktimizer" width="720"></p>

# Arktimizer

*Graphics tuning for ARK: Survival Ascended: presets, a fine-tuner, benchmarks, Auto-Tune and frame generation. Linux first.*

**Unofficial fan project. Not affiliated with or endorsed by Studio Wildcard.** ARK: Survival Ascended and its assets belong to
Studio Wildcard; no game content is included here.

Arktimizer edits ASA's graphics settings beyond what the in-game menu offers, and checks the result:

- **Presets** from Potato to Cinematic, with VRAM caps for 4 GB cards, and a **fine-tuner** with 13 areas (shadows, clouds, fog,
  lighting, view distance, water…) and sub-levels Low, Medium, Med-High and High.
- **Settings editor** for 302 documented Engine.ini and menu settings, each with cost, VRAM and look ratings and its evidence, plus
  every console variable compiled into your copy of the game.
- **Frame generation:** the game's own FSR or DLSS, or on Linux Lossless Scaling (lsfg-vk), OpenFG and FrameFlux, with a 1x–10x
  multiplier and a launch wrapper so you paste one launch option once. OpenFG and FrameFlux install in one click (or
  `arktimizer layers install openfg|frameflux`).
- **Benchmarks** with MangoHud: average, 1% and 0.1% lows, frame times, VRAM, and what each run measured (settings, frame generation,
  CPU, GPU, driver, temperatures, power).
- **Auto-Tune:** picks a preset, fine-tunes it and re-captures broken launches until your frame-rate goal holds.
- **Launch & Proton builder** for 37 verified launch arguments and 30 Linux variables, flagging the popular myths that do nothing.

It runs only while the game is closed, shows every change for review before writing it, and can undo everything.

Formerly called *Fidelity Optimizer (FO)*; older planning documents use that name.

## Get started
**Download** from [GitHub Releases](https://github.com/CyrixJD115/Arktimizer/releases/latest) or [Nexus Mods](https://www.nexusmods.com/asksurvivalevolved/mods/24):

| | File | |
|---|---|---|
| **Linux** (supported) | `Arktimizer-<version>-x86_64.AppImage` | Any desktop distro and Steam Deck. Make it executable (`chmod +x`, or Properties > "Allow executing"), then run it. |
| Windows (**experimental**) | `Arktimizer-<version>-windows-x64-EXPERIMENTAL.exe` | Portable. Builds and starts, but not yet tested against ARK on real Windows. No MangoHud benchmarks or Linux frame-generation layers. |

Benchmarks need MangoHud. Arktimizer writes settings only while the game is closed. Add `--help` for the command line.

**Build from source** (Rust, stable):
```sh
cargo build --release --manifest-path app/Cargo.toml
app/target/release/arktimizer          # GUI
app/target/release/arktimizer --help   # the same features from the command line
```
See [app/README.md](app/README.md) for the pages, the command line and installing a menu entry.

Research behind it: [SETTINGS_CATALOG](research/SETTINGS_CATALOG.md), [LINUX_PROTON](research/LINUX_PROTON.md), [FRAME_GENERATION](research/FRAME_GENERATION.md),
[HARDWARE_AND_PRESETS](research/HARDWARE_AND_PRESETS.md).

## Repository map
| Path | Contents |
|---|---|
| `prompt.txt` | Master project specification |
| `docs/` | Overview, architecture, feasibility, compatibility, roadmap, benchmarking, philosophy, limitations |
| `research/` | DevKit capabilities, existing mods, engine systems, textures, lighting, Nanite, NVIDIA, tooling, references, local inspection; `data/` holds generated evidence |
| `specifications/` | Design specs from the DevKit-mod phase (FO-Core, FO-Textures, FO-Environment, FO-Visuals, FO-Profiles), asset pipeline |
| `benchmarks/` | Baseline, test scenarios, results and screenshots (empty until FO-01) |
| `devkit/` | DevKit setup notes |
| `planning/` | Tasks and experiments, risks, milestones, decisions |
| `app/` | **Arktimizer** (Rust + iced, GUI first): `core/` (settings catalog, presets, fine-tuner, benchmarks, Auto-Tune, frame generation) and `arktimizer/` (GUI and CLI) |
| `assets/` | Logo and banner |
| `.github/` | CI and the release pipeline (GitHub release, then Nexus Mods), issue forms for shared benchmarks, presets and bugs |
| `tools/fo/` | The earlier CLI tool, superseded by `app/` (D-015) |
| `profiles/` | Profiles (`provisional` until benchmarked) |
| `tools/` | cvar candidate list; `bench/` MangoHud config (plus the original shell/Python scripts the app replaces) |

## Project history
The project started as research for an ASA DevKit mod (FO-00): conventional mods can apply console variables at runtime but cannot
replace vanilla textures or meshes or ship native code. The research is in [docs/TECHNICAL_FEASIBILITY.md](docs/TECHNICAL_FEASIBILITY.md);
the settings tool grew out of it.

## Contributing
The most valuable help is **data from GPUs other than the developer's**, and it takes two clicks: Benchmark page > **Share this run**,
or Presets > **Share**, or **Report a problem** in the sidebar. Arktimizer fills in a GitHub issue for you to read and submit; it never
sends anything by itself. Details, privacy and code contributions: [CONTRIBUTING.md](CONTRIBUTING.md). Releases: [docs/RELEASING.md](docs/RELEASING.md).

## License
[GNU GPL v3](LICENSE). ARK: Survival Ascended and its assets belong to Studio Wildcard, and no game content is included here.
Lossless Scaling, lsfg-vk, OpenFG, FrameFlux and MangoHud are separate projects under their own licenses; Arktimizer does not include them.
