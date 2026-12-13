#!/usr/bin/env python3
"""Summarise an AM62P A53-producer ring run as a Markdown table.

Usage: am62p-a53-ring-summary.py RUNLOG PRODLOG

See am62p-a53-ring-summary-README.md for the line formats. Exit 0: SHARED,
all four LAT groups, PIXELS (all ok), RESULT and the PROD summary are present;
1: something is missing or a pixel verdict is not ok; 2: usage or input error.
"""
import re
import sys

DIRS = ("a2r", "r2a")
MODES = ("busy", "vsync")
BEGIN = re.compile(r"BEGIN hwlayer-manager board test\b")
# First line of the ring phase of one boot (rings_main.c prints the banner,
# then "RING cal:"); the ring phase runs before the scenes' BEGIN line.
RING_START = re.compile(r"(m3-03 link probe, ring variant\b|RING cal:)")
SHARED = re.compile(r"SHARED off=(0x[0-9a-fA-F]+) size=(\d+) attr=(\S+)$")
LAT = re.compile(r"LAT dir=(a2r|r2a) mode=(busy|vsync) basis=(rt|ow) "
                 r"i=(\d+) cyc=(\d+) us=(\d+(?:\.\d+)?)$")
PIXELS = re.compile(r"PIXELS app=(\d+) a53=(0x[0-9a-f]{8}) "
                    r"r5f=(0x[0-9a-f]{8}) (ok|FAIL)$")
RESULT = re.compile(r"RESULT (PASS|FAIL)\b.*$")
PROD = re.compile(r"PROD (\d+) ([A-Za-z0-9_-]+) (\d+) (\d+)(?: sum=(0x[0-9a-f]{8}))?$")
PROD_SUM = re.compile(r"PROD summary sent=(\d+) recv=(\d+) beat=(\d+) status=(ok|FAIL)$")


def read_lines(path):
    with open(path, "rb") as f:
        data = f.read().replace(b"\0", b"")
    out = []
    for raw in data.split(b"\n"):
        text = raw.decode("utf-8", "replace").rstrip("\r").strip()
        if text.startswith("trace:"):
            text = text[6:].strip()
        if text:
            out.append(text)
    return out


def median(v):
    s = sorted(v)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def fmt(x):
    return str(int(x)) if x == int(x) else "%.2f" % x


def main(argv):
    if len(argv) != 2 or argv[0].startswith("-") or argv[1].startswith("-"):
        print("usage: am62p-a53-ring-summary.py RUNLOG PRODLOG", file=sys.stderr)
        return 2
    try:
        run = read_lines(argv[0])
        prod = read_lines(argv[1])
    except OSError as e:
        print("am62p-a53-ring-summary: %s" % e, file=sys.stderr)
        return 2
    begins = [i for i, t in enumerate(run) if BEGIN.search(t)]
    starts = [i for i, t in enumerate(run) if RING_START.search(t)]
    scene = run[begins[-1]:] if begins else run
    # Ring phase: everything from the last ring banner (or "RING cal:" line),
    # i.e. the last boot's ring phase, to the end; without one, the old rule.
    ring = run[starts[-1]:] if starts else scene
    problems = []
    shared = None
    lat = {}
    pixels = []
    result = None
    for t in ring:
        m = SHARED.match(t)
        if m and shared is None:
            shared = m.groups()
        m = LAT.match(t)
        if m:
            d, mode, basis, _i, cyc, us = m.groups()
            lat.setdefault((d, mode, basis), []).append((int(cyc), float(us)))
        m = PIXELS.match(t)
        if m:
            pixels.append(m.groups())
    for t in scene:
        m = RESULT.match(t)
        if m:
            result = t
    sent = recv = 0
    psum = None
    prod_sums = {}
    for t in prod:
        m = PROD_SUM.match(t)
        if m:
            psum = m.groups()
            continue
        m = PROD.match(t)
        if m:
            if m.group(5):
                prod_sums[m.group(3)] = m.group(5)
            if m.group(2) in ("evt", "event"):
                recv += 1
            else:
                sent += 1

    print("# A53 producer ring run summary")
    print()
    print("This is a probe result: the probe touches no display register, so "
          "it is not a display result and not an M3 pass.")
    print()
    print("## SHARED")
    print()
    if shared:
        print("offset in the carve-out %s, size %s bytes, MPU attribute `%s`"
              % shared)
    else:
        print("SHARED line: **missing**")
        problems.append("no SHARED line")
    print()
    print("## Latency")
    print()
    print("| direction | mode | basis | count | min cyc | median cyc | max cyc "
          "| min us | median us | max us |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for d in DIRS:
        for mode in MODES:
            keys = [k for k in lat if k[0] == d and k[1] == mode]
            if not keys:
                print("| %s | %s | - | 0 | not measured | | | | | |" % (d, mode))
                problems.append("no LAT samples for %s %s" % (d, mode))
                continue
            for k in sorted(keys):
                c = [x[0] for x in lat[k]]
                u = [x[1] for x in lat[k]]
                print("| %s | %s | %s | %d | %d | %s | %d | %s | %s | %s |" % (
                    d, mode, k[2], len(c), min(c), fmt(median(c)), max(c),
                    fmt(min(u)), fmt(median(u)), fmt(max(u))))
    print()
    half = ", ".join("%s %s %s us" % (k[0], k[1], fmt(median([x[1] for x in v]) / 2))
                     for k, v in sorted(lat.items()) if k[2] == "rt") or "n/a"
    print("a2r: A53 ring write as the R5F reads it. r2a: R5F event as the A53 "
          "sees it. Cycles are R5F PMU cycles; us come from the same counter. "
          "The A53 and R5F clocks are unrelated, so no figure is a one-way "
          "time measured across both: basis `rt` is a round trip measured on "
          "the R5F clock and its one-way figure is inferred as half of it "
          "(median: %s); basis `ow` is a one-way time as the R5F computed it, "
          "also inferred." % half)
    print()
    print("## Pixels")
    print()
    print("| app | A53 checksum | R5F checksum | verdict |")
    print("|---|---|---|---|")
    for app, a, r, v in pixels:
        print("| %s | %s | %s | %s |" % (app, a, r, v))
        if v != "ok":
            problems.append("PIXELS app %s FAIL" % app)
        if app in prod_sums and prod_sums[app] != a:
            problems.append("PIXELS app %s: producer log sum %s differs from %s"
                            % (app, prod_sums[app], a))
    if not pixels:
        print("| - | - | - | **missing** |")
        problems.append("no PIXELS line")
    print()
    print("## Console and producer")
    print()
    print("- R5F result line: %s" % (("`%s`" % result) if result else "**missing**"))
    if not result:
        problems.append("no RESULT line")
    if psum:
        print("- producer summary: sent %s, received %s, beat %s, status %s"
              % psum)
        if psum[3] != "ok":
            problems.append("producer status FAIL")
    else:
        print("- producer summary: **missing**")
        problems.append("no PROD summary line")
    print("- producer lines: %d commands, %d events" % (sent, recv))
    print()
    if problems:
        print("Verdict: **incomplete or failed**: " + "; ".join(problems))
        return 1
    print("Verdict: all parts present, pixels ok.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
