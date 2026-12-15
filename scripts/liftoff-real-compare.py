#!/usr/bin/env python3
"""Compare two liftoff-crosscheck `real` result files frame by frame.

Usage:
  liftoff-real-compare.py [--old-label L] [--new-label L] OLD_result.txt NEW_result.txt

Markdown output: a header-key table (old vs new), one row per frame matched by
frame index and name (libliftoff verdict / placed / composed, agreement class,
change = same | changed | newly-compared | no-longer-compared | only-old | only-new), and counts per change kind.
Timings are left out. Result-line keys it does not know are ignored.
Exit 0 ok, 2 input error. Python 3 standard library only.
"""
import argparse
import re
import sys

DONE_RE = re.compile(r"^done frames=(\d+)$")


CHANGES = ("same", "changed", "newly-compared", "no-longer-compared", "only-old", "only-new")


class InputError(Exception):
    pass


def parse(text, name):
    """Same conventions as liftoff-real-table.py (copied, minimal)."""
    header, frames, done = {}, [], None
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
            if key not in ("note", "classes"):
                header[key] = val
            continue
        m = DONE_RE.match(line)
        if m:
            done = int(m.group(1))
            continue
        parts = line.split(" ")
        if parts[0] != "frame" or len(parts) < 3 or not parts[1].isdigit():
            raise InputError("%s: unrecognised line: %s" % (name, line[:60]))
        rec = {"index": int(parts[1]), "name": parts[2]}
        for w in parts[3:]:
            k, sep, v = w.partition("=")
            if sep:
                rec[k] = v
        frames.append(rec)
    if done is None:
        raise InputError("%s: no 'done frames=' line (truncated file?)" % name)
    if done != len(frames):
        raise InputError("%s: done frames=%d but %d frame lines" % (name, done, len(frames)))
    return header, frames


def cell(v):
    return (v if v else "-").replace("|", "\\|")


def lo_cells(rec):
    if rec is None:
        return ("-", "-", "-", "-")
    return (rec.get("liftoff", "not-run"), rec.get("liftoff_placed", "-"),
            rec.get("liftoff_composed", "-"), rec.get("class", "unclassified"))


def lo_ran(rec):
    """True when libliftoff gave a verdict (accept or reject), not skipped/not-run."""
    v = rec.get("liftoff", "not-run")
    return v == "accept" or v.startswith("reject:")


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            return parse(f.read(), path)
    except OSError as e:
        raise InputError("%s: %s" % (path, e.strerror))
    except UnicodeDecodeError:
        raise InputError("%s: not valid UTF-8" % path)


def render(old, new, ol, nl):
    oh, of = old
    nh, nf = new
    out = ["## Comparison: %s -> %s" % (ol, nl), "",
           "### Header", "", "| key | %s | %s |" % (cell(ol), cell(nl)), "|---|---|---|"]
    skip = ("claim", "timing")
    keys = [k for k in oh if k not in skip]
    keys += [k for k in nh if k not in keys and k not in skip]
    for k in keys:
        out.append("| %s | %s | %s |" % (cell(k), cell(oh.get(k)), cell(nh.get(k))))
    out += ["", "Timings are not compared. Provenance: old observed (%s, %s), "
            "new observed (%s, %s)."
            % (oh.get("origin", "origin unknown"), oh.get("date", "date unknown"),
               nh.get("origin", "origin unknown"), nh.get("date", "date unknown")),
            "", "### Frames", "",
            "| frame | name | %s libliftoff | %s placed | %s composed | %s libliftoff | %s placed | %s composed | %s class | %s class | change |"
            % ((ol,) * 3 + (nl,) * 3 + (ol, nl)),
            "|---|---|---|---|---|---|---|---|---|---|---|"]
    om = {(r["index"], r["name"]): r for r in of}
    nm = {(r["index"], r["name"]): r for r in nf}
    counts = dict.fromkeys(CHANGES, 0)
    for key in sorted(set(om) | set(nm)):
        o, n = om.get(key), nm.get(key)
        oc, nc = lo_cells(o), lo_cells(n)
        if n is None:
            ch = "only-old"
        elif o is None:
            ch = "only-new"
        else:
            if oc == nc:
                ch = "same"
            elif not lo_ran(o) and lo_ran(n):
                ch = "newly-compared"  # e.g. skipped:crtc-inactive before, a verdict now
            elif lo_ran(o) and not lo_ran(n):
                ch = "no-longer-compared"
            else:
                ch = "changed"
        counts[ch] += 1
        out.append("| %d | %s | %s | %s | %s | %s |" % (
            key[0], cell(key[1]), " | ".join(cell(c) for c in oc[:3] + nc[:3]),
            cell(oc[3]), cell(nc[3]), ch))
    out += ["", "### Summary", "", "| change | frames |", "|---|---|"]
    for k in CHANGES:
        out.append("| %s | %d |" % (k, counts[k]))
    out.append("| total | %d |" % sum(counts.values()))
    out.append("")
    return "\n".join(out)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--old-label", default="old")
    ap.add_argument("--new-label", default="new")
    ap.add_argument("old")
    ap.add_argument("new")
    args = ap.parse_args(argv)
    try:
        old, new = load(args.old), load(args.new)
    except InputError as e:
        sys.stderr.write("error: %s\n" % e)
        return 2
    print(render(old, new, args.old_label, args.new_label))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
