#!/usr/bin/env python3
"""A report from a console log of the RT1170 event-delay app.

Usage: rt1170-event-delay-report.py --date YYYY-MM-DD CONSOLE_LOG

The log is of tests/board/rt1170_event_delay (or of its source built for the
emulated tests/board/mps2_an500_event_delay, whose times are not printed).
Prints Markdown: board and clocks, and per case the spans from the eLCDIF's
frame event to the engine having reported the latch. See
rt1170-event-delay-report-README.md. Exit 0: report printed; 1: the log is
refused (the reason goes to stderr, nothing to stdout); 2: usage or read error.

Timing and portability evidence only, never M1 to M3.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-event-delay-report"

# Anything before the first of these on a line (a time stamp, a log prefix,
# serial noise) is dropped. Lines without one are ignored.
MARK = re.compile(r"EVENT-DELAY|CLOCK (?:m7_root|ns_from)|CACHE dcache|DWT lsr")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")
ERROR = "EVENT-DELAY-ERROR "

# As src/main.c of the app and its Kconfig.
WARMUP = 4
RING = 16
MIN_FRAMES, MAX_FRAMES = 100, 2000
# (case, client, background)
CASES = (("woken", "semaphore", "flag-reads"),
         ("poll", "timer", "flag-reads"),
         ("woken-blend", "semaphore", "blend"))
INTERVAL, BOUND, THREAD, ENGINE, SUM = (
    "frame_interval", "event_to_handler_at_most", "handler_to_thread", "thread_to_engine",
    "handler_to_engine")
SPANS = (INTERVAL, BOUND, THREAD, ENGINE, SUM)
MEANING = {
    INTERVAL: "frame event to frame event; no part of the delay",
    BOUND: "frame event to handler, **upper bound only**",
    THREAD: "handler to client thread running",
    ENGINE: "client thread running to latch reported",
    SUM: "**handler to latch reported**",
}

# The board targets that are an RT1170 cm7.
RT1170 = re.compile(r"mimxrt1170_evk(@[A-Za-z0-9.]+)?/mimxrt1176/cm7")

NUM = r"[0-9]{1,19}"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
HEX = r"0x[0-9a-f]{8}"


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


def expected_lines():
    """(key, regex, required) of every line of a good run, in the app's order."""
    onoff = "on|off"
    out = [
        # Printed before the 45 s wait: can be lost.
        ("boot", fields("EVENT-DELAY-BOOT app=rt1170_event_delay starting display drivers"), False),
        ("header", fields("EVENT-DELAY v1 board=<board> output=<w>x<h> overlay=<ow>x<oh> "
                          "frames=<frames> warmup=<warmup>", board=WORD), True),
        ("roots", fields("CLOCK m7_root_hz=<m7> sys_clock_hw_cycles_per_sec=<sys> "
                         "lcdif_root_hz=<lcdif>"), True),
        ("clock", fields("CLOCK ns_from=<source> hz=<hz>",
                         source="m7_root|sys_clock_hw_cycles_per_sec"), True),
        ("cache", fields("CACHE dcache=<d> icache=<i> ccr=<ccr> (board default, not changed by "
                         "the app)", d=onoff, i=onoff, ccr=HEX), True),
        ("dwt", fields("DWT lsr=<lsr> unlocked=<unlocked> ctrl=<ctrl> count_check_cycles=<check> "
                       "read_overhead_cycles=<overhead>", lsr=HEX, ctrl=HEX, unlocked="[01]"),
         True),
        ("period", fields("EVENT-DELAY-POLL period_us=<us> ticks=<ticks> tick_hz=<tick_hz> "
                          "period_ns=<ns>"), True),
        ("start", fields("EVENT-DELAY-INFO at=start uptime_ms=<ms>"), True),
        ("blanking", fields("EVENT-DELAY-INFO display_blanking_off returned <rc>",
                            rc="-?" + NUM), False),
    ]
    for case, client, background in CASES:
        out.append((case, fields(
            "EVENT-DELAY-RUN case=%s client=%s background=%s rounds=<rounds> late=<late> "
            "empty_wakes=<empty> inside_poll=<inside> underflows=<underflows>" %
            (case, client, background)), True))
        for span in SPANS:
            if span == BOUND and background == "blend":
                out.append((case + " not visible", fields(
                    "EVENT-DELAY-INFO case=%s %s not visible: nothing reads the flag while the "
                    "blend runs" % (case, span)), True))
                continue
            out.append(((case, span), fields(
                "EVENT-DELAY-CASE case=%s span=%s count=<count> cycles_min=<min> "
                "cycles_median=<median> cycles_max=<max> ns_min=<ns_min> ns_median=<ns_median> "
                "ns_max=<ns_max>" % (case, span)), True))
    out += [
        ("end", fields("EVENT-DELAY-INFO at=end uptime_ms=<ms> main_stack_size=<size> "
                       "main_stack_unused=<unused>"), True),
        ("done", fields("EVENT-DELAY-DONE status=<status> cases=<cases> errors=<errors>",
                        status="ok|fail"), True),
    ]
    return out


LINES = expected_lines()
TEXT = ("board", "source", "d", "i", "status")


def what(key):
    return " ".join(key) if isinstance(key, tuple) else key


def number(text):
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

    run = {}
    at = 0
    for no, line in found:
        hits = [(i, key, m) for i, (key, regex, _) in enumerate(LINES)
                for m in [regex.match(line)] if m]
        if not hits:
            raise Bad("line %d: malformed or cut line: %r" % (no, line))
        index, key, m = hits[0]
        if key == "done" and m.group("status") != "ok":
            raise Bad("line %d: EVENT-DELAY-DONE status=fail and no EVENT-DELAY-ERROR line" % no)
        if index < at:
            raise Bad("line %d: '%s' line repeated or out of the app's order (more than one run "
                      "in the log?)" % (no, what(key)))
        skipped = [what(k) for k, _, required in LINES[at:index] if required]
        if skipped:
            raise Bad("line %d: '%s' line, but no '%s' line before it" %
                      (no, what(key), skipped[0]))
        at = index + 1
        run[key] = (no, {k: v if k in TEXT else number(v) for k, v in m.groupdict().items()})
    if "done" not in run:
        raise Bad("no EVENT-DELAY-DONE line (cut log?)")
    return run


def scale(n, mul, hz):
    """n * mul / hz, rounded half up, as to_ns() of src/main.c."""
    return (n * mul + hz // 2) // hz


def check(run):
    """Refuse the run, or return its values by key."""
    v = {key: f for key, (_, f) in run.items()}

    def bad(key, message):
        raise Bad("line %d (%s): %s" % (run[key][0], what(key), message))

    def same(key, name, value, want, source):
        if value != want:
            bad(key, "%s=%s, but %s gives %s" % (name, value, source, want))

    h, roots, clock, dwt = v["header"], v["roots"], v["clock"], v["dwt"]
    n, hz = h["frames"], clock["hz"]
    if not MIN_FRAMES <= n <= MAX_FRAMES:
        bad("header", "frames=%d, the app takes %d to %d" % (n, MIN_FRAMES, MAX_FRAMES))
    same("header", "warmup", h["warmup"], WARMUP, "the app")
    if not h["w"] or not h["h"]:
        bad("header", "output=%dx%d" % (h["w"], h["h"]))
    same("header", "overlay", (h["ow"], h["oh"]), (h["w"] // 2, h["h"] // 2), "half the output")

    same("clock", "ns_from", clock["source"],
         "m7_root" if roots["m7"] else "sys_clock_hw_cycles_per_sec", "the line before")
    same("clock", "hz", hz, roots["m7"] or roots["sys"], "the line before")
    if hz == 0:
        bad("clock", "hz=0")
    ccr = v["cache"]["ccr"]
    for name, key, bit in (("dcache", "d", 16), ("icache", "i", 17)):
        same("cache", name, v["cache"][key], "on" if ccr >> bit & 1 else "off", "ccr")

    # The app ends the run if its counter stands still. A log that shows one
    # all the same is damaged or not of this app.
    if dwt["check"] == 0 or not dwt["ctrl"] & 1 or dwt["ctrl"] >> 25 & 1:
        bad("dwt", "the cycle counter did not count")

    p = v["period"]
    if p["tick_hz"] == 0:
        bad("period", "tick_hz=0")
    same("period", "ticks", p["ticks"], -(-p["us"] * p["tick_hz"] // 10**6),
         "period_us and tick_hz")
    same("period", "period_ns", p["ns"], p["ticks"] * 10**9 // p["tick_hz"], "ticks and tick_hz")

    least = most = 0  # cycles that all the cases together take
    for case, _, background in CASES:
        r = v[case]
        for span in SPANS:
            key = (case, span)
            if key not in v:
                continue
            s = v[key]
            same(key, "count", s["count"], n, "the header")
            if not s["min"] <= s["median"] <= s["max"]:
                bad(key, "not min <= median <= max")
            for name in ("min", "median", "max"):
                same(key, "ns_" + name, s["ns_" + name], scale(s[name], 10**9, hz),
                     "cycles_%s and hz" % name)
            # Only the client can be running before the handler.
            if s["min"] == 0 and span != THREAD:
                bad(key, "cycles_min=0: the cycle counter stood still")

        a, b, total, frame = (v[case, s] for s in (THREAD, ENGINE, SUM, INTERVAL))
        # handler_to_engine is the sum of the two others frame by frame: each
        # order statistic of it lies between these.
        for name in ("min", "median", "max"):
            low = max(a[name] + b["min"], b[name] + a["min"])
            high = min(a[name] + b["max"], b[name] + a["max"])
            if not low <= total[name] <= high:
                bad((case, SUM), "cycles_%s=%d, but the two parts allow %d to %d" %
                    (name, total[name], low, high))
        if r["rounds"] == 0:
            bad(case, "rounds=0: the background thread did no work")
        for name in ("late", "inside"):
            if r[name] > n:
                bad(case, "%s=%d, more than frames=%d" % (name, r[name], n))
        # handler_to_thread is 0 for the events inside the poll and no others:
        # that gives its order statistics with rank 0, (n - 1) // 2 and n - 1.
        for name, rank in (("min", 0), ("median", (n - 1) // 2), ("max", n - 1)):
            if (a[name] == 0) != (r["inside"] > rank):
                bad(case, "inside_poll=%d, but handler_to_thread cycles_%s=%d" %
                    (r["inside"], name, a[name]))
        # A late latch took a frame or more, and only a late one did. An
        # underflow may change a frame's length: not checked then. 1 % for
        # events whose interval is not among the samples.
        if not r["underflows"]:
            if r["late"] and total["max"] * 100 < frame["min"] * 99:
                bad(case, "late=%d, but every latch was reported within a frame" % r["late"])
            if not r["late"] and total["max"] * 100 > frame["max"] * 101:
                bad(case, "late=0, but a latch was reported after more than a frame")

        below = (n - 1) // 2
        least += below * frame["min"] + (n - 1 - below) * frame["median"] + frame["max"]
        # An event can be missed between two latches, or more by a late one.
        most += (2 * (n + WARMUP) + RING * r["late"]) * frame["max"]

    # The measured intervals do not overlap, so they fit into the uptime.
    start, end = v["start"]["ms"], v["end"]["ms"]
    if end <= start:
        bad("end", "uptime_ms=%d is not after at=start uptime_ms=%d" % (end, start))
    # Both uptimes are cut to a ms; 10 s for the set-up around the cases.
    if (end - start + 1) * hz < least * 1000:
        bad("end", "%d ms since at=start, but the frame intervals alone take %d ms" %
            (end - start, least * 1000 // hz))
    if (end - start - 10000) * hz > most * 1000:
        bad("end", "%d ms since at=start, but the frame intervals account for %d ms at most: did "
            "the cycle counter stop?" % (end - start, most * 1000 // hz))
    if v["end"]["unused"] > v["end"]["size"]:
        bad("end", "more unused stack than stack")
    same("done", "cases", v["done"]["cases"], len(CASES), "the app")
    same("done", "errors", v["done"]["errors"], 0, "status=ok")
    return v


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return out + [""]


def us(ns):
    return "%d.%03d" % (ns // 1000, ns % 1000)


def report(date, name, v):
    h, p = v["header"], v["period"]
    board = h["board"]
    rt1170 = bool(RT1170.fullmatch(board))
    if rt1170:
        out = ["# RT1170 frame event to engine, %s" % date, ""]
    else:
        out = ["# Event-delay app on %s, %s: NOT AN RT1170 RESULT" % (board, date), "",
               "**The board in this log is `%s`, not an RT1170.** An emulator's cycle counts are "
               "not timing evidence, so **no clock, cycle count or time of this log is printed**. "
               "The log passed the checks; the counts below show which paths ran." % board, ""]
    out += ["Log: %s." % name, "",
            "**Timing and portability evidence only**: never counts toward M1 to M3, and does "
            "not choose the M3-06 third target.", ""]
    for case, _, _ in CASES:
        if v[case]["underflows"]:
            out += ["**%s: underflows=%d, the FIFO underflowed during this case.** Distrust it if "
                    "the count is high." % (case, v[case]["underflows"]), ""]

    rows = [["board", board], ["output", "%dx%d" % (h["w"], h["h"])],
            ["blended overlay", "%dx%d" % (h["ow"], h["oh"])],
            ["measured frames per case", h["frames"]]]
    if rt1170:
        rows += [["core clock Hz (register reading)", v["clock"]["hz"]],
                 ["LCDIF clock root Hz (register reading)", v["roots"]["lcdif"]],
                 ["D-cache, I-cache", "%s, %s" % (v["cache"]["d"], v["cache"]["i"])],
                 ["period of the polling client, us", us(p["ns"])]]
    if "blanking" in v:
        rows.append(["display_blanking_off returned", v["blanking"]["rc"]])
    out += ["## Run", ""] + table(["fact", "value"], rows)

    out += ["## Counts", ""]
    out += table(["case", "client waits for", "below it runs", "late", "empty wake-ups",
                  "event inside the poll", "underflows"],
                 [[case, client, background, v[case]["late"], v[case]["empty"],
                   v[case]["inside"], v[case]["underflows"]]
                  for case, client, background in CASES])
    out += ["Late: reported after a further frame event had come. Event inside the poll: it came "
            "while the client was already asking; its handler to client time counts as 0.", ""]
    if not rt1170:
        return "\n".join(out)

    out += ["## Delay after the frame event", "",
            "**The times count from the frame-done handler, not from the latch.** The offset "
            "between the two is the latch probe's result and is not in this log.", ""]
    for case, _, _ in CASES:
        rows = []
        for span in SPANS:
            s = v.get((case, span))
            if s is None:
                rows.append([span, MEANING[span]] + ["not visible"] * 3 + ["-"])
                continue
            rows.append([span, MEANING[span], us(s["ns_min"]), us(s["ns_median"]),
                         us(s["ns_max"]), "%d / %d / %d" % (s["min"], s["median"], s["max"])])
        out += ["### %s" % case, ""]
        out += table(["span", "from and to", "min us", "median us", "max us",
                      "cycles min / median / max"], rows)
    out += ["Medians of the parts need not add up; `%s` is added frame by frame. Counted from the "
            "frame-done flag, the delay is `%s` plus something between 0 and `%s`." %
            (SUM, SUM, BOUND), ""]

    # How far the event moves against the polling timer from frame to frame.
    step = v["poll", INTERVAL]["ns_median"] % p["ns"]
    step = min(step, p["ns"] - step)
    if step * h["frames"] < p["ns"]:
        out += ["**poll: the frame interval is so close to a multiple of the polling period that "
                "the event moved by only about %s us of %s us during the case.** The waits above "
                "are a part of the possible range." % (us(step * h["frames"]), us(p["ns"])), ""]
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
