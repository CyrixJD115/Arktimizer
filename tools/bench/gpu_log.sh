#!/usr/bin/env bash
# gpu_log.sh — log NVIDIA GPU VRAM / clocks / power / temperature every 500 ms to a CSV.
# Start it before launching ASA, stop it with Ctrl+C when you quit the game.
#
# Usage: tools/bench/gpu_log.sh <label>        e.g.  tools/bench/gpu_log.sh A_baseline
# Output: benchmarks/RESULTS/raw/<date>_<label>_gpu.csv
set -euo pipefail
label="${1:?usage: gpu_log.sh <label>}"
here="$(cd "$(dirname "$0")" && pwd)"
out_dir="$here/../../benchmarks/RESULTS/raw"
mkdir -p "$out_dir"
out="$out_dir/$(date +%Y-%m-%d_%H%M)_${label}_gpu.csv"
echo "Logging GPU to $out (Ctrl+C to stop)"
exec nvidia-smi \
  --query-gpu=timestamp,memory.used,memory.total,utilization.gpu,clocks.gr,clocks.mem,power.draw,temperature.gpu,pstate,clocks_event_reasons.active \
  --format=csv,nounits -lms 500 > "$out"
