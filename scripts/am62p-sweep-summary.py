#!/usr/bin/env python3
"""Summarise scene 10 of captured M3-03 link-probe logs as a markdown table.

Run: python3 -I scripts/am62p-sweep-summary.py LOG [LOG ...]
One row per log, then a total row and an offset histogram. Exit 0 if every
log has a RESULT line and a SCENE 10 line, else 1 with `missing ...` lines
on stderr. Exit 2 on usage errors or unreadable files. Standard library only.
"""
import os
import re
import sys

SWEEP = re.compile(r"SWEEP 10 offset (\d+) us: before (\d+) mid-write (\d+) dropped (\d+)")
SCENE = re.compile(r"SCENE 10 flip-sweep:.*?before (\d+) mid-write (\d+) dropped (\d+)")
RESULT = re.compile(r"RESULT (.*\S)")


def parse(path):
    r = {"result": None, "scene": None, "mid": {}}
    with open(path, errors="replace") as f:
        for line in f:
            m = SCENE.search(line)
            if m:
                r["scene"] = tuple(int(x) for x in m.groups())
                continue
            m = SWEEP.search(line)
            if m:
                off, _b, mid, _d = (int(x) for x in m.groups())
                if mid:
                    r["mid"][off] = r["mid"].get(off, 0) + mid
                continue
            m = RESULT.search(line)
            if m:
                r["result"] = m.group(1)
    return r


def main(argv):
    paths = argv[1:]
    if not paths or paths[0] in ("-h", "--help"):
        print(__doc__.strip().splitlines()[1], file=sys.stderr)
        return 2
    rows, missing = [], []
    for p in paths:
        try:
            rows.append((os.path.basename(p), parse(p)))
        except OSError as e:
            print("cannot read %s: %s" % (p, e.strerror), file=sys.stderr)
            return 2
    print("| log | RESULT | before | mid-write | dropped | offsets with mid-write (us) |")
    print("|---|---|---|---|---|---|")
    runs_mid = frames = 0
    hist = {}
    for name, r in rows:
        if r["result"] is None:
            missing.append("missing RESULT line in %s" % name)
        if r["scene"] is None:
            missing.append("missing SCENE 10 line in %s" % name)
        b, m, d = r["scene"] if r["scene"] else ("-", "-", "-")
        offs = ", ".join(str(o) for o in sorted(r["mid"])) or "-"
        print("| %s | %s | %s | %s | %s | %s |" %
              (name, r["result"] or "-", b, m, d, offs))
        mid = r["scene"][1] if r["scene"] else sum(r["mid"].values())
        if mid:
            runs_mid += 1
        frames += mid
        for o, n in r["mid"].items():
            hist[o] = hist.get(o, 0) + n
    print("| **total** | runs %d | | mid-write frames %d | | runs with mid-write %d |"
          % (len(rows), frames, runs_mid))
    print()
    print("Offset histogram (mid-write frames per offset, all logs):")
    print()
    if hist:
        print("| offset (us) | mid-write frames |")
        print("|---|---|")
        for o in sorted(hist):
            print("| %d | %d |" % (o, hist[o]))
    else:
        print("none")
    for line in missing:
        print(line, file=sys.stderr)
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
