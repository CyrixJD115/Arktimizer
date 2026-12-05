# Benchmark tools (Linux / Proton)

> `fo bench setup | log | summary | compare` (tools/fo/) replaces `gpu_log.sh` and `summarize.py`, with identical metrics. The scripts stay as references.

| File | What it does |
|---|---|
| `MangoHud-FO.conf` | MangoHud 0.8 config: small overlay; **Shift_L+F2** starts a 60 s per-frame log into `benchmarks/RESULTS/raw/`. Does not touch your global MangoHud config. |
| `gpu_log.sh <label>` | Logs nvidia-smi VRAM / util / clocks / power / temp / throttle reasons every 500 ms until Ctrl+C. |
| `summarize.py <logs…> [--gpu <gpu.csv>]` | Avg FPS, 1% / 0.1% lows, frame-time stdev, >33/50 ms counts, VRAM median/p99, and spread across repeat runs. Standard library only. |

Steam launch option:
```
MANGOHUD_CONFIGFILE="/home/cyrixjd115/Dev/Dev/Coding_Projects/ARK Fidelity Optimizer/tools/bench/MangoHud-FO.conf" mangohud %command%
```
Method: docs/BENCHMARKING.md. First session plan: benchmarks/SESSION_01_PLAN.md.
Raw logs in `benchmarks/RESULTS/raw/` are local working data. Summaries go into result records.
