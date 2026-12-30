#!/usr/bin/env python3
"""Late frames from latched-to-latched intervals of one m2scene log
(CETRACE v=1, docs/trace-format.md). Standard library only.

    python3 -I scripts/frame-interval-metrics.py --refresh-hz HZ [--late-factor F] [LOG]

Prints a RUN line and METRIC lines. Exit 0 ok, 2 input error. See
frame-interval-metrics-README.md.
"""
import re
import sys

NS = 10**9


class Bad(Exception):
    pass


def fields(line):
    f = {}
    for t in re.findall(r'[a-z][a-z0-9_]*=(?:"[^"\n]*"|\S*)', line):
        k, _, v = t.partition("=")
        f.setdefault(k, v.strip('"'))
    return f


def read(text):
    date = None
    freq = NS
    lat = {}
    top_format = None
    for n, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        m = re.match(r"#\s*date\s*[:=]\s*(\d{4}-\d{2}-\d{2})\s*$", line)
        if m:
            if date and date != m.group(1):
                raise Bad("line %d: two different dates" % n)
            date = m.group(1)
            continue
        if line.startswith("RUN "):
            m = re.search(r"\stop_format=(\S+)", line)
            if m:
                top_format = m.group(1)
        if not line.startswith("CETRACE"):
            continue
        f = fields(line)
        if f.get("v") != "1":
            raise Bad("line %d: unknown or missing version" % n)
        if f.get("ev") == "hdr" and f.get("freq_hz", "").isdigit() \
                and int(f["freq_hz"]) > 0:
            freq = int(f["freq_hz"])
        if f.get("ev") != "latched":
            continue
        v = f.get("tev", f.get("t"))
        if v is None or not v.isdigit():
            raise Bad("line %d: latched without numeric tev/t" % n)
        lat.setdefault(f.get("out", "0"), []).append(int(v))
    if not date:
        raise Bad("no '# date: YYYY-MM-DD' comment line in the log")
    return date, freq, lat, top_format


def main(argv):
    args = argv[1:]
    hz = None
    factor = 1.5
    path = None
    try:
        while args:
            a = args.pop(0)
            if a == "--refresh-hz" and args:
                hz = float(args.pop(0))
            elif a == "--late-factor" and args:
                factor = float(args.pop(0))
            elif path is None and not a.startswith("--"):
                path = a
            else:
                raise ValueError(a)
    except ValueError:
        sys.stderr.write("usage: frame-interval-metrics.py --refresh-hz HZ "
                         "[--late-factor F] [LOG]\n")
        return 2
    if hz is None or not hz > 0 or not factor > 0 or hz == float("inf") \
            or factor == float("inf"):
        sys.stderr.write("frame-interval-metrics: --refresh-hz must be given "
                         "and positive, --late-factor positive\n")
        return 2
    try:
        text = open(path).read() if path else sys.stdin.read()
        date, freq, lat, top_format = read(text)
        iv = []
        for ts in lat.values():
            for a, b in zip(ts, ts[1:]):
                if b < a:
                    raise Bad("latched times go backwards")
                iv.append((b - a) * 1000.0 / freq)
        if not iv:
            raise Bad("fewer than 2 latched events on one output")
    except (Bad, OSError, UnicodeDecodeError) as e:
        sys.stderr.write("frame-interval-metrics: %s\n" % e)
        return 2
    iv.sort()
    n = len(iv)
    limit = factor * 1000.0 / hz
    p95 = iv[-(-95 * n // 100) - 1]
    med = iv[n // 2] if n % 2 else (iv[n // 2 - 1] + iv[n // 2]) / 2
    # A top_format= log is a variant run; metrics-summary keeps it apart by this.
    print("RUN date=%s tool=frame-interval-metrics refresh_hz=%g late_factor=%g%s"
          % (date, hz, factor,
             " top_format=" + top_format if top_format else ""))
    for id_, name, unit, val in (
        ("FI-1.median", "latched-to-latched interval median", "ms", "%.6f" % med),
        ("FI-1.p95", "latched-to-latched interval p95", "ms", "%.6f" % p95),
        ("FI-1.max", "latched-to-latched interval max", "ms", "%.6f" % iv[-1]),
        ("FI-2.late", "late frames (interval > late-factor x refresh period)",
         "", str(sum(1 for x in iv if x > limit))),
        ("FI-2.intervals", "latched-to-latched intervals", "", str(n)),
    ):
        print('METRIC id=%s name="%s"%s value=%s'
              % (id_, name, " unit=" + unit if unit else "", val))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
