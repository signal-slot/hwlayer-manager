#!/usr/bin/env python3
"""Count refresh periods per presented frame from the flip timestamps of
`drm-harness --frame-records rotate` logs and check the flip_sequence
difference against them. Standard library only.

    python3 -I scripts/presented-periods.py --refresh-us R LOG [LOG...]

Exit 0 ok (whatever the verdict), 1 malformed or unusable log (reason on
stderr, nothing on stdout), 2 usage error or unreadable file. See
presented-periods-README.md.
"""
import re
import statistics
import sys
from fractions import Fraction

USAGE = "usage: presented-periods.py --refresh-us R LOG [LOG...]"
NOTE = ("A CPU blend is not hardware composition and never counts toward M1, "
        "M2 or M3.")
# In periods. Why this value: presented-periods-README.md.
LIMIT = Fraction(1, 10)
LISTED = 20
SEQ_WRAP = 1 << 32  # the kernel's page-flip event has a 32-bit counter

TOKEN = r'[a-z][a-z0-9_]*=(?:"(?:\\.|[^"\\])*"|[^\s"]+)'
RECORD = re.compile(r"frame_times((?: %s)+)$" % TOKEN)
FIELD = re.compile(r'([a-z][a-z0-9_]*)=("(?:\\.|[^"\\])*"|[^\s"]+)')
NUMBER = re.compile(r"(?:0|[1-9][0-9]{0,19})$")


class Bad(Exception):
    pass


def parse(text, n):
    """submission, flip_ns and flip_sequence of one frame_times record."""
    match = RECORD.match(text)
    if not match:
        raise Bad("line %d: malformed frame_times record" % n)
    fields = {}
    for key, value in FIELD.findall(match.group(1)):
        if key in fields:
            raise Bad("line %d: %s= given twice" % (n, key))
        fields[key] = value
    out = {}
    # latency_us and commit_us are not used, but their absence shows a record
    # that was cut off.
    for key in ("submission", "commit_us", "flip_ns", "flip_sequence",
                "latency_us"):
        value = fields.get(key)
        if value is None:
            raise Bad("line %d: no %s=" % (n, key))
        if value == "-" and key != "submission":
            out[key] = None
        elif NUMBER.match(value):
            out[key] = int(value)
        else:
            raise Bad("line %d: %s=%s is not an unsigned integer"
                      % (n, key, value))
    if out["submission"] < 1:
        raise Bad("line %d: submission=0" % n)
    if (out["flip_sequence"] or 0) >= SEQ_WRAP:
        raise Bad("line %d: flip_sequence= does not fit 32 bits" % n)
    return out


def read(path):
    """The runs of a log, each {submission: record}. Submission ids restart
    when the harness reopens the engine, which starts a new run."""
    runs = []
    last = None
    with open(path, "rb") as fh:
        for n, raw in enumerate(fh, 1):
            text = raw.decode("utf-8", errors="replace").rstrip("\r\n")
            if text.split(" ", 1)[0] != "frame_times":
                continue
            record = parse(text, n)
            sub = record["submission"]
            if last is None or sub <= last:
                runs.append({})
            runs[-1][sub] = record
            last = sub
    if not runs:
        raise Bad("no frame_times record (run `rotate` with --frame-records)")
    return runs


def compare(record, previous, refresh_us):
    """(frame, None), or (None, reason) if this frame cannot be compared."""
    if previous is None:
        return None, "no frame_times record of the previous submission"
    if record["flip_ns"] is None or previous["flip_ns"] is None:
        return None, "flip_ns=- in this frame or the previous one"
    if record["flip_sequence"] is None or previous["flip_sequence"] is None:
        return None, "flip_sequence=- in this frame or the previous one"
    interval = record["flip_ns"] - previous["flip_ns"]
    if interval <= 0:
        return None, "the flip time is not after the previous one"
    exact = Fraction(interval) / (refresh_us * 1000)
    periods = int(exact + Fraction(1, 2))  # nearest, half up
    seq = (record["flip_sequence"] - previous["flip_sequence"]) % SEQ_WRAP
    return {"interval_ns": interval, "periods": periods,
            "distance": abs(exact - periods), "offset": seq - periods}, None


def analyse(path, refresh_us):
    result = {"path": path, "modeset": 0, "frames": [], "missing": {}}
    for index, run in enumerate(read(path), 1):
        for sub in sorted(run):
            if sub == 1:
                result["modeset"] += 1
                continue
            frame, why = compare(run[sub], run.get(sub - 1), refresh_us)
            if frame is None:
                result["missing"][why] = result["missing"].get(why, 0) + 1
            else:
                frame.update(path=path, run=index, sub=sub)
                result["frames"].append(frame)
    return result


def verdict(frames):
    offsets = {f["offset"] for f in frames}
    if not offsets:
        return "n/a"
    if len(offsets) > 1:
        return "mixed"
    offset = offsets.pop()
    return "constant offset %d" % offset if offset else "agree"


def distribution(values):
    counts = {}
    for value in values:
        counts[value] = counts.get(value, 0) + 1
    return ", ".join("%d: %d" % (v, counts[v]) for v in sorted(counts))


def number(value):
    return ("%.1f" % value) if value % 1 else "%d" % value


def report(results, refresh_us):
    frames = [f for r in results for f in r["frames"]]
    missing = {}
    for result in results:
        for why, count in result["missing"].items():
            missing[why] = missing.get(why, 0) + count
    out = ["# Refresh periods from flip timestamps", "", NOTE, "",
           "Refresh period given: %s us. Steady frames compared: %d. Left out: "
           "submission 1, the modeset frame (%d), and frames that cannot be "
           "compared (%d)." % (
               number(float(refresh_us)), len(frames),
               sum(r["modeset"] for r in results), sum(missing.values())), ""]
    for why in sorted(missing):
        out.append("- not compared: %d frames: %s" % (missing[why], why))
    if missing:
        out.append("")
    out += ["| log | frames | periods (value: frames) | offset (value: frames) "
            "| verdict of this log |", "|---|---|---|---|---|"]
    for r in results:
        out.append("| %s | %d | %s | %s | %s |" % (
            r["path"], len(r["frames"]),
            distribution(f["periods"] for f in r["frames"]) or "n/a",
            distribution(f["offset"] for f in r["frames"]) or "n/a",
            verdict(r["frames"])))
    far = [f for f in frames if f["distance"] > LIMIT]
    out += ["", "Periods (value: frames): %s" % distribution(
                f["periods"] for f in frames),
            "Median periods: %s" % number(statistics.median(
                f["periods"] for f in frames)),
            "Sequence difference minus periods (value: frames): %s"
            % distribution(f["offset"] for f in frames),
            "Largest distance from a whole number of periods: %.4f"
            % max(f["distance"] for f in frames),
            "Frames with a distance above %.2f periods: %d"
            % (float(LIMIT), len(far))]
    for f in far[:LISTED]:
        out.append("- %s run %d submission %d: flip to flip %d ns, periods %d, "
                   "distance %.4f, offset %d" % (
                       f["path"], f["run"], f["sub"], f["interval_ns"],
                       f["periods"], f["distance"], f["offset"]))
    if len(far) > LISTED:
        out.append("- %d more not listed" % (len(far) - LISTED))
    out += ["", "Verdict: %s" % verdict(frames)]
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
                    or Fraction(value) < 1):
                raise ValueError("--refresh-us needs one positive number")
            refresh = Fraction(value)
        elif arg.startswith("-"):
            raise ValueError("unknown option %s" % arg)
        else:
            paths.append(arg)
    if refresh is None:
        raise ValueError("--refresh-us is required")
    if not paths:
        raise ValueError("need at least one LOG")
    return paths, refresh


def main(argv):
    if argv in (["-h"], ["--help"]):
        print(USAGE)
        return 0
    try:
        paths, refresh = arguments(argv)
    except ValueError as e:
        sys.stderr.write("presented-periods: %s\n%s\n" % (e, USAGE))
        return 2
    results = []
    for path in paths:
        try:
            results.append(analyse(path, refresh))
        except OSError as e:
            sys.stderr.write("presented-periods: cannot read %s: %s\n"
                             % (path, e.strerror))
            return 2
        except Bad as e:
            sys.stderr.write("presented-periods: %s: %s\n" % (path, e))
            return 1
    if not any(r["frames"] for r in results):
        sys.stderr.write("presented-periods: no steady frame with a flip time "
                         "and a sequence number and a predecessor that has "
                         "both\n")
        return 1
    sys.stdout.write(report(results, refresh))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
