# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-ok3572-c-2026-12-31/control-run1.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 2607 | 2771 | 2429 | 2893 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 91 | 97 | 82 | 137 |
| return_to_flip | us | 298 | 0 | 13966.5 | 14100 | 13682 | 14145 |
| flip_to_seen | us | 298 | 0 | 38 | 45 | 33 | 85 |
| flip_interval | us | 298 | 0 | 16667 | 16669 | 16661 | 16675 |
| interval_minus_seq_periods | us | 298 | 0 | 0.3 | 2.3 | -5.7 | 8.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=2552 blend=n/a commit_rest=114 return_to_flip=13997 flip_to_seen=38 flip_interval=16664 interval_minus_seq_periods=-2.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## presented-compose-ok3572-c-2026-12-31/control-run2.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 2584 | 2735 | 2443 | 2808 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 91 | 97 | 84 | 125 |
| return_to_flip | us | 298 | 0 | 13992 | 14107 | 13747 | 14131 |
| flip_to_seen | us | 298 | 0 | 38 | 42 | 33 | 81 |
| flip_interval | us | 298 | 0 | 16667 | 16669 | 16661 | 16674 |
| interval_minus_seq_periods | us | 298 | 0 | 0.3 | 2.3 | -5.7 | 7.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=2536 blend=n/a commit_rest=113 return_to_flip=14019 flip_to_seen=41 flip_interval=16669 interval_minus_seq_periods=2.3 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## Over the 2 logs without composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 2 | 0 | 2595.5 | 2584 | 2607 |
| blend | us | 0 | 2 | n/a | n/a | n/a |
| commit_rest | us | 2 | 0 | 91 | 91 | 91 |
| return_to_flip | us | 2 | 0 | 13979.2 | 13966.5 | 13992 |
| flip_to_seen | us | 2 | 0 | 38 | 38 | 38 |
| flip_interval | us | 2 | 0 | 16667 | 16667 | 16667 |
| interval_minus_seq_periods | us | 2 | 0 | 0.3 | 0.3 | 0.3 |
| predicted_periods | periods | 2 | 0 | 1 | 1 | 1 |
| flip_seq_diff | periods | 2 | 0 | 1 | 1 | 1 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 598 frames; rounding allows 0 or 1 us.
