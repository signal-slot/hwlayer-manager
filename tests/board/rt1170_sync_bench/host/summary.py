#!/usr/bin/env python3
"""Turn a console log of tests/board/rt1170_sync_bench into Markdown tables.

Usage: python3 -I summary.py CONSOLE_LOG

Anything before a line's keyword (a log prefix, serial noise) is ignored, as
are CR line ends and other lines. The first table has the facts of each case,
the second its times; us and "% of blend" come from the medians. A time line
says the median a second time in ns, (cycles * 10^9 + core_hz / 2) // core_hz;
the two must agree.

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
    r"cycles_min=(\d+) cycles_median=(\d+) cycles_max=(\d+) ns_median=(\d+)$"
)
CHECK = re.compile(
    r"SYNC-BENCH check case=(\S+) rect=(ok|fail) ranges=(ok|fail) all=(ok|fail) "
    r"control=(differs|same|none) crc=([0-9a-f]{8})$"
)
DONE = re.compile(r"SYNC-DONE status=(ok|fail) cases=(\d+) errors=(\d+)$")
# The space after each number: a line cut inside a number is not read.
CLOCK = re.compile(
    r"SYNC-BENCH info clock m7_root_hz=(\d+) sys_clock_hw_cycles_per_sec=(\d+) "
)
KEYWORD = re.compile(r"SYNC-BENCH |SYNC-DONE ")


class Refused(Exception):
    pass


class Log:
    def __init__(self):
        self.header = None
        self.done = None
        self.clock = []  # (m7_root, sys_clock) Hz of the info clock lines
        self.cases = {}  # name -> groups of CASE after the name
        self.times = {}  # name -> {op: (min, median, max)}
        self.medians = []  # (cycles_median, ns_median, line) of the time lines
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
        log.medians.append((median, int(match.group(6)), line))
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
            clock = CLOCK.match(line)
            if clock:
                log.clock.append(clock.groups())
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
    # core_hz a second time: the clock that clock_from names.
    for clock in log.clock:
        if int(clock[log.header[2] == "sys_clock"]) != int(log.header[1]):
            raise Refused("core_hz of the header and the info clock line differ")
    hz = int(log.header[1])
    for median, ns, line in log.medians:
        if ns != (median * 10**9 + hz // 2) // hz:
            raise Refused("cycles_median and ns_median disagree at core_hz: " + line)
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


def visited(kind, w, h):
    """Per row of the overlay, the app's overlay_pixel: the alpha pixels and
    the spans [x0, x1) that ce_blend visits (runs of 16 pixels with any)."""
    for y in range(h):
        if kind == "full":
            yield w, [(0, w)]
        elif kind == "block25" and h // 4 <= y < h // 4 + h // 2:
            yield w // 2, [(w // 4 // 16 * 16, (w // 4 + w // 2 + 15) // 16 * 16)]
        elif kind == "text5" and y % 20 < 10:  # text_mark: 6 pixels in one run
            runs = [c for c in range(w // 16) if (y // 20 * 3 + c) % 10 == 0]
            yield 6 * len(runs), [(16 * c, 16 * c + 16) for c in runs]
        else:
            yield 0, []


def overlay_figures(kind, w, h, stride, x, y):
    """(covered, alpha_px, ranges, range_lines) of a case."""
    covered = alpha = 0
    ranges = []  # [start, end) bytes of the destination, adjacent ones merged
    for row, (alpha_row, spans) in enumerate(visited(kind, w, h)):
        alpha += alpha_row
        for x0, x1 in spans:
            covered += x1 - x0
            start, end = (4 * ((y + row) * stride + x + v) for v in (x0, x1))
            if ranges and ranges[-1][1] == start:
                ranges[-1][1] = end
            else:
                ranges.append([start, end])
    lines = sum((end + 31) // 32 - start // 32 for start, end in ranges)
    return covered, alpha, len(ranges), lines


def lost_a_digit(said, figure):
    """Is said the figure with one of its digits gone?"""
    whole = str(figure)
    return any(said == whole[:i] + whole[i + 1:] for i in range(len(whole)))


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
    if good and kind:
        good = kind.group(1) == "%dx%d" % (w, h)
        want = {"full": w * h, "block25": w * h // 4, "empty": 0}.get(kind.group(2))
        if want is not None:
            good = good and covered == alpha == want
        if good and kind.group(2) in ("full", "block25", "text5", "empty"):
            # covered, alpha_px, ranges and range_lines against the pattern.
            # Only a lost digit is refused: how the app counts may change.
            figures = overlay_figures(
                kind.group(2), w, h, sw, (sw - w) // 2, (sh - h) // 2)
            said = facts[7], facts[8], facts[9], facts[11]
            good = not any(map(lost_a_digit, said, figures))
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
