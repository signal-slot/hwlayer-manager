#!/usr/bin/env python3
"""Compare the two images of tests/board/rt1170_tcm_bench with what was expected.

Usage: rt1170-tcm-compare.py --flash-rev COMMIT --itcm-rev COMMIT [--page PAGE] LOG LOG

The two console logs (code in flash, code in ITCM, in either order) are read by
rt1170-blend-bench-report.py. The pairs of placements and their expected ranges
are read from table 11.1 of docs/rt1170-blend-expectation.md; this file holds
no range. See rt1170-tcm-compare-README.md. Exit 0: table printed, whatever the
readings; 1: the logs are refused (the reason goes to stderr, nothing to
stdout); 2: usage or read error, or a page whose table is not understood.
"""
import argparse
import importlib.util
import itertools
import os
import re
import sys
from decimal import Decimal

PROG = "rt1170-tcm-compare"

HERE = os.path.dirname(os.path.abspath(__file__))
PAGE = os.path.join(HERE, os.pardir, "docs", "rt1170-blend-expectation.md")

# The clock the page's figures assume.
PAGE_HZ = 996000000

APP = "rt1170_tcm_bench"
AXES = ("code", "stack", "src")
IMAGES = ("flash", "itcm")

CASE = re.compile(
    r"(?P<size>[0-9]+x[0-9]+)-(?P<kind>[a-z0-9]+)-blend\.code-(?P<code>flash|itcm)"
    r"\.stack-(?P<stack>[a-z0-9]+)\.src-(?P<src>[a-z0-9-]+)$")
MINUS = re.compile(r"`([^`]+)` minus `([^`]+)`$")
TICKED = re.compile(r"`([^`]+)`$")
RANGE = re.compile(r"(?:[^:]*: )?(-?[0-9]+(?:\.[0-9]+)?) to (-?[0-9]+(?:\.[0-9]+)?)$")
NO_RANGE = re.compile(r"none(?: \([^)]*\))?$")


def load_report():
    path = os.path.join(HERE, "rt1170-blend-bench-report.py")
    spec = importlib.util.spec_from_file_location("rt1170_blend_bench_report", path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True  # leave no __pycache__ in scripts/
    spec.loader.exec_module(module)
    return module


report = load_report()


class Bad(Exception):
    """The logs are refused."""


class PageError(Exception):
    pass


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def find_table(text):
    """[(line number, {column: cell})] of the comparison table of the page.

    Found by its column names, not by its place: the first starts with
    "comparison", and "kind", "the rest" and "bounds" are among the others.
    """
    lines = text.split("\n")
    found = []
    i, fenced = 0, False
    while i < len(lines):
        line = lines[i].strip()
        i += 1
        if line.startswith("```"):
            fenced = not fenced
        if fenced or not line.startswith("|"):
            continue
        block = [(i, line)]
        while i < len(lines) and lines[i].strip().startswith("|"):
            block.append((i + 1, lines[i].strip()))
            i += 1
        head = cells(block[0][1])
        if not (head[0].startswith("comparison")
                and {"kind", "the rest", "bounds"} <= set(head)):
            continue
        head[0] = "comparison"
        rows = []
        for no, row in block[2:]:
            row = cells(row)
            if len(row) != len(head):
                raise PageError("line %d: %d cells, the table has %d columns"
                                % (no, len(row), len(head)))
            rows.append((no, dict(zip(head, row))))
        found.append(rows)
    if len(found) != 1 or not found[0]:
        raise PageError("need one table with the columns comparison, kind, the rest and "
                        "bounds, with rows; found %d" % len(found))
    return found[0]


def placement(token, no):
    """'stack-dtcm.src-sdram' -> {'stack': 'dtcm', 'src': 'sdram'}"""
    out = {}
    for part in token.split("."):
        axis, _, value = part.partition("-")
        if axis not in AXES or not value or axis in out:
            raise PageError("line %d: not a placement: %r" % (no, token))
        out[axis] = value
    return out


def read_page(text):
    """The pairs of the table, in its order: dicts with comparison, kind, first,
    second (full placements), cell (the bounds as written) and range (a pair of
    Decimal in ms, or None). An axis a row does not name takes every value the
    table has for it, the same on both sides."""
    rows = []
    label = compared = None
    for no, row in find_table(text):
        if row["comparison"]:
            cell = row["comparison"]
            label = re.match(r"\*\*(.+?):\*\* ", cell)
            m = MINUS.match(cell[label.end():]) if label else None
            if not m:
                raise PageError("line %d: comparison not understood: %r" % (no, cell))
            label = label.group(1)
            compared = (placement(m.group(1), no), placement(m.group(2), no))
            if set(compared[0]) != set(compared[1]) or compared[0] == compared[1]:
                raise PageError("line %d: the two sides do not compare: %r" % (no, cell))
        if compared is None:
            raise PageError("line %d: the first row names no comparison" % no)

        kind = TICKED.match(row["kind"])
        if not kind and row["kind"] != "both":
            raise PageError("line %d: kind not understood: %r" % (no, row["kind"]))
        rest, fixed = row["the rest"], {}
        if TICKED.match(rest):
            fixed = placement(TICKED.match(rest).group(1), no)
            if set(fixed) & set(compared[0]):
                raise PageError("line %d: 'the rest' repeats a compared part: %r" % (no, rest))
        elif rest not in ("", "all four"):
            raise PageError("line %d: 'the rest' not understood: %r" % (no, rest))

        bounds = RANGE.match(row["bounds"])
        if bounds:
            bounds = (Decimal(bounds.group(1)), Decimal(bounds.group(2)))
            if bounds[0] > bounds[1]:
                raise PageError("line %d: the range is reversed" % no)
        elif not NO_RANGE.match(row["bounds"]):
            raise PageError("line %d: bounds not understood: %r" % (no, row["bounds"]))
        rows.append({"no": no, "comparison": label, "kind": kind and kind.group(1),
                     "sides": compared, "fixed": fixed, "rest": rest,
                     "cell": row["bounds"], "range": bounds})

    kinds = list(dict.fromkeys(r["kind"] for r in rows if r["kind"]))
    values = {a: {} for a in AXES}  # dicts as ordered sets
    values["code"] = dict.fromkeys(IMAGES)
    for row in rows:
        for side in row["sides"] + (row["fixed"],):
            for axis, value in side.items():
                values[axis][value] = None

    pairs = []
    for row in rows:
        free = [a for a in AXES if a not in row["sides"][0] and a not in row["fixed"]]
        combos = list(itertools.product(*(values[a] for a in free)))
        if row["rest"] == "all four" and len(combos) != 4:
            raise PageError("line %d: 'all four' gives %d placements" % (row["no"], len(combos)))
        if row["rest"] == "" and free:
            raise PageError("line %d: empty 'the rest', but %s not named"
                            % (row["no"], ", ".join(free)))
        for kind in [row["kind"]] if row["kind"] else kinds:
            for combo in combos:
                both = dict(row["fixed"], **dict(zip(free, combo)))
                first, second = (dict(side, **both) for side in row["sides"])
                pairs.append({"comparison": row["comparison"], "kind": kind, "first": first,
                              "second": second, "cell": row["cell"], "range": row["range"]})
    return pairs


def name_of(place):
    return ".".join("%s-%s" % (a, place[a]) for a in AXES)


def read_log(path, text):
    """One image's log: its code placement, clock, board and cases by
    (kind, placement)."""
    try:
        run, *rest = report.parse(text, tcm=True)
        cases = report.validate(run, *rest)
    except report.Bad as e:
        raise Bad("%s: %s" % (path, e))
    if run["app"]["app"] != APP:
        raise Bad("%s: a log of %s, not of %s" % (path, run["app"]["app"], APP))
    by_place, codes = {}, set()
    for case in cases:
        m = CASE.match(case["name"])
        if not m or m.group("code").upper() != case["code"] or case["path"] != "blend":
            raise Bad("%s: case %s: name, code= or path= is not what %s prints"
                      % (path, case["name"], APP))
        codes.add(m.group("code"))
        key = (m.group("kind"), name_of(m.groupdict()))
        if key in by_place:
            raise Bad("%s: two cases for %s %s" % ((path,) + key))
        by_place[key] = case
    if len(codes) != 1:
        raise Bad("%s: cases of more than one image" % path)
    return {"path": path, "code": codes.pop(), "hz": int(run["clock"]["hz"]),
            "board": run["app"]["board"], "cases": by_place}


def join(logs):
    """Refuses two logs that do not belong together; returns all cases."""
    one, two = logs
    if one["code"] == two["code"]:
        raise Bad("both logs are of the same image (code in %s): need one of the flash "
                  "image and one of the ITCM image" % one["code"])
    if one["hz"] != two["hz"]:
        raise Bad("different clocks: %d Hz in %s, %d Hz in %s"
                  % (one["hz"], one["path"], two["hz"], two["path"]))
    # The same cases but for the code placement, with the same sizes.
    sizes = []
    for log in logs:
        sizes.append({(kind, place.split(".", 1)[1]): (c["name"].split("-", 1)[0], c["dst"],
                                                       c["src"], c["covered"])
                      for (kind, place), c in log["cases"].items()})
    differ = sorted(k for k in set(sizes[0]) | set(sizes[1])
                    if sizes[0].get(k) != sizes[1].get(k))
    if differ:
        raise Bad("different case sizes or cases: %s"
                  % ", ".join("%s %s" % k for k in differ))
    return {**one["cases"], **two["cases"]}


def ms(ns):
    return "%.3f" % (ns / 1000000)


def reading(diff, spread, bounds, hz):
    """diff and spread in ns, bounds in ms."""
    if abs(diff) <= spread:
        return "not resolved"
    if bounds is None:
        return "resolved; the page gives no range"
    if hz != PAGE_HZ:
        return "resolved; the page gives no range at this clock"
    if diff < bounds[0] * 1000000:
        return "outside the expected range (below)"
    if diff > bounds[1] * 1000000:
        return "outside the expected range (above)"
    return "inside the expected range"


def table(pairs, logs, cases, revs):
    by_code = {log["code"]: log for log in logs}
    hz = logs[0]["hz"]
    out = ["Table: RT1170 tcm-bench, differences between placements against table 11.1 of "
           "docs/rt1170-blend-expectation.md (ranges inferred before any measurement). "
           "Difference = first ns_median - second ns_median; spread = ns_max - ns_min.", ""]
    for code in IMAGES:
        out.append("- %s image: source revision `%s` (as given, not in the log), board `%s`"
                   % (code, revs[code], by_code[code]["board"]))
    out.append("- core clock: %d Hz%s" % (hz, "" if hz == PAGE_HZ else
               ", not the page's 996 MHz: its ranges are shown and not compared"))
    head = ["comparison", "kind", "first", "second", "first ns_median", "second ns_median",
            "difference ms", "first spread ms", "second spread ms", "expected range ms",
            "reading"]
    out += ["", "| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    for pair in pairs:
        sides = []
        for which in ("first", "second"):
            name = name_of(pair[which])
            case = cases.get((pair["kind"], name))
            if case is None:
                raise Bad("the page's table names %s %s, which the logs do not have"
                          % (pair["kind"], name))
            sides.append((name, case))
        (a_name, a), (b_name, b) = sides
        if a["covered"] != b["covered"]:
            raise Bad("different case sizes: %s %s covered %d pixels, %s covered %d"
                      % (pair["kind"], a_name, a["covered"], b_name, b["covered"]))
        diff = a["median"] - b["median"]
        spreads = [a["max"] - a["min"], b["max"] - b["min"]]
        out.append("| " + " | ".join([
            pair["comparison"], pair["kind"], a_name, b_name, str(a["median"]),
            str(b["median"]), ms(diff), ms(spreads[0]), ms(spreads[1]), pair["cell"],
            reading(diff, max(spreads), pair["range"], hz)]) + " |")
    out += ["", "\"not resolved\": the difference does not exceed the larger of the two "
            "spreads. A range holds only under the assumptions of section 11 of the page; "
            "\"refills only\" leaves the load latency out. Timing evidence only: never M1 to "
            "M3, and not the M3-06 choice."]
    return "\n".join(out)


def commit(text):
    if not re.fullmatch(r"[0-9a-fA-F]{7,40}", text):
        raise argparse.ArgumentTypeError("not a commit hash of 7 to 40 hex digits: %r" % text)
    return text.lower()


def read(path):
    with open(path, "rb") as f:
        return f.read().decode("utf-8", "replace")


def main(argv):
    ap = argparse.ArgumentParser(prog=PROG + ".py", allow_abbrev=False,
                                 description="Compare the two RT1170 tcm-bench images.")
    ap.add_argument("--flash-rev", required=True, type=commit, metavar="COMMIT",
                    help="repository commit the flash image was built from")
    ap.add_argument("--itcm-rev", required=True, type=commit, metavar="COMMIT",
                    help="repository commit the ITCM image was built from")
    ap.add_argument("--page", default=PAGE, help="the page with table 11.1")
    ap.add_argument("logs", metavar="LOG", nargs=2, help="console log of one image")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    try:
        page = read(args.page)
        texts = [(path, read(path)) for path in args.logs]
        pairs = read_page(page)
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    except PageError as e:
        print("%s: %s: %s" % (PROG, args.page, e), file=sys.stderr)
        return 2
    try:
        logs = [read_log(path, text) for path, text in texts]
        # An abbreviated hash matches the full one.
        a, b = args.flash_rev, args.itcm_rev
        if not (a.startswith(b) or b.startswith(a)):
            raise Bad("different source revisions: flash image %s, ITCM image %s" % (a, b))
        cases = join(logs)
        text = table(pairs, logs, cases, {"flash": a, "itcm": b})
    except Bad as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 1
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
