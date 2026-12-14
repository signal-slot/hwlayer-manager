#!/usr/bin/env python3
"""Expected cursor box in still pixels from a plane_commit --layer spec.

See scripts/cursor-expect-README.md. Python 3, standard library only.
Run with: python3 -I scripts/cursor-expect.py ...
"""
import math
import re
import sys

USAGE = ("usage: cursor-expect.py (--layer SPEC | --line 'LAYER ...') "
         "--mode WxH --still WxH [--tolerance N]")
FORMATS = ("XR24", "AR24", "NV12")


class InputError(Exception):
    pass


def size(text, what):
    m = re.fullmatch(r"(\d+)x(\d+)", text)
    if not m or int(m.group(1)) == 0 or int(m.group(2)) == 0:
        raise InputError(f"bad {what} {text!r}: want WxH, both above 0")
    return int(m.group(1)), int(m.group(2))


def parse_layer(text):
    """Return (plane, format, src, dst) from a spec or a LAYER line."""
    t = text.strip()
    if t.startswith("LAYER "):
        t = t[6:]
    # dst has commas inside; pull it out before splitting the rest.
    m = re.search(r"(?:^|[\s,])dst=(-?\d+),(-?\d+),(\d+x\d+)(?=$|[\s,])", t)
    if not m:
        raise InputError("layer needs dst=X,Y,WxH")
    dw, dh = size(m.group(3), "dst size")
    dst = (int(m.group(1)), int(m.group(2)), dw, dh)
    rest = t[:m.start()] + " " + t[m.end():]
    pairs = {}
    for piece in re.split(r"[\s,]+", rest.strip()):
        if not piece:
            continue
        if "=" not in piece:
            raise InputError(f"{piece!r} is not key=value")
        k, v = piece.split("=", 1)
        pairs[k] = v
    for need in ("plane", "format", "src"):
        if need not in pairs:
            raise InputError(f"layer needs {need}=")
    if not pairs["plane"].isdigit():
        raise InputError(f"bad plane {pairs['plane']!r}")
    if pairs["format"] not in FORMATS:
        raise InputError(f"bad format {pairs['format']!r}")
    return int(pairs["plane"]), pairs["format"], size(pairs["src"], "src"), dst


def expect(dst, src, mode, still, tol):
    mw, mh = mode
    sw, sh = still
    sx, sy = sw / mw, sh / mh
    if abs(sx - sy) > 0.02 * max(sx, sy):
        raise InputError(f"still {sw}x{sh} is not a uniform scale of mode {mw}x{mh}")
    x, y, w, h = dst
    cx0, cy0 = max(x, 0), max(y, 0)
    cx1, cy1 = min(x + w, mw), min(y + h, mh)
    clipped = (cx0, cy0, cx1, cy1) != (x, y, x + w, y + h)
    if cx0 >= cx1 or cy0 >= cy1:
        raise InputError("cursor is entirely off the mode; no box")
    box = (max(math.floor(cx0 * sx) - tol, 0), max(math.floor(cy0 * sy) - tol, 0),
           min(math.ceil(cx1 * sx) + tol, sw), min(math.ceil(cy1 * sy) + tol, sh))
    return box, sx, sy, clipped


def main(argv):
    opts = {"--layer": None, "--line": None, "--mode": None, "--still": None,
            "--tolerance": "0"}
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ("-h", "--help"):
            print(USAGE)
            return 0
        if a not in opts or i + 1 >= len(argv):
            print(f"cursor-expect: bad argument {a!r}\n{USAGE}", file=sys.stderr)
            return 2
        opts[a] = argv[i + 1]
        i += 2
    try:
        spec = opts["--layer"] if opts["--layer"] is not None else opts["--line"]
        if spec is None or (opts["--layer"] is not None and opts["--line"] is not None):
            raise InputError("give exactly one of --layer and --line")
        if opts["--mode"] is None or opts["--still"] is None:
            raise InputError("--mode and --still are needed")
        if not opts["--tolerance"].isdigit():
            raise InputError(f"bad tolerance {opts['--tolerance']!r}")
        plane, fmt, src, dst = parse_layer(spec)
        box, sx, sy, clipped = expect(dst, src, size(opts["--mode"], "mode"),
                                      size(opts["--still"], "still"),
                                      int(opts["--tolerance"]))
    except InputError as e:
        print(f"cursor-expect: {e}", file=sys.stderr)
        return 2
    print("EXPECT-BOX %d %d %d %d %.6g %.6g" % (*box, sx, sy))
    if clipped:
        print(f"CLIPPED dst={dst[0]},{dst[1]},{dst[2]}x{dst[3]} runs past the mode")
    if src != (dst[2], dst[3]):
        print(f"SCALED src={src[0]}x{src[1]} dst={dst[2]}x{dst[3]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
