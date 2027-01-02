#!/usr/bin/env python3
"""A report from a console log of the RT1170 scanout bench.

Usage: rt1170-scanout-report.py --date YYYY-MM-DD CONSOLE_LOG

The log is of tests/board/rt1170_scanout_bench (or of its source built for the
emulated tests/board/mps2_an500_scanout_bench, whose times are not printed).
Prints Markdown: per case the time of the same call before the panel's scanout
ever ran, with it stopped and with it running, and what the differences are
worth. See rt1170-scanout-report-README.md. Exit 0: report printed; 1: the log
is refused (the reason goes to stderr, nothing to stdout); 2: usage or read error.

Timing and portability evidence only, never M1 to M3.
"""
import argparse
import datetime
import functools
import os
import re
import sys

PROG = "rt1170-scanout-report"

# Anything before this on a line (a time stamp, a log prefix, serial noise) is
# dropped. Lines without it are ignored.
MARK = re.compile(r"(?<!EMU-)SCANOUT-")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")
ERROR = "SCANOUT-ERROR "

# As src/main.c of the app and its Kconfig.
SMALL = 64
PERIOD_FRAMES = 120
SAMPLES = (4, 64)
BLOCKS = (4, 32)
SCAN_BYTES = {"XRGB8888": 4, "RGB565": 2}
RUN_BIT, DOTCLK_BIT = 1 << 0, 1 << 17
# Pixel clocks per frame, from the two panel shields of Zephyr v4.5.0
# (boards/shields/rk055hdmipi4ma0 and rk055hdmipi4m): width and height with sync
# and porches.
FRAME_CLOCKS = {
    "himax,hx8394": ((720, 1280), (720 + 6 + 12 + 24) * (1280 + 2 + 16 + 14)),
    "raydium,rm68200": ((720, 1280), (720 + 8 + 32 + 32) * (1280 + 2 + 16 + 14)),
}
# Measured and computed frame period may differ by this much, in percent.
PERIOD_PERCENT = 1

PRE, OFF, ON = "pre", "off", "on"
SCANS = (PRE, OFF, ON)
DIFFS = ((ON, OFF), (OFF, PRE))
SEMC = ("bmcr0", "bmcr1", "sdramcr0", "sdramcr1", "sdramcr2", "sdramcr3")

# The board targets that are an RT1170 cm7.
RT1170 = re.compile(r"mimxrt1170_evk(@[A-Za-z0-9.]+)?/mimxrt1176/cm7")
RT1170_SOC = "mimxrt1176"

NUM = r"[0-9]{1,19}"
INT = "-?" + NUM
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
HEX = r"0x[0-9a-f]{8}"
BIT = "[01]"


class Bad(Exception):
    pass


def fields(template, **kinds):
    """A line regex: <name> in the template is a group of the named kind."""
    parts = re.split(r"<(\w+)>", template)
    out = [re.escape(parts[0])]
    for name, text in zip(parts[1::2], parts[2::2]):
        out.append("(?P<%s>%s)" % (name, kinds.get(name, NUM)))
        out.append(re.escape(text))
    return re.compile("".join(out) + "$")


BOOT = fields("SCANOUT-BOOT app=rt1170_scanout_bench starting display drivers")
HEADER = fields("SCANOUT-BENCH v1 app=rt1170_scanout_bench board=<board> soc=<soc> panel=<panel> "
                "output=<w>x<h> scan_format=<format> samples=<samples> blocks=<blocks>",
                board=WORD, soc=WORD, panel=WORD, format="|".join(SCAN_BYTES))


class Case:
    """One case of the app, for a panel of w by h pixels."""

    def __init__(self, w, h, kind, panel, dtcm=False):
        self.name = "%dx%d-%s%s" % (w, h, kind, ".dtcm" if dtcm else "")
        self.kind, self.dtcm = kind, dtcm
        self.read = kind == "read"
        dw, dh = (w, h) if dtcm else panel
        self.surface, self.pixels = (dw, dh), dw * dh
        self.at = ((dw - w) // 2, (dh - h) // 2)
        self.covered = w * (-(-h // 4) if kind == "premul25" else h)
        self.map_words = h * -(-w // 512) if kind.startswith("premul") else 0


def cases_of(w, h):
    panel = (w, h)
    half = (w // 2, h // 2)
    return [Case(w, h, "opaque", panel), Case(w, h, "premul", panel),
            Case(*half, "opaque", panel), Case(*half, "premul100", panel),
            Case(*half, "premul25", panel), Case(SMALL, SMALL, "premul", panel),
            Case(SMALL, SMALL, "premul", panel, dtcm=True), Case(w, h, "read", panel)]


def scan_of(block):
    """Block 0 is before the first start, then off, on, on, off and again."""
    return PRE if block == 0 else ON if block % 4 in (2, 3) else OFF


@functools.lru_cache(maxsize=64)
def expected_lines(w, h, blocks):
    """(key, regex, required) of every line of a good run, in the app's order."""
    onoff = "on|off"

    def state(when):
        return (("state", when), fields(
            "SCANOUT-STATE when=%s ctrl=<ctrl> run=<run> dotclk=<dotclk> ctrl1=<ctrl1> "
            "cur_buf=<cur> next_buf=<next> vdctrl4=<vdctrl4> stat=<stat>" % when, run=BIT,
            dotclk=BIT, **dict.fromkeys(("ctrl", "ctrl1", "cur", "next", "vdctrl4", "stat"), HEX)),
            True)

    def check(case, phase):
        return (("check", case.name, phase), fields(
            "SCANOUT-CHECK case=%s phase=%d <ok> covered=<covered> pixels=<pixels> bad=<bad>" %
            (case.name, phase), ok="ok|fail", covered=INT), True)

    def block(case, number):
        return (("block", case.name, number), fields(
            "SCANOUT-BLOCK case=%s block=%d scan=%s state_ok=<state_ok> ctrl_before=<before> "
            "ctrl_after=<after> frame_done=<frame_done> vsync=<vsync> bus_error=<bus_error> "
            "crc=<crc> n=<n> mean_cycles=<mean> underflow_calls=<calls> underflow_gaps=<gaps>" %
            (case.name, number, scan_of(number)), before=HEX, after=HEX, crc=HEX,
            **dict.fromkeys(("state_ok", "frame_done", "vsync", "bus_error"), BIT)), True)

    out = [
        # Printed before the 45 s wait: can be lost.
        ("boot", BOOT, False),
        ("header", HEADER, True),
        ("devices", fields("SCANOUT-INFO display=<display> ready=<display_ready> panel=<panel> "
                           "ready=<panel_ready>", display=WORD, panel=WORD, display_ready=BIT,
                           panel_ready=BIT), True),
        ("clock", fields("SCANOUT-CLOCK core_hz=<core> sys_clock_hw_cycles_per_sec=<sys> "
                         "lcdif_root_hz=<lcdif> semc_root_hz=<semc>"), True),
        ("cache", fields("SCANOUT-CACHE dcache=<d> icache=<i> ccr=<ccr>", d=onoff, i=onoff,
                         ccr=HEX), True),
        ("dwt", fields("SCANOUT-DWT lsr=<lsr> unlocked=<unlocked> ctrl=<ctrl> "
                       "count_check_cycles=<check>", lsr=HEX, ctrl=HEX, unlocked=BIT), True),
        ("addresses", fields("SCANOUT-INFO scan_buf=<scan_buf> ce_blend=<blend> "
                             "main_stack=<stack>", scan_buf=HEX, blend=HEX, stack=HEX), True),
        ("start", fields("SCANOUT-INFO at=start uptime_ms=<ms>"), True),
        ("blanking", fields("SCANOUT-INFO display_blanking_off returned <rc>", rc=INT), False),
        state("never_started"),
        ("bus", fields("SCANOUT-BUS " + " ".join("semc_%s=<%s>" % (r, r) for r in SEMC) +
                       " lcdif_ctrl2=<ctrl2>", ctrl2=HEX, **dict.fromkeys(SEMC, HEX)), True),
    ]
    cases = cases_of(w, h)
    for case in cases:
        out += [(("mem", case.name), fields(
            "SCANOUT-MEM case=%s mem=<mem> dst=<dst> dst_surface=<dw>x<dh> at=<x>,<y> src=<src> "
            "map=<map> map_words=<words>" % case.name, mem="SDRAM|DTCM", dst=HEX, src=HEX,
            map=HEX), True), check(case, 1), block(case, 0)]
    out += [state("started"),
            ("frame", fields("SCANOUT-FRAME frames=<frames> period_ns=<period> "
                             "nominal_ns=<nominal> scan_bytes=<bytes>"), True),
            state("stopped")]
    for case in cases:
        out.append(check(case, 2))
        out += [block(case, number) for number in range(1, blocks + 1)]
        for scan in SCANS:
            out.append((("case", case.name, scan), fields(
                "SCANOUT-CASE case=%s covered=<covered> scan=%s n=<n> min=<min> median=<median> "
                "max=<max> ns_min=<ns_min> ns_median=<ns_median> ns_max=<ns_max>" %
                (case.name, scan)), True))
        for a, b in DIFFS:
            out.append((("diff", case.name, a), fields(
                "SCANOUT-DIFF case=%s of=%s_minus_%s median_cycles=<cycles> median_ns=<ns> "
                "permille=<permille>" % (case.name, a, b), cycles=INT, ns=INT, permille=INT),
                True))
    out += [("end", fields("SCANOUT-INFO at=end uptime_ms=<ms>"), True),
            ("done", fields("SCANOUT-DONE status=<status> errors=<errors>", status="ok|fail"),
             True)]
    return out


TEXT = ("board", "soc", "panel", "format", "display", "d", "i", "ok", "mem", "status")


def what(key):
    return " ".join(map(str, key)) if isinstance(key, tuple) else key


def value(name, text):
    if name in TEXT:
        return text
    return int(text, 16) if text.startswith("0x") else int(text)


def parse(data):
    """The lines of one good run, by key: (line number, values)."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    found = []
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw)
        m = MARK.search(line)
        if m:
            found.append((no, TRAILING.sub("", line[m.start():])))
    # The app's own report of a failure comes before any other complaint.
    for no, line in found:
        if line.startswith(ERROR):
            raise Bad("line %d: the app reported: %s" % (no, line))
        if line.startswith("SCANOUT-DONE status=fail"):
            raise Bad("line %d: %s, and no SCANOUT-ERROR line" % (no, line))

    header = None
    for no, line in found:
        header = HEADER.match(line)
        if header:
            break
        if not BOOT.match(line):
            raise Bad("line %d: not the header line of the app: %r" % (no, line))
    if not header:
        raise Bad("no SCANOUT-BENCH v1 line")
    w, h, samples, blocks = (int(header.group(k)) for k in ("w", "h", "samples", "blocks"))
    if not SAMPLES[0] <= samples <= SAMPLES[1]:
        raise Bad("line %d: samples=%d, the app takes %d to %d" % ((no, samples) + SAMPLES))
    if not BLOCKS[0] <= blocks <= BLOCKS[1] or blocks % 4:
        raise Bad("line %d: blocks=%d, the app takes multiples of 4 from %d to %d" %
                  ((no, blocks) + BLOCKS))
    lines = expected_lines(w, h, blocks)

    run = {}
    at = 0
    for no, line in found:
        # The next line that may come is nearly always the one.
        for index in list(range(at, len(lines))) + list(range(at)):
            key, regex, _ = lines[index]
            m = regex.match(line)
            if m:
                break
        else:
            raise Bad("line %d: malformed or cut line, or of a case or block that the header "
                      "does not give: %r" % (no, line))
        if index < at:
            raise Bad("line %d: '%s' line repeated or out of the app's order (more than one run "
                      "in the log?)" % (no, what(key)))
        skipped = [what(k) for k, _, required in lines[at:index] if required]
        if skipped:
            raise Bad("line %d: '%s' line, but no '%s' line before it" %
                      (no, what(key), skipped[0]))
        at = index + 1
        run[key] = (no, {k: value(k, v) for k, v in m.groupdict().items()})
    if "done" not in run:
        raise Bad("no SCANOUT-DONE line (cut log?)")
    return run


def to_ns(cycles, hz):
    """As to_ns() of src/main.c: to the nearest, halves away from 0."""
    ns = (abs(cycles) * 10**9 + hz // 2) // hz
    return -ns if cycles < 0 else ns


def check(run):
    """Refuse the run, or return its values by key."""
    v = {key: f for key, (_, f) in run.items()}

    def bad(key, message):
        raise Bad("line %d (%s): %s" % (run[key][0], what(key), message))

    def same(key, name, got, want, source):
        if got != want:
            bad(key, "%s=%s, but %s gives %s" % (name, got, source, want))

    h, clock = v["header"], v["clock"]
    w, height, samples, blocks = h["w"], h["h"], h["samples"], h["blocks"]
    if RT1170.fullmatch(h["board"]):
        same("header", "soc", h["soc"], RT1170_SOC, "the board")
    if h["panel"] not in FRAME_CLOCKS:
        bad("header", "panel=%s is none of %s" % (h["panel"], ", ".join(FRAME_CLOCKS)))
    size, frame_clocks = FRAME_CLOCKS[h["panel"]]
    same("header", "output", "%dx%d" % (w, height), "%dx%d" % size, "the panel")
    if not v["devices"]["display_ready"] or not v["devices"]["panel_ready"]:
        bad("devices", "a display device is not ready")

    hz = clock["core"]
    for name in ("core", "sys", "lcdif", "semc"):
        if not clock[name]:
            bad("clock", "a clock reads 0 Hz")
    # The app holds its counter against the system clock, and takes ns from core_hz.
    if abs(hz - clock["sys"]) * 1000 > clock["sys"]:
        bad("clock", "core_hz=%d and sys_clock_hw_cycles_per_sec=%d differ by more than 0.1 %%: "
            "the ns values would be wrong" % (hz, clock["sys"]))
    ccr = v["cache"]["ccr"]
    for name, key, bit in (("dcache", "d", 16), ("icache", "i", 17)):
        same("cache", name, v["cache"][key], "on" if ccr >> bit & 1 else "off", "ccr")
    dwt = v["dwt"]
    if dwt["check"] == 0 or not dwt["ctrl"] & 1 or dwt["ctrl"] >> 25 & 1:
        bad("dwt", "the cycle counter did not count")

    for when in ("never_started", "started", "stopped"):
        key = ("state", when)
        s = v[key]
        same(key, "run", s["run"], int(bool(s["ctrl"] & RUN_BIT)), "ctrl")
        same(key, "dotclk", s["dotclk"], int(bool(s["ctrl"] & DOTCLK_BIT)), "ctrl")
        active = int(when == "started")
        same(key, "run and dotclk", (s["run"], s["dotclk"]), (active, active), when)
        if active:
            for name in ("cur", "next"):
                same(key, name + "_buf", "0x%08x" % s[name],
                     "0x%08x" % v["addresses"]["scan_buf"], "scan_buf")

    f = v["frame"]
    same("frame", "frames", f["frames"], PERIOD_FRAMES, "the app")
    same("frame", "scan_bytes", f["bytes"], w * height * SCAN_BYTES[h["format"]],
         "output and scan_format")
    nominal = frame_clocks * hz // clock["lcdif"]
    same("frame", "nominal_ns", f["nominal"], to_ns(nominal, hz),
         "the panel's timing with lcdif_root_hz and core_hz")
    if abs(f["period"] - f["nominal"]) * 100 > f["nominal"] * PERIOD_PERCENT:
        bad("frame", "period_ns=%d is more than %d %% from nominal_ns=%d: the scanout did not "
            "run as the clocks say" % (f["period"], PERIOD_PERCENT, f["nominal"]))

    least = PERIOD_FRAMES * f["period"] * hz // 10**9  # cycles that the run takes at least
    for case in cases_of(w, height):
        key = ("mem", case.name)
        m = v[key]
        same(key, "mem", m["mem"], "DTCM" if case.dtcm else "SDRAM", "the case")
        same(key, "dst_surface", (m["dw"], m["dh"]), case.surface, "the case")
        same(key, "at", (m["x"], m["y"]), case.at, "the case")
        same(key, "map_words", m["words"], case.map_words, "the case")
        if bool(m["map"]) != bool(case.map_words):
            bad(key, "map=0x%08x with map_words=%d" % (m["map"], m["words"]))
        for phase in (1, 2):
            key = ("check", case.name, phase)
            c = v[key]
            if c["ok"] != "ok" or c["bad"]:
                bad(key, "the pixel check failed")
            same(key, "covered", c["covered"], case.covered, "the case")
            same(key, "pixels", c["pixels"], case.pixels, "the case")

        sums = dict.fromkeys(SCANS, 0)
        number = dict.fromkeys(SCANS, 0)
        for block in range(blocks + 1):
            key, scan = ("block", case.name, block), scan_of(block)
            b = v[key]
            active = RUN_BIT | DOTCLK_BIT if scan == ON else 0
            if not b["state_ok"] or b["bus_error"] or b["frame_done"] != (scan == ON) or any(
                    b[x] & (RUN_BIT | DOTCLK_BIT) != active for x in ("before", "after")):
                bad(key, "the controller was not in the state of scan=%s" % scan)
            same(key, "n", b["n"], samples, "the header")
            for name in ("calls", "gaps"):
                if b[name] > samples:
                    bad(key, "underflow_%s=%d, more than n=%d" % (name, b[name], samples))
            s = v["case", case.name, scan]
            if not s["min"] <= b["mean"] <= s["max"]:
                bad(key, "mean_cycles=%d is not between the min=%d and max=%d of scan=%s" %
                    (b["mean"], s["min"], s["max"], scan))
            sums[scan] += b["mean"] * samples
            number[scan] += 1
            # The calls, and the waits for their start points.
            least += b["mean"] * samples + samples * f["nominal"] * hz // (2 * 10**9) - samples
        for scan in SCANS:
            key = ("case", case.name, scan)
            s, n = v[key], number[scan] * samples
            same(key, "covered", s["covered"], case.covered, "the case")
            same(key, "n", s["n"], n, "the header")
            if not s["min"] <= s["median"] <= s["max"]:
                bad(key, "not min <= median <= max")
            if s["min"] == 0:
                bad(key, "min=0: the cycle counter stood still")
            for name in ("min", "median", "max"):
                same(key, "ns_" + name, s["ns_" + name], to_ns(s[name], hz),
                     "%s and core_hz" % name)
            # What min, median and max allow the sum of all calls to be. Each
            # block's mean is rounded down.
            below = (n - 1) // 2
            low = below * s["min"] + (n - 1 - below) * s["median"] + s["max"]
            high = s["min"] + below * s["median"] + (n - 1 - below) * s["max"]
            if sums[scan] > high or sums[scan] + number[scan] * (samples - 1) < low:
                bad(key, "min, median and max do not fit the mean_cycles of its blocks")
        for a, b in DIFFS:
            key = ("diff", case.name, a)
            d = v[key]
            other = v["case", case.name, b]["median"]
            cycles = v["case", case.name, a]["median"] - other
            same(key, "median_cycles", d["cycles"], cycles, "the two medians")
            same(key, "median_ns", d["ns"], to_ns(cycles, hz), "median_cycles and core_hz")
            permille = abs(cycles) * 1000 // other
            same(key, "permille", d["permille"], -permille if cycles < 0 else permille,
                 "the two medians")

    start, end = v["start"]["ms"], v["end"]["ms"]
    # Both uptimes are cut to a ms.
    if (end - start + 1) * hz < least * 1000:
        bad("end", "uptime_ms=%d, but at=start was at %d and the blocks alone take %d ms" %
            (end, start, least * 1000 // hz))
    same("done", "errors", v["done"]["errors"], 0, "status=ok")
    return v


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return out + [""]


def us(ns):
    return "%s%d.%03d" % ("-" if ns < 0 else "", abs(ns) // 1000, abs(ns) % 1000)


def decimals(num, den, digits):
    """num / den of two positive numbers, to the nearest."""
    n = (num * 10**digits * 2 + den) // (2 * den)
    return "%d.%0*d" % (n // 10**digits, digits, n % 10**digits)


class Result:
    """What the report says about one case."""

    def __init__(self, v, case, hz):
        self.case, self.name = case, case.name
        self.s = {scan: v["case", case.name, scan] for scan in SCANS}
        self.flows = {scan: [0, 0] for scan in SCANS}
        self.crcs = set()
        blocks = [(key[2], b) for key, b in v.items()
                  if key[0] == "block" and key[1] == case.name]
        for number, b in blocks:
            self.flows[scan_of(number)][0] += b["calls"]
            self.flows[scan_of(number)][1] += b["gaps"]
            if scan_of(number) == ON and not b["calls"] and not b["gaps"]:
                self.crcs.add(b["crc"])
        self.starved = any(self.flows[ON])
        self.hz = hz

    def diff(self, a, b):
        return self.s[a]["median"] - self.s[b]["median"]

    def spread(self, a, b):
        return max(self.s[x]["max"] - self.s[x]["min"] for x in (a, b))

    def moved(self, a, b):
        """The difference is larger than the spread: README of the app, point 4."""
        return abs(self.diff(a, b)) > self.spread(a, b)

    def us(self, cycles):
        return us(to_ns(cycles, self.hz))


def underflow_notes(results):
    out = []
    for r in results:
        calls, gaps = r.flows[ON]
        if r.starved:
            out += ["**%s: starved the panel.** The FIFO underflowed with the scanout on, in %d "
                    "timed calls and %d waits before one." % (r.name, calls, gaps) +
                    (" Its time with the scanout on is not one that fits." if calls else
                     " None of them in a timed call."), ""]
        other = [scan for scan in (PRE, OFF) if any(r.flows[scan])]
        if other:
            out += ["**%s: the underflow flag was set while the scanout was %s**, which should "
                    "not be. Distrust this log." % (r.name, " and ".join(other)), ""]
    return out


def crc_note(results):
    crcs = set().union(*(r.crcs for r in results))
    if len(crcs) > 1:
        return ["**The frame CRC is not the same in all on blocks without an underflow**, "
                "although the picture never changes.", ""]
    return []


def report(date, name, v):
    h, clock, f = v["header"], v["clock"], v["frame"]
    board, hz = h["board"], clock["core"]
    rt1170 = bool(RT1170.fullmatch(board))
    results = [Result(v, case, hz) for case in cases_of(h["w"], h["h"])]
    if rt1170:
        out = ["# RT1170 blend with the scanout off and on, %s" % date, ""]
    else:
        out = ["# Scanout bench on %s, %s: NOT AN RT1170 RESULT" % (board, date), "",
               "**The board in this log is `%s`, not an RT1170.** An emulator's cycle counts are "
               "not timing evidence, so **no clock, cycle count, time or register of this log is "
               "printed**. The log passed the checks; the counts below show what ran." % board, ""]
    out += ["Log: %s." % name, "",
            "**Timing and portability evidence only**: never counts toward M1 to M3, and does "
            "not choose the M3-06 third target.", ""]

    rows = [["board", board], ["panel", h["panel"]], ["output", "%dx%d" % (h["w"], h["h"])],
            ["buffer on screen", "%s, %d bytes per frame" % (h["format"], f["bytes"])],
            ["timed calls per block", h["samples"]],
            ["blocks per case", "1 pre, %d off, %d on" % (h["blocks"] // 2, h["blocks"] // 2)]]
    if "blanking" in v:
        rows.append(["display_blanking_off returned", v["blanking"]["rc"]])
    if not rt1170:
        out += underflow_notes(results) + crc_note(results)
        out += ["## Run", ""] + table(["fact", "value"], rows)
        out += ["## Counts", ""]
        out += table(["case", "covered pixels", "calls pre / off / on",
                      "underflows with scanout on: calls, waits"],
                     [[r.name, r.case.covered, " / ".join(str(r.s[x]["n"]) for x in SCANS),
                       "%d, %d" % tuple(r.flows[ON])] for r in results])
        return "\n".join(out)

    # What to know before any figure: points 2, 3, 6 and 7 of the app's README.
    notes = underflow_notes(results) + crc_note(results)
    if v["cache"]["d"] == "off":
        notes += ["**The D-cache was off.** These are not the times of the board's default "
                  "set-up.", ""]
    for r in results:
        if r.moved(OFF, PRE):
            notes += ["**%s: off_minus_pre is not small: %s us, and the spread is %s us.** A "
                      "stopped controller does not cost the same as one never started, or "
                      "something drifted. Compare on with pre: %s us." %
                      (r.name, r.us(r.diff(OFF, PRE)), r.us(r.spread(OFF, PRE)),
                       r.us(r.diff(ON, PRE))), ""]
        if r.case.dtcm and r.moved(ON, OFF):
            notes += ["**The DTCM control %s moves too: on_minus_off is %s us, and the spread is "
                      "%s us.** The effect is not only the shared SDRAM." %
                      (r.name, r.us(r.diff(ON, OFF)), r.us(r.spread(ON, OFF))), ""]
    out += ["## Before the figures", ""]
    out += notes or ["No underflow, one frame CRC, and neither off_minus_pre nor the DTCM control "
                     "is larger than the spread.", ""]

    rows += [["core clock Hz (register reading)", hz],
             ["LCDIF clock root Hz (register reading)", clock["lcdif"]],
             ["D-cache, I-cache", "%s, %s" % (v["cache"]["d"], v["cache"]["i"])],
             ["frame period, mean of %d, us" % f["frames"], us(f["period"])],
             ["frame period from the clocks, us", us(f["nominal"])]]
    out += ["## Run", ""] + table(["fact", "value"], rows)

    bus = v["bus"]
    out += ["## SDRAM settings", "", "As read before the first start.", ""]
    out += table(["register", "value"],
                 [["SEMC clock root Hz", clock["semc"]]] +
                 [["SEMC " + r.upper(), "0x%08x" % bus[r]] for r in SEMC] +
                 [["LCDIF CTRL2", "0x%08x: BURST_LEN_8=%d, outstanding requests field=%d" %
                   (bus["ctrl2"], bus["ctrl2"] >> 20 & 1, bus["ctrl2"] >> 21 & 7)]])

    out += ["## Times", "",
            "pre: before the scanout ever ran. off: stopped. on: running. Every call starts with "
            "an empty D-cache.", ""]
    rows = []
    for r in results:
        for scan in SCANS:
            s = r.s[scan]
            rows.append([r.name + (" (reads only, no blend)" if r.case.read else ""), scan,
                         s["n"], us(s["ns_min"]), us(s["ns_median"]), us(s["ns_max"]),
                         "%d / %d / %d" % (s["min"], s["median"], s["max"])])
    out += table(["case", "scanout", "calls", "min us", "median us", "max us",
                  "cycles min / median / max"], rows)

    out += ["## Differences of the medians", ""]
    rows = []
    for r in results:
        on, off = r.diff(ON, OFF), r.diff(OFF, PRE)
        flows = "%d, %d" % tuple(r.flows[ON])
        rows.append([r.name, r.us(on), on, r.us(r.spread(ON, OFF)),
                     "yes" if r.moved(ON, OFF) else "**no**",
                     decimals(r.s[ON]["median"], r.s[OFF]["median"], 4), r.us(off), off,
                     r.us(r.spread(OFF, PRE)),
                     "**starved the panel: %s**" % flows if r.starved else flows])
    out += table(["case", "on - off us", "cycles", "spread us", "larger than the spread?",
                  "on / off", "off - pre us", "cycles", "spread us",
                  "underflows on: calls, waits"], rows)
    out += ["Spread: the larger max - min of the two sides. **A difference no larger than it is "
            "not an effect.** `%s` is the control: on - off should be near 0." %
            [r.name for r in results if r.case.dtcm][0], ""]

    read = [r for r in results if r.case.read][0]
    out += ["## The read case", "", "`%s` blends nothing; its time is not a blend time." %
            read.name]
    if read.diff(ON, OFF) > 0 and read.moved(ON, OFF):
        out += ["1 - off / on = %s %% is a lower limit for the share of time that the scanout "
                "occupies the bus, under the assumptions of section 6.3 of "
                "docs/rt1170-scanout-contention-source.md." %
                decimals(100 * read.diff(ON, OFF), read.s[ON]["median"], 1)]
    else:
        out += ["It is not slower with the scanout on by more than the spread, so it gives no "
                "share of bus time."]
    return "\n".join(out + [""])


def date_arg(text):
    try:
        if re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", text):
            return datetime.date.fromisoformat(text).isoformat()
    except ValueError:
        pass
    raise argparse.ArgumentTypeError("not a date YYYY-MM-DD: %r" % text)


def main(argv):
    ap = argparse.ArgumentParser(prog=PROG, description=__doc__.split("\n")[0])
    ap.add_argument("--date", required=True, type=date_arg, help="date of the run, YYYY-MM-DD")
    ap.add_argument("log", metavar="CONSOLE_LOG")
    args = ap.parse_args(argv)
    try:
        with open(args.log, "rb") as f:
            data = f.read()
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    try:
        name = os.path.basename(args.log).replace("|", "\\|")
        text = report(args.date, name, check(parse(data)))
    except Bad as e:
        print("%s: %s: refused: %s" % (PROG, args.log, e), file=sys.stderr)
        return 1
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
