#!/usr/bin/env python3
"""Turn a console log of tests/board/rt1170_sync_bench into Markdown tables.

Usage: python3 -I summary.py CONSOLE_LOG

Anything before a line's keyword (a log prefix, serial noise) is ignored, as
are CR line ends and other lines. The first table has the facts of each case,
the second its times; us and "% of blend" come from the medians.

Exit: 0 tables written; 1 the log is incomplete, failed or inconsistent
(nothing on stdout); 2 usage or read error.
"""

import re
import sys

OPS = ("blend", "rect", "ranges-list", "ranges-flush", "ranges-total", "all")

HEADER = re.compile(
    r"SYNC-BENCH v1 board=(\S+) core_hz=(\d+) clock_from=(m7_root|sys_clock) "
    r"dcache=(on|off) icache=(on|off) dcache_bytes=(\d+) iterations=(\d+)$"
)
CASE = re.compile(
    r"SYNC-BENCH case=(\S+) dst=(\S+) src=(\S+) map=(\S+) surface=(\d+x\d+) "
    r"rect=(\d+)x(\d+) at=(\d+,\d+) covered=(\d+) alpha_px=(\d+) ranges=(\d+) "
    r"rect_lines=(\d+) range_lines=(\d+)$"
)
TIME = re.compile(
    r"SYNC-BENCH time case=(\S+) op=(\S+) "
    r"cycles_min=(\d+) cycles_median=(\d+) cycles_max=(\d+)$"
)
CHECK = re.compile(
    r"SYNC-BENCH check case=(\S+) rect=(ok|fail) ranges=(ok|fail) all=(ok|fail) "
    r"control=(differs|same|none) crc=([0-9a-f]{8})$"
)
DONE = re.compile(r"SYNC-DONE status=(ok|fail) cases=(\d+) errors=(\d+)$")
KEYWORD = re.compile(r"SYNC-BENCH |SYNC-DONE ")


class Refused(Exception):
    pass


class Log:
    def __init__(self):
        self.header = None
        self.done = None
        self.cases = {}  # name -> groups of CASE after the name
        self.times = {}  # name -> {op: (min, median, max)}
        self.checks = {}  # name -> groups of CHECK after the name
        self.errors = []
        self.bad = []


def take(log, line):
    """Stores one line; False if it is malformed or out of place."""
    match = HEADER.match(line)
    if match:
        if log.header:
            raise Refused("more than one SYNC-BENCH v1 header (a reset, or two runs)")
        log.header = match.groups()
        return True
    if not log.header or log.done:
        return False
    match = DONE.match(line)
    if match:
        log.done = match.groups()
        return True
    match = CASE.match(line)
    if match:
        name = match.group(1)
        if name in log.cases:
            raise Refused("case twice: " + name)
        log.cases[name] = match.groups()[1:]
        log.times[name] = {}
        return True
    match = TIME.match(line)
    if match:
        name, op = match.group(1, 2)
        if name not in log.cases or op not in OPS:
            return False
        if op in log.times[name]:
            raise Refused("time twice: %s %s" % (name, op))
        low, median, high = (int(v) for v in match.group(3, 4, 5))
        if not 0 < low <= median <= high:
            raise Refused("impossible figures: " + line)
        log.times[name][op] = (low, median, high)
        return True
    match = CHECK.match(line)
    if match:
        name = match.group(1)
        if name not in log.cases:
            return False
        if name in log.checks:
            raise Refused("check twice: " + name)
        log.checks[name] = match.groups()[1:]
        return True
    return False


def parse(text):
    log = Log()
    for raw in text.split("\n"):
        start = KEYWORD.search(raw)
        if not start:
            continue
        line = raw[start.start():].rstrip()
        if line.startswith("SYNC-BENCH info "):
            continue
        if line.startswith("SYNC-BENCH error "):
            log.errors.append(line)
        elif not take(log, line):
            log.bad.append(line)

    if log.errors or (log.done and (log.done[0] != "ok" or int(log.done[2]) != 0)):
        raise Refused("\n".join(["the app reported a failure:"] + log.errors))
    if log.bad:
        raise Refused("malformed or out of place line: " + log.bad[0])
    if not log.header:
        raise Refused("no SYNC-BENCH v1 header")
    if not log.done:
        raise Refused("no SYNC-DONE line: the run did not finish or the capture was cut")
    if int(log.header[1]) == 0:
        raise Refused("core_hz is 0")
    if not log.cases or len(log.cases) != int(log.done[1]):
        raise Refused("SYNC-DONE says %s cases, the log has %d" % (log.done[1], len(log.cases)))
    for name, facts in log.cases.items():
        check_geometry(name, facts)
        for op in OPS:
            if op not in log.times[name]:
                raise Refused("no time line: %s %s" % (name, op))
        if name not in log.checks:
            raise Refused("no check line: " + name)
        control = "none" if int(facts[7]) == 0 else "differs"
        if log.checks[name][:4] != ("ok", "ok", "ok", control):
            raise Refused("the check of a case is not ok: " + name)
    return log


def check_geometry(name, facts):
    """Refuses case facts that contradict each other or the case name, which is
    how a digit lost on the console shows."""
    kind = re.match(r"(\d+x\d+)-([a-z0-9]+)", name)
    surface, w, h, at = facts[3], int(facts[4]), int(facts[5]), facts[6]
    covered, alpha, rect_lines = int(facts[7]), int(facts[8]), int(facts[10])
    sw, sh = (int(v) for v in surface.split("x"))
    # places[] of the app centres the rectangle; a D-cache line is 32 bytes.
    good = (w <= sw and h <= sh and at == "%d,%d" % ((sw - w) // 2, (sh - h) // 2)
            and rect_lines == h * ((w * 4 + 31) // 32))
    if kind:
        good = good and kind.group(1) == "%dx%d" % (w, h)
        want = {"full": w * h, "block25": w * h // 4, "empty": 0}.get(kind.group(2))
        if want is not None:
            good = good and covered == alpha == want
    if not good:
        raise Refused("the figures of a case contradict each other: " + name)


def tables(log):
    board, hz, clock_from, dcache, icache, dcache_bytes, iterations = log.header
    out = [
        "Board `%s`, core %s Hz (%s), D-cache %s (%s bytes), I-cache %s, %s iterations."
        % (board, hz, clock_from, dcache, dcache_bytes, icache, iterations),
        "",
        "| Case | dst / src / map | Rectangle | Visited px | Visited % | Alpha px "
        "| Rect lines | Ranges | Range lines | Check |",
        "|---|---|---|---:|---:|---:|---:|---:|---:|---|",
    ]
    for name, facts in log.cases.items():
        dst, src, map_, surface, w, h, at, covered, alpha, ranges, rect_l, range_l = facts
        out.append(
            "| %s | %s / %s / %s | %sx%s at %s of %s | %s | %.1f | %s | %s | %s | %s | ok |"
            % (name, dst, src, map_, w, h, at, surface, covered,
               100 * int(covered) / (int(w) * int(h)), alpha, rect_l, ranges, range_l)
        )
    out += [
        "",
        "us and % of blend from the medians.",
        "",
        "| Case | Op | Cycles min | Cycles median | Cycles max | us | % of blend |",
        "|---|---|---:|---:|---:|---:|---:|",
    ]
    for name, times in log.times.items():
        for op in OPS:
            low, median, high = times[op]
            out.append(
                "| %s | %s | %d | %d | %d | %.1f | %.1f |"
                % (name, op, low, median, high, median * 1e6 / int(hz),
                   100 * median / times["blend"][1])
            )
    return "\n".join(out) + "\n"


def main(argv):
    if len(argv) != 2:
        print("usage: summary.py CONSOLE_LOG", file=sys.stderr)
        return 2
    try:
        with open(argv[1], encoding="utf-8", errors="replace", newline="") as log:
            text = log.read()
    except OSError as err:
        print("summary.py: cannot read %s: %s" % (argv[1], err.strerror), file=sys.stderr)
        return 2
    try:
        result = tables(parse(text))
    except Refused as why:
        print("summary.py: %s" % why, file=sys.stderr)
        return 1
    sys.stdout.write(result)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
