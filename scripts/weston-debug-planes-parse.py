#!/usr/bin/env python3
"""weston-debug-planes-parse.py - Weston drm-backend plane assignment from a debug log.

Reads a Weston log that carries the 'drm-backend' debug scope (weston -l, the
flight recorder dump, or weston-debug) and prints, per repaint and per output,
the final placement the DRM backend reports for every view, with the reason
lines it logged for views that were not placed on a plane.

Every message pattern recognised here is one quoted in
docs/weston-plane-debug-source.md (Weston 12.0.5, state-propose.c and
kms.c).  Nothing is invented: where that note leaves a string open the parser
accepts the documented prefix only and keeps the rest as opaque text.

Never touches a device, a board, DRM, debugfs or any configuration.  Reads a
file or stdin.  Python 3 standard library only.

Run with:
    python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] [FILE|-]

See weston-debug-planes-parse-README.md.
"""
import argparse
import json
import re
import sys
from collections import OrderedDict

PROG = "weston-debug-planes-parse"

# glibc prints %p as 0x followed by hex.  This is the shape a weston_view
# pointer takes in these lines; it was not checked against a board log
# (see the README).
PTR = r"0x[0-9a-fA-F]+"

# Sentinel kinds for a line that was not understood.
UNPARSED = "__unparsed__"
UNKNOWN = "__unknown__"

# --------------------------------------------------------------- patterns ---
# (kind, regex, line in state-propose.c / kms.c as given by the note).
# The bracketed tags below are the note's own prefixes, never a format
# invented here.

# Per output, the strategy chosen by drm_assign_planes.
STRATEGY_PATTERNS = [
    ("repaint-preparing",
     r"\[repaint\] preparing state for output (?P<out>\S+) \((?P<oid>\d+)\)", 978),
    ("repaint-planes-only",
     r"\[repaint\] trying planes-only build state", 982),
    ("repaint-mixed",
     r"\[repaint\] could not build planes-only state, trying mixed", 985),
    ("state-no-overlay",
     r"\[state\] no overlay plane support", 993),
    ("repaint-renderer-only",
     r"\[repaint\] could not build state with planes, trying renderer-only", 1000),
    # The set of mode names is not quoted in the note, so the name is kept as
    # opaque text and not validated.
    ("repaint-using",
     r"\[repaint\] Using (?P<comp>\S+) composition", 1018),
    # Mixed-mode detail.
    ("state-renderer-fb",
     r"\[state\] using renderer FB ID (?P<fb>\d+) for mixed mode", 737),
    ("state-scanout-zpos",
     r"\[state\] scanout will use for zpos (?P<zpos>\d+)", 741),
]

# Per view while proposing.
VIEW_PATTERNS = [
    ("view-evaluating",
     r"\[view\] evaluating view (?P<view>" + PTR + r") for output (?P<out>\S+) "
     r"\((?P<oid>\d+)\)", 766),
    # The note quotes only this prefix and an ellipsis for lines 775, 782 and
    # 801.  The text after the pointer is not given, so it is kept as opaque
    # detail and never interpreted.
    ("view-ignoring",
     r"\[view\] ignoring view (?P<view>" + PTR + r")\b(?P<detail>.*)", 775),
    ("view-not-assigning",
     r"\[view\] not assigning view (?P<view>" + PTR + r") to plane "
     r"\((?P<reason>[^)]*)\)", 811),
    ("view-placed",
     r"\[view\] view (?P<view>" + PTR + r") has been placed to (?P<type>\w+) "
     r"plane with computed zpos (?P<zpos>\d+)", 644),
    # --- Weston 14.0.2 (docs/weston-14.0.2-state-propose-delta.md) ---
    # 14.0.2 prints "to a plane (...), current lowest zpos change to N" for a
    # view that overlaps the renderer region when there is no underlay.
    ("view-occluded-by-renderer",
     r"\[view\] not assigning view (?P<view>" + PTR + r") to a plane "
     r"\((?P<reason>[^)]*)\)(?P<rest>.*)", 842),
    ("view-renderer-only-mode",
     r"\[view\] not assigning view (?P<view>" + PTR + r") to plane: "
     r"(?P<reason>renderer-only mode)", 467),
    ("view-on-renderer",
     r"\[view\] view (?P<view>" + PTR + r") will be placed on the renderer", 898),
    ("view-test-failed",
     r"\[view\] not placing view (?P<view>" + PTR + r") on plane (?P<plane>\d+): "
     r"atomic test failed", 130),
    ("view-provisional",
     r"\[view\] provisionally placing view (?P<view>" + PTR + r") on plane "
     r"(?P<plane>\d+)", 136),
]

# Candidate walk, per plane.
PLANE_PATTERNS = [
    # The note gives the whole string for the first reason and elides the
    # prefix with "..." for the other two, so only the prefix is matched and
    # the reason is whatever follows the colon.
    ("plane-not-trying",
     r"\[plane\] not trying plane (?P<plane>\d+):\s*(?P<reason>.*)", 581),
    ("plane-picked",
     r"\[plane\] plane (?P<plane>\d+) picked from candidate list, "
     r"type: (?P<type>\S+)", 631),
    # --- Weston 14.0.2 ---
    ("plane-underlay-search",
     r"\[plane\] could not use overlay planes, attempting to find underlay "
     r"plane", 577),
    ("plane-hole-refused",
     r"\[plane\] not adding plane (?P<plane>\d+) to candidate list: "
     r"(?P<reason>.*hole on primary plane will not work)", 602),
    ("plane-next-zpos-split",
     r"\[plane\] next overlay zpos to use (?P<ov>\d+), next underlay zpos to "
     r"use (?P<un>\d+)", 887),
    ("plane-started-zpos", r"\[plane\] started with zpos (?P<zpos>\d+)", 875),
    ("plane-next-zpos", r"\[plane\] next zpos to use (?P<zpos>\d+)", 889),
]

# The final per-view lines of drm_assign_planes.  These carry the placement.
FINAL_PATTERNS = [
    ("final-plane",
     r"\[repaint\] view (?P<view>" + PTR + r") on (?P<type>primary|overlay|underlay|cursor) "
     r"plane (?P<plane>\d+)", 1067),
    ("final-renderer",
     r"\[repaint\] view (?P<view>" + PTR + r") using renderer composition", 1072),
]

# Per commit (kms.c).  Context, not placement.  Recognised so that a line from
# a different Weston build is reported as unrecognised rather than dropped,
# and so a repaint can say whether a TEST_ONLY or a real commit followed.
COMMIT_PATTERNS = [
    ("atomic-state",
     r"\[atomic\] (?P<kind>testing|applying) output (?P<oid>\d+) "
     r"\((?P<out>[^)]*)\) state", 1168),
    # The note elides the repeated prefix for the no-tear variant, so the
    # prefix is matched and the rest kept as text.
    ("atomic-commit", r"\[atomic\] drmModeAtomicCommit(?P<detail>.*)", 1482),
    # This one goes through the 'log' scope and carries no [tag] prefix.
    ("commit-failed", r"atomic: couldn't commit new state:\s*(?P<detail>.*)", 1505),
    ("plane-caps",
     r"\[plane\] (?P<type>\S+) plane (?P<plane>\d+), zpos_min (?P<min>\d+), "
     r"zpos_max (?P<max>\d+)", 109),
    ("zpos-prop-missing", r"\[drm-backend\] zpos property not found", 91),
    ("plane-format", r"\[PLANE:(?P<plane>\d+)\] FORMAT: (?P<format>\S+)", 1297),
    ("scanout-format",
     r"\[CRTC:(?P<crtc>\d+), PLANE:(?P<plane>\d+)\] FORMAT: (?P<format>\S+)", 875),
    ("prop-write",
     r"\[(?P<obj>PLANE|CRTC|CONN):(?P<id>\d+)\] (?P<prop>\d+) \((?P<name>[^)]*)\) "
     r"-> (?P<value>\S+) \(0x(?P<hex>[0-9a-fA-F]+)\)", 1004),
    ("repaint-beginning",
     r"\[repaint\] Beginning repaint; pending_state (?P<view>" + PTR + r")", 825),
]

# Startup / kernel lines that belong to no repaint.
STARTUP_KINDS = ("plane-caps", "zpos-prop-missing")

# Scene graph (compositor.c): documented prefixes, recognised and counted
# only.  The note says the scene graph does not say which plane a view got,
# so its contents are not parsed here.
SCENEGRAPH_PREFIXES = [
    ("scene-graph-header", r"Weston scene graph at "),
    ("scene-graph-output", r"Output \d+ \("),
    ("scene-graph-layer", r"Layer \d+ \(pos 0x"),
    ("scene-graph-view", r"View \d+ \(role "),
]

# Tag prefix -> groups -> patterns.  A tag may carry more than one group
# because several message families share it.
TAGS = [
    ("[repaint]", [("strategy", STRATEGY_PATTERNS), ("final", FINAL_PATTERNS),
                   ("kernel", COMMIT_PATTERNS)]),
    ("[view]", [("view", VIEW_PATTERNS)]),
    ("[plane]", [("plane", PLANE_PATTERNS), ("kernel", COMMIT_PATTERNS)]),
    ("[state]", [("strategy", STRATEGY_PATTERNS), ("kernel", COMMIT_PATTERNS)]),
    ("[atomic]", [("kernel", COMMIT_PATTERNS)]),
    ("[PLANE:", [("kernel", COMMIT_PATTERNS)]),
    ("[CRTC:", [("kernel", COMMIT_PATTERNS)]),
    ("[CONN:", [("kernel", COMMIT_PATTERNS)]),
    ("[drm-backend]", [("kernel", COMMIT_PATTERNS)]),
    ("atomic:", [("kernel", COMMIT_PATTERNS)]),
]

# Same shape as TAGS, with every regex compiled once.
_TAG_COMPILED = [(tag, [(g, [(k, re.compile(p)) for k, p, _ in pats])
                        for g, pats in groups])
                 for tag, groups in TAGS]
_SCENEGRAPH_COMPILED = [(k, re.compile(p)) for k, p in SCENEGRAPH_PREFIXES]


def _scan(content):
    """Match content against the documented patterns.

    Returns (group, kind, match).  group is "", kind is UNPARSED for a line
    whose tag is known but whose text matches nothing documented, and UNKNOWN
    for a line that carries no known tag at all.
    """
    for tag, groups in _TAG_COMPILED:
        if not content.startswith(tag):
            continue
        for gname, compiled in groups:
            for kind, rx in compiled:
                m = rx.match(content)
                if m:
                    return gname, kind, m
        return "", UNPARSED, None
    for kind, rx in _SCENEGRAPH_COMPILED:
        if rx.match(content):
            return "scene-graph", kind, None
    return "", UNKNOWN, None


# ----------------------------------------------------------------- parsing ---

def new_view(ptr, line):
    return {"view": ptr, "line": line, "placement": "none", "plane_id": None,
            "plane_type": None, "final_line": None, "provisional_plane_id": None,
            "test_failed": False, "computed_zpos": None, "placed_type": None,
            "reasons": []}


def add_reason(view, kind, detail, line):
    view["reasons"].append({"kind": kind, "detail": detail, "line": line})


def touch(segment, ptr, line):
    """Return the view record for ptr, creating it on first sight."""
    v = segment["view_by_ptr"].get(ptr)
    if v is None:
        v = new_view(ptr, line)
        segment["view_by_ptr"][ptr] = v
        segment["views"].append(v)
    return v


def parse_log(text):
    outputs = OrderedDict()   # output id -> output record, in first-seen order
    startup = []
    counts = OrderedDict()
    unknown = []              # (line number, text)
    unparsed = 0
    preamble = 0
    cur = None                # the repaint segment being filled

    def bump(name):
        counts[name] = counts.get(name, 0) + 1

    for lineno, raw in enumerate(text.splitlines(), 1):
        content = raw.lstrip(" \t")
        if not content:
            continue
        group, kind, mo = _scan(content)

        # A journal or flight-recorder prefix is not documented in the note.
        # Rather than invent a format for it, retry with everything before the
        # first bracket tag removed; if that still matches nothing, the line
        # is unrecognised.
        if group == "" and kind == UNKNOWN:
            i = content.find("[")
            if i > 0:
                group, kind, mo = _scan(content[i:])

        if group == "":
            if kind == UNPARSED:
                unparsed += 1
            else:
                unknown.append((lineno, content))
            continue

        if group == "scene-graph":
            # Counted, not parsed: the note says it does not carry the plane.
            bump(kind)
            continue

        bump(kind)

        if kind == "repaint-beginning":
            # Printed once per repaint, before that repaint's per-output
            # 'preparing' lines, and it carries no output name.  It belongs to
            # the repaint that has not opened yet, so attaching it to whatever
            # segment is open would file it under the wrong one.  Counted only.
            continue

        if kind == "repaint-preparing":
            oid = int(mo.group("oid"))
            out = outputs.get(oid)
            if out is None:
                out = {"name": mo.group("out"), "id": oid, "repaints": []}
                outputs[oid] = out
            out["name"] = mo.group("out")
            cur = {"index": len(out["repaints"]) + 1, "output": out["name"],
                   "output_id": oid, "composition": None, "strategy": [],
                   "plane_notes": [], "kernel": [], "atomic": [],
                   "views": [], "view_by_ptr": {}, "complete": False,
                   "ctx_view": None}
            out["repaints"].append(cur)
            # Listed in the repaint's own strategy as well, so that list is
            # the complete ordered record of the strategy lines of this pass.
            cur["strategy"].append({"kind": kind,
                                    "detail": "%s (%d)" % (out["name"], oid),
                                    "line": lineno})
            continue

        if kind in ("final-plane", "final-renderer"):
            if cur is None:
                preamble += 1
                continue
            v = touch(cur, mo.group("view"), lineno)
            if kind == "final-plane":
                v["placement"] = "plane"
                v["plane_id"] = int(mo.group("plane"))
                v["plane_type"] = mo.group("type")
            else:
                v["placement"] = "renderer"
            v["final_line"] = lineno
            # A repaint counts as complete once the backend has reported at
            # least one final per-view placement, which is what drm_assign_planes
            # logs at the end of its per-output pass.
            cur["complete"] = True
            continue

        if cur is None:
            if kind in STARTUP_KINDS:
                startup.append({"kind": kind, "line": lineno, "text": content})
            else:
                preamble += 1
            continue

        if group == "strategy":
            if kind == "repaint-using":
                cur["composition"] = mo.group("comp")
                detail = mo.group("comp")
            elif kind == "state-renderer-fb":
                detail = mo.group("fb")
            elif kind == "state-scanout-zpos":
                detail = mo.group("zpos")
            else:
                detail = None
            cur["strategy"].append({"kind": kind, "detail": detail,
                                    "line": lineno})
            continue

        if group == "kernel":
            if kind == "atomic-state":
                cur["atomic"].append({"kind": mo.group("kind"),
                                      "output_id": int(mo.group("oid")),
                                      "output_name": mo.group("out"),
                                      "line": lineno})
            elif kind == "atomic-commit":
                detail = mo.group("detail").strip()
                cur["atomic"].append({
                    "kind": "commit-no-tear" if "no tear fallback" in detail
                    else "commit",
                    "detail": detail or None, "line": lineno})
            else:
                cur["kernel"].append({"kind": kind, "text": content,
                                      "line": lineno})
            continue

        if group == "plane":
            if kind == "plane-not-trying":
                detail = mo.group("reason")
            elif kind == "plane-picked":
                detail = "plane %s type %s" % (mo.group("plane"),
                                               mo.group("type"))
            elif kind == "plane-hole-refused":
                detail = "plane %s: %s" % (mo.group("plane"), mo.group("reason"))
            elif kind == "plane-next-zpos-split":
                detail = "overlay %s underlay %s" % (mo.group("ov"),
                                                     mo.group("un"))
            else:
                detail = None
            cur["plane_notes"].append({"kind": kind, "detail": detail,
                                       "line": lineno})
            # 14.0.2: the walk of one view's candidate planes follows that
            # view's 'evaluating' line, so these two notes belong to it.
            ctx = cur["ctx_view"]
            if ctx is not None and kind in ("plane-hole-refused",
                                            "plane-underlay-search"):
                v = touch(cur, ctx, lineno)
                rk = ("hole-refused" if kind == "plane-hole-refused"
                      else "underlay-search")
                if not any(r["kind"] == rk and r["detail"] == (detail or "")
                           for r in v["reasons"]):
                    add_reason(v, rk, detail or "", lineno)
            continue

        # group == "view"
        ptr = mo.group("view") if "view" in mo.groupdict() else None
        if ptr is None:
            preamble += 1
            continue
        v = touch(cur, ptr, lineno)
        if kind == "view-evaluating":
            # Context for the 14.0.2 plane-walk lines, which carry no pointer.
            cur["ctx_view"] = ptr
        elif kind == "view-ignoring":
            add_reason(v, "ignoring", mo.group("detail").strip(), lineno)
        elif kind == "view-not-assigning":
            add_reason(v, "not-assigning", mo.group("reason"), lineno)
        elif kind == "view-test-failed":
            v["test_failed"] = True
            v["provisional_plane_id"] = int(mo.group("plane"))
            add_reason(v, "test-failed", "plane %s" % mo.group("plane"), lineno)
        elif kind == "view-occluded-by-renderer":
            add_reason(v, "not-assigning",
                       (mo.group("reason") + mo.group("rest")).strip(), lineno)
        elif kind == "view-renderer-only-mode":
            add_reason(v, "not-assigning", mo.group("reason"), lineno)
        elif kind == "view-on-renderer":
            add_reason(v, "renderer-fallback", "", lineno)
        elif kind == "view-provisional":
            v["provisional_plane_id"] = int(mo.group("plane"))
        elif kind == "view-placed":
            v["computed_zpos"] = int(mo.group("zpos"))
            # Kept apart from plane_type: only the final line's plane name is
            # documented as one of primary|overlay|cursor.
            v["placed_type"] = mo.group("type")
        # view-evaluating: counted only; the repaint segment already names the
        # output it belongs to.

    return {"outputs": list(outputs.values()), "startup": startup,
            "counts": counts, "unknown": unknown, "unparsed_tag_lines": unparsed,
            "preamble_lines": preamble}


# ----------------------------------------------------------------- output ----

def fmt_reason(r):
    detail = ": " + r["detail"] if r["detail"] else ""
    return "    reason (line %d): %s%s" % (r["line"], r["kind"], detail)


def fmt_view(v):
    if v["placement"] == "plane":
        return "  view %s: plane %d (%s)" % (v["view"], v["plane_id"],
                                             v["plane_type"])
    if v["placement"] == "renderer":
        return "  view %s: renderer" % v["view"]
    return "  view %s: not-placed" % v["view"]


def select(outputs, last):
    """Outputs and repaints to report, honouring --last."""
    picked = []
    for out in outputs:
        reps = out["repaints"]
        if last:
            keep = [r for r in reps if r["complete"]]
            if not keep:
                continue
            reps = [keep[-1]]
        picked.append((out, reps))
    return picked


def text_out(parsed, last):
    lines = []
    picked = select(parsed["outputs"], last)
    n_rep = n_view = n_plane = n_rend = n_none = 0
    for out, reps in picked:
        for r in reps:
            lines.append("output %s (id %d): repaint %d: composition %s"
                         % (out["name"], out["id"], r["index"],
                            r["composition"] or "-"))
            n_rep += 1
            for v in r["views"]:
                lines.append(fmt_view(v))
                n_view += 1
                if v["placement"] == "plane":
                    n_plane += 1
                elif v["placement"] == "renderer":
                    n_rend += 1
                else:
                    n_none += 1
                for reason in v["reasons"]:
                    lines.append(fmt_reason(reason))
    lines.append("summary: outputs=%d repaints=%d views=%d plane=%d "
                 "renderer=%d not-placed=%d"
                 % (len(picked), n_rep, n_view, n_plane, n_rend, n_none))
    return "\n".join(lines)


def json_out(parsed, last):
    res = {"source": "weston drm-backend debug scope",
           "strings_from": "Weston 12.0.5 "
                           "(docs/weston-plane-debug-source.md)",
           "last_repaint_per_output": bool(last),
           "outputs": [], "startup": parsed["startup"], "counts": parsed["counts"],
           "unparsed_tag_lines": parsed["unparsed_tag_lines"],
           "preamble_lines": parsed["preamble_lines"],
           "unknown_lines": len(parsed["unknown"])}
    for out, reps in select(parsed["outputs"], last):
        res["outputs"].append({
            "name": out["name"], "id": out["id"],
            "repaints": [{"index": r["index"], "output": r["output"],
                          "output_id": r["output_id"],
                          "composition": r["composition"],
                          "complete": r["complete"], "strategy": r["strategy"],
                          "plane_notes": r["plane_notes"], "kernel": r["kernel"],
                          "atomic": r["atomic"], "views": r["views"]}
                         for r in reps]})
    return json.dumps(res, indent=2)


def main(argv):
    ap = argparse.ArgumentParser(
        prog=PROG,
        description="Report the plane assignment Weston's DRM backend logs, "
                    "per repaint and per view, from a log carrying the "
                    "'drm-backend' debug scope.")
    ap.add_argument("file", nargs="?", default="-",
                    help="log file, or - for stdin (default: stdin)")
    ap.add_argument("--json", action="store_true",
                    help="print one JSON document on stdout instead of lines")
    ap.add_argument("--last", action="store_true",
                    help="keep only the last complete repaint of each output; "
                         "a repaint is complete once the backend logged at "
                         "least one final per-view placement line")
    a = ap.parse_args(argv)

    try:
        if a.file == "-":
            text = sys.stdin.read()
        else:
            with open(a.file, "r", errors="replace") as f:
                text = f.read()
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2

    parsed = parse_log(text)
    print(json_out(parsed, a.last) if a.json else text_out(parsed, a.last))

    if parsed["unknown"]:
        print("%s: %d unrecognised line(s)" % (PROG, len(parsed["unknown"])),
              file=sys.stderr)
        for lineno, content in parsed["unknown"][:8]:
            print("%s:   line %d: %s" % (PROG, lineno, content), file=sys.stderr)
        more = len(parsed["unknown"]) - 8
        if more > 0:
            print("%s:   ... and %d more" % (PROG, more), file=sys.stderr)
    if parsed["unparsed_tag_lines"]:
        print("%s: %d line(s) carry a known tag but match no documented "
              "message; the Weston build may differ from 12.0.5"
              % (PROG, parsed["unparsed_tag_lines"]), file=sys.stderr)
    if parsed["preamble_lines"]:
        print("%s: note: %d recognised line(s) before any repaint were not "
              "attached to one" % (PROG, parsed["preamble_lines"]),
              file=sys.stderr)

    if not parsed["counts"]:
        print("%s: no drm-backend line recognised in the input" % PROG,
              file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))