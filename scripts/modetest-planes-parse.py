#!/usr/bin/env python3
"""Parse `modetest -p` plane dumps into a plane / format / property table.

Standard library only. See modetest-planes-parse-README.md.
"""
import argparse
import json
import re
import sys

KEY_PROPS = ("type", "zpos", "alpha", "rotation", "COLOR_ENCODING",
             "COLOR_RANGE", "IN_FORMATS")

PLANE_ROW = re.compile(
    r"^(\d+)\s+(\d+)\s+(\d+)\s+(\d+,\d+)\s+(\d+,\d+)\s+(\d+)\s+(0x[0-9a-fA-F]+)$")


def parse(text):
    """Return {plane_id(str): plane dict} from modetest -p text."""
    planes = {}
    cur = None
    prop = None
    in_blob = False
    in_planes = False
    for raw in text.splitlines():
        line = raw.rstrip()
        s = line.strip()
        if not s:
            continue
        if s == "Planes:":
            in_planes = True
            continue
        indent = len(line) - len(line.lstrip(" \t"))
        m = PLANE_ROW.match(s) if indent == 0 else None
        if m:
            in_planes = True
            cur = {"id": int(m.group(1)), "crtc": int(m.group(2)),
                   "fb": int(m.group(3)), "possible_crtcs": m.group(7),
                   "formats": [], "modifiers": {}, "props": {}}
            planes[str(cur["id"])] = cur
            prop = None
            in_blob = False
            continue
        if not in_planes or cur is None:
            continue
        if s.startswith("formats:"):
            cur["formats"] = s[len("formats:"):].split()
            continue
        if s == "props:":
            continue
        if s.startswith("in_formats blob decoded:"):
            in_blob = True
            continue
        if in_blob:
            bm = re.match(r"^([A-Za-z0-9_]{4}):\s*(.*)$", s)
            if bm:
                cur["modifiers"][bm.group(1)] = bm.group(2).split()
                continue
            in_blob = False
        pm = re.match(r"^(\d+)\s+(\S+):$", s)
        if pm:
            prop = cur["props"].setdefault(pm.group(2), {"id": int(pm.group(1))})
            continue
        km = re.match(r"^(flags|values|enums|value):\s*(.*)$", s)
        if km and prop is not None:
            k, v = km.groups()
            prop[k] = v.split() if k in ("flags", "values", "enums") else v
    for p in planes.values():
        p["formats"] = sorted(set(p["formats"]))
    return planes


def summary(p):
    """Compact per-plane dict used by the table and the diff."""
    props = p["props"]
    out = {"id": p["id"], "crtcs": p["possible_crtcs"], "formats": p["formats"]}
    for name in KEY_PROPS:
        pr = props.get(name)
        if pr is None:
            continue
        if name == "type":
            val = None
            for e in pr.get("enums", []):
                n, _, v = e.partition("=")
                if v == pr.get("value"):
                    val = n
            out[name] = val or pr.get("value")
        elif name == "IN_FORMATS":
            out[name] = dict(sorted(p["modifiers"].items()))
        elif "range" in pr.get("flags", []):
            out[name] = {"range": " ".join(pr.get("values", [])),
                         "value": pr.get("value")}
        elif pr.get("enums"):
            out[name] = {"enums": " ".join(pr["enums"]),
                         "value": pr.get("value")}
        else:
            out[name] = {"value": pr.get("value")}
    out["other_props"] = sorted(n for n in props if n not in KEY_PROPS)
    return out


def _cell(v):
    if v is None:
        return "-"
    if isinstance(v, dict):
        return "; ".join(f"{k}={x}" for k, x in v.items())
    if isinstance(v, list):
        return " ".join(v)
    return str(v)


def to_markdown(planes):
    cols = ["id", "type", "crtcs", "zpos", "alpha", "rotation",
            "COLOR_ENCODING", "COLOR_RANGE", "formats", "IN_FORMATS"]
    lines = ["| " + " | ".join(cols) + " |",
             "|" + "|".join(["---"] * len(cols)) + "|"]
    for pid in sorted(planes, key=int):
        s = summary(planes[pid])
        row = []
        for c in cols:
            v = s.get(c)
            if c == "formats":
                v = f"{len(v)}: " + " ".join(v)
            elif c == "IN_FORMATS":
                mods = sorted({m for ms in (v or {}).values() for m in ms})
                v = f"{len(v)} fmts, mods " + " ".join(mods) if v else None
            row.append(_cell(v).replace("|", "\\|"))
        lines.append("| " + " | ".join(row) + " |")
    return "\n".join(lines) + "\n"


def diff(a, b):
    """List of human-readable differences between two parsed dumps."""
    out = []
    for pid in sorted(set(a) | set(b), key=int):
        if pid not in b:
            out.append(f"plane {pid}: removed")
            continue
        if pid not in a:
            out.append(f"plane {pid}: added")
            continue
        sa, sb = summary(a[pid]), summary(b[pid])
        for k in sorted(set(sa) | set(sb)):
            va, vb = sa.get(k), sb.get(k)
            if va == vb:
                continue
            if k == "formats":
                add = " ".join(sorted(set(vb) - set(va)))
                rem = " ".join(sorted(set(va) - set(vb)))
                out.append(f"plane {pid}: formats +[{add}] -[{rem}]")
            else:
                out.append(f"plane {pid}: {k}: {_cell(va)} -> {_cell(vb)}")
    return out


def load(path):
    if path == "-":
        return parse(sys.stdin.read())
    with open(path, encoding="utf-8", errors="replace") as f:
        return parse(f.read())


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("dump", help="modetest -p output file, or - for stdin")
    ap.add_argument("other", nargs="?", help="second dump (with --diff)")
    ap.add_argument("--format", choices=("json", "markdown"), default="json")
    ap.add_argument("--full", action="store_true",
                    help="JSON: emit all properties, not the summary")
    ap.add_argument("--diff", action="store_true",
                    help="diff DUMP against OTHER; exit 1 if different")
    args = ap.parse_args(argv)
    try:
        a = load(args.dump)
        if not a:
            print("error: no planes found in " + args.dump, file=sys.stderr)
            return 2
        if args.diff:
            if not args.other:
                ap.error("--diff needs two dumps")
            b = load(args.other)
            d = diff(a, b)
            print("\n".join(d) if d else "no differences")
            return 1 if d else 0
    except OSError as e:
        print(f"error: {e}", file=sys.stderr)
        return 2
    if args.format == "markdown":
        sys.stdout.write(to_markdown(a))
    elif args.full:
        json.dump(a, sys.stdout, indent=2, sort_keys=True)
        print()
    else:
        json.dump({k: summary(a[k]) for k in sorted(a, key=int)},
                  sys.stdout, indent=2, sort_keys=True)
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
