# Presented frames split into latch-budget terms

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in us, rounded down; values are sums of budget terms or bounds, see presented-frame-terms-README.md.

## presented-compose-ok3572-c-2026-12-31/a73-run1.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4558 | 4694 | 4457 | 4782 |
| blend | us | 298 | 0 | 141705 | 142237 | 141440 | 143242 |
| commit_rest | us | 298 | 0 | 198 | 272 | 170 | 278 |
| return_to_flip | us | 298 | 0 | 3506.5 | 3778 | 2033 | 3902 |
| flip_to_seen | us | 298 | 0 | 37 | 40 | 32 | 79 |
| flip_interval | us | 298 | 0 | 150001 | 150005 | 149993 | 150008 |
| interval_minus_seq_periods | us | 298 | 0 | 1 | 5 | -7 | 8 |
| predicted_periods | periods | 298 | 0 | 9 | 9 | 9 | 9 |
| flip_seq_diff | periods | 298 | 0 | 9 | 9 | 9 | 9 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4636 blend=141509 commit_rest=243 return_to_flip=3615 flip_to_seen=37 flip_interval=150004 interval_minus_seq_periods=4 predicted_periods=9 flip_seq_diff=9 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a73-run2.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4572 | 4724 | 4464 | 4797 |
| blend | us | 298 | 0 | 141683 | 142469 | 141459 | 145173 |
| commit_rest | us | 298 | 0 | 201 | 270 | 174 | 283 |
| return_to_flip | us | 298 | 0 | 3503 | 3730 | 292 | 16620 |
| flip_to_seen | us | 298 | 0 | 37 | 54 | 32 | 109 |
| flip_interval | us | 298 | 0 | 150001 | 150006 | 149995 | 166660 |
| interval_minus_seq_periods | us | 298 | 0 | 1 | 6 | -6.7 | 9 |
| predicted_periods | periods | 298 | 0 | 9 | 9 | 9 | 10 |
| flip_seq_diff | periods | 298 | 0 | 9 | 9 | 9 | 10 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4648 blend=142300 commit_rest=248 return_to_flip=2810 flip_to_seen=38 flip_interval=150007 interval_minus_seq_periods=7 predicted_periods=9 flip_seq_diff=9 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a73-run3.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4560 | 4712 | 4455 | 4783 |
| blend | us | 298 | 0 | 141560 | 142232 | 141310 | 144624 |
| commit_rest | us | 298 | 0 | 199 | 270 | 176 | 297 |
| return_to_flip | us | 298 | 0 | 3637.5 | 3871 | 648 | 3981 |
| flip_to_seen | us | 298 | 0 | 37 | 41 | 31 | 78 |
| flip_interval | us | 298 | 0 | 150001 | 150006 | 149994 | 150008 |
| interval_minus_seq_periods | us | 298 | 0 | 1 | 6 | -6 | 8 |
| predicted_periods | periods | 298 | 0 | 9 | 9 | 9 | 9 |
| flip_seq_diff | periods | 298 | 0 | 9 | 9 | 9 | 9 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4640 blend=141516 commit_rest=270 return_to_flip=3583 flip_to_seen=38 flip_interval=150010 interval_minus_seq_periods=10 predicted_periods=9 flip_seq_diff=9 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a73-run4.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4576 | 4731 | 4461 | 4883 |
| blend | us | 298 | 0 | 141699.5 | 142274 | 141461 | 144514 |
| commit_rest | us | 298 | 0 | 199 | 265 | 169 | 286 |
| return_to_flip | us | 298 | 0 | 3504 | 3726 | 705 | 3774 |
| flip_to_seen | us | 298 | 0 | 37 | 48 | 32 | 83 |
| flip_interval | us | 298 | 0 | 150001 | 150005 | 149993 | 150007 |
| interval_minus_seq_periods | us | 298 | 0 | 1 | 5 | -7 | 7 |
| predicted_periods | periods | 298 | 0 | 9 | 9 | 9 | 9 |
| flip_seq_diff | periods | 298 | 0 | 9 | 9 | 9 | 9 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4714 blend=141678 commit_rest=239 return_to_flip=3375 flip_to_seen=39 flip_interval=150007 interval_minus_seq_periods=7 predicted_periods=9 flip_seq_diff=9 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## presented-compose-ok3572-c-2026-12-31/a73-run5.log

Composed: yes. `frame_times` records: 300. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 298.

| value | unit | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| flip_to_commit | us | 298 | 0 | 4563 | 4715 | 4457 | 4826 |
| blend | us | 298 | 0 | 141704 | 142349 | 141492 | 144935 |
| commit_rest | us | 298 | 0 | 196 | 266 | 178 | 278 |
| return_to_flip | us | 298 | 0 | 3507.5 | 3728 | 309 | 3805 |
| flip_to_seen | us | 298 | 0 | 37 | 39 | 31 | 77 |
| flip_interval | us | 298 | 0 | 150001 | 150005 | 149994 | 150007 |
| interval_minus_seq_periods | us | 298 | 0 | 1 | 5 | -6 | 7 |
| predicted_periods | periods | 298 | 0 | 9 | 9 | 9 | 9 |
| flip_seq_diff | periods | 298 | 0 | 9 | 9 | 9 | 9 |

Periods, observed `flip_seq_diff` against predicted: equal 298, observed more 0, observed fewer 0, n/a 0.

Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=4680 blend=141610 commit_rest=234 return_to_flip=3482 flip_to_seen=39 flip_interval=150007 interval_minus_seq_periods=7 predicted_periods=9 flip_seq_diff=9 residual=1

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 299 frames; rounding allows 0 or 1 us.

## Over the 5 logs with composition

Median of the per-log medians, with the smallest and largest of those medians.

| value | unit | logs | logs n/a | median of medians | min | max |
|---|---|---|---|---|---|---|
| flip_to_commit | us | 5 | 0 | 4563 | 4558 | 4576 |
| blend | us | 5 | 0 | 141699.5 | 141560 | 141705 |
| commit_rest | us | 5 | 0 | 199 | 196 | 201 |
| return_to_flip | us | 5 | 0 | 3506.5 | 3503 | 3637.5 |
| flip_to_seen | us | 5 | 0 | 37 | 37 | 37 |
| flip_interval | us | 5 | 0 | 150001 | 150001 | 150001 |
| interval_minus_seq_periods | us | 5 | 0 | 1 | 1 | 1 |
| predicted_periods | periods | 5 | 0 | 9 | 9 | 9 |
| flip_seq_diff | periods | 5 | 0 | 9 | 9 | 9 |

Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 1495 frames; rounding allows 0 or 1 us.
