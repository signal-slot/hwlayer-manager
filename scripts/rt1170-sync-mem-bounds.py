#!/usr/bin/env python3
"""Check an RT1170 memory or sync bench log against the bounds worked out
before the measurement.

Usage: rt1170-sync-mem-bounds.py [--page PAGE] LOG

The bounds are read from the cycle columns of the tables of
docs/rt1170-sync-mem-expectation.md (sections "Sync bench: bounds" and "Memory
bench: bounds"); this file holds none of them. See
rt1170-sync-mem-bounds-README.md. Exit 0: every case is within its bounds
(plausible, not confirmed); 1: a case is below the floor, above the question
figure, not fully judged or without a bound, or a case of the page is not in
the log; 2: usage or read error, a log that does not parse, was cut or reports
a failure, or a page without a needed table.
"""
import argparse
import os
import re
import sys

PROG = "rt1170-sync-mem-bounds"
PAGE = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir,
                    "docs", "rt1170-sync-mem-expectation.md")

# What the page's figures assume (its sections 2 and 7).
PAGE_HZ = 996000000
PAGE_DCACHE = 32768
BOARD = "mimxrt1170_evk"

OPS = ("blend", "rect", "ranges-list", "ranges-flush", "ranges-total", "all")

# Anything before the first keyword on a line is dropped; other lines are ignored.
KEYWORD = re.compile(r"SYNC-BENCH |SYNC-DONE |MEM-BENCH |MEM-DONE |MEM-ERROR |MEM case=")

SECTIONS = {"sync": "Sync bench: bounds", "mem": "Memory bench: bounds"}
FLOOR, ABOVE_COL, SET_BY = "floor, cycles", "question above, cycles", "floor set by"
COLUMNS = {
    "sync": ("case", "`op`", FLOOR, ABOVE_COL, "floor, us", "question above, us", SET_BY),
    "mem": ("case", FLOOR, ABOVE_COL, "floor per unit", "question above per unit", "unit",
            "all hits, at most, cycles", SET_BY),
}

WITHIN = "within"
BELOW = "below the floor (wrong)"
ABOVE = "above the question figure (needs an explanation)"
NONE = "no bound given"
NOT_JUDGED = "not judged"
FLOOR_ONLY = "not below the floor; question figure not compared"
ABOVE_ONLY = "not above the question figure; floor not judged"

NUMBER = r"[0-9]+"


class Bad(Exception):
    pass


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def read_page(text):
    """{app: {(case, op or None): (floor, question above, floor set by)}}

    A table is found by its "## ... bounds" heading and its column names, never
    by its number or its place in the file.
    """
    found = {}
    app = None
    lines = [line.strip() for line in text.split("\n")]
    i, fenced = 0, False
    while i < len(lines):
        line = lines[i]
        i += 1
        if line.startswith("```"):
            fenced = not fenced
        if fenced:
            continue
        if line.startswith("## "):
            title = re.sub(r"^##\s+(?:[0-9]+\.\s+)?", "", line)
            app = next((a for a, t in SECTIONS.items() if t == title), None)
        elif line.startswith("#") and not line.startswith("###"):
            app = None
        elif line.startswith("|"):
            block = [(i, line)]
            while i < len(lines) and lines[i].startswith("|"):
                block.append((i + 1, lines[i]))
                i += 1
            head = cells(line)
            if app and all(c in head for c in COLUMNS[app]):
                if app in found:
                    raise Bad("line %d: second table in %r" % (block[0][0], SECTIONS[app]))
                found[app] = read_rows(app, head, block[2:])
    for app, title in SECTIONS.items():
        if not found.get(app):
            raise Bad("no table in section %r with the columns %s"
                      % (title, "; ".join(COLUMNS[app])))
    return found


def read_rows(app, head, block):
    rows, case = {}, None
    for no, line in block:
        row = cells(line)
        if len(row) != len(head):
            raise Bad("line %d: %d cells, the table has %d columns" % (no, len(row), len(head)))
        row = dict(zip(head, row))
        op = None
        if app == "sync":
            # The case is named in its first row only.
            case = row["case"].strip("`") or case
            op = row["`op`"].strip("`")
            if op not in OPS:
                raise Bad("line %d: unknown op %r" % (no, op))
        else:
            case = row["case"].strip("`")
        if not case or (case, op) in rows:
            raise Bad("line %d: missing or repeated case" % no)
        if not all(re.fullmatch(NUMBER, row[c]) for c in (FLOOR, ABOVE_COL)):
            raise Bad("line %d: a bound is not a whole number" % no)
        if row[SET_BY] not in ("core", "memory"):
            raise Bad("line %d: %r is neither core nor memory" % (no, SET_BY))
        rows[case, op] = (int(row[FLOOR]), int(row[ABOVE_COL]), row[SET_BY])
    return rows


def fields(line, prefix, wanted, where):
    """The wanted key=value fields after prefix; other key=value fields are ignored.

    wanted: {key: pattern of its value}.
    """
    got = {}
    ok = line.startswith(prefix + " ")
    for token in line[len(prefix):].split() if ok else []:
        key, eq, value = token.partition("=")
        if not eq or not key or not value or key in got:
            ok = False
        elif key in wanted:
            ok = ok and re.fullmatch(wanted[key], value) is not None
            got[key] = value
    if not ok or set(got) != set(wanted):
        raise Bad("%s: malformed line: %r" % (where, line))
    return got


ANY = r"\S+"
HEADER = {"board": ANY, "core_hz": NUMBER, "clock_from": r"m7_root|sys_clock",
          "dcache": r"on|off", "icache": r"on|off", "dcache_bytes": NUMBER,
          "iterations": NUMBER}
DONE = {"status": r"ok|fail", "cases": NUMBER, "errors": NUMBER}
FIGURES = {"cycles_min": NUMBER, "cycles_median": NUMBER, "cycles_max": NUMBER}


def median_of(got, line):
    low, median, high = (int(got[k]) for k in FIGURES)
    if not 0 < low <= median <= high:
        raise Bad("impossible figures: %r" % line)
    return median


def parse(text):
    """Returns (app, header, {(case, op or None): cycles_median}, read overhead)."""
    app = header = done = overhead = None
    cases, medians, checked, clocks = set(), {}, set(), []

    for no, raw in enumerate(text.split("\n"), 1):
        start = KEYWORD.search(raw)
        if not start:
            continue
        line = raw[start.start():].rstrip()
        where = "line %d" % no
        this = "mem" if line.startswith("MEM") else "sync"
        if app not in (None, this):
            raise Bad("%s: lines of both apps in one log" % where)
        app = this
        if line.startswith(("MEM-ERROR ", "SYNC-BENCH error ")):
            raise Bad("%s: the app reported a failure: %r" % (where, line))
        if line.startswith(("MEM-BENCH ", "SYNC-BENCH v1 ")):
            if header:
                raise Bad("%s: second header (a reset, or two runs)" % where)
            header = fields(line, "MEM-BENCH v1" if app == "mem" else "SYNC-BENCH v1",
                            HEADER, where)
            continue
        if line.startswith("SYNC-BENCH info "):
            # Not key=value throughout: only the two figures used are read.
            if line.startswith("SYNC-BENCH info dwt "):
                m = re.search(r" read_overhead_cycles=([0-9]+)(?= |$)", line)
                if not m or overhead is not None:
                    raise Bad("%s: malformed or second dwt line: %r" % (where, line))
                overhead = int(m.group(1))
            m = re.match(r"SYNC-BENCH info clock m7_root_hz=([0-9]+) "
                         r"sys_clock_hw_cycles_per_sec=([0-9]+) ", line)
            if m:
                clocks.append(m.groups())
            continue
        if not header or done:
            raise Bad("%s: line before the header or after the done line: %r" % (where, line))
        if line.startswith(("MEM-DONE ", "SYNC-DONE ")):
            done = fields(line, line.split()[0], DONE, where)
        elif app == "mem":
            wanted = dict(FIGURES, case=ANY, region=ANY, op=ANY, bytes=NUMBER)
            got = fields(line, "MEM", wanted, where)
            name = got["case"]
            if name != "%s-%s-%s" % (got["region"], got["op"], got["bytes"]):
                raise Bad("%s: case name does not match its fields: %r" % (where, line))
            if name in cases:
                raise Bad("%s: case twice: %s" % (where, name))
            cases.add(name)
            medians[name, None] = median_of(got, line)
        elif line.startswith("SYNC-BENCH case="):
            # dst, src and the rest of the facts are not judged here.
            name = fields(line, "SYNC-BENCH", {"case": ANY}, where)["case"]
            if name in cases:
                raise Bad("%s: case twice: %s" % (where, name))
            cases.add(name)
        elif line.startswith("SYNC-BENCH time "):
            got = fields(line, "SYNC-BENCH time", dict(FIGURES, case=ANY, op=ANY), where)
            key = got["case"], got["op"]
            if key[0] not in cases or key[1] not in OPS or key in medians:
                raise Bad("%s: out of place or repeated time line: %r" % (where, line))
            medians[key] = median_of(got, line)
        elif line.startswith("SYNC-BENCH check "):
            got = fields(line, "SYNC-BENCH check",
                         {"case": ANY, "rect": ANY, "ranges": ANY, "all": ANY,
                          "control": ANY}, where)
            name = got["case"]
            if name not in cases or name in checked:
                raise Bad("%s: out of place or repeated check line: %r" % (where, line))
            if (got["rect"], got["ranges"], got["all"]) != ("ok",) * 3 \
                    or got["control"] not in ("differs", "none"):
                raise Bad("%s: the check of a case is not ok: %r" % (where, line))
            checked.add(name)
        else:
            raise Bad("%s: malformed line: %r" % (where, line))

    if not header:
        raise Bad("no MEM-BENCH v1 or SYNC-BENCH v1 header: not a log of these apps")
    if not done:
        raise Bad("no done line: the run did not finish or the capture was cut")
    if done["status"] != "ok" or int(done["errors"]) != 0:
        raise Bad("the app reported a failure: status=%s errors=%s"
                  % (done["status"], done["errors"]))
    if not cases or len(cases) != int(done["cases"]):
        raise Bad("the done line says %s cases, the log has %d" % (done["cases"], len(cases)))
    if int(header["core_hz"]) == 0:
        raise Bad("core_hz is 0")
    if app == "sync":
        for name in sorted(cases):
            missing = [op for op in OPS if (name, op) not in medians]
            if missing or name not in checked:
                raise Bad("case %s: no %s line" % (name, "time %s" % missing[0]
                                                   if missing else "check"))
        if overhead is None:
            raise Bad("no 'SYNC-BENCH info dwt' line with read_overhead_cycles")
        for clock in clocks:
            if int(clock[header["clock_from"] == "sys_clock"]) != int(header["core_hz"]):
                raise Bad("core_hz of the header and the info clock line differ")
    return app, header, medians, overhead


def check(app, header, medians, overhead, table):
    """Returns the report and whether every case is within its bounds."""
    board, hz = header["board"], int(header["core_hz"])
    size = int(header["dcache_bytes"])
    rt1170 = board.startswith(BOARD)
    caches = header["dcache"] == "on" and header["icache"] == "on"
    out = ["Table: RT1170 %s bench cycles_median against the bounds of "
           "docs/rt1170-sync-mem-expectation.md. The bounds are inferred, not measured. "
           "Timing evidence only, never M1 to M3." % ("memory" if app == "mem" else "sync"),
           "", "Board %s, core %d Hz, D-cache %s (%d bytes), I-cache %s."
           % (board, hz, header["dcache"], size, header["icache"]), ""]
    if not rt1170:
        out += ["The bounds are for the RT1170; board %s is not one. No row is judged."
                % board, ""]
    if rt1170 and size != PAGE_DCACHE:
        out += ["dcache_bytes is %d, not %d: the 'all' figures and the memory floors are not "
                "judged. A clean by set and way does one operation per line of the cache, and "
                "a memory floor takes off what the cache can hide; the page worked both out "
                "for %d bytes. Recalculate them (section 7 of the page)."
                % (size, PAGE_DCACHE, PAGE_DCACHE), ""]
    if rt1170 and hz != PAGE_HZ:
        out += ["Core clock %d Hz, not the page's %d Hz: memory floors and question figures "
                "hold line transfer times turned into cycles at 996 MHz. They are not "
                "compared; only the core floors are." % (hz, PAGE_HZ), ""]
    if rt1170 and not caches:
        out += ["A cache is off: the run is not valid for the page (section 7). The question "
                "figures are not compared.", ""]

    sync = app == "sync"
    head = ["case"] + (["op"] if sync else []) + [
        "cycles_median", FLOOR, ABOVE_COL, "verdict", "note"]
    out += ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    counts = {}
    for key, median in medians.items():
        name, op = key
        bound = table.get(key)
        shown, note = ["-", "-"], "-"
        if bound is None:
            verdict = NONE
        else:
            floor, above, set_by = bound
            shown = [str(floor), str(above)]
            floor_ok = rt1170 and not (size != PAGE_DCACHE and (op == "all" or set_by == "memory")) \
                and not (hz != PAGE_HZ and set_by == "memory")
            above_ok = rt1170 and caches and hz == PAGE_HZ \
                and not (size != PAGE_DCACHE and op == "all")
            excess = median
            if op == "ranges-flush" and name.split(".")[0].endswith("-empty"):
                # About 10 instructions: the span is mostly the read of the counter.
                excess = median - overhead
                note = ("read_overhead_cycles=%d, median minus it: %d. The question figure "
                        "is compared with that difference" % (overhead, excess))
            if floor_ok and median < floor:
                verdict = BELOW
            elif above_ok and excess > above:
                verdict = ABOVE
            elif floor_ok and above_ok:
                verdict = WITHIN
            elif floor_ok:
                verdict = FLOOR_ONLY
            elif above_ok:
                verdict = ABOVE_ONLY
            else:
                verdict = NOT_JUDGED
        counts[verdict] = counts.get(verdict, 0) + 1
        out.append("| " + " | ".join([name] + ([op] if sync else [])
                                     + [str(median)] + shown + [verdict, note]) + " |")

    out += ["", "%d rows: %s." % (len(medians), ", ".join(
        "%d %s" % (n, v) for v, n in counts.items()))]
    missing = [" ".join(k for k in key if k) for key in table if key not in medians]
    if missing:
        out.append("Rows of the page that the log has no figure for: %s." % ", ".join(missing))
    out.append("A figure within its bounds is plausible, not confirmed. For one outside them, "
               "see section 7 of the page.")
    return "\n".join(out), counts.get(WITHIN, 0) == len(medians) and not missing


def read(path):
    with open(path, "rb") as f:
        return f.read().replace(b"\0", b"").decode("utf-8", "replace")


def main(argv):
    ap = argparse.ArgumentParser(
        prog=PROG + ".py", allow_abbrev=False,
        description="Check an RT1170 memory or sync bench log against the bounds.")
    ap.add_argument("--page", default=PAGE, help="the page with the bounds tables")
    ap.add_argument("log", metavar="LOG")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    what = args.page
    try:
        tables = read_page(read(what))
        what = args.log
        app, header, medians, overhead = parse(read(what))
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    except Bad as e:
        print("%s: %s: %s" % (PROG, what, e), file=sys.stderr)
        return 2
    text, within = check(app, header, medians, overhead, tables[app])
    print(text)
    return 0 if within else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
