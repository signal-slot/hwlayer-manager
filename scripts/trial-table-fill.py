#!/usr/bin/env python3
"""Fill the TEST_ONLY column of a trial_advise table from recorded verdicts.

Usage: python3 -I scripts/trial-table-fill.py TABLE VERDICTS
See scripts/trial-table-fill-README.md.  Writes the filled table to stdout.
Exit: 0 ok, 1 scene name mismatch, 2 unreadable or malformed input.
"""
import re
import sys

NOT_MEASURED = "not measured"


def die(code, msg):
    sys.stderr.write("trial-table-fill: %s\n" % msg)
    sys.exit(code)


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read().split("\n")
    except OSError as e:
        die(2, "cannot read %s: %s" % (path, e.strerror))


def parse_verdicts(lines, path):
    out = {}
    for n, raw in enumerate(lines, 1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        tok = line.split()
        where = "%s:%d" % (path, n)
        if len(tok) < 3 or tok[0] != "scene":
            die(2, "%s: expected 'scene <name> accepted|refused ...'" % where)
        name, kind = tok[1], tok[2]
        if name in out:
            die(2, "%s: scene %s given twice" % (where, name))
        if kind == "accepted":
            if len(tok) != 3:
                die(2, "%s: 'accepted' takes no fields" % where)
            out[name] = ("accepted", None, set())
        elif kind == "refused":
            errno, planes = None, set()
            for t in tok[3:]:
                k, _, v = t.partition("=")
                if k == "errno" and v and errno is None:
                    if not re.fullmatch(r"[A-Z][A-Z0-9_]*|[0-9]+", v):
                        die(2, "%s: bad errno %r" % (where, v))
                    errno = v
                elif k == "plane" and v.isdigit():
                    planes.add(int(v))
                else:
                    die(2, "%s: bad field %r" % (where, t))
            if errno is None:
                die(2, "%s: 'refused' needs errno=" % where)
            out[name] = ("refused", errno, planes)
        else:
            die(2, "%s: verdict must be accepted or refused" % where)
    return out


def cell_for(advise, verdict):
    if advise.startswith("hidden"):
        return "n/a"
    if advise.startswith("compose"):
        return "n/a (composed)"
    m = re.match(r"plane (\d+)\b", advise)
    if not m:
        die(2, "cannot classify advise cell %r" % advise)
    kind, errno, planes = verdict
    if kind == "accepted":
        return "yes (observed)"
    s = "no, errno=%s (observed)" % errno
    if int(m.group(1)) in planes:
        s += ", plane named in refusal"
    return s


def main(argv):
    if len(argv) != 3:
        die(2, "usage: trial-table-fill.py TABLE VERDICTS")
    table = read(argv[1])
    verdicts = parse_verdicts(read(argv[2]), argv[2])
    scene = None
    for l in table:
        if l.startswith("scene: "):
            scene = l[7:].strip()
            break
    if scene is None:
        die(2, "%s: no 'scene:' line" % argv[1])
    if scene not in verdicts and len(verdicts) == 1:
        die(1, "scene mismatch: table is %r, verdicts are for %r"
            % (scene, next(iter(verdicts))))
    verdict = verdicts.get(scene)
    out, header, rows = [], False, 0
    for l in table:
        if l.startswith("| view |"):
            header = True
        elif header and l.startswith("| ") and not l.startswith("|---"):
            cells = l.split(" | ")
            if len(cells) != 5 or not cells[4].endswith(" |"):
                die(2, "malformed table row: %r" % l)
            if cells[4] != NOT_MEASURED + " |":
                die(2, "row already filled: %r" % l)
            if verdict is not None:
                cells[4] = cell_for(cells[2], verdict) + " |"
                l = " | ".join(cells)
            rows += 1
        out.append(l)
    if not rows:
        die(2, "%s: no table rows" % argv[1])
    sys.stdout.write("\n".join(out))


main(sys.argv)
