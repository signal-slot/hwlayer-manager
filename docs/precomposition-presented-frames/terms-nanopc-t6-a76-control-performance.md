# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-nanopc-t6-2026-12-31/control-run1.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 972 | 1218 | 810 | 1419 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 32 | 44 | 27 | 62 |
| return_to_flip | us | 298 | 0 | 15662 | 15794 | 15194 | 15828 |
| flip_to_seen | us | 298 | 0 | 103 | 131 | 32 | 143 |
| flip_interval | us | 298 | 0 | 16665 | 16729 | 16578 | 16760 |
| interval_minus_seq_periods | us | 298 | 0 | -1.7 | 62.3 | -88.7 | 93.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=836 blend=n/a commit_rest=34 return_to_flip=15791 flip_to_seen=98 flip_interval=16662 interval_minus_seq_periods=-4.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## presented-compose-nanopc-t6-2026-12-31/control-run2.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 962.5 | 1170 | 838 | 1373 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 30 | 43 | 25 | 60 |
| return_to_flip | us | 298 | 0 | 15671 | 15781 | 15152 | 15800 |
| flip_to_seen | us | 298 | 0 | 97.5 | 137 | 90 | 157 |
| flip_interval | us | 298 | 0 | 16665 | 16724 | 16562 | 16757 |
| interval_minus_seq_periods | us | 298 | 0 | -1.7 | 57.3 | -104.7 | 90.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=1059 blend=n/a commit_rest=39 return_to_flip=15533 flip_to_seen=95 flip_interval=16632 interval_minus_seq_periods=-34.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## Over the 2 logs without composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 2 | 0 | 967.2 | 962.5 | 972 |
| blend | us | 0 | 2 | n/a | n/a | n/a |
| commit_rest | us | 2 | 0 | 31 | 30 | 32 |
| return_to_flip | us | 2 | 0 | 15666.5 | 15662 | 15671 |
| flip_to_seen | us | 2 | 0 | 100.2 | 97.5 | 103 |
| flip_interval | us | 2 | 0 | 16665 | 16665 | 16665 |
| interval_minus_seq_periods | us | 2 | 0 | -1.7 | -1.7 | -1.7 |
| predicted_periods | periods | 2 | 0 | 1 | 1 | 1 |
| flip_seq_diff | periods | 2 | 0 | 1 | 1 | 1 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 598 frames; rounding allows 0 or 1 us.
