#!/usr/bin/env python3
"""Cross-board comparison table from per-board median/spread summaries.

See scripts/board-compare-table-README.md. Standard library only.
Exit 0 ok, 2 input error.
"""
import re
import shlex
import sys

# row name -> accepted METRIC ids
ROWS = [
    ("commit_to_latched", ("commit_to_latched", "M-2a.median")),
    ("latched_to_released", ("latched_to_released",)),
    ("late_frames", ("late_frames", "M-3.late")),
    ("dropped", ("dropped", "M-3.dropped")),
    ("timeouts", ("timeouts", "M-3.timeouts")),
    ("cpu", ("cpu",)),
    ("rss", ("rss",)),
]
NOT_AVAILABLE = ("bandwidth", "power")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
# top_format=F also inside a metrics-summary.py label (variant=top_format=F).
VARIANT_RE = re.compile(
    r"(^|\s)variant=(plane-alpha|yuv-top)(?=[\s,]|$)|(^|[\s,=])top_format=[^\s,]")


def die(msg):
    print("board-compare-table: " + msg, file=sys.stderr)
    sys.exit(2)


def parse(path):
    try:
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
    except (OSError, UnicodeDecodeError) as e:
        die("%s: cannot read: %s" % (path, e))
    meta = {}
    metrics = {}
    variant = False
    for n, line in enumerate(lines, 1):
        s = line.strip()
        m = re.match(r"#\s*(date|board|page)\s*[:=]\s*(.*)$", s)
        if m:
            key, val = m.group(1), m.group(2).strip()
            if key in meta and meta[key] != val:
                die("%s:%d: two different '# %s:' lines" % (path, n, key))
            meta[key] = val
            continue
        if VARIANT_RE.search(s):
            variant = True
        if s.startswith("METRIC "):
            try:
                toks = shlex.split(s[7:])
            except ValueError:
                die("%s:%d: bad METRIC line" % (path, n))
            kv = dict(t.split("=", 1) for t in toks if "=" in t)
            mid = kv.get("id")
            if mid is None or "median" not in kv:
                continue
            metrics[mid] = (kv["median"], kv.get("spread"), kv.get("unit"))
    if "date" not in meta:
        die("%s: no '# date: YYYY-MM-DD' line" % path)
    if not DATE_RE.match(meta["date"]):
        die("%s: bad date %r" % (path, meta["date"]))
    for k in ("board", "page"):
        if not meta.get(k):
            die("%s: no '# %s:' line" % (path, k))
        if "|" in meta[k]:
            die("%s: '|' not allowed in # %s" % (path, k))
    return {"path": path, "meta": meta, "metrics": metrics, "variant": variant}


def cell(board, ids):
    for mid in ids:
        if mid in board["metrics"]:
            med, spr, unit = board["metrics"][mid]
            if "|" in med + (spr or "") + (unit or ""):
                die("%s: '|' in metric value" % board["path"])
            text = med + (" " + unit if unit else "")
            if spr is not None:
                text += " (" + spr + ")"
            return "%s [observed %s]" % (text, board["meta"]["date"])
    return "not measured"


def main(argv):
    if not argv or argv[0] in ("-h", "--help"):
        print("usage: board-compare-table.py FILE [FILE...]", file=sys.stderr)
        return 2
    boards = [parse(p) for p in argv]
    heads = [b["meta"]["board"] + (" (variant)" if b["variant"] else "") for b in boards]
    out = ["| metric | " + " | ".join(heads) + " |",
           "|---|" + "---|" * len(boards)]
    for row, ids in ROWS:
        out.append("| %s | %s |" % (row, " | ".join(cell(b, ids) for b in boards)))
    for row in NOT_AVAILABLE:
        out.append("| %s | %s |" % (row, " | ".join("not available" for _ in boards)))
    out += ["", "Cited pages:", ""]
    for b in boards:
        out.append("- %s (%s, observed %s)" % (b["meta"]["page"], b["meta"]["board"], b["meta"]["date"]))
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
