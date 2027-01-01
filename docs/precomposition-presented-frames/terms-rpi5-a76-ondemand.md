# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-rpi5-2026-12-31/asfound-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 380.5 | 681 | 212 | 1387 |
| blend | us | 298 | 0 | 101260.5 | 101984 | 99705 | 104162 |
| commit_rest | us | 298 | 0 | 30 | 67 | 25 | 80 |
| return_to_flip | us | 298 | 0 | 14890 | 16274 | 12111 | 16686 |
| flip_to_seen | us | 298 | 0 | -656 | -648 | -659 | 30 |
| flip_interval | us | 298 | 0 | 116666 | 116668 | 116006 | 117326 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 1.3 | -660.7 | 659.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 296, observed more 2, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=319 blend=100334 commit_rest=33 return_to_flip=15979 flip_to_seen=-656 flip_interval=116666 interval_minus_seq_periods=-0.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/asfound-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 494 | 696 | 215 | 1379 |
| blend | us | 298 | 0 | 101236.5 | 102089 | 99715 | 102390 |
| commit_rest | us | 298 | 0 | 31 | 67 | 24 | 101 |
| return_to_flip | us | 298 | 0 | 14845.5 | 16160 | 12963 | 16672 |
| flip_to_seen | us | 298 | 0 | -654 | -646 | -660 | 25 |
| flip_interval | us | 298 | 0 | 116666 | 116668 | 116005 | 117327 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 1.3 | -661.7 | 660.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 297, observed more 1, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=313 blend=100582 commit_rest=33 return_to_flip=15737 flip_to_seen=-650 flip_interval=116666 interval_minus_seq_periods=-0.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/asfound-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 371 | 692 | 214 | 1353 |
| blend | us | 298 | 0 | 101279.5 | 102076 | 99706 | 105259 |
| commit_rest | us | 298 | 0 | 31 | 65 | 24 | 85 |
| return_to_flip | us | 298 | 0 | 14907.5 | 16063 | 11134 | 16630 |
| flip_to_seen | us | 298 | 0 | -656 | -649 | -659 | 27 |
| flip_interval | us | 298 | 0 | 116666 | 116668 | 116006 | 117328 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 1.3 | -660.7 | 661.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 297, observed more 1, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=682 blend=101534 commit_rest=36 return_to_flip=14412 flip_to_seen=-657 flip_interval=116665 interval_minus_seq_periods=-1.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/asfound-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 373.5 | 626 | 211 | 1363 |
| blend | us | 298 | 0 | 101281 | 102056 | 99716 | 102622 |
| commit_rest | us | 298 | 0 | 30 | 66 | 24 | 86 |
| return_to_flip | us | 298 | 0 | 14910.5 | 16403 | 13555 | 16707 |
| flip_to_seen | us | 298 | 0 | -656 | -648 | -659 | 25 |
| flip_interval | us | 298 | 0 | 116666 | 116669 | 116006 | 117326 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 2.3 | -660.7 | 659.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 296, observed more 2, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=319 blend=100937 commit_rest=38 return_to_flip=15368 flip_to_seen=-654 flip_interval=116663 interval_minus_seq_periods=-3.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/asfound-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 378 | 674 | 211 | 2294 |
| blend | us | 298 | 0 | 101278.5 | 102008 | 99722 | 104396 |
| commit_rest | us | 298 | 0 | 30 | 65 | 25 | 88 |
| return_to_flip | us | 298 | 0 | 14901 | 16384 | 11754 | 16678 |
| flip_to_seen | us | 298 | 0 | -655 | -648 | -659 | 25 |
| flip_interval | us | 298 | 0 | 116666 | 116669 | 116006 | 117328 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 2.3 | -660.7 | 661.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 297, observed more 1, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=427 blend=101254 commit_rest=35 return_to_flip=14948 flip_to_seen=-652 flip_interval=116665 interval_minus_seq_periods=-1.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 378 | 371 | 494 |
| blend | us | 5 | 0 | 101278.5 | 101236.5 | 101281 |
| commit_rest | us | 5 | 0 | 30 | 30 | 31 |
| return_to_flip | us | 5 | 0 | 14901 | 14845.5 | 14910.5 |
| flip_to_seen | us | 5 | 0 | -656 | -656 | -654 |
| flip_interval | us | 5 | 0 | 116666 | 116666 | 116666 |
| interval_minus_seq_periods | us | 5 | 0 | -0.7 | -0.7 | -0.7 |
| predicted_periods | periods | 5 | 0 | 7 | 7 | 7 |
| flip_seq_diff | periods | 5 | 0 | 7 | 7 | 7 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
