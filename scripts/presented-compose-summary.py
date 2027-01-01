#!/usr/bin/env python3
"""Steady-state figures of several `drm-harness --frame-records ... rotate`
runs of one set, without submission 1 (the modeset). Standard library only.

    python3 -I scripts/presented-compose-summary.py --refresh-us R LOG LOG...
    python3 -I scripts/presented-compose-summary.py --control --refresh-us R LOG LOG...

A CPU blend is not hardware composition: the output never counts toward M1, M2
or M3. Exit 0 ok, 1 malformed or mismatching input, 2 usage error or
unreadable file. See presented-compose-summary-README.md.
"""
import os
import re
import statistics
import subprocess
import sys

USAGE = "usage: presented-compose-summary.py [--control] --refresh-us R LOG..."
NOTE = ("NOTE: CPU blend, not hardware composition; never counts toward M1, M2 "
        "or M3.")
COMPOSED = ("blend_us", "commit_us", "commit_minus_blend_us",
            "commit_to_flip_us", "flip_seq_diff")
CONTROL = ("commit_us", "commit_to_flip_us", "flip_seq_diff")
MODE = ("width", "height", "refresh_mhz", "mode", "vrefresh", "clock_khz")
FLIP_CLOCKS = ("monotonic", "other", "unknown")
SEQ_WRAP = 1 << 32  # the kernel's page-flip event has a 32-bit counter
METRICS_SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                              "compose-latch-metrics.py")

TOKEN = r'[a-z][a-z0-9_]*=(?:"(?:\\.|[^"\\])*"|[^\s"]+)'
RECORD = re.compile(r"(output|rotate_result|frame_times)((?: %s)+)$" % TOKEN)
NUMBER = re.compile(r"(?:0|[1-9][0-9]{0,19})$")


class Bad(Exception):
    pass


class Unreadable(Exception):
    pass


def number(f, key, where, dash=False):
    value = f.get(key)
    if value is None:
        raise Bad("%s: no %s=" % (where, key))
    if dash and value == "-":
        return None
    if not NUMBER.match(value):
        raise Bad("%s: %s=%s is not a number" % (where, key, value))
    return int(value)


def parse(path):
    """The selected output's mode, the rotate_result record, the frame_times
    records by submission, and whether the log shows a composition."""
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError as e:
        raise Unreadable("cannot read %s: %s" % (path, e.strerror))
    modes, results, frames = [], [], {}
    composed = False
    for n, raw in enumerate(data.split(b"\n"), 1):
        text = raw.decode("utf-8", errors="replace").rstrip("\r")
        where = "%s line %d" % (path, n)
        if text.startswith("compose ") or (
                text.startswith("CETRACE ") and " ev=compose " in text + " "):
            composed = True
        kind = text.split(" ", 1)[0]
        if kind not in ("output", "rotate_result", "frame_times"):
            continue
        m = RECORD.match(text)
        if not m:
            raise Bad("%s: malformed %s record" % (where, kind))
        f = {k: v.strip('"') for k, v in
             (token.split("=", 1) for token in re.findall(TOKEN, m.group(2)))}
        if kind == "output":
            if f.get("selected") == "yes":
                for key in ("width", "height", "refresh_mhz"):
                    number(f, key, where)
                modes.append(tuple(f.get(key, "-") for key in MODE))
        elif kind == "rotate_result":
            results.append({key: number(f, key, where) for key in
                            ("frames", "dropped", "missed_vblanks")})
        else:
            sub = number(f, "submission", where)
            if sub in frames:
                raise Bad("%s: second frame_times record of submission %d "
                          "(one run per log)" % (where, sub))
            clock = f.get("flip_clock")
            if clock not in FLIP_CLOCKS:
                raise Bad("%s: flip_clock= is not one of %s"
                          % (where, ", ".join(FLIP_CLOCKS)))
            frame = {"commit_start_ns": number(f, "commit_start_ns", where),
                     "commit_us": number(f, "commit_us", where)}
            for key in ("flip_ns", "flip_sequence", "latency_us"):
                frame[key] = number(f, key, where, dash=True)
            if frame["flip_ns"] is not None and clock != "monotonic":
                raise Bad("%s: flip_ns= with flip_clock=%s" % (where, clock))
            if (frame["flip_sequence"] or 0) >= SEQ_WRAP:
                raise Bad("%s: flip_sequence= does not fit 32 bits" % where)
            frames[sub] = frame
    for name, found in (("`output ... selected=yes`", modes),
                        ("`rotate_result`", results)):
        if len(found) != 1:
            raise Bad("%s: %d %s records, need exactly one (the complete "
                      "output of one run)" % (path, len(found), name))
    if not frames:
        raise Bad("%s: no frame_times record (run without --frame-records?)"
                  % path)
    return {"mode": modes[0], "result": results[0], "frames": frames,
            "composed": composed}


def control_values(frames):
    """{submission: values} from the frame_times records, with the rules of
    compose-latch-metrics.py for a value it does not have."""
    out = {}
    for sub, frame in frames.items():
        flip, start = frame["flip_ns"], frame["commit_start_ns"]
        to_flip = None
        if flip is not None and flip >= start:
            to_flip = (flip - start) // 1000
        seq = frame["flip_sequence"]
        previous = frames.get(sub - 1, {}).get("flip_sequence")
        diff = None
        if seq is not None and previous is not None:
            diff = (seq - previous) % SEQ_WRAP
            # Unchanged: no vertical blank counter; upper half: backwards.
            if diff == 0 or diff >= SEQ_WRAP // 2:
                diff = None
        out[sub] = {"commit_us": frame["commit_us"],
                    "commit_to_flip_us": to_flip, "flip_seq_diff": diff}
    return out


def composed_values(path):
    """({submission: values}, blend mode or None, {path: frames}) from the
    FRAME and MODE lines of compose-latch-metrics.py."""
    done = subprocess.run(
        [sys.executable, "-I", METRICS_SCRIPT, os.path.abspath(path)],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        universal_newlines=True, errors="replace")
    if done.returncode:
        message = "%s: %s" % (path, done.stderr.strip())
        if done.returncode == 1:
            raise Bad(message)
        raise Unreadable(message)
    out, mode, paths = {}, None, {}
    for line in done.stdout.splitlines():
        if line.startswith("MODE "):
            f = dict(token.split("=", 1) for token in line.split()[1:])
            mode = f["mode"]
            paths[f["path"]] = int(f["frames"])
        if not line.startswith("FRAME "):
            continue
        f = dict(token.split("=", 1) for token in line.split()[1:])
        if f["run"] != "1":
            raise Bad("%s: the submission ids start again (one run per log)"
                      % path)
        out[int(f["sub"])] = {
            name: None if f[name] == "n/a" else int(f[name])
            for name in COMPOSED}
    if not out:
        raise Bad("%s: no composed frame (a run without --precompose needs "
                  "--control)" % path)
    return out, mode, paths


def load(path, control):
    run = parse(path)
    if control:
        if run["composed"]:
            raise Bad("%s: --control, but the log shows a composition" % path)
        run["values"] = control_values(run["frames"])
        run["blend_mode"], run["paths"] = None, {}
    else:
        run["values"], run["blend_mode"], run["paths"] = composed_values(path)
    run["path"] = path
    return run


def check_same(runs):
    first = runs[0]
    for run in runs[1:]:
        for what, get in (
                ("blend modes", lambda r: r["blend_mode"] or "not named"),
                ("output modes", lambda r: " ".join(
                    "%s=%s" % pair for pair in zip(MODE, r["mode"]))),
                ("requested frame counts", lambda r: r["result"]["frames"]),
                ("frame_times record counts", lambda r: len(r["frames"])),
                ("composed frame counts", lambda r: len(r["values"]))):
            if get(run) != get(first):
                raise Bad("%s differ: %s has %s, %s has %s"
                          % (what, first["path"], get(first), run["path"],
                             get(run)))


def show(value):
    if value is None:
        return "n/a"
    if isinstance(value, float):
        return "%.1f" % value if value % 1 else "%d" % value
    return "%s" % value


def p95(values):
    ordered = sorted(values)
    return ordered[max(1, -(-95 * len(ordered) // 100)) - 1]


def table(out, caption, header, rows):
    out.append("")
    out.append("Table %d. %s" % (sum(x.startswith("Table ") for x in out) + 1,
                                 caption))
    out.append("")
    out.append("| %s |" % " | ".join(header))
    out.append("|%s" % ("---|" * len(header)))
    for row in rows:
        out.append("| %s |" % " | ".join(map(show, row)))


def counted(values):
    """Rows (value, frames), the missing ones last as n/a."""
    have = [v for v in values if v is not None]
    rows = [(v, have.count(v)) for v in sorted(set(have))]
    if len(have) != len(values):
        rows.append(("n/a", len(values) - len(have)))
    return rows


def report(runs, control, refresh_us):
    metrics = CONTROL if control else COMPOSED
    out = [NOTE, ""]
    out.append("%s runs: %d. Output mode: %s. Refresh period given: %d us." % (
        "Control (no --precompose)" if control else "Composed", len(runs),
        " ".join("%s=%s" % pair for pair in zip(MODE, runs[0]["mode"])),
        refresh_us))
    if runs[0]["blend_mode"]:
        paths = {}
        for run in runs:
            for path, frames in run["paths"].items():
                paths[path] = paths.get(path, 0) + frames
        out.append("")
        out.append("Blend mode: %s. Composed frames of all runs by path "
                   "(submission 1 included): %s." % (
                       runs[0]["blend_mode"], ", ".join(
                           "%s %d" % pair for pair in sorted(paths.items()))))

    steady = [{s: v for s, v in r["values"].items() if s != 1} for r in runs]
    table(out, "Runs. Steady frames are those after submission 1.",
          ("run", "log", "frames requested", "frame_times records",
           "frames in the values", "steady frames"),
          [(i, os.path.basename(r["path"]), r["result"]["frames"],
            len(r["frames"]), len(r["values"]), len(steady[i - 1]))
           for i, r in enumerate(runs, 1)])
    table(out, "Submission 1 of each run (includes the modeset); left out of "
          "the figures of the steady frames.",
          ("run",) + metrics,
          [(i,) + tuple(r["values"].get(1, {}).get(m) for m in metrics)
           for i, r in enumerate(runs, 1)])

    rows, medians = [], {m: [] for m in metrics}
    for i, frames in enumerate(steady, 1):
        for metric in metrics:
            have = [frames[s][metric] for s in sorted(frames)
                    if frames[s][metric] is not None]
            stats = (None,) * 4
            if have:
                stats = (statistics.median(have), p95(have), min(have),
                         max(have))
                medians[metric].append(stats[0])
            rows.append((i, metric, len(have), len(frames) - len(have)) + stats)
    table(out, "Steady frames of each run (p95 is nearest-rank).",
          ("run", "metric", "n", "n/a", "median", "p95", "min", "max"), rows)

    rows = []
    for metric in metrics:
        have = medians[metric]
        stats = (None,) * 4
        if have:
            middle = statistics.median(have)
            spread = None
            if middle:
                spread = "%.1f" % (100.0 * (max(have) - min(have)) / middle)
            stats = (middle, min(have), max(have), spread)
        rows.append((metric, len(have), len(runs) - len(have)) + stats)
    table(out, "Across runs, over the per-run medians; spread is (max - min) / "
          "median.",
          ("metric", "runs", "runs n/a", "median of medians", "min", "max",
           "spread %"), rows)

    pooled = [frames[s] for frames in steady for s in sorted(frames)]
    table(out, "Steady frames of all runs by flip_seq_diff (refresh periods "
          "between two flips).", ("flip_seq_diff", "frames"),
          counted([v["flip_seq_diff"] for v in pooled]))
    table(out, "Steady frames of all runs by ceil(commit_to_flip_us / %d)."
          % refresh_us, ("ceil", "frames"),
          counted([None if v["commit_to_flip_us"] is None
                   else -(-v["commit_to_flip_us"] // refresh_us)
                   for v in pooled]))
    table(out, "Totals of the rotate_result records, as the harness counted "
          "them over each whole run.", ("field", "total"),
          [(key, sum(r["result"][key] for r in runs))
           for key in ("dropped", "missed_vblanks")])
    return "\n".join(out) + "\n"


def arguments(argv):
    control, refresh, paths = False, None, []
    args = list(argv)
    while args:
        arg = args.pop(0)
        if arg == "--control":
            control = True
        elif arg == "--refresh-us":
            value = args.pop(0) if args else ""
            if refresh is not None or not re.match(r"[1-9][0-9]{0,8}$", value):
                raise ValueError("--refresh-us needs one positive integer")
            refresh = int(value)
        elif arg.startswith("-"):
            raise ValueError("unknown option %s" % arg)
        else:
            paths.append(arg)
    if refresh is None:
        raise ValueError("--refresh-us is required")
    if not paths:
        raise ValueError("need at least one LOG")
    return control, refresh, paths


def main(argv):
    if argv in (["-h"], ["--help"]):
        print(USAGE)
        return 0
    try:
        control, refresh, paths = arguments(argv)
    except ValueError as e:
        sys.stderr.write("presented-compose-summary: %s\n%s\n" % (e, USAGE))
        return 2
    try:
        runs = [load(path, control) for path in paths]
        check_same(runs)
    except Unreadable as e:
        sys.stderr.write("presented-compose-summary: %s\n" % e)
        return 2
    except Bad as e:
        sys.stderr.write("presented-compose-summary: %s\n" % e)
        return 1
    sys.stdout.write(report(runs, control, refresh))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
