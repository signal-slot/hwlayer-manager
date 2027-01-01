#!/usr/bin/env python3
"""Report tables from a console log of tests/board/rt1170_blend_bench or
rt1170_tcm_bench.

Usage: rt1170-blend-bench-report.py [--frame-ms MS]... CONSOLE_LOG

Prints Markdown: the run facts, one row per case, the D-cache sync cost of
each blend / blend+sync pair and, with --frame-ms, whether each median is below
that period. A tcm-bench log adds the code, stack and blend_reads columns. See rt1170-blend-bench-report-README.md for the input lines, the
columns and the pairing rule. Exit 0: tables printed; 1: the log is refused
(the reason goes to stderr, nothing to stdout); 2: usage or read error.
"""
import argparse
import re
import sys
from decimal import Decimal, InvalidOperation

PROG = "rt1170-blend-bench-report"

# Anything before the first of these on a line (a Zephyr log prefix, serial
# noise) is dropped, as tests/board/rt1170_blend_bench/host/extract.sh does.
KEYWORD = re.compile(
    r"PRECOMPOSE-BENCH v1 |BENCH-INFO |BENCH-ERROR |BENCH-END\b|BENCH-DONE\b|"
    r"BENCH case=|CASE-MEM |CASE-CHECK |CASE-CYCLES |CLOCK |CACHE |DWT ")

NAME = r"(?P<name>[A-Za-z0-9_.+-]+)"
DIM = r"[1-9][0-9]*x[1-9][0-9]*"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
MEM = r"SDRAM|OCRAM|DTCM"

APP = re.compile(
    r"BENCH-INFO app=(?P<app>rt1170_blend_bench) board=(?P<board>" + WORD + r") ")
# The rest of that line repeats two fields of the header.
APP_OUTPUT = re.compile(r" output=(" + DIM + r") iterations=([0-9]+)(?: |$)")
TCM = "rt1170_tcm_bench"
APP_OR_TCM = re.compile(
    r"BENCH-INFO app=(?P<app>rt1170_blend_bench|" + TCM + r") board=(?P<board>" + WORD + r") ")
HEADER = re.compile(
    r"PRECOMPOSE-BENCH v1 date=" + WORD + r" soc=(?P<soc>" + WORD + r") "
    r"output=(?P<output>" + DIM + r") format=(?P<format>" + WORD + r") "
    r"iterations=(?P<iterations>[1-9][0-9]*)$")
CLOCK_ROOTS = re.compile(
    r"CLOCK m7_root_hz=(?P<m7>[0-9]+) sys_clock_hw_cycles_per_sec=(?P<hw>[0-9]+) ")
CLOCK_FROM = re.compile(
    r"CLOCK ns_from=(?P<source>m7_root|sys_clock_hw_cycles_per_sec) "
    r"hz=(?P<hz>[1-9][0-9]*)(?: .*)?$")
CACHE = re.compile(
    r"CACHE dcache=(?P<dcache>on|off) icache=(?P<icache>on|off) "
    r"ccr=(?P<ccr>0x[0-9a-fA-F]+)")
DWT = re.compile(
    r"DWT lsr=(?P<lsr>0x[0-9a-fA-F]+) unlocked=(?P<unlocked>[01]) "
    r"ctrl=(?P<ctrl>0x[0-9a-fA-F]+) count_check_cycles=(?P<count>[0-9]+) "
    r"read_overhead_cycles=(?P<overhead>[0-9]+)$")
CASE_MEM = re.compile(
    r"CASE-MEM case=" + NAME + r" dst=(?P<dst>" + MEM + r") src=(?P<src>" + MEM + r") "
    r"map=(?P<map>" + MEM + r"|none) ")
TCM_CASE_MEM = re.compile(
    r"CASE-MEM case=" + NAME + r" code=(?P<code>FLASH|ITCM) stack=(?P<stack>" + MEM + r") "
    r"dst=(?P<dst>" + MEM + r") src=(?P<src>" + MEM + r") "
    r"blend_reads=(?P<reads>" + MEM + r") map=(?P<map>" + MEM + r"|none) ")
CASE_CHECK = re.compile(r"CASE-CHECK case=" + NAME + r" (?P<result>ok|fail)(?: .*)?$")
CASE_CYCLES = re.compile(
    r"CASE-CYCLES case=" + NAME + r" covered=(?P<covered>[0-9]+) min=(?P<min>[0-9]+) "
    r"median=(?P<median>[0-9]+) max=(?P<max>[0-9]+)$")
BENCH = re.compile(
    r"BENCH case=" + NAME + r" dst=(?P<dst>" + DIM + r") src=(?P<src>" + DIM + r") "
    r"covered=(?P<covered>[0-9]+) path=(?P<path>blend\+sync|blend) "
    r"ns_min=(?P<min>[0-9]+) ns_median=(?P<median>[0-9]+) ns_max=(?P<max>[0-9]+)$")
END = re.compile(r"BENCH-END cases=(?P<cases>[0-9]+)$")
DONE = re.compile(r"BENCH-DONE status=(?P<status>ok|fail) errors=[0-9]+$")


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


def parse(text, tcm=False):
    """tcm: also accept a tcm-bench log. Off for importers of this file, which
    do not know that its CASE-MEM src= is not where the blend reads from."""
    run = {}  # the once-per-run lines
    mem, checks, cycles, benches = {}, {}, {}, {}
    done, errors = [], []
    for no, raw in enumerate(text.split("\n"), 1):
        line = raw.rstrip()
        found = KEYWORD.search(line)
        if not found:
            continue
        line = line[found.start():]
        where = "line %d" % no
        key = found.group(0)
        if key == "BENCH-INFO ":
            if line.startswith("BENCH-INFO app="):
                once(run, "app", match(APP_OR_TCM if tcm else APP, line, where),
                     "BENCH-INFO app line", where)
                said = APP_OUTPUT.search(line)
                if said:
                    run["app"]["said"] = said.groups()
        elif key == "BENCH-ERROR ":
            errors.append(line)
        elif key == "PRECOMPOSE-BENCH v1 ":
            once(run, "header", match(HEADER, line, where), "header", where)
        elif key == "CLOCK ":
            if line.startswith("CLOCK ns_from="):
                once(run, "clock", match(CLOCK_FROM, line, where), "CLOCK ns_from line", where)
            else:
                once(run, "roots", match(CLOCK_ROOTS, line, where), "CLOCK line", where)
        elif key == "CACHE ":
            once(run, "cache", match(CACHE, line, where), "CACHE line", where)
        elif key == "DWT ":
            once(run, "dwt", match(DWT, line, where), "DWT line", where)
        elif key == "BENCH-END":
            once(run, "end", int(match(END, line, where)["cases"]), "BENCH-END", where)
        elif key == "BENCH-DONE":
            done.append(match(DONE, line, where)["status"])
        else:
            regex, store, what = {
                "CASE-MEM ": (CASE_MEM, mem, "CASE-MEM"),
                "CASE-CHECK ": (CASE_CHECK, checks, "CASE-CHECK"),
                "CASE-CYCLES ": (CASE_CYCLES, cycles, "CASE-CYCLES"),
                "BENCH case=": (BENCH, benches, "BENCH"),
            }[key]
            if key == "CASE-MEM " and run.get("app", {}).get("app") == TCM:
                regex = TCM_CASE_MEM
            fields = match(regex, line, where)
            name = fields["name"]
            once(store, name, fields, "%s line for case %s" % (what, name), where)
    return run, mem, checks, cycles, benches, done, errors


def validate(run, mem, checks, cycles, benches, done, errors):
    """Refuses a run that is not complete; returns the cases in BENCH order."""
    shown = "".join("\n  " + e for e in errors)
    failed = [n for n, c in checks.items() if c["result"] != "ok"]
    if failed:
        raise Bad("CASE-CHECK failed: %s%s" % (", ".join(failed), shown))
    if not done or any(s != "ok" for s in done):
        raise Bad("no 'BENCH-DONE status=ok': %s%s"
                  % ("the app reported a failure" if done else
                     "the run did not finish or the capture was cut", shown))
    for key, what in (("app", "BENCH-INFO app="), ("header", "PRECOMPOSE-BENCH v1 header"),
                      ("clock", "CLOCK ns_from="), ("roots", "CLOCK m7_root_hz="),
                      ("cache", "CACHE"), ("dwt", "DWT"), ("end", "BENCH-END")):
        if key not in run:
            raise Bad("missing %s line" % what)
    if run["end"] != len(benches):
        raise Bad("BENCH-END cases=%d but %d BENCH lines" % (run["end"], len(benches)))
    if not benches:
        raise Bad("no BENCH lines")

    cases = []
    for name, bench in benches.items():
        for store, what in ((mem, "CASE-MEM"), (checks, "CASE-CHECK"),
                            (cycles, "CASE-CYCLES")):
            if name not in store:
                raise Bad("BENCH line of case %s has no %s line" % (name, what))
        covered = int(bench["covered"])
        lo, med, hi = (int(bench[k]) for k in ("min", "median", "max"))
        if covered == 0 or int(cycles[name]["covered"]) != covered:
            raise Bad("case %s: covered is zero or differs between CASE-CYCLES and BENCH"
                      % name)
        if int(cycles[name]["min"]) == 0:
            raise Bad("case %s: minimum of 0 cycles, the cycle counter had stopped" % name)
        if not 0 < lo <= med <= hi:
            raise Bad("case %s needs 0 < ns_min <= ns_median <= ns_max" % name)
        cases.append({
            "name": name, "dst": bench["dst"], "src": bench["src"], "covered": covered,
            "path": bench["path"], "min": lo, "median": med, "max": hi,
            "cycles": int(cycles[name]["median"]),
            "mem": (mem[name]["dst"], mem[name]["src"], mem[name]["map"]),
        })
        if run["app"]["app"] == TCM:
            cases[-1].update({k: mem[name][k] for k in ("code", "stack", "reads")})
    return cases


def cross_check(run, cycles, cases):
    """The figures that a second figure of the log gives: a digit lost on the
    console makes the two differ. Only main() calls this: the tools that load
    parse() and validate() have made-up logs that do not keep these relations."""
    head = run["header"]
    said = run["app"].get("said")
    if said and said != (head["output"], head["iterations"]):
        raise Bad("output or iterations differ between BENCH-INFO app= and the header")
    # A lost digit shows where the log says a value twice.
    hz = int(run["clock"]["hz"])
    root = "m7" if run["clock"]["source"] == "m7_root" else "hw"
    if int(run["roots"][root]) != hz:
        raise Bad("CLOCK ns_from hz=%d differs from the clock read on the CLOCK line" % hz)
    for case in cases:
        name = case["name"]
        lo, med, hi = case["min"], case["median"], case["max"]
        for key, ns in (("min", lo), ("median", med), ("max", hi)):
            # cycles_to_ns() of the apps.
            if (int(cycles[name][key]) * 10**9 + hz // 2) // hz != ns:
                raise Bad("case %s: ns_%s does not follow from the CASE-CYCLES %s and "
                          "the clock" % (name, key, key))
        if case["dst"] != case["src"]:  # the apps print the overlay's size twice
            raise Bad("case %s: dst and src differ" % name)


def pair_key(name):
    """The case name without its path words; a .dtcm/.ocram suffix is kept."""
    stem, dot, suffix = name.partition(".")
    stem = re.sub(r"[-+]sync$", "", stem)
    stem = re.sub(r"-blend$", "", stem)
    return stem + dot + suffix


def pairs(cases):
    """(blend, blend+sync) pairs, and the cases left without a partner."""
    groups = {}
    for case in cases:
        groups.setdefault(pair_key(case["name"]), []).append(case)
    found, alone = [], []
    for group in groups.values():
        blend = [c for c in group if c["path"] == "blend"]
        sync = [c for c in group if c["path"] == "blend+sync"]
        same = ("dst", "src", "covered", "mem")
        if (len(blend) == 1 and len(sync) == 1
                and all(blend[0][k] == sync[0][k] for k in same)):
            found.append((blend[0], sync[0]))
        else:
            alone.extend(group)
    return found, alone


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out.extend("| " + " | ".join(str(v) for v in row) + " |" for row in rows)
    return out


def report(run, cases, periods):
    head, clock, roots = run["header"], run["clock"], run["roots"]
    cache, dwt = run["cache"], run["dwt"]
    tcm = run["app"]["app"] == TCM
    out = ["Table: RT1170 %s run facts, from the console log."
           % ("tcm-bench" if tcm else "blend-bench"), ""]
    out += table(["fact", "value"], [
        ("board target", "`%s`" % run["app"]["board"]),
        ("soc", head["soc"]),
        ("output", "%s %s" % (head["output"], head["format"])),
        ("iterations per case", head["iterations"]),
        ("core clock used for ns", "%s Hz, from %s" % (clock["hz"], clock["source"])),
        ("clock reads", "m7_root %s Hz, sys_clock_hw_cycles_per_sec %s Hz"
         % (roots["m7"], roots["hw"])),
        ("cache", "D-cache %s, I-cache %s, CCR %s"
         % (cache["dcache"], cache["icache"], cache["ccr"])),
        ("DWT check", "counts: %s cycles over the check loop, read overhead %s cycles, "
         "CTRL %s, LSR %s, unlocked %s"
         % (dwt["count"], dwt["overhead"], dwt["ctrl"], dwt["lsr"], dwt["unlocked"])),
    ])

    out += ["", "Table: blend time per case. ns/covered px = median ns / covered; "
            "cycles/covered px = median cycles / covered; spread = (max - min) / median.", ""]
    place = ["code", "stack"] if tcm else []
    reads = ["blend_reads"] if tcm else []
    out += table(
        ["case", "overlay"] + place + ["dst mem", "src mem"] + reads +
        ["map mem", "covered px", "path",
         "median ns/frame", "ns/covered px", "cycles/covered px", "spread"],
        [[c["name"], c["dst"]] + [c[k] for k in place] + list(c["mem"][:2]) +
         ([c["reads"]] if tcm else []) +
         [c["mem"][2], c["covered"], c["path"], c["median"],
          "%.2f" % (c["median"] / c["covered"]),
          "%.2f" % (c["cycles"] / c["covered"]),
          "%.1f %%" % (100 * (c["max"] - c["min"]) / c["median"])]
         for c in cases])

    found, alone = pairs(cases)
    out += ["", "Table: D-cache sync cost = median(blend+sync) - median(blend) of the "
            "same case; share = that difference / median(blend).", ""]
    if found:
        out += table(
            ["blend case", "blend+sync case", "blend median ns", "blend+sync median ns",
             "sync cost ns", "share of blend"],
            [(b["name"], s["name"], b["median"], s["median"], s["median"] - b["median"],
              "%.1f %%" % (100 * (s["median"] - b["median"]) / b["median"]))
             for b, s in found])
    else:
        out.append("No blend / blend+sync pair in this log.")
    if alone:
        out += ["", "Cases without a partner: %s."
                % ", ".join("%s (%s)" % (c["name"], c["path"]) for c in alone)]

    if periods:
        out += ["", "Table: median below the frame period? Every yes/no is inferred: "
                "blend time only, not a latch verdict.", ""]
        out += table(
            ["case", "path", "median ns/frame"]
            + ["below %s ms (inferred)" % p for p in periods],
            [[c["name"], c["path"], c["median"]]
             + ["yes" if c["median"] < p * 1000000 else "no" for p in periods]
             for c in cases])
    return "\n".join(out)


def period(text):
    try:
        value = Decimal(text)
    except InvalidOperation:
        value = None
    if value is None or not value.is_finite() or value <= 0:
        raise argparse.ArgumentTypeError("not a positive number of ms: %r" % text)
    return value


def main(argv):
    ap = argparse.ArgumentParser(prog=PROG + ".py", allow_abbrev=False,
                                 description="Report tables from an RT1170 blend-bench or "
                                 "tcm-bench log.")
    ap.add_argument("--frame-ms", action="append", default=[], type=period, metavar="MS",
                    help="frame period to compare each median with (repeatable)")
    ap.add_argument("log", metavar="CONSOLE_LOG")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    try:
        with open(args.log, "rb") as f:
            text = f.read().decode("utf-8", "replace")
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    try:
        run, *rest = parse(text, tcm=True)
        cases = validate(run, *rest)
        cross_check(run, rest[2], cases)
    except Bad as e:
        print("%s: %s: %s" % (PROG, args.log, e), file=sys.stderr)
        return 1
    print(report(run, cases, args.frame_ms))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
