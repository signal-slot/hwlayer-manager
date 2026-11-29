#!/usr/bin/env python3
"""Write an am62p-matrix-fill facts file from an M3 session directory.

See am62p-matrix-facts-README.md. Standard library only.
"""
import argparse
import json
import os
import re
import sys

TAGS = ("observed", "read from source", "inferred", "not recorded")
TRACE_NAMES = ("trace.txt", "trace0.txt", "trace.log", "console.txt")
BOARD_INFO_NAMES = ("board-info.md", "board-info.txt", "board-info")
EXTRA_NAME = "facts-extra.txt"

SCENE_RE = re.compile(
    r"SCENE (\d+) ([A-Za-z0-9_-]+): status (-?\d+) \(expected (-?\d+)\), "
    r"commits (\d+) latched (\d+) \(\+(\d+), expected \+(\d+)\), "
    r"presented (\S+), released (\d+) \(expected (\d+)\): (\w+)")
VERDICT_RE = re.compile(r"^VERDICT: (PASS|FAIL)\s*$")

# Lines that hold a board address, host name, serial number or UART path are
# dropped before anything is read from them.
SECRET_RES = [
    re.compile(r"\b\d{1,3}(\.\d{1,3}){3}\b"),
    re.compile(r"\b[0-9A-Fa-f]{2}([:-][0-9A-Fa-f]{2}){5}\b"),
    re.compile(r"\b[0-9A-Fa-f]{32}\b"),
    re.compile(r"/dev/(tty|serial)"),
    re.compile(r"(?i)\b(verdin|colibri|apalis|aquila|smarc)-[a-z0-9]+-\d{8}\b"),
    re.compile(r"(?i)serial\S*\s*[:=]?\s*(?!<redacted>)[0-9A-Za-z]{6,}"),
    re.compile(r"\b[\w.-]+@[A-Za-z][\w.-]*"),
]

# Rows this script can fill, in output order.
CANDIDATES = ["Planes (count, type)", "Planes and overlay", "Commit / latch model",
              "VSYNC reporting", "`latched_count` follows", "Board test"]


def die(msg):
    print("am62p-matrix-facts: " + msg, file=sys.stderr)
    sys.exit(2)


def warn(msg):
    print("am62p-matrix-facts: warning: " + msg, file=sys.stderr)


def is_secret(line):
    return any(r.search(line) for r in SECRET_RES)


def read_lines(path, name):
    """Lines of a file with secret-bearing lines dropped (warned by number)."""
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            raw = f.read().replace("\0", "").splitlines()
    except OSError:
        return None
    out = []
    for n, line in enumerate(raw, 1):
        if is_secret(line):
            warn("%s line %d dropped: looks like a host name, address, serial number or UART path"
                 % (name, n))
        else:
            out.append(line)
    return out


def first_existing(d, names):
    for n in names:
        p = os.path.join(d, n)
        if os.path.isfile(p) and os.path.getsize(p) > 0:
            return p
    return None


def is_sep(line):
    return re.match(r"^\s*\|[\s:|-]+\|\s*$", line) is not None and "-" in line


def matrix_labels(path):
    """label -> list of AM62P table numbers (same rules as the fill tool)."""
    try:
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
    except OSError as e:
        die(str(e))
    labels = {}
    intable, col, tabno = False, 0, 0
    for line in lines:
        if not line.lstrip().startswith("|"):
            intable = False
            continue
        if is_sep(line):
            continue
        parts = line.split("|")
        if not intable:
            intable, col = True, 0
            for c in range(1, len(parts) - 1):
                if parts[c].strip().startswith("AM62P"):
                    col = c
                    break
            if col:
                tabno += 1
            continue
        if col and len(parts) > col + 1:
            labels.setdefault(parts[1].strip(), []).append(tabno)
    return labels


def parse_console(lines):
    """Last SCENE line per scene number, and the last RESULT line."""
    scenes, result = {}, None
    for line in lines:
        m = SCENE_RE.search(line)
        if m:
            g = m.groups()
            scenes[int(g[0])] = dict(
                name=g[1], status=int(g[2]), commits=int(g[4]), latched=int(g[5]),
                delta=int(g[6]), presented=g[8], released=int(g[9]), verdict=g[11])
            continue
        m = re.search(r"RESULT (PASS|FAIL)\b", line)
        if m:
            v = re.search(r"vsyncs (\d+)", line)
            result = dict(verdict=m.group(1), vsyncs=int(v.group(1)) if v else None)
    return scenes, result


def read_verdicts(d):
    out = {}
    for n in range(1, 9):
        for ext in ("txt", "json"):
            name = "verdicts/scene%d.%s" % (n, ext)
            p = os.path.join(d, name)
            if not (os.path.isfile(p) and os.path.getsize(p) > 0):
                continue
            if ext == "txt":
                for line in read_lines(p, name) or []:
                    m = VERDICT_RE.match(line.strip())
                    if m:
                        out[n] = m.group(1)
            else:
                try:
                    with open(p, encoding="utf-8") as f:
                        data = json.load(f)
                    if isinstance(data, dict) and isinstance(data.get("pass"), bool):
                        out[n] = "PASS" if data["pass"] else "FAIL"
                except (OSError, ValueError):
                    warn("%s unreadable; ignored" % name)
            break
    return out


def build_facts(scenes, result, verdicts):
    """Return {label: (value, tag)} for the rows the session supports."""
    facts = {}
    s2 = scenes.get(2)
    if s2 and s2["status"] == 0 and s2["presented"] == "yes":
        facts["Planes (count, type)"] = (
            "two planes used by the board test (application plane under safety plane); "
            "the total number of DSS planes is not read by the console", "observed")
        v = "two-plane composition accepted: scene 2 %s status 0, presented, latched +%d, released %d" % (
            s2["name"], s2["delta"], s2["released"])
        if 2 in verdicts:
            v += "; camera-check scene 2 %s" % verdicts[2]
        facts["Planes and overlay"] = (v, "observed")
    if scenes:
        nums = sorted(scenes)
        eq = [n for n in nums if scenes[n]["commits"] == scenes[n]["latched"]]
        last = scenes[nums[-1]]
        v = ("after scene %d commits %d, latched %d; commits equal latched in %d of %d console scenes"
             % (nums[-1], last["commits"], last["latched"], len(eq), len(nums)))
        v += "; released per scene %s" % ", ".join(
            "%d:%d" % (n, scenes[n]["released"]) for n in nums)
        refused = [n for n in nums if scenes[n]["status"] != 0]
        if refused:
            v += "; refused: " + ", ".join(
                "scene %d %s status %d latched +%d" % (
                    n, scenes[n]["name"], scenes[n]["status"], scenes[n]["delta"])
                for n in refused)
        facts["Commit / latch model"] = (v, "observed")
        facts["`latched_count` follows"] = (
            "commits in %d of %d console scenes (counter comparison; the GO bit register is not "
            "read by the console)" % (len(eq), len(nums)), "observed")
    if result and result["vsyncs"] is not None:
        facts["VSYNC reporting"] = (
            "the board test's vsync callback counted %d vsyncs over the run (RESULT line)"
            % result["vsyncs"], "observed")
    if result and scenes:
        facts["Board test"] = (
            "R5F board test run, console from the remoteproc trace: RESULT %s, %d scene lines, "
            "%d with ok" % (result["verdict"], len(scenes),
                            sum(1 for s in scenes.values() if s["verdict"] == "ok")), "observed")
    return facts


def parse_extra(lines):
    out = {}
    for n, raw in enumerate(lines, 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "=" not in line or "|" not in line:
            die("%s line %d: expected 'row key = value | tag'" % (EXTRA_NAME, n))
        key, rest = line.split("=", 1)
        value, tag = rest.rsplit("|", 1)
        key, value, tag = key.strip(), value.strip(), tag.strip()
        if not key or tag not in TAGS or "|" in value:
            die("%s line %d: bad key, tag or value" % (EXTRA_NAME, n))
        if (tag == "not recorded") != (value == ""):
            die("%s line %d: value and tag disagree" % (EXTRA_NAME, n))
        out[key] = (value, tag)
    return out


def resolve(key, labels):
    """True if the key names an AM62P row, False if absent; exit 2 if ambiguous."""
    m = re.match(r"^(.*)@(\d+)$", key)
    if m:
        return int(m.group(2)) in labels.get(m.group(1), [])
    tabs = labels.get(key, [])
    if len(tabs) > 1:
        die("row key %r is ambiguous (%d tables); write %s@N" % (key, len(tabs), key))
    return bool(tabs)


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("session", help="M3 session directory")
    ap.add_argument("--matrix", default=os.path.join(here, "..", "docs", "am62p-imx95-matrix.md"))
    ap.add_argument("-o", "--output", help="write the facts file here instead of stdout")
    a = ap.parse_args()
    if not os.path.isdir(a.session):
        die("not a directory: %s" % a.session)
    labels = matrix_labels(a.matrix)

    trace = first_existing(a.session, TRACE_NAMES)
    scenes, result = {}, None
    if trace:
        scenes, result = parse_console(read_lines(trace, os.path.basename(trace)) or [])
    else:
        warn("no trace file (%s); console rows left out" % TRACE_NAMES[0])
    verdicts = read_verdicts(a.session)
    if not verdicts:
        warn("no camera-check verdicts; photograph checks not used")
    bi = first_existing(a.session, BOARD_INFO_NAMES)
    if bi:
        read_lines(bi, os.path.basename(bi))  # scanned for warnings only
        warn("board info present, but no matrix row takes board, BSP, kernel or panel; not mapped")

    facts = build_facts(scenes, result, verdicts)
    extra = {}
    extra_path = os.path.join(a.session, EXTRA_NAME)
    if os.path.isfile(extra_path):
        extra = parse_extra(read_lines(extra_path, EXTRA_NAME) or [])

    out, left = [], []
    for label in CANDIDATES:
        if label not in facts:
            left.append(label)
        elif not resolve(label, labels):
            left.append(label)
            warn("row %r is not in the matrix" % label)
        else:
            out.append((label, facts[label]))
    for key, vt in extra.items():
        if key in facts:
            die("%s repeats a row the script fills: %r" % (EXTRA_NAME, key))
        if resolve(key, labels):
            out.append((key, vt))
        else:
            left.append(key)
            warn("row %r is not in the matrix" % key)
    for label in left:
        warn("row left out (the session does not support it): %s" % label)

    text = "# generated by am62p-matrix-facts.py from an M3 session directory\n"
    for key, (value, tag) in out:
        text += "%s = %s | %s\n" % (key, value, tag)
    for line in text.splitlines():
        if not line.startswith("#") and is_secret(line):
            die("internal: an output line would carry an address or host name; refusing")
    if a.output:
        with open(a.output, "w", encoding="utf-8") as f:
            f.write(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
