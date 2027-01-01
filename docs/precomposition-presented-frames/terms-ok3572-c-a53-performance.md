# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-ok3572-c-2026-12-31/a53-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 3726 | 3891 | 3566 | 4248 |
| blend | us | 298 | 0 | 147828 | 148454 | 147600 | 151051 |
| commit_rest | us | 298 | 0 | 255.5 | 332 | 204 | 371 |
| return_to_flip | us | 298 | 0 | 14838 | 15126 | 11497 | 15225 |
| flip_to_seen | us | 298 | 0 | 35 | 50 | 30 | 89 |
| flip_interval | us | 298 | 0 | 166668 | 166671 | 166658 | 166678 |
| interval_minus_seq_periods | us | 298 | 0 | 1.3 | 4.3 | -8.7 | 11.3 |
| predicted_periods | periods | 298 | 0 | 10 | 10 | 10 | 10 |
| flip_seq_diff | periods | 298 | 0 | 10 | 10 | 10 | 10 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3810 blend=147994 commit_rest=286 return_to_flip=14570 flip_to_seen=36 flip_interval=166661 interval_minus_seq_periods=-5.7 predicted_periods=10 flip_seq_diff=10 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a53-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 3729 | 4014 | 3609 | 4795 |
| blend | us | 298 | 0 | 147789 | 148399 | 147407 | 151078 |
| commit_rest | us | 298 | 0 | 256 | 337 | 200 | 348 |
| return_to_flip | us | 298 | 0 | 14782 | 15229 | 11471 | 15331 |
| flip_to_seen | us | 298 | 0 | 35 | 42 | 31 | 680 |
| flip_interval | us | 298 | 0 | 166668 | 166671 | 166659 | 166677 |
| interval_minus_seq_periods | us | 298 | 0 | 1.3 | 4.3 | -7.7 | 10.3 |
| predicted_periods | periods | 298 | 0 | 10 | 10 | 10 | 10 |
| flip_seq_diff | periods | 298 | 0 | 10 | 10 | 10 | 10 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3846 blend=148044 commit_rest=326 return_to_flip=14450 flip_to_seen=36 flip_interval=166667 interval_minus_seq_periods=0.3 predicted_periods=10 flip_seq_diff=10 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a53-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 3736 | 3859 | 3610 | 4215 |
| blend | us | 298 | 0 | 147900 | 148601 | 147577 | 151305 |
| commit_rest | us | 298 | 0 | 256.5 | 333 | 211 | 359 |
| return_to_flip | us | 298 | 0 | 14752.5 | 15048 | 11388 | 15168 |
| flip_to_seen | us | 298 | 0 | 35 | 47 | 31 | 84 |
| flip_interval | us | 298 | 0 | 166668 | 166671 | 166660 | 166676 |
| interval_minus_seq_periods | us | 298 | 0 | 1.3 | 4.3 | -6.7 | 9.3 |
| predicted_periods | periods | 298 | 0 | 10 | 10 | 10 | 10 |
| flip_seq_diff | periods | 298 | 0 | 10 | 10 | 10 | 10 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3849 blend=147721 commit_rest=321 return_to_flip=14775 flip_to_seen=35 flip_interval=166667 interval_minus_seq_periods=0.3 predicted_periods=10 flip_seq_diff=10 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a53-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 3745 | 3959 | 3610 | 4423 |
| blend | us | 298 | 0 | 147606.5 | 148256 | 147217 | 150828 |
| commit_rest | us | 298 | 0 | 259.5 | 341 | 206 | 391 |
| return_to_flip | us | 298 | 0 | 15045.5 | 15255 | 11838 | 15367 |
| flip_to_seen | us | 298 | 0 | 35 | 50 | 31 | 113 |
| flip_interval | us | 298 | 0 | 166668 | 166670 | 166659 | 166676 |
| interval_minus_seq_periods | us | 298 | 0 | 1.3 | 3.3 | -7.7 | 9.3 |
| predicted_periods | periods | 298 | 0 | 10 | 10 | 10 | 10 |
| flip_seq_diff | periods | 298 | 0 | 10 | 10 | 10 | 10 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3868 blend=147652 commit_rest=353 return_to_flip=14791 flip_to_seen=37 flip_interval=166665 interval_minus_seq_periods=-1.7 predicted_periods=10 flip_seq_diff=10 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a53-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 3739 | 3859 | 3617 | 4277 |
| blend | us | 298 | 0 | 147801.5 | 148499 | 147403 | 151512 |
| commit_rest | us | 298 | 0 | 260 | 334 | 208 | 382 |
| return_to_flip | us | 298 | 0 | 14830 | 15268 | 11092 | 15374 |
| flip_to_seen | us | 298 | 0 | 35 | 52 | 31 | 157 |
| flip_interval | us | 298 | 0 | 166668 | 166672 | 166659 | 166677 |
| interval_minus_seq_periods | us | 298 | 0 | 1.3 | 5.3 | -7.7 | 10.3 |
| predicted_periods | periods | 298 | 0 | 10 | 10 | 10 | 10 |
| flip_seq_diff | periods | 298 | 0 | 10 | 10 | 10 | 10 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=3815 blend=147622 commit_rest=320 return_to_flip=14908 flip_to_seen=34 flip_interval=166666 interval_minus_seq_periods=-0.7 predicted_periods=10 flip_seq_diff=10 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 3736 | 3726 | 3745 |
| blend | us | 5 | 0 | 147801.5 | 147606.5 | 147900 |
| commit_rest | us | 5 | 0 | 256.5 | 255.5 | 260 |
| return_to_flip | us | 5 | 0 | 14830 | 14752.5 | 15045.5 |
| flip_to_seen | us | 5 | 0 | 35 | 35 | 35 |
| flip_interval | us | 5 | 0 | 166668 | 166668 | 166668 |
| interval_minus_seq_periods | us | 5 | 0 | 1.3 | 1.3 | 1.3 |
| predicted_periods | periods | 5 | 0 | 10 | 10 | 10 |
| flip_seq_diff | periods | 5 | 0 | 10 | 10 | 10 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
