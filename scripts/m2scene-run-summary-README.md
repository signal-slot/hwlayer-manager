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

0 ok. There is no input check: a missing file or figure ends in a Python
traceback, exit 1. This includes a refused scene (no `validate` durations,
`no median for empty data`); record such a session from its logs instead.

## Test

    sh scripts/m2scene-run-summary.test.sh

Small **synthetic** inputs, written by the test itself (invented numbers, not
board data; they say nothing about M1, M2 or M3), checked against the whole
expected output.
