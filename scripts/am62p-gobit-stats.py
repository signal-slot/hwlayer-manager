#!/usr/bin/env python3
"""Summarise a GOSAMPLE trace: how long the AM62P DSS GO bit stays set.

Run: python3 -I scripts/am62p-gobit-stats.py [OPTIONS] [FILE]
Reads the `GOSAMPLE <monotonic-ns> <hex>` lines written by
scripts/am62p-gobit-sample.sh, from FILE (or stdin, or `-`).

    ssh <board> sh -s < scripts/am62p-gobit-sample.sh > gobits.txt
    python3 -I scripts/am62p-gobit-stats.py gobits.txt

Every duration is bounded by the sampling interval of the trace: the tool
prints that interval, the bound it puts on the figures, and says so on the
output, because a reader of a report needs to see the limit next to the
number. Nothing here is a board result: the tool only parses text, it never
reads /dev/mem or any device. Python 3 standard library only.

Exit status: 0 the input was read (even with no samples and no transitions),
2 a usage or read error.
"""
import re
import sys

DEFAULT_GO_BIT = 5
# The M3-03 test plan's latch timeout, docs/m3-03-test-plan.md section 3.2:
# a commit with no latch inside it is reported by the firmware as a latch
# timeout. Used only as the window in which a commit's latch is looked for.
COMMIT_WINDOW_US = 200000.0
MALFORMED_SHOWN = 5

SAMPLE_RE = re.compile(r"^GOSAMPLE ([0-9]+) (0[xX][0-9a-fA-F]+)$")
SKIP_RE = re.compile(r"^GOSAMPLE SKIP:(.*)$")
COMMIT_RE = re.compile(r"^([0-9]+)(?:[ \t]+(.*))?$")


def die(msg):
    sys.stderr.write("am62p-gobit-stats: %s\n" % msg)
    raise SystemExit(2)


def usage():
    sys.stderr.write(
        "usage: python3 -I scripts/am62p-gobit-stats.py [OPTIONS] [FILE]\n"
        "  FILE                       a file of GOSAMPLE lines (default stdin)\n"
        "  --gobit N                  bit number of the GO bit (default %d)\n"
        "  --commits FILE             commit times to align (one per line, see the README)\n"
        "  --commit-time-unit UNIT    us or ns, the unit of the commit times (default us)\n"
        "  --commit-clock-offset-ns N added to every commit time, to bring the console\n"
        "                             clock onto the sampler clock (default 0)\n"
        "  --commit-window-us N       how far after a commit to look for its latch\n"
        "                             (default %d, the plan's latch timeout)\n"
        % (DEFAULT_GO_BIT, int(COMMIT_WINDOW_US))
    )


def median(xs):
    s = sorted(xs)
    n = len(s)
    if n == 0:
        return None
    m = n // 2
    if n % 2:
        return float(s[m])
    return (s[m - 1] + s[m]) / 2.0


def us(v):
    """Microseconds as a string: whole numbers stay whole."""
    if v is None:
        return "none"
    r = round(v, 3)
    if r == int(r):
        return str(int(r))
    return ("%.3f" % r).rstrip("0")


def parse_samples(lines, gobit):
    """-> (samples, stats). samples is [(ns, go), ...] in the order read."""
    samples = []
    malformed = []
    skipped = 0
    skip_reason = ""
    comments = 0
    out_of_order = 0
    counts = {}
    prev = None
    for no, raw in enumerate(lines, 1):
        line = raw.rstrip()
        if not line.strip():
            continue
        if line.lstrip().startswith("#"):
            comments += 1
            continue
        m = SKIP_RE.match(line)
        if m:
            skipped += 1
            if not skip_reason:
                skip_reason = m.group(1).strip()
            continue
        m = SAMPLE_RE.match(line)
        if m:
            ns = int(m.group(1))
            value = int(m.group(2), 16)
            # A stamp equal to the previous one is the clock's granularity, not
            # an error: /proc/uptime prints centiseconds, so a loop faster than
            # that lands on the same stamp twice, and those samples are kept.
            # A stamp behind the previous kept one cannot be placed on the
            # trace, so it is dropped and counted; samples stay dropped until
            # the stamps pass it again, which is what a wall clock that was
            # stepped looks like.
            if prev is not None and ns < prev:
                out_of_order += 1
                continue
            prev = ns
            samples.append((ns, (value >> gobit) & 1))
            counts[value] = counts.get(value, 0) + 1
            continue
        malformed.append((no, line))
    stats = {
        "malformed": malformed,
        "skipped": skipped,
        "skip_reason": skip_reason,
        "comments": comments,
        "out_of_order": out_of_order,
        "counts": counts,
    }
    return samples, stats


def set_periods(samples):
    """-> list of [start_ns_or_None, end_ns_or_None], one per set run.

    start is None when the run was already set in the first sample, so it
    began at or before the first reading and its start cannot be placed; end
    is None for a run still set in the last sample. Only a run with both ends
    has a measurable duration.
    """
    runs = []
    in_run = False
    # A run that is already going in the first sample began at or before the
    # first reading, so its start cannot be placed: it is recorded as None.
    start = None
    for k, (ns, go) in enumerate(samples):
        if go:
            if not in_run:
                in_run = True
                start = None if k == 0 else ns
        elif in_run:
            runs.append([start, ns])
            in_run = False
            start = None
    if in_run:
        runs.append([start, None])
    return runs


def read_commits(path, unit, offset_ns):
    times = []
    malformed = 0
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        for raw in fh:
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            m = COMMIT_RE.match(line)
            if not m:
                malformed += 1
                continue
            t = int(m.group(1))
            if unit == "us":
                t *= 1000
            times.append((t + offset_ns, (m.group(2) or "").strip()))
    return times, malformed


def main(argv):
    gobit = DEFAULT_GO_BIT
    path = None
    commits = None
    unit = "us"
    offset_ns = 0
    window_us = COMMIT_WINDOW_US
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ("--gobit", "--commits", "--commit-time-unit",
                 "--commit-clock-offset-ns", "--commit-window-us"):
            i += 1
            if i >= len(argv):
                die("%s needs a value" % a)
            value = argv[i]
        else:
            value = None
        if a == "--gobit":
            try:
                gobit = int(value)
            except ValueError:
                die("--gobit wants a whole number")
            if not 0 <= gobit <= 31:
                die("--gobit must be 0 to 31")
        elif a == "--commits":
            commits = value
        elif a == "--commit-time-unit":
            if value not in ("us", "ns"):
                die("--commit-time-unit is us or ns")
            unit = value
        elif a == "--commit-clock-offset-ns":
            try:
                offset_ns = int(value)
            except ValueError:
                die("--commit-clock-offset-ns wants a whole number")
        elif a == "--commit-window-us":
            try:
                window_us = float(value)
            except ValueError:
                die("--commit-window-us wants a number")
        elif a in ("-h", "--help"):
            usage()
            raise SystemExit(0)
        elif a.startswith("-"):
            die("unknown option %s" % a)
        elif path is None:
            path = a
        else:
            die("more than one FILE")
        i += 1

    if path is None or path == "-":
        lines = sys.stdin.read().splitlines()
    else:
        try:
            with open(path, "r", encoding="utf-8", errors="replace") as fh:
                lines = fh.read().splitlines()
        except OSError as exc:
            die("%s: %s" % (path, exc))

    samples, st = parse_samples(lines, gobit)
    print(
        "GOSAMPLE STATS go-bit=%d lines=%d samples=%d comments=%d "
        "malformed=%d skipped=%d out-of-order=%d"
        % (
            gobit,
            len(lines),
            len(samples),
            st["comments"],
            len(st["malformed"]),
            st["skipped"],
            st["out_of_order"],
        )
    )
    for no, line in st["malformed"][:MALFORMED_SHOWN]:
        short = line if len(line) <= 120 else line[:117] + "..."
        sys.stderr.write("am62p-gobit-stats: malformed line %d: %s\n" % (no, short))
    if len(st["malformed"]) > MALFORMED_SHOWN:
        sys.stderr.write(
            "am62p-gobit-stats: %d malformed line(s) in total\n" % len(st["malformed"])
        )
    if st["skipped"]:
        print("GOSAMPLE SKIP-SEEN %d time(s): %s" % (st["skipped"], st["skip_reason"]))

    if not samples:
        print("GOSAMPLE NOSAMPLES: no GOSAMPLE line was parsed")
        print(
            "GOSAMPLE BOUND: nothing was measured; this is not a statement about "
            "the GO bit"
        )
        return 0

    print(
        "GOSAMPLE RANGE start=%d stop=%d span=%s ms"
        % (samples[0][0], samples[-1][0], us((samples[-1][0] - samples[0][0]) / 1000000.0))
    )
    counts = st["counts"]
    if len(counts) <= 8:
        print(
            "GOSAMPLE VALUES "
            + ", ".join("0x%08x x%d" % (v, c) for v, c in sorted(counts.items()))
        )
    else:
        print("GOSAMPLE VALUES %d distinct values" % len(counts))
    print("GOSAMPLE GO bit set in %d of %d samples" % (sum(1 for _, g in samples if g), len(samples)))

    # The sampling interval is the resolution of the whole measurement. Only
    # strictly increasing pairs count: a repeated stamp is the clock's
    # granularity, and counting it as a 0 us interval would hide it.
    gaps = [
        samples[k + 1][0] - samples[k][0] for k in range(len(samples) - 1)
    ]
    moving = [g for g in gaps if g > 0]
    zero = len(gaps) - len(moving)
    interval = None
    if moving:
        interval = median(moving) / 1000.0
        print(
            "GOSAMPLE INTERVAL min=%sus median=%sus max=%sus (the resolution), "
            "%d of %d consecutive samples share a stamp"
            % (
                us(min(moving) / 1000.0),
                us(interval),
                us(max(moving) / 1000.0),
                zero,
                len(gaps),
            )
        )
    else:
        print(
            "GOSAMPLE INTERVAL none: no two consecutive samples moved apart, so "
            "the resolution is the clock's granularity and nothing more"
        )

    runs = set_periods(samples)
    measured = [(e - s) / 1000.0 for s, e in runs if s is not None and e is not None]
    unknown_start = sum(1 for s, e in runs if s is None)
    open_end = sum(1 for s, e in runs if e is None)
    print(
        "GOSAMPLE SETPERIODS periods=%d with-both-ends=%d "
        "already-set-in-first-sample=%d open-at-end=%d"
        % (len(runs), len(measured), unknown_start, open_end)
    )
    if measured:
        print(
            "GOSAMPLE SETUS min=%sus median=%sus max=%sus"
            % (us(min(measured)), us(median(measured)), us(max(measured)))
        )
    else:
        print("GOSAMPLE SETUS min=none median=none max=none")

    res = us(interval) if interval is not None else "not measurable"
    if measured:
        print(
            "GOSAMPLE BOUND: every figure above is limited by the sampling "
            "interval (%s us). A true set period is longer than its sampled "
            "duration and at most that duration plus two intervals, so the "
            "upper bound on the longest set period is %s us."
            % (res, us(max(measured) + 2.0 * (interval or 0.0)))
        )
    else:
        print(
            "GOSAMPLE BOUND: every figure above is limited by the sampling "
            "interval (%s us); no set period was resolved." % res
        )
    print(
        "GOSAMPLE BOUND: a set period shorter than the sampling interval can fall "
        "between two samples and be missed, so %d set periods is not a claim that "
        "the GO bit never went set." % len(runs)
    )

    if commits is None:
        return 0

    try:
        ctimes, bad = read_commits(commits, unit, offset_ns)
    except OSError as exc:
        die("%s: %s" % (commits, exc))
    print(
        "GOSAMPLE COMMITS %d time(s) from %s (unit %s, clock offset %d ns, %d malformed)"
        % (len(ctimes), commits, unit, offset_ns, bad)
    )
    if offset_ns == 0:
        print(
            "GOSAMPLE COMMIT-CLOCK: the commit times are taken to be on the "
            "sampler clock; pass --commit-clock-offset-ns if they are not."
        )
    matched = []
    for idx, (ct, label) in enumerate(ctimes, 1):
        tag = label or ("commit %d" % idx)
        pick = None
        for p in runs:
            if p[0] is not None and p[0] >= ct:
                pick = p
                break
        if pick is None:
            # No set run starts at or after the commit: the commit may have
            # landed inside a run that was already going.
            for p in runs:
                if p[0] is not None and p[1] is not None and p[1] >= ct:
                    pick = p
                    break
        if pick is None:
            print("GOSAMPLE COMMIT %s: no set period at or after it" % tag)
            continue
        after = (pick[0] - ct) / 1000.0
        if after < 0:
            print(
                "GOSAMPLE COMMIT %s: the set period was already going (%s us "
                "before the commit), so this is not that commit's latch"
                % (tag, us(-after))
            )
            continue
        if after > window_us:
            print(
                "GOSAMPLE COMMIT %s: the first set period is %s us after it, past "
                "the %s us window" % (tag, us(after), us(window_us))
            )
            continue
        if pick[1] is None:
            print(
                "GOSAMPLE COMMIT %s: set at +%s us, still set at the end of the "
                "trace: commit-to-latch not measured" % (tag, us(after))
            )
            continue
        latch = (pick[1] - ct) / 1000.0
        matched.append(latch)
        print(
            "GOSAMPLE COMMIT %s: set at +%s us, clear at +%s us, commit-to-latch "
            "<= %s us" % (tag, us(after), us((pick[1] - ct) / 1000.0), us(latch))
        )
    if matched:
        print(
            "GOSAMPLE COMMITSUMMARY matched=%d min=%sus median=%sus max=%sus "
            "(upper bounds on the true commit-to-latch latency)"
            % (
                len(matched),
                us(min(matched)),
                us(median(matched)),
                us(max(matched)),
            )
        )
    else:
        print("GOSAMPLE COMMITSUMMARY matched=0: no commit had a set period after it")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))