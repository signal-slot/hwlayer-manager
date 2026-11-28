#!/usr/bin/env python3
"""Filter imx-lcdifv3 / DRM kernel messages out of a console or dmesg log.

Usage: python3 -I x2-console-filter.py LOG [--since MARKER] [--until MARKER]
                                           [--case-markers]
See x2-console-filter-README.md. Host tool only: it reads a file.
"""
import argparse
import re
import sys

ANSI = re.compile(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\)|[@-Z\\-_])")
KERNEL = re.compile(
    r"imx-lcdifv3|lcdifv3|imx-drm|\bdrm\b|\[drm:|dwhdmi|hdmi", re.I)
ERROR = re.compile(r"error|fail|timeout|underrun|WARNING", re.I)
CASE = re.compile(r"CASE (\S+) (start|end)\b")


def clean(raw):
    """Strip ANSI escapes and carriage returns from one line."""
    return ANSI.sub("", raw).replace("\r", "").rstrip("\n")


def usage(msg):
    print("x2-console-filter: " + msg, file=sys.stderr)
    sys.exit(2)


def main():
    ap = argparse.ArgumentParser(prog="x2-console-filter.py")
    ap.add_argument("log")
    ap.add_argument("--since", help="literal line text; start after its first line")
    ap.add_argument("--until", help="literal line text; stop at the next line with it")
    ap.add_argument("--case-markers", action="store_true",
                    help="report per 'CASE <name> start' ... 'CASE <name> end'")
    try:
        a = ap.parse_args()
    except SystemExit as e:
        sys.exit(2 if e.code else 0)
    try:
        with open(a.log, encoding="utf-8", errors="replace") as f:
            lines = [clean(x) for x in f]
    except OSError as e:
        usage("cannot read %s: %s" % (a.log, e.strerror))

    start = 0
    if a.since is not None:
        for i, ln in enumerate(lines):
            if a.since in ln:
                start = i + 1
                break
        else:
            usage("--since marker not found: " + a.since)
    end = len(lines)
    if a.until is not None:
        for i in range(start, len(lines)):
            if a.until in lines[i]:
                end = i
                break
        else:
            usage("--until marker not found after start: " + a.until)

    groups = []  # [name, [lines]]
    cur = None
    if not a.case_markers:
        cur = ["", []]
        groups.append(cur)
    for ln in lines[start:end]:
        if a.case_markers:
            m = CASE.search(ln)
            if m:
                if m.group(2) == "start":
                    cur = [m.group(1), []]
                    groups.append(cur)
                else:
                    cur = None
                continue
        if cur is not None and KERNEL.search(ln):
            cur[1].append(ln)

    total_err = 0
    for name, msgs in groups:
        errs = sum(1 for m in msgs if ERROR.search(m))
        total_err += errs
        if a.case_markers:
            print("CASE %s" % name)
        for m in msgs:
            print(m)
        prefix = "case %s: " % name if a.case_markers else ""
        print("%smessages %d errors %d" % (prefix, len(msgs), errs))
    if a.case_markers:
        print("total errors %d" % total_err)
    sys.exit(1 if total_err else 0)


if __name__ == "__main__":
    main()
