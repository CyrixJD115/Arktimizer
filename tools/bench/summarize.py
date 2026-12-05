#!/usr/bin/env python3
"""summarize.py — turn MangoHud CSV logs (+ optional nvidia-smi CSV) into FO benchmark metrics.

Usage:
  python3 tools/bench/summarize.py <mangohud.csv> [more.csv ...] [--gpu <gpu_log.csv>]

For each MangoHud log prints: frames, duration, avg FPS, 1% low, 0.1% low, frame-time stdev,
frames > 33.3 ms and > 50 ms, VRAM median / p99 (from MangoHud's gpu_vram_used if present).
With several logs (repeat runs of the same test) it also prints mean and spread across runs,
which is what you compare between baseline and an optimization.

Definitions (docs/BENCHMARKING.md §1):
  1% low   = 1000 / (99th percentile frame time in ms)
  0.1% low = 1000 / (99.9th percentile frame time in ms)
Only the standard library is used.
"""
import csv
import statistics
import sys


def percentile(sorted_vals, p):
    if not sorted_vals:
        return float("nan")
    k = (len(sorted_vals) - 1) * p / 100.0
    lo, hi = int(k), min(int(k) + 1, len(sorted_vals) - 1)
    return sorted_vals[lo] + (sorted_vals[hi] - sorted_vals[lo]) * (k - lo)


def read_mangohud(path):
    """Return (frametimes_ms, vram_values). Finds the header row that starts with 'fps'."""
    with open(path, newline="") as f:
        rows = list(csv.reader(f))
    for i, row in enumerate(rows):
        if row and row[0].strip() == "fps":
            header = [h.strip() for h in row]
            data = rows[i + 1:]
            break
    else:
        raise ValueError(f"{path}: no MangoHud data header (row starting with 'fps') found")
    ft_i = header.index("frametime") if "frametime" in header else None
    fps_i = header.index("fps")
    vram_i = header.index("gpu_vram_used") if "gpu_vram_used" in header else None
    frametimes, vram = [], []
    for row in data:
        if len(row) < len(header):
            continue
        try:
            ft = float(row[ft_i]) if ft_i is not None else 1000.0 / float(row[fps_i])
        except (ValueError, ZeroDivisionError):
            continue
        if ft > 0:
            frametimes.append(ft)
        if vram_i is not None:
            try:
                vram.append(float(row[vram_i]))
            except ValueError:
                pass
    return frametimes, vram


def read_gpu_log(path):
    """nvidia-smi CSV from gpu_log.sh -> list of memory.used values (MiB)."""
    out = []
    with open(path, newline="") as f:
        reader = csv.reader(f)
        header = [h.strip() for h in next(reader)]
        idx = next(i for i, h in enumerate(header) if h.startswith("memory.used"))
        for row in reader:
            try:
                out.append(float(row[idx]))
            except (ValueError, IndexError):
                pass
    return out


def metrics(frametimes):
    s = sorted(frametimes)
    total_ms = sum(frametimes)
    return {
        "frames": len(frametimes),
        "seconds": total_ms / 1000.0,
        "avg_fps": len(frametimes) / (total_ms / 1000.0) if total_ms else float("nan"),
        "low1": 1000.0 / percentile(s, 99),
        "low01": 1000.0 / percentile(s, 99.9),
        "ft_stdev": statistics.pstdev(frametimes) if len(frametimes) > 1 else 0.0,
        "over33": sum(1 for t in frametimes if t > 33.3),
        "over50": sum(1 for t in frametimes if t > 50.0),
    }


def main(argv):
    logs, gpu = [], None
    it = iter(argv)
    for a in it:
        if a == "--gpu":
            gpu = next(it, None)
        else:
            logs.append(a)
    if not logs:
        print(__doc__)
        return 2

    keys = ["avg_fps", "low1", "low01", "ft_stdev", "over33", "over50"]
    per_run = []
    print("| run | frames | sec | avg FPS | 1% low | 0.1% low | ft stdev ms | >33ms | >50ms | VRAM med | VRAM p99 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for p in logs:
        ft, vram = read_mangohud(p)
        if len(ft) < 100:
            print(f"| {p} | too few frames ({len(ft)}) — skipped |")
            continue
        m = metrics(ft)
        per_run.append(m)
        vs = sorted(vram)
        vmed = f"{statistics.median(vs):.2f}" if vs else "—"
        vp99 = f"{percentile(vs, 99):.2f}" if vs else "—"
        name = p.rsplit("/", 1)[-1]
        print(f"| {name} | {m['frames']} | {m['seconds']:.0f} | {m['avg_fps']:.1f} | {m['low1']:.1f} | "
              f"{m['low01']:.1f} | {m['ft_stdev']:.2f} | {m['over33']} | {m['over50']} | {vmed} | {vp99} |")

    if len(per_run) > 1:
        print("\nAcross runs (mean ± stdev; coefficient of variation in brackets):")
        for k in keys:
            vals = [r[k] for r in per_run]
            mean = statistics.mean(vals)
            sd = statistics.stdev(vals)
            cov = f" [{100 * sd / mean:.1f}%]" if mean else ""
            print(f"  {k:9s} {mean:8.2f} ± {sd:.2f}{cov}")

    if gpu:
        mem = sorted(read_gpu_log(gpu))
        if mem:
            print(f"\nnvidia-smi dedicated VRAM (MiB): median {statistics.median(mem):.0f}, "
                  f"p99 {percentile(mem, 99):.0f}, max {mem[-1]:.0f}  ({len(mem)} samples, whole session)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
