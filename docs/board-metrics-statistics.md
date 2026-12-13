# Board metrics: what median and spread over three runs can say

Evidence tag: **inferred** (a method note, not a measurement). Dated
2026-11-29. This page contains no measured figure.

This page says nothing about M1, M2 or M3. The board-side SoW §10 figures
sit outside the milestones. The method for taking them is in
`docs/board-metrics.md`; this note only explains how to read the numbers.

## Definitions belong to the scripts

The definitions of the summary statistics and of the late-frame count belong
to the scripts and their READMEs. Where this page and a README disagree, the
README wins and this page needs a fix.

- [`scripts/metrics-summary-README.md`](../scripts/metrics-summary-README.md)
  (`scripts/metrics-summary.py`): `median` is `statistics.median`; `spread` is
  `max - min`, "the full range over the runs, not a confidence interval; one
  outlier run widens it"; `iqr` (inclusive quartiles, `q3 - q1`) is printed
  only when `n >= 4`, so three runs give no `iqr`.
- [`scripts/frame-interval-metrics-README.md`](../scripts/frame-interval-metrics-README.md)
  (`scripts/frame-interval-metrics.py`): a late frame is an interval
  `latched[i+1] - latched[i]` "strictly greater than `late-factor / refresh-hz`
  seconds"; the `--late-factor` default is 1.5 refresh periods. A frame latched
  exactly on the limit is not late.
- Per-run figures from the trace come from `scripts/trace-to-metrics.py` (see
  [`scripts/trace-to-metrics-README.md`](../scripts/trace-to-metrics-README.md)).

## Two levels of numbers

Each board gets at least three runs, each of at least 300 frames. (read from source)

- **Per-run figures** describe one run: for example the median and the p99
  of commit-to-latched over that run's frames. With 300 frames, p99 rests on (inferred)
  the three slowest frames; it is a rough tail indicator, not a stable
  quantity.
- **Summary across runs** is built from the per-run figures, not from the
  pooled frames: the median of the run figures (for three runs, the middle
  one) and the spread as min to max of the run figures. Pooling would hide
  run-to-run differences, which are exactly what the spread is for.

Report the summary together with the per-run figures, so a reader can see
the three values behind a median.

## Why three runs give no confidence interval

- A confidence interval needs an estimate of the run-to-run variance. With
  n = 3 that estimate has two degrees of freedom and is itself very
  uncertain; the interval would be wide and its coverage depends on a
  distribution assumption that three points cannot test.
- The runs are not independent samples of "the board". They share boot
  state, clock setup, thermal state and whatever else ran in the same
  session. A min-to-max range over them says how much three back-to-back
  runs differed, not how much a future run will.
- Min to max of three values covers the run-to-run range only loosely; the
  next run can fall outside it. Do not write "±" or "95 %" next to these
  figures, and do not read a gap between two boards as significant just
  because their ranges do not overlap.

So the median and spread are a description of what was seen, with the dates
and the board state of that session. They are not an estimate with a
stated error.

## How a late frame is counted

A frame is **late** when its latched-to-latched interval, from the previous
frame's `latched` timestamp to this one's, exceeds the refresh period times the
`late-factor` (see the frame-interval README linked above). The refresh
period comes from the mode. The tolerance, which is the `late-factor`, must
be written next to every late-frame count; a count without it is not a
result.

### Why the count is sensitive to the tolerance

The `latched` time is the page-flip event timestamp, which is tied to a
vblank. It takes values near multiples of the refresh period, not a
continuous range. A frame shown on time has an interval close to one
period. A frame that missed one vblank has an interval close to two
periods. The intervals therefore cluster near 1x, 2x, and so on, plus
timestamp jitter.

- A tolerance smaller than the jitter of the timestamps counts on-time
  frames as late.
- A tolerance of about one period or more stops separating one-period from
  two-period intervals and counts missed vblanks as on time.
- Between those, a small change of tolerance moves the count only if
  intervals sit near the threshold. The count is stable only when the
  tolerance falls in a gap between the clusters. Re-count at a few
  tolerances and report whether the number moved.

Dropped frames and timeouts are separate: they come from the RESULT line,
not from intervals, and are not part of the late count.

## Comparing boards

Boards run different modes and refresh rates. A fixed microsecond figure is
a different fraction of a refresh period on each. Compare in **refresh
periods as well as microseconds**: give each figure in both units, with the
period used. A late-frame count likewise depends on the period, so counts
from boards with different refresh rates are comparable only when the
tolerance is stated in periods too. Compare only like with like: the same
scene, profile and plane-alpha variant.

## Not covered

Bandwidth and power are not available (no instrument on the farm). This
page does not describe them.
