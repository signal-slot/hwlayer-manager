#!/usr/bin/env python3
"""Per-run figures, median and spread of one m2scene X-04 session.

Usage:
    python3 -I scripts/m2scene-run-summary.py SESSION_RUNS_DIR

Reads run-K.log (m2scene stdout and stderr, from scripts/board-metrics-run.sh),
run-K.metrics.txt (scripts/trace-to-metrics.py), run-K.extra.txt
(scripts/trace-extra-metrics.py), run-K.proc (scripts/proc-sample.sh at 0.1 s,
through scripts/m2scene-sampler.sh) and run-K.hwm (VmHWM lines of that
adapter) for K = 1, 2, 3. Standard library only. Prints one line per run, then
median and min..max (spread = max - min) over the runs, as
docs/board-metrics-statistics.md defines them. See m2scene-run-summary-README.md.

The validate/commit `dur` figures are selected so that sessions compare:
validate leaves out frame 0 and the final empty frame (layers=0); commit leaves
out sub=1 (the first commit, which also sets the mode) and keeps the final empty
frame's commit. CPU ticks are utime+stime of the last proc-sample sample
(cumulative since the process started); cpu_total_ms is proc-sample's own figure
(last minus first sample), which leaves out the time before the first sample.

A refused scene (committed=0 and a "FAIL frame 0: plan.*" VERDICT) has nothing
to measure: if any run was refused, only the refused runs are listed, no figures
are given and the exit status is 3.

A run has failed when its VERDICT is not "m2scene: DONE" and it is not a
refusal. Its own values are printed, marked FAILED (None where the run left no
data), no median or spread is given, and the exit status is 4, also when other
runs of the set were refused.

A run whose log has a "RUN ... alpha=A" line is a variant run (m2scene
--plane-alpha A), not the fixed scene. All its lines of figures and all rows of
a variant set's summary are marked VARIANT. trace-to-metrics.py writes nothing
for such a run, so its M-* figures are None and have no median. Passing runs
that differ in alpha=, or of which only some have it, are not summarised
together: exit status 1.
"""

import os
import re
import statistics
import sys

EXIT_REFUSED = 3
EXIT_FAILED = 4
SUFFIXES = (".metrics.txt", ".extra.txt", ".proc", ".hwm")


def pct(vals, p):
    s = sorted(vals)
    k = max(0, -(-len(s) * p // 100) - 1)  # nearest rank
    return s[int(k)]


def kv(line):
    return dict(re.findall(r"(\w+)=(\S*)", line))


def one(d, r):
    out = {"run": r}
    with open(os.path.join(d, r + ".log")) as f:
        lines = f.read().splitlines()
    # m2scene names the alpha on its RUN line only when it is not the scene's.
    for ln in lines:
        m = re.match(r"RUN .*\salpha=(\S+)", ln)
        if m:
            out["alpha"] = m.group(1)
    result = [ln for ln in lines if ln.startswith("RESULT ")]
    verdict = [ln for ln in lines if ln.startswith("VERDICT ")]
    if (result and verdict and kv(result[-1]).get("committed") == "0"
            and verdict[-1].startswith("VERDICT m2scene: FAIL frame 0: plan.")):
        # The other inputs hold no figures, but a missing one is still an error.
        for suffix in SUFFIXES:
            open(os.path.join(d, r + suffix)).close()
        out["refused"] = "%s %s" % (result[-1], verdict[-1])
        return out
    # A failed run may have stopped before some figures exist; only such a run
    # is allowed to lack them.
    failed = bool(verdict) and not re.match(r"VERDICT m2scene: DONE( |$)", verdict[-1])
    if failed:
        out["failed"] = verdict[-1][len("VERDICT m2scene: "):]
    vdur, cdur = [], []
    for ln in lines:
        if ln.startswith("RESULT "):
            out.update({k: int(v) for k, v in kv(ln).items()})
        if ln.startswith("VERDICT "):
            out["verdict"] = ln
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
    # Fixed selection, so the figures of different sessions compare:
    # validate drops frame 0 and the empty frame; commit drops sub=1 only.
    if vdur or not failed:
        out["validate0_ms"] = vdur[0] / 1e6
    vdur = vdur[1:]
    for name, v in (("validate", vdur), ("commit", cdur)):
        out[name + "_n"] = len(v)
        if failed and not v:
            continue
        out[name + "_med_us"] = statistics.median(v) / 1e3
        out[name + "_p95_us"] = pct(v, 95) / 1e3
        out[name + "_max_us"] = max(v) / 1e3
    for suffix in (".metrics.txt", ".extra.txt"):
        with open(os.path.join(d, r + suffix)) as f:
            for ln in f:
                m = re.match(r"METRIC id=(\S+) .* value=(\S+)", ln)
                if m:
                    try:
                        out[m.group(1)] = float(m.group(2))
                    except ValueError:
                        pass
    ut = st = None
    with open(os.path.join(d, r + ".proc")) as f:
        for ln in f:
            m = re.match(r"METRIC name=(\S+) unit=\S+ value=(\d+)", ln)
            if not m:
                continue
            if m.group(1) == "cpu_utime_ticks":
                ut = int(m.group(2))
            elif m.group(1) == "cpu_stime_ticks":
                st = int(m.group(2))
            elif m.group(1) in ("cpu_total_ms", "rss_max_kib"):
                out[m.group(1)] = int(m.group(2))
    out["utime"], out["stime"] = ut, st
    if not failed or (ut is not None and st is not None):
        out["cpu_ticks"] = ut + st
        if not failed or out.get("frames"):
            out["cpu_ms_per_frame"] = (ut + st) * 10.0 / out["frames"]
    with open(os.path.join(d, r + ".hwm")) as f:
        hw = [int(x) for x in re.findall(r"vmhwm_kib=(\d+)", f.read())]
    if hw or not failed:
        out["vmhwm_kib"] = max(hw)
    return out


KEYS = [
    ("committed", "committed"), ("latched", "latched"), ("dropped", "dropped"),
    ("timeouts", "timeouts"), ("M-1.median", "M-1 median ms"), ("M-1.max", "M-1 max ms"),
    ("M-1.outliers", "M-1 outliers"), ("M-3.late", "M-3 late"),
    ("M-2a.median", "M-2a median ms"), ("M-2a.p95", "M-2a p95 ms"), ("M-2a.max", "M-2a max ms"),
    ("X-1.median", "X-1 median ms"), ("X-1.p95", "X-1 p95 ms"), ("X-1.max", "X-1 max ms"),
    ("validate_med_us", "validate dur median us"), ("validate_p95_us", "validate dur p95 us"),
    ("validate_max_us", "validate dur max us"), ("commit_med_us", "commit dur median us"),
    ("commit_p95_us", "commit dur p95 us"), ("commit_max_us", "commit dur max us"),
    ("commit0_ms", "frame-0 commit dur ms"), ("cpu_ticks", "CPU ticks utime+stime"),
    ("cpu_ms_per_frame", "CPU ms/frame"), ("cpu_total_ms", "proc-sample cpu_total_ms"),
    ("vmhwm_kib", "peak VmHWM kB"), ("rss_max_kib", "proc-sample rss_max_kib (VmRSS)"),
    ("M-6.violations", "M-6 violations"),
]


def print_run(r):
    if "failed" in r:
        head, mark = "FAILED ", "  FAILED "
    else:
        head, mark = "", "  "
    if "alpha" in r:
        head += "VARIANT (plane alpha %s) " % r["alpha"]
        mark += "VARIANT "
    head += r["verdict"]
    print(r["run"], head)
    print(mark + " ".join("%s=%s" % (k, r.get(k)) for k, _ in KEYS))
    print(mark + "utime=%s stime=%s" % (r["utime"], r["stime"]))


def print_failures(failed):
    for r in failed:
        print("failed: %s: %s" % (r["run"], r["failed"]))


def main():
    d = sys.argv[1]
    runs = [one(d, "run-%d" % k) for k in (1, 2, 3)]
    refused = [r for r in runs if "refused" in r]
    failed = [r for r in runs if "failed" in r]
    if refused:
        for r in refused:
            print(r["run"], r["refused"])
        if failed:
            for r in failed:
                print_run(r)
            print_failures(failed)
            print("no median or spread: the scene was refused in %d of %d runs and %d failed"
                  % (len(refused), len(runs), len(failed)))
            return EXIT_FAILED
        if len(refused) == len(runs):
            print("no figures: the scene was refused")
        else:
            print("no figures: the scene was refused in %d of %d runs; no median over the remaining runs"
                  % (len(refused), len(runs)))
        return EXIT_REFUSED
    alphas = [r.get("alpha") for r in runs]
    if not failed and len(set(alphas)) > 1:
        sys.exit("m2scene-run-summary: runs 1-3 are not one set: plane alpha %s"
                 % ", ".join(a or "of the scene" for a in alphas))
    for r in runs:
        print_run(r)
    if failed:
        print_failures(failed)
        print("no median or spread: %d of %d runs failed" % (len(failed), len(runs)))
        return EXIT_FAILED
    alpha = alphas[0]
    mark = "  "
    if alpha is None:
        print("summary over runs 1-3: median (min-max) spread")
    else:
        mark += "VARIANT "
        print("summary over runs 1-3 of the VARIANT (plane alpha %s), not the fixed scene:"
              " median (min-max) spread" % alpha)
    for k, label in KEYS:
        # Only the trace-to-metrics.py figures may be absent, and only from a variant.
        if alpha is not None and k.startswith("M-") and not any(k in r for r in runs):
            print("%s%-34s none: trace-to-metrics.py gives no figure for a variant run" % (mark, label))
            continue
        v = [r[k] for r in runs]
        print("%s%-34s %.3f (%.3f-%.3f) spread %.3f" % (mark, label, statistics.median(v), min(v), max(v), max(v) - min(v)))
    return 0


sys.exit(main())
