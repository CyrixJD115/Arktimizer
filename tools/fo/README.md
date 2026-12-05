> **Superseded by [`app/`](../../app/README.md) (`fidelity-optimizer`, D-015).** This crate is kept for reference only. The app covers
> every command here, uses its own state file, and adds the GUI, presets, the menu-settings editor and Auto-Tune.

# `fo`: Fidelity Optimizer companion tool

Rust, Linux + Proton first. Decision D-014. It runs **only outside the game**: no injection, no hooks, no changes to the game binary.

```sh
cargo build --release --manifest-path tools/fo/Cargo.toml
alias fo="$PWD/tools/fo/target/release/fo"
```

| Command | What it does |
|---|---|
| `fo detect` | GPU, VRAM, driver, CPU, RAM, laptop power state → FO memory tier |
| `fo game` | ASA install, Steam build (vs FO's evidence build), Engine.ini path, running or not, current graphics menu settings |
| `fo recommend [--perf entry\|performance\|balanced\|high-fidelity]` | Profile for this machine; measured profiles win over provisional ones |
| `fo profile list` / `show <name>` | Built-in profiles and why each setting is there |
| `fo ini status` | Engine.ini `[SystemSettings]`, the applied FO profile, and whether the game rewrote FO's values |
| `fo ini diff <profile>` | Preview, writes nothing |
| `fo ini apply <profile>` | Verify cvar names against `ArkAscended.exe`, back up, apply |
| `fo ini revert` | Restore every previous value exactly (values you changed since are left alone) |
| `fo bench setup` | MangoHud launch option for benchmark runs |
| `fo bench log <label>` | nvidia-smi VRAM / clocks / power / temperature log, 500 ms, until Ctrl+C |
| `fo bench summary <csv…> [--gpu <csv>]` | Avg FPS, 1 % / 0.1 % lows, frame-time stdev, hitches, VRAM; spread across runs |
| `fo bench compare --base <csv…> --test <csv…>` | Better / worse / within noise for each metric |
| `fo cvars verify [--exe] [--list \| --profile]` | Which cvar names are compiled into the game build (not proof they work) |

`<profile>` is a built-in name or a path to a `.ini` profile file. Global `--game-dir DIR` (or `$FO_GAME_DIR`) overrides Steam discovery.

## Safety
- Refuses to write while ASA is running.
- Backs up Engine.ini before every write to `~/.local/state/fidelity-optimizer/backups/` (`Engine.ini.original.bak` = before FO ever touched it; never pruned).
- Touches only the profile's keys in `[SystemSettings]`. Everything else in the file is preserved byte-for-byte (CRLF, encoding, comments).
- Never writes `sg.*` menu settings (D-005). Reads only allowlisted graphics keys from `GameUserSettings.ini`; never reads `PrimalConsole.ini`.

## Profiles
`profiles/*.ini` are compiled in. Format: `; key: value` header (`name`, `memory_tier`, `perf_tier`, `status`, `summary`), then `[SystemSettings]`
with one cvar per line; a comment line directly above a cvar explains it. `status: measured` only when every value has a benchmark record (D-011).

## Tests
`cargo test --manifest-path tools/fo/Cargo.toml`. The ports were checked against `verify_cvars.sh` (identical table, build 26821536) and
`summarize.py` (identical metrics).
