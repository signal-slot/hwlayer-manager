"""Per-run figures, median and spread for the RK3588 m2scene session of 2026-11-29.

Usage (from the repository root):
    python3 -I docs/observed/rk3588-metrics-2026-11-29/summarise.py \
        docs/observed/rk3588-metrics-2026-11-29

Reads runN.log.gz (m2scene stdout: RESULT and CETRACE lines), runN.metrics.txt
(scripts/trace-to-metrics.py output) and runN.proc.gz (the /proc samples of
run.sh). Standard library only. Prints one line per run, then median and
min..max over the 300-frame runs (run1..run3) and over all five runs.

Frame 0 (sub=1, the first commit, which also sets the mode) and the final
empty frame (layers=0) are excluded from the validate/commit `dur` figures.
CPU time is utime+stime (fields 14 and 15 of /proc/<pid>/stat) of the last
sample before exit, in CLK_TCK ticks; it is a lower bound (the last <=100 ms
of the process are not sampled) with 10 ms resolution.
"""

import gzip
import os
import re
import statistics
import sys

RUNS = ["run1", "run2", "run3", "run4", "run5"]


def pct(vals, p):
    s = sorted(vals)
    k = max(0, -(-len(s) * p // 100) - 1)  # nearest rank
    return s[int(k)]


def kv(line):
    return dict(re.findall(r"(\w+)=(\S+)", line))


def one(d, r):
    out = {"run": r}
    with gzip.open(os.path.join(d, r + ".log.gz"), "rt") as f:
        lines = f.read().splitlines()
    vdur, cdur = [], []
    for ln in lines:
        if ln.startswith("RESULT "):
            out.update({k: int(v) for k, v in kv(ln).items()})
        if not ln.startswith("CETRACE "):
            continue
        f_ = kv(ln)
        ev = f_.get("ev")
        if ev == "validate" and f_.get("layers") != "0" and "dur" in f_:
            vdur.append(int(f_["dur"]))
        if ev == "commit" and f_.get("result") == "ok" and "dur" in f_:
            if f_.get("sub") == "1":
                out["commit0_ms"] = int(f_["dur"]) / 1e6
            else:
                cdur.append(int(f_["dur"]))
    # validate: drop frame 0 (first validate line) as well
    out["validate0_ms"] = vdur[0] / 1e6
    vdur = vdur[1:]
    for name, v in (("validate", vdur), ("commit", cdur)):
        out[name + "_n"] = len(v)
        out[name + "_med_us"] = statistics.median(v) / 1e3
        out[name + "_p95_us"] = pct(v, 95) / 1e3
        out[name + "_max_us"] = max(v) / 1e3
    with open(os.path.join(d, r + ".metrics.txt")) as f:
        for ln in f:
            m = re.match(r"METRIC id=(\S+) .* value=(\S+)", ln)
            if m and m.group(1) in ("M-1.median", "M-1.max", "M-2a.median", "M-2a.p95", "M-2a.max", "M-6.violations"):
                out[m.group(1)] = float(m.group(2))
    with gzip.open(os.path.join(d, r + ".proc.gz"), "rt") as f:
        plines = f.read().splitlines()
    tck = int(plines[0].split()[2])
    samples = [ln for ln in plines if ln.startswith("S ")]
    last = samples[-1]
    stat = re.search(r"stat=\[(.*?)\]", last).group(1)
    rest = stat[stat.rindex(")") + 2 :].split()  # fields from 3 (state) on
    utime, stime = int(rest[11]), int(rest[12])  # fields 14, 15
    hwm = max(int(re.search(r"VmHWM: (\d+) kB", s).group(1)) for s in samples)
    rss = max(int(re.search(r"VmRSS: (\d+) kB", s).group(1)) for s in samples)
    up0 = float(re.search(r"uptime (\S+)", plines[1]).group(1))
    up1 = float(re.search(r"uptime (\S+) exit", plines[-1]).group(1))
    out.update(
        samples=len(samples),
        clk_tck=tck,
        cpu_ticks=utime + stime,
        utime=utime,
        stime=stime,
        cpu_ms_per_frame=(utime + stime) * 1000.0 / tck / out["frames"],
        vmhwm_kb=hwm,
        vmrss_max_kb=rss,
        wall_s=up1 - up0,
    )
    return out


KEYS = [
    "frames", "committed", "latched", "dropped", "timeouts",
    "M-1.median", "M-1.max", "M-2a.median", "M-2a.p95", "M-2a.max", "M-6.violations",
    "validate_med_us", "validate_p95_us", "validate_max_us",
    "commit_med_us", "commit_p95_us", "commit_max_us", "commit0_ms",
    "cpu_ticks", "utime", "stime", "cpu_ms_per_frame", "vmhwm_kb", "vmrss_max_kb",
    "samples", "wall_s",
]


def fmt(v):
    return ("%.3f" % v) if isinstance(v, float) else str(v)


def main():
    d = sys.argv[1]
    res = [one(d, r) for r in RUNS]
    for o in res:
        print(o["run"], " ".join("%s=%s" % (k, fmt(o[k])) for k in KEYS))
    for label, sel in (("runs1-3", res[:3]), ("runs1-5", res)):
        for k in KEYS:
            v = [o[k] for o in sel]
            print(
                "%s %s median=%s min=%s max=%s"
                % (label, k, fmt(statistics.median(v)), fmt(min(v)), fmt(max(v)))
            )


if __name__ == "__main__":
    main()
