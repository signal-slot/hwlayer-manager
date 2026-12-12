#!/usr/bin/env python3
"""Summarise scene 10 of captured M3-03 link-probe logs as a markdown table.

Run: python3 -I scripts/am62p-sweep-summary.py [--boundary] [--cross-run] LOG [LOG ...]
--boundary (opt-in) adds boundary and distance columns and one check line per run.
--cross-run (opt-in) appends one CROSSRUN line (item 6 of the note).
One row per log, then a total row and an offset histogram. Exit 0 if every
log has a RESULT line and a SCENE 10 line, else 1 with `missing ...` lines
on stderr. Exit 2 on usage errors or unreadable files. Standard library only.
"""
import os
import re
import sys

SWEEP = re.compile(r"SWEEP 10 offset (\d+) us: before (\d+) mid-write (\d+) dropped (\d+)")
SCENE = re.compile(r"SCENE 10 flip-sweep:.*?before (\d+) mid-write (\d+) dropped (\d+)")
STATUS = re.compile(r"busy retries \d+: (\S.*?)\s*$")
RESULT = re.compile(r"RESULT (.*\S)")
# the probe's verdict line; the run script's own "result: RESULT line seen ..." must not replace it
VERDICT = re.compile(r"RESULT ((?:PASS|FAIL)\b.*\S|(?:PASS|FAIL))")


def parse(path):
    r = {"result": None, "scene": None, "mid": {}, "sweep": []}
    strong = False
    with open(path, errors="replace") as f:
        for line in f:
            m = SCENE.search(line)
            if m:
                r["scene"] = tuple(int(x) for x in m.groups())
                continue
            m = SWEEP.search(line)
            if m:
                off, _b, mid, _d = (int(x) for x in m.groups())
                st = STATUS.search(line)
                r["sweep"].append((off, _b, mid, _d, st.group(1) if st else None))
                if mid:
                    r["mid"][off] = r["mid"].get(off, 0) + mid
                continue
            m = VERDICT.search(line)
            if m:
                r["result"] = m.group(1)
                strong = True
                continue
            m = RESULT.search(line)
            if m and not strong:
                r["result"] = m.group(1)
    return r


COARSE_MAX = 14000   # offsets up to here are the coarse sweep range
WINDOW = 20          # us below the boundary a mid-write may sit (note: W <= ~20)
STEP = 10            # fine sweep step (us)
RANK = {"dropped": 0, "mid": 1, "before": 2}


def boundary_info(r):
    """Return (boundary, {mid offset: distance}, verdict) for one parsed log."""
    cls = {}
    for off, b, mid, d, _st in r["sweep"]:
        cls[off] = "mid" if mid else "before" if b else "dropped"
    before = [o for o, c in cls.items() if c == "before"]
    bnd = min(before) if before else None
    mids = sorted(o for o, c in cls.items() if c == "mid")
    dist = {o: o - bnd for o in mids} if bnd is not None else {}
    if not mids:
        return bnd, dist, "CONSISTENT"
    # item numbers refer to the 'would contradict' list in
    # docs/am62p-r5f-scene10-mid-write-source.md
    items = []
    if any(o <= COARSE_MAX for o in mids) or \
            any(d < -WINDOW for d in dist.values()):
        items.append(1)
    if len(mids) > 2 or any(b - a != STEP for a, b in zip(mids, mids[1:])):
        items.append(2)
    ranks = [RANK[cls[o]] for o in sorted(cls)]
    if bnd is None or "dropped" not in cls.values() or \
            any(b < a for a, b in zip(ranks, ranks[1:])):
        items.append(3)
    if any(st is not None and st != "ok"
           for off, _b, mid, _d, st in r["sweep"] if mid):
        items.append(4)
    if items:
        return bnd, dist, "CONTRADICTS item " + ", ".join(map(str, items))
    return bnd, dist, "CONSISTENT"


def crossrun_line(rows):
    """Item 6 of the note: the same hit offset in every run contradicts it.

    A run's hit offsets are its sorted mid-write offsets; runs are compared as
    sets. Only runs with a mid-write count; fewer than two give INSUFFICIENT.
    """
    hits = [(n, tuple(sorted(r["mid"]))) for n, r in rows if r["mid"]]
    if len(hits) < 2:
        return "CROSSRUN INSUFFICIENT %d" % len(hits)
    distinct = len(set(h for _n, h in hits))
    per = "; ".join("%s: %s" % (n, ",".join(map(str, h))) for n, h in hits)
    return "%s (hit offsets us: %s; distinct %d of %d runs)" % (
        "CROSSRUN CONSISTENT" if distinct > 1 else "CROSSRUN CONTRADICTS item 6",
        per, distinct, len(hits))


def main(argv):
    paths = argv[1:]
    boundary = "--boundary" in paths
    cross = "--cross-run" in paths
    paths = [p for p in paths if p not in ("--boundary", "--cross-run")]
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
    print("| log | RESULT | before | mid-write | dropped | offsets with mid-write (us) |"
          + (" boundary (us) | mid-write distance from boundary (us) |" if boundary else ""))
    print("|---|---|---|---|---|---|" + ("---|---|" if boundary else ""))
    runs_mid = frames = 0
    hist = {}
    for name, r in rows:
        if r["result"] is None:
            missing.append("missing RESULT line in %s" % name)
        if r["scene"] is None:
            missing.append("missing SCENE 10 line in %s" % name)
        b, m, d = r["scene"] if r["scene"] else ("-", "-", "-")
        offs = ", ".join(str(o) for o in sorted(r["mid"])) or "-"
        extra = ""
        if boundary:
            bnd, dist, _v = boundary_info(r)
            extra = " %s | %s |" % (
                "-" if bnd is None else bnd,
                ", ".join("%+d" % dist[o] for o in sorted(dist)) or "-")
        print("| %s | %s | %s | %s | %s | %s |%s" %
              (name, r["result"] or "-", b, m, d, offs, extra))
        mid = r["scene"][1] if r["scene"] else sum(r["mid"].values())
        if mid:
            runs_mid += 1
        frames += mid
        for o, n in r["mid"].items():
            hist[o] = hist.get(o, 0) + n
    print("| **total** | runs %d | | mid-write frames %d | | runs with mid-write %d |"
          % (len(rows), frames, runs_mid) + (" | |" if boundary else ""))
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
    if boundary:
        print()
        print("Boundary check (items of docs/am62p-r5f-scene10-mid-write-source.md):")
        print()
        for name, r in rows:
            print("%s: %s" % (name, boundary_info(r)[2]))
    if cross:
        print()
        print(crossrun_line(rows))
    for line in missing:
        print(line, file=sys.stderr)
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
