# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-reterminal-2026-12-31/control-run1.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 1530.5 | 3385 | 1183 | 3868 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 111 | 165 | 57 | 383 |
| return_to_flip | us | 298 | 0 | 15034.5 | 15155 | 12665 | 15423 |
| flip_to_seen | us | 298 | 0 | -626 | -592 | -639 | -545 |
| flip_interval | us | 298 | 0 | 16666 | 16668 | 16662 | 16672 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 1.3 | -4.7 | 5.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3263 blend=n/a commit_rest=76 return_to_flip=13324 flip_to_seen=-624 flip_interval=16664 interval_minus_seq_periods=-2.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## presented-compose-reterminal-2026-12-31/control-run2.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 1530.5 | 1724 | 1213 | 2210 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 108 | 149 | 57 | 276 |
| return_to_flip | us | 298 | 0 | 15031.5 | 15140 | 14314 | 15386 |
| flip_to_seen | us | 298 | 0 | -628 | -607 | -640 | -580 |
| flip_interval | us | 298 | 0 | 16666 | 16668 | 16662 | 16672 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 1.3 | -4.7 | 5.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3278 blend=n/a commit_rest=79 return_to_flip=13306 flip_to_seen=-625 flip_interval=16664 interval_minus_seq_periods=-2.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## Over the 2 logs without composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 2 | 0 | 1530.5 | 1530.5 | 1530.5 |
| blend | us | 0 | 2 | n/a | n/a | n/a |
| commit_rest | us | 2 | 0 | 109.5 | 108 | 111 |
| return_to_flip | us | 2 | 0 | 15033 | 15031.5 | 15034.5 |
| flip_to_seen | us | 2 | 0 | -627 | -628 | -626 |
| flip_interval | us | 2 | 0 | 16666 | 16666 | 16666 |
| interval_minus_seq_periods | us | 2 | 0 | -0.7 | -0.7 | -0.7 |
| predicted_periods | periods | 2 | 0 | 1 | 1 | 1 |
| flip_seq_diff | periods | 2 | 0 | 1 | 1 | 1 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 598 frames; rounding allows 0 or 1 us.
