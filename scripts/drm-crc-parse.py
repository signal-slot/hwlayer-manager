#!/usr/bin/env python3
"""drm-crc-parse: parse and compare DRM debugfs crc/data captures.

  drm-crc-parse.py show CAPTURE [--settle N] [--json]
  drm-crc-parse.py compare CAPTURE_A CAPTURE_B [--settle N] [--json]
  drm-crc-parse.py compare CAPTURE --expect EXPECT.json [--settle N] [--json]

A capture is the text read from /sys/kernel/debug/dri/N/crtc-M/crc/data:
one line per frame, a frame counter then one or more hexadecimal CRC words.
Lines whose counter is unknown (XXXXXXXX) and malformed lines are skipped.
The first N (--settle, default 2) valid frames are dropped; the remaining
frames must all carry the same tuple, otherwise the capture is UNSTABLE.

EXPECT.json holds a tuple (list of words), an object {"crc": [...]} or
{"tuples": [[...], ...]}, or a list of tuples; the capture matches if its
stable tuple equals any listed one. Words are hex strings or integers.

Prints `CRC: MATCH`, `CRC: DIFFER` or `CRC: UNSTABLE`.
Exit status: 0 MATCH, 1 DIFFER, 3 UNSTABLE, 2 usage or input error.
CRC values depend on the hardware; this tool never predicts them.
Python 3, standard library only. See scripts/drm-crc-parse-README.md.
"""
import json
import re
import sys

HEX = re.compile(r"^(?:0[xX])?([0-9a-fA-F]{1,16})$")
UNKNOWN = re.compile(r"^[xX]{8}$")


class CrcError(Exception):
    pass


def parse_capture(text):
    """Return (frames, skipped_unknown, skipped_malformed).

    frames is a list of (counter, tuple_of_ints) in file order."""
    frames, unknown, bad = [], 0, 0
    for line in text.splitlines():
        parts = line.split()
        if not parts:
            continue
        if UNKNOWN.match(parts[0]):
            unknown += 1
            continue
        m = HEX.match(parts[0])
        words = []
        ok = m is not None and len(parts) >= 2
        if ok:
            for w in parts[1:]:
                mw = HEX.match(w)
                if not mw:
                    ok = False
                    break
                words.append(int(mw.group(1), 16))
        if not ok:
            bad += 1
            continue
        frames.append((int(m.group(1), 16), tuple(words)))
    return frames, unknown, bad


def analyse(text, settle):
    frames, unknown, bad = parse_capture(text)
    rest = frames[settle:]
    info = {"frames": len(frames), "skipped_unknown": unknown,
            "skipped_malformed": bad, "settle": settle,
            "considered": len(rest)}
    if not rest:
        raise CrcError("no frames left after %d settle frames (%d valid)"
                       % (settle, len(frames)))
    distinct = []
    for _, t in rest:
        if t not in distinct:
            distinct.append(t)
    info["distinct"] = len(distinct)
    info["stable"] = len(distinct) == 1
    info["tuple"] = distinct[0] if len(distinct) == 1 else None
    return info


def fmt(t):
    return " ".join("0x%08x" % w for w in t)


def hexes(t):
    return [hex(w) for w in t] if t else None


def load_expect(path):
    try:
        with open(path) as f:
            data = json.load(f)
    except (OSError, ValueError) as e:
        raise CrcError("cannot read %s: %s" % (path, e))
    if isinstance(data, dict):
        if "tuples" in data:
            data = data["tuples"]
        elif "crc" in data:
            data = data["crc"]
        else:
            raise CrcError("EXPECT object needs a 'crc' or 'tuples' key")
    if not isinstance(data, list) or not data:
        raise CrcError("EXPECT must be a non-empty list")
    if not isinstance(data[0], list):
        data = [data]
    out = []
    for t in data:
        if not isinstance(t, list) or not t:
            raise CrcError("EXPECT tuple must be a non-empty list")
        words = []
        for w in t:
            if isinstance(w, bool):
                raise CrcError("bad EXPECT word %r" % (w,))
            if isinstance(w, int):
                words.append(w)
            elif isinstance(w, str) and HEX.match(w):
                words.append(int(HEX.match(w).group(1), 16))
            else:
                raise CrcError("bad EXPECT word %r" % (w,))
        out.append(tuple(words))
    return out


def read(path):
    try:
        with open(path, errors="replace") as f:
            return f.read()
    except OSError as e:
        raise CrcError("cannot read %s: %s" % (path, e))


def parse_args(args):
    opts = {"json": False, "settle": 2, "expect": None}
    pos = []
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--json":
            opts["json"] = True
        elif a in ("--settle", "--expect"):
            i += 1
            if i >= len(args):
                raise CrcError("%s needs a value" % a)
            if a == "--settle":
                if not args[i].isdigit():
                    raise CrcError("--settle needs a non-negative integer")
                opts["settle"] = int(args[i])
            else:
                opts["expect"] = args[i]
        elif a.startswith("-") and a != "-":
            raise CrcError("unknown option %s" % a)
        else:
            pos.append(a)
        i += 1
    if not pos or pos[0] not in ("show", "compare"):
        raise CrcError("usage: show CAPTURE | compare A B | compare A --expect F")
    return pos[0], pos[1:], opts


def main(argv):
    cmd, files, opts = parse_args(list(argv))
    settle = opts["settle"]
    if cmd == "show":
        if len(files) != 1 or opts["expect"]:
            raise CrcError("show takes one CAPTURE")
        info = analyse(read(files[0]), settle)
        verdict = "STABLE" if info["stable"] else "UNSTABLE"
        if opts["json"]:
            print(json.dumps(dict(info, verdict=verdict,
                                  tuple=hexes(info["tuple"]))))
        else:
            print("frames=%d unknown=%d malformed=%d settle=%d considered=%d"
                  % (info["frames"], info["skipped_unknown"],
                     info["skipped_malformed"], settle, info["considered"]))
            print("TUPLE: " + (fmt(info["tuple"]) if info["stable"] else "UNSTABLE"))
        return 0 if info["stable"] else 3
    # compare
    if opts["expect"]:
        if len(files) != 1:
            raise CrcError("compare --expect takes one CAPTURE")
        a = analyse(read(files[0]), settle)
        wanted = load_expect(opts["expect"])
        other_stable = True
    else:
        if len(files) != 2:
            raise CrcError("compare takes two captures or one with --expect")
        a = analyse(read(files[0]), settle)
        b = analyse(read(files[1]), settle)
        wanted = [b["tuple"]] if b["stable"] else []
        other_stable = b["stable"]
    if not (a["stable"] and other_stable):
        verdict = "UNSTABLE"
    elif a["tuple"] in wanted:
        verdict = "MATCH"
    else:
        verdict = "DIFFER"
    if opts["json"]:
        print(json.dumps({"verdict": verdict, "tuple": hexes(a["tuple"])}))
    else:
        if a["tuple"]:
            print("capture: " + fmt(a["tuple"]))
        print("CRC: " + verdict)
    return {"MATCH": 0, "DIFFER": 1, "UNSTABLE": 3}[verdict]


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except CrcError as e:
        print("drm-crc-parse: %s" % e, file=sys.stderr)
        sys.exit(2)
