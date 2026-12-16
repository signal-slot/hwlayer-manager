#!/usr/bin/env python3
"""Set board results next to the fake model's predicted class per frame.

Usage:
  liftoff-sweep-vs-fake.py [--model full|structural] [--max-rows N]
      --predicted FILE [FILE ...] --board FILE [FILE ...]

--predicted: output of `liftoff-crosscheck run` (one per generated chunk file;
  its "== all frames ==" lines `[..] model=M frame=NAME class=C ...`) or a
  sweep's findings.txt (the same lines, but only for non-agreement frames).
--board: result files of `liftoff-crosscheck real` (`frame IDX NAME ... class=C`).
Frames are joined by name. Family = frame name up to the first dot.
Prints markdown: per family a matrix (rows predicted class, columns board
class) and the frames where the two groups differ (at most --max-rows).
A frame with no predicted line is predicted `no-prediction`.
No hardware claim: the predicted class is the host model's, the board class
is whatever the given files say. Exit 0 ok, 2 input error. Stdlib only.
"""
import argparse
import re
import sys
from collections import OrderedDict

PRED_RE = re.compile(r"\bmodel=(\S+) frame=(\S+) class=(\S+)")
KV = re.compile(r"^(\w+)=(.*)$")

# Coarse groups so the two class vocabularies can be compared.
GROUP = {
    "both-accept": "accept", "same-split": "accept",
    "advise-more-planes": "accept", "liftoff-more-planes": "accept",
    "both-reject": "reject",
    "core-only": "split", "liftoff-only": "split", "verdict-disagree": "split",
}


def group(cls):
    if cls in GROUP:
        return GROUP[cls]
    return "other"


class InputError(Exception):
    pass


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError as e:
        raise InputError("%s: %s" % (path, e.strerror))


def load_pred(paths, model):
    pred = {}
    for p in paths:
        n = 0
        for line in read(p).splitlines():
            m = PRED_RE.search(line)
            if m and m.group(1) == model:
                if pred.get(m.group(2), m.group(3)) != m.group(3):
                    raise InputError("%s: frame %s has two different predicted classes"
                                     % (p, m.group(2)))
                pred[m.group(2)] = m.group(3)
                n += 1
        if n == 0:
            raise InputError("%s: no 'model=%s frame=.. class=..' lines" % (p, model))
    return pred


def load_board(paths):
    out = OrderedDict()
    for p in paths:
        done = None
        for raw in read(p).splitlines():
            line = raw.strip()
            if line.startswith("done frames="):
                done = line
            if not line.startswith("frame "):
                continue
            parts = line.split(" ")
            if len(parts) < 3:
                raise InputError("%s: bad frame line: %s" % (p, line[:60]))
            rec = {"name": parts[2]}
            for w in parts[3:]:
                m = KV.match(w)
                if m:
                    rec[m.group(1)] = m.group(2)
            if "class" not in rec:
                raise InputError("%s: frame %s has no class=" % (p, parts[2]))
            if parts[2] in out:
                raise InputError("%s: frame %s also in an earlier board file" % (p, parts[2]))
            out[parts[2]] = rec
        if done is None:
            raise InputError("%s: no 'done frames=' line (truncated file?)" % p)
    return out


def esc(s):
    return s.replace("|", "\\|")


def render(pred, board, model, max_rows):
    fams = OrderedDict()
    diffs = []
    for name, rec in board.items():
        fam = name.split(".", 1)[0]
        pc = pred.get(name, "no-prediction")
        bc = rec["class"]
        fams.setdefault(fam, OrderedDict()).setdefault(pc, OrderedDict())
        row = fams[fam][pc]
        row[bc] = row.get(bc, 0) + 1
        if group(pc) != group(bc):
            diffs.append((fam, name, pc, bc, rec))
    out = ["# Board class against fake-model prediction", "",
           "Predicted class: fake model setting `%s` (host). Board class: `real` "
           "agreement class (Rust `advise` against libliftoff). Joined by frame "
           "name; %d board frames, %d with a prediction. No hardware claim is made "
           "by this output." % (model, len(board), sum(1 for n in board if n in pred)), ""]
    extra = [n for n in pred if n not in board]
    if extra:
        out += ["Predicted frames with no board result: %d." % len(extra), ""]
    for fam, rows in fams.items():
        cols = sorted({c for r in rows.values() for c in r})
        out += ["## Family `%s`" % fam, "",
                "| predicted \\ board | " + " | ".join(esc(c) for c in cols) + " | total |",
                "|---|" + "---|" * (len(cols) + 1)]
        for pc in sorted(rows):
            r = rows[pc]
            out.append("| %s | %s | %d |" % (esc(pc),
                       " | ".join(str(r.get(c, 0)) for c in cols), sum(r.values())))
        out.append("")
    out += ["## Frames where predicted and board group differ", "",
            "Groups: accept (both-accept, same-split, *-more-planes), reject, "
            "split (one side accepts), other. %d frames differ." % len(diffs), ""]
    if diffs:
        out += ["| frame | predicted | board | advise | engine | liftoff |",
                "|---|---|---|---|---|---|"]
        for fam, name, pc, bc, rec in diffs[:max_rows]:
            out.append("| %s | %s | %s | %s | %s | %s |" % (
                esc(name), esc(pc), esc(bc), esc(rec.get("advise", "-")),
                esc(rec.get("engine", "-")), esc(rec.get("liftoff", "-"))))
        if len(diffs) > max_rows:
            out += ["", "%d more not listed (--max-rows %d)." % (len(diffs) - max_rows, max_rows)]
    return "\n".join(out) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", choices=["full", "structural"], default="full")
    ap.add_argument("--max-rows", type=int, default=50)
    ap.add_argument("--predicted", nargs="+", required=True)
    ap.add_argument("--board", nargs="+", required=True)
    a = ap.parse_args()
    try:
        pred = load_pred(a.predicted, a.model)
        board = load_board(a.board)
        sys.stdout.write(render(pred, board, a.model, max(a.max_rows, 0)))
    except InputError as e:
        sys.stderr.write("error: %s\n" % e)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
