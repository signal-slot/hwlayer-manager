#!/usr/bin/env python3
"""Re-bucket committed generated-sweep result files at a common libliftoff bound.

Usage:
  liftoff-sweep-at-bound.py --bound-ns B [--summary] PATH [PATH ...]

PATH is a `result.txt` file or a directory, which is searched recursively for
`result.txt` files (one per frame chunk; `scripts/liftoff-board-run.sh` writes
one directory per frame). Each PATH argument is one input set, usually one
board's committed raw tree.

For every frame the script prints the class as recorded (`class=` of the frame
line) and an at-bound class: a frame whose `liftoff_apply_ns` is at least B, or
whose recorded class is already `liftoff-timeout`, becomes `liftoff-timeout`;
every other frame keeps its recorded class. A frame that hit a *smaller*
recorded bound cannot be re-bucketed at all: it stays
`liftoff-timeout (below bound, unknown at B)` and is counted apart, because
what libliftoff would do with more time is not measured.

The recorded bound of a `result.txt` is the `timeout_ns=` line of the
`header.txt` next to it (`timeout_ns=default` means the C driver's own 60 s
default). Frames whose recorded bound is not recorded are counted and listed. A
`result.txt` without a `done frames=` line, or whose count does not match its
frame lines, is refused as truncated.

Output: markdown, per input set and combined, per family: class counts as
recorded, at-bound class counts, and the below-bound frames. Times are printed
in ns only. `--summary` prints the counts and leaves out the per-frame rows.

The at-bound classes are **inferred, not observed**: libliftoff with a shorter
deadline may return a different partial allocation, not only time out (read
from source: the C driver keeps the best allocation found when its deadline
hits). No board was run to produce this output. Exit 0 ok, 2 input error.
Python 3 standard library only.
"""
import argparse
import os
import sys

DRIVER_DEFAULT_NS = 60_000_000_000  # driver_real's own default (liftoff-board-run.sh README)
TIMEOUT = "liftoff-timeout"
BELOW = "liftoff-timeout (below bound, unknown at B)"
UNCLASSIFIED = "unclassified"
NOT_RECORDED = "not recorded"

CAVEAT = [
    "The at-bound classes below are **inferred, not observed**: no board was run "
    "for this output. libliftoff with a shorter deadline may return a different "
    "partial allocation, not only time out (read from source: the C driver keeps "
    "the best allocation found when its deadline hits). So a frame counted as "
    "`%s` at B says only that its recorded apply time reached B, and a frame that "
    "kept its class did so because it finished inside a recorded bound at or above "
    "B. A frame that hit a recorded bound below B is unknown at B and counted "
    "apart as `%s`." % (TIMEOUT, BELOW),
    "",
    "Portability evidence only: no M1, M2 or M3 claim, no hardware milestone "
    "claim, no timing claim.",
]


class InputError(Exception):
    pass


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError as e:
        raise InputError("%s: %s" % (path, e.strerror))


def find_results(path):
    """result.txt paths under PATH: the file itself, or a recursive search."""
    if os.path.isfile(path):
        if os.path.basename(path) != "result.txt":
            raise InputError("%s: not a result.txt file" % path)
        return [path]
    if not os.path.isdir(path):
        raise InputError("%s: no such file or directory" % path)
    found = []
    for root, dirs, files in os.walk(path):
        dirs.sort()
        if "result.txt" in files:
            found.append(os.path.join(root, "result.txt"))
    found.sort()
    if not found:
        raise InputError("%s: no result.txt below it" % path)
    return found


def recorded_bound(result_path):
    """(bound or None, label) from the header.txt next to a result.txt."""
    header = os.path.join(os.path.dirname(result_path), "header.txt")
    if not os.path.isfile(header):
        return None, NOT_RECORDED
    for line in read(header).splitlines():
        line = line.strip()
        if not line.startswith("timeout_ns="):
            continue
        val = line.split("=", 1)[1].strip()
        if val.isdigit():
            return int(val), "%d ns" % int(val)
        if val == "default":
            return DRIVER_DEFAULT_NS, "driver default (%d ns)" % DRIVER_DEFAULT_NS
        raise InputError("%s: timeout_ns=%s is not a number or 'default'" % (header, val))
    return None, NOT_RECORDED


def family(name):
    return name.partition(".")[0] if "." in name else name


def parse_frames(text, path):
    out, done = [], None
    for raw in text.splitlines():
        line = raw.strip()
        if line.startswith("done frames="):
            n = line.split("=", 1)[1].strip()
            done = int(n) if n.isdigit() else None
            continue
        if not line.startswith("frame "):
            continue
        parts = line.split(" ")
        if len(parts) < 3:
            raise InputError("%s: bad frame line: %s" % (path, line[:60]))
        rec = {"index": parts[1], "name": parts[2]}
        for tok in parts[3:]:
            k, sep, v = tok.partition("=")
            if sep:
                rec[k] = v
        if "class" not in rec:
            rec["class"] = UNCLASSIFIED
        out.append(rec)
    if not out:
        raise InputError("%s: no frame lines" % path)
    if done is None:
        raise InputError("%s: no 'done frames=' line (truncated file?)" % path)
    if done != len(out):
        raise InputError("%s: done frames=%d but %d frame lines" % (path, done, len(out)))
    return out


def apply_ns(rec):
    v = rec.get("liftoff_apply_ns")
    return int(v) if v and v.isdigit() else None


def at_bound(rec, bound, b):
    """(class, why) for one frame at the bound B (ns)."""
    cls = rec["class"]
    ap = apply_ns(rec)
    if cls == TIMEOUT:
        if bound is not None and bound < b:
            return BELOW, "recorded class is already %s and the recorded bound is below B" % TIMEOUT
        return TIMEOUT, "recorded class is already %s" % TIMEOUT
    if ap is None:
        return cls, "kept: the frame has no liftoff_apply_ns"
    if bound is None:
        if ap >= b:
            return TIMEOUT, "apply %d ns >= B, recorded bound %s" % (ap, NOT_RECORDED)
        return cls, "kept: apply %d ns is below B, recorded bound %s" % (ap, NOT_RECORDED)
    if bound < b and ap >= bound:
        return BELOW, "hit the recorded bound %d ns, which is below B: unknown at B" % bound
    if ap >= b:
        return TIMEOUT, "apply %d ns >= B, recorded bound %d ns" % (ap, bound)
    return cls, "kept: apply %d ns is below B and below the recorded bound %d ns" % (ap, bound)


def bump(d, key):
    d[key] = d.get(key, 0) + 1


def collect(paths, b):
    """One entry per PATH argument: its frames with recorded and at-bound class."""
    sets = []
    for p in paths:
        files = find_results(p)
        base = os.path.abspath(p) if os.path.isdir(p) else os.path.dirname(os.path.abspath(p))
        entry = {"label": p, "files": files, "rows": [], "bounds": {}}
        for f in files:
            bound, blabel = recorded_bound(f)
            bump(entry["bounds"], blabel)
            short = os.path.relpath(f, base)
            for rec in parse_frames(read(f), f):
                cls, why = at_bound(rec, bound, b)
                entry["rows"].append({
                    "file": short, "family": family(rec["name"]), "frame": rec["name"],
                    "recorded": rec["class"], "at": cls,
                    "apply": apply_ns(rec), "why": why,
                })
        sets.append(entry)
    return sets


def esc(s):
    return str(s).replace("|", "\\|")


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(esc(c) for c in r) + " |" for r in rows]
    return out


def count_table(rows, key):
    """One row per family, then a total: the frames carrying each class."""
    classes = sorted({r[key] for r in rows})
    fams = {}
    for r in rows:
        bump(fams.setdefault(r["family"], {}), r[key])
    head = ["family", "frames"] + classes
    out = []
    for f in sorted(fams):
        d = fams[f]
        out.append([f, sum(d.values())] + [d.get(c, 0) for c in classes])
    tot = {}
    for r in rows:
        bump(tot, r[key])
    out.append(["total", len(rows)] + [tot.get(c, 0) for c in classes])
    return table(head, out)


def render_set(s, b):
    bounds = ", ".join("%s (%d file(s))" % (k, v) for k, v in sorted(s["bounds"].items()))
    below = [r for r in s["rows"] if r["at"] == BELOW]
    out = ["## %s" % s["label"], "",
           "%d result.txt file(s), %d frames. Recorded bound(s): %s."
           % (len(s["files"]), len(s["rows"]), bounds), "",
           "### Classes as recorded, per family", ""]
    out += count_table(s["rows"], "recorded")
    out += ["", "### At-bound classes, per family (B = %d ns)" % b, ""]
    out += count_table(s["rows"], "at")
    out += ["", "### Frames below the bound, counted apart (%d)" % len(below), ""]
    if below:
        fams = {}
        for r in below:
            bump(fams, r["family"])
        out += table(["family", "frames"],
                     [[f, n] for f, n in sorted(fams.items())] + [["total", len(below)]])
    else:
        out.append("None.")
    out.append("")
    return out


def render_frames(sets):
    out = ["## Every frame: class as recorded and at-bound class", ""]
    for s in sets:
        out += ["### %s" % s["label"], "",
                "| file | frame | family | recorded class | apply_ns | at-bound class | why |",
                "|---|---|---|---|---|---|---|"]
        for r in s["rows"]:
            out.append("| %s | %s | %s | %s | %s | %s | %s |" % (
                esc(r["file"]), esc(r["frame"]), esc(r["family"]), esc(r["recorded"]),
                "-" if r["apply"] is None else r["apply"], esc(r["at"]), esc(r["why"])))
        out.append("")
    return out


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--bound-ns", type=int, required=True,
                    help="the libliftoff per-frame bound B, in ns")
    ap.add_argument("--summary", action="store_true",
                    help="counts only, no per-frame rows")
    ap.add_argument("paths", nargs="+")
    a = ap.parse_args(argv)
    if a.bound_ns <= 0:
        sys.stderr.write("error: --bound-ns must be positive\n")
        return 2
    b = a.bound_ns
    try:
        sets = collect(a.paths, b)
    except InputError as e:
        sys.stderr.write("error: %s\n" % e)
        return 2
    allrows = [r for s in sets for r in s["rows"]]
    rec_classes = sorted({r["recorded"] for r in allrows})
    at_classes = sorted({r["at"] for r in allrows})
    out = ["# Generated sweep frames re-bucketed at a libliftoff bound of %d ns" % b, ""]
    out += CAVEAT
    out += ["", "Bound B: `--bound-ns %d` ns." % b, ""]
    out += ["## Per input set", ""]
    out += [l for s in sets for l in render_set(s, b)]
    out += ["## All inputs combined", "",
            "%d input set(s), %d frames." % (len(sets), len(allrows)), "",
            "| input | frames | re-bucketed | %s | %s |" % (esc(TIMEOUT), esc(BELOW)),
            "|" + "---|" * 5]
    for s in sets:
        rows = s["rows"]
        out.append("| %s | %d | %d | %d | %d |" % (
            esc(s["label"]), len(rows),
            sum(1 for r in rows if r["at"] != r["recorded"]),
            sum(1 for r in rows if r["at"] == TIMEOUT),
            sum(1 for r in rows if r["at"] == BELOW)))
    out.append("| total | %d | %d | %d | %d |" % (
        len(allrows),
        sum(1 for r in allrows if r["at"] != r["recorded"]),
        sum(1 for r in allrows if r["at"] == TIMEOUT),
        sum(1 for r in allrows if r["at"] == BELOW)))
    out += ["", "`re-bucketed` counts frames whose at-bound class differs from the "
                "class as recorded; the two class columns are included in the frames "
                "column, not added to it.", "",
            "### Classes as recorded, per family, all inputs", ""]
    out += count_table(allrows, "recorded")
    out += ["", "### At-bound classes, per family, all inputs", ""]
    out += count_table(allrows, "at")
    out += ["", "Recorded classes seen: %s. At-bound classes seen: %s."
            % (", ".join("`%s`" % c for c in rec_classes),
               ", ".join("`%s`" % c for c in at_classes)), ""]
    if a.summary:
        out += ["Per-frame rows: not printed (--summary).", ""]
    else:
        out += render_frames(sets)
    sys.stdout.write("\n".join(out) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))