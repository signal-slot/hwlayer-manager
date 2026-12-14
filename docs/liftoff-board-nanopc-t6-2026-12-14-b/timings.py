#!/usr/bin/env python3
"""Timing table for docs/liftoff-board-nanopc-t6-2026-12-14-b.md (host side, not a repository tool).

Run as: python3 -I docs/liftoff-board-nanopc-t6-2026-12-14-b/timings.py docs > timings.md

Reads (nothing is computed on the board):
  liftoff-board-nanopc-t6-2026-12-14/medians.md        the 2026-12-14 medians (21 runner runs)
  liftoff-board-nanopc-t6-2026-12-14-b/run-plain/result.txt   this session, plain frame file
  liftoff-board-nanopc-t6-2026-12-14-b/run-comp/result.txt    this session, composition layer on
Writes one markdown table: per frame, advise and Engine::plan+validate median (over 100
iterations) of each run of this session beside the 2026-12-14 median of medians and its per-run
range, and the libliftoff apply / test single samples beside the 2026-12-14 runner medians.
A value of this session outside the 2026-12-14 per-run range is marked with `*`.
"""
import os
import re
import sys

KV = re.compile(r"(\w+)=(\S+)")


def us(ns):
    return "%.1f" % (int(ns) / 1000.0)


def result(path):
    frames = {}
    with open(path) as f:
        for line in f:
            if line.startswith("frame "):
                kv = dict(KV.findall(line))
                frames[int(line.split()[1])] = kv
    return frames


def tables(path):
    """Rows of every markdown table in medians.md, keyed by section heading."""
    out, sect = {}, None
    with open(path) as f:
        for line in f:
            if line.startswith("## "):
                sect = line[3:].strip()
            elif line.startswith("| ") and not line.startswith("| frame") and not line.startswith("|---"):
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                if cells[0].isdigit():
                    out.setdefault(sect, {})[int(cells[0])] = cells
    return out


def fnum(s):
    m = re.match(r"([0-9.]+) (us|ms)", s)
    if not m:
        return None
    v = float(m.group(1))
    return v * 1000 if m.group(2) == "ms" else v


def mark(v, rng):
    if v is None or not rng or "-" not in rng:
        return ""
    lo, hi = (float(x) for x in rng.split("-"))
    return "" if lo <= v <= hi else "*"


def main():
    docs = sys.argv[1]
    t = tables(os.path.join(docs, "liftoff-board-nanopc-t6-2026-12-14", "medians.md"))
    lib = t["libliftoff per frame"]
    rust = t["advise and Engine::plan+validate per frame, across the runner runs"]
    raw = os.path.join(docs, "liftoff-board-nanopc-t6-2026-12-14-b")
    plain = result(os.path.join(raw, "run-plain", "result.txt"))
    comp = result(os.path.join(raw, "run-comp", "result.txt"))
    print("Times in us. `12-14`: median of the 21 runner-run medians and the range of those medians "
          "(advise, engine), or the median over the 21 runner runs (libliftoff), observed (nanopc-t6, "
          "2026-12-14). `plain` / `comp`: this session's single runner run of each frame file, "
          "observed (nanopc-t6, 2026-12-14, session -b): advise and engine are medians over 100 "
          "iterations; libliftoff apply and test are single samples. `*`: outside the 2026-12-14 "
          "per-run range (advise, engine only).")
    print()
    print("| frame | name | advise 12-14 (range) | advise plain | advise comp | engine 12-14 (range) "
          "| engine plain | engine comp | apply 12-14 | apply plain | apply comp | test 12-14 "
          "| test plain | test comp |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for i in sorted(plain):
        p, c, r, l = plain[i], comp[i], rust[i], lib[i]
        name = p.get("name") or l[1]
        if p.get("liftoff", "").startswith("skipped"):
            print("| %d | %s | skipped | - | - | - | - | - | - | - | - | - | - | - |" % (i, l[1]))
            continue
        cells = [str(i), l[1]]
        for key, med, rng in (("advise_median_ns", r[4], r[5]), ("engine_median_ns", r[7], r[8])):
            cells.append("%s (%s)" % (med, rng))
            for run in (p, c):
                v = run.get(key)
                if v is None or v == "-":
                    cells.append("-")
                else:
                    cells.append(us(v) + mark(round(int(v) / 1000.0, 1), rng))
        for key, med in (("liftoff_apply_ns", l[4]), ("liftoff_test_ns", l[5])):
            m = fnum(med)
            cells.append(med if m is None else "%.1f" % m)
            for run in (p, c):
                v = run.get(key)
                cells.append("-" if v in (None, "-") else us(v))
        print("| " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
