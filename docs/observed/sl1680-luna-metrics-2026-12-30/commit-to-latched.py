"""Commit to latched (M-2a) from one m2scene log, for a variant run.

    python3 -I commit-to-latched.py run-K.log [...]

trace-to-metrics.py prints no METRIC line for a variant, so this applies the
definition of docs/board-metrics.md (a) to the CETRACE lines: latch time (tev,
else t) of `latched` minus t of the `commit result=ok` line with the same
(out, sub). p95 is nearest rank. It also prints the figures without sub=1:
on this board the first commit call returned after its own flip event, so that
value is slightly negative. Units: ms. Standard library only.
"""
import re
import statistics
import sys


def stats(v):
    s = sorted(v)
    return "count=%d min=%.6f median=%.6f p95=%.6f max=%.6f" % (
        len(s), s[0], statistics.median(s), s[-(-len(s) * 95 // 100) - 1], s[-1])


for path in sys.argv[1:]:
    commit, latch = {}, {}
    for line in open(path):
        if not line.startswith("CETRACE "):
            continue
        f = dict(re.findall(r"(\w+)=(\S*)", line))
        key = (f.get("out"), f.get("sub"))
        if f["ev"] == "commit" and f.get("result") == "ok":
            commit[key] = int(f["t"])
        elif f["ev"] == "latched":
            latch[key] = int(f.get("tev", f["t"]))
    d = {k: (latch[k] - commit[k]) / 1e6 for k in commit if k in latch}
    name = path.split("/")[-1]
    print(name, "all", stats(d.values()))
    print(name, "without-sub1", stats([v for k, v in d.items() if k[1] != "1"]))
    print(name, "sub1_ms=%.6f" % min(v for k, v in d.items() if k[1] == "1"),
          "unlatched_commits=%d" % (len(commit) - len(d)))
