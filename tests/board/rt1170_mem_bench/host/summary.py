#!/usr/bin/env python3
"""Turn a console log of tests/board/rt1170_mem_bench into a Markdown table.

Usage: python3 -I summary.py CONSOLE_LOG

Anything before a line's keyword (a log prefix, serial noise) is ignored, as
are CR line ends and other lines. Cycles per word and MB/s (1 MB = 10^6 bytes)
come from the median. A case line says the median a second time in ns,
(cycles * 10^9 + core_hz / 2) // core_hz; the two must agree. `bytes` is the size of the range: for copy and rmw the
bytes of the destination, not the bus traffic.

Exit: 0 table written; 1 the log is incomplete, failed or inconsistent
(nothing on stdout); 2 usage or read error.
"""

import re
import sys

HEADER = re.compile(
    r"MEM-BENCH v1 board=(\S+) core_hz=(\d+) clock_from=(m7_root|sys_clock) "
    r"dcache=(on|off) icache=(on|off) dcache_bytes=(\d+) iterations=(\d+)$"
)
CASE = re.compile(
    r"MEM case=(\S+) region=(\S+) op=(\S+) bytes=(\d+) "
    r"cycles_min=(\d+) cycles_median=(\d+) cycles_max=(\d+) ns_median=(\d+)$"
)
DONE = re.compile(r"MEM-DONE status=(ok|fail) cases=(\d+) errors=(\d+)$")
KEYWORD = re.compile(r"MEM-BENCH |MEM-DONE |MEM-ERROR |MEM case=")


class Refused(Exception):
    pass


def parse(text):
    header = None
    done = None
    cases = []
    medians = []  # (cycles_median, ns_median, line) of the cases
    names = set()
    errors = []
    bad = []
    for raw in text.split("\n"):
        start = KEYWORD.search(raw)
        if not start:
            continue
        line = raw[start.start():].rstrip()
        if line.startswith("MEM-ERROR "):
            errors.append(line)
            continue
        if line.startswith("MEM-BENCH "):
            match = HEADER.match(line)
            if match and header:
                raise Refused("more than one MEM-BENCH header (a reset, or two runs)")
            if match:
                header = match.groups()
                continue
        elif line.startswith("MEM-DONE "):
            match = DONE.match(line)
            if match and done:
                raise Refused("more than one MEM-DONE line")
            if match and header:
                done = match.groups()
                continue
        else:
            match = CASE.match(line)
            if match and header and not done:
                name, region, op = match.group(1, 2, 3)
                size, low, median, high, ns = (int(v) for v in match.group(4, 5, 6, 7, 8))
                if name != "%s-%s-%d" % (region, op, size):
                    raise Refused("case name does not match its fields: " + line)
                if name in names:
                    raise Refused("case twice: " + name)
                if size == 0 or size % 4 or not 0 < low <= median <= high:
                    raise Refused("impossible figures: " + line)
                names.add(name)
                medians.append((median, ns, line))
                cases.append((name, region, op, size, low, median, high))
                continue
        bad.append(line)

    if errors or (done and (done[0] != "ok" or int(done[2]) != 0)):
        raise Refused("\n".join(["the app reported a failure:"] + errors))
    if bad:
        raise Refused("malformed or out of place line: " + bad[0])
    if not header:
        raise Refused("no MEM-BENCH v1 header")
    if not done:
        raise Refused("no MEM-DONE line: the run did not finish or the capture was cut")
    if int(header[1]) == 0:
        raise Refused("core_hz is 0")
    hz = int(header[1])
    for median, ns, line in medians:
        if ns != (median * 10**9 + hz // 2) // hz:
            raise Refused("cycles_median and ns_median disagree at core_hz: " + line)
    if not cases or len(cases) != int(done[1]):
        raise Refused("MEM-DONE says %s cases, the log has %d" % (done[1], len(cases)))
    return header, cases


def table(header, cases):
    board, hz, clock_from, dcache, icache, dcache_bytes, iterations = header
    out = [
        "Board `%s`, core %s Hz (%s), D-cache %s (%s bytes), I-cache %s, %s iterations."
        % (board, hz, clock_from, dcache, dcache_bytes, icache, iterations),
        "Cycles per word and MB/s from the median.",
        "",
        "| Region | Op | Bytes | Cycles min | Cycles median | Cycles max | Cycles/word | MB/s |",
        "|---|---|---:|---:|---:|---:|---:|---:|",
    ]
    for _, region, op, size, low, median, high in cases:
        per_word = median / (size / 4)
        mb_s = size * int(hz) / median / 1e6
        out.append(
            "| %s | %s | %d | %d | %d | %d | %.2f | %.1f |"
            % (region, op, size, low, median, high, per_word, mb_s)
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
        result = table(*parse(text))
    except Refused as why:
        print("summary.py: %s" % why, file=sys.stderr)
        return 1
    sys.stdout.write(result)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
