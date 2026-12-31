#!/usr/bin/env python3
"""Check the RT1170 core clock against host time from a console capture.

See rt1170-clock-check-README.md. Exit: 0 the ratio agrees within what the
interval can resolve, 1 it does not, 2 lines missing, inconsistent input or an
interval too short to tell.
"""
import argparse
import math
import re
import sys

PROG = "rt1170-clock-check"
# Zephyr's build-time SYS_CLOCK_HW_CYCLES_PER_SEC of the RT1176 cm7 (read from
# source); used where the app does not print it.
BUILD_SYS_CLOCK_HZ = 996000000
# Both uptimes are whole ms, rounded down.
UPTIME_QUANTUM = 0.001

UPTIME = re.compile(rb"\b(BENCH|ENGINE|PRODUCER|FRAME|LATCH|LCDIFV2)-INFO "
                    rb"at=(header|start|end) uptime_ms=([0-9]{1,15})(?=\s|$)")
NS_HZ = re.compile(rb"\bCLOCK ns_from=\S+ hz=([0-9]{1,12})(?=\s|$)")
SYS_HZ = re.compile(rb"\bsys_clock_hw_cycles_per_sec=([0-9]{1,12})(?=\s|$)")
# The latch probes print the core clock in other lines.
CORE_HZ = re.compile(rb"\b(?:LATCH-INFO|LCDIFV2-PROBE v1 board=\S+) "
                     rb"core_hz=([0-9]{1,12})(?=\s|$)")
TIME = re.compile(r"([0-9]{1,9}(?:\.[0-9]{1,9})?) ([0-9]{1,9})")


class Bad(Exception):
    pass


def read(path, what):
    try:
        with open(path, "rb") as f:
            return f.read()
    except OSError as e:
        raise Bad("cannot read the %s: %s" % (what, e.strerror))


def parse_times(data, lines):
    """The arrival time of each of the log's lines."""
    rows = data.decode("ascii", "replace").splitlines()
    if len(rows) != lines:
        raise Bad("the times file has %d entries, the log %d lines: not of the "
                  "same capture" % (len(rows), lines))
    times = []
    for number, row in enumerate(rows, 1):
        m = TIME.fullmatch(row)
        if not m or int(m.group(2)) != number:
            raise Bad("bad entry %d in the times file" % number)
        times.append(float(m.group(1)))
        if number > 1 and times[-1] < times[-2]:
            raise Bad("the times go backwards at entry %d" % number)
    return times


def one(found, name):
    values = set(found)
    if not values:
        raise Bad("no %s in the log" % name)
    if len(values) > 1:
        raise Bad("different values of %s in the log: more than one run?" % name)
    return values.pop()


def parse_log(data):
    """(app prefix, first and last uptime as (line, ms), ns clock, sys clock)."""
    lines = data.split(b"\n")[:-1]  # as the capture counts them
    marks, ns_hz, sys_hz, core_hz, boots = [], [], [], [], []
    for index, line in enumerate(lines):
        m = UPTIME.search(line)
        if m:
            marks.append((index, m.group(1).decode(), m.group(2), int(m.group(3))))
        for pattern, found in ((NS_HZ, ns_hz), (SYS_HZ, sys_hz), (CORE_HZ, core_hz)):
            m = pattern.search(line)
            if m:
                found.append(int(m.group(1)))
        if b"*** Booting Zephyr" in line:
            boots.append(index)
    if not marks:
        raise Bad("no uptime line in the log")
    if len({m[1] for m in marks}) != 1:
        raise Bad("uptime lines of different apps in the log")
    app = marks[0][1]
    first_name = "start" if app in ("LATCH", "LCDIFV2") else "header"
    ends = []
    for name in (first_name, "end"):
        found = [m for m in marks if m[2] == name.encode()]
        if len(found) != 1:
            raise Bad("%d '%s-INFO at=%s' lines in the log, need 1"
                      % (len(found), app, name))
        ends.append((found[0][0], found[0][3]))
    (i0, ms0), (i1, ms1) = ends
    if i1 <= i0 or ms1 <= ms0:
        raise Bad("the end line does not follow the %s line" % first_name)
    if any(i0 < b < i1 for b in boots):
        raise Bad("the board booted again between the two uptime lines")
    if app in ("LATCH", "LCDIFV2"):
        hz = one(core_hz, "the core clock line (core_hz=)")
    else:
        hz = one(ns_hz, "the 'CLOCK ns_from=' line")
    # LCDIFV2 does not print the system clock.
    if app == "LCDIFV2" and not sys_hz:
        system = (BUILD_SYS_CLOCK_HZ, "assumed, the app does not print it")
    else:
        system = (one(sys_hz, "sys_clock_hw_cycles_per_sec="), "from the log")
    if hz <= 0 or system[0] <= 0:
        raise Bad("a clock in the log is 0")
    return app, len(lines), ends, hz, system


def seconds(text):
    value = float(text)
    if not (math.isfinite(value) and value >= 0):
        raise argparse.ArgumentTypeError("not a duration")
    return value


def check(a):
    log = read(a.log, "log")
    app, count, ((i0, ms0), (i1, ms1)), hz, (sys_hz, sys_from) = parse_log(log)
    times = parse_times(read(a.times, "times file"), count)
    board = (ms1 - ms0) / 1000.0
    host = times[i1] - times[i0]
    print("app: %s, lines %d and %d" % (app, i0 + 1, i1 + 1))
    print("board interval: %.3f s (uptime_ms %d to %d)" % (board, ms0, ms1))
    print("host interval: %.6f s" % host)
    print("latency allowance: %g s (assumption, --latency)" % a.latency)
    if host <= a.latency:
        print("verdict: too short to tell (host interval within the latency allowance)")
        return 2
    ratio = board / host
    expected = hz / sys_hz
    # Largest relative error of the ratio from the two arrival delays and the
    # two rounded uptimes.
    limit = (a.latency + UPTIME_QUANTUM) / (host - a.latency)
    off = ratio / expected - 1.0
    print("ratio board/host: %.6f" % ratio)
    print("clock of the ns figures: %d Hz" % hz)
    print("system clock of the uptime: %d Hz (%s)" % (sys_hz, sys_from))
    print("expected ratio: %.6f" % expected)
    print("system timer clock seen by the host: %.0f Hz" % (sys_hz * ratio))
    print("difference from expected: %+.3f %%" % (100 * off))
    print("smallest clock error this interval resolves: %.3f %%" % (100 * limit))
    if abs(off) > limit:
        print("verdict: DISAGREES, the clock of the ns figures does not fit host time")
        return 1
    if limit > a.max_resolution / 100:
        print("verdict: too short to tell (need a resolution of %g %% or better)"
              % a.max_resolution)
        return 2
    print("verdict: agrees within the limit (the system timer's clock; see the README)")
    return 0


def main():
    p = argparse.ArgumentParser(prog=PROG + ".py", description=__doc__.split("\n")[0],
                                allow_abbrev=False)
    p.add_argument("log", help="console log of board-console-capture.py")
    p.add_argument("times", help="its --times file")
    p.add_argument("--latency", type=seconds, default=0.1, metavar="SECONDS",
                   help="assumed largest difference between the two lines' "
                        "serial and USB delays (default 0.1)")
    p.add_argument("--max-resolution", type=seconds, default=1.0, metavar="PERCENT",
                   help="agreement counts only if the interval resolves an error "
                        "of this size (default 1)")
    a = p.parse_args()
    try:
        return check(a)
    except Bad as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
