#!/usr/bin/env python3
"""Print a Markdown table comparing a Linux and an M7 trace log
(docs/trace-format.md). Standard library only.

    python3 -I scripts/m2-compare-traces.py LINUX_TRACE M7_TRACE

Exit 0 ok, 1 unparsable trace, 2 usage error. The values come from the given
files only; nothing here is a hardware claim. See m2-compare-traces-README.md.
"""
import importlib.util
import os
import sys

_here = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location(
    "trace_to_metrics", os.path.join(_here, "trace-to-metrics.py"))
t2m = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(t2m)

NM = "not measured"
KEYS = ("min", "med", "p99", "max")


def pct(v, p):
    v = sorted(v)
    return v[max(0, -(-p * len(v) // 100) - 1)]  # nearest rank


def stats(v):
    return dict(zip(KEYS, [t2m.ms(min(v)), t2m.ms(t2m.median(v)),
                           t2m.ms(pct(v, 99)), t2m.ms(max(v))]))


def rows_for(path):
    _date, hdr, events, _variant = t2m.read(path)
    times = t2m.clock_ns(hdr, events)
    commit_at, latch_at = {}, {}
    for i, e in enumerate(events):
        key = (e.get("out"), e.get("sub"))
        if e["ev"] == "commit" and e.get("result") == "ok":
            commit_at.setdefault(key, i)
        elif e["ev"] == "latched":
            latch_at.setdefault(key, i)
    r = {"frames": str(len(latch_at)) if events else NM,
         "missed": str(len([k for k in commit_at if k not in latch_at]))
         if commit_at else NM,
         "lat": dict.fromkeys(KEYS, NM), "itv": dict.fromkeys(KEYS, NM)}
    if times:
        def lt(i):
            t, tev = times[i]
            return tev if tev is not None else t
        lats = [lt(i) - times[commit_at[k]][0]
                for k, i in latch_at.items() if k in commit_at]
        if lats:
            r["lat"] = stats(lats)
        by_out = {}
        for k, i in sorted(latch_at.items(), key=lambda kv: kv[1]):
            by_out.setdefault(k[0], []).append(lt(i))
        gaps = [b - a for v in by_out.values() for a, b in zip(v, v[1:])]
        if gaps:
            r["itv"] = stats(gaps)
    return r


def main(argv):
    if len(argv) != 3:
        sys.stderr.write("usage: m2-compare-traces.py LINUX_TRACE M7_TRACE\n")
        return 2
    try:
        a = rows_for(argv[1])
        b = rows_for(argv[2])
    except t2m.Bad as e:
        sys.stderr.write("m2-compare-traces: %s\n" % e)
        return 1
    print("Values come from the given trace files only; this table makes "
          "no hardware claim.\n")
    print("| metric | unit | Linux trace | M7 trace |")
    print("| --- | --- | --- | --- |")

    def row(name, unit, x, y):
        print("| %s | %s | %s | %s |" % (name, unit, x, y))
    row("frame count (latched)", "frames", a["frames"], b["frames"])
    names = {"min": "min", "med": "median", "p99": "p99", "max": "max"}
    for k in KEYS:
        row("commit-to-latch " + names[k], "ms", a["lat"][k], b["lat"][k])
    for k in KEYS:
        row("latch interval " + names[k], "ms", a["itv"][k], b["itv"][k])
    row("missed latches (committed, never latched)", "frames",
        a["missed"], b["missed"])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
