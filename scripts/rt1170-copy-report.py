#!/usr/bin/env python3
"""A report from a console log of the RT1170 copy bench.

Usage: rt1170-copy-report.py --date YYYY-MM-DD CONSOLE_LOG

The log is of tests/board/rt1170_copy_bench (or of its source built for the
emulated tests/board/mps2_an500_copy_bench, whose times are not printed).
Prints Markdown: board and clock, and per case the time of ce_blend next to
that of ce_blend_copy_opaque. See rt1170-copy-report-README.md. Exit 0: report
printed; 1: the log is refused (the reason goes to stderr, nothing to stdout);
2: usage or read error.

Timing and portability evidence only, never M1 to M3.
"""
import argparse
import datetime
import importlib.util
import os
import re
import sys

PROG = "rt1170-copy-report"

# Anything before the first of these on a line (a time stamp, a log prefix,
# serial noise) is dropped. Lines without one are ignored.
MARK = re.compile(r"PRECOMPOSE-BENCH|COPY-BENCH|BENCH-INFO|BENCH-ERROR|BENCH-END|BENCH case=|"
                  r"CASE-[A-Z]+ case=|CLOCK (?:m7_root|ns_from)|CACHE dcache|DWT lsr")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")
# How the app says that something failed, apart from its last line.
FAILURE = re.compile(r"BENCH-ERROR |CASE-(?:CHECK|RESULT) case=\S+ fail ")

# As src/main.c of the app and its Kconfig.
OUT_W, OUT_H = 1280, 720
MAX_ITERATIONS = 1000
SAMPLE_MAX_MS, UPTIME_SLACK_MS = 4000, 2
# (width, height, suffix, memory, full output surface, cached)
CASES = ((1280, 720, "", "SDRAM", True, True),
         (960, 540, "", "SDRAM", True, True),
         (64, 64, "", "SDRAM", True, True),
         (64, 64, ".dtcm", "DTCM", False, False),
         (64, 64, ".ocram", "OCRAM", False, True))
FUNCTION = {"blend": "ce_blend", "copy": "ce_blend_copy_opaque"}
MEMORY = {
    "SDRAM": "destination and source in SDRAM",
    "DTCM": "destination and source in DTCM",
    "OCRAM": "destination in OCRAM1, source in OCRAM2",
}

# The board targets that are an RT1170 cm7.
RT1170 = re.compile(r"mimxrt1170_evk(@[A-Za-z0-9.]+)?/mimxrt1176/cm7")

NUM = r"[0-9]{1,19}"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
HEX = r"0x[0-9a-f]{8}"
ADDR = r"0x[0-9a-f]{1,8}"


class Bad(Exception):
    pass


def load_v1():
    """scripts/precompose-bench-summary.py, the parser of the v1 lines."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "precompose-bench-summary.py")
    spec = importlib.util.spec_from_file_location("precompose_bench_summary", path)
    module = importlib.util.module_from_spec(spec)
    dont_write, sys.dont_write_bytecode = sys.dont_write_bytecode, True
    try:
        spec.loader.exec_module(module)
    finally:
        sys.dont_write_bytecode = dont_write
    return module


V1 = load_v1()


def fields(template, **kinds):
    """A line regex: <name> in the template is a group of the named kind."""
    parts = re.split(r"<(\w+)>", template)
    out = [re.escape(parts[0])]
    for name, text in zip(parts[1::2], parts[2::2]):
        out.append("(?P<%s>%s)" % (name, kinds.get(name, NUM)))
        out.append(re.escape(text))
    return re.compile("".join(out) + "$")


def v1_line(start):
    """A line that V1 parses: only its beginning is looked at here."""
    return re.compile("(?=%s)(?P<v1>.*)$" % re.escape(start))


def runs_of(case):
    """(path, name) of the runs of a case, in the app's order."""
    w, h, suffix, _, _, cached = case
    return [(path, "%dx%d-opaque-%s%s" % (w, h, path, suffix))
            for path in ("blend", "copy", "blend+sync", "copy+sync")
            if cached or not path.endswith("+sync")]


def expected_lines():
    """(key, regex) of every line of a good run, in the app's order."""
    onoff = "on|off"
    out = [
        ("app", fields("BENCH-INFO app=rt1170_copy_bench board=<board> output=<output> "
                       "iterations=<iterations>", board=WORD, output=r"[0-9]+x[0-9]+")),
        ("sdram", fields("BENCH-INFO buffers sdram_dst=<a> sdram_src=<b> ref=<c>",
                         a=ADDR, b=ADDR, c=ADDR)),
        ("chip", fields("BENCH-INFO buffers dtcm_dst=<a> dtcm_src=<b> ocram_dst=<c> ocram_src=<d>",
                        a=ADDR, b=ADDR, c=ADDR, d=ADDR)),
        ("placement", fields("BENCH-INFO placement ce_blend=<a> ce_blend_copy_opaque=<b> "
                             "main_stack=<c>", a=ADDR, b=ADDR, c=ADDR)),
        ("abi", fields("BENCH-INFO abi_check_blend=1")),
        ("roots", fields("CLOCK m7_root_hz=<m7> sys_clock_hw_cycles_per_sec=<sys> "
                         "SystemCoreClock=<unused> (unused)")),
        ("clock", fields("CLOCK ns_from=<source><hz><note>",
                         source="(?:m7_root|sys_clock_hw_cycles_per_sec) hz=",
                         note=r"| \(m7 root read 0\)")),
        ("cache", fields("CACHE dcache=<d> icache=<i> ccr=<ccr> (board default, not changed by "
                         "the app)", d=onoff, i=onoff, ccr=HEX)),
        ("dwt", fields("DWT lsr=<lsr> unlocked=<unlocked> ctrl=<ctrl> count_check_cycles=<check> "
                       "read_overhead_cycles=<overhead>", lsr=HEX, ctrl=HEX, unlocked="[01]")),
        ("start", fields("BENCH-INFO at=header uptime_ms=<ms>")),
        ("header", v1_line("PRECOMPOSE-BENCH v1 ")),
    ]
    for case in CASES:
        w, h, suffix, memory, full, cached = case
        name = "%dx%d-opaque%s" % (w, h, suffix)
        dst_w, dst_h = (OUT_W, OUT_H) if full else (w, h)
        out += [
            ("CASE-MEM " + name, fields(
                "CASE-MEM case=%s dst=%s src=%s map=none dst_surface=%dx%d at=%d,%d" %
                (name, memory, memory, dst_w, dst_h, (dst_w - w) // 2, (dst_h - h) // 2))),
            ("CASE-CHECK " + name, fields(
                "CASE-CHECK case=%s ok blend_returned=%d copy_returned=%d pixels=%d differ=0 "
                "blend_wrong=0" % (name, w * h, w * h, dst_w * dst_h))),
        ]
        for path, run in runs_of(case):
            op, _, sync = path.partition("+")
            if sync:
                out.append(("CASE-SYNC " + run, fields(
                    "CASE-SYNC case=%s clean=dst rows=%d row_bytes=%d calls=%d "
                    "start=after_untimed_%s src_invalidate=none" %
                    (run, h, w * 4, 1 if w == dst_w else h, FUNCTION[op]))))
            out.append(("CASE-RESULT " + run, fields("CASE-RESULT case=%s ok wrong=0" % run)))
            if op == "blend":
                out += [
                    (("cycles", run), fields(
                        "CASE-CYCLES case=%s covered=%d min=<min> median=<median> max=<max>" %
                        (run, w * h))),
                    ("BENCH " + run, v1_line("BENCH case=%s " % run)),
                ]
            else:
                out.append((("cycles", run), fields(
                    "COPY-BENCH path=%s case=%s dst=%dx%d src=%dx%d covered=%d cycles_min=<min> "
                    "cycles_median=<median> cycles_max=<max> ns_min=<ns_min> "
                    "ns_median=<ns_median> ns_max=<ns_max>" % (path, run, w, h, w, h, w * h))))
    copies = sum(path.startswith("copy") for case in CASES for path, _ in runs_of(case))
    out += [
        ("end", fields("BENCH-INFO at=end uptime_ms=<ms> copy_lines=%d" % copies)),
        ("BENCH-END", v1_line("BENCH-END ")),
        ("COPY-BENCH-DONE", fields("COPY-BENCH-DONE status=ok errors=0")),
    ]
    return out


LINES = expected_lines()
TEXT = ("board", "output", "source", "note", "d", "i", "v1")


def what(key):
    return " ".join(key) if isinstance(key, tuple) else key


def number(text):
    return int(text, 16) if text.startswith("0x") else int(text)


def parse(data):
    """The lines of one good run, by key: (line number, values)."""
    text = data.replace(b"\0", b"").decode("ascii", "replace")
    found = []
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw)
        m = MARK.search(line)
        if m:
            found.append((no, TRAILING.sub("", line[m.start():])))
    # The app's own report of a failure comes before any other complaint.
    failures = ["line %d: the app reported: %s" % f for f in found if FAILURE.match(f[1])]
    if failures:
        raise Bad("\n  ".join(failures))
    for no, line in found:
        if line.startswith("COPY-BENCH-DONE status=fail"):
            raise Bad("line %d: %s, and no line that says what failed" % (no, line))

    run = {}
    for no, line in found:
        at = len(run)
        m = LINES[at][1].match(line) if at < len(LINES) else None
        if not m:
            other = [i for i, (_, regex) in enumerate(LINES) if regex.match(line)]
            if not other:
                raise Bad("line %d: malformed, cut or unexpected line: %r" % (no, line))
            if other[0] < at:
                raise Bad("line %d: second '%s' line (more than one run in the log?)" %
                          (no, what(LINES[other[0]][0])))
            raise Bad("line %d: '%s' line, but no '%s' line before it" %
                      (no, what(LINES[other[0]][0]), what(LINES[at][0])))
        run[LINES[at][0]] = (no, {k: v if k in TEXT else number(v)
                                  for k, v in m.groupdict().items()})
    if len(run) < len(LINES):
        raise Bad("no '%s' line: the log ends too early (cut log?)" % what(LINES[len(run)][0]))
    return run


def parse_v1(run, date):
    """(header, BENCH cases by name) as V1 reads them. The app has no wall clock
    and prints date=@DATE@; the date of the run stands in for it."""
    lines = []
    for no, v in run.values():
        if "v1" in v:
            lines += [""] * (no - 1 - len(lines))  # V1 names the line of the log
            lines.append(v["v1"])
    no, head = run["header"][0], run["header"][1]["v1"]
    if " date=@DATE@ " not in head:
        raise Bad("line %d: the header has no date=@DATE@: not a raw console log" % no)
    lines[no - 1] = head.replace("@DATE@", date + "T00:00:00Z", 1)
    try:
        header, cases = V1.parse(lines)
    except V1.Bad as e:
        raise Bad(str(e)) from e
    return header, {c[0]: c for c in cases}


def check(run, date):
    """Refuse the run, or return its values by key. The figures of a run are at
    ("cycles", name): min, median, max and ns_min, ns_median, ns_max."""
    v = {key: f for key, (_, f) in run.items()}
    (_, soc, output, fmt, iterations, gap), bench = parse_v1(run, date)

    def bad(key, message):
        raise Bad("line %d (%s): %s" % (run[key][0], what(key), message))

    def same(key, name, value, want, source):
        if value != want:
            bad(key, "%s=%s, but %s gives %s" % (name, value, source, want))

    app, roots, clock, dwt = v["app"], v["roots"], v["clock"], v["dwt"]
    n, hz = app["iterations"], clock["hz"]
    same("app", "output", app["output"], "%dx%d" % (OUT_W, OUT_H), "the app")
    if not 1 <= n <= MAX_ITERATIONS:
        bad("app", "iterations=%d, the app takes 1 to %d" % (n, MAX_ITERATIONS))
    same("header", "output", output, app["output"], "the BENCH-INFO app line")
    same("header", "iterations", int(iterations), n, "the BENCH-INFO app line")
    same("header", "format", fmt, "XR24", "the app")
    if gap is not None:
        bad("header", "gap_us is not of this app")
    # <board>/<soc>[/<cluster>]; only an RT11xx build has the vendor prefix.
    of_board = (app["board"].split("/") + [""])[1]
    if soc != "nxp," + of_board and (soc != of_board or RT1170.fullmatch(app["board"])):
        bad("header", "soc=%s does not belong to board=%s" % (soc, app["board"]))

    source = "m7_root" if roots["m7"] else "sys_clock_hw_cycles_per_sec"
    same("clock", "ns_from", clock["source"], source + " hz=", "the line before")
    same("clock", "hz", hz, roots["m7"] or roots["sys"], "the line before")
    same("clock", "the note", clock["note"], "" if roots["m7"] else " (m7 root read 0)",
         "the line before")
    if hz == 0 or roots["sys"] == 0:
        bad("roots", "a clock of 0 Hz")
    ccr = v["cache"]["ccr"]
    for name, key, bit in (("dcache", "d", 16), ("icache", "i", 17)):
        same("cache", name, v["cache"][key], "on" if ccr >> bit & 1 else "off", "ccr")
    if v["cache"]["d"] == "off":
        bad("cache", "dcache=off, but the app refuses the +sync runs then")
    # The app ends the run if its counter stands still. A log that shows one
    # all the same is damaged or not of this app.
    if dwt["check"] == 0 or not dwt["ctrl"] & 1 or dwt["ctrl"] >> 25 & 1:
        bad("dwt", "the cycle counter did not count")
    same("dwt", "unlocked", dwt["unlocked"], int(dwt["lsr"] & 3 == 3), "lsr")

    least = 0  # cycles that all the timed calls together take
    longest = (SAMPLE_MAX_MS - 1 + UPTIME_SLACK_MS) * (roots["sys"] // 1000)
    for case in CASES:
        size = "%dx%d" % case[:2]
        for path, name in runs_of(case):
            key = ("cycles", name)
            s = v[key]
            if path.startswith("blend"):
                _, dst, src, covered, v1_path, *ns = bench[name]
                line = "BENCH " + name
                for field, value, want in (("dst", dst, size), ("src", src, size),
                                           ("covered", covered, case[0] * case[1]),
                                           ("path", v1_path, path)):
                    same(line, field, value, want, "the case name")
                s.update(zip(("ns_min", "ns_median", "ns_max"), ns))
            else:
                line = key
            if not s["min"] <= s["median"] <= s["max"]:
                bad(key, "not min <= median <= max")
            if s["min"] == 0:
                bad(key, "a minimum of 0 cycles: the cycle counter stood still")
            if s["max"] > longest:
                bad(key, "a maximum of %d cycles, the app accepts %d at most" %
                    (s["max"], longest))
            # The median is sample (n - 1) / 2 of the sorted ones.
            if n <= 2 and s["median"] != s["min"] or n == 1 and s["max"] != s["min"]:
                bad(key, "min, median and max cannot come from %d samples" % n)
            for stat in ("min", "median", "max"):
                # cycles_to_ns() of the app.
                same(line, "ns_" + stat, s["ns_" + stat], (s[stat] * 10**9 + hz // 2) // hz,
                     "the cycle count and hz")
            below = (n - 1) // 2
            least += below * s["min"] + (n - 1 - below) * s["median"] + s["max"]

    # Both uptimes are cut to a ms and count the system clock.
    start, end = v["start"]["ms"], v["end"]["ms"]
    if (end - start + 1) * roots["sys"] < least * 1000:
        bad("end", "%d ms since at=header, but the timed calls alone take %d ms" %
            (end - start, least * 1000 // roots["sys"]))
    return v


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return out + [""]


def report(date, name, v):
    board = v["app"]["board"]
    rt1170 = bool(RT1170.fullmatch(board))
    if rt1170:
        out = ["# RT1170 opaque overlay: blend against copy, %s" % date, ""]
    else:
        out = ["# Copy bench on %s, %s: NOT AN RT1170 RESULT" % (board, date), "",
               "**The board in this log is `%s`, not an RT1170.** An emulator's cycle counts are "
               "not timing evidence, so **no clock, cycle count, time or ratio of this log is "
               "printed**. The log passed the checks; the table below shows what ran." % board, ""]
    out += ["Log: %s." % name, "",
            "**Timing and portability evidence only**: never counts toward M1 to M3, and does "
            "not choose the M3-06 third target.", ""]

    rows = [["board", board], ["full frame", v["app"]["output"] + " XRGB8888"],
            ["timed calls per run", v["app"]["iterations"]]]
    if rt1170:
        rows += [["core clock Hz (register reading)" if v["roots"]["m7"] else
                  "core clock Hz (build-time value, the M7 root read 0)", v["clock"]["hz"]],
                 ["D-cache, I-cache", "%s, %s" % (v["cache"]["d"], v["cache"]["i"])]]
    out += ["## Run", ""] + table(["fact", "value"], rows)

    if not rt1170:
        out += ["## Cases", ""]
        out += table(["case", "memory", "covered px", "runs"],
                     [["%dx%d-opaque%s" % c[:3], MEMORY[c[3]], c[0] * c[1],
                       ", ".join(path for path, _ in runs_of(c))] for c in CASES])
        out += ["In every case both entry points left the same, expected pixels.", ""]
        return "\n".join(out)

    out += ["## Times", "",
            "An opaque overlay at full plane alpha. `+sync` adds the D-cache clean of the written "
            "rows; **for a whole frame compare the `+sync` runs**, since the others leave dirty "
            "lines behind. In every case both entry points left the same, expected pixels.", ""]
    for case in CASES:
        w, h, suffix, memory, full, cached = case
        surface = (OUT_W, OUT_H) if full else (w, h)
        out += ["### %dx%d-opaque%s" % (w, h, suffix), "",
                "Memory: %s. Overlay %dx%d on a %dx%d surface, %d covered pixels." %
                (MEMORY[memory], w, h, *surface, w * h), ""]
        rows, ratios = [], []
        for path, run in runs_of(case):
            s = v["cycles", run]
            stats = [s[k] for k in ("ns_min", "ns_median", "ns_max")]
            rows.append([FUNCTION[path.partition("+")[0]], path] + stats +
                        ["%.3f" % (ns / (w * h)) for ns in stats] +
                        ["%d / %d / %d" % (s["min"], s["median"], s["max"])])
            if path.startswith("copy"):
                sync = path[len("copy"):]
                b = v["cycles", "%dx%d-opaque-blend%s%s" % (w, h, sync, suffix)]
                spread = max(x["max"] - x["min"] for x in (b, s))
                ratios.append(["blend%s / copy%s" % (sync, sync),
                               "%.2f" % (b["median"] / s["median"]),
                               "yes" if abs(b["median"] - s["median"]) > spread else
                               "**no: not an effect**"])
        out += table(["entry point", "run", "min ns/frame", "median ns/frame", "max ns/frame",
                      "min ns/px", "median ns/px", "max ns/px", "cycles min / median / max"], rows)
        out += table(["ratio of the medians", "value", "difference above the min to max spread"],
                     ratios)
        if not cached:
            out += ["No `+sync` runs: %s is not cached." % memory, ""]
    out += ["ns/px is per covered pixel. A ratio above 1 means that the copy is faster.", ""]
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
        text = report(args.date, name, check(parse(data), args.date))
    except Bad as e:
        print("%s: %s: refused: %s" % (PROG, args.log, e), file=sys.stderr)
        return 1
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
