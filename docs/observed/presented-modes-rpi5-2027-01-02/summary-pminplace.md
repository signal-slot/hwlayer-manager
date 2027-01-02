NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Blend mode: in-place. Composed frames of all runs by path (submission 1 included): in-place 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | pminplace-run1.log | 300 | 300 | 300 | 299 |
| 2 | pminplace-run2.log | 300 | 300 | 300 | 299 |
| 3 | pminplace-run3.log | 300 | 300 | 300 | 299 |
| 4 | pminplace-run4.log | 300 | 300 | 300 | 299 |
| 5 | pminplace-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 99388 | 112502 | 13114 | 113132 | n/a |
| 2 | 99307 | 113717 | 14410 | 114348 | n/a |
| 3 | 99332 | 114924 | 15592 | 115555 | n/a |
| 4 | 99364 | 115230 | 15866 | 115858 | n/a |
| 5 | 99299 | 110707 | 11408 | 111339 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 100774 | 100828 | 100740 | 100943 |
| 1 | commit_us | 299 | 0 | 100801 | 100858 | 100767 | 100992 |
| 1 | commit_minus_blend_us | 299 | 0 | 27 | 33 | 24 | 54 |
| 1 | commit_to_flip_us | 299 | 0 | 116379 | 116455 | 116275 | 116468 |
| 1 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 2 | blend_us | 299 | 0 | 100774 | 100817 | 100738 | 100959 |
| 2 | commit_us | 299 | 0 | 100802 | 100847 | 100762 | 101012 |
| 2 | commit_minus_blend_us | 299 | 0 | 27 | 32 | 24 | 53 |
| 2 | commit_to_flip_us | 299 | 0 | 116378 | 116453 | 116226 | 116471 |
| 2 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 3 | blend_us | 299 | 0 | 100773 | 100826 | 100741 | 103318 |
| 3 | commit_us | 299 | 0 | 100800 | 100857 | 100765 | 103369 |
| 3 | commit_minus_blend_us | 299 | 0 | 27 | 34 | 23 | 83 |
| 3 | commit_to_flip_us | 299 | 0 | 116380 | 116456 | 116283 | 116461 |
| 3 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 4 | blend_us | 299 | 0 | 100776 | 100846 | 100743 | 103328 |
| 4 | commit_us | 299 | 0 | 100803 | 100884 | 100768 | 103380 |
| 4 | commit_minus_blend_us | 299 | 0 | 27 | 37 | 23 | 70 |
| 4 | commit_to_flip_us | 299 | 0 | 116379 | 116452 | 116255 | 116457 |
| 4 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 5 | blend_us | 299 | 0 | 100777 | 100843 | 100734 | 103354 |
| 5 | commit_us | 299 | 0 | 100804 | 100876 | 100759 | 103408 |
| 5 | commit_minus_blend_us | 299 | 0 | 27 | 34 | 23 | 59 |
| 5 | commit_to_flip_us | 299 | 0 | 116379 | 116452 | 116274 | 116467 |
| 5 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 100774 | 100773 | 100777 | 0.0 |
| commit_us | 5 | 0 | 100802 | 100800 | 100804 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 27 | 27 | 27 | 0.0 |
| commit_to_flip_us | 5 | 0 | 116379 | 116378 | 116380 | 0.0 |
| flip_seq_diff | 5 | 0 | 7 | 7 | 7 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 7 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 7 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 8940 |
