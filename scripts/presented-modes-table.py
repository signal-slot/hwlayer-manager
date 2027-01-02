#!/usr/bin/env python3
"""One Markdown table per tag that compares the blender modes of the presented
frames in a raw directory. Standard library only.

    python3 -I scripts/presented-modes-table.py --refresh-us R DIR

A CPU blend is not hardware composition: the output never counts toward M1, M2
or M3. Exit 0 ok, 1 malformed or mismatching input (reason on stderr, nothing
on stdout), 2 usage error or unreadable file. See
presented-modes-table-README.md.
"""
import importlib.util
import os
import re
import statistics
import sys
from fractions import Fraction

USAGE = "usage: presented-modes-table.py --refresh-us R DIR"
NOTE = ("A CPU blend is not hardware composition and never counts toward M1, "
        "M2 or M3.")
# set name: (blend mode, overlay)
SETS = {"opinplace": ("in-place", "opaque"),
        "opdirect": ("direct", "opaque"),
        "pminplace": ("in-place", "premultiplied"),
        "pmshadows1": ("shadow-s1", "premultiplied"),
        "pmshadows3": ("shadow-s3", "premultiplied")}
LOG_NAME = re.compile(r"(%s)([A-Za-z0-9_-]*?)-run([0-9]+)\.log$"
                      % "|".join(SETS))
TIMES = ("blend_us", "commit_minus_blend_us", "commit_to_flip_us")
TIME_HEADS = ("blend ms", "commit without blend ms", "commit to flip ms")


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


def records(path):
    """The selected output's mode, the dropped count and the overlay."""
    outputs, results, overlays = [], [], set()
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
                results.append(f.get("dropped", ""))
            elif kind == "step" and f.get("label") == "rotate":
                overlays.add(f.get("overlay", "opaque"))
    if len(outputs) != 1 or len(results) != 1:
        raise clm.Bad("need exactly one `output ... selected=yes` and one "
                      "`rotate_result` record (the complete output of one run)")
    if not clm.NUMBER.match(results[0]):
        raise clm.Bad("rotate_result: dropped= is not a number")
    return outputs[0], int(results[0]), overlays or {"opaque"}


def periods(flip_ns, previous_ns, refresh_us):
    """Refresh periods between two flips from their timestamps, by the rule of
    presented-periods.py: nearest, half up. None if they cannot tell."""
    if flip_ns is None or previous_ns is None or flip_ns <= previous_ns:
        return None
    # str() gives back the decimal of --refresh-us, so the division is exact.
    exact = Fraction(flip_ns - previous_ns) / (Fraction(str(refresh_us)) * 1000)
    return int(exact + Fraction(1, 2))


def read_run(path, name, refresh_us):
    log = clm.read(path)
    # The checks compose-latch-metrics.py makes while it reports.
    clm.report(log, None)
    output, dropped, overlays = records(path)
    mode, overlay = SETS[name]
    # Without --blend-mode the records name no mode: that is in place.
    if (log.blend_mode or "in-place") != mode:
        raise clm.Bad("the set %s needs mode=%s, the log has %s"
                      % (name, mode, log.blend_mode or "no mode="))
    if overlays != {overlay}:
        raise clm.Bad("the set %s needs the %s overlay, the log's rotate step "
                      "says %s" % (name, overlay, ", ".join(sorted(overlays))))
    if {key[0] for key in log.frames} - {1}:
        raise clm.Bad("the submission ids start again (one run per log)")
    first, steady = None, []
    for key in sorted(log.frames):
        frame = log.frames[key]
        if not (frame.get("composed_record") or frame.get("composed_trace")):
            continue
        if not frame.get("times_record"):
            raise clm.Bad("submission %d: no frame_times record" % key[1])
        values = clm.measure(key, frame, log, None)[0]
        previous = log.frames.get((key[0], key[1] - 1), {})
        values["periods_seen"] = periods(frame.get("flip_ns"),
                                         previous.get("flip_ns"), refresh_us)
        values["miss_us"] = None
        if previous.get("flip_ns") is not None:
            values["miss_us"] = (
                frame["commit_start_ns"] + frame["commit_us"] * 1000
                - previous["flip_ns"]) / 1000 - refresh_us
        if key[1] == 1:
            first = values
        else:
            steady.append(values)
    if not steady:
        raise clm.Bad("no composed frame after submission 1")
    return {"output": output, "dropped": dropped, "first": first,
            "steady": steady}


def across(values):
    """`median (lowest to highest)` in ms of one value per run, in us."""
    have = [v for v in values if v is not None]
    if not have:
        return "n/a"
    text = "%.3f (%.3f to %.3f)" % tuple(
        v / 1000 for v in (statistics.median(have), min(have), max(have)))
    if len(have) != len(values):
        text += ", %d of %d runs" % (len(have), len(values))
    return text


def run_median(run, name):
    have = [f[name] for f in run["steady"] if f[name] is not None]
    return statistics.median(have) if have else None


def counted(values, total):
    """`value: frames` of each value, and the frames that have none."""
    counts = ["%d: %d" % (v, values.count(v)) for v in sorted(set(values))]
    if len(values) != total:
        counts.append("n/a: %d" % (total - len(values)))
    return ", ".join(counts)


def steady_row(name, runs):
    if not runs:
        return [name, "0", "0"] + ["n/a"] * 9
    frames = [f for run in runs for f in run["steady"]]
    times = []
    for value in TIMES:
        text = across([run_median(run, value) for run in runs])
        have = sum(f[value] is not None for f in frames)
        if 0 < have < len(frames):
            text += ", %d of %d frames" % (have, len(frames))
        times.append(text)
    seen = [f["periods_seen"] for f in frames
            if f["periods_seen"] is not None]
    diffs = [f["flip_seq_diff"] for f in frames
             if f["flip_seq_diff"] is not None]
    offsets = [f["flip_seq_diff"] - f["periods_seen"] for f in frames
               if f["flip_seq_diff"] is not None
               and f["periods_seen"] is not None]
    above = "n/a"
    if seen:
        # A tie for the most common count: the smallest of them.
        common = max(sorted(set(seen)), key=seen.count)
        above = "%d (above %d)" % (sum(n > common for n in seen), common)
    miss = [f["miss_us"] for f in frames if f["miss_us"] is not None]
    missed = "n/a"
    if miss:
        missed = "%.3f / %.3f" % (statistics.median(miss) / 1000,
                                  max(miss) / 1000)
        if len(miss) != len(frames):
            missed += ", %d of %d frames" % (len(miss), len(frames))
    return ([name, str(len(runs)), str(len(frames))] + times
            + [counted(seen, len(frames)), above,
               counted(diffs, len(frames)), counted(offsets, len(frames)),
               str(sum(run["dropped"] for run in runs)), missed])


def first_row(name, runs):
    return [name, str(len(runs))] + [
        across([run["first"] and run["first"][value] for run in runs])
        for value in TIMES]


def table(header, rows):
    return (["| %s |" % " | ".join(header), "|%s" % ("---|" * len(header))]
            + ["| %s |" % " | ".join(row) for row in rows])


def report(tags, refresh_us):
    out = ["# Presented frames by blender mode", "", NOTE, "",
           "Refresh period given: %s us. Times in ms; for the first three, "
           "the median of the run medians (lowest to highest run median). See "
           "presented-modes-table-README.md." % clm.show(refresh_us)]
    for tag in sorted(tags):
        sets = tags[tag]
        out += ["", "## %s" % ("Tag %s" % tag if tag else "No tag"), "",
                "Steady frames (submission 1 left out).", ""]
        out += table(
            ("set", "runs", "steady frames") + TIME_HEADS
            + ("periods: frames", "frames above the most common",
               "flip_seq_diff: frames", "flip_seq_diff minus periods: frames",
               "dropped", "miss ms, median / largest"),
            [steady_row(name, sets.get(name, [])) for name in SETS])
        out += ["", "Submission 1 of each run (includes the modeset).", ""]
        out += table(("set", "runs") + TIME_HEADS,
                     [first_row(name, sets.get(name, [])) for name in SETS])
    return "\n".join(out) + "\n"


def arguments(argv):
    refresh = None
    paths = []
    args = list(argv)
    while args:
        arg = args.pop(0)
        if arg == "--refresh-us":
            value = args.pop(0) if args else ""
            if (refresh is not None
                    or not re.match(r"[0-9]{1,9}(\.[0-9]{1,6})?$", value)
                    or float(value) < 1):
                raise ValueError("--refresh-us needs one positive number")
            refresh = float(value) if "." in value else int(value)
        elif arg.startswith("-"):
            raise ValueError("unknown option %s" % arg)
        else:
            paths.append(arg)
    if refresh is None:
        raise ValueError("--refresh-us is required")
    if len(paths) != 1:
        raise ValueError("need exactly one DIR")
    return paths[0], refresh


def main(argv):
    if argv in (["-h"], ["--help"]):
        print(USAGE)
        return 0
    try:
        directory, refresh = arguments(argv)
    except ValueError as e:
        sys.stderr.write("presented-modes-table: %s\n%s\n" % (e, USAGE))
        return 2
    tags, output, path = {}, None, directory
    try:
        found = []
        for file in os.listdir(directory):
            m = LOG_NAME.match(file)
            if m:
                found.append((m.group(2), m.group(1), int(m.group(3)), file))
        if not found:
            raise clm.Bad("no <set>[tag]-run<N>.log file; the sets are %s"
                          % ", ".join(SETS))
        for tag, name, _, file in sorted(found):
            path = os.path.join(directory, file)
            run = read_run(path, name, refresh)
            if output not in (None, run["output"]):
                raise clm.Bad("the output mode differs from the other logs")
            output = run["output"]
            tags.setdefault(tag, {}).setdefault(name, []).append(run)
    except OSError as e:
        sys.stderr.write("presented-modes-table: cannot read %s: %s\n"
                         % (path, e.strerror))
        return 2
    except clm.Bad as e:
        sys.stderr.write("presented-modes-table: %s: %s\n" % (path, e))
        return 1
    sys.stdout.write(report(tags, refresh))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
