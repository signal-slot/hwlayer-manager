#!/usr/bin/env python3
"""Summarise a drm-harness precompose-bench run as a Markdown table.

Usage: precompose-bench-summary.py BENCHLOG

See precompose-bench-summary-README.md for the v1 line format. Exit 0: the
input is well formed and the table was printed; 1: the input is malformed
(the reason goes to stderr, nothing to stdout); 2: usage or read error.
"""
import re
import sys

DIM = r"[1-9][0-9]*x[1-9][0-9]*"
HEADER = re.compile(
    r"PRECOMPOSE-BENCH v1 date=(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z) "
    r"soc=(\S+) output=(" + DIM + r") format=(\S+) iterations=(\d+)"
    r"(?: gap_us=([1-9][0-9]*))?$")
CASE = re.compile(
    r"BENCH case=([A-Za-z0-9_.+-]+) dst=(" + DIM + r") src=(" + DIM + r") "
    r"covered=(\d+) path=(blend\+sync|blend|heap|shadow-blend|shadow-copy|shadow|"
    r"shadow-heapsrc-blend|shadow-heapsrc-copy|shadow-heapsrc|shadow-refresh|"
    r"shadow-frame-refresh|shadow-frame-blend|shadow-frame-copy|shadow-frame|"
    r"shadow-frame-heapsrc-refresh|shadow-frame-heapsrc-blend|"
    r"shadow-frame-heapsrc-copy|shadow-frame-heapsrc|"
    r"shadow-frame-copysrc-refresh|shadow-frame-copysrc-source|"
    r"shadow-frame-copysrc-blend|shadow-frame-copysrc-copy|shadow-frame-copysrc|"
    r"map-unmap|map-touch|map|direct|direct-heapsrc) "
    r"ns_min=(\d+) ns_median=(\d+) ns_max=(\d+)$")
END = re.compile(r"BENCH-END cases=(\d+)$")


class Bad(Exception):
    pass


def parse(lines):
    header = None
    cases = []
    names = set()
    end = None
    for no, line in enumerate(lines, 1):
        if not line:
            continue
        where = "line %d" % no
        if line.startswith("PRECOMPOSE-BENCH"):
            if header is not None:
                raise Bad("%s: second header" % where)
            if cases or end is not None:
                raise Bad("%s: header after data" % where)
            m = HEADER.match(line)
            if not m:
                raise Bad("%s: malformed header" % where)
            header = m.groups()
            if int(header[4]) < 1:
                raise Bad("%s: iterations must be at least 1" % where)
        elif line.startswith("BENCH-END"):
            if end is not None:
                raise Bad("%s: second BENCH-END" % where)
            m = END.match(line)
            if not m:
                raise Bad("%s: malformed BENCH-END" % where)
            end = int(m.group(1))
        elif line.startswith("BENCH"):
            if header is None:
                raise Bad("%s: missing PRECOMPOSE-BENCH header (BENCH line before it)" % where)
            if end is not None:
                raise Bad("%s: BENCH line after BENCH-END" % where)
            m = CASE.match(line)
            if not m:
                raise Bad("%s: malformed BENCH line (non-numeric or missing field?)" % where)
            name, dst, src, cov, path, lo, med, hi = m.groups()
            cov, lo, med, hi = int(cov), int(lo), int(med), int(hi)
            if name in names:
                raise Bad("%s: duplicate case %s" % (where, name))
            names.add(name)
            if cov == 0:
                raise Bad("%s: case %s has zero covered pixels" % (where, name))
            if not lo <= med <= hi:
                raise Bad("%s: case %s needs ns_min <= ns_median <= ns_max" % (where, name))
            if med == 0:
                raise Bad("%s: case %s has ns_median 0" % (where, name))
            cases.append((name, dst, src, cov, path, lo, med, hi))
        else:
            raise Bad("%s: unrecognised line" % where)
    if header is None:
        raise Bad("missing PRECOMPOSE-BENCH header")
    if end is None:
        raise Bad("missing BENCH-END line")
    if end != len(cases):
        raise Bad("BENCH-END cases=%d but %d BENCH lines" % (end, len(cases)))
    if not cases:
        raise Bad("no BENCH lines")
    return header, cases


def main(argv):
    if len(argv) != 1 or argv[0].startswith("-"):
        print("usage: precompose-bench-summary.py BENCHLOG", file=sys.stderr)
        return 2
    try:
        with open(argv[0], "rb") as f:
            text = f.read().decode("utf-8", "replace")
    except OSError as e:
        print("precompose-bench-summary: %s" % e, file=sys.stderr)
        return 2
    lines = [l.rstrip("\r").strip() for l in text.split("\n")]
    try:
        (date, soc, output, fmt, iters, gap), cases = parse(lines)
    except Bad as e:
        print("precompose-bench-summary: %s: %s" % (argv[0], e), file=sys.stderr)
        return 1
    out = []
    out.append("Table: precompose-bench v1, observed %s, soc %s, output %s, "
               "format %s, %s iterations per case%s."
               % (date, soc, output, fmt, iters,
                  "" if gap is None else
                  ", paced: gap_us=%s (idle sleep before each iteration)" % gap))
    out.append("")
    out.append("| case | dst | src | covered px | path | ns/frame median | "
               "ns/frame min-max | ns/covered px |")
    out.append("|---|---|---|---|---|---|---|---|")
    for name, dst, src, cov, path, lo, med, hi in cases:
        out.append("| %s | %s | %s | %d | %s | %d | %d-%d | %.2f |"
                   % (name, dst, src, cov, path, med, lo, hi, med / cov))
    out.append("")
    out.append("Verdict: OK, %d cases parsed from a well-formed v1 log; "
               "timings only, not a display result." % len(cases))
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
