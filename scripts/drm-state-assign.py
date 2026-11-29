#!/usr/bin/env python3
"""Parse a DRM debugfs atomic 'state' dump into a plane assignment table.

Input format: drm_atomic_plane_print_state / drm_atomic_crtc_print_state /
drm_atomic_connector_print_state (drivers/gpu/drm/drm_atomic.c), as written
by /sys/kernel/debug/dri/N/state.  Both the kernel's one-attribute-per-line,
tab-indented form and the compact form with several key=value pairs on one
line (as quoted in docs/observed/bcm2711-cm4-topology.md) are read.

  drm-state-assign.py DUMP            markdown table of active planes
  drm-state-assign.py --json DUMP     the same data as JSON
  drm-state-assign.py --diff A B      exit 0 if A and B agree on assignment,
                                      1 if not (differences listed), 2 on error

An active plane has crtc != (null) and fb != 0.  --diff compares, per plane,
the CRTC, fb size, format, modifier, src, dst and zpos; fb ids, refcounts and
the allocator are ignored because they change between two dumps.  DUMP may
be '-' for stdin.  Run with: python3 -I scripts/drm-state-assign.py ...
"""
import json
import re
import sys

HEAD = re.compile(r"^(plane|crtc|connector)\[(\d+)\]:\s*(.*)$")
KEY = re.compile(r"(?<![\w.\[\]-])([A-Za-z_][\w-]*(?:\[\d+\])?)\s*=\s*")
NULL = "(null)"


def pairs(text):
    """key=value pairs of one line; a value runs to the next key."""
    text = text.replace("allocated by", "allocated_by")
    ms = list(KEY.finditer(text))
    out = []
    for i, m in enumerate(ms):
        end = ms[i + 1].start() if i + 1 < len(ms) else len(text)
        out.append((m.group(1), text[m.end():end].strip()))
    return out


def parse(text):
    """Return {'plane': {id: obj}, 'crtc': {...}, 'connector': {...}}."""
    objs = {"plane": {}, "crtc": {}, "connector": {}}
    cur = None
    skip_indent = None  # indent of an open 'layers:' sub-block, else None
    for raw in text.splitlines():
        if not raw.strip():
            continue
        m = HEAD.match(raw)
        if skip_indent is not None:
            # 'layers:' holds per-plane-of-fb lines and obj[N]: GEM lines
            # (size=<bytes>, name=, refcount=) that must not overwrite the
            # framebuffer-level keys; it ends at the next line that is not
            # indented deeper than 'layers:' itself.
            if not m and len(raw) - len(raw.lstrip()) > skip_indent:
                continue
            skip_indent = None
        if not m and raw.strip() == "layers:":
            skip_indent = len(raw) - len(raw.lstrip())
            continue
        if m:
            kind, num, rest = m.group(1), int(m.group(2)), m.group(3)
            first = KEY.search(rest)
            name = (rest[:first.start()] if first else rest).strip()
            cur = {"id": num, "name": name, "attrs": {}}
            objs[kind][num] = cur
            line = rest[first.start():] if first else ""
        elif cur is None:
            continue
        else:
            line = raw.strip()
        for k, v in pairs(line):
            if k == "fb":
                mm = re.match(r"(\d+)\s*\(allocated_by\s+(.*)\)\s*$", v)
                if mm:
                    cur["attrs"]["allocated_by"] = mm.group(2)
                    v = mm.group(1)
            cur["attrs"][k] = v
    return objs


def num(s):
    s = s.lstrip("+")
    f = float(s)
    return str(int(f)) if f == int(f) else ("%.6f" % f).rstrip("0")


GEOM = re.compile(
    r"^(\d+(?:\.\d+)?)x(\d+(?:\.\d+)?)([+-]\d+(?:\.\d+)?)([+-]\d+(?:\.\d+)?)$")


def rect(s):
    """'WxH+X+Y' (fixed-point allowed) -> normalised 'WxH+X+Y' or None."""
    m = GEOM.match(s or "")
    if not m:
        return None
    w, h, x, y = (num(g) for g in m.groups())
    x = x if x.startswith("-") else "+" + x
    y = y if y.startswith("-") else "+" + y
    return "%sx%s%s%s" % (w, h, x, y)


def assignments(objs):
    """List of active planes as dicts, ordered by crtc id, zpos, plane id."""
    crtc_ids = {c["name"]: c["id"] for c in objs["crtc"].values()}
    rows = []
    for p in objs["plane"].values():
        a = p["attrs"]
        crtc = a.get("crtc", NULL)
        fb = a.get("fb", "0")
        if crtc == NULL or fb in ("0", ""):
            continue
        fmt = a.get("format", "")
        zpos = a.get("normalized-zpos")
        rows.append({
            "plane": p["id"],
            "name": p["name"],
            "crtc": crtc_ids.get(crtc),
            "crtc_name": crtc,
            "fb": int(fb),
            "fb_size": a.get("size"),
            "format": fmt.split()[0] if fmt else None,
            "modifier": a.get("modifier"),
            "src": rect(a.get("src-pos")),
            "dst": rect(a.get("crtc-pos")),
            "zpos": int(zpos, 16) if zpos is not None else None,
            "allocated_by": a.get("allocated_by"),
        })
    rows.sort(key=lambda r: (r["crtc"] if r["crtc"] is not None else 1 << 31,
                             r["zpos"] if r["zpos"] is not None else -1,
                             r["plane"]))
    return rows


def summary(objs):
    return {
        "crtcs": [{"id": c["id"], "name": c["name"],
                   "enable": c["attrs"].get("enable"),
                   "active": c["attrs"].get("active")}
                  for c in objs["crtc"].values()],
        "connectors": [{"id": c["id"], "name": c["name"],
                        "crtc": c["attrs"].get("crtc", NULL)}
                       for c in objs["connector"].values()],
    }


def table(rows):
    cols = ["plane", "name", "crtc", "fb size", "format", "src", "dst", "zpos"]
    out = ["| " + " | ".join(cols) + " |", "|" + " --- |" * len(cols)]
    for r in rows:
        crtc = "%s (%s)" % (r["crtc"], r["crtc_name"]) \
            if r["crtc"] is not None else r["crtc_name"]
        cells = [r["plane"], r["name"], crtc, r["fb_size"], r["format"],
                 r["src"], r["dst"], r["zpos"]]
        out.append("| " + " | ".join("-" if c is None else str(c)
                                     for c in cells) + " |")
    if not rows:
        out.append("| (no active plane) |" + " |" * (len(cols) - 1))
    return "\n".join(out)


COMPARE = ("crtc", "crtc_name", "fb_size", "format", "modifier", "src", "dst",
           "zpos")


def diff(ra, rb):
    """List of human-readable differences between two assignments."""
    da = {r["plane"]: r for r in ra}
    db = {r["plane"]: r for r in rb}
    out = []
    for pid in sorted(set(da) | set(db)):
        if pid not in db:
            out.append("plane %d: active only in A" % pid)
        elif pid not in da:
            out.append("plane %d: active only in B" % pid)
        else:
            for k in COMPARE:
                if da[pid][k] != db[pid][k]:
                    out.append("plane %d: %s %s -> %s"
                               % (pid, k, da[pid][k], db[pid][k]))
    return out


def load(path):
    if path == "-":
        return parse(sys.stdin.read())
    with open(path, encoding="utf-8", errors="replace") as f:
        return parse(f.read())


def main(argv):
    as_json = False
    args = []
    mode_diff = False
    for a in argv:
        if a == "--json":
            as_json = True
        elif a == "--diff":
            mode_diff = True
        elif a in ("-h", "--help"):
            print(__doc__)
            return 0
        elif a.startswith("--"):
            print("unknown option " + a, file=sys.stderr)
            return 2
        else:
            args.append(a)
    try:
        if mode_diff:
            if len(args) != 2:
                print("--diff needs two dumps", file=sys.stderr)
                return 2
            ra, rb = (assignments(load(p)) for p in args)
            d = diff(ra, rb)
            if as_json:
                print(json.dumps({"agree": not d, "differences": d}, indent=2))
            elif d:
                print("DISAGREE: %d difference(s)" % len(d))
                for line in d:
                    print("- " + line)
            else:
                print("AGREE: %d active plane(s), same assignment" % len(ra))
            return 1 if d else 0
        if len(args) != 1:
            print("usage: drm-state-assign.py [--json] DUMP | --diff A B",
                  file=sys.stderr)
            return 2
        objs = load(args[0])
        rows = assignments(objs)
        if not objs["plane"]:
            print("no plane[N] block found in the dump", file=sys.stderr)
            return 2
        if as_json:
            data = {"planes": rows}
            data.update(summary(objs))
            print(json.dumps(data, indent=2))
        else:
            print(table(rows))
        return 0
    except OSError as e:
        print("cannot read: %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
