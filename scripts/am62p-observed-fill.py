#!/usr/bin/env python3
"""Draft docs/observed/am62p.md from an M3 AM62P session directory.

    python3 -I scripts/am62p-observed-fill.py SESSION_DIR YYYY-MM-DD
            [--template FILE] > am62p.md

Reads, when present, in SESSION_DIR:
    console.txt         board test console (SCENE / RESULT lines; the trace
                        buffer dump, or any text that contains the lines)
    board-info.md       output of scripts/am62p-board-info.sh
    state-before.txt    output of am62p-state-snapshot.sh (before the session)
    state-after.txt     the same after the Torizon reboot (only counted)
Alternatives accepted: console.log, trace.txt; board-info.txt;
state-snapshot.txt for state-before.txt.

Prints the template (docs/observed/am62p-template.md) with every row filled
from those files only. A row without data says "not recorded" in the value and
the tag column; nothing is invented and nothing is tagged observed without a
value. Lines that look like IPv4 addresses, host names, serial numbers or
/dev/tty paths are dropped before use; stderr says how many, never what.
Standard library only.
"""
import os
import re
import sys

REPORT = "docs/m3-am62p-report.md"
NR = "not recorded"

CONSOLE_NAMES = ("console.txt", "console.log", "trace.txt")
INFO_NAMES = ("board-info.md", "board-info.txt")
BEFORE_NAMES = ("state-before.txt", "state-snapshot.txt")
AFTER_NAMES = ("state-after.txt",)

# Built from pieces so this file does not hold a literal of the shapes that
# the repository's secret scanners look for.
OCT = r"[0-9]{1,3}"
DROP = [
    ("ipv4", re.compile(r"(?<![0-9.])(?:" + OCT + r"\.){3}" + OCT + r"(?![0-9])")),
    ("hostname", re.compile(
        r"(?i)\b[a-z0-9][a-z0-9-]*(?:\.[a-z0-9-]+)*\.(?:local|lan|home|internal|"
        r"localdomain|ts\.net|net|com|org|io)\b"
        r"|\bhost(?:name)?\b\s*[:=]|[a-z_][a-z0-9_-]*@[a-z0-9]")),
    ("serial", re.compile(
        r"(?i)\bserial[ _-]?(?:number|no)?\b\s*[:=#]|\bserial\s+[0-9a-z]{4,}"
        r"|\bSN[-:=]\w+|\b[0-9a-f]{32}\b")),
    ("tty", re.compile(r"/dev/(?:tty(?!RPMSG)|serial/)")),
]

SCENE_RE = re.compile(
    r"SCENE (\d+) (\S+): status (-?\d+) \(expected (-?\d+)\), "
    r"commits (\d+) latched (\d+) \(\+(\d+), expected \+(\d+)\), "
    r"presented (\S+), released (\d+) \(expected (\d+)\): (\w+)")
RESULT_RE = re.compile(r"RESULT (PASS|FAIL)(?: \((\d+) scenes, vsyncs (\d+)\))?")
SETUP_RE = re.compile(r"SETUP: panel (\d+x\d+)")


def read_filtered(session, names, label, drops):
    """First existing file of NAMES, as a list of lines, with risky lines dropped."""
    for n in names:
        p = os.path.join(session, n)
        if os.path.isfile(p):
            with open(p, encoding="utf-8", errors="replace") as f:
                raw = f.read().splitlines()
            keep = []
            for ln in raw:
                for kind, rx in DROP:
                    if rx.search(ln):
                        drops.setdefault((n, kind), 0)
                        drops[(n, kind)] += 1
                        break
                else:
                    keep.append(ln)
            return keep
    return None


def cell(s):
    return re.sub(r"\s+", " ", s).replace("|", "/").strip()


def parse_info(lines):
    """board-info.md table -> dict key -> value."""
    d = {}
    for ln in lines or []:
        m = re.match(r"\|\s*(.+?)\s*\|\s*(.*?)\s*\|\s*$", ln)
        if m and m.group(1) not in ("Item", "---"):
            d[m.group(1)] = m.group(2)
    return d


def parse_console(lines):
    scenes, result, setup = {}, None, None
    for ln in lines or []:
        m = SCENE_RE.search(ln)
        if m:
            g = m.groups()
            scenes[int(g[0])] = dict(
                name=g[1], status=int(g[2]), exp_status=int(g[3]),
                commits=int(g[4]), latched=int(g[5]), delta=int(g[6]),
                exp_delta=int(g[7]), presented=g[8], released=int(g[9]),
                exp_released=int(g[10]), verdict=g[11])
            continue
        m = RESULT_RE.search(ln)
        if m:
            result = m.groups()
            continue
        m = SETUP_RE.search(ln)
        if m:
            setup = m.group(1)
    return scenes, result, setup


def build_values(session, drops):
    V = {}  # row label -> value
    extra = []  # (label, value, section)
    con = read_filtered(session, CONSOLE_NAMES, "console", drops)
    info = parse_info(read_filtered(session, INFO_NAMES, "board-info", drops))
    before = read_filtered(session, BEFORE_NAMES, "state", drops)
    after = read_filtered(session, AFTER_NAMES, "state-after", drops)

    # board-info
    if info.get("device-tree model"):
        v = info["device-tree model"]
        if info.get("device-tree compatible"):
            v += " (compatible: %s)" % info["device-tree compatible"]
        V["Board (module, carrier, revision, silicon revision)"] = v
    bsp = [info[k] for k in ("os-release PRETTY_NAME", "os-release VERSION",
                             "os-release BUILD_ID") if info.get(k)]
    if bsp:
        V["BSP / image (Torizon OS version, build)"] = "; ".join(bsp)
    kern = [info[k] for k in ("kernel release (uname -r)", "kernel version (uname -v)")
            if info.get(k)]
    if kern:
        V["Kernel (`uname -a`)"] = "; ".join(kern) + " (release; version, from /proc)"
    drm = ["%s: %s" % (k[4:], v) for k, v in info.items() if k.startswith("drm ")]
    if drm:
        V["Panel (model, mode, connector, DSS route)"] = (
            "; ".join(drm) + " (DSS route: " + NR + ")")
        V["CRTCs / outputs"] = "connectors seen: " + "; ".join(drm)
    rp = ["%s: %s" % (k, v) for k, v in info.items() if k.startswith("remoteproc ")]
    if rp:
        V["Firmware image (R5F test image, how installed)"] = (
            "; ".join(rp) + " (how installed: " + NR + ")")
    elif info:
        pass

    # state snapshot
    if before:
        tid = [l[len("driver "):] for l in before if l.startswith("driver ") and "tidss" in l]
        if tid:
            V["Display controller"] = "driver " + "; ".join(tid) + " (state snapshot before the session)"
        wes = [l[len("unit "):] for l in before if l.startswith("unit ") and "weston" in l.lower()]
        if wes:
            V["Weston on the board"] = "service state before the session: " + "; ".join(wes)

    # console
    scenes, result, setup = parse_console(con)
    if con is not None and (scenes or result):
        parts = ["%d SCENE line(s)" % len(scenes)]
        if result:
            parts.append("RESULT " + result[0] + (
                " (%s scenes, vsyncs %s)" % (result[1], result[2]) if result[1] else ""))
        else:
            parts.append("no RESULT line")
        V["Console (remoteproc trace buffer)"] = "; ".join(parts) + " (console file of the session)"
    if scenes:
        n = len(scenes)
        eq = sum(1 for s in scenes.values() if s["commits"] == s["latched"])
        last = scenes[max(scenes)]
        okc = sum(1 for s in scenes.values() if s["verdict"] == "ok")
        V["`latched_count` follows"] = (
            "latched equals commits at the end of %d of %d recorded scene(s); "
            "last scene %d: commits %d latched %d" % (eq, n, max(scenes), last["commits"], last["latched"]))
        V["Board test"] = "%d of %d recorded scene(s) ok%s" % (
            okc, n, "; RESULT " + result[0] if result else "; no RESULT line")
        for k in sorted(scenes):
            s = scenes[k]
            sec = "Refused scenes" if s["exp_status"] != 0 else "Commits vs latched (GO bit)"
            extra.append(("Scene %d %s" % (k, s["name"]),
                          "status %d (expected %d); commits %d latched %d (+%d, expected +%d); "
                          "presented %s; released %d (expected %d); %s" % (
                              s["status"], s["exp_status"], s["commits"], s["latched"],
                              s["delta"], s["exp_delta"], s["presented"], s["released"],
                              s["exp_released"], s["verdict"]), sec))
        ref = [(k, s) for k, s in sorted(scenes.items()) if s["exp_status"] != 0]
        if ref:
            extra.append(("Refused scenes", "; ".join(
                "scene %d status %d, latched +%d" % (k, s["status"], s["delta"]) for k, s in ref),
                "Refused scenes"))
    if setup:
        extra.append(("Panel size printed by the firmware", setup, "Panel"))
    if result and result[2]:
        extra.append(("Vsyncs counted by the firmware", result[2], "Commits vs latched (GO bit)"))
    if after is not None and before is not None:
        extra.append(("State snapshot after the reboot", "SAME" if before == after
                      else "differs (compare with am62p-state-snapshot.sh)", "Restore"))
    return V, extra


def main(argv):
    args = argv[1:]
    tmpl = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..",
                        "docs", "observed", "am62p-template.md")
    if "--template" in args:
        i = args.index("--template")
        if i + 1 >= len(args):
            print("--template needs a file", file=sys.stderr)
            return 2
        tmpl = args[i + 1]
        del args[i:i + 2]
    if len(args) != 2 or not os.path.isdir(args[0]) or not re.fullmatch(r"\d{4}-\d\d-\d\d", args[1]):
        print("usage: am62p-observed-fill.py SESSION_DIR YYYY-MM-DD [--template FILE]", file=sys.stderr)
        return 2
    session, date = args
    try:
        with open(tmpl, encoding="utf-8") as f:
            tlines = f.read().splitlines()
    except OSError as e:
        print("cannot read template: %s" % e.strerror, file=sys.stderr)
        return 2
    drops = {}
    V, extra = build_values(session, drops)
    V["Date of the run"] = date
    tag = "observed (%s)" % date

    start = next((i for i, l in enumerate(tlines) if l.startswith("## Session")), None)
    if start is None:
        print("template has no '## Session' section", file=sys.stderr)
        return 2
    out = [
        "# Verdin AM62P: observed (DRAFT)",
        "",
        "**Mechanical draft** from the session files of %s by "
        "`scripts/am62p-observed-fill.py`. Every value comes from a session "
        "file; a field without data says `%s`. Rows tagged `observed (%s)` "
        "cite the section of `%s` that holds the evidence. Nothing here is "
        "`read from source` or `inferred`; the reader adds those tags and the "
        "conclusions, and reviews the file before it is committed." % (date, NR, date, REPORT),
        "",
    ]
    row_re = re.compile(r"^\|\s*(.+?)\s*\|\s*`<(?:value|row)>`\s*\|\s*`<observed[^`]*>`\s*\|\s*`<report §([^>]*)>`\s*\|\s*$")
    filled = missing = 0

    def emit(label, value, sec):
        nonlocal filled, missing
        if value:
            filled += 1
            out.append("| %s | %s | %s | §%s |" % (label, cell(value), tag, sec))
        else:
            missing += 1
            out.append("| %s | %s | %s | §%s |" % (label, NR, NR, sec))

    for ln in tlines[start:]:
        m = row_re.match(ln)
        if not m:
            out.append(ln)
            continue
        label, sec = m.group(1), m.group(2)
        if label == "`<row>`" or label == "<row>":
            if extra:
                for l2, v2, s2 in extra:
                    emit(l2, v2, s2)
            else:
                out.append("| (none) | %s | %s | §%s |" % (NR, NR, sec))
            continue
        emit(label, V.get(label), sec)
    print("\n".join(out))

    for (fn, kind), n in sorted(drops.items()):
        print("am62p-observed-fill: dropped %d line(s) of %s that look like %s" % (n, fn, kind),
              file=sys.stderr)
    print("am62p-observed-fill: %d field(s) filled, %d not recorded" % (filled, missing),
          file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
