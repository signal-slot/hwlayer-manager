#!/usr/bin/env python3
"""Check an RT1170 frame, engine or producer bench log against the bounds
worked out before the measurement.

Usage: rt1170-frame-bounds.py [--page PAGE] LOG

The bounds are read from the tables of section 12 of
docs/rt1170-blend-expectation.md; what the page says only in prose is in PROSE
below. The log is parsed and refused by rt1170-frame-bench-report.py or
rt1170-engine-producer-report.py. See rt1170-frame-bounds-README.md.
Exit 0: every row that the page bounds is inside; 1: a finding (a row below
the floor or above the question figure, or without a bound the page does not
itself leave out); 2: usage or read error, a refused log or a page without a
needed table.
"""
import argparse
import importlib.util
import os
import re
import sys

PROG = "rt1170-frame-bounds"
HERE = os.path.dirname(os.path.abspath(__file__))
PAGE = os.path.join(HERE, os.pardir, "docs", "rt1170-blend-expectation.md")


def load(name):
    """A sibling report script as a module (its name has hyphens)."""
    spec = importlib.util.spec_from_file_location(
        name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


sys.dont_write_bytecode = True
FRAME = load("rt1170-frame-bench-report")
EP = load("rt1170-engine-producer-report")

# What section 12 says in prose only: key -> (section, the page's words). The
# test checks that each still occurs in that section of the page.
PROSE = {
    "clock": ("When a figure falls outside its bounds", "`hz=` in the `CLOCK` line is 996000000"),
    "lines-not-read": ("Producer bench",
                       "a `fill` or `gradient` that first reads each line of D cannot be faster "
                       "than 9.225 ms at 720x1280 (10.0 ns per pixel). A figure below that shows "
                       "that most lines were not read."),
    "gradient-fill": ("Producer bench",
                      "In SDRAM, `gradient` should be no faster than `fill`, and close to it if "
                      "memory is the limit."),
    "blender": ("Engine bench",
                "**No bound for the span `blender`**, warm or cold. It is 6 instructions between "
                "two reads of `CYCCNT`, and the cost of such a read is not in the sources. Compare "
                "it with `read_overhead_cycles` in the `DWT` line."),
    "excluded": ("One composed frame against the panel",
                 "With the bench's cleans and every other term at its floor, a frame is excluded "
                 "as soon as one of these is exceeded"),
    "sum": ("One composed frame against the panel",
            "The frame bench answers the sum directly: `ns_median` and `ns_max` of "
            "`360x640-opaque+draw_clean` and `360x640-premul+draw_clean` against the period."),
}
PAGE_HZ = 996000000
# PROSE["lines-not-read"]: the figure, and the rows it speaks of.
LINES_NOT_READ_MS = 9.225
LINES_NOT_READ_CASE = re.compile(r"(?:fill|gradient)-720x1280-sdram-")

# Rows of the "figure | most likely meaning | look at" table that are used.
FIGURES = {
    "redraw-below": "a redraw below its floor",
    "redraw-above": "a redraw above its question figure",
    "warm-below": "a warm engine case below its floor",
    "cold-below": "a cold case below its floor",
    "twin": "a warm engine case near its cold twin",
    "frame-blend": "`blend` of the frame bench away from `360x640-*` of `rt1170_blend_bench` "
                   "(720x1280 build)",
    "clean": "`clean` of `360x640-premul` close to that of `360x640-opaque`",
    "frame-sum": "a whole frame far from the sum of the single benches",
}

WITHIN, BELOW, NONE = "within", "below the floor", "no bound given"
# A figure over the pessimistic estimate is not 'within'.
ABOVE = "above the question figure"

NUMBER = r"[0-9]+(?:\.[0-9]+)?"


class Bad(Exception):
    pass


def plain(text):
    return " ".join(text.split())


def sections(text):
    """{heading without its number: the lines under it}, for ### headings."""
    found, current = {}, None
    for line in text.split("\n"):
        if line.startswith("#"):
            m = re.match(r"###\s+(?:[0-9.]+\s+)?(.*?)\s*$", line)
            current = m.group(1) if m else None
            if current is not None:
                if current in found:
                    raise Bad("second section %r" % current)
                found[current] = []
        elif current is not None:
            found[current].append(line)
    return found


def tables(lines):
    """Every table of a section as (head, rows of cells)."""
    block = []
    for line in [x.strip() for x in lines] + [""]:
        if line.startswith("|"):
            block.append([c.strip() for c in line.strip("|").split("|")])
        elif block:
            head, rows = block[0], block[2:]
            if any(len(r) != len(head) for r in rows):
                raise Bad("a row of the table %r has another number of cells" % " | ".join(head))
            yield head, rows
            block = []


def find(secs, section, columns, count=1):
    found = [t for t in tables(secs.get(section, [])) if all(c in t[0] for c in columns)]
    if len(found) != count or not all(rows for _, rows in found):
        raise Bad("section %r: %d table(s) with the columns %s, not %d"
                  % (section, len(found), ", ".join(columns), count))
    return found


def number(text, what):
    m = re.fullmatch(r"(%s)(?: \(core\))?" % NUMBER, text.replace("**", "").strip())
    if not m:
        raise Bad("%s: not a number: %r" % (what, text))
    return float(m.group(1))


def quoted(text, what):
    m = re.search(r"`([^`]+)`", text)
    if not m:
        raise Bad("%s: no name in backticks: %r" % (what, text))
    return m.group(1)


def put(store, key, value, what):
    if key in store:
        raise Bad("%s: second row for %s" % (what, key))
    store[key] = value


def read_producer(secs):
    """{case: (floor ns, question-above ns)}"""
    cols = ("D in", "redraw", "path", "floor, ms", "question above, ms")
    [(head, rows)] = find(secs, "Producer bench", cols)
    bounds, where, op = {}, None, None
    for cells in rows:
        row = dict(zip(head, cells))
        if row["D in"]:
            m = re.match(r"(SDRAM|OCRAM)[0-9]*, ([0-9]+x[0-9]+)$", row["D in"])
            if not m:
                raise Bad("producer table: 'D in' not understood: %r" % row["D in"])
            where = "%s-%s" % (m.group(2), m.group(1).lower())
        if row["redraw"]:
            op = quoted(row["redraw"], "producer table")
        if where is None or op is None:
            raise Bad("producer table: the first row names no D or redraw")
        name = "%s-%s-%s" % (op, where, quoted(row["path"], "producer table"))
        put(bounds, name, tuple(1e6 * number(row[c], name) for c in cols[3:]), "producer table")
    return bounds


def read_engine(secs):
    """{(case, span or -): (floor ns, question-above ns)}"""
    cols = ("case or span", "floor, us", "question above, us")
    bounds = {}
    for head, rows in find(secs, "Engine bench", cols, count=2):
        case = None
        for cells in rows:
            row = dict(zip(head, cells))
            name = quoted(row[cols[0]], "engine table")
            if row[cols[0]].startswith("its "):
                if case is None:
                    raise Bad("engine table: a span before any case")
                key = (case, name)
            else:
                case, key = name, (name, "-")
            put(bounds, key, tuple(1e3 * number(row[c], name) for c in cols[1:]), "engine table")
    return bounds


def read_frame(secs):
    """{(case, span or -): (floor ns, question-above ns)}"""
    [(head, rows)] = find(secs, "Frame bench", ("span",))
    cases = [quoted(c, "frame table head") for c in head[1:]]
    wanted = {c.replace("+draw_clean", "") for c in FRAME.SPANS_OF_CASE}
    if head[0] != "span" or set(cases) != wanted or len(cases) != len(wanted):
        raise Bad("frame table: its columns are not the cases %s" % ", ".join(sorted(wanted)))
    spans = {}
    for cells in rows:
        label = cells[0].replace("**", "")
        if label.startswith("whole frame"):
            span = "-+draw_clean" if "+draw_clean" in label else "-"
        else:
            span = quoted(label, "frame table")
        put(spans, span, cells[1:], "frame table")
    names = {s for used in FRAME.SPANS_OF_CASE.values() for s in used}
    if set(spans) != names | {"-", "-+draw_clean"}:
        raise Bad("frame table: its rows are not the app's spans and the two whole frames")
    bounds = {}
    for name, used in FRAME.SPANS_OF_CASE.items():
        base = name.replace("+draw_clean", "")
        column = cases.index(base)
        for span in ("-",) + used:
            key = "-+draw_clean" if span == "-" and base != name else span
            cell = spans[key][column].replace("**", "").strip()
            if cell == "none":
                raise Bad("frame table: no bound for span %s of case %s, which the app has"
                          % (span, name))
            parts = cell.split(" / ")
            if len(parts) != 2:
                raise Bad("frame table: not 'floor / question above': %r" % cell)
            bounds[name, span] = tuple(1e6 * number(p, "frame table") for p in parts)
    return bounds


def read_limits(secs):
    """{overlay: [(period ms, redraw at most ms, blend at most ns/px)]}"""
    cols = ("overlay", "period, ms", "redraw (`draw`), at most ms",
            "blend, at most ns per covered pixel")
    [(head, rows)] = find(secs, "One composed frame against the panel", cols)
    limits, overlay = {}, None
    for cells in rows:
        row = dict(zip(head, cells))
        if row["overlay"]:
            overlay = quoted(row["overlay"], "limits table")
        if overlay is None:
            raise Bad("limits table: the first row names no overlay")
        limits.setdefault(overlay, []).append(tuple(number(row[c], "limits table")
                                                    for c in cols[1:]))
    if not {"opaque", "premul100"} <= set(limits):
        raise Bad("limits table: no opaque or no premul100 row")
    return limits


def read_figures(secs):
    """{key: (most likely meaning, look at)}"""
    cols = ("figure", "most likely meaning", "look at")
    [(head, rows)] = find(secs, "When a figure falls outside its bounds", cols)
    by_figure = {}
    for cells in rows:
        row = dict(zip(head, cells))
        put(by_figure, row["figure"].replace("**", ""), (row[cols[1]], row[cols[2]]),
            "figure table")
    missing = [f for f in FIGURES.values() if f not in by_figure]
    if missing:
        raise Bad("figure table: no row %r" % missing[0])
    # Links point from docs/; only their text is printed.
    return {k: tuple(re.sub(r"\[([^]]*)\]\([^)]*\)", r"\1", x) for x in by_figure[f])
            for k, f in FIGURES.items()}


def read_page(text):
    secs = sections(text)
    return {"producer": read_producer(secs), "engine": read_engine(secs),
            "frame": read_frame(secs), "limits": read_limits(secs),
            "figures": read_figures(secs)}


def parse_log(data):
    """(app, run), parsed and validated by the app's report script."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    frame = any(k.startswith("FRAME-") for k in FRAME.KEYWORD.findall(text))
    other = any(k.startswith(("ENGINE-", "PRODUCER-")) for k in EP.KEYWORD.findall(text))
    if frame == other:
        raise Bad("lines of the frame bench and of another app in one log" if frame else
                  "not a log of the frame, engine or producer bench")
    if frame:
        run = FRAME.parse(data)
        FRAME.validate(run)
        return "frame", run
    run = EP.parse(data)
    return EP.validate(run), run


def board_of(app, run):
    return FRAME.board_of(run) if app == "frame" else EP.board_of(app, run)


def measured(app, run):
    """{(case, span or -): median ns} in the order of the report's rows."""
    if app == "frame":
        rows = FRAME.rows_of(run)
    elif app == "engine":
        rows = EP.engine_rows(run)
    else:
        rows = {(name, "-"): f for name, f in run["cases"].items()}
    return {k: (int(f["nmed"]), int(f["nmax"])) for k, f in rows.items()}


def says(figures, key):
    meaning, look = figures[key]
    return "\"%s\": %s (look at: %s)" % (FIGURES[key], meaning, look)


def notes(app, key, verdict, rows, page):
    """What the page attaches to this row, in its words."""
    name, span = key
    median, worst = rows[key]
    figures, out = page["figures"], []
    redraw = app == "producer" or (app == "frame" and span == "draw")
    if redraw and verdict in (BELOW, ABOVE):
        out.append(says(figures, "redraw-below" if verdict == BELOW else "redraw-above"))
    if app == "engine":
        cold = name.endswith("-cold")
        if span == "blender":
            out.append(PROSE["blender"][1])
        elif verdict == BELOW:
            out.append(says(figures, "cold-below" if cold else "warm-below"))
        twin = rows.get((name + "-cold", span))
        if not cold and span == "-" and twin:
            out.append("cold twin %.2f us. Not judged, the page gives no threshold: %s"
                       % (twin[0] / 1e3, says(figures, "twin")))
    elif app == "producer":
        ms = median / 1e6
        if LINES_NOT_READ_CASE.match(name) and ms < LINES_NOT_READ_MS:
            out.append(PROSE["lines-not-read"][1])
        if name.startswith("gradient-") and "-sdram-" in name:
            fill = rows.get(("fill-" + name[len("gradient-"):], "-"))
            if fill and median < fill[0]:
                out.append("faster than its fill case (%.4f ms). %s"
                           % (fill[0] / 1e6, PROSE["gradient-fill"][1]))
    else:
        out += frame_notes(name, span, median, worst, rows, page)
    return " ".join(out)


def frame_notes(name, span, median, worst, rows, page):
    figures, out = page["figures"], []
    # Every case's redraw is the gradient of a 720x1280 D in SDRAM (12.5).
    if span == "draw" and median / 1e6 < LINES_NOT_READ_MS:
        out.append(PROSE["lines-not-read"][1])
    if not name.startswith("360x640-"):
        return out
    # The limits of 12.6 hold with the bench's cleans: the +draw_clean cases.
    if name.endswith("+draw_clean"):
        overlay = "opaque" if "-opaque" in name else "premul100"
        over = []
        for period, redraw, per_px in page["limits"][overlay]:
            if span == "draw" and median / 1e6 > redraw:
                over.append("%g ms period: redraw at most %g ms" % (period, redraw))
            if span == "blend" and median / (360 * 640) > per_px:
                over.append("%g ms period: blend at most %g ns per covered pixel"
                            % (period, per_px))
        if over:
            out.append("%s: %s, %s. Exceeded here (%s): %s."
                       % (PROSE["excluded"][1], overlay, "; ".join(over), name,
                          "%.4f ms" % (median / 1e6) if span == "draw"
                          else "%.1f ns per covered pixel" % (median / (360 * 640))))
        if span == "-":
            against = ", ".join(
                "%g ms (median %s, max %s)" % (p, "over" if median / 1e6 > p else "not over",
                                               "over" if worst / 1e6 > p else "not over")
                for p, _, _ in page["limits"][overlay])
            out.append("%s Here: median %.4f ms, max %.4f ms, against %s."
                       % (PROSE["sum"][1], median / 1e6, worst / 1e6, against))
    if span == "blend":
        out.append("Not judged, needs the blend-bench log: " + says(figures, "frame-blend"))
    if span == "clean" and "-premul" in name:
        twin = rows.get((name.replace("-premul", "-opaque"), span))
        if twin:
            out.append("%s has %.4f ms. Not judged, the page gives no threshold: %s"
                       % (name.replace("-premul", "-opaque"), twin[0] / 1e6,
                          says(figures, "clean")))
    return out


def check(app, run, page):
    """Returns the report and whether there is no finding."""
    facts = run["facts"]
    board = board_of(app, run)
    clock = facts.get("clock")
    out = ["Table: %s medians against the bounds of section 12 of "
           "docs/rt1170-blend-expectation.md. The bounds are inferred, not measured. Timing "
           "evidence only, never M1 to M3."
           % EP.title_of("%s-bench" % app, [board]), ""]
    compare = True
    if board is not None and not board.startswith(EP.RT1170_BOARD):
        compare = False
        out += ["The bounds are for the RT1170; board %s is not one. No row is compared."
                % board, ""]
    elif board is None:
        out += ["The log names no board: that it is an RT1170 run is not checked.", ""]
    elif "@A" in board:
        out += ["Board %s: the page counted revision B only." % board, ""]
    if clock is None:
        out += ["The log states no core clock: its ns figures are compared as if computed at "
                "996 MHz. Not checked.", ""]
    elif int(clock["hz"]) != PAGE_HZ:
        compare = False
        out += ["Core clock in the log: %s Hz, not the page's 996 MHz (%s). The page gives its "
                "bounds as times at 996 MHz only. No row is compared."
                % (clock["hz"], PROSE["clock"][1]), ""]
    else:
        out += ["Core clock in the log: 996 MHz, as the page assumes. The CACHE line is not "
                "read here: check that both caches are on.", ""]

    unit, scale, digits = ("us", 1e3, 2) if app == "engine" else ("ms", 1e6, 4)
    spans = app != "producer"
    head = ["case"] + (["span"] if spans else []) + [
        "measured median, " + unit, "floor, " + unit, "question above, " + unit, "verdict",
        "what the page says"]
    rows = measured(app, run)
    counts, unexpected, body = {}, 0, []
    for key, (median, _) in rows.items():
        name, span = key
        table = page[app]
        bound = table.get(name if app == "producer" else key) if compare else None
        if bound is None:
            verdict, figures = NONE, ["-", "-"]
            # The page itself leaves the span blender without a bound.
            unexpected += not (compare and app == "engine" and span == "blender")
        else:
            floor, above = bound
            figures = ["%g" % (floor / scale), "%g" % (above / scale)]
            verdict = BELOW if median < floor else ABOVE if median > above else WITHIN
        counts[verdict] = counts.get(verdict, 0) + 1
        note = notes(app, key, verdict, rows, page) if compare else ""
        body.append([name] + ([span] if spans else []) +
                    ["%.*f" % (digits, median / scale)] + figures + [verdict, note or "-"])
    out += EP.table(head, body)
    out += ["", "%d rows: %s." % (len(body), ", ".join(
        "%d %s" % (counts[v], v) for v in (WITHIN, BELOW, ABOVE, NONE) if v in counts))]
    findings = counts.get(BELOW, 0) + counts.get(ABOVE, 0) + unexpected
    if app == "frame" and compare:
        out += ["Not judged, needs the logs of the single benches: "
                + says(page["figures"], "frame-sum")]
    out.append("A result outside a bound, or a row without one, is a finding about the "
               "measurement or about the expectation. It is not a failure of the board. A result "
               "inside the bounds is plausible, not confirmed.")
    return "\n".join(out), findings == 0


def read(path):
    with open(path, "rb") as f:
        return f.read()


def main(argv):
    ap = argparse.ArgumentParser(
        prog=PROG + ".py", allow_abbrev=False,
        description="Check an RT1170 frame, engine or producer log against the bounds.")
    ap.add_argument("--page", default=PAGE, help="the page with the bounds tables")
    ap.add_argument("log", metavar="LOG")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    what = args.page
    try:
        page = read_page(read(what).decode("utf-8", "replace"))
        what = args.log
        app, run = parse_log(read(what))
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    except (Bad, FRAME.Bad, EP.Bad) as e:
        print("%s: %s: %s" % (PROG, what, e), file=sys.stderr)
        return 2
    text, clean = check(app, run, page)
    print(text)
    return 0 if clean else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
