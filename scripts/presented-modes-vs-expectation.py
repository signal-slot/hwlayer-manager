#!/usr/bin/env python3
"""Set the presented frames of one raw directory beside the predictions of
docs/drm-blender-modes-expectation.md for one board and core. Standard library
only.

    python3 -I scripts/presented-modes-vs-expectation.py --refresh-us R
        --board NAME --core CORE [--tag TAG] PAGE DIR

It judges predictions, not boards, and chooses no default mode. A CPU blend is
not hardware composition: the output never counts toward M1, M2 or M3. Exit 0
ok (whatever the verdicts), 1 malformed page or log (reason on stderr, nothing
on stdout), 2 usage error or unreadable file. See
presented-modes-vs-expectation-README.md.
"""
import importlib.util
import os
import re
import statistics
import sys
from fractions import Fraction

USAGE = ("usage: presented-modes-vs-expectation.py --refresh-us R --board NAME "
         "--core CORE [--tag TAG] PAGE DIR")
NOTE = ("A CPU blend is not hardware composition: non-milestone evidence that "
        "never counts toward M1, M2 or M3. The verdicts judge the predictions, "
        "not the board, and choose no default mode.")
# The page's name of a set: (log name, blend mode, overlay).
SETS = {"in place, opaque": ("opinplace", "in-place", "opaque"),
        "direct, opaque": ("opdirect", "direct", "opaque"),
        "in place, premultiplied": ("pminplace", "in-place", "premultiplied"),
        "S1, premultiplied": ("pmshadows1", "shadow-s1", "premultiplied"),
        "S3, premultiplied": ("pmshadows3", "shadow-s3", "premultiplied")}
LOG_NAME = re.compile(r"(%s)([A-Za-z0-9_-]*?)-run([0-9]+)\.log$"
                      % "|".join(s[0] for s in SETS.values()))
SECTION = "## Predictions"
HEADER = ("Board, core", "Set", "Predicted blend", "Blend range",
          "`outside` + blend", "Periods", "Could be", "To one fewer",
          "Until one more", "Blend refuted outside")
RUNS_ASKED = 5  # "What would refute a prediction" on the page


def load_metrics():
    """compose-latch-metrics.py, for its log parser and validation."""
    sys.dont_write_bytecode = True
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                        "compose-latch-metrics.py")
    spec = importlib.util.spec_from_file_location("compose_latch_metrics", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


clm = load_metrics()


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def prediction(row, n):
    """((board, core), log set name, figures) of one table row."""
    def bad(what):
        raise clm.Bad("line %d: %s" % (n, what))

    if len(row) != len(HEADER):
        bad("%d cells, the table has %d columns" % (len(row), len(HEADER)))
    col = dict(zip(HEADER, row))
    who = col["Board, core"].split(", ")
    if len(who) != 2 or not all(who):
        bad("`%s` is not `board, core`" % col["Board, core"])
    if col["Set"] not in SETS:
        bad("unknown set `%s`" % col["Set"])
    periods = re.match(r"\*\*([1-9][0-9]*)\*\*$", col["Periods"])
    if not periods:
        bad("Periods `%s` is not `**N**`" % col["Periods"])
    could = re.match(r"([1-9][0-9]*)(?: or ([1-9][0-9]*))?$", col["Could be"])
    if not could:
        bad("Could be `%s` is not `N` or `N or M`" % col["Could be"])
    possible = sorted({int(v) for v in could.groups() if v})
    if int(periods.group(1)) not in possible:
        bad("Could be does not hold the predicted periods")
    limits = re.match(r"([0-9]+(?:\.[0-9]+)?) to ([0-9]+(?:\.[0-9]+)?)$",
                      col["Blend refuted outside"])
    if not limits or Fraction(limits.group(1)) > Fraction(limits.group(2)):
        bad("Blend refuted outside `%s` is not `low to high`"
            % col["Blend refuted outside"])
    return tuple(who), SETS[col["Set"]][0], {
        "periods": int(periods.group(1)), "possible": possible,
        "low": limits.group(1), "high": limits.group(2)}


def read_page(path):
    """{(board, core): {log set name: figures}} of the Predictions table."""
    with open(path, encoding="utf-8", errors="replace") as fh:
        lines = fh.read().split("\n")
    heads, section = [], None
    for i, line in enumerate(lines):
        if line.startswith("## "):
            section = line.rstrip()
        elif section == SECTION and line.startswith("|") \
                and tuple(cells(line)) == HEADER:
            heads.append(i)
    if len(heads) != 1:
        raise clm.Bad("need exactly one table under `%s` with the columns "
                      "| %s |, found %d" % (SECTION, " | ".join(HEADER),
                                            len(heads)))
    i = heads[0] + 1
    if i >= len(lines) or not re.match(r"\|(?: *:?-+:? *\|){%d}$"
                                       % len(HEADER), lines[i].rstrip()):
        raise clm.Bad("line %d: no `|---|` line under the table header"
                      % (i + 1))
    page = {}
    i += 1
    while i < len(lines) and lines[i].startswith("|"):
        who, name, figures = prediction(cells(lines[i]), i + 1)
        if name in page.setdefault(who, {}):
            raise clm.Bad("line %d: this board, core and set again" % (i + 1))
        page[who][name] = figures
        i += 1
    if not page:
        raise clm.Bad("the predictions table has no rows")
    for who, sets in page.items():
        if len(sets) != len(SETS):
            raise clm.Bad("%s, %s has %d of the %d sets"
                          % (who + (len(sets), len(SETS))))
    return page


def read_run(path, mode, overlay, refresh_us):
    """Median periods and blend time of one run's steady frames."""
    log = clm.read(path)
    # The checks compose-latch-metrics.py makes while it reports.
    clm.report(log, None)
    outputs, results, overlays = [], 0, set()
    with open(path, "rb") as fh:
        for raw in fh:
            text = raw.decode("utf-8", errors="replace").rstrip("\r\n")
            kind, _, rest = text.partition(" ")
            if kind not in ("output", "rotate_result", "step"):
                continue
            f = clm.fields(rest, 0)
            if kind == "output" and f.get("selected") == "yes":
                outputs.append(tuple(f.get(k, "-") for k in (
                    "width", "height", "refresh_mhz")))
            elif kind == "rotate_result":
                results += 1
            elif kind == "step" and f.get("label") == "rotate":
                overlays.add(f.get("overlay", "opaque"))
    if len(outputs) != 1 or results != 1:
        raise clm.Bad("need exactly one `output ... selected=yes` and one "
                      "`rotate_result` record (the complete output of one run)")
    # Without --blend-mode the records name no mode: that is in place.
    if (log.blend_mode or "in-place") != mode:
        raise clm.Bad("this set needs mode=%s, the log has %s"
                      % (mode, log.blend_mode or "no mode="))
    if (overlays or {"opaque"}) != {overlay}:
        raise clm.Bad("this set needs the %s overlay, the log's rotate step "
                      "says %s" % (overlay,
                                   ", ".join(sorted(overlays)) or "opaque"))
    if {key[0] for key in log.frames} - {1}:
        raise clm.Bad("the submission ids start again (one run per log)")
    periods, blends, untimed = [], [], 0
    for key in sorted(log.frames):
        frame = log.frames[key]
        if key[1] == 1 or not (frame.get("composed_record")
                               or frame.get("composed_trace")):
            continue  # submission 1 is the modeset
        if not frame.get("times_record"):
            raise clm.Bad("submission %d: no frame_times record" % key[1])
        blend = clm.measure(key, frame, log, None)[0]["blend_us"]
        if blend is not None:
            blends.append(blend)
        flip = frame.get("flip_ns")
        before = log.frames.get((key[0], key[1] - 1), {}).get("flip_ns")
        if flip is None or before is None or flip <= before:
            untimed += 1
            continue
        # The rule of presented-periods.py: nearest, half up.
        periods.append(int(Fraction(flip - before) / (refresh_us * 1000)
                           + Fraction(1, 2)))
    if not periods:
        raise clm.Bad("no steady composed frame with its own and the previous "
                      "flip time")
    if not blends:
        raise clm.Bad("no steady composed frame with blend_us")
    return {"output": outputs[0], "periods": statistics.median(periods),
            "blend_us": statistics.median(blends), "untimed": untimed}


def verdict(figures, periods, blend_us):
    blend = Fraction(blend_us)
    if (periods not in figures["possible"]
            or blend < Fraction(figures["low"]) * 1000
            or blend > Fraction(figures["high"]) * 1000):
        return "refuted"
    return "as predicted" if periods == figures["periods"] else "possible"


def report(args, predicted, runs, tag, unread):
    out = ["# Measured blender modes against the predictions: %s, %s"
           % (args["board"], args["core"]), "", NOTE, "",
           "Refresh period given: %s us. Logs read: %s. Periods are from flip "
           "timestamps; both measured figures are the median of the run "
           "medians over the steady frames (submission 1 left out)."
           % (args["refresh_text"],
              "tag `%s`" % tag if tag else "without a tag"), "",
           "| set | runs | predicted periods | other possible periods "
           "| measured median periods | blend refuted outside ms "
           "| measured median blend ms | verdict |",
           "|" + "---|" * 8]
    notes = []
    for name, _, _ in SETS.values():
        figures, have = predicted[name], runs.get(name, [])
        other = [str(p) for p in figures["possible"]
                 if p != figures["periods"]]
        periods, blend, result = "n/a", "n/a", "not measured"
        if have:
            median = statistics.median(r["periods"] for r in have)
            blend_us = statistics.median(r["blend_us"] for r in have)
            periods = "%.2f" % median if median % 1 else "%d" % median
            blend = "%.3f" % (blend_us / 1000)
            result = verdict(figures, median, blend_us)
            if len(have) < RUNS_ASKED:
                notes.append("%s: %d runs, the page asks for at least %d."
                             % (name, len(have), RUNS_ASKED))
            untimed = sum(r["untimed"] for r in have)
            if untimed:
                notes.append("%s: %d steady frames without two flip times are "
                             "not in the periods." % (name, untimed))
        out.append("| %s |" % " | ".join((
            name, str(len(have)), str(figures["periods"]),
            ", ".join(other) or "none", periods,
            "%s to %s" % (figures["low"], figures["high"]), blend, result)))
    if unread:
        notes.append("Set logs in the directory that were not read, by tag: %s."
                     % ", ".join("`%s`" % t if t else "none"
                                 for t in sorted(unread)))
    if notes:
        out += [""] + ["- " + note for note in notes]
    return "\n".join(out) + "\n"


def arguments(argv):
    options = {"--refresh-us": None, "--board": None, "--core": None,
               "--tag": None}
    paths = []
    args = list(argv)
    while args:
        arg = args.pop(0)
        if arg in options:
            if options[arg] is not None or not args:
                raise ValueError("%s needs one value" % arg)
            options[arg] = args.pop(0)
        elif arg.startswith("-"):
            raise ValueError("unknown option %s" % arg)
        else:
            paths.append(arg)
    for name in ("--refresh-us", "--board", "--core"):
        if options[name] is None:
            raise ValueError("%s is required" % name)
    text = options["--refresh-us"]
    if not re.match(r"[0-9]{1,9}(\.[0-9]{1,6})?$", text) or Fraction(text) < 1:
        raise ValueError("--refresh-us needs one positive number")
    if len(paths) != 2:
        raise ValueError("need PAGE and DIR")
    return {"refresh": Fraction(text), "refresh_text": text,
            "board": options["--board"], "core": options["--core"],
            "tag": options["--tag"], "page": paths[0], "dir": paths[1]}


def main(argv):
    if argv in (["-h"], ["--help"]):
        print(USAGE)
        return 0
    try:
        args = arguments(argv)
    except ValueError as e:
        sys.stderr.write("presented-modes-vs-expectation: %s\n%s\n"
                         % (e, USAGE))
        return 2
    path = args["page"]
    try:
        page = read_page(path)
        who = (args["board"], args["core"])
        if who not in page:
            raise clm.Bad("no prediction for `%s, %s`; the page has %s" % (
                who + ("; ".join("%s, %s" % k for k in page),)))
        path = args["dir"]
        found = []
        for file in os.listdir(path):
            m = LOG_NAME.match(file)
            if m:
                found.append((m.group(2), m.group(1), int(m.group(3)), file))
        # The tag of the logs of this core. Untagged logs of a board with
        # several cores could be of either, so they are not taken by default.
        tag = args["tag"]
        if tag is None:
            tag = args["core"].lower()
            if (not any(f[0] == tag for f in found)
                    and sum(k[0] == who[0] for k in page) == 1):
                tag = ""
        runs, output, unread = {}, None, set()
        for t, name, _, file in sorted(found):
            if t != tag:
                unread.add(t)
                continue
            path = os.path.join(args["dir"], file)
            mode, overlay = next(s[1:] for s in SETS.values() if s[0] == name)
            run = read_run(path, mode, overlay, args["refresh"])
            if output not in (None, run["output"]):
                raise clm.Bad("the output mode differs from the other logs")
            output = run["output"]
            runs.setdefault(name, []).append(run)
    except OSError as e:
        sys.stderr.write("presented-modes-vs-expectation: cannot read %s: %s\n"
                         % (path, e.strerror))
        return 2
    except clm.Bad as e:
        sys.stderr.write("presented-modes-vs-expectation: %s: %s\n" % (path, e))
        return 1
    sys.stdout.write(report(args, page[who], runs, tag, unread))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
