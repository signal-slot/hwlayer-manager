#!/usr/bin/env python3
"""Report tables from console logs of the RT1170 engine or producer bench.

Usage: rt1170-engine-producer-report.py --date YYYY-MM-DD CONSOLE_LOG...

The logs are of one app, tests/board/rt1170_engine_bench or
tests/board/rt1170_producer_bench, recognised from its header line. Prints
Markdown: the run facts, one table of timings per log and, with several logs,
the spread of the medians per case. See
rt1170-engine-producer-report-README.md. Exit 0: tables printed; 1: a log is
refused (the reason goes to stderr, nothing to stdout); 2: usage or read error.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-engine-producer-report"

# Anything before the first of these on a line (a Zephyr log prefix, serial
# noise) is dropped. Other lines are ignored.
KEYWORD = re.compile(
    r"(?:ENGINE-(?:INFO|BENCH|CASE|SPAN|ERROR|DONE)|"
    r"PRODUCER-(?:BENCH|CASE|CHECK|RESULT|ERROR|DONE))\b|CLOCK ns_from=")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")

NAME = r"(?P<name>[A-Za-z0-9_.+-]+)"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
DIM = r"[1-9][0-9]*x[1-9][0-9]*"
STATS = (r" cycles_min=(?P<cmin>[0-9]+) cycles_median=(?P<cmed>[0-9]+)"
         r" cycles_max=(?P<cmax>[0-9]+) ns_min=(?P<nmin>[0-9]+)"
         r" ns_median=(?P<nmed>[0-9]+) ns_max=(?P<nmax>[0-9]+)")

CLOCK = re.compile(
    r"CLOCK ns_from=(?P<source>m7_root|sys_clock_hw_cycles_per_sec) "
    r"hz=(?P<hz>[1-9][0-9]*)(?: .*)?$")
ENGINE_APP = re.compile(
    r"ENGINE-INFO app=rt1170_engine_bench board=(?P<board>" + WORD + r") "
    r"iterations=(?P<iterations>[0-9]+) warmup=[0-9]+$")
ENGINE_END = re.compile(
    r"ENGINE-INFO at=end uptime_ms=[0-9]+ main_stack_size=(?P<size>[0-9]+) "
    r"main_stack_unused=(?P<unused>[0-9]+)$")
ENGINE_HEADER = re.compile(
    r"ENGINE-BENCH v1 soc=" + WORD + r" output=" + DIM + r" overlay=" + DIM +
    r" iterations=(?P<iterations>[0-9]+)$")
ENGINE_CASE = re.compile(r"ENGINE-CASE case=" + NAME + STATS + r"$")
ENGINE_SPAN = re.compile(
    r"ENGINE-SPAN case=" + NAME + r" span=(?P<span>[A-Za-z0-9_.+-]+)" + STATS + r"$")
PRODUCER_HEADER = re.compile(
    r"PRODUCER-BENCH v1 board=(?P<board>" + WORD + r") iterations=(?P<iterations>[0-9]+)$")
PRODUCER_CASE = re.compile(
    r"PRODUCER-CASE case=" + NAME + r" op=(?P<op>" + WORD + r") path=(?P<path>" + WORD +
    r") size=(?P<size>" + DIM + r") bytes=[0-9]+ dst=(?P<dst>" + WORD +
    r") src=(?P<src>" + WORD + r")$")
PRODUCER_CHECK = re.compile(
    r"PRODUCER-CHECK case=" + NAME + r" (?P<result>ok|fail) "
    r"sum=0x[0-9a-fA-F]+ want=0x[0-9a-fA-F]+$")
PRODUCER_RESULT = re.compile(
    r"PRODUCER-RESULT case=" + NAME + STATS + r" ns_per_px_median=(?P<nspx>[0-9]+\.[0-9]{3})$")
DONE = re.compile(
    r"(?:ENGINE|PRODUCER)-DONE status=(?P<status>ok|fail) cases=(?P<cases>[0-9]+) "
    r"errors=[0-9]+$")


# The ENGINE-SPAN lines the app prints after a present of a composed scene
# (span_name[] in its src/main.c); a lost one shows only against this table.
_SPANS = ("before_blend", "blender", "blend_to_commit", "rest")
SPANS_OF_CASE = {"composed-present": _SPANS, "composed-present-cold": _SPANS}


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
    """The lines of one run of one app, as a dict."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    run = {"facts": {}, "cases": {}, "spans": {}, "info": {}, "checks": {},
           "errors": [], "apps": set()}
    facts = run["facts"]
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw).rstrip()
        found = KEYWORD.search(line)
        if not found:
            continue
        line = line[found.start():]
        key = found.group(0)
        where = "line %d" % no
        if key.startswith("CLOCK"):
            once(facts, "clock", match(CLOCK, line, where), "CLOCK ns_from line", where)
            continue
        app, kind = key.split("-")
        run["apps"].add(app.lower())
        if kind == "ERROR":
            run["errors"].append(line)
        elif kind == "DONE":
            once(facts, "done", match(DONE, line, where), "DONE line", where)
        elif kind == "BENCH":
            regex = ENGINE_HEADER if app == "ENGINE" else PRODUCER_HEADER
            once(facts, "header", match(regex, line, where), "header line", where)
        elif kind == "INFO":
            if line.startswith("ENGINE-INFO app="):
                once(facts, "app", match(ENGINE_APP, line, where), "app line", where)
            elif line.startswith("ENGINE-INFO at=end"):
                once(facts, "stack", match(ENGINE_END, line, where), "at=end line", where)
        elif kind == "SPAN":
            f = match(ENGINE_SPAN, line, where)
            once(run["spans"], (f["name"], f["span"]), f,
                 "ENGINE-SPAN %s of case %s" % (f["span"], f["name"]), where)
        elif kind == "CHECK":
            f = match(PRODUCER_CHECK, line, where)
            if f["result"] == "fail":
                run["errors"].append(line)
            once(run["checks"], f["name"], f, "PRODUCER-CHECK of case " + f["name"], where)
        elif kind == "RESULT":
            f = match(PRODUCER_RESULT, line, where)
            once(run["cases"], f["name"], f, "PRODUCER-RESULT of case " + f["name"], where)
        elif app == "ENGINE":
            f = match(ENGINE_CASE, line, where)
            once(run["cases"], f["name"], f, "ENGINE-CASE " + f["name"], where)
        else:
            f = match(PRODUCER_CASE, line, where)
            once(run["info"], f["name"], f, "PRODUCER-CASE " + f["name"], where)
    return run


def validate(run):
    """Refuses a run that is not complete and good; returns its app."""
    facts = run["facts"]
    shown = "".join("\n  " + e for e in run["errors"])
    if "done" not in facts:
        raise Bad("no DONE line: the run did not finish or the capture was cut" + shown)
    if facts["done"]["status"] != "ok":
        raise Bad("DONE status=%s, not ok%s" % (facts["done"]["status"], shown))
    if run["errors"]:
        raise Bad("ERROR line or failed PRODUCER-CHECK:" + shown)
    if len(run["apps"]) != 1:
        raise Bad("lines of both apps in one log")
    app = next(iter(run["apps"]))
    if "header" not in facts:
        raise Bad("no %s-BENCH v1 header line" % app.upper())
    cases, spans = run["cases"], run["spans"]
    if int(facts["done"]["cases"]) != len(cases):
        raise Bad("DONE cases=%s but %d case lines" % (facts["done"]["cases"], len(cases)))
    if not cases:
        raise Bad("no case lines")

    if app == "engine":
        if "stack" not in facts:
            raise Bad("no 'ENGINE-INFO at=end' line with the main stack figures")
        for name, span in spans:
            if name not in cases:
                raise Bad("ENGINE-SPAN %s has no ENGINE-CASE %s" % (span, name))
        for name in cases:
            lost = [s for s in SPANS_OF_CASE.get(name, ()) if (name, s) not in spans]
            if lost:
                raise Bad("case %s: no ENGINE-SPAN line for span %s (lost from the log?)"
                          % (name, ", ".join(lost)))
    else:
        for name in cases:
            if name not in run["info"]:
                raise Bad("case %s has no PRODUCER-CASE line" % name)
            if name not in run["checks"]:
                raise Bad("case %s has no PRODUCER-CHECK line" % name)
        for name in run["info"]:
            if name not in cases:
                raise Bad("case %s has no PRODUCER-RESULT line" % name)

    for key, f in list(cases.items()) + list(spans.items()):
        label = key if isinstance(key, str) else "%s span %s" % key
        if int(f["cmin"]) == 0:
            raise Bad("case %s: minimum of 0 cycles, the cycle counter had stopped" % label)
        for unit in ("c", "n"):
            lo, med, hi = (int(f[unit + k]) for k in ("min", "med", "max"))
            if not lo <= med <= hi:
                raise Bad("case %s needs min <= median <= max" % label)
    return app


# Titles name the RT1170 only for a board of this name.
RT1170_BOARD = "mimxrt1170_evk"


def cross_check(app, run):
    """The figures that a second figure of the log gives: a digit lost on the
    console makes the two differ. Only main() calls this: the tools that load
    parse() and validate() have made-up logs that do not keep these relations."""
    facts, cases, spans = run["facts"], run["cases"], run["spans"]
    if "clock" not in facts:
        raise Bad("no CLOCK ns_from= line")
    hz = int(facts["clock"]["hz"])
    if app == "engine":
        app_line = facts.get("app")
        if app_line and app_line["iterations"] != facts["header"]["iterations"]:
            raise Bad("iterations differ between ENGINE-INFO app= and the header")
    else:
        # The app builds the case name from these fields.
        for name, f in run["info"].items():
            if name != "%s-%s-%s-%s" % (f["op"], f["size"], f["dst"].lower(), f["path"]):
                raise Bad("case %s: op, size, dst or path do not match the case name" % name)
    for key, f in list(cases.items()) + list(spans.items()):
        label = key if isinstance(key, str) else "%s span %s" % key
        for k in ("min", "med", "max"):
            # cycles_to_ns() of the apps.
            if (int(f["c" + k]) * 10**9 + hz // 2) // hz != int(f["n" + k]):
                raise Bad("case %s: ns and cycles do not agree at %d Hz" % (label, hz))
        if "nspx" in f:
            w, h = (int(v) for v in run["info"][key]["size"].split("x"))
            ps = (int(f["nmed"]) * 1000 + w * h // 2) // (w * h)
            if "%d.%03d" % divmod(ps, 1000) != f["nspx"]:
                raise Bad("case %s: ns_per_px_median does not follow from ns_median and size"
                          % label)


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


def engine_rows(run):
    """(case, span) -> line fields, each case followed by its spans."""
    rows = {}
    for name, f in run["cases"].items():
        rows[(name, "-")] = f
        rows.update((k, v) for k, v in run["spans"].items() if k[0] == name)
    return rows


STAT_HEAD = ["min ns", "median ns", "max ns"]


def board_of(app, run):
    """The board the log names, or None."""
    facts = run["facts"]
    src = facts["header"] if app == "producer" else facts.get("app", {})
    return src.get("board")


def report(app, logs, date):
    """logs is a list of (label, run)."""
    bench = "%s-bench" % app
    boards = [board_of(app, run) for _, run in logs]
    title = title_of(bench, boards)
    several = len(logs) > 1

    out = ["Table: %s run facts, run of %s (date given by the caller; the logs "
           "carry none)." % (title, date), ""]
    facts_rows = []
    for label, run in logs:
        facts = run["facts"]
        clock = facts.get("clock")
        facts_rows.append((
            label, board_of(app, run) or "not in the log", facts["header"]["iterations"],
            "%s Hz, from %s" % (clock["hz"], clock["source"]),
            facts["done"]["cases"]))
    out += table(["log", "board", "iterations", "core clock used for ns", "cases"], facts_rows)

    if app == "engine":
        out += ["", "Table: %s main stack in bytes, %s." % (title, date), ""]
        out += table(["log", "main stack size", "unused"],
                     [(label, run["facts"]["stack"]["size"], run["facts"]["stack"]["unused"])
                      for label, run in logs])

    for label, run in logs:
        title_one = title_of(bench, [board_of(app, run)])
        out += ["", "Table: %s time per case, %s, log %s. span - is the whole call "
                "or redraw." % (title_one, date, label)
                if app == "engine" else
                "Table: %s time per case, %s, log %s. ns/px = median ns per pixel, as the "
                "app printed it." % (title_one, date, label), ""]
        if app == "engine":
            out += table(
                ["case", "span"] + STAT_HEAD + ["min cycles", "median cycles", "max cycles"],
                [k + tuple(f[x] for x in ("nmin", "nmed", "nmax", "cmin", "cmed", "cmax"))
                 for k, f in engine_rows(run).items()])
        else:
            out += table(
                ["case", "op", "path", "size", "dst mem", "src mem"] + STAT_HEAD + ["ns/px"],
                [(name,) + tuple(run["info"][name][x]
                                 for x in ("op", "path", "size", "dst", "src"))
                 + (f["nmin"], f["nmed"], f["nmax"], f["nspx"])
                 for name, f in run["cases"].items()])

    if several:
        out += ["", "Table: %s spread of the medians over %d logs, %s. spread = highest - "
                "lowest median; %% is of the lowest." % (title, len(logs), date), ""]
        medians = {}
        for _, run in logs:
            rows = (engine_rows(run) if app == "engine"
                    else {(n, "-"): f for n, f in run["cases"].items()})
            for key, f in rows.items():
                medians.setdefault(key, []).append(int(f["nmed"]))
        body = []
        for (name, span), values in medians.items():
            lo, hi = min(values), max(values)
            body.append(([name, span] if app == "engine" else [name]) + [
                len(values), lo, hi, hi - lo,
                "%.1f %%" % (100 * (hi - lo) / lo) if lo else "-"])
        out += table((["case", "span"] if app == "engine" else ["case"]) +
                     ["logs", "lowest median ns", "highest median ns", "spread ns", "spread"],
                     body)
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
        description="Report tables from RT1170 engine-bench or producer-bench logs.")
    ap.add_argument("--date", required=True, type=date_arg, metavar="YYYY-MM-DD",
                    help="date of the run, for the captions")
    ap.add_argument("logs", metavar="CONSOLE_LOG", nargs="+")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    logs, app = [], None
    for path in args.logs:
        try:
            with open(path, "rb") as f:
                data = f.read()
        except OSError as e:
            print("%s: %s" % (PROG, e), file=sys.stderr)
            return 2
        try:
            run = parse(data)
            found = validate(run)
            cross_check(found, run)
            if app not in (None, found):
                raise Bad("a %s-bench log after a %s-bench log: one app per call" % (found, app))
        except Bad as e:
            print("%s: %s: %s" % (PROG, path, e), file=sys.stderr)
            return 1
        app = found
        logs.append((cell(os.path.basename(path)), run))
    print(report(app, logs, args.date))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
