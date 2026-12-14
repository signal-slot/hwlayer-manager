#!/usr/bin/env python3
"""afbc-modifier-pick.py - pick AFBC modifiers the CPU encoder can build.

Run:  python3 -I scripts/afbc-modifier-pick.py [--all] [LISTING|-]

Reads the plane/format listing printed by crates/composition-drm/examples/
probe.rs ("plane <id> <Type>: ..." followed by "formats (N): ..." or
"IN_FORMATS (N): ...", tokens FOURCC or FOURCC:0xMODIFIER) or props.rs
("plane <id>: ..." with a later "type (id N): enum ... (Name)" line; props.rs
prints only counts for IN_FORMATS, so such a plane gets a NONE line).
Per plane prints one line:
  PICK plane=<id> type=<t> format=<fourcc> modifier=0x... (<decoded>)
  NONE plane=<id> type=<t> reason=...
--all prints a PICK line for every accepted (format, modifier) pair.
"""
import re
import sys

# ---------------------------------------------------------------------------
# Accepted-flag rules, one table. Source: crates/composition-drm/examples/
# afbc_probe/afbc.rs (consts at lines 38-81, parse_modifier at line 297,
# Format::from_name at line 343). Keep it in step with that file; the test
# script cross-checks the table against afbc.rs when run from a checkout.
RULES = {
    "prefix":        0x08 << 56,     # ARM_AFBC_PREFIX
    "prefix_mask":   0xfff << 52,    # VENDOR_AND_TYPE_MASK
    "block_mask":    0xf,            # BLOCK_SIZE_MASK
    "blocks":        {1: "16x16", 2: "32x8"},  # BLOCK_SIZE_16X16/_32X8; 3,4 refused
    "allowed_flags": {0x10: "YTR", 0x40: "SPARSE", 0x80: "CBR"},
    "refused_flags": {0x20: "SPLIT", 0x100: "TILED", 0x200: "SC",
                      0x400: "DB", 0x800: "BCH", 0x1000: "USM"},  # REFUSED_FLAGS
    "formats":       ["XR24", "AR24", "XB24", "AB24"],  # Format::from_name
}
# Preference (simplest first): 16x16, SPARSE, no YTR, no CBR.
# ---------------------------------------------------------------------------

KNOWN = RULES["block_mask"]
for _m in (RULES["allowed_flags"], RULES["refused_flags"]):
    for _b in _m:
        KNOWN |= _b


def classify(raw):
    """Return (ok, decoded, reason)."""
    if raw & RULES["prefix_mask"] != RULES["prefix"]:
        return False, "", "not Arm AFBC"
    mode = raw & ~RULES["prefix_mask"] & 0xffffffffffffffff
    if mode & ~KNOWN:
        return False, "", "unknown mode bits 0x%x" % (mode & ~KNOWN)
    blk = mode & RULES["block_mask"]
    if blk not in RULES["blocks"]:
        return False, "", "block size code %d not encoded" % blk
    refused = [n for b, n in sorted(RULES["refused_flags"].items()) if mode & b]
    names = [n for b, n in sorted(RULES["allowed_flags"].items()) if mode & b]
    dec = "AFBC " + "+".join([RULES["blocks"][blk]] + names)
    if refused:
        return False, dec, "flags " + "|".join(refused) + " not encoded"
    return True, dec, ""


def rank(raw, fmt):
    mode = raw & ~RULES["prefix_mask"]
    return (mode & RULES["block_mask"] != 1,       # 16x16 first
            not mode & 0x40,                       # sparse first
            bool(mode & 0x10), bool(mode & 0x80),  # no YTR, no CBR
            RULES["formats"].index(fmt), raw)


PLANE_RE = re.compile(r"^plane (\d+)(?: type (\w+)| (\w+))?[: ]")
TYPE_RE = re.compile(r"^\s*type \(id \d+\):.*\((\w+)\)\s*$")
LIST_RE = re.compile(r"^\s*(?:formats|IN_FORMATS) \((\d+)\):\s*(.*)$")
TOKEN_RE = re.compile(r"^([A-Za-z0-9 ]{4})(?::(0x[0-9a-fA-F]+))?$")


def parse(lines):
    """probe.rs prints each plane twice: a compact "formats" summary (modifiers
    only for the first formats) and later an authoritative IN_FORMATS list.
    The IN_FORMATS list wins when present."""
    planes, cur = {}, None
    for line in lines:
        m = PLANE_RE.match(line)
        if m:
            cur = planes.setdefault(m.group(1), {"id": m.group(1), "type": "?",
                                                 "formats": None, "inf": None})
            t = m.group(2) or m.group(3)
            if t:
                cur["type"] = t.capitalize()
            continue
        if cur is None:
            continue
        m = TYPE_RE.match(line)
        if m:
            cur["type"] = m.group(1).capitalize()
            continue
        m = LIST_RE.match(line)
        if m:
            pairs = []
            for tok in m.group(2).split():
                t = TOKEN_RE.match(tok)
                if t:
                    pairs.append((t.group(1), int(t.group(2), 16) if t.group(2) else 0))
            cur["inf" if line.lstrip().startswith("IN_FORMATS") else "formats"] = pairs
    out = []
    for p in planes.values():
        p["pairs"] = p["inf"] if p["inf"] is not None else p["formats"]
        out.append(p)
    return out


def report(planes, show_all):
    out = []
    for p in planes:
        head = "plane=%s type=%s" % (p["id"], p["type"])
        if not p["pairs"]:
            out.append("NONE %s reason=no format list with modifiers in listing" % head)
            continue
        good, refused, bad_fmt = [], {}, set()
        for fmt, raw in p["pairs"]:
            if raw == 0 or raw & RULES["prefix_mask"] != RULES["prefix"]:
                continue
            ok, dec, why = classify(raw)
            if not ok:
                refused.setdefault(why, set()).add(raw)
            elif fmt not in RULES["formats"]:
                bad_fmt.add(fmt)
            else:
                good.append((rank(raw, fmt), fmt, raw, dec))
        if good:
            good.sort()
            for _, fmt, raw, dec in (good if show_all else good[:1]):
                out.append("PICK %s format=%s modifier=0x%x (%s)" % (head, fmt, raw, dec))
            continue
        if refused:
            reason = "AFBC listed but refused: " + "; ".join(
                "%s (%d modifiers)" % (w, len(s)) for w, s in sorted(refused.items()))
        elif bad_fmt:
            reason = "AFBC listed only for formats the encoder does not take: " + \
                " ".join(sorted(bad_fmt))
        else:
            reason = "no AFBC modifier listed (linear only)"
        out.append("NONE %s reason=%s" % (head, reason))
    return out


def main(argv):
    show_all = "--all" in argv
    args = [a for a in argv if a != "--all"]
    if len(args) > 1 or (args and args[0] in ("-h", "--help")):
        sys.stderr.write(__doc__)
        return 2
    src = sys.stdin if not args or args[0] == "-" else open(args[0], encoding="utf-8", errors="replace")
    planes = parse(src.read().splitlines())
    if not planes:
        sys.stderr.write("afbc-modifier-pick: no plane lines in input\n")
        return 1
    print("\n".join(report(planes, show_all)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
