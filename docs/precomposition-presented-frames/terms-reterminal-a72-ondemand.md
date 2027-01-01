# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-reterminal-2026-12-31/asfound-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5507.5 | 5659 | 5362 | 6531 |
| blend | us | 298 | 0 | 114158.5 | 116215 | 113960 | 124668 |
| commit_rest | us | 298 | 0 | 202 | 315 | 106 | 388 |
| return_to_flip | us | 298 | 0 | 13417 | 13755 | 2758 | 13833 |
| flip_to_seen | us | 298 | 0 | -622 | -607 | -631 | -573 |
| flip_interval | us | 298 | 0 | 133332 | 133335 | 133325 | 133340 |
| interval_minus_seq_periods | us | 298 | 0 | -1.3 | 1.7 | -8.3 | 6.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=7458 blend=114116 commit_rest=218 return_to_flip=11538 flip_to_seen=-621 flip_interval=133331 interval_minus_seq_periods=-2.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-reterminal-2026-12-31/asfound-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5500.5 | 5666 | 5383 | 7225 |
| blend | us | 298 | 0 | 115826 | 116607 | 115678 | 133701 |
| commit_rest | us | 298 | 0 | 199.5 | 327 | 91 | 394 |
| return_to_flip | us | 298 | 0 | 11800 | 12034 | 3358 | 12137 |
| flip_to_seen | us | 298 | 0 | -622 | -607 | -631 | -567 |
| flip_interval | us | 298 | 0 | 133332 | 133334 | 133324 | 149998 |
| interval_minus_seq_periods | us | 298 | 0 | -1.3 | 0.7 | -9.3 | 6.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 9 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 9 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=7518 blend=115795 commit_rest=146 return_to_flip=9870 flip_to_seen=-623 flip_interval=133330 interval_minus_seq_periods=-3.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-reterminal-2026-12-31/asfound-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5516.5 | 5633 | 5365 | 9387 |
| blend | us | 298 | 0 | 115812 | 116545 | 115675 | 119207 |
| commit_rest | us | 298 | 0 | 195 | 311 | 103 | 360 |
| return_to_flip | us | 298 | 0 | 11779 | 12012 | 4446 | 12118 |
| flip_to_seen | us | 298 | 0 | -622 | -611 | -630 | -575 |
| flip_interval | us | 298 | 0 | 133332 | 133334 | 133325 | 133338 |
| interval_minus_seq_periods | us | 298 | 0 | -1.3 | 0.7 | -8.3 | 4.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=7510 blend=115775 commit_rest=194 return_to_flip=9850 flip_to_seen=-622 flip_interval=133330 interval_minus_seq_periods=-3.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-reterminal-2026-12-31/asfound-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5495 | 5647 | 5387 | 6175 |
| blend | us | 298 | 0 | 115817 | 116501 | 115683 | 118025 |
| commit_rest | us | 298 | 0 | 196 | 327 | 96 | 396 |
| return_to_flip | us | 298 | 0 | 11798.5 | 12032 | 9461 | 12122 |
| flip_to_seen | us | 298 | 0 | -622 | -607 | -635 | -583 |
| flip_interval | us | 298 | 0 | 133332 | 133334 | 133325 | 133338 |
| interval_minus_seq_periods | us | 298 | 0 | -1.3 | 0.7 | -8.3 | 4.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=7500 blend=115776 commit_rest=175 return_to_flip=9878 flip_to_seen=-621 flip_interval=133330 interval_minus_seq_periods=-3.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-reterminal-2026-12-31/asfound-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5512.5 | 5657 | 5394 | 6572 |
| blend | us | 298 | 0 | 115838 | 116600 | 115692 | 120575 |
| commit_rest | us | 298 | 0 | 208 | 329 | 84 | 392 |
| return_to_flip | us | 298 | 0 | 11770 | 11989 | 6978 | 12085 |
| flip_to_seen | us | 298 | 0 | -621 | -608 | -630 | -574 |
| flip_interval | us | 298 | 0 | 133332 | 133335 | 133326 | 133338 |
| interval_minus_seq_periods | us | 298 | 0 | -1.3 | 1.7 | -7.3 | 4.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=7512 blend=116170 commit_rest=228 return_to_flip=9421 flip_to_seen=-618 flip_interval=133332 interval_minus_seq_periods=-1.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 5507.5 | 5495 | 5516.5 |
| blend | us | 5 | 0 | 115817 | 114158.5 | 115838 |
| commit_rest | us | 5 | 0 | 199.5 | 195 | 208 |
| return_to_flip | us | 5 | 0 | 11798.5 | 11770 | 13417 |
| flip_to_seen | us | 5 | 0 | -622 | -622 | -621 |
| flip_interval | us | 5 | 0 | 133332 | 133332 | 133332 |
| interval_minus_seq_periods | us | 5 | 0 | -1.3 | -1.3 | -1.3 |
| predicted_periods | periods | 5 | 0 | 8 | 8 | 8 |
| flip_seq_diff | periods | 5 | 0 | 8 | 8 | 8 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
