# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-rpi5-2026-12-31/perf-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 293.5 | 404 | 199 | 1149 |
| blend | us | 298 | 0 | 99741 | 100123 | 99700 | 103641 |
| commit_rest | us | 298 | 0 | 28 | 64 | 23 | 90 |
| return_to_flip | us | 298 | 0 | 16584 | 16690 | 11816 | 16720 |
| flip_to_seen | us | 298 | 0 | -657 | -647 | -660 | 30 |
| flip_interval | us | 298 | 0 | 116666 | 116669 | 116005 | 117328 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 2.3 | -661.7 | 661.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 254, observed more 44, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=320 blend=99751 commit_rest=33 return_to_flip=16560 flip_to_seen=-657 flip_interval=116665 interval_minus_seq_periods=-1.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/perf-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 295.5 | 377 | 202 | 1488 |
| blend | us | 298 | 0 | 99747 | 100225 | 99704 | 103550 |
| commit_rest | us | 298 | 0 | 29 | 73 | 23 | 91 |
| return_to_flip | us | 298 | 0 | 16568 | 16682 | 11535 | 16705 |
| flip_to_seen | us | 298 | 0 | -657 | -650 | -660 | 34 |
| flip_interval | us | 298 | 0 | 116666 | 116669 | 116007 | 117326 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 2.3 | -659.7 | 659.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 272, observed more 26, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=307 blend=99780 commit_rest=33 return_to_flip=16545 flip_to_seen=-658 flip_interval=116666 interval_minus_seq_periods=-0.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/perf-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 301 | 955 | 210 | 1436 |
| blend | us | 298 | 0 | 99747 | 100636 | 99703 | 104944 |
| commit_rest | us | 298 | 0 | 29 | 78 | 23 | 113 |
| return_to_flip | us | 298 | 0 | 16569 | 16685 | 11286 | 16713 |
| flip_to_seen | us | 298 | 0 | -657 | 13 | -660 | 32 |
| flip_interval | us | 298 | 0 | 116666 | 117325 | 116005 | 117329 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 658.3 | -661.7 | 662.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 270, observed more 28, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=364 blend=99858 commit_rest=56 return_to_flip=16386 flip_to_seen=-649 flip_interval=116665 interval_minus_seq_periods=-1.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/perf-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 298 | 391 | 199 | 1599 |
| blend | us | 298 | 0 | 99746.5 | 100227 | 99700 | 102899 |
| commit_rest | us | 298 | 0 | 28 | 78 | 23 | 96 |
| return_to_flip | us | 298 | 0 | 16575 | 16683 | 13259 | 16718 |
| flip_to_seen | us | 298 | 0 | -657 | -647 | -660 | 112 |
| flip_interval | us | 298 | 0 | 116666 | 116669 | 116006 | 117328 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 2.3 | -660.7 | 661.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 266, observed more 32, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=314 blend=99763 commit_rest=33 return_to_flip=16554 flip_to_seen=-656 flip_interval=116665 interval_minus_seq_periods=-1.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-rpi5-2026-12-31/perf-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 296 | 383 | 200 | 1546 |
| blend | us | 298 | 0 | 99745.5 | 100223 | 99700 | 105095 |
| commit_rest | us | 298 | 0 | 28 | 72 | 23 | 86 |
| return_to_flip | us | 298 | 0 | 16575.5 | 16691 | 11141 | 16722 |
| flip_to_seen | us | 298 | 0 | -657 | -650 | -659 | 52 |
| flip_interval | us | 298 | 0 | 116666 | 116669 | 116002 | 117328 |
| interval_minus_seq_periods | us | 298 | 0 | -0.7 | 2.3 | -664.7 | 661.3 |
| predicted_periods | periods | 298 | 0 | 7 | 7 | 6 | 7 |
| flip_seq_diff | periods | 298 | 0 | 7 | 7 | 7 | 7 |

Periods, observed `flip_seq_diff` against predicted: equal 261, observed more 37, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=319 blend=99763 commit_rest=33 return_to_flip=16547 flip_to_seen=-657 flip_interval=116663 interval_minus_seq_periods=-3.7 predicted_periods=7 flip_seq_diff=7 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 296 | 293.5 | 301 |
| blend | us | 5 | 0 | 99746.5 | 99741 | 99747 |
| commit_rest | us | 5 | 0 | 28 | 28 | 29 |
| return_to_flip | us | 5 | 0 | 16575 | 16568 | 16584 |
| flip_to_seen | us | 5 | 0 | -657 | -657 | -657 |
| flip_interval | us | 5 | 0 | 116666 | 116666 | 116666 |
| interval_minus_seq_periods | us | 5 | 0 | -0.7 | -0.7 | -0.7 |
| predicted_periods | periods | 5 | 0 | 7 | 7 | 7 |
| flip_seq_diff | periods | 5 | 0 | 7 | 7 | 7 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
