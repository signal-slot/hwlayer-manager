#!/usr/bin/env python3
"""Print a per-run Markdown table from files of RUN and METRIC lines.

Usage:
  metrics-table.py [--metrics ID,ID,...] RUNFILE [RUNFILE ...]

Each RUNFILE holds the RUN/METRIC lines of one run (as printed by
trace-to-metrics.py; format in metrics-table-README.md). One table row per
file, in the given order: run label (RUN run= field, else the file name
without its extension), date (RUN date=), then one column per metric id.
A metric absent from a run, or with an empty value, prints 'not measured'.
Lines that are neither RUN nor METRIC are ignored. No statistics are computed.
Exit 0 ok, 2 input error (unreadable file, missing/bad/conflicting date,
METRIC without id=, a metric id repeated in one file, bad --metrics).
Python 3 standard library only.
"""
import argparse
import os
import re
import sys

KV_RE = re.compile(r'(\w+)=("[^"]*"|.*?)(?= \w+=|$)')
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
NOT_MEASURED = "not measured"


class InputError(Exception):
    pass


def parse_fields(rest):
    out = {}
    for k, v in KV_RE.findall(rest.strip()):
        out[k] = v[1:-1] if len(v) >= 2 and v[0] == '"' and v[-1] == '"' else v.strip()
    return out


def read_run(path):
    try:
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
    except (OSError, UnicodeDecodeError) as e:
        raise InputError("cannot read %s: %s" % (path, e))
    date, label, metrics, order = None, None, {}, []
    for line in lines:
        kind, _, rest = line.strip().partition(" ")
        if kind == "RUN":
            f = parse_fields(rest)
            d = f.get("date", "")
            if not DATE_RE.match(d):
                raise InputError("%s: RUN line without a valid date=YYYY-MM-DD" % path)
            if date is not None and d != date:
                raise InputError("%s: RUN dates differ (%s, %s)" % (path, date, d))
            date = d
            if label is None and f.get("run"):
                label = f["run"]
        elif kind == "METRIC":
            f = parse_fields(rest)
            if not f.get("id"):
                raise InputError("%s: METRIC line without id=" % path)
            if f["id"] in metrics:
                raise InputError("%s: metric %s appears twice" % (path, f["id"]))
            order.append(f["id"])
            metrics[f["id"]] = f
    if date is None:
        raise InputError("%s: no RUN line with a date" % path)
    if label is None:
        label = os.path.splitext(os.path.basename(path))[0]
    return {"label": label, "date": date, "metrics": metrics, "order": order}


def esc(s):
    return s.replace("|", "\\|")


def cell(m):
    if m is None or not m.get("value", "").strip():
        return NOT_MEASURED
    v = m["value"].strip()
    return v + " " + m["unit"] if m.get("unit") else v


def render(runs, ids):
    out = ["| Run | Date | " + " | ".join(esc(i) for i in ids) + " |",
           "| --- | --- |" + " --- |" * len(ids)]
    for r in runs:
        cells = [r["label"], r["date"]] + [cell(r["metrics"].get(i)) for i in ids]
        out.append("| " + " | ".join(esc(c) for c in cells) + " |")
    return "\n".join(out) + "\n"


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--metrics", help="comma-separated metric ids: chooses and orders the columns")
    ap.add_argument("runs", nargs="+", metavar="RUNFILE")
    a = ap.parse_args(argv)
    try:
        ids = None
        if a.metrics is not None:
            ids = [i.strip() for i in a.metrics.split(",")]
            if not all(ids) or len(set(ids)) != len(ids):
                raise InputError("--metrics: empty or repeated id in %r" % a.metrics)
        runs = [read_run(p) for p in a.runs]
    except InputError as e:
        sys.stderr.write("metrics-table: %s\n" % e)
        return 2
    if ids is None:
        ids = []
        for r in runs:
            ids += [i for i in r["order"] if i not in ids]
    sys.stdout.write(render(runs, ids))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
