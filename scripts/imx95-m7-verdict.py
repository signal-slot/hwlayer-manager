#!/usr/bin/env python3
"""Final verdict from a captured i.MX95 M7 log (host only, no board contact).

usage: python3 scripts/imx95-m7-verdict.py --prefix M7P|M7E|SCMI LOGFILE
       (LOGFILE may be '-' for stdin)

Only lines whose text, after leading whitespace and an optional bracketed
timestamp such as '[00:00:01.000,000] ', starts with '<PREFIX>:' count; all
other lines are ignored. Verdict: FAIL if any counted line contains the word
FAIL, else BLOCKED if any contains BLOCKED, else PASS if any contains PASS,
else NONE. Prints one line, '<PREFIX>-VERDICT: <verdict> (<n> lines)', where
<n> is the number of counted lines.
exit: 0 PASS, 1 FAIL, 3 BLOCKED, 4 NONE, 2 usage error or unreadable file.
"""
import re
import sys

PREFIXES = ("M7P", "M7E", "SCMI")
STAMP = re.compile(r"\[[^\]]*\]\s*")
ORDER = ("FAIL", "BLOCKED", "PASS")
EXIT = {"PASS": 0, "FAIL": 1, "BLOCKED": 3, "NONE": 4}


def usage(msg):
    sys.stderr.write("imx95-m7-verdict: %s\n" % msg)
    sys.stderr.write(
        "usage: python3 imx95-m7-verdict.py --prefix M7P|M7E|SCMI LOGFILE\n")
    sys.exit(2)


def parse(argv):
    prefix = path = None
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--prefix" and i + 1 < len(argv):
            prefix = argv[i + 1]
            i += 2
        elif (a.startswith("-") and a != "-") or path is not None:
            usage("unexpected argument: %s" % a)
        else:
            path = a
            i += 1
    if prefix not in PREFIXES:
        usage("--prefix must be one of %s" % ", ".join(PREFIXES))
    if path is None:
        usage("missing LOGFILE")
    return prefix, path


def read_lines(path):
    try:
        if path == "-":
            return sys.stdin.read().splitlines()
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read().splitlines()
    except OSError as e:
        sys.stderr.write("imx95-m7-verdict: cannot read %s: %s\n"
                         % (path, e.strerror or e))
        sys.exit(2)


def main(argv):
    prefix, path = parse(argv)
    tag = prefix + ":"
    counted = []
    for ln in read_lines(path):
        text = ln.lstrip()
        m = STAMP.match(text)
        if m:
            text = text[m.end():]
        if text.startswith(tag):
            counted.append(text)
    verdict = "NONE"
    for word in ORDER:
        rx = re.compile(r"\b%s\b" % word)
        if any(rx.search(t) for t in counted):
            verdict = word
            break
    print("%s-VERDICT: %s (%d lines)" % (prefix, verdict, len(counted)))
    return EXIT[verdict]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
