# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-rpi5-2026-12-31/control-run1.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | -167 | -33 | -334 | 671 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 26 | 31 | 23 | 38 |
| return_to_flip | us | 298 | 0 | 16807 | 16852 | 16030 | 16973 |
| flip_to_seen | us | 298 | 0 | -654 | -650 | -656 | 32 |
| flip_interval | us | 298 | 0 | 16667 | 16667 | 16006 | 17327 |
| interval_minus_seq_periods | us | 298 | 0 | 0.3 | 0.3 | -660.7 | 660.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=-286 blend=n/a commit_rest=26 return_to_flip=16924 flip_to_seen=-653 flip_interval=16665 interval_minus_seq_periods=-1.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## presented-compose-rpi5-2026-12-31/control-run2.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | -167 | -35 | -334 | 655 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 26 | 31 | 23 | 47 |
| return_to_flip | us | 298 | 0 | 16807 | 16852 | 16005 | 16975 |
| flip_to_seen | us | 298 | 0 | -655 | -651 | -657 | 26 |
| flip_interval | us | 298 | 0 | 16667 | 16667 | 16006 | 17328 |
| interval_minus_seq_periods | us | 298 | 0 | 0.3 | 0.3 | -660.7 | 661.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=-310 blend=n/a commit_rest=23 return_to_flip=16951 flip_to_seen=-652 flip_interval=16665 interval_minus_seq_periods=-1.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## Over the 2 logs without composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 2 | 0 | -167 | -167 | -167 |
| blend | us | 0 | 2 | n/a | n/a | n/a |
| commit_rest | us | 2 | 0 | 26 | 26 | 26 |
| return_to_flip | us | 2 | 0 | 16807 | 16807 | 16807 |
| flip_to_seen | us | 2 | 0 | -654.5 | -655 | -654 |
| flip_interval | us | 2 | 0 | 16667 | 16667 | 16667 |
| interval_minus_seq_periods | us | 2 | 0 | 0.3 | 0.3 | 0.3 |
| predicted_periods | periods | 2 | 0 | 1 | 1 | 1 |
| flip_seq_diff | periods | 2 | 0 | 1 | 1 | 1 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 598 frames; rounding allows 0 or 1 us.
