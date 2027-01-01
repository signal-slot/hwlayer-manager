# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-sl1680-2026-12-31/lease-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4507 | 4624 | 4415 | 4846 |
| blend | us | 298 | 0 | 117282 | 117781 | 117182 | 118135 |
| commit_rest | us | 298 | 0 | 183 | 238 | 91 | 262 |
| return_to_flip | us | 298 | 0 | 11348 | 11514 | 9723 | 12038 |
| flip_to_seen | us | 298 | 0 | 33 | 41 | 22 | 94 |
| flip_interval | us | 298 | 0 | 133331 | 133370 | 132604 | 134057 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 36.7 | -729.3 | 723.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4565 blend=117487 commit_rest=255 return_to_flip=11034 flip_to_seen=54 flip_interval=133342 interval_minus_seq_periods=8.7 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/lease-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4496 | 4616 | 4397 | 4846 |
| blend | us | 298 | 0 | 117276 | 117784 | 117181 | 118170 |
| commit_rest | us | 298 | 0 | 181 | 240 | 95 | 261 |
| return_to_flip | us | 298 | 0 | 11363 | 11522 | 10463 | 11569 |
| flip_to_seen | us | 298 | 0 | 33 | 40 | 22 | 76 |
| flip_interval | us | 298 | 0 | 133331 | 133370 | 133069 | 133596 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 36.7 | -264.3 | 262.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4590 blend=117642 commit_rest=202 return_to_flip=10900 flip_to_seen=37 flip_interval=133335 interval_minus_seq_periods=1.7 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/lease-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4491 | 4604 | 4409 | 4857 |
| blend | us | 298 | 0 | 117270 | 117769 | 117177 | 117926 |
| commit_rest | us | 298 | 0 | 180 | 238 | 93 | 300 |
| return_to_flip | us | 298 | 0 | 11389 | 11536 | 10525 | 11582 |
| flip_to_seen | us | 298 | 0 | 32 | 42 | 23 | 84 |
| flip_interval | us | 298 | 0 | 133331 | 133369 | 133222 | 133440 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 35.7 | -111.3 | 106.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4565 blend=117633 commit_rest=177 return_to_flip=10909 flip_to_seen=26 flip_interval=133285 interval_minus_seq_periods=-48.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/lease-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4498 | 4618 | 4404 | 4827 |
| blend | us | 298 | 0 | 117264.5 | 117774 | 117158 | 117956 |
| commit_rest | us | 298 | 0 | 183.5 | 246 | 101 | 266 |
| return_to_flip | us | 298 | 0 | 11376 | 11550 | 10632 | 11881 |
| flip_to_seen | us | 298 | 0 | 33 | 45 | 27 | 82 |
| flip_interval | us | 298 | 0 | 133331 | 133369 | 132823 | 133839 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 35.7 | -510.3 | 505.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4587 blend=117633 commit_rest=196 return_to_flip=10907 flip_to_seen=34 flip_interval=133324 interval_minus_seq_periods=-9.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/lease-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4507 | 4612 | 4398 | 4925 |
| blend | us | 298 | 0 | 117274 | 117763 | 117180 | 118114 |
| commit_rest | us | 298 | 0 | 183 | 240 | 94 | 268 |
| return_to_flip | us | 298 | 0 | 11352 | 11528 | 10568 | 11583 |
| flip_to_seen | us | 298 | 0 | 33 | 45 | 22 | 68 |
| flip_interval | us | 298 | 0 | 133331 | 133368 | 133176 | 133486 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 34.7 | -157.3 | 152.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4552 blend=117749 commit_rest=197 return_to_flip=10835 flip_to_seen=35 flip_interval=133334 interval_minus_seq_periods=0.7 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 4498 | 4491 | 4507 |
| blend | us | 5 | 0 | 117274 | 117264.5 | 117282 |
| commit_rest | us | 5 | 0 | 183 | 180 | 183.5 |
| return_to_flip | us | 5 | 0 | 11363 | 11348 | 11389 |
| flip_to_seen | us | 5 | 0 | 33 | 32 | 33 |
| flip_interval | us | 5 | 0 | 133331 | 133331 | 133331 |
| interval_minus_seq_periods | us | 5 | 0 | -2.3 | -2.3 | -2.3 |
| predicted_periods | periods | 5 | 0 | 8 | 8 | 8 |
| flip_seq_diff | periods | 5 | 0 | 8 | 8 | 8 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
