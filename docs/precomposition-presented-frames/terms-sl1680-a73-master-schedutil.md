# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-sl1680-2026-12-31/master-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4509.5 | 4656 | 4435 | 4850 |
| blend | us | 298 | 0 | 117277 | 117769 | 117175 | 118328 |
| commit_rest | us | 298 | 0 | 177 | 240 | 96 | 282 |
| return_to_flip | us | 298 | 0 | 11360 | 11530 | 10201 | 11632 |
| flip_to_seen | us | 298 | 0 | 32 | 42 | 21 | 74 |
| flip_interval | us | 298 | 0 | 133331 | 133381 | 133236 | 133431 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 47.7 | -97.3 | 97.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4612 blend=117276 commit_rest=229 return_to_flip=11176 flip_to_seen=34 flip_interval=133294 interval_minus_seq_periods=-39.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/master-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4511.5 | 4665 | 4431 | 5040 |
| blend | us | 298 | 0 | 117281 | 117811 | 117174 | 118244 |
| commit_rest | us | 298 | 0 | 178 | 239 | 92 | 284 |
| return_to_flip | us | 298 | 0 | 11345.5 | 11517 | 10382 | 11942 |
| flip_to_seen | us | 298 | 0 | 33 | 47 | 22 | 75 |
| flip_interval | us | 298 | 0 | 133331 | 133385 | 132975 | 133687 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 51.7 | -358.3 | 353.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4579 blend=117775 commit_rest=238 return_to_flip=10760 flip_to_seen=35 flip_interval=133353 interval_minus_seq_periods=19.7 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/master-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4500 | 4640 | 4425 | 4946 |
| blend | us | 298 | 0 | 117276 | 117776 | 117180 | 118866 |
| commit_rest | us | 298 | 0 | 180.5 | 238 | 102 | 287 |
| return_to_flip | us | 298 | 0 | 11340.5 | 11548 | 9800 | 11598 |
| flip_to_seen | us | 298 | 0 | 33 | 46 | 23 | 74 |
| flip_interval | us | 298 | 0 | 133331 | 133380 | 133241 | 133421 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 46.7 | -92.3 | 87.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4606 blend=117872 commit_rest=225 return_to_flip=10628 flip_to_seen=28 flip_interval=133332 interval_minus_seq_periods=-1.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/master-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4507 | 4666 | 4425 | 4963 |
| blend | us | 298 | 0 | 117284.5 | 117785 | 117186 | 118563 |
| commit_rest | us | 298 | 0 | 187 | 245 | 110 | 275 |
| return_to_flip | us | 298 | 0 | 11333.5 | 11518 | 9997 | 11579 |
| flip_to_seen | us | 298 | 0 | 34 | 51 | 27 | 76 |
| flip_interval | us | 298 | 0 | 133331 | 133351 | 133139 | 133510 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 17.7 | -194.3 | 176.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4621 blend=117701 commit_rest=234 return_to_flip=8901 flip_to_seen=35 flip_interval=131458 interval_minus_seq_periods=-1875.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-sl1680-2026-12-31/master-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4515 | 4644 | 4419 | 4865 |
| blend | us | 298 | 0 | 117277.5 | 117768 | 117179 | 118475 |
| commit_rest | us | 298 | 0 | 180 | 239 | 98 | 267 |
| return_to_flip | us | 298 | 0 | 11334.5 | 11524 | 10128 | 11653 |
| flip_to_seen | us | 298 | 0 | 33 | 43 | 21 | 74 |
| flip_interval | us | 298 | 0 | 133331 | 133371 | 133166 | 133494 |
| interval_minus_seq_periods | us | 298 | 0 | -2.3 | 37.7 | -167.3 | 160.7 |
| predicted_periods | periods | 298 | 0 | 8 | 8 | 8 | 8 |
| flip_seq_diff | periods | 298 | 0 | 8 | 8 | 8 | 8 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4573 blend=117257 commit_rest=225 return_to_flip=11239 flip_to_seen=34 flip_interval=133295 interval_minus_seq_periods=-38.3 predicted_periods=8 flip_seq_diff=8 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 4509.5 | 4500 | 4515 |
| blend | us | 5 | 0 | 117277.5 | 117276 | 117284.5 |
| commit_rest | us | 5 | 0 | 180 | 177 | 187 |
| return_to_flip | us | 5 | 0 | 11340.5 | 11333.5 | 11360 |
| flip_to_seen | us | 5 | 0 | 33 | 32 | 34 |
| flip_interval | us | 5 | 0 | 133331 | 133331 | 133331 |
| interval_minus_seq_periods | us | 5 | 0 | -2.3 | -2.3 | -2.3 |
| predicted_periods | periods | 5 | 0 | 8 | 8 | 8 |
| flip_seq_diff | periods | 5 | 0 | 8 | 8 | 8 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
