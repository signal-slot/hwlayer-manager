#!/usr/bin/env python3
"""Does one pre-composed frame (refresh, blend, copy) fit the frame period?

Usage: precompose-frame-fit.py --refresh-hz H LOG LOG [LOG ...]

See precompose-frame-fit-README.md. Exit 0: table printed; 1: the logs are
malformed, disagree or have no one-frame lines (reason on stderr, nothing on
stdout); 2: usage or read error.
"""
import math
import re
import statistics
import sys

# The line format and its validation are those of precompose-bench-runs.py.
DIM = r"[1-9][0-9]*x[1-9][0-9]*"
HEADER = re.compile(
    r"PRECOMPOSE-BENCH v1 date=(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z) "
    r"soc=(\S+) output=(" + DIM + r") format=(\S+) iterations=(\d+)"
    r"(?: gap_us=([1-9][0-9]*))?$")
CASE = re.compile(
    r"BENCH case=([A-Za-z0-9_.+-]+) dst=(" + DIM + r") src=(" + DIM + r") "
    r"covered=(\d+) path=(\S+) "
    r"ns_min=(\d+) ns_median=(\d+) ns_max=(\d+)$")
END = re.compile(r"BENCH-END cases=(\d+)$")

KINDS = ("opaque", "premul100", "premul25")
PARTS = ("refresh", "blend", "copy")
# with the copy of the mapped overlay to heap memory as a part of the frame
COPYSRC_PARTS = ("refresh", "source", "blend", "copy")
# (source name, one-frame total path, its parts, the separately timed paths of
# those parts or None where a part has no path of its own)
SOURCES = (
    ("mapped", "shadow-frame", PARTS, ("shadow-refresh", "shadow-blend", "shadow-copy")),
    ("heap", "shadow-frame-heapsrc", PARTS,
     ("shadow-refresh", "shadow-heapsrc-blend", "shadow-heapsrc-copy")),
    ("copysrc", "shadow-frame-copysrc", COPYSRC_PARTS, None),
)


def frame_lines(source):
    """The paths of a source's one-frame lines, the total last."""
    return [source[1] + "-" + part for part in source[2]] + [source[1]]


# one-frame path -> its source entry
FRAME_PATHS = {path: source for source in SOURCES for path in frame_lines(source)}
PATHS = ("blend", "blend+sync", "heap", "shadow-blend", "shadow-copy", "shadow",
         "shadow-heapsrc-blend", "shadow-heapsrc-copy", "shadow-heapsrc",
         "shadow-refresh", "map-unmap", "map-touch", "map", "direct",
         "direct-heapsrc") + tuple(FRAME_PATHS)
NAME = re.compile(r"(" + DIM + r")-(" + "|".join(KINDS) + r")-(.+)$")


class Bad(Exception):
    pass


def gap_text(head):
    """The header's pacing, as named in messages."""
    return "no gap_us (back to back)" if head[5] is None else "gap_us=%s" % head[5]


def same_gap(name, head, first_name, first_head):
    """Refuse to mix paced and back-to-back logs, or two different gaps."""
    if head[5] != first_head[5]:
        raise Bad("%s: header has %s but %s has %s"
                  % (name, gap_text(head), first_name, gap_text(first_head)))


def parse(lines):
    """Return (header tuple, {(case, path): (dst, src, covered, median, max)})."""
    header = None
    rows = {}
    end = None
    for no, line in enumerate(lines, 1):
        if not line:
            continue
        where = "line %d" % no
        if line.startswith("PRECOMPOSE-BENCH"):
            if header is not None:
                raise Bad("%s: second header" % where)
            if rows or end is not None:
                raise Bad("%s: header after data" % where)
            m = HEADER.match(line)
            if not m:
                raise Bad("%s: malformed header" % where)
            header = m.groups()
            if int(header[4]) < 1:
                raise Bad("%s: iterations must be at least 1" % where)
        elif line.startswith("BENCH-END"):
            if end is not None:
                raise Bad("%s: second BENCH-END" % where)
            m = END.match(line)
            if not m:
                raise Bad("%s: malformed BENCH-END" % where)
            end = int(m.group(1))
        elif line.startswith("BENCH"):
            if header is None:
                raise Bad("%s: BENCH line before the header" % where)
            if end is not None:
                raise Bad("%s: BENCH line after BENCH-END" % where)
            m = CASE.match(line)
            if not m:
                raise Bad("%s: malformed BENCH line" % where)
            name, dst, src, cov, path, lo, med, hi = m.groups()
            if path not in PATHS:
                raise Bad("%s: unknown path %s" % (where, path))
            cov, lo, med, hi = int(cov), int(lo), int(med), int(hi)
            if (name, path) in rows:
                raise Bad("%s: duplicate case %s path %s" % (where, name, path))
            if cov == 0:
                raise Bad("%s: case %s has zero covered pixels" % (where, name))
            if not lo <= med <= hi:
                raise Bad("%s: case %s needs ns_min <= ns_median <= ns_max" % (where, name))
            if med == 0:
                raise Bad("%s: case %s has ns_median 0" % (where, name))
            if path in FRAME_PATHS:
                n = NAME.match(name)
                if not n or n.group(3) != path:
                    raise Bad("%s: case %s of path %s is not <W>x<H>-<kind>-%s"
                              % (where, name, path, path))
            rows[(name, path)] = (dst, src, cov, med, hi)
        else:
            raise Bad("%s: unrecognised line" % where)
    if header is None:
        raise Bad("missing PRECOMPOSE-BENCH header")
    if end is None:
        raise Bad("missing BENCH-END line")
    if end != len(rows):
        raise Bad("BENCH-END cases=%d but %d BENCH lines" % (end, len(rows)))
    if not rows:
        raise Bad("no BENCH lines")
    return header, rows


def agree(logs):
    """Refuse logs that are not one set of runs."""
    first_name, first_head, first = logs[0]
    for name, head, rows in logs[1:]:
        for idx, label in ((1, "soc"), (2, "output"), (3, "format"), (4, "iterations")):
            if head[idx] != first_head[idx]:
                raise Bad("%s: header %s=%s differs from %s=%s in %s"
                          % (name, label, head[idx], label, first_head[idx], first_name))
        same_gap(name, head, first_name, first_head)
        if set(rows) != set(first):
            diff = sorted(set(rows) ^ set(first))[0]
            raise Bad("%s: case %s path %s appears in only one of %s and %s"
                      % (name, diff[0], diff[1], first_name, name))
        for k in first:
            for idx, label in ((2, "covered pixels"), (0, "dst"), (1, "src")):
                if rows[k][idx] != first[k][idx]:
                    raise Bad("%s: %s of %s path %s differ from %s"
                              % (name, label, k[0], k[1], first_name))


def frame_groups(rows):
    """Ordered [(size, kind, source entry)] of the one-frame lines in a log."""
    groups = []
    for name, path in rows:
        if path not in FRAME_PATHS:
            continue
        size, kind, _ = NAME.match(name).groups()
        source = FRAME_PATHS[path]
        if (size, kind, source) not in groups:
            groups.append((size, kind, source))
    for size, kind, source in groups:
        dsts = set()
        for path in frame_lines(source):
            key = ("%s-%s-%s" % (size, kind, path), path)
            if key not in rows:
                raise Bad("case %s path %s is missing: the one-frame lines of a case come "
                          "as %s and total" % (key + (", ".join(source[2]),)))
            dsts.add(rows[key][0])
        if len(dsts) != 1:
            raise Bad("case %s-%s: the lines of path %s disagree on dst" % (size, kind, source[1]))
    # in the order of SOURCES for each size and kind, in order of first appearance
    cases = []
    for size, kind, _ in groups:
        if (size, kind) not in cases:
            cases.append((size, kind))
    return [(size, kind, s) for size, kind in cases for s in SOURCES
            if (size, kind, s) in groups]


def summarise(logs, hz):
    """logs: list of (name, header, rows). Returns output lines."""
    agree(logs)
    first = logs[0][2]
    groups = frame_groups(first)
    if not groups:
        raise Bad("no one-frame lines (path=shadow-frame or shadow-frame-heapsrc) in the logs; "
                  "run precompose-bench with --paths shadow-frame,shadow-frame-heapsrc")
    period = 1000.0 / hz

    def median(size, kind, path):
        key = ("%s-%s-%s" % (size, kind, path), path)
        if key not in first:
            return None
        return statistics.median(rows[key][3] for _, _, rows in logs)

    dates = sorted(h[0] for _, h, _ in logs)
    span = dates[0] if dates[0] == dates[-1] else "%s to %s" % (dates[0], dates[-1])
    gap = logs[0][1][5]
    paced = ("" if gap is None else
             ", paced: gap_us=%s (idle sleep before each iteration)" % gap)
    # The column of the overlay copy is there only if a log set has that part.
    shown = COPYSRC_PARTS if any(s[2] == COPYSRC_PARTS for _, _, s in groups) else PARTS
    out = ["Table: precompose-bench one-frame path (%s) over %d runs, "
           "observed %s%s" % (", ".join(shown), len(logs), span, paced), "",
           "| size asked | dst | kind | source "
           + "".join("| shadow-frame %s ms " % p for p in shown)
           + "| shadow-frame total ms "
           "| total spread % | total ns_max ms | frame period ms | median fits | max fits "
           "| separate sum ms | total vs sum % |",
           "|" + "---|" * (12 + len(shown))]
    fits = {}
    for size, kind, source in groups:
        src_name, total_path, own_parts, separate_paths = source
        parts = ["%.3f" % (median(size, kind, total_path + "-" + p) / 1e6)
                 if p in own_parts else "n/a" for p in shown]
        total = median(size, kind, total_path)
        key = ("%s-%s-%s" % (size, kind, total_path), total_path)
        medians = [rows[key][3] for _, _, rows in logs]
        worst = max(rows[key][4] for _, _, rows in logs) / 1e6
        spread = (max(medians) - min(medians)) / total * 100
        med_fits = total / 1e6 <= period
        sizes = fits.setdefault((kind, src_name), [])
        if med_fits:
            sizes.append(size)
        separate = [median(size, kind, p) for p in separate_paths or ()] or [None]
        if None in separate:
            total_sum, diff = "n/a", "n/a"
        else:
            total_sum = "%.3f" % (sum(separate) / 1e6)
            diff = "%+.2f" % ((total - sum(separate)) / sum(separate) * 100)
        out.append("| %s | %s | %s | %s | %s | %.3f | %.2f | %.3f | %.3f "
                   "| %s | %s | %s | %s |"
                   % (size, first[key][0], kind, src_name,
                      " | ".join(parts), total / 1e6,
                      spread, worst, period, "yes" if med_fits else "no",
                      "yes" if worst <= period else "no", total_sum, diff))
    named = "; ".join("%s %s: %s" % (kind, src, ", ".join(sizes) or "none")
                      for (kind, src), sizes in fits.items())
    out.append("")
    out.append("Sizes whose median total fits the frame period %.3f ms (%g Hz), by size "
               "asked for%s: %s." % (period, hz, "" if gap is None else ", gap_us=" + gap, named))
    out.append("")
    out.append("Sums, differences and fits are inferred (computed) from observed medians. A CPU "
               "blend timing is not a display result and never counts toward M1, M2 or M3.")
    return out


USAGE = "usage: precompose-frame-fit.py --refresh-hz H LOG LOG [LOG ...]  (2 or more logs)"


def arguments(argv):
    """Return (hz, log paths), or None on a usage error."""
    if len(argv) < 4 or argv[0] != "--refresh-hz":
        return None
    try:
        hz = float(argv[1])
    except ValueError:
        return None
    paths = argv[2:]
    if not (math.isfinite(hz) and hz > 0 and math.isfinite(1000.0 / hz)):
        return None
    if any(a.startswith("-") for a in paths):
        return None
    return hz, paths


def main(argv):
    args = arguments(argv)
    if args is None:
        print(USAGE, file=sys.stderr)
        return 2
    hz, paths = args
    texts = []
    for path in paths:
        try:
            with open(path, "rb") as f:
                texts.append((path, f.read().decode("utf-8", "replace")))
        except OSError as e:
            print("precompose-frame-fit: %s" % e, file=sys.stderr)
            return 2
    try:
        logs = []
        for path, text in texts:
            lines = [l.strip() for l in text.split("\n")]
            try:
                head, rows = parse(lines)
                frame_groups(rows)
            except Bad as e:
                raise Bad("%s: %s" % (path, e))
            logs.append((path, head, rows))
        out = summarise(logs, hz)
    except Bad as e:
        print("precompose-frame-fit: %s" % e, file=sys.stderr)
        return 1
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
