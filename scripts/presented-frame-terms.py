#!/usr/bin/env python3
"""Split each presented frame of `drm-harness --frame-records rotate` runs into
sums of latch-budget terms (docs/precomposition-latch-budget.md section 2).
Standard library only.

    python3 -I scripts/presented-frame-terms.py [--periods-from-flips]
        --refresh-us R LOG [LOG...]

A CPU blend is not hardware composition: the output never counts toward M1, M2
or M3. Exit 0 ok, 1 malformed input (reason on stderr, nothing on stdout),
2 usage error or unreadable file. See presented-frame-terms-README.md.
"""
import importlib.util
import os
import re
import statistics
import sys
from fractions import Fraction

USAGE = ("usage: presented-frame-terms.py [--periods-from-flips] "
         "--refresh-us R LOG [LOG...]")
NOTE = ("A CPU blend is not hardware composition and never counts toward M1, "
        "M2 or M3.")
# name, unit
VALUES = (("flip_to_commit", "us"), ("blend", "us"), ("commit_rest", "us"),
          ("return_to_flip", "us"), ("flip_to_seen", "us"),
          ("flip_interval", "us"), ("interval_minus_seq_periods", "us"),
          ("predicted_periods", "periods"), ("flip_seq_diff", "periods"))


def load(name):
    """A script beside this one, as a module."""
    sys.dont_write_bytecode = True
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), name)
    spec = importlib.util.spec_from_file_location(
        name[:-3].replace("-", "_"), path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


clm = load("compose-latch-metrics.py")  # its log parser and validation


def pair_reason(frame, previous):
    """Why frame and its predecessor give no flip-to-flip split, or None."""
    if previous is None or not previous.get("times_record"):
        return "no `frame_times` record of the previous submission"
    if frame["flip_ns"] is None or previous["flip_ns"] is None:
        return "no valid flip time in this frame or the previous one"
    if frame["flip_ns"] < frame["commit_start_ns"]:
        return "the flip time is before the start of the commit call"
    if frame["flip_ns"] <= previous["flip_ns"]:
        return "the flip time is not after the previous one"
    return None


def split(frame, previous, composed, refresh_us):
    """(values, reasons, residual) of one frame. `composed`: the frame's run
    has compose records."""
    values = {name: None for name, _ in VALUES}
    reasons = {}
    why = pair_reason(frame, previous)
    if why:
        return values, {name: why for name in values}, None

    start, flip = frame["commit_start_ns"], frame["flip_ns"]
    last = previous["flip_ns"]
    commit = frame["commit_us"]
    # Whole microseconds, rounded down.
    values["flip_to_commit"] = (start - last) // 1000
    values["return_to_flip"] = (flip - start - commit * 1000) // 1000
    values["flip_interval"] = (flip - last) // 1000

    blend = frame.get("blend_us")
    if not composed:
        values["commit_rest"] = commit
        reasons["blend"] = "a run without composition"
    elif blend is not None:
        values["blend"] = blend
        values["commit_rest"] = commit - blend
    else:
        reasons["blend"] = reasons["commit_rest"] = (
            "no blend time for this frame in a run with composition")

    latency = frame["latency_us"]
    if latency is None:
        reasons["flip_to_seen"] = "latency_us=-"
    else:
        values["flip_to_seen"] = (start + latency * 1000 - flip) // 1000

    values["predicted_periods"] = max(1, int(
        -(-(start - last + commit * 1000) // (refresh_us * 1000))))
    diff, why = clm.flip_seq_diff(frame, previous)
    values["flip_seq_diff"] = diff
    if diff is None:
        reasons["flip_seq_diff"] = why
        reasons["interval_minus_seq_periods"] = why
    else:
        values["interval_minus_seq_periods"] = (
            (flip - last) / 1000 - diff * refresh_us)

    residual = None
    if values["commit_rest"] is not None:
        residual = values["flip_interval"] - (
            values["flip_to_commit"] + (values["blend"] or 0)
            + values["commit_rest"] + values["return_to_flip"])
    return values, reasons, residual


def flip_compare(pp, frame, previous, refresh_us):
    """presented-periods.py's comparison of one frame: (result, reason)."""
    if previous is not None and not previous.get("times_record"):
        previous = None
    # str() gives back the decimal of --refresh-us, so the division is exact.
    return pp.compare(frame, previous, Fraction(str(refresh_us)))


def analyse(path, refresh_us, pp=None):
    """`pp`: presented-periods.py, with --periods-from-flips."""
    log = clm.read(path)
    # The checks compose-latch-metrics.py makes while it reports (pixels,
    # blend longer than the commit, a trace of another run).
    clm.report(log, None)
    timed = {key: f for key, f in log.frames.items() if f.get("times_record")}
    if not timed:
        raise clm.Bad("no frame_times record (run `rotate` with "
                      "--frame-records)")
    composed_runs = {key[0] for key, f in log.frames.items()
                     if f.get("composed_record") or f.get("composed_trace")}
    result = {"path": path, "composed": bool(composed_runs),
              "blend_mode": log.blend_mode,
              "records": len(timed), "first": 0, "second": [], "rows": [],
              "residuals": [], "flips": [], "second_flips": []}
    if composed_runs and composed_runs != {key[0] for key in timed}:
        raise clm.Bad("runs with and without composition in one log")
    for key in sorted(timed):
        run, sub = key
        if sub == 1:
            result["first"] += 1
            continue
        row = split(timed[key], log.frames.get((run, sub - 1)),
                    run in composed_runs, refresh_us)
        if row[2] is not None:
            result["residuals"].append(row[2])
        flips = None
        if pp:
            found, why = flip_compare(pp, timed[key],
                                      log.frames.get((run, sub - 1)),
                                      refresh_us)
            flips = (run, sub, row[0]["predicted_periods"], found, why)
        if sub == 2:
            result["second"].append((run, row))
            result["second_flips"].append(flips)
        else:
            result["rows"].append(row)
            result["flips"].append(flips)
    return result


def show(value):
    if isinstance(value, float):
        value = round(value, 1) + 0.0
    return clm.show(value)


def have(rows, name):
    return [r[0][name] for r in rows if r[0][name] is not None]


def periods_line(rows):
    pairs = [(r[0]["predicted_periods"], r[0]["flip_seq_diff"]) for r in rows]
    known = [(p, o) for p, o in pairs if p is not None and o is not None]
    return ("Periods, observed `flip_seq_diff` against predicted: equal %d, "
            "observed more %d, observed fewer %d, n/a %d." % (
                sum(o == p for p, o in known), sum(o > p for p, o in known),
                sum(o < p for p, o in known), len(pairs) - len(known)))


def flip_lines(pp, flips):
    """Predicted periods against those counted from `flip_ns`, and what
    `flip_seq_diff` counts beyond them."""
    found = [f[3] for f in flips if f[3] is not None]
    known = [(f[2], f[3]["periods"]) for f in flips
             if f[2] is not None and f[3] is not None]
    out = ["Periods, observed from `flip_ns` against predicted: equal %d, "
           "observed more %d, observed fewer %d, n/a %d." % (
               sum(o == p for p, o in known), sum(o > p for p, o in known),
               sum(o < p for p, o in known), len(flips) - len(known)),
           "Periods from `flip_ns` (value: frames): %s." % (
               pp.distribution(f["periods"] for f in found) or "n/a"),
           "`flip_seq_diff` minus periods from `flip_ns` (value: frames): %s."
           % (pp.distribution(f["offset"] for f in found) or "n/a")]
    if found:
        out.append("Largest distance from a whole number of periods: %.4f; "
                   "frames above %.2f periods (still counted): %d." % (
                       max(f["distance"] for f in found), float(pp.LIMIT),
                       sum(f["distance"] > pp.LIMIT for f in found)))
    return out


def flip_log_lines(pp, result):
    flips = result["flips"]
    out = flip_lines(pp, flips)
    far = [f for f in flips if f[3] is not None and f[3]["distance"] > pp.LIMIT]
    for run, sub, _, found, _ in far[:pp.LISTED]:
        out.append("- run %d submission %d: flip to flip %d ns, periods %d, "
                   "distance %.4f" % (run, sub, found["interval_ns"],
                                      found["periods"], found["distance"]))
    if len(far) > pp.LISTED:
        out.append("- %d more not listed" % (len(far) - pp.LISTED))
    missing = {}
    for flip in flips:
        if flip[3] is None:
            missing[flip[4]] = missing.get(flip[4], 0) + 1
    for why in sorted(missing):
        out.append("- not compared: %d frames: %s" % (missing[why], why))
    return out


def residual_line(residuals):
    if not residuals:
        return "Largest residual of terms 1 to 4: n/a (0 frames)."
    worst = max(residuals, key=abs)
    return ("Largest residual of terms 1 to 4 (flip_interval minus their sum): "
            "%d us over %d frames; rounding allows 0 or 1 us." %
            (worst, len(residuals)))


def log_section(result, pp=None):
    rows = result["rows"]
    out = ["## %s" % result["path"], "",
           "Composed: %s. `frame_times` records: %d. Left out: submission 1 "
           "(%d). Own line: submission 2 (%d). Frames in the table: %d." % (
               "yes" if result["composed"] else "no", result["records"],
               result["first"], len(result["second"]), len(rows)),
           "", "| value | unit | n | n/a | median | p95 | min | max |",
           "|---|---|---|---|---|---|---|---|"]
    for name, unit in VALUES:
        data = have(rows, name)
        stats = ((statistics.median(data), clm.p95(data), min(data), max(data))
                 if data else (None,) * 4)
        out.append("| %s | %s | %d | %d | %s |" % (
            name, unit, len(data), len(rows) - len(data),
            " | ".join(map(show, stats))))
    out += [""] + (flip_log_lines(pp, result) if pp
                   else [periods_line(rows)]) + [""]
    for (run, (values, _, residual)), flips in zip(result["second"],
                                                   result["second_flips"]):
        line = ("Submission 2 (run %d; not in the table; its predecessor's "
                "flip is the modeset's): %s residual=%s" % (
                    run, " ".join("%s=%s" % (n, show(values[n]))
                                  for n, _ in VALUES), show(residual)))
        if pp:
            found = flips[3] or {}
            line += " periods_from_flip_ns=%s flip_seq_diff_minus_periods=%s" % (
                show(found.get("periods")), show(found.get("offset")))
        out.append(line)
    if not result["second"]:
        out.append("Submission 2: n/a (no record).")
    out += ["", residual_line(result["residuals"])]
    missing = {}
    for values, reasons, _ in rows:
        for name, reason in reasons.items():
            missing[(name, reason)] = missing.get((name, reason), 0) + 1
    if missing:
        out.append("")
        order = [n for n, _ in VALUES]
        for name, reason in sorted(missing,
                                   key=lambda m: (order.index(m[0]), m[1])):
            out.append("- n/a %s: %d frames: %s" % (
                name, missing[(name, reason)], reason))
    out.append("")
    return out


def over_section(results, composed, pp=None):
    group = [r for r in results if r["composed"] == composed]
    if not group:
        return []
    out = ["## Over the %d logs %s composition" % (
        len(group), "with" if composed else "without"), "",
        "Median of the per-log medians, with the smallest and largest of "
        "those medians.", "",
        "| value | unit | logs | logs n/a | median of medians | min | max |",
        "|---|---|---|---|---|---|---|"]
    for name, unit in VALUES:
        medians = [statistics.median(d) for d in
                   (have(r["rows"], name) for r in group) if d]
        stats = ((statistics.median(medians), min(medians), max(medians))
                 if medians else (None,) * 3)
        out.append("| %s | %s | %d | %d | %s |" % (
            name, unit, len(medians), len(group) - len(medians),
            " | ".join(map(show, stats))))
    if pp:
        out += [""] + flip_lines(pp, [f for r in group for f in r["flips"]])
    out += ["", residual_line([x for r in group for x in r["residuals"]]), ""]
    return out


def report(results, refresh_us, pp=None):
    out = ["# Presented frames split into latch-budget terms", "", NOTE, "",
           "Refresh period given: %s us. Times in us, rounded down; values "
           "are sums of budget terms or bounds, see "
           "presented-frame-terms-README.md." % show(refresh_us), ""]
    if pp:
        # %s, not show(): the exact R matters for the counting.
        out += ["Source of the observed periods: flip timestamps "
                "(--periods-from-flips), flip_ns[k] - flip_ns[k-1] over R = %s "
                "us, nearest whole number, half up, as presented-periods.py "
                "counts. `flip_seq_diff` is not compared with "
                "`predicted_periods`." % refresh_us, ""]
    modes = [r["blend_mode"] for r in results if r["blend_mode"]]
    if modes:
        out += ["Blend mode of the composed logs: %s." % modes[0], ""]
    for result in results:
        out += log_section(result, pp)
    out += over_section(results, True, pp) + over_section(results, False, pp)
    return "\n".join(out).rstrip("\n") + "\n"


def arguments(argv):
    refresh = None
    paths = []
    from_flips = False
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
        elif arg == "--periods-from-flips":
            from_flips = True
        elif arg.startswith("-"):
            raise ValueError("unknown option %s" % arg)
        else:
            paths.append(arg)
    if refresh is None:
        raise ValueError("--refresh-us is required")
    if not paths:
        raise ValueError("need at least one LOG")
    return paths, refresh, from_flips


def main(argv):
    if argv in (["-h"], ["--help"]):
        print(USAGE)
        return 0
    try:
        paths, refresh, from_flips = arguments(argv)
    except ValueError as e:
        sys.stderr.write("presented-frame-terms: %s\n%s\n" % (e, USAGE))
        return 2
    pp = load("presented-periods.py") if from_flips else None
    results = []
    for path in paths:
        try:
            results.append(analyse(path, refresh, pp))
        except OSError as e:
            sys.stderr.write("presented-frame-terms: cannot read %s: %s\n"
                             % (path, e.strerror))
            return 2
        except clm.Bad as e:
            sys.stderr.write("presented-frame-terms: %s: %s\n" % (path, e))
            return 1
    composed = [r for r in results if r["composed"]]
    for result in composed[1:]:
        if result["blend_mode"] != composed[0]["blend_mode"]:
            sys.stderr.write(
                "presented-frame-terms: blend modes differ: %s has %s, %s has "
                "%s\n" % (composed[0]["path"],
                          composed[0]["blend_mode"] or "not named",
                          result["path"],
                          result["blend_mode"] or "not named"))
            return 1
    sys.stdout.write(report(results, refresh, pp))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
