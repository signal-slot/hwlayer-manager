#!/usr/bin/env python3
"""Host-side medians for docs/liftoff-board-nanopc-t6-2026-12-14.md.

Run as: python3 -I docs/liftoff-board-nanopc-t6-2026-12-14/medians.py docs/liftoff-board-nanopc-t6-2026-12-14

Reads (all observed on the board on 2026-12-14, nothing is computed on the board):
  runs/run-NN/result.txt       scripts/liftoff-board-run.sh, full file, --iterations 100
  driver-only/liftoff-all.out  driver_real alone, repeated on the full file
  pinned/cpuC-NN/result.txt    taskset -c C, driver_real + liftoff-crosscheck real
  sampled/run-NN/{result,psr}  unpinned, with the core sampler
Writes markdown tables to stdout. Quantiles are nearest-rank: median = the
ceil(n/2)-th smallest value for odd n, mean of the two middle values for even n;
p99 = the ceil(0.99 n)-th smallest value (printed only for n >= 100).
"""
import glob
import math
import os
import re
import sys

TAG = "observed (nanopc-t6, 2026-12-14)"
KV = re.compile(r"(\w+)=(\S+)")


def median(xs):
    s = sorted(xs)
    n = len(s)
    if n == 0:
        return None
    if n % 2:
        return s[n // 2]
    return (s[n // 2 - 1] + s[n // 2]) / 2


def rank(xs, q):
    s = sorted(xs)
    return s[max(0, math.ceil(q * len(s)) - 1)]


def us(ns):
    if ns is None:
        return "-"
    return f"{ns / 1000:.1f}"


def ms_or_us(ns):
    if ns is None:
        return "-"
    if ns >= 1_000_000:
        return f"{ns / 1e6:.3f} ms"
    return f"{ns / 1000:.1f} us"


def parse_result(path):
    """frame index -> dict of key=value fields of result.txt."""
    out = {}
    with open(path) as f:
        for line in f:
            if not line.startswith("frame "):
                continue
            parts = line.split()
            d = dict(KV.findall(line))
            d["name"] = parts[2]
            out[int(parts[1])] = d
    return out


def parse_liftoff_all(path):
    """list of runs; each run: frame index -> (apply_ns, test_ns, verdict, planes)."""
    runs, cur = [], None
    with open(path) as f:
        for line in f:
            if line.startswith("run "):
                cur = {}
                runs.append(cur)
            elif line.startswith("frame ") and cur is not None:
                parts = line.split()
                d = dict(KV.findall(line))
                cur[int(parts[1])] = (int(d["apply_ns"]), int(d["test_ns"]), d["verdict"], d["planes"])
    return runs


def num(d, k):
    v = d.get(k, "-")
    return int(v) if v.isdigit() else None


def main(raw):
    runner = [parse_result(p) for p in sorted(glob.glob(os.path.join(raw, "runs/run-*/result.txt")))]
    drv_path = os.path.join(raw, "driver-only/liftoff-all.out")
    drv = parse_liftoff_all(drv_path) if os.path.exists(drv_path) else []
    frames = sorted(runner[0])
    names = {i: runner[0][i]["name"] for i in frames}
    layers = {i: runner[0][i].get("layers", "?") for i in frames}

    print(f"## Inputs\n\nrunner runs: {len(runner)}; driver-only runs: {len(drv)}\n")

    # Stability of the verdicts and assignments across the runner runs.
    print("## Stability across the runner runs\n")
    keys = ["advise", "advise_planes", "engine", "engine_planes", "liftoff", "liftoff_planes", "class"]
    unstable = []
    for i in frames:
        for k in keys:
            vals = {r[i].get(k) for r in runner}
            if len(vals) > 1:
                unstable.append(f"frame {i} {k}: {sorted(vals)}")
    for run in drv:
        for i, (_, _, v, pl) in run.items():
            ref = runner[0][i]
            if v != ref.get("liftoff", v).split(":")[0] and not ref.get("liftoff", "").startswith("skipped"):
                unstable.append(f"driver-only frame {i} verdict {v}")
            if ref.get("liftoff_planes") not in (None, "-") and pl != ref["liftoff_planes"] and v == "accept":
                unstable.append(f"driver-only frame {i} planes {pl} != {ref['liftoff_planes']}")
    print("\n".join(f"- {u}" for u in unstable) if unstable else
          "Every verdict, assignment and class is the same in every runner run, and every driver-only "
          "run gives the same libliftoff verdict and planes as the runner runs.")
    print()

    # libliftoff
    print("## libliftoff per frame\n")
    print(f"apply = liftoff_output_apply, test = the driver's final TEST_ONLY; {TAG}. "
          "Runner: one sample per runner run. Driver-only: one sample per driver_real run. "
          "All: both sets together.\n")
    print("| frame | name | layers | runner n | runner apply median | runner test median "
          "| driver-only n | driver-only apply median | driver-only apply p99 | driver-only test median "
          "| driver-only test p99 | all n | all apply median | all test median | apply min-max (all) |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for i in frames:
        ra = [num(r[i], "liftoff_apply_ns") for r in runner]
        rt = [num(r[i], "liftoff_test_ns") for r in runner]
        ra = [x for x in ra if x]
        rt = [x for x in rt if x]
        da = [run[i][0] for run in drv if i in run and run[i][0] > 0]
        dt = [run[i][1] for run in drv if i in run and run[i][1] > 0]
        aa, at = ra + da, rt + dt
        if not aa:
            print(f"| {i} | `{names[i]}` | {layers[i]} | 0 | skipped | skipped | 0 | - | - | - | - | 0 | - | - | - |")
            continue
        p99a = ms_or_us(rank(da, 0.99)) if len(da) >= 100 else "n<100"
        p99t = ms_or_us(rank(dt, 0.99)) if len(dt) >= 100 else "n<100"
        print(f"| {i} | `{names[i]}` | {layers[i]} | {len(ra)} | {ms_or_us(median(ra))} | {ms_or_us(median(rt))} "
              f"| {len(da)} | {ms_or_us(median(da))} | {p99a} | {ms_or_us(median(dt))} | {p99t} "
              f"| {len(aa)} | {ms_or_us(median(aa))} | {ms_or_us(median(at))} "
              f"| {ms_or_us(min(aa))} - {ms_or_us(max(aa))} |")
    print()

    # advise / engine
    print("## advise and Engine::plan+validate per frame, across the runner runs\n")
    print(f"Each runner run gives a median and p99 over 100 iterations; the table gives the median of "
          f"those per-run figures over the runs, and the range of the per-run medians; {TAG}. Times in us.\n")
    print("| frame | name | layers | n | advise median of medians | advise per-run median range "
          "| advise median of p99 | engine median of medians | engine per-run median range | engine median of p99 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for i in frames:
        am = [num(r[i], "advise_median_ns") for r in runner]
        ap = [num(r[i], "advise_p99_ns") for r in runner]
        em = [num(r[i], "engine_median_ns") for r in runner]
        ep = [num(r[i], "engine_p99_ns") for r in runner]
        am, ap, em, ep = ([x for x in v if x] for v in (am, ap, em, ep))
        if not am:
            print(f"| {i} | `{names[i]}` | {layers[i]} | 0 | skipped | - | - | - | - | - |")
            continue
        print(f"| {i} | `{names[i]}` | {layers[i]} | {len(am)} | {us(median(am))} | {us(min(am))}-{us(max(am))} "
              f"| {us(median(ap))} | {us(median(em)) if em else '-'} "
              f"| {(us(min(em)) + '-' + us(max(em))) if em else '-'} | {us(median(ep)) if ep else '-'} |")
    print()

    # Outlier view: per-run advise medians of the 2-layer frames.
    two = [i for i in frames if layers[i] == "2" and runner[0][i].get("advise") == "accept"]
    print("## Per-run advise medians of the 2-layer frames (us)\n")
    print(f"{TAG}. One row per runner run; the columns are the frames.\n")
    print("| run | " + " | ".join(str(i) for i in two) + " |")
    print("|---|" + "---|" * len(two))
    for n, r in enumerate(runner, 1):
        print(f"| {n:02d} | " + " | ".join(us(num(r[i], "advise_median_ns")) for i in two) + " |")
    slow = {i: sum(1 for r in runner if (num(r[i], "advise_median_ns") or 0) > 18000) for i in two}
    print("\nRuns with an advise median above 18 us, per 2-layer frame: "
          + ", ".join(f"{i}: {c}" for i, c in slow.items()) + "\n")

    # Pinned and sampled variants.
    variants = {}
    for p in sorted(glob.glob(os.path.join(raw, "pinned/*/result.txt")) + glob.glob(os.path.join(raw, "sampled/*/result.txt"))):
        d = os.path.basename(os.path.dirname(p))
        kind = os.path.basename(os.path.dirname(os.path.dirname(p)))
        key = d.rsplit("-", 1)[0] if kind == "pinned" else "unpinned-sampled"
        variants.setdefault(key, []).append(parse_result(p))
    if variants:
        vk = sorted(variants)
        print("## advise and engine medians by core placement (us)\n")
        print(f"Median over runs of each run's 100-iteration median; {TAG}. "
              + "; ".join(f"{k}: {len(variants[k])} runs" for k in vk) + ".\n")
        print("| frame | name | layers | " + " | ".join(f"advise {k}" for k in vk) + " | "
              + " | ".join(f"engine {k}" for k in vk) + " | " + " | ".join(f"liftoff apply {k}" for k in vk) + " |")
        print("|---|---|---|" + "---|" * (3 * len(vk)))
        for i in frames:
            cells = []
            for field in ("advise_median_ns", "engine_median_ns", "liftoff_apply_ns"):
                for k in vk:
                    xs = [num(r[i], field) for r in variants[k] if i in r]
                    xs = [x for x in xs if x]
                    cells.append((us(median(xs)) if field != "liftoff_apply_ns" else ms_or_us(median(xs))) if xs else "-")
            print(f"| {i} | `{names[i]}` | {layers[i]} | " + " | ".join(cells) + " |")
        print()

    probe = [parse_result(p) for p in sorted(glob.glob(os.path.join(raw, "order-probe/*/result.txt")))]
    if probe:
        full_cpu4 = variants.get("cpu4", [])
        by_name = {names[i]: i for i in frames}
        print("## Order probe: the same frames in another file, pinned to cpu4 (us)\n")
        print(f"order-probe/order-probe.xcheck, {len(probe)} runs; median over runs of each run's "
              f"100-iteration median; {TAG}. The last two columns are the same frames in the full "
              f"file, pinned to cpu4 (pinned/cpu4-*).\n")
        print("| probe position | name | full-file frame | advise (probe) | engine (probe) "
              "| advise (full file, cpu4) | engine (full file, cpu4) |")
        print("|---|---|---|---|---|---|---|")
        for pos in sorted(probe[0]):
            name = probe[0][pos]["name"]
            a = [num(r[pos], "advise_median_ns") for r in probe]
            e = [num(r[pos], "engine_median_ns") for r in probe]
            fi = by_name.get(name)
            fa = [num(r[fi], "advise_median_ns") for r in full_cpu4] if fi is not None else []
            fe = [num(r[fi], "engine_median_ns") for r in full_cpu4] if fi is not None else []
            print(f"| {pos} | `{name}` | {fi} | {us(median([x for x in a if x]))} | {us(median([x for x in e if x]))} "
                  f"| {us(median([x for x in fa if x])) if fa else '-'} | {us(median([x for x in fe if x])) if fe else '-'} |")
        print()

    psr = sorted(glob.glob(os.path.join(raw, "sampled/*/psr.txt")))
    if psr:
        print("## Core of liftoff-crosscheck while it ran (sampled every 20 ms)\n")
        print(f"{TAG}. cpu0-3 Cortex-A55 (part 0xd05), cpu4-7 Cortex-A76 (part 0xd0b).\n")
        print("| run | samples | " + " | ".join(f"cpu{c}" for c in range(8)) + " | migrations |")
        print("|---|---|" + "---|" * 9)
        for p in psr:
            xs = [int(x) for x in open(p).read().split() if x.isdigit()]
            mig = sum(1 for a, b in zip(xs, xs[1:]) if a != b)
            print(f"| {os.path.basename(os.path.dirname(p))} | {len(xs)} | "
                  + " | ".join(str(xs.count(c)) for c in range(8)) + f" | {mig} |")
        print()


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__)))
