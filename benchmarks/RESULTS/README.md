# Benchmark Results

One Markdown record per (date, scenario, profile), named `<YYYY-MM-DD>_<scenario>_<profile>.md`, using the template in docs/BENCHMARKING.md §5.
Raw logs (MangoHud CSV, nvidia-smi CSV) go in a sibling folder of the same name, compressed if large.

**Empty by design at the end of FO-00.** No results have been measured yet.

## Records from players

Players send runs with Arktimizer's **Share this run** (GitHub issues labelled `benchmark`). Each issue carries a `report.md`
(system, settings measured, results) and the MangoHud CSV with its `.fo.toml` details. To file one: copy the issue's three sections into a
record named as above (scenario `P` for player-chosen spots, with the spot from the form's "Where and how you tested"), put the CSV and
details in the sibling folder, and link the issue in the record's `raw logs:` line. Credit the player by their GitHub name.
