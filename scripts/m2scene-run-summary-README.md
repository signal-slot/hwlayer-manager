# m2scene-run-summary.py

Figures of one X-04 `m2scene` session: one line per run, then median and
min..max over the three runs, as
[`docs/board-metrics-statistics.md`](../docs/board-metrics-statistics.md)
defines them. Python 3, standard library only.

    python3 -I scripts/m2scene-run-summary.py DIR > summary-figures.txt

## Input

`DIR` holds these files for K = 1, 2, 3. All 18 are required.

| File | From |
|---|---|
| `run-K.log` | `board-metrics-run.sh` (`m2scene` stdout and stderr) |
| `run-K.metrics.txt` | `trace-to-metrics.py --refresh-us N run-K.log` |
| `run-K.extra.txt` | `trace-extra-metrics.py run-K.log` |
| `run-K.proc` | `proc-sample.sh` through [`m2scene-sampler.sh`](m2scene-sampler-README.md) |
| `run-K.hwm` | `m2scene-sampler.sh` |

The log needs `RESULT` and `VERDICT` lines. Without `--refresh-us`,
`trace-to-metrics.py` gives no `M-1.outliers` or `M-3.late` and the summary
cannot be made.

## Output

For each run `run-K VERDICT ...`, a line of `key=value` figures and a
`utime= stime=` line; then `summary over runs 1-3: median (min-max) spread`
with one row per figure.

- `validate` and `commit` `dur` come from the log: validate without frame 0 and
  the final empty frame (`layers=0`); commit without `sub=1` (the first commit,
  which also sets the mode), its time given alone as `frame-0 commit dur ms`.
  p95 is nearest rank.
- `CPU ticks utime+stime` is the last sample, cumulative since process start;
  `proc-sample cpu_total_ms` is last minus first sample.
- `CPU ms/frame` takes a tick as 10 ms (`clk_tck` 100) and divides by the
  `RESULT` line's `frames`.
- `peak VmHWM kB` is the largest value in `run-K.hwm`.

## Exit codes

| Status | Meaning |
|---|---|
| 0 | figures printed |
| 1 | error: a missing file or figure, or malformed input (Python traceback) |
| 2 | the script itself could not be run (Python's own status) |
| 3 | the scene was refused in one or more runs; no figures |

## Refused scenes

A run counts as refused when its `RESULT` line has `committed=0` and its
`VERDICT` is `m2scene: FAIL frame 0: plan.*`, for example `plan.no_plane`. Only
the refused runs are listed, one line each (run, `RESULT` line, `VERDICT`
line), then one of

    no figures: the scene was refused
    no figures: the scene was refused in N of 3 runs; no median over the remaining runs

and the exit status is 3. Nothing else is printed, also not for the complete
runs of a mixed set; take those from their own files. All six files of every
run must still exist, but those of a refused run other than the log are not
read. Any other failure, such as a device that cannot be used, is not reported
as a refusal.

## A variant set

For a second set of runs in another directory, sample it into that directory
too (see [the sampler](m2scene-sampler-README.md)), make its `.metrics.txt`
and `.extra.txt` files there, and name it here:

    python3 -I scripts/m2scene-run-summary.py variant > variant/summary-figures.txt

## Test

    sh scripts/m2scene-run-summary.test.sh

Small **synthetic** inputs, written by the test itself (invented numbers, not
board data; they say nothing about M1, M2 or M3), checked against the whole
expected output.
