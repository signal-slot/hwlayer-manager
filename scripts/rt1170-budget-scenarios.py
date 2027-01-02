#!/usr/bin/env python3
"""Latch-budget scenarios from console logs of the RT1170 apps.

Usage: rt1170-budget-scenarios.py [--blend LOG DATE]... [--producer LOG DATE]...
           [--engine LOG DATE]... [--frame LOG DATE]... [--latch LOG DATE]...
           [--vsync LOG DATE]... [--event-delay LOG DATE]...
           [--period-from vsync|latch] [--test-logs]

Prints the JSON that precomposition-budget.py reads. DATE is the day of that
run, YYYY-MM-DD. A term whose log is not given is "not measured". Which line
gives which term, and why, is in rt1170-budget-scenarios-README.md.
Exit 0: JSON printed; 1: a log or the set of logs is refused; 2: usage or read
error. Nothing goes to stdout unless the exit code is 0.
"""
import argparse
import datetime
import importlib.util
import json
import os
import re
import sys

PROG = "rt1170-budget-scenarios"
HERE = os.path.dirname(os.path.abspath(__file__))
APPS = ("blend", "producer", "engine", "frame", "latch", "vsync", "event-delay")
DISPLAY = ("latch", "vsync", "event-delay")  # the logs that give a frame period
NOT_MEASURED = "not measured"
# CONFIG_BOARD_TARGET of the cm7 build, with or without a board revision.
RT1170 = re.compile(r"mimxrt1170_evk(@[A-Za-z0-9.]+)?/mimxrt1176/cm7")
TEST_MARK = "TEST INPUT, NOT AN RT1170 RESULT: "
OUTPUT = "720x1280"  # the panel T and g belong to
OVERLAY = "360x640"  # the A1-A6 overlay on that output
# The event-delay case that gives d: the client sleeps until the frame-done
# handler wakes it, and no blend runs then, as in every scenario here.
DELAY_CASE = "woken"


class Refused(Exception):
    pass


def load(name):
    """Imports a report script by path, writing no bytecode next to it."""
    sys.dont_write_bytecode = True
    path = os.path.join(HERE, name + ".py")
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


blend_report = load("rt1170-blend-bench-report")
bench_report = load("rt1170-engine-producer-report")
frame_report = load("rt1170-frame-bench-report")
latch_report = load("rt1170-latch-report")
vsync_report = load("rt1170-vsync-report")
delay_report = load("rt1170-event-delay-report")
REPORT_ERRORS = tuple(m.Bad for m in (blend_report, bench_report, frame_report, latch_report,
                                      vsync_report, delay_report))


def note(text):
    print("%s: note: %s" % (PROG, text), file=sys.stderr)


# --- one reader per app: the run's "board", and what its terms need ---

def read_blend(data):
    run, *rest = blend_report.parse(data.decode("utf-8", "replace"))
    cases = blend_report.validate(run, *rest)
    return {"board": run["app"]["board"], "output": run["header"]["output"],
            "cases": {c["name"]: c for c in cases}}


def read_bench(app, data):
    run = bench_report.parse(data)
    found = bench_report.validate(run)
    if found != app:
        raise Refused("a %s-bench log, not a %s-bench log" % (found, app))
    run["board"] = bench_report.board_of(app, run)
    return run


def read_frame(data):
    run = frame_report.parse(data)
    frame_report.validate(run)
    run["board"] = frame_report.board_of(run)
    return run


def read_latch(data):
    run = latch_report.parse(data)
    latch_report.check(run)
    header, period = run["facts"]["header"], run["facts"]["period"]
    under = run["facts"].get("underflow")
    run.update(board=header["board"], output=header["output"], panel=header["panel"],
               period=int(period["tmed"]), off=int(period["off"]),
               intervals=int(period["frames"]),
               underflows=int(under["underflow"]) if under else 0)
    return run


def read_vsync(data):
    """T is the mean: where the interval alternates, the median is one of the two
    lengths. check() holds the mean against the VSYNC-PARITY line."""
    v = vsync_report.check(vsync_report.parse(data))
    header, cycles, means = v["header"], v["cycles"], v["parity"]
    off, notes = cycles["off"], []
    diff, limit = vsync_report.parity(v)
    if diff > limit:
        notes.append("even and odd frame intervals differ by %d ns; T is the mean, %d ns, and the "
                     "shorter ones have %d ns" % (diff, means["mean"],
                                                  min(means["even"], means["odd"])))
        # Where the median stands for its own parity and the mean of the other is
        # more than 1 % away, the far intervals of the other parity are due to the
        # alternation. The log does not give the parity of a far interval, so those
        # that the median's own parity can have count as well: each far interval on
        # one side moves that parity's mean by 1 % of the median / its count.
        median = vsync_report.scale(cycles["median"], 10**9, cycles["core_hz"])
        evens, odds = vsync_report.parity_counts(header["intervals"])
        (gap, own), (distance, other) = sorted(
            ((abs(median - means["even"]), evens), (abs(median - means["odd"]), odds)))
        if distance * 100 > median:
            off = min(off, abs(off - other) + own * gap * 100 // median)
    if off:
        notes.append("up to %d of %d frame intervals are far from the others; they move the mean, "
                     "which is T" % (off, header["intervals"]))
    return {"board": header["board"], "output": "%dx%d" % (header["width"], header["height"]),
            "panel": header["panel"], "period": means["mean"], "off": off,
            "intervals": header["intervals"], "underflows": v["counts"]["underflow"],
            "notes": notes}


def poll_moved(v):
    """(ns, period) if the event moved through only a part of the polling period
    during the case `poll`, else None. The condition of the report's warning,
    which the report does not print for an emulated log."""
    period = v["period"]["ns"]
    step = v["poll", delay_report.INTERVAL]["ns_median"] % period
    moved = min(step, period - step) * v["header"]["frames"]
    return (moved, period) if moved < period else None


def read_event_delay(data):
    v = delay_report.check(delay_report.parse(data))
    header, counts, notes = v["header"], v[DELAY_CASE], []
    part = poll_moved(v)
    if part:
        notes.append("case poll: the event moved by only %d of %d ns of the polling period, so "
                     "its waits cover a part of their range and their maximum is no bound; d does "
                     "not use them, it is of case %s" % (*part, DELAY_CASE))
    if counts["late"]:
        notes.append("case %s: late=%d, latches reported after a further frame event; their times "
                     "are in the maximum of d" % (DELAY_CASE, counts["late"]))
    if counts["underflows"]:
        notes.append("case %s: underflows=%d; the app's README distrusts a case with many"
                     % (DELAY_CASE, counts["underflows"]))
    return {"board": header["board"], "output": "%dx%d" % (header["w"], header["h"]),
            "period": v[DELAY_CASE, delay_report.INTERVAL]["ns_median"],
            "engine": v[DELAY_CASE, delay_report.SUM],
            "before": v[DELAY_CASE, delay_report.BOUND], "notes": notes}


READERS = {
    "blend": read_blend,
    "producer": lambda data: read_bench("producer", data),
    "engine": lambda data: read_bench("engine", data),
    "frame": read_frame,
    "latch": read_latch,
    "vsync": read_vsync,
    "event-delay": read_event_delay,
}


def check_set(logs, test):
    """logs: app -> {"date", "runs"}. Refuses logs that do not belong in one
    budget."""
    boards = {}
    for app, log in logs.items():
        for run in log["runs"]:
            board = run["board"]
            if board is None:
                raise Refused("%s: no line names the board" % run["path"])
            if not test and not RT1170.fullmatch(board):
                raise Refused("%s: board %s is not an RT1170 cm7" % (run["path"], board))
            boards.setdefault(board, run["path"])
            if app in DISPLAY and run["output"] != OUTPUT:
                raise Refused("%s: output %s, not %s" % (run["path"], run["output"], OUTPUT))
    if len(boards) > 1:
        raise Refused("logs of different boards: " +
                      ", ".join("%s (%s)" % b for b in boards.items()))
    display = [r for app in DISPLAY if app in logs for r in logs[app]["runs"]]
    # The event-delay log does not name its panel.
    if len({r["panel"] for r in display if "panel" in r}) > 1:
        raise Refused("latch and vsync logs of builds for different panels")
    periods = [r["period"] for r in display]
    if periods and (max(periods) - min(periods)) * 100 > min(periods):
        names = "latch, vsync and event-delay" if "event-delay" in logs else "latch and vsync"
        raise Refused("the frame periods in the %s logs differ by more than 1 %%: "
                      "%d to %d ns" % (names, min(periods), max(periods)))
    for run in display:
        for text in run.get("notes", ()):
            note("%s: %s" % (run["path"], text))
        if run.get("underflows"):
            note("%s: underflow_events=%d; the app's README distrusts a run with many"
                 % (run["path"], run["underflows"]))


# --- terms ---

def observed(lo, hi, date):
    span = {"value": lo} if lo == hi else {"min": lo, "max": hi}
    return dict(span, unit="ns", tag="observed", date=date)


def zero():
    """Only for a term that the given log's app holds in another term, or that
    is 0 by definition. Never for a log that was not given."""
    return {"value": 0, "unit": "ns", "tag": "inferred"}


def over_runs(log, pick):
    """The range from the lowest minimum to the highest maximum of all runs.
    pick(run) gives the lines whose times add up to the term."""
    if log is None:
        return NOT_MEASURED
    lows, highs = [], []
    for run in log["runs"]:
        lines = pick(run)
        lows.append(sum(int(f["nmin"]) for f in lines))
        highs.append(sum(int(f["nmax"]) for f in lines))
    return observed(min(lows), max(highs), log["date"])


def line_of(run, store, key):
    if key not in run[store]:
        raise Refused("%s: no line for %s" % (run["path"],
                                              key if isinstance(key, str) else " span ".join(key)))
    return run[store][key]


def period_term(log):
    if log is None:
        return NOT_MEASURED
    for run in log["runs"]:
        if run["off"] * 100 > run["intervals"]:
            raise Refused("%s: up to %d of %d frame intervals are far from the median, so no one "
                          "figure stands for T" % (run["path"], run["off"], run["intervals"]))
    periods = [run["period"] for run in log["runs"]]
    return observed(min(periods), max(periods), log["date"])


def latch_term(log):
    if log is None:
        return NOT_MEASURED
    lows, highs = [], []
    for run in log["runs"]:
        g, latency, last_pass = latch_report.window(run)
        if g is None:
            note("%s: no latch window (%s), so g is not measured" % (run["path"], latency))
            return NOT_MEASURED
        by, reason = latch_report.widened(run)
        if by is None:
            note("%s: no widened window (%s), so the lower end of g is 0" % (run["path"], reason))
            lows.append(0)
        else:
            lows.append(-(int(run["results"][last_pass]["first"]) + latency) - by)
        highs.append(g)
    if max(highs) <= 0:
        note("every write up to the frame-done event was taken at it: g is 0, inferred")
        return zero()
    return observed(max(min(lows), 0), max(highs), log["date"])


def delay_term(log, latch):
    """(d, its path and start for the scenario names). d starts at the point that
    g is measured back from: the README, "How d, g and T fit together"."""
    if log is None:
        return NOT_MEASURED, ""

    def missing(text):
        note("d is not measured: " + text)
        return NOT_MEASURED, ""

    if latch is None:
        return missing("no latch log (--latch), so where the latch lies against the frame-done "
                       "handler is not known")
    firsts, lasts, backs, flag = [], [], [], False
    for run in latch["runs"]:
        g, latency, last_pass = latch_report.window(run)
        if g is None:
            return missing("%s has no latch window (%s)" % (run["path"], latency))
        if "underflow" not in run["facts"]:
            return missing("%s has no store_ns_max, so the latest latch is not known" % run["path"])
        result = run["results"][last_pass]
        # Both against the handler; the interrupt latency is not needed.
        firsts.append(int(result["first"]) + int(run["facts"]["underflow"]["store"]))
        lasts.append(int(result["last"]))
        backs.append(g)
        flag = flag or latency is not None
    low = min(run["engine"]["ns_min"] for run in log["runs"])
    high = max(run["engine"]["ns_max"] for run in log["runs"])
    latest = max(firsts)
    if latest > low:
        return missing("the latch can come up to %d ns after the frame-done handler, and the "
                       "engine reported it after %d ns: that report may be before the latch. What "
                       "is missing is the delay of a backend that knows of the latch itself"
                       % (latest, low))
    if latest > 0:
        note("the latch can come up to %d ns after the frame-done handler; d holds only for a "
             "backend that looks for it when the client asks, not in the handler" % latest)
    path = "; d: client woken by the frame-done handler, counted from the %s"
    if max(backs) <= 0:  # g is 0: T and d start at the latch
        return ({"min": low - latest, "max": high - min(lasts), "unit": "ns", "tag": "inferred"},
                path % "latch")
    if not flag:  # g was measured back from the handler, so nothing comes before it
        return observed(low, high, log["date"]), path % "handler"
    high = max(run["engine"]["ns_max"] + run["before"]["ns_max"] for run in log["runs"])
    return observed(low, high, log["date"]), path % "frame-done flag"


def blend_term(log, kind):
    """The blend+sync case: blend and clean in one reading."""
    if log is None:
        return NOT_MEASURED
    runs = [r for r in log["runs"] if r["output"] == OUTPUT]
    if not runs:
        return NOT_MEASURED
    name = "%s-%s-blend+sync" % (OVERLAY, kind)
    cases = []
    for run in runs:
        case = line_of(run, "cases", name)
        if (case["path"], case["dst"], case["mem"][:2]) != (
                "blend+sync", OVERLAY, ("SDRAM", "SDRAM")):
            raise Refused("%s: case %s is not a %s blend+sync in SDRAM"
                          % (run["path"], name, OVERLAY))
        cases.append(case)
    return observed(min(c["min"] for c in cases), max(c["max"] for c in cases), log["date"])


def scenarios(logs, period_from, test):
    common = {"T": period_term(logs.get(period_from)), "g": latch_term(logs.get("latch"))}
    common["d"], delay_path = delay_term(logs.get("event-delay"), logs.get("latch"))
    blend, producer, engine, frame = (
        logs.get(a) for a in ("blend", "producer", "engine", "frame"))
    for run in blend["runs"] if blend else ():
        if run["output"] != OUTPUT:
            note("%s: a build for %s, which has no %s case; not used"
                 % (run["path"], run["output"], OVERLAY))

    def engine_span(span):
        """From the warm case's minimum to the cold case's maximum."""
        if engine is None:
            return NOT_MEASURED
        warm = over_runs(engine, lambda r: [
            line_of(r, "spans", ("composed-present", span))])
        cold = over_runs(engine, lambda r: [
            line_of(r, "spans", ("composed-present-cold", span))])
        ends = [t[k] for t in (warm, cold) for k in ("value", "min", "max") if k in t]
        return observed(min(ends), max(ends), engine["date"])

    def frame_spans(case, *spans):
        return over_runs(frame, lambda r: [line_of(r, "spans", (case, s)) for s in spans])

    out = []

    def add(name, terms):
        out.append({
            "name": "%sRT1170 cm7, %s; c without a real backend%s" % (
                TEST_MARK if test else "", name, delay_path),
            "producer": "released", "one_cpu": True, "terms": dict(common, **terms)})

    for kind in ("opaque", "premul"):
        case = "%s-%s+draw_clean" % (OVERLAY, kind)
        add("frame bench: %s %s on %s, gradient redraw" % (
            OVERLAY, {"premul": "premul100"}.get(kind, kind), OUTPUT), {
                "p": frame_spans(case, "draw", "draw_clean"),
                "e": frame_spans(case, "before_blend"),
                "m_pre": zero() if frame else NOT_MEASURED,
                "t_blend": frame_spans(case, "blend"),
                "m_post": frame_spans(case, "clean"),
                "c": frame_spans(case, "after_blend")})
    for op in ("fill", "gradient", "memcpy"):
        for kind in ("opaque", "premul100", "premul25"):
            t_blend = blend_term(blend, kind)
            held = NOT_MEASURED if t_blend == NOT_MEASURED else zero()
            add("separate benches: %s %s on %s, %s redraw, t_blend holds the clean" % (
                OVERLAY, kind, OUTPUT, op), {
                    "p": over_runs(producer, lambda r: [
                        line_of(r, "cases", "%s-%s-sdram-draw+clean" % (op, OUTPUT))]),
                    "e": engine_span("before_blend"),
                    "m_pre": held, "t_blend": t_blend, "m_post": held,
                    "c": engine_span("blend_to_commit")})
    return {"scenarios": out}


def main(argv):
    ap = argparse.ArgumentParser(
        prog=PROG + ".py", allow_abbrev=False,
        description="Latch-budget scenarios (JSON) from console logs of the RT1170 apps.")
    for app in APPS:
        ap.add_argument("--" + app, nargs=2, action="append", metavar=("LOG", "DATE"),
                        help="console log of the %s app and the day of that run, YYYY-MM-DD; "
                        "repeat for several runs of one day" % app)
    ap.add_argument("--period-from", choices=("vsync", "latch"), default="vsync",
                    help="the log that gives T (default: vsync)")
    ap.add_argument("--test-logs", action="store_true",
                    help="accept logs of other boards and mark every scenario name")
    args = ap.parse_args(argv)  # exits 2 on a usage error

    given = {app: getattr(args, app.replace("-", "_")) for app in APPS}
    given = {app: pairs for app, pairs in given.items() if pairs}
    for app, pairs in given.items():
        for pair in pairs:
            try:
                pair[1] = latch_report.date_arg(pair[1])
            except argparse.ArgumentTypeError as e:
                ap.error("--%s: %s" % (app, e))
    logs = {}
    try:
        for app, pairs in given.items():
            if len({date for _, date in pairs}) > 1:
                raise Refused("--%s: runs of different days; a term carries one date" % app)
            runs = []
            for path, _ in pairs:
                try:
                    with open(path, "rb") as f:
                        data = f.read()
                except OSError as e:
                    print("%s: %s" % (PROG, e), file=sys.stderr)
                    return 2
                try:
                    run = READERS[app](data)
                except REPORT_ERRORS + (Refused, ValueError) as e:
                    raise Refused("%s: %s" % (path, e))
                run["path"] = path
                runs.append(run)
            logs[app] = {"date": pairs[0][1], "runs": runs}
        check_set(logs, args.test_logs)
        result = scenarios(logs, args.period_from, args.test_logs)
    except Refused as e:
        print("%s: refused: %s" % (PROG, e), file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
