#!/usr/bin/env python3
"""Print a camera-check EXPECT JSON for the picture of a drm-harness scenario.

  scenario-expect.py --scenario NAME [--step STEP] [--after SCENARIO]
                     [--phase before|after] [--modeset-compare changed|drawing]
                     [--width W] [--height H] [--rotation N] [--tolerance N]
                     [--threshold N] [--panel full|auto|corners]
                     [--corners x,y,...] [--palette harness|camera]
  scenario-expect.py --list

pending-loss is the picture of `revoke --provoke pending-loss`: uniform grey
(the extra pending frame), see the README for what is not fixed by the source.

Scenarios of tools/drm-harness today: combos, two-planes, zorder-alpha, move,
rotate, revoke, modeset, recovery, and the WP0 'Later' scenarios video-ui,
priority-hold and producer-crash (read from tools/drm-harness/src/wp0_later.rs,
the lines are named in wp0()). The stop phase has no drawing of its own (a
'changed' compare against the hold picture, no colours). modeset draws the
two-planes picture in both modes: by default a 'changed' compare against the
picture before the switch, with --modeset-compare drawing the two-planes colours
(for a sink that scales both modes to the full screen, so that the pictures look
alike). recovery draws two-planes before the loss (--phase before) and a green
and yellow picture after it (--phase after, the default). The JSON goes to
stdout. video-ui is the picture of the hold: a red NV12 video (Y=81 U=90 V=240) of about
w/2 x h/2 (up to 7 rows less) at (w/4, h/4) over a blue background, under an
ARGB UI of a white bar on top (h/10), a dark grey bar at the bottom and a yellow
square over the video's top left corner; judged with a wider tolerance (80).
priority-hold is the last frame (--frames N, default 120, ends on a grey
background; 90 ends on blue): background, yellow box (w/4 x h/4) at the right
edge, vertically centred, and a red tell-tale (w/5 x h/6) in the upper right
corner. producer-crash is the picture held at the end, after the restart: blue
with a yellow rectangle (w/4, h/4, w/2, h/2). Judge a
picture with
  camera-check.py PICTURE EXPECT.json [--compare PICTURE2]
Exit status: 0 = ok, 2 = input error. Python 3, standard library only.

--palette names the scene colours the expected regions use: harness (default,
the colours of tools/drm-harness draw.rs) or camera (all below full scale, for
a camera that clips; see PALETTES). Pass the palette the scenes were drawn with
(`drm-harness --palette`, board-scenarios.sh writes it to OUT/palette). The
video-ui NV12 video and its dark grey bar are fixed colours in both palettes.
An unknown name exits 2.

Every colour and rectangle below is read from tools/drm-harness/src; the
comments name the function. Rectangles are panel-normalised (u right, v down);
the whole screen is the panel, so the default panel is the full picture. Regions
keep three border widths (3 * 8 px) away from every edge of a drawn rectangle.
"""
import json
import sys

# Scene palettes, (R, G, B). 'harness' is tools/drm-harness/src/draw.rs, mod
# colour (0xAARRGGBB -> R, G, B); RED_HALF is RED_HALF_PREMULTIPLIED 0x80700808
# (alpha 0x80, premultiplied). 'camera' keeps every colour below full scale so
# that yellow and white stay apart on a camera that clips (Verdin AM62P,
# 2026-12-15); it is the table of `drm-harness --palette camera`.
PALETTES = {
    "harness": {"BLUE": (0x00, 0x20, 0x80), "RED": (0xE0, 0x10, 0x10),
                "GREEN": (0x10, 0xC0, 0x10), "YELLOW": (0xF0, 0xE0, 0x00),
                "WHITE": (0xFF, 0xFF, 0xFF), "BLACK": (0x00, 0x00, 0x00),
                "GREY": (0x60, 0x60, 0x60), "RED_HALF": (0x70, 0x08, 0x08)},
    "camera": {"BLUE": (0x00, 0x18, 0x60), "RED": (0xA0, 0x08, 0x08),
               "GREEN": (0x08, 0x90, 0x08), "YELLOW": (0xA0, 0x90, 0x00),
               "WHITE": (0x80, 0x80, 0x80), "BLACK": (0x00, 0x00, 0x00),
               "GREY": (0x38, 0x38, 0x38), "RED_HALF": (0x50, 0x04, 0x04)},
}
DEFAULT_PALETTE = "harness"
# The palette in use; build() sets it from --palette before any scenario runs.
P = PALETTES[DEFAULT_PALETTE]

BORDER = 8      # scenarios.rs framed(): Op::Border thickness 8
BAND = 32       # scenarios.rs rotate()/revoke(): band_w = 32.min(width)
DEFAULT_TOL = 40
STEPS = ("a-over-b", "b-over-a", "plane-alpha-50", "pixel-alpha-premultiplied")


class InputError(Exception):
    pass


def mix(a, b, t):
    """t of a over (1 - t) of b, per channel."""
    return tuple(round(t * x + (1 - t) * y) for x, y in zip(a, b))


def two_planes(w, h, bottom=None, top=None, names=("blue", "red")):
    # scenarios.rs two_planes(): bottom = whole screen, BLUE, WHITE frame; top =
    # (w/2, h/2) at (w/4, h/4), RED, YELLOW frame, above the bottom plane.
    # The same layout and frame widths hold for TWO_PLANES and RECOVERED, the
    # pictures of commit_for(), with other fill colours.
    bottom = P["BLUE"] if bottom is None else bottom
    top = P["RED"] if top is None else top
    return [("%s bottom plane" % names[0], [0.06, 0.06, 0.20, 0.20], bottom),
            ("%s top plane" % names[1], [0.35, 0.35, 0.65, 0.65], top)]


def recovered(w, h):
    # scenarios.rs RECOVERED: the picture of the new run after the loss, drawn
    # by commit_for() in the two-planes layout: bottom GREEN with WHITE frame,
    # top YELLOW with BLUE frame.
    return two_planes(w, h, P["GREEN"], P["YELLOW"], ("green", "yellow"))


def zorder_alpha(w, h, step):
    # scenarios.rs zorder_alpha(): a and b are (w/2, h/2); a at (w/8, h/8) is RED
    # with a WHITE frame, b at (3w/8, 3h/8) is GREEN with a WHITE frame (a_alpha
    # has no frame). a covers u, v 0.125..0.625, b 0.375..0.875, the overlap is
    # 0.375..0.625; the screen is black elsewhere. m is three frame widths.
    mu, mv = 3.0 * BORDER / w, 3.0 * BORDER / h
    a_only = [0.125 + mu, 0.125 + mv, 0.625 - mu, 0.375 - mv]   # strip above b
    b_only = [0.625 + mu, 0.375 + mv, 0.875 - mu, 0.875 - mv]   # right of a
    overlap = [0.375 + mu, 0.375 + mv, 0.625 - mu, 0.625 - mv]
    black = ("black outside both", [0.02, 0.02, 0.09, 0.09], P["BLACK"])
    green = ("green b only", b_only, P["GREEN"])
    if step == "a-over-b":          # a z 1, b z 0: overlap is RED
        rows = [("red a only", a_only, P["RED"]), green,
                ("overlap is red", overlap, P["RED"])]
    elif step == "b-over-a":        # a z 0, b z 1: overlap is GREEN
        rows = [("red a only", a_only, P["RED"]), green,
                ("overlap is green", overlap, P["GREEN"])]
    elif step == "plane-alpha-50":  # a alpha 0x8000 over b
        rows = [("a at 50% over black", a_only, mix(P["RED"], P["BLACK"], .5)), green,
                ("a at 50% over green", overlap, mix(P["RED"], P["GREEN"], .5))]
    else:
        # pixel-alpha-premultiplied: a_alpha's left half (u 0.125..0.375) is
        # opaque RED, its right half (0.375..0.625) RED_HALF premultiplied; the
        # right half over b is RED + (1 - 0.5) * GREEN.
        rows = [("left half opaque red",
                 [0.125 + mu, 0.125 + mv, 0.375 - mu, 0.375 - mv], P["RED"]),
                ("right half over black",
                 [0.375 + mu, 0.125 + mv, 0.625 - mu, 0.375 - mv], P["RED_HALF"]),
                green,
                ("right half over green", overlap,
                 tuple(round(s + .5 * d) for s, d in zip(P["RED_HALF"], P["GREEN"])))]
    return rows + [black]


def move(w, h):
    # scenarios.rs move_top(): bottom = whole screen, Op::Checker 64 px cells
    # GREY / BLACK, WHITE frame; top = (w/4, h/4) YELLOW with RED frame, centred
    # vertically (v 0.375..0.625) and moving left to right during the run. Only
    # the checker outside that band is static; its mean is (GREY + BLACK) / 2.
    # The scenario has no hold: the picture is taken during the run, so use a
    # --frames value that makes it last.
    mean = mix(P["GREY"], P["BLACK"], .5)
    return [("checkerboard above the moving plane", [0.06, 0.06, 0.94, 0.30], mean),
            ("checkerboard below the moving plane", [0.06, 0.70, 0.94, 0.94], mean)]


def bars(w, h):
    # scenarios.rs rotate() / revoke(): bottom = whole screen BLUE, top = (w/2,
    # h/2) at (w/4, h/4) RED; each frame a BAND px wide WHITE bar, full height of
    # its buffer, at x = (n * 8) % (width - BAND + 1). The regions are wide so
    # that one bar moves the mean by at most BAND / region width of the way to
    # white; revoke freezes the last frame, which has the same colours.
    return [("blue bottom plane", [0.02, 0.03, 0.24, 0.22], P["BLUE"]),
            ("red top plane", [0.30, 0.30, 0.70, 0.70], P["RED"])]


def revoke_edges(w, h):
    # Only revoke(): telling its frame from A3's two-planes frame, which has the
    # same BLUE / RED fills. two_planes() frames the bottom plane with WHITE and
    # the top plane with YELLOW (8 px, framed()); revoke() draws no frame, only
    # the full-height white bar, which covers at most BAND px of a long strip.
    # So a thin strip just inside the top edge of each plane is BLUE / RED on
    # revoke and WHITE / YELLOW on two-planes. The strips are 8 px minus a
    # margin high (fractions of a 1080 row mode) and span most of the edge.
    t = BORDER / h
    return [("no white frame, bottom plane top edge",
             [0.02, 0.1 * t, 0.98, 0.8 * t], P["BLUE"]),
            ("no yellow frame, top plane top edge",
             [0.30, 0.25 + 0.1 * t, 0.70, 0.25 + 0.8 * t], P["RED"])]


def bar_tolerance(w):
    """Worst case: a bar inside the narrowest region (0.22 of the width)."""
    # distance BLUE -> WHITE is sqrt(255^2 + 223^2 + 127^2), about 363.
    return max(DEFAULT_TOL, round(363 * BAND / (0.22 * w)) + 20)


COLOURED = ("two-planes", "zorder-alpha", "move", "rotate", "revoke")
WP0 = ("video-ui", "priority-hold", "producer-crash")
SCENARIOS = ("combos",) + COLOURED + ("stop", "modeset", "recovery",
                                      "pending-loss") + WP0
PRIORITY_FRAMES = 120   # wp0_later.rs PRIORITY_HOLD_FRAMES
YUV_TOL = 80    # NV12 BT.601 limited conversion and the capture chain
PHASES = ("before", "after")
MODESET_COMPARES = ("changed", "drawing")


def pictures(name, step, w, h, phase="after"):
    if name == "two-planes":
        return two_planes(w, h)
    if name == "recovery":
        # recovery-before commits TWO_PLANES, recovery-after commits RECOVERED.
        return two_planes(w, h) if phase == "before" else recovered(w, h)
    if name == "zorder-alpha":
        return zorder_alpha(w, h, step or STEPS[0])
    if name == "move":
        return move(w, h)
    return bars(w, h)


def wp0(name, frames=PRIORITY_FRAMES):
    # Pictures of the capture moment, read from tools/drm-harness/src/wp0_later.rs
    # (the lines are named per scenario). Regions keep clear of every rectangle
    # edge and of the 8 px frames; fractions of the mode.
    if name == "video-ui":
        # video_ui() holds "video-ui-hold" (wp0_later.rs:669) after the video
        # cycled and ended on the first colour, red (VIDEO_COLOURS, :114).
        # Buffers: XRGB BLUE background with WHITE frame (:490); NV12 video of
        # (w/2 & ~1, h/2 & ~7) at (w/4 & ~1, h/4 & ~1) (video_geometry,
        # :445-455), up to 7 rows shorter than h/2; ARGB UI (ui_ops, :458-479):
        # WHITE bar v 0..1/10 on top, 0x202020 bar v 9/10..1 at the bottom, and
        # a YELLOW square of h/8 centred on the video's top left corner
        # (u 0.215..0.285, v 0.19..0.31 at 1080p). Video bottom edge is at
        # v 0.746 for 1080 rows, so the red region ends at v 0.70.
        return [("red video plane", [0.35, 0.35, 0.65, 0.70], (255, 0, 0)),
                ("blue background", [0.04, 0.40, 0.18, 0.80], P["BLUE"]),
                ("white ui bar", [0.10, 0.03, 0.90, 0.07], P["WHITE"]),
                ("dark grey ui bar", [0.10, 0.93, 0.90, 0.97],
                 (0x20, 0x20, 0x20)),
                ("yellow ui square", [0.235, 0.21, 0.265, 0.29], P["YELLOW"])]
    if name == "priority-hold":
        # priority_hold() holds "priority-kept" (wp0_later.rs:1025) on the last
        # frame n = frames - 1 of priority_schedule (:711-715): background
        # (n / 30) % 2 -> 0 BLUE, 1 GREY (:830-831; 120 frames end on GREY, 90
        # on BLUE); the yellow box (w/4 x h/4, :833, YELLOW with BLACK frame
        # :834) is at x = w - w/4 (right edge), y = (h - h/4) / 2 (:852).
        # The red tell-tale (w/5 x h/6, RED with WHITE frame, :835-844) stays at
        # (w - w/5 - w/32, h/32) (:845), z 100 above the application.
        last = (frames - 1) // 30 % 2
        bg = P["GREY"] if last else P["BLUE"]
        return [("background", [0.04, 0.40, 0.60, 0.60], bg),
                ("yellow application box", [0.78, 0.42, 0.95, 0.58], P["YELLOW"]),
                ("red priority tell-tale", [0.78, 0.07, 0.95, 0.15], P["RED"]),
                ("background lower", [0.04, 0.75, 0.90, 0.95], bg)]
    # producer-crash: the capture moment is "producer-recovered", held at
    # wp0_later.rs:1759 (the earlier holds are producer-stale :1617 and
    # producer-fallback :1707, not the end state). Buffers: bg XRGB BLUE with
    # WHITE frame (:1532), recovered buffer w/2 x h/2 at (w/4, h/4)
    # (:1530-1531, :1743-1758), YELLOW with WHITE frame.
    return [("blue background", [0.04, 0.04, 0.20, 0.20], P["BLUE"]),
            ("yellow rectangle", [0.35, 0.35, 0.65, 0.65], P["YELLOW"])]


def pending_loss(w, h):
    """Picture of `revoke --provoke pending-loss`, once the flip has landed.

    scenarios.rs revoke(): with the provoke it commits ONE more frame, both
    planes filled GREY over their whole size (pending_pair, the top plane too,
    so GREY on GREY), and revokes the lease before reading any event. The
    pending-loss picture is that uniform GREY extra pending frame, whatever
    the engine reports about it. On the boards (RPi5 2026-12-08, NanoPC-T6
    2026-12-09) the pending flip was reported dropped (device_lost) in the
    trace, yet the picture about 22 s into the hold was uniform grey and
    camera-check judged it PASS: dropped(device_lost) is counted in the
    trace, not seen in the picture, and grey does not mean the flip was
    reported latched. What the source does not fix is what the screen shows;
    a different picture (the last sweep frame, or what the kernel or fbcon
    puts there) is a fail to be read against the harness's pending_outcome
    reason, not necessarily a bug. Probe areas are kept clear of every edge.
    """
    return [(n, r, P["GREY"]) for n, r in probe_regions()]


def probe_regions():
    """Measure-only regions for compares without a drawing: centre and corners."""
    return [("centre", [0.45, 0.45, 0.55, 0.55]),
            ("top left", [0.08, 0.08, 0.18, 0.18]),
            ("top right", [0.82, 0.08, 0.92, 0.18]),
            ("bottom left", [0.08, 0.82, 0.18, 0.92]),
            ("bottom right", [0.82, 0.82, 0.92, 0.92])]


def build(args):
    global P
    P = PALETTES[args["palette"]]
    name = args["scenario"]
    w, h = args["width"], args["height"]
    tol, thr = args["tolerance"], args["threshold"]
    exp = {"rotation": args["rotation"], "panel": args["panel"]}
    # modeset-before and modeset-after both commit TWO_PLANES, on the original
    # and on the new mode; 'drawing' judges those colours instead of a change.
    if name == "modeset" and args["modeset_compare"] == "drawing":
        name = "two-planes"
    if name == "pending-loss":
        exp["tolerance"] = tol if tol is not None else DEFAULT_TOL
        exp["regions"] = [{"name": "grey " + n, "rect": [round(v, 4) for v in r],
                           "expect": list(c)} for n, r, c in pending_loss(w, h)]
        return exp
    if name in WP0:
        exp["tolerance"] = tol if tol is not None else (
            YUV_TOL if name == "video-ui" else DEFAULT_TOL)
        exp["regions"] = [{"name": n, "rect": [round(v, 4) for v in r],
                           "expect": list(c)} for n, r, c in wp0(name, args["frames"])]
        return exp
    if name in COLOURED or name == "recovery":
        if tol is None:
            tol = bar_tolerance(w) if name in ("rotate", "revoke") else DEFAULT_TOL
        exp["tolerance"] = tol
        exp["regions"] = [{"name": n, "rect": [round(v, 4) for v in r],
                           "expect": list(c)}
                          for n, r, c in pictures(name, args["step"], w, h, args["phase"])
                          + (revoke_edges(w, h) if name == "revoke" else [])]
        return exp
    if tol is not None:
        exp["tolerance"] = tol
    if name == "combos":
        # scenarios.rs combos(): only validate / TEST_ONLY, nothing is committed,
        # so a picture taken during the run equals the one taken before it.
        rows = probe_regions()
        want = "same"
        thr = 30 if thr is None else thr
    else:
        # stop (after the harness exits) and modeset with the default compare:
        # the regions of the hold picture must differ from the picture taken
        # after the event. Colours are not stated.
        base = args["after"]
        if base in COLOURED:
            rows = [(n, r) for n, r, _ in pictures(base, args["step"], w, h)]
        else:
            rows = probe_regions()
        want = "changed"
        thr = 60 if thr is None else thr
    exp["regions"] = [{"name": n, "rect": [round(v, 4) for v in r]}
                      for n, r in rows]
    exp["compare"] = [{"region": n, "expect": want, "threshold": thr}
                      for n, _ in rows]
    return exp


def parse(argv):
    a = {"scenario": None, "step": None, "after": "two-planes", "width": 1920,
         "height": 1080, "rotation": 0, "tolerance": None, "threshold": None,
         "panel": "full", "corners": None, "phase": "after",
         "modeset_compare": "changed", "frames": PRIORITY_FRAMES,
         "palette": DEFAULT_PALETTE}
    keys = {"--scenario": ("scenario", str), "--step": ("step", str),
            "--after": ("after", str), "--width": ("width", int),
            "--height": ("height", int), "--rotation": ("rotation", int),
            "--tolerance": ("tolerance", float),
            "--threshold": ("threshold", float), "--panel": ("panel", str),
            "--corners": ("corners", str), "--phase": ("phase", str),
            "--modeset-compare": ("modeset_compare", str),
            "--frames": ("frames", int), "--palette": ("palette", str)}
    i = 0
    try:
        while i < len(argv):
            k = argv[i]
            if k == "--list":
                return None
            if i == 0 and k in SCENARIOS:   # bare name = --scenario NAME
                a["scenario"] = k
                i += 1
                continue
            if k not in keys:
                raise InputError("unknown argument " + k)
            i += 1
            dest, conv = keys[k]
            a[dest] = conv(argv[i])
            i += 1
    except (IndexError, ValueError):
        raise InputError("bad or missing option value")
    if a["scenario"] not in SCENARIOS:
        raise InputError("usage: scenario-expect.py --scenario NAME [--step S] "
                         "[--after SCENARIO] [--width W] [--height H] "
                         "[--rotation N] [--tolerance N] [--threshold N] "
                         "[--panel full|auto|corners] [--corners x,y,...] "
                         "[--phase before|after] "
                         "[--modeset-compare changed|drawing] [--frames N] "
                         "[--palette harness|camera] | "
                         "--list; scenarios: " + " ".join(SCENARIOS))
    if a["step"] is not None and a["step"] not in STEPS:
        raise InputError("--step must be one of " + ", ".join(STEPS))
    if a["palette"] not in PALETTES:
        raise InputError("--palette must be one of " + ", ".join(PALETTES))
    if a["frames"] < 2:
        raise InputError("--frames must be at least 2")
    if a["phase"] not in PHASES:
        raise InputError("--phase must be before or after")
    if a["modeset_compare"] not in MODESET_COMPARES:
        raise InputError("--modeset-compare must be changed or drawing")
    if a["after"] not in ("combos",) + COLOURED:
        raise InputError("--after must name a harness scenario")
    if a["width"] < 64 or a["height"] < 64:
        raise InputError("--width and --height must be at least 64")
    if a["rotation"] not in (0, 90, 180, 270):
        raise InputError("--rotation must be 0, 90, 180 or 270")
    if a["panel"] == "full":
        a["panel"] = {"corners": [[0, 0], [1, 0], [1, 1], [0, 1]], "unit": "frac"}
    elif a["panel"] == "corners":
        try:
            c = [float(x) for x in (a["corners"] or "").split(",")]
        except ValueError:
            c = []
        if len(c) != 8:
            raise InputError("--panel corners needs --corners "
                             "x,y,x,y,x,y,x,y (TL,TR,BR,BL, fractions)")
        a["panel"] = {"corners": [c[k:k + 2] for k in range(0, 8, 2)],
                      "unit": "frac"}
    elif a["panel"] != "auto":
        raise InputError("--panel must be full, auto or corners")
    return a


def main(argv):
    args = parse(argv)
    if args is None:
        for s in SCENARIOS:
            print(s)
        return 0
    json.dump(build(args), sys.stdout, indent=1)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except InputError as e:
        print("scenario-expect: %s" % e, file=sys.stderr)
        sys.exit(2)
