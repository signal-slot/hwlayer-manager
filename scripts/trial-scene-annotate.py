#!/usr/bin/env python3
"""Fill the compositor= fields of a trial scene from two DRM state dumps.

  trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]

SCENE is a trial_advise scene (docs/wp5-trial-advise.md).  DUMP_A and DUMP_B
are two reads of the DRI debugfs `state` file of the same scene (trial plan
5.D.1), parsed with drm-state-assign.py, whose parser is loaded from this
directory as a module; it is not copied.

The two dumps must agree on the active planes (the --diff rule of
drm-state-assign.py: CRTC, fb size, format, modifier, src, dst, zpos).  If
they do not, the scene is refused: a message with the differences goes to
stderr, nothing goes to stdout, the exit status is 1.

Matching: each scene layer is matched to an active plane by all three of
  - the crtc-pos destination rectangle (the layer's dst=x,y,w,h -> WxH+X+Y),
  - the framebuffer size (the layer's size=WxH -> the dump's size=), and
  - the framebuffer format (the layer's format=<fourcc>).
src, zpos and modifier are not compared.  The annotated scene goes to
stdout: matched views get `compositor=plane:<id>`, views with no matching
plane get `compositor=renderer` (the compositor drew them into another
buffer).  A layer's existing compositor= token is replaced in place, a
missing one is appended at the end of the line's code, before any `#`
comment.  Every other token, comment and line is kept, in order.

The CRTC whose active planes take part in matching is --crtc N if given,
else the scene's `output` line (the output id is the CRTC id here), else
every active plane.  A plane that matches no view (for example Weston's
primary plane carrying the renderer's output) is listed on stderr as
`unmatched plane <id> (renderer output?)`.

Ambiguous matches - a layer matching two planes, or a plane matched by two
layers - are reported on stderr and their layer lines are left exactly as
they are; the exit status is then 3, while unambiguous views are still
annotated.

Exit status:
  0  the scene was annotated (stdout)
  1  the two dumps do not agree on the active planes
  2  usage or input error (unreadable file, a scene trial_advise could not
     read, a dump without a plane[N] block)
  3  an ambiguous match; the involved layers are left unannotated

Python 3 standard library only; run with:
  python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]
It reads only the text files named on the command line and never opens
debugfs itself.  See scripts/trial-scene-annotate-README.md.
"""
import importlib.util
import os
import re
import sys

# The parser is loaded from this directory as a module, which would leave a
# scripts/__pycache__ behind.
sys.dont_write_bytecode = True

_here = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location(
    "drm_state_assign", os.path.join(_here, "drm-state-assign.py"))
dsa = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dsa)

COMPOSITOR = re.compile(r"(?<!\S)compositor=\S+")
SIZE = re.compile(r"^\s*(\d+)x(\d+)\s*$")
DST = re.compile(r"^(-?\d+),(-?\d+),(\d+),(\d+)$")


def err(msg):
    print("trial-scene-annotate: %s" % msg, file=sys.stderr)


def split_code_comment(line):
    """The part before a '#' comment and the comment itself."""
    i = line.find("#")
    return (line, "") if i < 0 else (line[:i], line[i:])


class SceneError(Exception):
    pass


def parse_layer(line_no, tokens):
    """(name, match key) of a `layer` line's tokens, as trial_advise reads it."""
    f = {}
    for tok in tokens[2:]:
        if "=" not in tok:
            raise SceneError(
                "scene line %d: expected key=value, got `%s`" % (line_no, tok))
        k, v = tok.split("=", 1)
        if k in f:
            raise SceneError("scene line %d: duplicate key `%s`" % (line_no, k))
        f[k] = v

    def need(k):
        if k not in f:
            raise SceneError("scene line %d: layer %s needs %s="
                             % (line_no, tokens[1], k))
        return f[k]

    m = SIZE.match(need("size"))
    if not m:
        raise SceneError("scene line %d: bad size `%s`"
                         % (line_no, f["size"]))
    size = "%dx%d" % (int(m.group(1)), int(m.group(2)))
    fmt = need("format")
    m = DST.match(need("dst"))
    if not m:
        raise SceneError("scene line %d: bad dst `%s`" % (line_no, f["dst"]))
    x, y, w, h = (int(g) for g in m.groups())
    # the normalised WxH+X+Y of drm-state-assign's rect()
    dst = "%dx%d%+d%+d" % (w, h, x, y)
    return (dst, size, fmt)


def parse_scene(text):
    """(output or None, layers) of a scene text; SceneError on a bad line.

    Each layer is {'line': index into the text's lines, 'name': str,
    'key': (dst, size, format)}; file order, which is the frame order.
    """
    output = None
    layers = []
    for n, raw in enumerate(text.split("\n")):
        code, _ = split_code_comment(raw)
        t = code.split()
        if not t:
            continue
        if t[0] == "output":
            if len(t) != 2 or not t[1].isdigit():
                raise SceneError("scene line %d: bad output line" % (n + 1))
            output = int(t[1])
        elif t[0] == "layer":
            if len(t) < 2:
                raise SceneError("scene line %d: layer without a name" % (n + 1))
            layers.append({"line": n, "name": t[1],
                           "key": parse_layer(n + 1, t)})
    if not layers:
        raise SceneError("scene: no layer lines")
    return output, layers


def plane_key(row):
    """The match key of an assignment row of drm-state-assign."""
    size = row["fb_size"]
    m = SIZE.match(size) if size else None
    norm = "%dx%d" % (int(m.group(1)), int(m.group(2))) if m else size
    return (row["dst"], norm, row["format"])


def match_layers(layers, rows):
    """(matched, ambiguous lines, unmatched planes) of layers against rows.

    matched: {layer index: plane id}.  ambiguous: stderr messages for the
    unclear matches; their layer indices are not in matched and not given a
    renderer value.  unmatched: ids of active planes no view claims.
    """
    cands = {}
    claim = {}
    for i, lay in enumerate(layers):
        cands[i] = [r["plane"] for r in rows if plane_key(r) == lay["key"]]
    for i, ps in cands.items():
        for p in ps:
            claim.setdefault(p, []).append(i)
    ambiguous = set()
    msgs = []
    for i, lay in enumerate(layers):
        if len(cands[i]) > 1:
            ambiguous.add(i)
            msgs.append("ambiguous: layer %s matches planes %s"
                        % (lay["name"],
                           ", ".join(str(p) for p in cands[i])))
    for p in sorted(claim):
        if len(claim[p]) > 1:
            ambiguous.update(claim[p])
            msgs.append("ambiguous: plane %d matches layers %s"
                        % (p, " ".join(layers[i]["name"]
                                       for i in claim[p])))
    matched = {}
    for i in cands:
        if i in ambiguous or len(cands[i]) != 1:
            continue
        p = cands[i][0]
        if len(claim[p]) == 1:
            matched[i] = p
    involved = set(matched.values())
    for i in ambiguous:
        involved.update(cands[i])
    unmatched = [r["plane"] for r in rows if r["plane"] not in involved]
    return matched, msgs, unmatched, ambiguous


def annotate(text, layers, matched, ambiguous):
    """The scene text with compositor= tokens set; other text untouched."""
    lines = text.split("\n")
    for i, lay in enumerate(layers):
        if i in ambiguous:
            continue
        n = lay["line"]
        code, comment = split_code_comment(lines[n])
        val = ("plane:%d" % matched[i]) if i in matched else "renderer"
        field = "compositor=" + val
        m = COMPOSITOR.search(code)
        if m:
            new = code[:m.start()] + field + code[m.end():]
        else:
            stripped = code.rstrip()
            new = stripped + " " + field + code[len(stripped):]
        lines[n] = new + comment
    return "\n".join(lines)


def main(argv):
    crtc = None
    args = []
    a = None
    rest = list(argv)
    while rest:
        a = rest.pop(0)
        if a == "--crtc":
            if not rest:
                err("--crtc needs a CRTC id")
                return 2
            a, rest = rest[0], rest[1:]
            if not a.isdigit():
                err("bad --crtc `%s`" % a)
                return 2
            crtc = int(a)
        elif a.startswith("--crtc="):
            v = a[len("--crtc="):]
            if not v.isdigit():
                err("bad --crtc `%s`" % v)
                return 2
            crtc = int(v)
        elif a in ("-h", "--help"):
            print(__doc__)
            return 0
        elif a.startswith("-") and a != "-":
            err("unknown option " + a)
            return 2
        else:
            args.append(a)
    if len(args) != 3:
        err("usage: trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]")
        return 2
    try:
        with open(args[0], encoding="utf-8", errors="replace") as f:
            text = f.read()
        objs_a = dsa.load(args[1])
        objs_b = dsa.load(args[2])
    except OSError as e:
        err("cannot read: %s" % e)
        return 2
    if not objs_a["plane"] or not objs_b["plane"]:
        err("no plane[N] block found in a dump")
        return 2
    try:
        scene_out, layers = parse_scene(text)
    except SceneError as e:
        err(str(e))
        return 2

    rows_a = dsa.assignments(objs_a)
    rows_b = dsa.assignments(objs_b)
    diffs = dsa.diff(rows_a, rows_b)
    if diffs:
        err("the two dumps do not agree on the active planes:")
        for d in diffs:
            err("  " + d)
        return 1

    sel = crtc if crtc is not None else scene_out
    rows = [r for r in rows_a if sel is None or r["crtc"] == sel]
    if sel is not None and not rows:
        err("note: crtc %d has no active plane; every view reads "
            "compositor=renderer" % sel)

    matched, msgs, unmatched, ambiguous = match_layers(layers, rows)
    for m in msgs:
        err(m)
    for p in unmatched:
        err("unmatched plane %d (renderer output?)" % p)
    sys.stdout.write(annotate(text, layers, matched, ambiguous))
    return 3 if ambiguous else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
