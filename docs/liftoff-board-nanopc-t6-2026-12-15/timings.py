#!/usr/bin/env python3
"""Timing tables for docs/liftoff-board-nanopc-t6-2026-12-15.md (host side, not a repository tool).

Run as: python3 -I docs/liftoff-board-nanopc-t6-2026-12-15/timings.py docs > timings.md

Reads (nothing is computed on the board):
  liftoff-board-nanopc-t6-2026-12-13/result.txt              2026-12-13, one runner run
  liftoff-board-nanopc-t6-2026-12-14/medians.md              2026-12-14 medians (21 runner runs)
  liftoff-board-nanopc-t6-2026-12-14-b/run-{plain,comp}/result.txt   2026-12-14 session b
  liftoff-board-nanopc-t6-2026-12-15/run-plain-N/result.txt  this session, plain, N = 1..
  liftoff-board-nanopc-t6-2026-12-15/run-comp/result.txt     this session, composition layer on
Writes markdown:
  1. libliftoff apply and test per run for frames 14, 15, 16 and 34, with median / min / max
     over this session's plain runs, beside the earlier samples and medians;
  2. per frame: median (min-max) over this session's plain runs of advise and
     Engine::plan+validate (per-run medians over 100 iterations) and of libliftoff apply / test
     (one sample per run), beside the 2026-12-14 medians.
"""
import glob
import os
import re
import statistics
import sys

KV = re.compile(r"(\w+)=(\S+)")
FOCUS = (14, 15, 16, 34)


def result(path):
    frames = {}
    with open(path) as f:
        for line in f:
            if line.startswith("frame "):
                frames[int(line.split()[1])] = dict(KV.findall(line))
    return frames


def tables(path):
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


def num(run, key):
    v = run.get(key)
    return None if v in (None, "-") else int(v)


def ms(ns):
    return "-" if ns is None else "%.3f" % (ns / 1e6)


def us(ns):
    return "-" if ns is None else "%.1f" % (ns / 1e3)


def stats(vals, fmt):
    vals = [v for v in vals if v is not None]
    if not vals:
        return "-", "-", "-"
    return fmt(statistics.median(vals)), fmt(min(vals)), fmt(max(vals))


def main():
    docs = sys.argv[1]
    here = os.path.join(docs, "liftoff-board-nanopc-t6-2026-12-15")
    paths = sorted(glob.glob(os.path.join(here, "run-plain-*", "result.txt")),
                   key=lambda p: int(p.split(os.sep)[-2].rsplit("-", 1)[1]))
    plain = [result(p) for p in paths]
    n = len(plain)
    comp = result(os.path.join(here, "run-comp", "result.txt"))
    d13 = result(os.path.join(docs, "liftoff-board-nanopc-t6-2026-12-13", "result.txt"))
    bdir = os.path.join(docs, "liftoff-board-nanopc-t6-2026-12-14-b")
    bplain = result(os.path.join(bdir, "run-plain", "result.txt"))
    bcomp = result(os.path.join(bdir, "run-comp", "result.txt"))
    t = tables(os.path.join(docs, "liftoff-board-nanopc-t6-2026-12-14", "medians.md"))
    lib = t["libliftoff per frame"]
    rust = t["advise and Engine::plan+validate per frame, across the runner runs"]

    print("## 1. libliftoff apply, frames 14, 15, 16 and 34 (ms)")
    print()
    print("`p1`..`p%d`: this session's plain runner runs in run order, `comp`: its comp run; one "
          "`apply` sample per frame and run, observed (nanopc-t6, 2026-12-15). `med/min/max`: over "
          "the %d plain runs (n=%d). `12-14-b`: the 2026-12-14 session b single samples, plain and "
          "comp (observed (nanopc-t6, 2026-12-14)). `12-13`: single sample (observed (nanopc-t6, "
          "2026-12-13)). `12-14 med` and `12-14 range`: runner median (n=21) and all-runs min-max "
          "(n=121) of the 2026-12-14 page (observed (nanopc-t6, 2026-12-14))." % (n, n, n))
    print()
    head = ["frame", "name"] + ["p%d" % (i + 1) for i in range(n)] + [
        "med", "min", "max", "comp", "12-14-b plain", "12-14-b comp", "12-13", "12-14 med", "12-14 range"]
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for f in FOCUS:
        vals = [num(r[f], "liftoff_apply_ns") for r in plain]
        cells = [str(f), "`%s`" % lib[f][1].strip("`")] + [ms(v) for v in vals]
        cells += list(stats(vals, ms))
        cells += [ms(num(comp[f], "liftoff_apply_ns")), ms(num(bplain[f], "liftoff_apply_ns")),
                  ms(num(bcomp[f], "liftoff_apply_ns")), ms(num(d13[f], "liftoff_apply_ns")),
                  lib[f][4], lib[f][14]]
        print("| " + " | ".join(cells) + " |")
    print()
    print("## 2. libliftoff final TEST_ONLY, frames 14, 15, 16 and 34 (us)")
    print()
    print("Same columns as table 1; `12-14 med` is the runner test median (n=21).")
    print()
    head = head[:-1]
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for f in FOCUS:
        vals = [num(r[f], "liftoff_test_ns") for r in plain]
        cells = [str(f), "`%s`" % lib[f][1].strip("`")] + [us(v) for v in vals]
        cells += list(stats(vals, us))
        cells += [us(num(comp[f], "liftoff_test_ns")), us(num(bplain[f], "liftoff_test_ns")),
                  us(num(bcomp[f], "liftoff_test_ns")), us(num(d13[f], "liftoff_test_ns")), lib[f][5]]
        print("| " + " | ".join(cells) + " |")
    print()
    print("## 3. Every frame: medians over this session's plain runs (us)")
    print()
    print("Per frame, median (min-max) over the %d plain runs (n=%d per cell) of the per-run "
          "`advise` and `Engine::plan+validate` medians (100 iterations each) and of the single "
          "libliftoff `apply` / `test` samples, observed (nanopc-t6, 2026-12-15); beside them the "
          "2026-12-14 page's median of medians (advise, engine) and runner medians (apply, test), "
          "observed (nanopc-t6, 2026-12-14)." % (n, n))
    print()
    print("| frame | name | advise 12-15 | advise 12-14 | engine 12-15 | engine 12-14 "
          "| apply 12-15 | apply 12-14 | test 12-15 | test 12-14 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for f in sorted(plain[0]):
        if plain[0][f].get("liftoff", "").startswith("skipped"):
            print("| %d | `%s` | skipped | - | - | - | - | - | - | - |" % (f, lib[f][1].strip("`")))
            continue
        cells = [str(f), "`%s`" % lib[f][1].strip("`")]
        for key, ref in (("advise_median_ns", rust[f][4]), ("engine_median_ns", rust[f][7]),
                         ("liftoff_apply_ns", lib[f][4]), ("liftoff_test_ns", lib[f][5])):
            med, lo, hi = stats([num(r[f], key) for r in plain], us)
            cells += ["%s (%s-%s)" % (med, lo, hi), ref]
        print("| " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
