# Contributing to Arktimizer

Thanks for helping. Arktimizer's value comes from **evidence**, so contributions are held to these rules (from the project brief §11):

1. **Research before implementation.** Open an issue or update `research/` before proposing a profile change.
2. **Verify ASA-specific behavior.** Generic UE5 advice is a hypothesis until it is measured in ASA.
3. **Never invent console variables.** Every cvar must pass `fo cvars verify` (or `tools/verify_cvars.sh`) on the current game build. Add new candidates to `tools/cvar_candidates.txt`.
4. **No performance claims without a result record** (`benchmarks/RESULTS/`, template in docs/BENCHMARKING.md §5). No percentages without records.
5. **Never commit user data.** No `GameUserSettings.ini`, `PrimalConsole.ini`, saves, or logs containing server addresses, passwords, or player names. Redact before sharing.
6. **No third-party code or assets** in this repository. Research tools are referenced, not vendored (research/TOOLING.md).
7. **Separate proven from experimental.** Profile rows without benchmark evidence are marked Experimental.
8. **Record decisions** in `planning/DECISIONS.md` and changes in `CHANGELOG.md`.

## Submitting benchmark data (most wanted)
- Follow docs/BENCHMARKING.md exactly. Include GPU model, VRAM, laptop/desktop, TGP, driver, OS/Proton, game build, and settings.
- Attach raw logs (MangoHud/CapFrameX CSV and nvidia-smi or GPU-Z log).
- Baseline and Arktimizer runs must use the same save, viewpoint, weather, and build.

## Commit style
Small, focused commits. Reference task or experiment IDs (e.g. `E-12: pool sweep results, scenario A`).
