# m2scene-run-summary.py

Figures of one X-04 `m2scene` session: one line per run, then median and
min..max over the three runs, as
[`docs/board-metrics-statistics.md`](../docs/board-metrics-statistics.md)
defines them. Python 3, standard library only.

    python3 -I scripts/m2scene-run-summary.py DIR > summary-figures.txt

## Input

`DIR` holds these files for K = 1, 2, 3. All 15 are required.

| File | From |
|---|---|
| `run-K.log` | `board-metrics-run.sh` (`m2scene` stdout and stderr) |
| `run-K.metrics.txt` | `trace-to-metrics.py --refresh-us N run-K.log` |
| `run-K.extra.txt` | `trace-extra-metrics.py run-K.log` |
| `run-K.proc` | `proc-sample.sh` through [`m2scene-sampler.sh`](m2scene-sampler-README.md) |
| `run-K.hwm` | `m2scene-sampler.sh` |

The log needs `RESULT` and `VERDICT` lines. Without `--refresh-us`,
`trace-to-metrics.py` gives no `M-1.outliers` or `M-3.late` and the summary
cannot be made. For a [variant run](#a-variant-set) `run-K.metrics.txt` is empty,
and must still be there.

## Output

For each run `run-K VERDICT ...`, a line of `key=value` figures and a
`utime= stime=` line; then `summary over runs 1-3: median (min-max) spread`
with one row per figure. A session with a failed or refused run has no such
summary (see [Failed runs](#failed-runs) and [Refused scenes](#refused-scenes)).
A variant set is marked (see [A variant set](#a-variant-set)).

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
| 1 | error: a missing file or figure, or malformed input (Python traceback); or scene and variant runs, two plane alphas or two top formats, in one set of passing runs (one message) |
| 2 | the script itself could not be run (Python's own status) |
| 3 | the scene was refused in one or more runs and no other run failed; no figures |
| 4 | one or more runs failed; per-run values only, no median or spread |

## Failed runs

A run has failed when its `VERDICT` is not `m2scene: DONE` and it is not a
refusal (below), for example `m2scene: FAIL frame 100: latch_timeout`. Every
run is listed. A failed one has `FAILED` before its `VERDICT` and before both of
its lines of figures:

    run-2 FAILED VERDICT m2scene: FAIL frame 100: latch_timeout
      FAILED committed=... latched=... ...
      FAILED utime=... stime=...

After the runs comes one line per failed run, then the closing line, instead of
the summary:

    failed: run-2: FAIL frame 100: latch_timeout
    no median or spread: 1 of 3 runs failed

A figure the run did not get far enough to leave is `None`. The values of a
failed run cover only the part that ran, and its `CPU ms/frame` still divides by
the `frames` of the `RESULT` line, which is the number asked for, not the number
done. Do not compare them with those of a complete run.

If other runs of the set were refused, the refused lines come first, then only
the failed runs and their `failed:` lines, then

    no median or spread: the scene was refused in N of 3 runs and M failed

with status 4. All five files of every run must exist. A log with no `VERDICT`
line (a run cut off) is an error, status 1, except when another run of the set
was refused: then the cut-off run is not listed and the status may be 3.

## Refused scenes

A run counts as refused when its `RESULT` line has `committed=0` and its
`VERDICT` is `m2scene: FAIL frame 0: plan.*`, for example `plan.no_plane`. Only
the refused runs are listed, one line each (run, `RESULT` line, `VERDICT`
line), then one of

    no figures: the scene was refused
    no figures: the scene was refused in N of 3 runs; no median over the remaining runs

and the exit status is 3. Nothing else is printed, also not for the complete
runs of a mixed set; take those from their own files (a mixed set with a failed
run is different, see above). All five files of every
run must still exist, but those of a refused run other than the log are not
read. Any other failure, such as a device that cannot be used, is not reported
as a refusal; it is a failed run.

## A variant set

For a second set of runs in another directory, sample it into that directory
too (see [the sampler](m2scene-sampler-README.md)), make its `.metrics.txt`
and `.extra.txt` files there, and name it here:

    python3 -I scripts/m2scene-run-summary.py variant > variant/summary-figures.txt

A run is a variant run when its log's `RUN` line has `alpha=`, which `m2scene`
writes for a `--plane-alpha` other than the scene's, or `top_format=`, which it
writes for `--top-format NV12` or `YUYV`. Its figures are not figures of the
fixed scene, and are marked. The mark names the variant: `(plane alpha 0xffff)`,
`(top format NV12)`, or `(plane alpha 0xffff, top format NV12)`. A set that
mixes variants, or scene and variant runs, is not summarised.

    run-1 VARIANT (plane alpha 0xffff) VERDICT m2scene: DONE
      VARIANT committed=... latched=... ...
      VARIANT utime=... stime=...

The summary's heading is `summary over runs 1-3 of the VARIANT (plane alpha
0xffff), not the fixed scene: median (min-max) spread` (with the variant's own
name in the brackets) and every row begins with
`VARIANT`. A failed run has `FAILED VARIANT` on its lines.

`trace-to-metrics.py` writes no `METRIC` line for a variant run, so the `M-1`,
`M-2a`, `M-3.late` and `M-6` figures are `None` in the run lines, and their rows
read `none: trace-to-metrics.py gives no figure for a variant run`. This script
does not derive them from the log. The other figures are required as for the
scene, `X-1` included (make `.extra.txt` with
`trace-extra-metrics.py --variant plane-alpha`, or `--variant yuv-top`). A
refused variant set prints as [any refused set](#refused-scenes). With `alpha=`
alone it has no mark. A refused run with `top_format=` is marked
`VARIANT (...)` after its run name, and the closing line then says
`the VARIANT was refused` instead of `the scene was refused`.

## Test

    sh scripts/m2scene-run-summary.test.sh

Small **synthetic** inputs, written by the test itself (invented numbers, not
board data; they say nothing about M1, M2 or M3), checked against the whole
expected output.
