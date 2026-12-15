#!/usr/bin/env python3
"""Timing table of docs/liftoff-board-nanopc-t6-2026-12-15-leads.md section 5 (host script).

    python3 -I timings.py > timings.md

Reads liftoff.out (libliftoff apply_ns / test_ns per frame, the C driver's own figures) and
before.txt (board UTC, uptime, btime, boot-id prefix, build commit) of each runner run of this
directory, and the eight plain runs of docs/liftoff-board-nanopc-t6-2026-12-15/ (same boot,
build cd0ec411a73d) for comparison. One sample per frame and run.
"""
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.join(HERE, "..", "liftoff-board-nanopc-t6-2026-12-15")
FRAMES = (14, 15, 16, 34)
RUNS = [
    ("run-modeset", "modeset"),
    ("run-modeset-comp", "modeset+comp"),
    ("run-plain-1", "plain-1"),
    ("run-plain-2", "plain-2"),
    ("run-plain-3", "plain-3"),
    ("run-plain-4", "plain-4"),
    ("run-plain-cd0ec411-1", "plain-cd0ec411-1"),
    ("run-plain-cd0ec411-2", "plain-cd0ec411-2"),
    ("run-plain-cd0ec411-3", "plain-cd0ec411-3"),
    ("run-plain-5", "plain-5"),
    ("run-plain-6", "plain-6"),
]
LINE = re.compile(r"^frame (\d+) \S+ liftoff .* apply_ns=(\d+) test_ns=(\d+)")


def frames(path):
    out = {}
    with open(path) as f:
        for line in f:
            m = LINE.match(line)
            if m:
                out[int(m.group(1))] = (int(m.group(2)), int(m.group(3)))
    return out


def before(path):
    info = {"utc": "-", "up": "-", "boot": "-", "build": "-"}
    if not os.path.exists(path):
        return info
    with open(path) as f:
        for i, line in enumerate(f):
            line = line.rstrip("\n")
            if i == 0:
                info["utc"] = line[11:19]
            m = re.search(r"up\s+([0-9:]+)", line)
            if line.startswith("uptime") and m:
                info["up"] = m.group(1)
            if line.startswith("boot-id-sha256-12 "):
                info["boot"] = line.split()[1]
            if line.startswith("build-commit "):
                info["build"] = line.split(" ", 1)[1].split(" ")[0]
    return info


def ms(ns):
    return f"{ns / 1e6:.3f}"


def us(ns):
    return f"{ns / 1e3:.1f}"


def main():
    print("# Timings of frames 14-16 and 34, 2026-12-15 leads session\n")
    print("Observed (nanopc-t6, 2026-12-15). libliftoff `apply` in ms and final `TEST_ONLY` in us, "
          "one sample per frame and run, from each run's `liftoff.out`; board UTC, uptime (h:mm), "
          "boot-id prefix and the driver_real build commit from `before.txt`. Made by `timings.py`.\n")
    print("## Table 1: every runner run of this session, in run order\n")
    print("| run | board UTC | uptime | boot | driver build | apply 14 | 15 | 16 | 34 | test 14 | 15 | 16 | 34 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    groups = {}
    for d, label in RUNS:
        fr = frames(os.path.join(HERE, d, "liftoff.out"))
        b = before(os.path.join(HERE, d, "before.txt"))
        a = [ms(fr[n][0]) for n in FRAMES]
        t = [us(fr[n][1]) for n in FRAMES]
        print(f"| {label} | {b['utc']} | {b['up']} | {b['boot']} | {b['build']} | " + " | ".join(a + t) + " |")
        if label.startswith("plain"):
            groups.setdefault(b["build"], []).append(fr)
    old = [frames(os.path.join(OLD, f"run-plain-{i}", "liftoff.out")) for i in range(1, 9)]
    print("\n## Table 2: plain-run medians of `apply` (ms) by build, same boot\n")
    print("| group | n | 14 | 15 | 16 | 34 | 14 min-max | 15 min-max | 16 min-max |")
    print("|---|---|---|---|---|---|---|---|---|")
    rows = [("2026-12-15 page, 06:31-06:32Z, up 4:36-4:38, build cd0ec411a73d", old)]
    for build, frs in groups.items():
        rows.append((f"this session, 11:44-11:46Z, up 9:49-9:52, build {build}", frs))
    for name, frs in rows:
        med = [ms(statistics.median(f[n][0] for f in frs)) for n in FRAMES]
        rng = [f"{ms(min(f[n][0] for f in frs))}-{ms(max(f[n][0] for f in frs))}" for n in (14, 15, 16)]
        print(f"| {name} | {len(frs)} | " + " | ".join(med + rng) + " |")
    return 0


if __name__ == "__main__":
    sys.exit(main())
