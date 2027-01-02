# presented-compose-summary.py

Steady-state figures of the logs of several `drm-harness ... --frame-records
--frames N rotate` runs of one set, on one board and output. Python 3, standard
library only.

    python3 -I scripts/presented-compose-summary.py --refresh-us R LOG LOG...
    python3 -I scripts/presented-compose-summary.py --control --refresh-us R LOG LOG...

The first form is for runs with `--precompose`, the second for control runs
without it.

**A CPU blend is not hardware composition. Nothing this script prints counts
toward M1, M2 or M3.** It reads logs; it runs nothing on a board and makes no
pass or verdict statement.

[`compose-latch-metrics.py`](compose-latch-metrics-README.md) summarises one
log and keeps the first frame, which includes the modeset. This script leaves
that frame out and puts several runs side by side.

## Input

Each LOG is the complete standard output of **one** run. One or more LOGs; a
set for a page has several. `R` is the refresh period in µs, a positive
integer: `1000000000 / refresh_mhz` of the `output` record. It is required and
is not checked against that record.

Lines read:

| Line | Used for |
|---|---|
| `output ... selected=yes` | the output mode: `width`, `height`, `refresh_mhz`, `mode`, `vrefresh`, `clock_khz` (not the connector or CRTC id) |
| `rotate_result` | `frames` (requested), `dropped`, `missed_vblanks` |
| `frame_times` | one per committed frame |
| `compose`, `CETRACE` | composed runs: read by `compose-latch-metrics.py`. Control runs: must show no composition |

## Where the values come from

- **Composed runs:** the script runs `compose-latch-metrics.py` (the file next
  to it) on each LOG and takes `blend_us`, `commit_us`,
  `commit_minus_blend_us`, `commit_to_flip_us` and `flip_seq_diff` from its
  `FRAME` lines, so the two cannot disagree. Only composed frames are in the
  figures.
- **Control runs:** read from the `frame_times` records, by the same rules as
  `compose-latch-metrics.py`: `commit_us`; `commit_to_flip_us` =
  `floor((flip_ns - commit_start_ns) / 1000)`; `flip_seq_diff` =
  `flip_sequence` minus that of submission `n - 1`, modulo 2^32. The last two
  are `n/a` when the record holds `-`, when the flip is before the commit
  start, when there is no previous sequence number, and when the sequence number
  did not change or went backwards. There is no blend value.

## Rules

- **Submission 1** of each run (modeset) has its own table and is left out of
  the per-run figures, the figures across runs and the counts by value.
  `flip_seq_diff` of submission 2 is kept: it is the distance from the flip of
  submission 1 to its own.
- The `rotate_result` totals are the exception: they are the harness's counts
  over each whole run, and are not recomputed.
- **Per run:** median, nearest-rank p95, min and max of each value over the
  steady frames that have it. `n` frames have it, `n/a` frames do not.
- **Across runs:** median, min and max of the per-run medians, and the spread
  `(max - min) / median` in percent (`n/a` if the median is 0). A run with no
  value for a metric is counted in `runs n/a`.
- **Counts:** the steady frames of all runs by `flip_seq_diff` and by
  `ceil(commit_to_flip_us / R)`, missing values as an `n/a` row. The second is
  the number of refresh periods that cover the interval, not a count of
  vertical blanks. `flip_seq_diff` can also count more periods than passed (on
  the Armadillo-X2, one more, observed 2027-01-01);
  [`presented-periods.py`](presented-periods-README.md) counts them from
  `flip_ns`.
- **Totals:** `dropped` and `missed_vblanks` of the `rotate_result` records.
- **Blend mode:** when the `compose` records name one (`--blend-mode`), a line
  after the first gives the mode and the composed frames of all runs by
  `path`, submission 1 included. Logs of different modes, or with and without
  the field, are refused.
- **Nothing is estimated.** A missing value is `n/a` and counted.
- **Refused** (exit 1): logs whose output mode, requested frame count, number
  of `frame_times` records or number of composed frames differ. So a run that
  ended early is not mixed with complete ones; report it on its own.

The output is Markdown: the note above, one line with the mode and `R`, then
tables with captions: runs, submission 1, per run, across runs, counts by
`flip_seq_diff`, counts by `ceil`, totals. The runs table names each LOG by its
file name only, without the directory.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | ok (also `-h`, `--help`) |
| 1 | malformed or mismatching input: a record that does not parse, a number that is not one, not exactly one selected `output` or one `rotate_result` record, no `frame_times` record, two runs in one log, a composed run with no composed frame, a control run with a composition, a refusal of `compose-latch-metrics.py`, or logs that differ as above |
| 2 | usage error (no or bad `--refresh-us`, unknown option, no LOG) or unreadable file |

On 1 and 2 the reason is on standard error and nothing is on standard output.

## Test

    sh scripts/presented-compose-summary.test.sh

The logs the test writes are **synthetic** (invented numbers, expected values
worked out by hand). It also reads
`docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log` twice
(a virtual device: not a timing claim).
