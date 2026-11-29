#!/usr/bin/env python3
"""Turn liftoff-crosscheck `real` result files into markdown tables.

Usage:
  liftoff-real-table.py [--board LABEL] FILE [FILE ...]

Per file: the header as a versions table, one table per frame (each planner's
assignment, verdict, refusals, median and p99 time), the agreement class, and
a summary count per class. Times are tagged `observed (<board>, <date>)`, the
date taken from the file's header and the board label from --board (default:
the header's `origin`). A time that is absent prints `not measured`.
Exit 0 ok, 2 input error. Python 3 standard library only.
"""
import argparse
import re
import sys

DONE_RE = re.compile(r"^done frames=(\d+)$")


class InputError(Exception):
    pass


def parse(text, name):
    header, notes, frames, classes, done = {}, [], [], None, None
    for raw in text.splitlines():
        line = raw.strip()
        if not line:
            continue
        if line.startswith("#"):
            key, sep, val = line[1:].strip().partition(": ")
            if not sep:
                if not header and not frames:
                    header["format"] = line[1:].strip()
                continue
            if key == "note":
                notes.append(val)
            elif key == "classes":
                classes = val
            else:
                header[key] = val
            continue
        m = DONE_RE.match(line)
        if m:
            done = int(m.group(1))
            continue
        parts = line.split(" ")
        if parts[0] != "frame" or len(parts) < 3:
            raise InputError("%s: unrecognised line: %s" % (name, line[:60]))
        rec = {"index": parts[1], "name": parts[2]}
        for w in parts[3:]:
            k, sep, v = w.partition("=")
            if sep:
                rec[k] = v
        frames.append(rec)
    if done is None:
        raise InputError("%s: no 'done frames=' line (truncated file?)" % name)
    if done != len(frames):
        raise InputError("%s: done frames=%d but %d frame lines" % (name, done, len(frames)))
    return header, notes, frames, classes


def fmt_ns(v):
    if v is None or not v.isdigit():
        return None
    n = int(v)
    if n >= 1_000_000:
        return "%.3f ms" % (n / 1e6)
    if n >= 1000:
        return "%.1f us" % (n / 1e3)
    return "%d ns" % n


def cell(v):
    return (v if v else "-").replace("|", "\\|")


def assignment(planes):
    if not planes or planes == "-":
        return "none"
    return planes.replace(",", " ")


def tag(label, date):
    return "observed (%s, %s)" % (label, date)


def time_cells(rec, key, label, date):
    med, p99 = fmt_ns(rec.get(key + "_median_ns")), fmt_ns(rec.get(key + "_p99_ns"))
    if med is None or p99 is None:
        return "not measured", "not measured"
    t = tag(label, date)
    return "%s %s" % (med, t), "%s %s" % (p99, t)


NM = "not measured"


def rows_for(rec, label, date):
    rows = []
    if "advise" in rec:
        m, p = time_cells(rec, "advise", label, date)
        rows.append(("advise", rec["advise"], rec.get("advise_placed"),
                     assignment(rec.get("advise_planes")),
                     rec.get("advise_composed", "-"), rec.get("advise_refusals", "-"), m, p))
    if "plan" in rec:
        rows.append(("engine plan (static)", rec["plan"], None, "-", "-", "-", NM, NM))
    if "engine" in rec:
        m, p = time_cells(rec, "engine", label, date)
        rows.append(("engine validate", rec["engine"], None,
                     assignment(rec.get("engine_planes")), "-",
                     rec.get("engine_refusals", "-"), m, p))
    lo = rec.get("liftoff", "not-run")
    if "liftoff_placed" in rec:
        t = tag(label, date)
        ap, te = fmt_ns(rec.get("liftoff_apply_ns")), fmt_ns(rec.get("liftoff_test_ns"))
        # the driver's own figures are single samples: no median, no p99
        rows.append(("libliftoff", lo, rec["liftoff_placed"],
                     assignment(rec.get("liftoff_planes")), rec.get("liftoff_composed", "-"),
                     "-",
                     NM if te is None else "test %s %s (single sample)" % (te, t),
                     NM if ap is None else "apply %s %s (single sample)" % (ap, t)))
    else:
        rows.append(("libliftoff", lo, None, "-", "-", "-", NM, NM))
    return rows


def render(path, text, board):
    header, notes, frames, classes = parse(text, path)
    date = header.get("date", "date unknown")
    label = board or header.get("origin") or "board unknown"
    out = ["## %s" % path.rsplit("/", 1)[-1], ""]
    out += ["### Versions and run", "", "| key | value |", "|---|---|"]
    for k, v in header.items():
        if k in ("claim", "timing"):
            continue
        out.append("| %s | %s |" % (cell(k), cell(v)))
    out.append("| board label | %s |" % cell(label))
    out += ["", "Timing: %s" % header.get("timing", "not stated"),
            "", "Claim: %s" % header.get("claim", "not stated")]
    for n in notes:
        out.append("")
        out.append("Note: %s" % n)
    out.append("")
    counts = {}
    for rec in frames:
        cls = rec.get("class", "unclassified")
        counts[cls] = counts.get(cls, 0) + 1
        out.append("### Frame %s `%s`" % (rec["index"], rec["name"]))
        out.append("")
        out.append("layers=%s alpha0=%s class=`%s`%s" % (
            rec.get("layers", "?"), rec.get("alpha0", "-"), cls,
            " skipped=`%s`" % rec["skipped"] if "skipped" in rec else ""))
        out.append("")
        out.append("| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |")
        out.append("|---|---|---|---|---|---|---|---|")
        for r in rows_for(rec, label, date):
            out.append("| " + " | ".join(cell(c) for c in r) + " |")
        out.append("")
    out += ["### Summary", "", "| class | frames |", "|---|---|"]
    for cls in sorted(counts):
        out.append("| %s | %d |" % (cell(cls), counts[cls]))
    out.append("| total | %d |" % len(frames))
    out.append("")
    return "\n".join(out)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--board", help="board label for the time tags (default: header origin)")
    ap.add_argument("files", nargs="+")
    args = ap.parse_args(argv)
    outs = []
    try:
        for p in args.files:
            try:
                with open(p, encoding="utf-8") as f:
                    text = f.read()
            except OSError as e:
                raise InputError("%s: %s" % (p, e.strerror))
            outs.append(render(p, text, args.board))
    except InputError as e:
        sys.stderr.write("error: %s\n" % e)
        return 2
    print("\n".join(outs))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
