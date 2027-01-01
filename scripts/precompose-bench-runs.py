#!/usr/bin/env python3
"""Median and spread over repeated drm-harness precompose-bench runs.

Usage: precompose-bench-runs.py [--pair-cases] LOG LOG [LOG ...]

See precompose-bench-runs-README.md. Exit 0: table printed; 1: the logs are
malformed or disagree (reason on stderr, nothing on stdout); 2: usage or read
error.
"""
import re
import statistics
import sys

DIM = r"[1-9][0-9]*x[1-9][0-9]*"
HEADER = re.compile(
    r"PRECOMPOSE-BENCH v1 date=(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z) "
    r"soc=(\S+) output=(" + DIM + r") format=(\S+) iterations=(\d+)"
    r"(?: gap_us=([1-9][0-9]*))?$")
CASE = re.compile(
    r"BENCH case=([A-Za-z0-9_.+-]+) dst=(" + DIM + r") src=(" + DIM + r") "
    r"covered=(\d+) path=(\S+) "
    r"ns_min=(\d+) ns_median=(\d+) ns_max=(\d+)$")
END = re.compile(r"BENCH-END cases=(\d+)$")
PATHS = ("blend", "blend+sync", "heap", "shadow-blend", "shadow-copy", "shadow",
         "shadow-heapsrc-blend", "shadow-heapsrc-copy", "shadow-heapsrc", "shadow-refresh",
         "shadow-frame-refresh", "shadow-frame-blend", "shadow-frame-copy", "shadow-frame",
         "shadow-frame-heapsrc-refresh", "shadow-frame-heapsrc-blend",
         "shadow-frame-heapsrc-copy", "shadow-frame-heapsrc",
         "shadow-frame-copysrc-refresh", "shadow-frame-copysrc-source",
         "shadow-frame-copysrc-blend", "shadow-frame-copysrc-copy", "shadow-frame-copysrc",
         "map-unmap", "map-touch", "map", "direct", "direct-heapsrc")


class Bad(Exception):
    pass


def gap_text(head):
    """The header's pacing, as named in messages."""
    return "no gap_us (back to back)" if head[5] is None else "gap_us=%s" % head[5]


def same_gap(name, head, first_name, first_head):
    """Refuse to mix paced and back-to-back logs, or two different gaps."""
    if head[5] != first_head[5]:
        raise Bad("%s: header has %s but %s has %s"
                  % (name, gap_text(head), first_name, gap_text(first_head)))


def parse(lines):
    """Return (header tuple, ordered list of (case, path, covered, median))."""
    header = None
    rows = []
    seen = set()
    end = None
    for no, line in enumerate(lines, 1):
        if not line:
            continue
        where = "line %d" % no
        if line.startswith("PRECOMPOSE-BENCH"):
            if header is not None:
                raise Bad("%s: second header" % where)
            if rows or end is not None:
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
                raise Bad("%s: BENCH line before the header" % where)
            if end is not None:
                raise Bad("%s: BENCH line after BENCH-END" % where)
            m = CASE.match(line)
            if not m:
                raise Bad("%s: malformed BENCH line" % where)
            name, dst, src, cov, path, lo, med, hi = m.groups()
            if path not in PATHS:
                raise Bad("%s: unknown path %s" % (where, path))
            cov, lo, med, hi = int(cov), int(lo), int(med), int(hi)
            if (name, path) in seen:
                raise Bad("%s: duplicate case %s path %s" % (where, name, path))
            seen.add((name, path))
            if cov == 0:
                raise Bad("%s: case %s has zero covered pixels" % (where, name))
            if not lo <= med <= hi:
                raise Bad("%s: case %s needs ns_min <= ns_median <= ns_max" % (where, name))
            if med == 0:
                raise Bad("%s: case %s has ns_median 0" % (where, name))
            rows.append((name, path, cov, med))
        else:
            raise Bad("%s: unrecognised line" % where)
    if header is None:
        raise Bad("missing PRECOMPOSE-BENCH header")
    if end is None:
        raise Bad("missing BENCH-END line")
    if end != len(rows):
        raise Bad("BENCH-END cases=%d but %d BENCH lines" % (end, len(rows)))
    if not rows:
        raise Bad("no BENCH lines")
    return header, rows


def ratio(med, case, num, den):
    a, b = med.get((case, num)), med.get((case, den))
    if a is None or b is None:
        return "n/a"
    return "%.2f" % (a / b)


def pair_key(case, path):
    """The case name without the '-<path>' the harness appends to it, if it has it."""
    suffix = "-" + path
    return case[:-len(suffix)] if case.endswith(suffix) else case


def summarise(logs, pair_cases=False):
    """logs: list of (name, header, rows). Returns output lines."""
    first_name, first_head, first_rows = logs[0]
    keys = [(r[0], r[1]) for r in first_rows]
    cover = {(r[0], r[1]): r[2] for r in first_rows}
    for name, head, rows in logs[1:]:
        for idx, label in ((1, "soc"), (2, "output"), (3, "format"), (4, "iterations")):
            if head[idx] != first_head[idx]:
                raise Bad("%s: header %s=%s differs from %s=%s in %s"
                          % (name, label, head[idx], label, first_head[idx], first_name))
        same_gap(name, head, first_name, first_head)
        mine = {(r[0], r[1]): r[2] for r in rows}
        if set(mine) != set(keys):
            diff = sorted(set(mine) ^ set(keys))[0]
            raise Bad("%s: case %s path %s appears in only one of %s and %s"
                      % (name, diff[0], diff[1], first_name, name))
        for k in keys:
            if mine[k] != cover[k]:
                raise Bad("%s: covered pixels of %s path %s differ from %s"
                          % (name, k[0], k[1], first_name))
    per = {k: [] for k in keys}
    for _, _, rows in logs:
        for c, p, _, med in rows:
            per[(c, p)].append(med)
    med = {k: statistics.median(v) for k, v in per.items()}
    # What each row's ratios are looked up under; paired medians share that key.
    group = {(c, p): pair_key(c, p) if pair_cases else c for c, p in keys}
    paired, owner = {}, {}
    for c, p in keys:
        g = (group[(c, p)], p)
        if g in paired:
            raise Bad("%s: duplicate pairing key %s path %s (cases %s and %s)"
                      % (first_name, g[0], p, owner[g], c))
        paired[g], owner[g] = med[(c, p)], c
    dates = sorted(h[0] for _, h, _ in logs)
    span = dates[0] if dates[0] == dates[-1] else "%s to %s" % (dates[0], dates[-1])
    n = len(logs)
    paced = ("" if first_head[5] is None else
             ", paced: gap_us=%s (idle sleep before each iteration)" % first_head[5])
    out = ["Table: precompose-bench over %d runs, observed %s%s" % (n, span, paced), "",
           "| case | path | covered px | runs | median ms | min-max ms | spread % "
           "| ns/covered px | shadow : blend+sync | heap : blend+sync |",
           "|---|---|---|---|---|---|---|---|---|---|"]
    cases = []
    for c, _ in keys:
        if c not in cases:
            cases.append(c)
    for c, p in keys:
        v = per[(c, p)]
        m = med[(c, p)]
        out.append("| %s | %s | %d | %d | %.3f | %.3f-%.3f | %.2f | %.2f | %s | %s |"
                   % (c, p, cover[(c, p)], n, m / 1e6, min(v) / 1e6, max(v) / 1e6,
                      (max(v) - min(v)) / m * 100, m / cover[(c, p)],
                      ratio(paired, group[(c, p)], "shadow", "blend+sync"),
                      ratio(paired, group[(c, p)], "heap", "blend+sync")))
    out.append("")
    out.append("Verdict: OK, %d runs, %d cases" % (n, len(cases)))
    return out


def main(argv):
    pair_cases = "--pair-cases" in argv
    argv = [a for a in argv if a != "--pair-cases"]
    if len(argv) < 2 or any(a.startswith("-") for a in argv):
        print("usage: precompose-bench-runs.py [--pair-cases] LOG LOG [LOG ...]  (2 or more logs)",
              file=sys.stderr)
        return 2
    texts = []
    for path in argv:
        try:
            with open(path, "rb") as f:
                texts.append((path, f.read().decode("utf-8", "replace")))
        except OSError as e:
            print("precompose-bench-runs: %s" % e, file=sys.stderr)
            return 2
    try:
        logs = []
        for path, text in texts:
            lines = [l.strip() for l in text.split("\n")]
            try:
                head, rows = parse(lines)
            except Bad as e:
                raise Bad("%s: %s" % (path, e))
            logs.append((path, head, rows))
        out = summarise(logs, pair_cases)
    except Bad as e:
        print("precompose-bench-runs: %s" % e, file=sys.stderr)
        return 1
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
