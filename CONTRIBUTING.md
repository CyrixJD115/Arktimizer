# Contributing to Arktimizer

Thanks for helping. Arktimizer is only as good as its evidence: every preset, estimate and "this setting costs X" should come from a
measurement on real hardware. The developer has one laptop (RTX 3050, 4 GB). **Your machine is the data this project is missing.**

## The quickest ways to help (no coding)

| You have | In Arktimizer | From a terminal | What it becomes |
|---|---|---|---|
| **A benchmark run** | Benchmark page > pick a run > **Share this run** | `arktimizer share bench [capture.csv]` | A result record in `benchmarks/RESULTS/`, measured FPS for your GPU class, better presets and Auto-Tune estimates |
| **A preset you like** | Presets page > Your presets > **Share** | `arktimizer share preset "My preset"` | A candidate built-in preset or fine-tuning level, credited to you |
| **A problem** | Sidebar > **Report a problem** | `arktimizer share bug` | A bug report with your system details already filled in |

You need a free GitHub account to submit. No account? Open `report.md` from the folder Arktimizer makes and paste it into the
**Posts** or **Bugs** tab on the [Nexus Mods page](https://www.nexusmods.com/asksurvivalevolved/mods/24); the developer copies it over.

### How Share works

Arktimizer never uploads anything by itself. When you press Share it:

1. **Writes a folder** (`~/.local/state/arktimizer/share/<time>-<kind>/`, on Windows `%LOCALAPPDATA%\arktimizer\share\…`) holding
   `report.md` (everything it will say, readable), the files worth attaching, and `open-this-link.txt`.
2. **Opens that folder** and a **pre-filled GitHub issue** in your browser, using the forms in `.github/ISSUE_TEMPLATE/`.
3. **You read it, drag the files in and press Submit.** Until then nothing has left your computer. Close the tab to cancel.

**What a report contains:** Arktimizer's version and build, your OS and kernel, GPU, VRAM, driver, CPU, RAM, laptop or desktop, the
ARK build, and for a benchmark the results (average, 1% and 0.1% lows, stutters, VRAM, GPU load and power) and the graphics settings
the run measured (preset, fine-tuning, frame generation, upscaler, resolution, graphics launch variables).

**What it never contains:** server names or history, passwords, player or tribe names, console history, or your home folder (Arktimizer
replaces it with `~`, which also hides your user name). The capture details and preset files only ever hold graphics keys; that is
enforced in code (`Plan::check`, `capture.rs`). Still, read it before you submit: it is going to be public.

### Making a benchmark worth sharing

The Benchmark page walks you through it; the full method is [docs/BENCHMARKING.md](docs/BENCHMARKING.md). What matters most:

- **Same spot, same time of day, same weather, same direction** for every run you compare. Only the settings should change.
- **Three runs** of each setting if you can (the app shows the noise threshold; one run is still useful, three are firm).
- Say where you tested in the form ("The Island, my base, noon, standing still"), so others can repeat it.
- A **before and after** pair (your own settings, then an Arktimizer preset) is the most useful submission there is.

## What happens to what you send

Maintainers work through issues by label:

| Label | What we do |
|---|---|
| `benchmark` | Turn `report.md` into a record `benchmarks/RESULTS/<date>_<scenario>_<profile>.md` ([template](docs/BENCHMARKING.md)), keep the CSV in the sibling folder, and use the numbers for the GPU table (`app/core/data/gpus.toml`) and the presets' estimates. Presets stop being *provisional* once records back them (D-011). |
| `preset` | Load it (`arktimizer preset apply "<name>"` after dropping the file into the presets folder), benchmark it, and if it beats what ships, fold it into `app/core/data/presets.toml` or `tuning.toml` with credit in the CHANGELOG. |
| `bug` | Reproduce, fix, and link the fix in the issue. Windows reports are especially welcome while that build is experimental. |

The issue is closed with a link to the commit that used it.

## Contributing code

```sh
cargo build --manifest-path app/Cargo.toml
cargo test --manifest-path app/Cargo.toml                       # 46 tests; those needing an ARK install skip without one
cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings   # CI runs this too
app/target/debug/arktimizer gui --page bench --screenshot /tmp/bench.png  # check a UI change without clicking around
```

Layout and pages: [app/README.md](app/README.md). Architecture: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

1. Branch from `main`, keep commits small and focused.
2. Add a CHANGELOG entry at the top, under a heading that says what changed: `## Unreleased: <what> (<date>)`.
   Record design decisions in `planning/DECISIONS.md`.
3. Open a pull request. CI (`.github/workflows/ci.yml`) runs clippy and tests and builds the AppImage and the Windows exe; the builds are
   downloadable from the run for testing.
4. Linux is the supported platform. Windows changes are welcome but must not break Linux; say how you tested them.

Releases are made by the maintainer from a tag: [docs/RELEASING.md](docs/RELEASING.md).

## Ground rules

From the project brief §11. They keep the claims honest:

1. **Research before implementation.** Open an issue or update `research/` before proposing a profile change.
2. **Verify ASA-specific behavior.** Generic UE5 advice is a hypothesis until it is measured in ASA.
3. **Never invent console variables.** Every cvar must pass `arktimizer cvars verify` on the current game build. Add new candidates to
   `tools/cvar_candidates.txt`.
4. **No performance claims without a result record** (`benchmarks/RESULTS/`). No percentages without records.
5. **Never commit user data.** No `GameUserSettings.ini`, `PrimalConsole.ini`, saves, or logs containing server addresses, passwords or
   player names. Redact before sharing (the Share buttons do this for you).
6. **No third-party code or assets** in this repository. Research tools are referenced, not vendored (research/TOOLING.md).
7. **Separate proven from experimental.** Profile rows without benchmark evidence are marked Experimental.
8. **Record decisions** in `planning/DECISIONS.md` and changes in `CHANGELOG.md`.

## Commit style

Small, focused commits. Reference task or experiment IDs where there is one (`E-12: pool sweep results, scenario A`).
