NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | perf-run1.log | 300 | 300 | 300 | 299 |
| 2 | perf-run2.log | 300 | 300 | 300 | 299 |
| 3 | perf-run3.log | 300 | 300 | 300 | 299 |
| 4 | perf-run4.log | 300 | 300 | 300 | 299 |
| 5 | perf-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 124061 | 129213 | 5152 | 129109 | n/a |
| 2 | 124342 | 124761 | 419 | 124660 | n/a |
| 3 | 124214 | 133712 | 9498 | 133604 | n/a |
| 4 | 124388 | 133020 | 8632 | 132914 | n/a |
| 5 | 124200 | 133693 | 9493 | 133587 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 124100 | 124356 | 123918 | 125514 |
| 1 | commit_us | 299 | 0 | 124295 | 124588 | 124082 | 125715 |
| 1 | commit_minus_blend_us | 299 | 0 | 188 | 263 | 129 | 282 |
| 1 | commit_to_flip_us | 299 | 0 | 129017 | 129397 | 128378 | 129487 |
| 1 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 2 | blend_us | 299 | 0 | 124181 | 124605 | 123968 | 125206 |
| 2 | commit_us | 299 | 0 | 124377 | 124809 | 124113 | 125395 |
| 2 | commit_minus_blend_us | 299 | 0 | 189 | 266 | 133 | 300 |
| 2 | commit_to_flip_us | 299 | 0 | 129091 | 129438 | 128478 | 129510 |
| 2 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 3 | blend_us | 299 | 0 | 124129 | 124398 | 123981 | 125243 |
| 3 | commit_us | 299 | 0 | 124329 | 124610 | 124151 | 125433 |
| 3 | commit_minus_blend_us | 299 | 0 | 188 | 263 | 129 | 280 |
| 3 | commit_to_flip_us | 299 | 0 | 129063 | 129295 | 128380 | 129502 |
| 3 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 4 | blend_us | 299 | 0 | 124218 | 124581 | 123986 | 124896 |
| 4 | commit_us | 299 | 0 | 124425 | 124785 | 124108 | 125149 |
| 4 | commit_minus_blend_us | 299 | 0 | 188 | 266 | 122 | 343 |
| 4 | commit_to_flip_us | 299 | 0 | 129061 | 129413 | 128481 | 129458 |
| 4 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 5 | blend_us | 299 | 0 | 124110 | 124280 | 123969 | 124534 |
| 5 | commit_us | 299 | 0 | 124312 | 124478 | 124096 | 124727 |
| 5 | commit_minus_blend_us | 299 | 0 | 186 | 262 | 127 | 291 |
| 5 | commit_to_flip_us | 299 | 0 | 129000 | 129325 | 128428 | 129473 |
| 5 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 124129 | 124100 | 124218 | 0.1 |
| commit_us | 5 | 0 | 124329 | 124295 | 124425 | 0.1 |
| commit_minus_blend_us | 5 | 0 | 188 | 186 | 189 | 1.6 |
| commit_to_flip_us | 5 | 0 | 129061 | 129000 | 129091 | 0.1 |
| flip_seq_diff | 5 | 0 | 9 | 9 | 9 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 9 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 8 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 10430 |
