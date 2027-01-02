#!/usr/bin/env python3
"""Check an RT1170 blend-bench log against the bounds worked out before it.

Usage: rt1170-blend-bounds.py [--page PAGE] LOG

The bounds are read from the tables of docs/rt1170-blend-expectation.md
(headings "Bounds, `path=blend`" and "Bounds, `path=blend+sync`"); this file
holds none of them. See rt1170-blend-bounds-README.md. Exit 0: every case is
inside its bounds (plausible, not confirmed); 1: a case is below the floor,
above "question above", not fully compared or without a bound; 2: usage or
read error, a log that does not parse, or a page without a needed table.
"""
import argparse
import os
import re
import sys

PROG = "rt1170-blend-bounds"

# The clock the page's figures assume.
PAGE_HZ = 996000000

PAGE = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir,
                    "docs", "rt1170-blend-expectation.md")

# As in rt1170-blend-bench-report.py: anything before the first keyword on a
# line is dropped, and lines without one are ignored.
KEYWORD = re.compile(
    r"PRECOMPOSE-BENCH v1 |BENCH-INFO |BENCH-ERROR |BENCH-END\b|BENCH-DONE\b|"
    r"BENCH case=|CASE-MEM |CASE-CHECK |CASE-CYCLES |CLOCK |CACHE |DWT ")

NAME = r"(?P<name>[A-Za-z0-9_.+-]+)"
DIM = r"[1-9][0-9]*x[1-9][0-9]*"
WORD = r"[^\s|`]+"

HEADER = re.compile(
    r"PRECOMPOSE-BENCH v1 date=" + WORD + r" soc=" + WORD + r" "
    r"output=(?P<output>" + DIM + r") format=" + WORD + r" "
    r"iterations=[1-9][0-9]*$")
CLOCK_FROM = re.compile(
    r"CLOCK ns_from=(?:m7_root|sys_clock_hw_cycles_per_sec) "
    r"hz=(?P<hz>[1-9][0-9]*)(?: .*)?$")
CASE_CHECK = re.compile(r"CASE-CHECK case=" + NAME + r" (?P<result>ok|fail)(?: .*)?$")
CASE_CYCLES = re.compile(
    r"CASE-CYCLES case=" + NAME + r" covered=(?P<covered>[0-9]+) min=(?P<min>[0-9]+) "
    r"median=(?P<median>[0-9]+) max=(?P<max>[0-9]+)$")
BENCH = re.compile(
    r"BENCH case=" + NAME + r" dst=" + DIM + r" src=" + DIM + r" "
    r"covered=(?P<covered>[0-9]+) path=(?P<path>blend\+sync|blend) "
    r"ns_min=(?P<min>[0-9]+) ns_median=(?P<median>[0-9]+) ns_max=(?P<max>[0-9]+)$")
END = re.compile(r"BENCH-END cases=(?P<cases>[0-9]+)$")
DONE = re.compile(r"BENCH-DONE status=(?P<status>ok|fail) errors=[0-9]+$")

SECTION = re.compile(r"###?\s+(?:[0-9.]+\s+)?Bounds, `path=(?P<path>blend\+sync|blend)`\s*$")
RAM = "RAM image"  # its cases, and no others, have names ending in RAM_SUFFIX
RAM_SUFFIX = ".code-itcm"
LABELS = ("both builds", "1920x1080 build", "720x1280 build", RAM)
BUILDS = {"1920x1080": "1920x1080 build", "720x1280": "720x1280 build"}
COLUMNS = ("case", "floor cycles/px", "floor ns/px", "question above ns/px")


class Bad(Exception):
    pass


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def read_page(text):
    """{(path, label): {case: (floor cycles, floor ns, question-above ns)}}

    A table is found by its "## ... Bounds, `path=..`" heading (or "###"), the
    bold build label above it and its column names, never by its place in the
    file.
    """
    tables = {}
    path = label = None
    lines = text.split("\n")
    i, fenced = 0, False
    while i < len(lines):
        line = lines[i].strip()
        i += 1
        if line.startswith("```"):
            fenced = not fenced
        if fenced:
            continue
        if line.startswith("#"):
            label = None
            m = SECTION.match(line)
            if m or not line.startswith("###"):
                path = m.group("path") if m else None
        elif line.startswith("**") and line.strip("*") in LABELS:
            label = line.strip("*")
        elif line.startswith("|"):
            block = [(i, line)]
            while i < len(lines) and lines[i].strip().startswith("|"):
                block.append((i + 1, lines[i].strip()))
                i += 1
            head = cells(block[0][1])
            if path and label and all(c in head for c in COLUMNS):
                if (path, label) in tables:
                    raise Bad("line %d: second table for path=%s, %s"
                              % (block[0][0], path, label))
                tables[path, label] = read_rows(head, block[2:])
            label = None
    for path in ("blend", "blend+sync"):
        for label in LABELS:
            if not tables.get((path, label)):
                raise Bad("no bounds table for path=%s, %s (columns: %s)"
                          % (path, label, ", ".join(COLUMNS)))
        for label in BUILDS.values():
            twice = set(tables[path, "both builds"]) & set(tables[path, label])
            if twice:
                raise Bad("path=%s: in 'both builds' and in '%s': %s"
                          % (path, label, ", ".join(sorted(twice))))
        for label in LABELS:
            wrong = [n for n in tables[path, label]
                     if n.endswith(RAM_SUFFIX) != (label == RAM)]
            if wrong:
                raise Bad("path=%s, %s: only and all '%s' cases end in %s: %s"
                          % (path, label, RAM, RAM_SUFFIX, ", ".join(wrong)))
    return tables


def read_rows(head, block):
    rows = {}
    for no, line in block:
        row = cells(line)
        if len(row) != len(head):
            raise Bad("line %d: %d cells, the table has %d columns" % (no, len(row), len(head)))
        row = dict(zip(head, row))
        name = row["case"].strip("`")
        if not re.fullmatch(NAME, name) or name in rows:
            raise Bad("line %d: bad or repeated case name %r" % (no, name))
        figures = [row[c] for c in COLUMNS[1:]]
        if not all(re.fullmatch(r"[0-9]+(\.[0-9]+)?", f) for f in figures):
            raise Bad("line %d: a bound is not a number" % no)
        rows[name] = tuple(float(f) for f in figures)
    return rows


def match(regex, line, where):
    m = regex.match(line)
    if not m:
        raise Bad("%s: malformed line: %r" % (where, line))
    return m.groupdict()


def once(store, key, value, what, where):
    if key in store:
        raise Bad("%s: second %s (more than one run in the log?)" % (where, what))
    store[key] = value


def parse(text):
    """Returns (output size, core clock in Hz or None, cases in BENCH order).

    Takes the output of the app's host/extract.sh or the console log itself.
    """
    run, checks, cycles, benches = {}, {}, {}, {}
    done, console = [], False
    for no, raw in enumerate(text.split("\n"), 1):
        line = raw.rstrip()
        found = KEYWORD.search(line)
        if not found:
            continue
        line = line[found.start():]
        where = "line %d" % no
        key = found.group(0)
        if key not in ("PRECOMPOSE-BENCH v1 ", "BENCH case=", "BENCH-END"):
            console = True  # extract.sh keeps only those three
        if key == "PRECOMPOSE-BENCH v1 ":
            once(run, "output", match(HEADER, line, where)["output"], "header", where)
        elif key == "BENCH-END":
            once(run, "end", int(match(END, line, where)["cases"]), "BENCH-END", where)
        elif key == "BENCH-DONE":
            done.append(match(DONE, line, where)["status"])
        elif key == "CLOCK ":
            if line.startswith("CLOCK ns_from="):
                once(run, "hz", int(match(CLOCK_FROM, line, where)["hz"]),
                     "CLOCK ns_from line", where)
        elif key in ("BENCH case=", "CASE-CHECK ", "CASE-CYCLES "):
            regex, store = {"BENCH case=": (BENCH, benches),
                            "CASE-CHECK ": (CASE_CHECK, checks),
                            "CASE-CYCLES ": (CASE_CYCLES, cycles)}[key]
            fields = match(regex, line, where)
            once(store, fields["name"], fields,
                 "%sline for case %s" % (key.replace("case=", ""), fields["name"]), where)

    failed = [n for n, c in checks.items() if c["result"] != "ok"]
    if failed:
        raise Bad("CASE-CHECK failed: %s" % ", ".join(failed))
    if "fail" in done or (console and not done):
        raise Bad("no 'BENCH-DONE status=ok': the run failed, did not finish or "
                  "the capture was cut")
    if "output" not in run:
        raise Bad("no PRECOMPOSE-BENCH v1 header")
    if "end" not in run:
        raise Bad("no BENCH-END line")
    if run["end"] != len(benches) or not benches:
        raise Bad("BENCH-END cases=%d and %d BENCH lines" % (run["end"], len(benches)))
    if console and "hz" not in run:
        raise Bad("console log without a CLOCK ns_from= line")

    cases = []
    for name, bench in benches.items():
        covered = int(bench["covered"])
        lo, med, hi = (int(bench[k]) for k in ("min", "median", "max"))
        if covered == 0:
            raise Bad("case %s: covered is zero" % name)
        if not 0 < lo <= med <= hi:
            raise Bad("case %s needs 0 < ns_min <= ns_median <= ns_max" % name)
        count = None
        if console:
            c = cycles.get(name)
            if not c or int(c["covered"]) != covered or int(c["min"]) == 0:
                raise Bad("case %s: CASE-CYCLES line missing, with another covered "
                          "count or with a minimum of 0 cycles" % name)
            count = int(c["median"])
        cases.append({"name": name, "path": bench["path"], "covered": covered,
                      "median": med, "cycles": count})
    return run["output"], run.get("hz"), cases


def check(output, hz, cases, tables):
    """Returns the report and whether every case is inside its bounds."""
    other = hz is not None and hz != PAGE_HZ
    build = BUILDS.get(output)
    out = ["Table: RT1170 blend time against the bounds of "
           "docs/rt1170-blend-expectation.md (inferred, not measured), %s output."
           % output, ""]
    if build is None:
        out += ["The page has no bounds for a %s output." % output, ""]
    if hz is None:
        out += ["The log states no core clock (an extracted log has none): its ns "
                "figures are compared as if computed at 996 MHz. Not checked.", ""]
    elif other:
        out += ["Core clock in the log: %d Hz, not the page's 996 MHz. The floor is "
                "compared in cycles. The page has no cycle figure for 'question "
                "above', so it is not compared and no case counts as inside." % hz, ""]
    else:
        out += ["Core clock in the log: 996 MHz, as the page assumes.", ""]

    head = ["case", "path", "measured ns/covered px"]
    if other:
        head += ["measured cycles/covered px", "floor cycles/px",
                 "question above ns/px at 996 MHz (not compared)"]
    else:
        head += ["floor ns/px", "question above ns/px"]
    head.append("verdict")
    out += ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]

    counts = {}
    for case in cases:
        bound = None
        if build:
            for label in ("both builds", build, RAM):
                bound = bound or tables[case["path"], label].get(case["name"])
        ns = case["median"] / case["covered"]
        row = [case["name"], case["path"], "%.2f" % ns]
        if other:
            # Raw cycles of CASE-CYCLES; a log with a clock always has them.
            cyc = case["cycles"] / case["covered"]
            row.append("%.2f" % cyc)
        if bound is None:
            row += ["-", "-"]
            verdict = "no bound"
        else:
            floor_cycles, floor_ns, above_ns = bound
            if other:
                row += ["%.1f" % floor_cycles, "%g" % above_ns]
                if cyc < floor_cycles:
                    verdict = "below floor (wrong until explained)"
                else:
                    verdict = "not below floor; question above not compared"
            else:
                row += ["%.1f" % floor_ns, "%g" % above_ns]
                if ns < floor_ns:
                    verdict = "below floor (wrong until explained)"
                elif ns > above_ns:
                    verdict = "above (explain first)"
                else:
                    verdict = "inside (plausible, not confirmed)"
        key = verdict.split(" (")[0]
        counts[key] = counts.get(key, 0) + 1
        out.append("| " + " | ".join(row + [verdict]) + " |")

    out += ["", "%d cases: %s." % (len(cases), ", ".join(
        "%d %s" % (n, k) for k, n in counts.items()))]
    out.append("A result inside the bounds is plausible, not confirmed "
               "(section 9 of the page lists faults the bounds do not catch).")
    if any(case["name"].endswith(RAM_SUFFIX) for case in cases):
        out.append("%s cases are of the RAM image: a D-cache that is off may stay inside "
                   "these bounds, so read the CACHE line of the console log first." % RAM_SUFFIX)
    return "\n".join(out), counts.get("inside", 0) == len(cases)


def read(path):
    with open(path, "rb") as f:
        return f.read().decode("utf-8", "replace")


def main(argv):
    ap = argparse.ArgumentParser(prog=PROG + ".py", allow_abbrev=False,
                                 description="Check an RT1170 blend log against the bounds.")
    ap.add_argument("--page", default=PAGE, help="the page with the bounds tables")
    ap.add_argument("log", metavar="LOG")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    what = args.page
    try:
        tables = read_page(read(what))
        what = args.log
        output, hz, cases = parse(read(what))
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    except Bad as e:
        print("%s: %s: %s" % (PROG, what, e), file=sys.stderr)
        return 2
    text, inside = check(output, hz, cases, tables)
    print(text)
    return 0 if inside else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
