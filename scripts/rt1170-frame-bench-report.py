#!/usr/bin/env python3
"""Report tables from console logs of the RT1170 frame bench.

Usage: rt1170-frame-bench-report.py --date YYYY-MM-DD CONSOLE_LOG...

The logs are of tests/board/rt1170_frame_bench. Prints Markdown: the run facts,
one table per log with the whole frame and its spans per case and, with several
logs, the spread of the medians. See rt1170-frame-bench-report-README.md.
Exit 0: tables printed; 1: a log is refused (the reason goes to stderr, nothing
to stdout); 2: usage or read error.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-frame-bench-report"

# Anything before the first of these on a line (a Zephyr log prefix, serial
# noise) is dropped. Other lines are ignored.
KEYWORD = re.compile(
    r"FRAME-(?:INFO|BENCH|CHECK|CASE|SPAN|ERROR|DONE)\b|CLOCK ns_from=")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")

NAME = r"(?P<name>[A-Za-z0-9_.+-]+)"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
STATS = (r" cycles_min=(?P<cmin>[0-9]+) cycles_median=(?P<cmed>[0-9]+)"
         r" cycles_max=(?P<cmax>[0-9]+) ns_min=(?P<nmin>[0-9]+)"
         r" ns_median=(?P<nmed>[0-9]+) ns_max=(?P<nmax>[0-9]+)")

CLOCK = re.compile(
    r"CLOCK ns_from=(?P<source>m7_root|sys_clock_hw_cycles_per_sec) "
    r"hz=(?P<hz>[1-9][0-9]*)(?: .*)?$")
APP = re.compile(
    r"FRAME-INFO app=rt1170_frame_bench board=(?P<board>" + WORD + r") "
    r"iterations=(?P<iterations>[0-9]+) warmup=[0-9]+$")
HEADER = re.compile(
    r"FRAME-BENCH v1 soc=" + WORD + r" output=[0-9]+x[0-9]+ iterations=(?P<iterations>[0-9]+)$")
CHECK = re.compile(
    r"FRAME-CHECK case=" + NAME + r" (?P<result>ok|fail) inside=[0-9]+ inside_bad=[0-9]+"
    r" outside=[0-9]+ outside_bad=[0-9]+$")
CASE = re.compile(r"FRAME-CASE case=" + NAME + STATS + r"$")
SPAN = re.compile(
    r"FRAME-SPAN case=" + NAME + r" span=(?P<span>[A-Za-z0-9_.+-]+)" + STATS + r"$")
DONE = re.compile(r"FRAME-DONE status=(?P<status>ok|fail) cases=(?P<cases>[0-9]+) errors=[0-9]+$")

# The FRAME-SPAN lines the app prints after each FRAME-CASE (cases[],
# span_name[] and span_used() in its src/main.c). No line of the log counts
# them, so a lost one shows only against this table; the self-test compares it
# with the source.
_BLENDED = ("draw", "before_blend", "blend", "clean", "after_blend", "rest")
_PLAIN = ("draw", "engine", "rest")
_BLENDED_CLEAN = ("draw", "draw_clean") + _BLENDED[1:]
_PLAIN_CLEAN = ("draw", "draw_clean") + _PLAIN[1:]
SPANS_OF_CASE = {
    "360x640-opaque": _BLENDED,
    "360x640-premul": _BLENDED,
    "64x64-opaque": _BLENDED,
    "64x64-premul": _BLENDED,
    "no-overlay": _PLAIN,
    "360x640-opaque+draw_clean": _BLENDED_CLEAN,
    "360x640-premul+draw_clean": _BLENDED_CLEAN,
    "64x64-opaque+draw_clean": _BLENDED_CLEAN,
    "64x64-premul+draw_clean": _BLENDED_CLEAN,
    "no-overlay+draw_clean": _PLAIN_CLEAN,
}


class Bad(Exception):
    pass


def match(regex, line, where):
    m = regex.match(line)
    if not m:
        raise Bad("%s: malformed line: %r" % (where, line))
    return m.groupdict()


def once(store, key, value, what, where):
    if key in store:
        raise Bad("%s: second %s (more than one run in the log?)" % (where, what))
    store[key] = value


def parse(data):
    """The lines of one run, as a dict."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    run = {"facts": {}, "cases": {}, "spans": {}, "checks": {}, "errors": []}
    facts = run["facts"]
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw).rstrip()
        found = KEYWORD.search(line)
        if not found:
            continue
        line = line[found.start():]
        key = found.group(0)
        where = "line %d" % no
        if key == "CLOCK ns_from=":
            once(facts, "clock", match(CLOCK, line, where), "CLOCK ns_from line", where)
        elif key == "FRAME-ERROR":
            run["errors"].append(line)
        elif key == "FRAME-DONE":
            once(facts, "done", match(DONE, line, where), "FRAME-DONE line", where)
        elif key == "FRAME-BENCH":
            once(facts, "header", match(HEADER, line, where), "FRAME-BENCH line", where)
        elif key == "FRAME-INFO":
            if line.startswith("FRAME-INFO app="):
                once(facts, "app", match(APP, line, where), "app line", where)
        elif key == "FRAME-CHECK":
            f = match(CHECK, line, where)
            if f["result"] == "fail":
                run["errors"].append(line)
            once(run["checks"], f["name"], f, "FRAME-CHECK of case " + f["name"], where)
        elif key == "FRAME-CASE":
            f = match(CASE, line, where)
            once(run["cases"], f["name"], f, "FRAME-CASE " + f["name"], where)
        else:
            f = match(SPAN, line, where)
            once(run["spans"], (f["name"], f["span"]), f,
                 "FRAME-SPAN %s of case %s" % (f["span"], f["name"]), where)
    return run


def validate(run):
    """Refuses a run that is not complete and good."""
    facts, cases, spans = run["facts"], run["cases"], run["spans"]
    shown = "".join("\n  " + e for e in run["errors"])
    if "done" not in facts:
        raise Bad("no FRAME-DONE line: the run did not finish or the capture was cut" + shown)
    if facts["done"]["status"] != "ok":
        raise Bad("FRAME-DONE status=%s, not ok%s" % (facts["done"]["status"], shown))
    if run["errors"]:
        raise Bad("FRAME-ERROR line or failed FRAME-CHECK:" + shown)
    if "header" not in facts:
        raise Bad("no FRAME-BENCH v1 header line")
    if int(facts["done"]["cases"]) != len(cases):
        raise Bad("FRAME-DONE cases=%s but %d case lines" % (facts["done"]["cases"], len(cases)))
    if not cases:
        raise Bad("no case lines")
    for name in cases:
        if name not in run["checks"]:
            raise Bad("case %s has no FRAME-CHECK line" % name)
        if name not in SPANS_OF_CASE:
            raise Bad("case %s is not one of the app's: its FRAME-SPAN lines cannot be checked"
                      % name)
        lost = [s for s in SPANS_OF_CASE[name] if (name, s) not in spans]
        if lost:
            raise Bad("case %s: no FRAME-SPAN line for span %s (lost from the log?)"
                      % (name, ", ".join(lost)))
    for name, span in spans:
        if name not in cases:
            raise Bad("FRAME-SPAN %s has no FRAME-CASE %s" % (span, name))
    for key, f in list(cases.items()) + list(spans.items()):
        label = key if isinstance(key, str) else "%s span %s" % key
        if int(f["cmin"]) == 0 or int(f["nmin"]) == 0:
            raise Bad("case %s: minimum of 0, the cycle counter had stopped" % label)
        for unit in ("c", "n"):
            lo, med, hi = (int(f[unit + k]) for k in ("min", "med", "max"))
            if not lo <= med <= hi:
                raise Bad("case %s needs min <= median <= max" % label)


def cross_check(run):
    """The figures that a second figure of the log gives: a digit lost on the
    console makes the two differ. Only main() calls this: the tools that load
    parse() and validate() have made-up logs that do not keep these relations."""
    facts, cases, spans = run["facts"], run["cases"], run["spans"]
    if "clock" not in facts:
        raise Bad("no CLOCK ns_from= line")
    hz = int(facts["clock"]["hz"])
    app_line = facts.get("app")
    if app_line and app_line["iterations"] != facts["header"]["iterations"]:
        raise Bad("iterations differ between FRAME-INFO app= and FRAME-BENCH")
    for key, f in list(cases.items()) + list(spans.items()):
        label = key if isinstance(key, str) else "%s span %s" % key
        for k in ("min", "med", "max"):
            # cycles_to_ns() of the app.
            if (int(f["c" + k]) * 10**9 + hz // 2) // hz != int(f["n" + k]):
                raise Bad("case %s: ns and cycles do not agree at %d Hz" % (label, hz))


# Titles name the RT1170 only for a board of this name.
RT1170_BOARD = "mimxrt1170_evk"


def title_of(bench, boards):
    """The bench's name for the titles of tables that cover logs of these
    boards (None: the log does not name one)."""
    other = [b for b in dict.fromkeys(boards)
             if b is not None and not b.startswith(RT1170_BOARD)]
    if other:
        return "%s (%s an RT1170 run: board %s)" % (
            bench, "not" if all(b in other for b in boards) else "not every log is",
            ", ".join(other))
    if None in boards:
        return "%s (board not in the log)" % bench
    return "RT1170 %s" % bench


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out.extend("| " + " | ".join(str(v) for v in row) + " |" for row in rows)
    return out


def cell(text):
    """A file name as a Markdown cell."""
    text = text.encode("utf-8", "replace").decode("utf-8")
    return re.sub(r"[\r\n]", " ", text).replace("|", "\\|").replace("`", "'")


def rows_of(run):
    """(case, span) -> line fields, each case (span -) followed by its spans."""
    rows = {}
    for name, f in run["cases"].items():
        rows[(name, "-")] = f
        rows.update((k, v) for k, v in run["spans"].items() if k[0] == name)
    return rows


def board_of(run):
    """The board the log names, or None."""
    return run["facts"].get("app", {}).get("board")


def report(logs, date):
    """logs is a list of (label, run)."""
    title = title_of("frame-bench", [board_of(run) for _, run in logs])
    out = ["Table: %s run facts, run of %s (date given by the caller; the "
           "logs carry none)." % (title, date), ""]
    facts_rows = []
    for label, run in logs:
        facts = run["facts"]
        clock = facts.get("clock")
        facts_rows.append((
            label, board_of(run) or "not in the log",
            facts["header"]["iterations"],
            "%s Hz, from %s" % (clock["hz"], clock["source"]),
            facts["done"]["cases"]))
    out += table(["log", "board", "iterations", "core clock used for ns", "cases"], facts_rows)

    for label, run in logs:
        out += ["", "Table: %s time per case, %s, log %s. span - is the "
                "whole frame. share = the span's median in percent of the case's median "
                "frame." % (title_of("frame-bench", [board_of(run)]), date, label), ""]
        body = []
        for (name, span), f in rows_of(run).items():
            if span == "-":
                body.append((name, span, f["nmin"], f["nmed"], f["nmax"], "-"))
            else:
                frame = int(run["cases"][name]["nmed"])
                body.append((name, span, "-", f["nmed"], "-",
                             "%.1f %%" % (100 * int(f["nmed"]) / frame)))
        out += table(["case", "span", "min ns", "median ns", "max ns", "share"], body)
        out += ["", "Medians of the spans need not add up to the median frame."]

    if len(logs) > 1:
        out += ["", "Table: %s spread of the medians over %d logs, %s. span - "
                "is the whole frame. spread = highest - lowest median; %% is of the lowest."
                % (title, len(logs), date), ""]
        medians = {}
        for _, run in logs:
            for key, f in rows_of(run).items():
                medians.setdefault(key, []).append(int(f["nmed"]))
        body = []
        for (name, span), values in medians.items():
            lo, hi = min(values), max(values)
            body.append((name, span, len(values), lo, hi, hi - lo,
                         "%.1f %%" % (100 * (hi - lo) / lo)))
        out += table(["case", "span", "logs", "lowest median ns", "highest median ns",
                      "spread ns", "spread"], body)
    return "\n".join(out)


def date_arg(text):
    try:
        if re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", text):
            return datetime.date.fromisoformat(text).isoformat()
    except ValueError:
        pass
    raise argparse.ArgumentTypeError("not a date YYYY-MM-DD: %r" % text)


def main(argv):
    ap = argparse.ArgumentParser(
        prog=PROG + ".py", allow_abbrev=False,
        description="Report tables from RT1170 frame-bench logs.")
    ap.add_argument("--date", required=True, type=date_arg, metavar="YYYY-MM-DD",
                    help="date of the run, for the captions")
    ap.add_argument("logs", metavar="CONSOLE_LOG", nargs="+")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    logs = []
    for path in args.logs:
        try:
            with open(path, "rb") as f:
                data = f.read()
        except OSError as e:
            print("%s: %s" % (PROG, e), file=sys.stderr)
            return 2
        try:
            run = parse(data)
            validate(run)
            cross_check(run)
        except Bad as e:
            print("%s: %s: %s" % (PROG, path, e), file=sys.stderr)
            return 1
        logs.append((cell(os.path.basename(path)), run))
    print(report(logs, args.date))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
