#!/usr/bin/env python3
"""Latch window from console logs of the RT1170 latch probe.

Usage: rt1170-latch-report.py --date YYYY-MM-DD CONSOLE_LOG...

The logs are of tests/board/rt1170_latch_probe. Prints Markdown: the run facts,
the set-up lines if the log has them, the frame period, the write offsets with
their counts, the result lines, the latch window g, with several logs also its
spread, and the window between the two result writes, as printed and widened. See rt1170-latch-report-README.md. Exit 0: report printed; 1: a log is refused (the
reason goes to stderr, nothing to stdout); 2: usage or read error.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-latch-report"

# Anything before the first of these on a line (a Zephyr log prefix, serial
# noise) is dropped. Other lines are ignored.
KEYWORD = re.compile(
    r"LATCH-(?:PROBE|SETUP|CAL|TRIAL|OFFSET|RESULT|INFO|ERROR|DONE)\b")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")

INT = r"-?[0-9]+"
NUM = r"[0-9]+"
O_LINES = r"-?[0-9]+\.[0-9]{3}"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
CLASSES = ("next", "later", "never", "mixed", "bad")

HEADER = re.compile(
    r"LATCH-PROBE v1 board=(?P<board>" + WORD + r") panel=(?P<panel>" + WORD +
    r") output=(?P<output>[0-9]+x[0-9]+) vtotal=(?P<vtotal>" + NUM +
    r") coarse=(?P<coarse>[0-9]+x[0-9]+) fine=(?P<fine>[0-9]+x[0-9]+)$")
CORE = re.compile(
    r"LATCH-INFO core_hz=(?P<core_hz>" + NUM + r") sys_clock_hw_cycles_per_sec=" + NUM +
    r" lcdif_root_hz=" + NUM + r"$")
UNDERFLOW = re.compile(
    r"LATCH-INFO underflow_events=(?P<underflow>" + NUM + r") store_ns_max=(?P<store>" +
    INT + r")$")
SETUP_WRITE = re.compile(
    r"LATCH-SETUP write=(?P<i>[1-3]) buf=(?P<buf>[AB]) ns=(?P<ns>" + NUM + r")$")
SETUP_FLAGS = re.compile(
    r"LATCH-SETUP flags wait_ms=(?P<wait>" + NUM + r") ctrl1=0x[0-9a-f]{8}" +
    "".join(r" %s=(?P<%s>[01])" % (f, f) for f in
            ("frame_done", "frame_done_en", "vsync", "vsync_en", "underflow",
             "underflow_en")) + r"$")
PERIOD = re.compile(
    r"LATCH-CAL frames=(?P<frames>" + NUM + r") t_ns_min=(?P<tmin>" + NUM +
    r") t_ns_median=(?P<tmed>" + NUM + r") t_ns_max=(?P<tmax>" + NUM +
    r") off_by_a_line=(?P<off>" + NUM + r") line_ns=(?P<line>" + NUM + r")$")
LATENCY = re.compile(
    r"LATCH-CAL irq_latency_ns=(?:(?P<ns>" + INT + r")|unavailable \(.*\))$")
# Longest interval between two polls of the flag. Never 0: a poll takes time.
POLL_GAP = re.compile(r"LATCH-CAL poll_gap_ns_max=(?P<ns>[1-9][0-9]*)$")
TRIAL = re.compile(
    r"LATCH-TRIAL pass=(?P<p>[12]) o_lines=(?P<o>" + O_LINES + r") rep=(?P<rep>" + NUM +
    r") w_ns=(?P<w>" + INT + r") cur_lo_ns=" + INT + r" cur_hi_ns=(?:" + INT +
    r"|none) cur=(?P<cur>[AB?]{3}) crc=(?P<crc>[AB?]{3}) "
    r"class=(?P<cls>next|later|never|mixed|bad)$")
OFFSET = re.compile(
    r"LATCH-OFFSET pass=(?P<p>[12]) o_lines=(?P<o>" + O_LINES + r") n=(?P<n>" + NUM +
    r")" + "".join(r" %s=(?P<%s>[0-9]+)" % (c, c) for c in CLASSES) +
    r" disagree=(?P<disagree>" + NUM + r") cur_f1_b=(?P<cur_f1_b>" + NUM +
    r") w_ns_min=(?P<w_ns_min>" + INT + r") w_ns_max=(?P<w_ns_max>" + INT + r")$")
RESULT = re.compile(
    r"LATCH-RESULT pass=(?P<p>[12]) (?:"
    r"last_all_next_w_ns=(?P<last>" + INT + r") first_no_next_w_ns=(?P<first>" + INT +
    r") monotonic=1|none reason=(?P<reason>[A-Za-z0-9_]+) monotonic=[01])$")
DONE = re.compile(r"LATCH-DONE status=(?P<status>ok|fail)$")


class Bad(Exception):
    pass


def match(regex, line, where):
    m = regex.match(line)
    if not m:
        raise Bad("%s: malformed line: %r" % (where, line))
    return m.groupdict()


def once(store, key, value, where, what):
    if key in store:
        raise Bad("%s: second %s (more than one run in the log?)" % (where, what))
    store[key] = value


def parse(data):
    """The lines of one run, as a dict."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    facts, offsets, results, trials, errors = {}, {}, {}, {}, []
    writes = {}
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw)
        found = KEYWORD.search(line)
        if not found:
            continue
        line = TRAILING.sub("", line[found.start():])
        key = found.group(0)
        where = "line %d" % no
        if key == "LATCH-PROBE":
            once(facts, "header", match(HEADER, line, where), where, "header line")
        elif key == "LATCH-DONE":
            once(facts, "done", match(DONE, line, where), where, "LATCH-DONE line")
        elif key == "LATCH-ERROR":
            errors.append(line)
        elif key == "LATCH-INFO":
            if line.startswith("LATCH-INFO core_hz="):
                once(facts, "core", match(CORE, line, where), where, "core_hz line")
            elif line.startswith("LATCH-INFO underflow_events="):
                once(facts, "underflow", match(UNDERFLOW, line, where), where,
                     "underflow_events line")
        elif key == "LATCH-SETUP":
            if line.startswith("LATCH-SETUP write="):
                f = match(SETUP_WRITE, line, where)
                once(writes, int(f["i"]), f, where, "LATCH-SETUP write=%s" % f["i"])
            else:
                once(facts, "flags", match(SETUP_FLAGS, line, where), where,
                     "LATCH-SETUP flags line")
        elif key == "LATCH-CAL":
            if line.startswith("LATCH-CAL frames="):
                once(facts, "period", match(PERIOD, line, where), where, "frame period line")
            elif line.startswith("LATCH-CAL irq_latency_ns="):
                once(facts, "latency", match(LATENCY, line, where), where,
                     "irq_latency_ns line")
            elif line.startswith("LATCH-CAL poll_gap_ns_max="):
                once(facts, "poll_gap", match(POLL_GAP, line, where), where,
                     "poll_gap_ns_max line")
        elif key == "LATCH-TRIAL":
            f = match(TRIAL, line, where)
            once(trials, (int(f["p"]), f["o"], int(f["rep"])), f, where,
                 "trial pass=%s o_lines=%s rep=%s" % (f["p"], f["o"], f["rep"]))
        elif key == "LATCH-OFFSET":
            f = match(OFFSET, line, where)
            once(offsets, (int(f["p"]), f["o"]), f, where,
                 "LATCH-OFFSET pass=%s o_lines=%s" % (f["p"], f["o"]))
        elif key == "LATCH-RESULT":
            f = match(RESULT, line, where)
            once(results, int(f["p"]), f, where, "LATCH-RESULT pass=%s" % f["p"])
    return {"facts": facts, "offsets": offsets, "results": results,
            "trials": trials, "errors": errors, "writes": writes}


def expected_result(rows):
    """The app's print_result() on the LATCH-OFFSET lines of one pass:
    (last_all_next_w_ns, first_no_next_w_ns) or a reason."""
    last = first = None
    monotonic = True
    for i, r in enumerate(rows):
        if int(r["next"]) == int(r["n"]):
            monotonic = monotonic and (i == 0 or last == i - 1)
            last = i
        elif int(r["next"]) == 0:
            first = i if first is None else first
        else:
            monotonic = monotonic and first is None
    if any(int(r["bad"]) for r in rows):
        return "bad_trials"
    if not monotonic:
        return "not_monotonic"
    if last is None:
        return "no_offset_all_next"
    if first is None:
        return "no_offset_without_next"
    pair = (int(rows[last]["w_ns_max"]), int(rows[first]["w_ns_min"]))
    return "write_times_overlap" if pair[0] >= pair[1] else pair


def check_trials(run):
    """Recomputes every LATCH-OFFSET line from the trial lines."""
    groups = {}
    for (p, o, rep), t in run["trials"].items():
        if (p, o) not in run["offsets"]:
            raise Bad("trials of pass=%d o_lines=%s have no LATCH-OFFSET line" % (p, o))
        groups.setdefault((p, o), {})[rep] = t
    for (p, o), row in run["offsets"].items():
        group = groups.get((p, o), {})
        where = "pass=%d o_lines=%s" % (p, o)
        if sorted(group) != list(range(int(row["n"]))):
            raise Bad("%s: %d trial lines, not rep 0 to n-1 with n=%s" %
                      (where, len(group), row["n"]))
        ts = group.values()
        got = {c: sum(t["cls"] == c for t in ts) for c in CLASSES}
        got["disagree"] = sum(
            any(c == "B" and r == "A" for c, r in zip(t["cur"], t["crc"])) for t in ts)
        got["cur_f1_b"] = sum(t["cur"][0] == "B" for t in ts)
        got["w_ns_min"] = min(int(t["w"]) for t in ts)
        got["w_ns_max"] = max(int(t["w"]) for t in ts)
        for name, value in got.items():
            if value != int(row[name]):
                raise Bad("%s: the trials give %s=%d, the LATCH-OFFSET line says %s" %
                          (where, name, value, row[name]))


def check(run):
    facts = run["facts"]
    if "done" not in facts:
        raise Bad("no LATCH-DONE line (cut log?)")
    if facts["done"]["status"] != "ok":
        reason = "; ".join(run["errors"]) or "no LATCH-ERROR line"
        raise Bad("LATCH-DONE status=%s: %s" % (facts["done"]["status"], reason))
    if run["errors"]:
        raise Bad("LATCH-ERROR line in a run with status=ok: %s" % run["errors"][0])
    for key, what in (("header", "LATCH-PROBE header"), ("period", "LATCH-CAL frames="),
                      ("latency", "LATCH-CAL irq_latency_ns=")):
        if key not in facts:
            raise Bad("no %s line" % what)
    if "poll_gap" in facts and facts["latency"]["ns"] is None:
        raise Bad("poll_gap_ns_max without an irq_latency_ns figure")
    # Logs from before the set-up lines existed have none of them.
    if (run["writes"] or "flags" in facts) and (
            sorted(run["writes"]) != [1, 2, 3] or "flags" not in facts):
        raise Bad("LATCH-SETUP lines are missing: not writes 1 to 3 and the flags")
    results = run["results"]
    if 1 not in results:
        raise Bad("no LATCH-RESULT pass=1 line")
    found = results[1]["reason"] is None
    if found != (2 in results):
        raise Bad("LATCH-RESULT pass=2 is %s, but pass 1 %s" %
                  (("missing", "has a result") if found else ("present", "has none")))
    for p in (1, 2):
        rows = [r for (q, _), r in run["offsets"].items() if q == p]
        if p not in results:
            if rows:
                raise Bad("LATCH-OFFSET pass=%d lines without its LATCH-RESULT" % p)
            continue
        name = "coarse" if p == 1 else "fine"
        count, repeats = map(int, facts["header"][name].split("x"))
        if len(rows) != count or any(int(r["n"]) != repeats for r in rows):
            raise Bad("pass=%d: the header says %s=%s, the LATCH-OFFSET lines differ "
                      "(%d lines)" % (p, name, facts["header"][name], len(rows)))
        r = results[p]
        said = r["reason"] or (int(r["last"]), int(r["first"]))
        if said != expected_result(rows):
            raise Bad("LATCH-RESULT pass=%d does not follow from its LATCH-OFFSET lines" % p)
    if run["trials"]:
        check_trials(run)


def window(run):
    """(g_ns, latency_ns or None, pass) or (None, reason, pass). The finest pass
    that ran decides."""
    p = max(run["results"])
    r = run["results"][p]
    if r["reason"]:
        return None, r["reason"], p
    latency = run["facts"]["latency"]["ns"]
    if latency is None:
        return -int(r["last"]), None, p
    return -(int(r["last"]) + int(latency)), int(latency), p


def widened(run):
    """(how far the near end of the window moves, None) or (None, reason).
    The write that missed came up to these two delays later than w_ns +
    irq_latency_ns says: the store comes after w_ns, and the poll that gave
    irq_latency_ns saw the flag late. Both move it towards the event and past it,
    so the end given by first_no_next_w_ns moves down."""
    facts = run["facts"]
    if facts["latency"]["ns"] is None:
        return None, "irq_latency_ns is unavailable"
    if "poll_gap" not in facts:
        return None, "no poll_gap_ns_max line in the log"
    if "underflow" not in facts:
        return None, "no store_ns_max in the log"
    return int(facts["poll_gap"]["ns"]) + int(facts["underflow"]["store"]), None


def flag_reading(f):
    """Does the frame-done flag set while its interrupt is off? As the app's
    README, "The set-up lines"."""
    if f["frame_done_en"] == "1":
        return "not settled (interrupt on)"
    if f["frame_done"] == "1":
        return "yes"
    if f["underflow_en"] == "0":
        return "not settled (an underflow was handled)"
    return "no"


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return out + [""]


def report(date, names, runs):
    out = ["# RT1170 eLCDIF latch probe, %s" % date, ""]
    out += ["## Run facts", ""]
    rows = []
    for name, run in zip(names, runs):
        f = run["facts"]
        h = f["header"]
        under = f.get("underflow", {})
        rows.append([name, h["board"], h["panel"], h["output"], h["vtotal"],
                     f.get("core", {}).get("core_hz", "not in the log"),
                     under.get("underflow", "not in the log"),
                     under.get("store", "not in the log"),
                     "checked against the trials" if run["trials"]
                     else "not checked (no trial lines)"])
    out += table(["log", "board", "panel", "output", "vtotal", "core Hz", "underflows",
                  "store max ns", "counts"], rows)
    setup = [(n, r["writes"], r["facts"]["flags"]) for n, r in zip(names, runs) if r["writes"]]
    if setup:
        out += ["## Set-up", "",
                "Time of each set-up display_write, then the interrupt flags (enables) some "
                "frames after the last one. Write 1 starts at any point of a frame; write 2 or "
                "3 much shorter than a frame period returned early.", ""]
        out += table(["log", "write 1 ns", "write 2 ns", "write 3 ns", "wait ms",
                      "frame done", "vsync", "underflow", "frame done sets while off"],
                     [[n] + [w[i]["ns"] for i in (1, 2, 3)] + [f["wait"]] +
                      ["%s (%s)" % (f[k], f[k + "_en"])
                       for k in ("frame_done", "vsync", "underflow")] + [flag_reading(f)]
                      for n, w, f in setup])
    out += ["## Frame period", "", "The period is the median.", ""]
    out += table(["log", "frames", "period ns", "min ns", "max ns", "off by a line", "line ns"],
                 [[n] + [r["facts"]["period"][k]
                         for k in ("frames", "tmed", "tmin", "tmax", "off", "line")]
                  for n, r in zip(names, runs)])
    out += ["## Write offsets", "",
            "Write times are relative to the frame-done callback, negative before it.", ""]
    for name, run in zip(names, runs):
        out += ["### " + name, ""]
        if not run["trials"]:
            out += ["Counts not checked: the log has no trial lines.", ""]
        out += table(["pass", "offset lines", "write ns min", "write ns max", "n",
                      "next boundary", "one later", "never", "mixed", "disagree"],
                     [[p, o, r["w_ns_min"], r["w_ns_max"], r["n"], r["next"], r["later"],
                       r["never"], r["mixed"], r["disagree"]]
                      for (p, o), r in run["offsets"].items()])
    out += ["## Result lines", ""]
    rows = []
    for name, run in zip(names, runs):
        for p, r in sorted(run["results"].items()):
            if r["reason"]:
                rows.append([name, p, "-", "-", "none: " + r["reason"]])
            else:
                rows.append([name, p, r["last"], r["first"], "-"])
    out += table(["log", "pass", "last all-next write ns", "first no-next write ns", "no figure"],
                 rows)
    out += ["## Latch window g", "",
            "g = -(last all-next write + interrupt latency): how long before the "
            "frame-done event the latest write was that was taken at that boundary every "
            "time. Negative: after the event. The finest pass that ran decides.", ""]
    rows = []
    spreads = {True: [], False: []}
    for name, run in zip(names, runs):
        g, latency, p = window(run)
        if g is None:
            rows.append([name, p, "-", "-", "no figure: " + latency])
            continue
        corrected = latency is not None
        spreads[corrected].append(g)
        rows.append([name, p, g, latency if corrected else "unavailable",
                     "the frame-done event" if corrected
                     else "relative to the callback (latency not subtracted)"])
    out += table(["log", "pass", "g ns", "irq latency ns", "measured from"], rows)
    if len(runs) > 1:
        out += ["## Spread of g", ""]
        rows = []
        for corrected, label in ((True, "the frame-done event"), (False, "the callback")):
            values = spreads[corrected]
            if values:
                rows.append([label, "%d of %d" % (len(values), len(runs)), min(values),
                             max(values), max(values) - min(values)])
        if rows:
            out += table(["measured from", "logs", "lowest g ns", "highest g ns",
                          "difference ns"], rows)
        else:
            out += ["No log gives a figure.", ""]
    out += ["## Window of the latch point", "",
            "In ns before the frame-done event (before the callback without an irq "
            "latency), negative after it. From the earliest write of the first offset that "
            "was never taken at that boundary to g. Widened: the first end moved down by the "
            "longest poll interval plus the longest store, which the times do not "
            "contain. g stays: both would only make it smaller.", ""]
    rows = []
    for name, run in zip(names, runs):
        g, latency, p = window(run)
        if g is None:
            rows.append([name, p, "-", "-", "-", "-", "no figure: " + latency])
            continue
        near = -(int(run["results"][p]["first"]) + (latency or 0))
        by, reason = widened(run)
        facts = run["facts"]
        rows.append([name, p, "%d to %d" % (near, g),
                     facts.get("poll_gap", {}).get("ns", "-"),
                     facts.get("underflow", {}).get("store", "-"),
                     "none" if by is None else "%d to %d" % (near - by, g), reason or "-"])
    out += table(["log", "pass", "window ns", "poll interval max ns", "store max ns",
                  "widened window ns", "why none"], rows)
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
    ap.add_argument("logs", nargs="+", metavar="CONSOLE_LOG")
    args = ap.parse_args(argv)
    names, runs = [], []
    for path in args.logs:
        try:
            with open(path, "rb") as f:
                data = f.read()
        except OSError as e:
            print("%s: %s" % (PROG, e), file=sys.stderr)
            return 2
        try:
            run = parse(data)
            check(run)
        except Bad as e:
            print("%s: %s: refused: %s" % (PROG, path, e), file=sys.stderr)
            return 1
        names.append(os.path.basename(path).replace("|", "\\|"))
        runs.append(run)
    sys.stdout.write(report(args.date, names, runs))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
