#!/usr/bin/env python3
"""Expected KVM picture of the SoW §10 scenes A1-A6 on a one-primary-per-CRTC target.

  x2-scenarios-expect.py [--row A1,A2,...] [--out DIR] [--json]
                         [--width W] [--height H] [--rotation N]
                         [--tolerance N]
  x2-scenarios-expect.py --list

For every row A1-A6 (docs/board-scenarios.md, docs/linux-board-scenarios.md)
and every picture the row's drm-harness run holds (scripts/board-scenarios.sh
calls the harness; the scenes are in tools/drm-harness/src/scenarios.rs), print
what a KVM capture should show on a target whose CRTC has one full-screen
primary plane, no overlay and no scaling (Armadillo-X2, i.MX8M Plus LCDIFv3).
Each phase is one of:

  composed  the harness commits two layers; the planner must compose them into
            the primary's one buffer (docs/imx8mp-route3-precomposition.md).
            The final picture is the one the layers make on two planes: the
            layers are opaque, unscaled and drawn 1:1, so composing changes
            where the pixels are made, not what they are (inferred). Colours
            and rectangles are those of scripts/scenario-expect.py, which
            reads them from the harness source; this script imports them.
  unknown   the harness source does not say what is on screen; the reason is
            printed and no colours are given.
  not-expressible
            the row cannot run as written on this target; the reason is
            printed (read from the harness source).

--out DIR writes DIR/expect-<ROW>-<phase>.json for every composed phase, in
the format scripts/camera-check.py takes (rotation 0 and the full frame as the
panel, for a KVM capture). Judge a frame with
  camera-check.py FRAME DIR/expect-A1-master.json
Phases that are unknown or not expressible get no file. --json prints all
phases (with the EXPECT body of composed ones) as one JSON document.

These are expectations, not measurements. A picture check is separate from the
harness's log verdict: the harness has no composition path today (inferred: no
composition code under tools/drm-harness/src), so on this target its log checks
may fail while the picture is the composed one, or a run may stop before it
commits. Record the two apart.
Exit status: 0 = ok, 2 = input error. Python 3, standard library only.
"""
import importlib.util
import json
import os
import sys

ROWS = ("A1", "A2", "A3", "A4", "A5", "A6")

COMPOSED = "composed"
UNKNOWN = "unknown"
NOT_EXPRESSIBLE = "not-expressible"

# (row, phase, harness run, kind, scenario-expect scene, its --phase, note or reason)
PHASES = [
    ("A1", "master", "two-planes --source master", COMPOSED,
     "two-planes", None, None),
    ("A1", "kernel-lease", "two-planes --source kernel-lease", COMPOSED,
     "two-planes", None,
     "lease.rs leases the CRTC's primary plus the overlays that exist; with no "
     "overlay the lease is the primary alone (read from source)"),
    ("A2", "hold", "rotate --buffers 3", COMPOSED, "rotate", None,
     "the bars move every frame: a frame shows blue and red with one white "
     "32 px bar in each layer; regions are wide, use --compare of two frames "
     "for movement"),
    ("A3", "hold", "two-planes (long), before the signal", COMPOSED,
     "two-planes", None, None),
    ("A3", "post-stop", "after SIGTERM / SIGKILL, screen held", UNKNOWN,
     None, None,
     "what stays on screen after the harness exits is not in the harness "
     "source; it depends on the driver and the kernel's fbdev takeover "
     "(other boards held the last frame, not measured here)"),
    ("A3", "restart", "two-planes again", COMPOSED, "two-planes", None, None),
    ("A4", "revoke", "revoke --source kernel-lease", NOT_EXPRESSIBLE, None,
     None,
     "scenarios.rs revoke() fails unless two buffers are scanning before the "
     "revoke (on_screen.len() != 2); one primary with composition shows one. "
     "The picture such a run would leave is unknown (not stated for a "
     "composed buffer)"),
    ("A5", "before", "modeset, original mode", COMPOSED, "two-planes", None,
     None),
    ("A5", "after", "modeset, other mode", UNKNOWN, None, None,
     "modeset() is BLOCKED when the connector offers one mode (read from "
     "source: blocked_reason); the X2 sink's mode list is not in the harness "
     "source, and a second mode of the same size would not change the picture"),
    ("A6", "before", "recovery, before the loss", COMPOSED, "recovery",
     "before", None),
    ("A6", "after", "recovery, after the new run", COMPOSED, "recovery",
     "after",
     "RECOVERED is green/yellow, unlike the picture before the loss"),
]


class InputError(Exception):
    pass


def load_scenario_expect():
    here = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location(
        "scenario_expect", os.path.join(here, "scenario-expect.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def expect_body(se, scene, sphase, args):
    w, h = args["width"], args["height"]
    tol = args["tolerance"]
    if tol is None:
        tol = se.bar_tolerance(w) if scene == "rotate" else se.DEFAULT_TOL
    regions = [{"name": n, "rect": [round(v, 4) for v in r],
                "expect": list(c)}
               for n, r, c in se.pictures(scene, None, w, h, sphase or "after")]
    return {"rotation": args["rotation"],
            "panel": {"corners": [[0, 0], [1, 0], [1, 1], [0, 1]],
                      "unit": "frac"},
            "tolerance": tol, "regions": regions}


def build(args):
    se = load_scenario_expect()
    out = []
    for row, name, run, kind, scene, sphase, text in PHASES:
        if row not in args["rows"]:
            continue
        e = {"row": row, "phase": name, "harness": run, "kind": kind}
        if kind == COMPOSED:
            e["tag"] = ("inferred (the picture is composed into the primary); "
                        "read from source (colours, rectangles)")
            if text:
                e["detail"] = text
            e["expect"] = expect_body(se, scene, sphase, args)
        else:
            e["reason"] = text
        out.append(e)
    return out


def parse(argv):
    a = {"rows": list(ROWS), "out": None, "json": False, "width": 1920,
         "height": 1080, "rotation": 0, "tolerance": None}
    i = 0
    try:
        while i < len(argv):
            k = argv[i]
            if k == "--list":
                return None
            if k == "--json":
                a["json"] = True
            elif k in ("--row", "--out", "--width", "--height", "--rotation",
                       "--tolerance"):
                i += 1
                v = argv[i]
                if k == "--row":
                    a["rows"] = [x.strip().upper() for x in v.split(",")
                                 if x.strip()]
                elif k == "--out":
                    a["out"] = v
                elif k == "--tolerance":
                    a["tolerance"] = float(v)
                else:
                    a[k[2:]] = int(v)
            else:
                raise InputError("unknown argument " + k)
            i += 1
    except (IndexError, ValueError):
        raise InputError("bad or missing option value")
    if not a["rows"] or any(r not in ROWS for r in a["rows"]):
        raise InputError("--row takes a comma list of " + " ".join(ROWS))
    if a["width"] < 64 or a["height"] < 64:
        raise InputError("--width and --height must be at least 64")
    if a["rotation"] not in (0, 90, 180, 270):
        raise InputError("--rotation must be 0, 90, 180 or 270")
    return a


def show(phases):
    print("single full-screen primary per CRTC, no overlay "
          "(expectations, not measurements)")
    for e in phases:
        print("%s %-12s %-16s %s" % (e["row"], e["phase"], e["kind"],
                                     e["harness"]))
        if e["kind"] != COMPOSED:
            print("    %s: %s" % (e["kind"], e["reason"]))
            continue
        if e.get("detail"):
            print("    note: " + e["detail"])
        print("    tolerance %g" % e["expect"]["tolerance"])
        for r in e["expect"]["regions"]:
            print("    %-26s rect %s  #%02x%02x%02x" % (
                r["name"], r["rect"], *r["expect"]))


def main(argv):
    args = parse(argv)
    if args is None:
        for row, name, run, kind, *_ in PHASES:
            print("%s %s %s %s" % (row, name, kind, run))
        return 0
    phases = build(args)
    if args["json"]:
        json.dump(phases, sys.stdout, indent=1)
        sys.stdout.write("\n")
    else:
        show(phases)
    if args["out"]:
        log = sys.stderr if args["json"] else sys.stdout
        try:
            os.makedirs(args["out"], exist_ok=True)
            for e in phases:
                if e["kind"] != COMPOSED:
                    continue
                path = os.path.join(args["out"], "expect-%s-%s.json"
                                    % (e["row"], e["phase"]))
                with open(path, "w") as f:
                    json.dump(e["expect"], f, indent=1)
                    f.write("\n")
                print("wrote " + path, file=log)
        except OSError as ex:
            raise InputError("cannot write output: %s" % ex)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except InputError as e:
        print("x2-scenarios-expect: %s" % e, file=sys.stderr)
        sys.exit(2)
