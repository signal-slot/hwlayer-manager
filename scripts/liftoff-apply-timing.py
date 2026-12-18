#!/usr/bin/env python3
"""Markdown tables of libliftoff apply timing beside the Rust medians.

Run as: python3 -I scripts/liftoff-apply-timing.py --board NAME --date YYYY-MM-DD \\
            [--label L] RUNDIR [[--label L] RUNDIR ...]
See liftoff-apply-timing-README.md. Stdlib only; reads files, writes stdout.

A RUNDIR is a scripts/liftoff-board-run.sh run directory:
  liftoff.out   driver_real frame lines, with apply_n= apply_med_ns= apply_min_ns=
                apply_max_ns= apply_p10_ns= apply_p90_ns= (liftoff-apply-repeat N)
  result.txt    liftoff-crosscheck real output (summary.txt is read when result.txt
                is absent): layers=, advise_median_ns=, engine_median_ns=
The tables carry figures only: no ratio, no comparison text, nothing across boards.
"""
import math
import os
import re
import sys

KV = re.compile(r"(\w+)=(\S*)")
NAME_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
APPLY = ("apply_med_ns", "apply_p10_ns", "apply_p90_ns", "apply_min_ns", "apply_max_ns")


def die(msg):
    print(f"liftoff-apply-timing.py: {msg}", file=sys.stderr)
    sys.exit(2)


def median(xs):
    s = sorted(xs)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def ms(ns):
    return "-" if ns is None else f"{ns / 1e6:.3f}"


def us(ns):
    return "-" if ns is None else f"{ns / 1000:.1f}"


def read_lines(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read().splitlines()
    except OSError as e:
        die(f"cannot read {path}: {e.strerror}")


def fields(parts):
    d = {}
    for p in parts:
        m = KV.fullmatch(p)
        if m:
            d[m.group(1)] = m.group(2)
    return d


def toint(d, k):
    v = d.get(k)
    return int(v) if v is not None and v.isdigit() else None


def parse_run(rundir):
    """Returns {index: dict} for one run directory."""
    lo = os.path.join(rundir, "liftoff.out")
    if not os.path.isfile(lo):
        die(f"{rundir}: no liftoff.out")
    frames = {}
    for line in read_lines(lo):
        p = line.split()
        if len(p) < 3 or p[0] != "frame" or not p[1].isdigit():
            continue
        d = fields(p[3:])
        idx = int(p[1])
        if idx in frames:
            die(f"{lo}: frame {idx} twice")
        n = toint(d, "apply_n") or 0
        fr = {"name": p[2], "verdict": d.get("verdict") or ("skipped" if "skipped" in p else "-"), "n": n}
        for k in APPLY:
            fr[k] = toint(d, k) if n > 0 else None
        if n > 0 and any(fr[k] is None for k in APPLY):
            die(f"{lo}: frame {idx}: apply_n={n} but an apply_*_ns field is missing or not a number")
        frames[idx] = fr
    if not frames:
        die(f"{lo}: no frame lines")
    if not any(f["n"] > 0 for f in frames.values()):
        die(f"{lo}: no frame has apply statistics (was liftoff-apply-repeat N in the frame file?)")
    res = os.path.join(rundir, "result.txt")
    if not os.path.isfile(res):
        res = os.path.join(rundir, "summary.txt")
    if os.path.isfile(res):
        for line in read_lines(res):
            p = line.split()
            if len(p) < 3 or p[0] != "frame" or not p[1].isdigit() or int(p[1]) not in frames:
                continue
            d = fields(p[3:])
            fr = frames[int(p[1])]
            fr["layers"] = toint(d, "layers")
            fr["advise"] = toint(d, "advise_median_ns")
            fr["engine"] = toint(d, "engine_median_ns")
    return frames


def table(header, rows):
    out = ["| " + " | ".join(header) + " |", "|" + "|".join("---" for _ in header) + "|"]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return out


def main(argv):
    board = date = None
    runs = []  # (label, dir)
    label = None
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ("--board", "--date", "--label"):
            if i + 1 >= len(argv):
                die(f"{a} needs a value")
            v = argv[i + 1]
            i += 1
            if a == "--board":
                board = v
            elif a == "--date":
                date = v
            else:
                label = v
        elif a.startswith("-") and a != "-":
            die(f"unknown option {a}")
        else:
            runs.append((label if label is not None else os.path.basename(a.rstrip("/")) or a, a))
            label = None
        i += 1
    if label is not None:
        die("--label without a run directory after it")
    if not board or not NAME_RE.match(board):
        die("--board NAME needed (letters, digits, . _ -)")
    if not date or not DATE_RE.match(date):
        die("--date YYYY-MM-DD needed")
    if not runs:
        die("no run directory given")
    labels = [l for l, _ in runs]
    if len(set(labels)) != len(labels):
        die("run labels are not unique; give --label")
    for l in labels:
        if "|" in l or "\n" in l:
            die("run label has a | or newline")
    parsed = [(l, parse_run(d)) for l, d in runs]
    tag = f"observed ({board}, {date})"
    out = []
    hdr = ["frame", "name", "layers", "verdict", "apply median ms", "p10 ms", "p90 ms",
           "min ms", "max ms", "n", "advise median us", "plan+validate median us", "runs"]
    allidx = sorted({i for _, fr in parsed for i in fr})
    for l, fr in parsed:
        out.append(f"### Run {l}: libliftoff apply over n repeats and Rust medians, {tag}")
        out.append("")
        rows = []
        for i in sorted(fr):
            f = fr[i]
            nruns = sum(1 for _, o in parsed if o.get(i, {}).get("n", 0) > 0)
            rows.append([i, f["name"], f.get("layers", "-") if f.get("layers") is not None else "-",
                         f["verdict"], *[ms(f[k]) for k in APPLY], f["n"] or "-",
                         us(f.get("advise")), us(f.get("engine")), nruns])
        out += table(hdr, rows)
        out.append("")
    out.append(f"### Across {len(parsed)} run(s): median and range of the run apply medians, {tag}")
    out.append("")
    rows = []
    for i in allidx:
        vals = [o[i]["apply_med_ns"] for _, o in parsed if i in o and o[i]["n"] > 0]
        first = next(o[i] for _, o in parsed if i in o)
        if vals:
            rows.append([i, first["name"], ms(median(vals)), f"{ms(min(vals))} - {ms(max(vals))}", len(vals)])
        else:
            rows.append([i, first["name"], "-", "-", 0])
    out += table(["frame", "name", "median of run medians ms", "range of run medians ms", "runs"], rows)
    out.append("")
    out.append(f"Figures are {tag}: libliftoff apply times are CLOCK_MONOTONIC wall times of driver_real "
               "(`apply_*_ns`, the repeats only); Rust medians are from `liftoff-crosscheck real`. "
               "`-` means no figure for that frame.")
    print("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1:])
