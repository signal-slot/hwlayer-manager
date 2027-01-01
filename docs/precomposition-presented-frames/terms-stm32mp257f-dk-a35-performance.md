# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-stm32mp257f-dk-2026-12-31/perf-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5357 | 5769 | 5144 | 9824 |
| blend | us | 298 | 0 | 167421.5 | 171636 | 166542 | 206868 |
| commit_rest | us | 298 | 0 | 271 | 384 | 185 | 2184 |
| return_to_flip | us | 298 | 0 | 10223.5 | 11027 | 1111 | 16512 |
| flip_to_seen | us | 298 | 0 | -574 | -520 | -594 | -341 |
| flip_interval | us | 298 | 0 | 183333 | 183344 | 183320 | 216671 |
| interval_minus_seq_periods | us | 298 | 0 | -0.3 | 8.7 | -13.3 | 12.7 |
| predicted_periods | periods | 298 | 0 | 11 | 11 | 11 | 13 |
| flip_seq_diff | periods | 298 | 0 | 11 | 11 | 11 | 13 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=5336 blend=168121 commit_rest=264 return_to_flip=9614 flip_to_seen=-576 flip_interval=183336 interval_minus_seq_periods=2.7 predicted_periods=11 flip_seq_diff=11 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-stm32mp257f-dk-2026-12-31/perf-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5347 | 5722 | 5136 | 8176 |
| blend | us | 298 | 0 | 167459 | 171419 | 166549 | 214835 |
| commit_rest | us | 298 | 0 | 270.5 | 387 | 189 | 502 |
| return_to_flip | us | 298 | 0 | 10195 | 11070 | 2996 | 15534 |
| flip_to_seen | us | 298 | 0 | -575 | -516 | -595 | -308 |
| flip_interval | us | 298 | 0 | 183333 | 183344 | 183313 | 233337 |
| interval_minus_seq_periods | us | 298 | 0 | -0.3 | 9.7 | -20.3 | 18.7 |
| predicted_periods | periods | 298 | 0 | 11 | 11 | 11 | 14 |
| flip_seq_diff | periods | 298 | 0 | 11 | 11 | 11 | 14 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=5507 blend=167713 commit_rest=338 return_to_flip=9771 flip_to_seen=-550 flip_interval=183330 interval_minus_seq_periods=-3.3 predicted_periods=11 flip_seq_diff=11 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-stm32mp257f-dk-2026-12-31/perf-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5380.5 | 5742 | 5135 | 12601 |
| blend | us | 298 | 0 | 167442.5 | 171757 | 166523 | 208634 |
| commit_rest | us | 298 | 0 | 269 | 385 | 185 | 515 |
| return_to_flip | us | 298 | 0 | 10250.5 | 11113 | 2529 | 15572 |
| flip_to_seen | us | 298 | 0 | -575 | -527 | -596 | 323 |
| flip_interval | us | 298 | 0 | 183333 | 183343 | 183308 | 233332 |
| interval_minus_seq_periods | us | 298 | 0 | -0.3 | 9.7 | -25.3 | 19.7 |
| predicted_periods | periods | 298 | 0 | 11 | 11 | 11 | 14 |
| flip_seq_diff | periods | 298 | 0 | 11 | 11 | 11 | 14 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=5632 blend=175690 commit_rest=356 return_to_flip=1647 flip_to_seen=-519 flip_interval=183326 interval_minus_seq_periods=-7.3 predicted_periods=11 flip_seq_diff=11 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-stm32mp257f-dk-2026-12-31/perf-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5351.5 | 5635 | 5133 | 9021 |
| blend | us | 298 | 0 | 167456 | 171704 | 166496 | 196686 |
| commit_rest | us | 298 | 0 | 271 | 405 | 201 | 568 |
| return_to_flip | us | 298 | 0 | 10242.5 | 11128 | 1404 | 14288 |
| flip_to_seen | us | 298 | 0 | -575 | -534 | -594 | 650 |
| flip_interval | us | 298 | 0 | 183333 | 183343 | 183321 | 216669 |
| interval_minus_seq_periods | us | 298 | 0 | -0.3 | 8.7 | -12.3 | 13.7 |
| predicted_periods | periods | 298 | 0 | 11 | 11 | 11 | 13 |
| flip_seq_diff | periods | 298 | 0 | 11 | 11 | 11 | 13 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=5445 blend=169021 commit_rest=271 return_to_flip=8594 flip_to_seen=-547 flip_interval=183332 interval_minus_seq_periods=-1.3 predicted_periods=11 flip_seq_diff=11 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-stm32mp257f-dk-2026-12-31/perf-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 5371 | 5766 | 5161 | 11438 |
| blend | us | 298 | 0 | 167376 | 170142 | 166543 | 203122 |
| commit_rest | us | 298 | 0 | 269 | 392 | 184 | 463 |
| return_to_flip | us | 298 | 0 | 10248 | 10992 | 1734 | 15544 |
| flip_to_seen | us | 298 | 0 | -575 | -530 | -594 | 1605 |
| flip_interval | us | 298 | 0 | 183333 | 183343 | 183311 | 216677 |
| interval_minus_seq_periods | us | 298 | 0 | -0.3 | 8.7 | -22.3 | 20.7 |
| predicted_periods | periods | 298 | 0 | 11 | 11 | 11 | 13 |
| flip_seq_diff | periods | 298 | 0 | 11 | 11 | 11 | 13 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=5672 blend=167643 commit_rest=355 return_to_flip=9666 flip_to_seen=-552 flip_interval=183337 interval_minus_seq_periods=3.7 predicted_periods=11 flip_seq_diff=11 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 5357 | 5347 | 5380.5 |
| blend | us | 5 | 0 | 167442.5 | 167376 | 167459 |
| commit_rest | us | 5 | 0 | 270.5 | 269 | 271 |
| return_to_flip | us | 5 | 0 | 10242.5 | 10195 | 10250.5 |
| flip_to_seen | us | 5 | 0 | -575 | -575 | -574 |
| flip_interval | us | 5 | 0 | 183333 | 183333 | 183333 |
| interval_minus_seq_periods | us | 5 | 0 | -0.3 | -0.3 | -0.3 |
| predicted_periods | periods | 5 | 0 | 11 | 11 | 11 |
| flip_seq_diff | periods | 5 | 0 | 11 | 11 | 11 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
