#!/usr/bin/env python3
"""List display and M7 resource ownership per logical machine (LM) of an
NXP imx-sm .cfg file (syntax of configs/mx95evk.cfg, sm/doc/config.md).

Usage: python3 -I scripts/sm-cfg-owners.py FILE.cfg
Exit: 0 ok, 1 unreadable or unrecognised file, 2 usage error.
Host-only: reads one file, never touches a board.
"""
import re
import sys

# Resources that matter to the display and the M7: (group, name as written in
# the .cfg). Extend this list to watch more names.
RESOURCES = [
    ("dpu", "DC"), ("dpu", "DC0"), ("dpu", "DC1"),
    ("dpu", "DC_2DBLIT"), ("dpu", "DC_BLITINT"), ("dpu", "DC_CMDSEQ"),
    ("dpu", "DC_DISPENG"), ("dpu", "DC_DISPENG_INT"), ("dpu", "DC_FL0"),
    ("dpu", "DC_FL1"), ("dpu", "DC_INT_CTL"), ("dpu", "DC_PIXENGINE"),
    ("dpu", "DC_XPC"), ("dpu", "DC_YUV0"), ("dpu", "DC_YUV1"),
    ("dpu", "DC_YUV2"), ("dpu", "DC_YUV3"),
    ("blk-ctrl", "BLK_CTRL_DISPLAYMIX"), ("blk-ctrl", "BLK_CTRL_CAMERAMIX"),
    ("ldb/lvds", "LVDS"), ("ldb/lvds", "LDB"), ("ldb/lvds", "LVDS_PHY"),
    ("dsi", "MIPI_DSI"), ("dsi", "MIPI_PHY"),
    ("power", "PD_DISPLAY"), ("power", "PD_CAMERA"), ("power", "PD_LVDS"),
    ("power", "PERF_DISP"),
    ("clock", "CLOCK_DISP1PIX"), ("clock", "CLOCK_DISP2PIX"),
    ("clock", "CLOCK_DISP3PIX"), ("clock", "CLOCK_LDB"),
    ("clock", "CLK_DISPAPB"), ("clock", "CLK_DISPAXI"),
    ("clock", "CLK_DISPOCRAM"), ("clock", "LDB_PLL"),
    ("clock", "VIDEO_PLL1"), ("clock", "VIDEO_PLL2"),
    ("m7", "CPU_M7P"), ("m7", "CPU_M7"), ("m7", "M7P"), ("m7", "PD_M7"),
    ("m7", "LMM_1"), ("m7", "IRQSTEER_M7"),
]
WATCH = {name: group for group, name in RESOURCES}
USAGE = "usage: python3 -I sm-cfg-owners.py FILE.cfg"


def logical_lines(text):
    """Strip '#' comments (outside quotes), join trailing-backslash lines."""
    out, buf = [], ""
    for raw in text.splitlines():
        line, quote = [], False
        for ch in raw:
            if ch == '"':
                quote = not quote
            if ch == "#" and not quote:
                break
            line.append(ch)
        s = "".join(line).rstrip()
        if s.endswith("\\"):
            buf += s[:-1] + " "
            continue
        s = buf + s
        buf = ""
        if s.strip():
            out.append(s.strip())
    if buf.strip():
        out.append(buf.strip())
    return out


def split_args(rest):
    """Split 'a, b=c, name="x, y"' on commas outside quotes."""
    parts, cur, quote = [], "", False
    for ch in rest:
        if ch == '"':
            quote = not quote
        if ch == "," and not quote:
            parts.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        parts.append(cur.strip())
    return parts


def kv(parts):
    d = {}
    for p in parts:
        if "=" in p:
            k, v = p.split("=", 1)
            d[k.strip()] = v.strip().strip('"')
        else:
            d[p] = ""
    return d


def fmt(d):
    return [k if v == "" else "%s=%s" % (k, v) for k, v in d.items()]


def parse(text):
    lms, recs = [], []
    defines, lm, agent = {}, None, None
    for ln in logical_lines(text):
        m = re.match(r"^(LM\d+)\s+(.*)$", ln)
        if m:
            a = kv(split_args(m.group(2)))
            if "name" not in a:
                continue
            rest = {k: v for k, v in a.items() if k not in ("name", "did", "boot")}
            lm = {"id": m.group(1), "name": a["name"], "did": a.get("did", "?"),
                  "boot": a.get("boot", "-"), "flags": fmt(rest)}
            lms.append(lm)
            agent = None
            continue
        m = re.match(r"^([A-Za-z0-9_]+):\s*(.*)$", ln)
        if m:
            defines[m.group(1)] = kv(split_args(m.group(2)))
            continue
        m = re.match(r"^(SCMI_AGENT\d+)\s+(.*)$", ln)
        if m:
            agent = kv(split_args(m.group(2))).get("name", m.group(1))
            continue
        m = re.match(r"^([A-Za-z0-9_]+)\s+(.*)$", ln)
        if not m or lm is None or m.group(1) not in WATCH:
            continue
        name, parts = m.group(1), split_args(m.group(2))
        word = None
        if parts and "=" not in parts[0]:
            word, parts = parts[0], parts[1:]
        eff = fmt(defines.get(word, {})) if word is not None else []
        opts = [p.replace(" ", "") for p in parts
                if "=" in p and not p.startswith("msel=")]
        msel = next((p[5:] for p in parts if p.startswith("msel=")), "0")
        acc = word or ""
        if eff:
            acc += " (" + ", ".join(eff) + ")"
        if opts:
            acc += (" " if acc else "") + " ".join(opts)
        recs.append({"name": name, "lm": lm["id"], "agent": agent or "-",
                     "access": acc or "-", "msel": msel})
    return lms, recs


def table(rows):
    w = [max(len(r[i]) for r in rows) for i in range(len(rows[0]))]
    return "\n".join("  ".join(c.ljust(w[i]) for i, c in enumerate(r)).rstrip()
                     for r in rows)


def main(argv):
    if len(argv) != 2 or argv[1].startswith("-"):
        print(USAGE, file=sys.stderr)
        return 2
    try:
        with open(argv[1], encoding="utf-8") as f:
            text = f.read()
    except (OSError, UnicodeDecodeError) as e:
        print("sm-cfg-owners: cannot read %s: %s" % (argv[1], e), file=sys.stderr)
        return 1
    lms, recs = parse(text)
    if not lms:
        print("sm-cfg-owners: no LM<n> name=... line: not an imx-sm cfg",
              file=sys.stderr)
        return 1
    print("LMs")
    print(table([("LM", "NAME", "DID", "BOOT", "FLAGS")] +
                [(l["id"], l["name"], l["did"], l["boot"],
                  " ".join(l["flags"]) or "-") for l in lms]))
    print("\nResources (watch list; include files are not followed)")
    rows = [("GROUP", "RESOURCE", "LM", "AGENT", "ACCESS")]
    merged = {}
    for r in recs:
        key = (r["name"], r["lm"], r["agent"], r["access"])
        merged.setdefault(key, []).append(r["msel"])
    for group, name in RESOURCES:
        hits = [(k, v) for k, v in merged.items() if k[0] == name]
        if not hits:
            rows.append((group, name, "-", "-", "no entry in any LM"))
        for (_, lm_id, agent, access), msels in hits:
            if msels != ["0"]:
                access += " [msel %s]" % ",".join(msels)
            rows.append((group, name, lm_id, agent, access))
    print(table(rows))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
