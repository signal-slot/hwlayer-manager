# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-stm32mp257f-dk-2026-12-31/control-run1.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 2471 | 2783 | 2251 | 2980 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 106 | 140 | 91 | 289 |
| return_to_flip | us | 298 | 0 | 14087 | 14286 | 13449 | 14328 |
| flip_to_seen | us | 298 | 0 | -577 | -517 | -583 | -392 |
| flip_interval | us | 298 | 0 | 16667 | 16673 | 16655 | 16681 |
| interval_minus_seq_periods | us | 298 | 0 | 0.3 | 6.3 | -11.7 | 14.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=2332 blend=n/a commit_rest=111 return_to_flip=14212 flip_to_seen=-574 flip_interval=16656 interval_minus_seq_periods=-10.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## presented-compose-stm32mp257f-dk-2026-12-31/control-run2.log

Composed: no. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 2532 | 3809 | 2267 | 11072 |
| blend | us | 0 | 298 | n/a | n/a | n/a | n/a |
| commit_rest | us | 298 | 0 | 114 | 210 | 98 | 8291 |
| return_to_flip | us | 298 | 0 | 14010.5 | 14252 | 2197 | 14298 |
| flip_to_seen | us | 298 | 0 | -573 | -460 | -582 | 3777 |
| flip_interval | us | 298 | 0 | 16666 | 16675 | 16645 | 16684 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 8.3 | -21.7 | 17.3 |
| predicted_periods | periods | 298 | 0 | 1 | 1 | 1 | 1 |
| flip_seq_diff | periods | 298 | 0 | 1 | 1 | 1 | 1 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=2483 blend=n/a commit_rest=210 return_to_flip=13962 flip_to_seen=-517 flip_interval=16656 interval_minus_seq_periods=-10.7 predicted_periods=1 flip_seq_diff=1 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

- n/a blend: 298 frames: a run without composition

## Over the 2 logs without composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 2 | 0 | 2501.5 | 2471 | 2532 |
| blend | us | 0 | 2 | n/a | n/a | n/a |
| commit_rest | us | 2 | 0 | 110 | 106 | 114 |
| return_to_flip | us | 2 | 0 | 14048.8 | 14010.5 | 14087 |
| flip_to_seen | us | 2 | 0 | -575 | -577 | -573 |
| flip_interval | us | 2 | 0 | 16666.5 | 16666 | 16667 |
| interval_minus_seq_periods | us | 2 | 0 | -0.2 | -0.7 | 0.3 |
| predicted_periods | periods | 2 | 0 | 1 | 1 | 1 |
| flip_seq_diff | periods | 2 | 0 | 1 | 1 | 1 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 598 frames; rounding allows 0 or 1 us.
