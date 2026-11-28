#!/usr/bin/env python3
"""Final verdict from a captured M7 log.

Usage: python3 scripts/imx95-m7-verdict.py --prefix M7P LOGFILE
       (prefix: M7P, M7E or SCMI; LOGFILE '-' reads stdin)

Only lines starting with '<PREFIX>:' (after leading whitespace and an
optional '[hh:mm:ss.mmm,uuu] ' timestamp) count. FAIL beats BLOCKED beats
PASS; NONE if no line says any of them. Prints one line
'<PREFIX>-VERDICT: <verdict> (<n> lines)'.
Exit: 0 PASS, 1 FAIL, 3 BLOCKED, 4 NONE, 2 usage error or unreadable file.
"""
import argparse
import re
import sys

TS = re.compile(r"\[[^\]]*\]\s*")
CODES = {"PASS": 0, "FAIL": 1, "BLOCKED": 3, "NONE": 4}


class Parser(argparse.ArgumentParser):
    def error(self, message):
        sys.stderr.write("imx95-m7-verdict: %s\n" % message)
        sys.exit(2)


def main():
    p = Parser(prog="imx95-m7-verdict.py")
    p.add_argument("--prefix", required=True, choices=["M7P", "M7E", "SCMI"])
    p.add_argument("logfile")
    a = p.parse_args()
    try:
        if a.logfile == "-":
            text = sys.stdin.read()
        else:
            with open(a.logfile, encoding="utf-8", errors="replace") as f:
                text = f.read()
    except OSError as e:
        sys.stderr.write("imx95-m7-verdict: cannot read log: %s\n" % e.strerror)
        return 2
    tag = a.prefix + ":"
    lines = []
    for raw in text.splitlines():
        s = raw.lstrip()
        m = TS.match(s)
        if m:
            s = s[m.end():]
        if s.startswith(tag):
            lines.append(s)

    def has(w):
        return any(re.search(r"\b%s\b" % w, l) for l in lines)

    verdict = next((w for w in ("FAIL", "BLOCKED", "PASS") if has(w)), "NONE")
    print("%s-VERDICT: %s (%d lines)" % (a.prefix, verdict, len(lines)))
    return CODES[verdict]


if __name__ == "__main__":
    sys.exit(main())
