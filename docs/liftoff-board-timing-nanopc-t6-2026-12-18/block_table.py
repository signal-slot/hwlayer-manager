#!/usr/bin/env python3
"""Per-block table of docs/liftoff-board-timing-nanopc-t6-2026-12-18.md: per frame, the
libliftoff apply median of the run medians and their range, the median of the per-run p10 and
p90, and beside them the median across runs of the Rust advise and Engine::plan+validate medians.
Stdlib only; reads the run directories next to this script. Medians of an even count are the
mean of the middle two (statistics.median), as in scripts/liftoff-apply-timing.py.
Run: python3 -I block_table.py > block-tables.md
"""
import os
import re
import statistics

HERE = os.path.dirname(os.path.abspath(__file__))
TAG = "observed (nanopc-t6, 2026-12-18)"
BLOCKS = [("A", "governor ondemand as found"), ("B", "governor performance (pinned)"),
          ("C", "governor ondemand, restored after block B")]


def fields(line):
    return dict(x.split("=", 1) for x in line.split() if "=" in x)


def read_run(d):
    lo, rs = {}, {}
    with open(os.path.join(d, "liftoff.out")) as f:
        for line in f:
            if line.startswith("frame "):
                p = line.split()
                lo[int(p[1])] = (p[2], fields(line))
    with open(os.path.join(d, "result.txt")) as f:
        i = 0
        for line in f:
            if line.startswith("frame "):
                rs[i] = fields(line)
                i += 1
    return lo, rs


def ms(v):
    return "%.3f" % (v / 1e6)


def us(v):
    return "%.1f" % (v / 1e3)


print("# Per-block tables, %s\n" % TAG)
for b, label in BLOCKS:
    runs = sorted(d for d in os.listdir(HERE) if re.match(r"%s-run-\d\d$" % b, d))
    data = [read_run(os.path.join(HERE, r)) for r in runs]
    print("## Block %s: %s, %d runs, %s\n" % (b, label, len(runs), TAG))
    print("libliftoff `apply`: N = 50 repeats per frame and run; Rust: 100 iterations per frame and run.\n")
    print("| frame | name | apply median of run medians (ms) | range of run medians (ms) | median p10 - p90 (ms) | Rust advise median (us) | Rust plan+validate median (us) | runs |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for fr in sorted(data[0][0]):
        name = data[0][0][fr][0]
        meds, p10, p90, adv, eng = [], [], [], [], []
        for lo, rs in data:
            f = lo[fr][1]
            if int(f.get("apply_n", "0")) > 0:
                meds.append(int(f["apply_med_ns"]))
                p10.append(int(f["apply_p10_ns"]))
                p90.append(int(f["apply_p90_ns"]))
            r = rs.get(fr, {})
            if "advise_median_ns" in r:
                adv.append(int(r["advise_median_ns"]))
            if "engine_median_ns" in r:
                eng.append(int(r["engine_median_ns"]))
        if meds:
            row = [ms(statistics.median(meds)), "%s - %s" % (ms(min(meds)), ms(max(meds))),
                   "%s - %s" % (ms(statistics.median(p10)), ms(statistics.median(p90)))]
        else:
            row = ["-", "-", "-"]
        row.append(us(statistics.median(adv)) if adv else "-")
        row.append(us(statistics.median(eng)) if eng else "-")
        print("| %d | %s | %s | %d |" % (fr, name, " | ".join(row), len(meds)))
    print()
