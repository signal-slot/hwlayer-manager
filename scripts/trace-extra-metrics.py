#!/usr/bin/env python3
"""latched-to-released figures from one m2scene log (CETRACE v=1,
docs/trace-format.md). Standard library only.

    python3 -I scripts/trace-extra-metrics.py [--variant NAME] [LOG]

A log whose RUN line has top_format= is a variant run: its RUN line here keeps
the field, and without --variant the name is yuv-top.

LOG is a file, or stdin when omitted. Exit 0 ok, 2 input error (no
'# date: YYYY-MM-DD' line, no latched event, bad option, unreadable file,
malformed CETRACE line). See trace-extra-metrics-README.md.
"""
import re
import sys

WRAP = 1 << 32
NS = 10**9


class Bad(Exception):
    pass


def fields(text, n):
    toks = text.split()
    if len(toks) < 3 or toks[1] != "v=1":
        raise Bad("line %d: malformed or unsupported CETRACE line" % n)
    f = {}
    for t in re.findall(r'[a-z][a-z0-9_]*=(?:"[^"\n]*"|\S*)', text):
        k, _, v = t.partition("=")
        f.setdefault(k, v.strip('"'))
    if "ev" not in f:
        raise Bad("line %d: no ev=" % n)
    for k in ("t", "tev"):
        if k in f and not f[k].isdigit():
            raise Bad("line %d: %s=%s is not an unsigned integer" % (n, k, f[k]))
    if f["ev"] in ("latched", "released") and "t" not in f:
        raise Bad("line %d: ev=%s without t=" % (n, f["ev"]))
    return f


def read(fh):
    date = None
    hdr = {}
    events = []
    top_format = None
    for n, line in enumerate(fh, 1):
        line = line.rstrip("\n")
        m = re.match(r"#\s*date\s*[:=]\s*(\d{4}-\d{2}-\d{2})\s*$", line)
        if m:
            if date and date != m.group(1):
                raise Bad("line %d: two different dates" % n)
            date = m.group(1)
        elif line.startswith("RUN "):
            m = re.search(r"\stop_format=(\S+)", line)
            if m:
                top_format = m.group(1)
        elif line.startswith("CETRACE"):
            f = fields(line, n)
            if f["ev"] == "hdr":
                hdr = f
            elif f["ev"] in ("latched", "released"):
                events.append(f)
    if not date:
        raise Bad("no '# date: YYYY-MM-DD' comment line in the log")
    return date, hdr, events, top_format


def ms(ns):
    ns = int(ns)
    sign = "-" if ns < 0 else ""
    ns = abs(ns)
    return "%s%d.%06d" % (sign, ns // 10**6, ns % 10**6)


def median(v):
    v = sorted(v)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) // 2


def p95(v):
    v = sorted(v)
    return v[max(0, -(-95 * len(v) // 100) - 1)]  # nearest rank


def derive(hdr, events):
    try:
        freq = int(hdr.get("freq_hz", NS))
    except ValueError:
        raise Bad("hdr freq_hz is not an integer")
    if freq <= 0:
        raise Bad("hdr freq_hz must be positive")
    wrap = hdr.get("clock") == "cyc32"
    latched = {}  # sub -> t of the latched line (not tev), raw ticks
    order = []
    released_subs = set()
    deltas = []
    for e in events:
        sub = e.get("sub", "-")
        if e["ev"] == "latched":
            if sub not in latched:
                order.append(sub)
            latched[sub] = int(e["t"])  # sink time, same clock as released t
        elif sub in latched:
            released_subs.add(sub)
            d = int(e["t"]) - latched[sub]
            if wrap:
                d %= WRAP
            deltas.append(d * NS // freq)
    if not latched:
        raise Bad("no latched event in the log")
    unreleased = len([s for s in order if s not in released_subs])
    return deltas, len(order), unreleased


def main(argv):
    variant = None
    args = argv[1:]
    if args[:1] == ["--variant"]:
        if len(args) < 2 or not re.fullmatch(r"[A-Za-z0-9_.-]+", args[1]):
            sys.stderr.write("trace-extra-metrics: --variant needs a NAME "
                             "of letters, digits, _ . -\n")
            return 2
        variant = args[1]
        args = args[2:]
    if len(args) > 1:
        sys.stderr.write("usage: trace-extra-metrics.py [--variant NAME] [LOG]\n")
        return 2
    try:
        if args:
            try:
                fh = open(args[0], encoding="utf-8", errors="replace")
            except OSError as e:
                raise Bad("cannot read %s: %s" % (args[0], e.strerror))
            with fh:
                date, hdr, events, top_format = read(fh)
        else:
            date, hdr, events, top_format = read(sys.stdin)
        deltas, nlatched, unreleased = derive(hdr, events)
    except Bad as e:
        sys.stderr.write("trace-extra-metrics: %s\n" % e)
        return 2
    if variant is None:
        variant = "yuv-top" if top_format else "none"
    print("RUN date=%s side=%s tool=trace-extra-metrics variant=%s%s"
          % (date, hdr.get("src", "linux"), variant,
             " top_format=" + top_format if top_format else ""))

    def m(id_, name, value, unit):
        print('METRIC id=%s name="%s" unit=%s value=%s variant=%s'
              % (id_, name, unit, value, variant))

    m("X-1.latched", "latched frames", nlatched, "frames")
    m("X-1.unreleased", "latched frames without released", unreleased, "frames")
    m("X-1.count", "latched-to-released count", len(deltas), "frames")
    if deltas:
        m("X-1.median", "latched-to-released median", ms(median(deltas)), "ms")
        m("X-1.p95", "latched-to-released p95", ms(p95(deltas)), "ms")
        m("X-1.max", "latched-to-released max", ms(max(deltas)), "ms")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
