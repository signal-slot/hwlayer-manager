#!/bin/sh
# check-am62p-dss-regdump-decodes.sh - are the committed decode-* files still
# what scripts/am62p-dss-regs.py prints for the regdump-* files next to them?
#
# Usage: scripts/check-am62p-dss-regdump-decodes.sh <dir>
#        <dir> holds regdump-<name>.txt and, for most of them,
#        decode-<name>.txt and decode-<name>.json: the raw
#        directory of a dated DSS regdump session.
# Self-test: sh scripts/check-am62p-dss-regdump-decodes.test.sh
#
# One line per regdump file:
#   DECODE OK <name>       every decode file of that name matches the parser
#   DECODE STALE <name>    at least one differs (short diff follows)
#   DECODE SKIP <name>     the dump is a 'REGDUMP SKIP' file, no decode expected
#   DECODE NO-DECODE <name> the dump has no decode file at all
#   DECODE ORPHAN <name>   a decode file with no regdump file of that name
# The last three are not failures. Ends with 'DECODES OK' (exit 0) or
# 'DECODES STALE <n>' (exit 1). Exit 2 on a usage error, a missing directory
# with no regdump files, or a missing parser or python3.
#
# Re-runs the parser as `python3 -I <scripts/am62p-dss-regs.py>` with the flags
# the dated pages used: --irq for decode-<name>.txt, --json for
# decode-<name>.json. Text is compared after stripping trailing whitespace,
# trailing empty lines, a leading '$ <command>' echo line and a trailing
# 'exit=<n>' line, which the capture session records around the output. JSON is
# compared semantically (parsed, key order and indentation ignored).
# Host only: it reads text and runs the parser. It never opens a device, never
# writes a file and prints no address, host name or credential.
# See check-am62p-dss-regdump-decodes-README.md.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
parser="$here/am62p-dss-regs.py"

if [ $# -ne 1 ]; then
    echo "usage: $0 <dir-with-regdump-*.txt-and-decode-*>" >&2
    exit 2
fi
dir=$1
if [ ! -d "$dir" ]; then
    echo "DECODES ERROR no such directory: $dir" >&2
    exit 2
fi
if [ ! -f "$parser" ]; then
    echo "DECODES ERROR parser not found: $parser" >&2
    exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "DECODES ERROR python3 not found" >&2
    exit 2
fi

python3 -I - "$parser" "$dir" <<'PY'
"""Compare committed decode files with the parser's current output."""
import difflib
import glob
import json
import os
import subprocess
import sys

parser, d = sys.argv[1], sys.argv[2]
DIFF_LINES = 12

# name -> {"regdump": path or None, "txt": path or None, "json": path or None}
pairs = {}


def entry(name):
    return pairs.setdefault(name, {})


for path in sorted(glob.glob(os.path.join(d, "regdump-*.txt"))):
    entry(os.path.basename(path)[len("regdump-"):-len(".txt")])["regdump"] = path
for kind in ("txt", "json"):
    for path in sorted(glob.glob(os.path.join(d, "decode-*.%s" % kind))):
        entry(os.path.basename(path)[len("decode-"):-len(".%s" % kind)])[kind] = path


def run_parser(*args):
    """Run the parser; return (exit code, stdout, stderr)."""
    proc = subprocess.run(
        [sys.executable, "-I", parser] + list(args),
        stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return (proc.returncode,
            proc.stdout.decode("utf-8", "replace"),
            proc.stderr.decode("utf-8", "replace"))


def text_lines(text):
    """Trailing whitespace and trailing empty lines gone, both sides."""
    lines = [line.rstrip() for line in text.splitlines()]
    while lines and not lines[-1]:
        lines.pop()
    return lines


def committed_text_lines(raw):
    """decode-*.txt without the '$ <command>' echo and the trailing 'exit=<n>'."""
    lines = raw.splitlines()
    while lines and not lines[0].strip():
        lines.pop(0)
    if lines and lines[0].lstrip().startswith("$ "):
        lines.pop(0)
    while lines and lines[-1].strip().startswith("exit=") and \
            lines[-1].strip()[5:].strip().isdigit():
        lines.pop()
    return text_lines("\n".join(lines))


def diff_lines(want, got, limit=DIFF_LINES):
    """A short unified diff; empty when equal."""
    out = [l for l in difflib.unified_diff(want, got, "current parser",
                                           "committed file", lineterm="")
           if not l.startswith(("---", "+++"))]
    if not out:
        return []
    head = out[:limit]
    if len(out) > limit:
        head.append("    ... (%d more diff lines)" % (len(out) - limit))
    return ["    " + l for l in head]


def label(path, lines):
    """Name the decode file the detail lines belong to."""
    if not lines:
        return []
    return ["    %s:" % os.path.basename(path)] + lines


def check_text(path, dump):
    """(status, detail) for one decode-<name>.txt."""
    with open(path, encoding="utf-8", errors="replace") as f:
        want = committed_text_lines(f.read())
    code, out, err = run_parser("--irq", dump)
    if code != 0:
        return "stale", label(path, ["    parser exit %d: %s" % (code, err.strip())])
    return ("ok", []) if want == text_lines(out) else \
        ("stale", label(path, diff_lines(want, text_lines(out))))


def check_json(path, dump):
    """(status, detail) for one decode-<name>.json."""
    with open(path, encoding="utf-8", errors="replace") as f:
        raw = f.read()
    code, out, err = run_parser("--json", dump)
    if code != 0:
        return "stale", label(path, ["    parser exit %d: %s" % (code, err.strip())])
    try:
        want = json.loads(raw)
    except ValueError as e:
        return "stale", label(path, ["    committed JSON does not parse: %s" % e])
    try:
        got = json.loads(out)
    except ValueError as e:
        return "stale", label(path, ["    parser output is not JSON: %s" % e])
    if want == got:
        return "ok", []
    return "stale", label(path, diff_lines(
        text_lines(json.dumps(want, indent=2, sort_keys=True)),
        text_lines(json.dumps(got, indent=2, sort_keys=True))))


def is_skip_file(path):
    """True when a regdump file carries no register lines (a REGDUMP SKIP run)."""
    with open(path, encoding="utf-8", errors="replace") as f:
        lines = f.read().splitlines()
    body = [l.strip() for l in lines if l.strip() and not l.lstrip().startswith("#")]
    if not body:
        return True
    return body[0].upper().startswith("REGDUMP SKIP")


stale = 0
checked = 0
for name in sorted(pairs):
    p = pairs[name]
    if "regdump" not in p:
        have = [k for k in ("txt", "json") if k in p]
        print("DECODE ORPHAN %s (%s)" % (name, "+".join(have)))
        continue
    checked += 1
    if "txt" not in p and "json" not in p:
        if is_skip_file(p["regdump"]):
            print("DECODE SKIP %s (REGDUMP SKIP file, no decode expected)" % name)
        else:
            print("DECODE NO-DECODE %s" % name)
        continue
    states, detail = [], []
    for kind in ("txt", "json"):
        if kind not in p:
            continue
        state, lines = (check_text(p[kind], p["regdump"]) if kind == "txt"
                        else check_json(p[kind], p["regdump"]))
        states.append(state)
        detail.extend(lines)
    if "stale" in states:
        stale += 1
        print("DECODE STALE %s" % name)
        for line in detail:
            print(line)
    else:
        print("DECODE OK %s" % name)

if checked == 0:
    print("DECODES ERROR no regdump-*.txt files in %s" % d)
    sys.exit(2)
if stale:
    print("DECODES STALE %d" % stale)
    sys.exit(1)
print("DECODES OK")
PY