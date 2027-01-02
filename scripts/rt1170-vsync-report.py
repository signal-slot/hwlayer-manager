#!/usr/bin/env python3
"""A report from a console log of the RT1170 vsync probe.

Usage: rt1170-vsync-report.py --date YYYY-MM-DD CONSOLE_LOG

The log is of tests/board/rt1170_vsync_probe (or of its source built for the
emulated tests/board/mps2_an500_vsync_probe). Prints Markdown: board, panel,
mode and clocks, the frame interval and refresh rate, the nearest of the two
periods derived from source, and the event counts. See
rt1170-vsync-report-README.md. Exit 0: report printed; 1: the log is refused
(the reason goes to stderr, nothing to stdout); 2: usage or read error.

Timing and portability evidence only, never M1 to M3.
"""
import argparse
import datetime
import math
import os
import re
import sys

PROG = "rt1170-vsync-report"

# Anything before the first "VSYNC" on a line (a time stamp, a log prefix,
# serial noise) is dropped. Lines without it are ignored.
MARK = "VSYNC"
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")

# As src/main.c of the app, its Kconfig and the SoC's SYS_PLL2_FREQ.
WARMUP = 8
STALL_MS = 1000
MIN_INTERVALS, MAX_INTERVALS = 300, 3000
PLL2_HZ = 528000000
# The LCDIF root's mux setting that selects PLL2, as Zephyr's soc.c programs it.
PLL2_MUX = 4

# The board targets that are an RT1170 cm7.
RT1170 = re.compile(r"mimxrt1170_evk(@[A-Za-z0-9.]+)?/mimxrt1176/cm7")

NUM = r"[0-9]{1,19}"
INT = r"-?[0-9]{1,19}"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"


def fields(template, **kinds):
    """A line regex: <name> in the template is a group of the named kind."""
    parts = re.split(r"<(\w+)>", template)
    out = [re.escape(parts[0])]
    for name, text in zip(parts[1::2], parts[2::2]):
        out.append("(?P<%s>%s)" % (name, kinds.get(name, NUM)))
        out.append(re.escape(text))
    return re.compile("".join(out) + "$")


# (key, what to call it, start of the line, regex), in the order the app prints.
LINES = (
    ("boot", "VSYNC-BOOT", "VSYNC-BOOT ", fields(
        "VSYNC-BOOT app=rt1170_vsync_probe starting display drivers")),
    ("header", "VSYNC-PROBE v1", "VSYNC-PROBE ", fields(
        "VSYNC-PROBE v1 board=<board> panel=<panel> output=<width>x<height> "
        "intervals=<intervals>", board=WORD, panel=WORD)),
    ("ready", "VSYNC-INFO display=", "VSYNC-INFO display=", fields(
        "VSYNC-INFO display=<display> ready=<ready> panel=<panel_dev> ready=<panel_ready>",
        display=WORD, panel_dev=WORD, ready="[01]", panel_ready="[01]")),
    ("notready", "VSYNC-INFO display device not ready", "VSYNC-INFO display device ", fields(
        "VSYNC-INFO display device not ready, nothing measured")),
    ("core", "VSYNC-INFO core_hz=", "VSYNC-INFO core_hz=", fields(
        "VSYNC-INFO core_hz=<core_hz> sys_clock_hw_cycles_per_sec=<sys_hz>")),
    ("root", "VSYNC-INFO lcdif_root_hz=", "VSYNC-INFO lcdif_root_hz=", fields(
        "VSYNC-INFO lcdif_root_hz=<root_hz> mux=<mux> div=<div> frame_clocks=<frame_clocks> "
        "period_from_root_ns=<from_root>")),
    ("candidates", "VSYNC-INFO candidate_a_ns=", "VSYNC-INFO candidate_a_ns=", fields(
        "VSYNC-INFO candidate_a_ns=<a> (devicetree clock) candidate_b_ns=<b> "
        "(divider <divider>)")),
    ("dwt", "VSYNC-INFO dwt_cycles_in_1ms_busy_wait=", "VSYNC-INFO dwt_", fields(
        "VSYNC-INFO dwt_cycles_in_1ms_busy_wait=<cycles>")),
    ("pattern", "VSYNC-INFO pattern", "VSYNC-INFO pattern ", fields(
        "VSYNC-INFO pattern border=white top_left=red top_right=green bottom_left=blue "
        "bottom_right=yellow")),
    ("blanking", "VSYNC-INFO display_blanking_off", "VSYNC-INFO display_blanking_off ", fields(
        "VSYNC-INFO display_blanking_off returned <rc>", rc=INT)),
    ("start", "VSYNC-START", "VSYNC-START ", fields("VSYNC-START warmup=<warmup>")),
    ("stop", "VSYNC-STOP", "VSYNC-STOP ", fields("VSYNC-STOP frames=<frames> span_us=<span_us>")),
    ("counts", "VSYNC-INFO writes=", "VSYNC-INFO writes=", fields(
        "VSYNC-INFO writes=<writes> vsync_events=<vsync> underflow_events=<underflow>")),
    ("cycles", "VSYNC-CYCLES", "VSYNC-CYCLES ", fields(
        "VSYNC-CYCLES min=<min> median=<median> max=<max> core_hz=<core_hz> "
        "off_median_1pct=<off>")),
    ("us", "VSYNC intervals=", "VSYNC intervals=", fields(
        "VSYNC intervals=<intervals> us_min=<min> us_median=<median> us_max=<max>")),
    ("parity", "VSYNC-PARITY", "VSYNC-PARITY ", fields(
        "VSYNC-PARITY even_ns=<even> odd_ns=<odd> mean_ns=<mean>")),
    ("nearest", "VSYNC-NEAREST", "VSYNC-NEAREST ", fields(
        "VSYNC-NEAREST candidate=<candidate> candidate_ns=<candidate_ns> mean_ns=<mean_ns> "
        "distance_ppm=<ppm>", candidate="[ab]")),
    ("done", "VSYNC-DONE", "VSYNC-DONE ", fields(
        "VSYNC-DONE status=<status>", status="ok|nopanel|fail")),
)
# Not in every good log: the boot line is printed before the 45 s wait and can
# be lost, the other two are printed on a fault only.
OPTIONAL = ("boot", "notready", "blanking")
ERROR = "VSYNC-ERROR "


class Bad(Exception):
    pass


def scale(n, mul, hz):
    """scale() of src/main.c: n * mul / hz, rounded half up."""
    return (n * mul + hz // 2) // hz


def parity_counts(n):
    """How many of n intervals are even and odd, counted from 0 as the app does."""
    return (n + 1) // 2, n // 2


def parity(v):
    """(difference of the two parity means, the most that jitter explains), ns.

    The log has no single interval, but it bounds their variance: no set of
    values has more than (max - mean) * (mean - min). Jitter that does not follow
    the parity gives the two means a difference with a standard deviation of
    sqrt(variance * (1/even + 1/odd)); five times that is the limit, plus 1 ns
    for the rounding of the two means.
    """
    cyc, hz, mean = v["cycles"], v["core"]["core_hz"], v["parity"]["mean"]
    low, high = scale(cyc["min"], 10**9, hz), scale(cyc["max"], 10**9, hz)
    shares = sum(1 / count for count in parity_counts(v["header"]["intervals"]))
    limit = 5 * math.sqrt((high - mean) * (mean - low) * shares) + 1
    return abs(v["parity"]["even"] - v["parity"]["odd"]), limit


def parse(data):
    """The lines of one run, by key: (line number, fields)."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    found = []
    errors = []
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw)
        start = line.find(MARK)
        if start < 0:
            continue
        line = TRAILING.sub("", line[start:])
        if line.startswith(ERROR):
            errors.append((no, line))
        else:
            found.append((no, line))
    # The app's own report of a failure comes before any other complaint.
    if errors:
        raise Bad("line %d: the app reported: %s" % errors[0])

    run = {}
    last = -1
    for no, line in found:
        for index, (key, what, prefix, regex) in enumerate(LINES):
            if line.startswith(prefix):
                break
        else:
            raise Bad("line %d: malformed or cut line: %r" % (no, line))
        m = regex.match(line)
        if not m:
            raise Bad("line %d: malformed or cut line: %r" % (no, line))
        if key in run:
            raise Bad("line %d: second '%s' line (the first is line %d; more than one run in the "
                      "log?)" % (no, what, run[key][0]))
        if index < last:
            raise Bad("line %d: '%s' line out of the app's order (more than one run in the log?)" %
                      (no, what))
        last = index
        run[key] = (no, m.groupdict())
    return run


def check(run):
    """Refuse the run, or return its values as numbers."""
    if "done" not in run:
        raise Bad("no VSYNC-DONE line (cut log?)")
    no, done = run["done"]
    if done["status"] != "ok":
        raise Bad("line %d: VSYNC-DONE status=%s%s" %
                  (no, done["status"],
                   ": display device not ready, nothing measured" if "notready" in run
                   else " and no VSYNC-ERROR line"))
    for key, what, _, _ in LINES:
        if key not in run and key not in OPTIONAL:
            raise Bad("no '%s' line" % what)
    if "notready" in run:
        raise Bad("line %d: 'display device not ready' in a run with status=ok" %
                  run["notready"][0])

    text = ("board", "panel", "display", "panel_dev", "candidate", "status")
    v = {key: {k: val if k in text else int(val) for k, val in f.items()}
         for key, (_, f) in run.items()}

    def bad(key, message):
        what = next(line[1] for line in LINES if line[0] == key)
        raise Bad("line %d (%s): %s" % (run[key][0], what, message))

    def same(key, name, value, want, source):
        if value != want:
            bad(key, "%s=%s, but %s give%s %s" %
                (name, value, source, "" if " and " in source else "s", want))

    h, ready, root, cand = v["header"], v["ready"], v["root"], v["candidates"]
    stop, counts, cyc, us, near = v["stop"], v["counts"], v["cycles"], v["us"], v["nearest"]
    par = v["parity"]
    n, hz = h["intervals"], v["core"]["core_hz"]

    if not (ready["ready"] and ready["panel_ready"]):
        bad("ready", "a device that is not ready in a run with status=ok")
    if not MIN_INTERVALS <= n <= MAX_INTERVALS:
        bad("header", "intervals=%d, the app takes %d to %d" % (n, MIN_INTERVALS, MAX_INTERVALS))
    if v["start"]["warmup"] != WARMUP:
        bad("start", "warmup=%d, the app drops %d" % (v["start"]["warmup"], WARMUP))
    if hz == 0:
        bad("core", "core_hz=0")
    if v["dwt"]["cycles"] == 0:
        bad("dwt", "the cycle counter did not count")

    # The clock root and the candidates.
    clocks, root_hz = root["frame_clocks"], root["root_hz"]
    if root_hz == 0:
        bad("root", "lcdif_root_hz=0")
    if not h["width"] or not h["height"] or clocks < h["width"] * h["height"]:
        bad("root", "frame_clocks=%d is less than output=%dx%d" %
            (clocks, h["width"], h["height"]))
    # The root is a whole division of its source, which is known for PLL2 only.
    if root["mux"] == PLL2_MUX and (not root["div"] or root_hz != PLL2_HZ // root["div"]):
        bad("root", "lcdif_root_hz=%d is not 528 MHz / div=%d (mux %d)" %
            (root_hz, root["div"], PLL2_MUX))
    same("root", "period_from_root_ns", root["from_root"], scale(clocks, 10**9, root_hz),
         "frame_clocks and lcdif_root_hz")
    divider = cand["divider"]
    if divider < 2:
        bad("candidates", "divider %d" % divider)
    same("candidates", "candidate_b_ns", cand["b"], scale(clocks * divider, 10**9, PLL2_HZ),
         "frame_clocks, the divider and 528 MHz")
    # The divider is 528 MHz / devicetree clock, cut, plus 1: that bounds a.
    low = scale(clocks * (divider - 1), 10**9, PLL2_HZ)
    if not low - 1 <= cand["a"] <= cand["b"]:
        bad("candidates", "candidate_a_ns=%d, but frame_clocks and divider %d give %d to %d" %
            (cand["a"], divider, low, cand["b"]))

    # The intervals.
    cmin, cmed, cmax = cyc["min"], cyc["median"], cyc["max"]
    same("cycles", "core_hz", cyc["core_hz"], hz, "the 'VSYNC-INFO core_hz=' line")
    if not 0 < cmin <= cmed <= cmax:
        bad("cycles", "not 0 < min <= median <= max")
    tol = cmed // 100
    outside = cmed - cmin > tol or cmax - cmed > tol
    if cyc["off"] >= n or (cyc["off"] > 0) != outside:
        bad("cycles", "off_median_1pct=%d does not go with min, median, max and intervals=%d" %
            (cyc["off"], n))
    same("us", "intervals", us["intervals"], n, "the VSYNC-PROBE header")
    for name in ("min", "median", "max"):
        same("us", "us_" + name, us[name], scale(cyc[name], 10**6, hz),
             "the VSYNC-CYCLES and core_hz values")

    # The means. Sorted, (n - 1) // 2 intervals lie below the median and the rest
    # above it: that bounds the sum of all.
    ns = par["mean"]
    below = (n - 1) // 2
    above = n - 1 - below
    least = scale(below * cmin + above * cmed + cmax, 10**9, hz * n)
    most = scale(cmin + below * cmed + above * cmax, 10**9, hz * n)
    if not least <= ns <= most:
        bad("parity", "mean_ns=%d, but the cycle values allow %d to %d" % (ns, least, most))
    for name in ("even", "odd"):
        if not scale(cmin, 10**9, hz) <= par[name] <= scale(cmax, 10**9, hz):
            bad("parity", "%s_ns=%d is not between the minimum and the maximum" %
                (name, par[name]))
    # Each of the three is rounded by half a ns at most, half up: the difference
    # stays below n ns.
    evens, odds = parity_counts(n)
    if abs(n * ns - evens * par["even"] - odds * par["odd"]) >= n:
        bad("parity", "mean_ns=%d is not the mean of even_ns=%d and odd_ns=%d" %
            (ns, par["even"], par["odd"]))
    da, db = abs(ns - cand["a"]), abs(ns - cand["b"])
    nearest = "a" if da <= db else "b"
    same("nearest", "mean_ns", near["mean_ns"], ns, "the VSYNC-PARITY line")
    same("nearest", "candidate", near["candidate"], nearest, "the mean and the candidates")
    same("nearest", "candidate_ns", near["candidate_ns"], cand[nearest],
         "the 'VSYNC-INFO candidate_a_ns=' line")
    same("nearest", "distance_ppm", near["ppm"], scale(min(da, db), 10**6, cand[nearest]),
         "the mean and the candidate")

    # The frame count, the span and the counts of events.
    frames = stop["frames"]
    same("stop", "frames", frames, WARMUP + n + 1, "the warm-up and intervals=%d" % n)
    # The span is the sum of all frames - 1 intervals: the n measured ones, whose
    # mean is known to half a ns, and the warm-up ones, which the app does not
    # report; it gives up after STALL_MS (plus 1 ms of slack here) without a
    # frame. span_us is rounded to 1 us, each end of the range outwards.
    least = (n * ns - n) // 1000
    most = (n * ns + n) // 1000 + 1 + WARMUP * (STALL_MS + 1) * 1000
    if not least <= stop["span_us"] <= most:
        bad("stop", "span_us=%d (mean %.3f us over %d intervals), but the mean interval allows "
            "%d to %d" % (stop["span_us"], stop["span_us"] / (frames - 1), frames - 1,
                          least, most))
    # Without an underflow, each display_write has one frame-done event, and
    # there is one more at most (the old one at the start, or the last write not
    # yet returned). An underflow can break this both ways
    # (docs/rt1170-elcdif-latch-source.md, section 6): not checked then.
    if not counts["underflow"] and not frames - 1 <= counts["writes"] <= frames:
        bad("counts", "writes=%d with underflow_events=0, but frames=%d" %
            (counts["writes"], frames))
    if counts["underflow"] > counts["writes"] + 1:
        bad("counts", "underflow_events=%d, more than one per display_write (writes=%d)" %
            (counts["underflow"], counts["writes"]))
    return v


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return out + [""]


def report(date, name, v):
    h, root, cand = v["header"], v["root"], v["candidates"]
    cyc, us, counts, stop = v["cycles"], v["us"], v["counts"], v["stop"]
    board, hz = h["board"], v["core"]["core_hz"]
    rt1170 = bool(RT1170.fullmatch(board))
    if rt1170:
        out = ["# RT1170 vsync probe, %s" % date, ""]
    else:
        out = ["# Vsync probe on %s, %s: NOT AN RT1170 RESULT" % (board, date), "",
               "**The board in this log is `%s`, not an RT1170. No value below is an RT1170 "
               "figure.** A log of an emulator holds simulated clocks and a simulated display."
               % board, ""]
    out += ["Log: %s." % name, "",
            "**Timing and portability evidence only**: never counts toward M1 to M3, and does "
            "not choose the M3-06 third target.", ""]
    if counts["underflow"]:
        out += ["**underflow_events=%d: the FIFO underflowed in this run.** Whether an underflow "
                "changes the frame length is not known from source: distrust the intervals below "
                "if the count is high." % counts["underflow"], ""]

    out += ["## Run", ""]
    out += table(["fact", "value"], [
        ["board", board],
        ["panel", h["panel"]],
        ["mode (output)", "%dx%d" % (h["width"], h["height"])],
        ["core clock Hz (register reading)", hz],
        ["LCDIF clock root Hz (register reading)",
         "%d (mux %d, div %d)" % (root["root_hz"], root["mux"], root["div"])],
        ["clocks per frame", root["frame_clocks"]],
        ["period ns from the clock root (computed, not measured)", root["from_root"]],
    ] + ([["display_blanking_off returned", v["blanking"]["rc"]]] if "blanking" in v else []))

    title = "## Frame interval" if rt1170 else "## Frame interval on %s (not an RT1170)" % board
    par = v["parity"]
    diff, limit = parity(v)
    out += [title, "", "%d intervals between frame-done events." % h["intervals"], ""]
    if diff > limit:
        out += ["**The interval alternates between frames**: even and odd intervals differ by "
                "%.3f us on average. Jitter that does not follow the parity explains %.3f us at "
                "most. The minimum, median and maximum are then not the frame period; the mean "
                "is. **A frame length that changes and an event callback that is delayed on every "
                "second frame cannot be told apart from this log.**" %
                (diff / 1000, limit / 1000), ""]
    out += table(["interval", "us", "cycles", "refresh Hz"],
                 [[label, us[key], cyc[key], "%.3f" % (hz / cyc[key])]
                  for label, key in (("minimum", "min"), ("median", "median"),
                                     ("maximum", "max"))])
    out += table(["mean of", "us", "refresh Hz"],
                 [[label, "%.3f" % (par[key] / 1000), "%.3f" % (10**9 / par[key])]
                  for label, key in (("all measured intervals", "mean"),
                                     ("even intervals (0, 2, ...)", "even"),
                                     ("odd intervals (1, 3, ...)", "odd"))])
    if diff <= limit:
        out += ["Even and odd intervals differ by %.3f us on average, which jitter can explain "
                "(up to %.3f us): this log does not show an alternation." %
                (diff / 1000, limit / 1000), ""]
    out += ["Intervals more than 1 %% from the median: %d." % cyc["off"], "",
            "Mean of all %d intervals, the %d warm-up ones included: %.3f us (span %d us)." %
            (stop["frames"] - 1, WARMUP, stop["span_us"] / (stop["frames"] - 1),
             stop["span_us"]), ""]

    chosen = v["nearest"]["candidate"]
    away = par["mean"] - cand[chosen]
    out += ["## Periods derived from source (not measured)", ""]
    out += table(["candidate", "pixel clock", "period us", "nearest"], [
        ["a", "devicetree clock-frequency", "%.3f" % (cand["a"] / 1000),
         "yes" if chosen == "a" else "no"],
        ["b", "528 MHz / %d" % cand["divider"], "%.3f" % (cand["b"] / 1000),
         "yes" if chosen == "b" else "no"],
    ])
    out += ["Nearest: **%s**. Mean minus candidate: %+.3f us (%d ppm of the candidate). The "
            "app always names one of the two: a large difference means that neither fits." %
            (chosen, away / 1000, v["nearest"]["ppm"]), ""]

    out += ["## Events", ""]
    out += table(["count", "value"], [
        ["display_write calls returned", counts["writes"]],
        ["frame-done events recorded", stop["frames"]],
        ["vsync events", counts["vsync"]],
        ["underflow events", counts["underflow"]],
    ])
    out += ["The app reports the minimum, median and maximum of the intervals and the means of the "
            "even and the odd ones: this report says nothing else about their order, such as a "
            "pattern over three or more frames. It is the eLCDIF's output frame, not the panel's "
            "glass.", ""]
    return "\n".join(out)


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
