NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | a76-run1.log | 300 | 300 | 300 | 299 |
| 2 | a76-run2.log | 300 | 300 | 300 | 299 |
| 3 | a76-run3.log | 300 | 300 | 300 | 299 |
| 4 | a76-run4.log | 300 | 300 | 300 | 299 |
| 5 | a76-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 82892 | 94602 | 11710 | 94549 | n/a |
| 2 | 130369 | 141805 | 11436 | 141682 | n/a |
| 3 | 153468 | 158514 | 5046 | 158380 | n/a |
| 4 | 130697 | 139124 | 8427 | 138990 | n/a |
| 5 | 130605 | 139928 | 9323 | 139792 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 138449 | 169017 | 81971 | 169370 |
| 1 | commit_us | 299 | 0 | 138525 | 169139 | 82021 | 169489 |
| 1 | commit_minus_blend_us | 299 | 0 | 92 | 133 | 38 | 156 |
| 1 | commit_to_flip_us | 299 | 0 | 147399 | 179733 | 98427 | 180741 |
| 1 | flip_seq_diff | 299 | 0 | 9 | 11 | 6 | 11 |
| 2 | blend_us | 299 | 0 | 138408 | 168540 | 81921 | 168855 |
| 2 | commit_us | 299 | 0 | 138522 | 168672 | 81968 | 168976 |
| 2 | commit_minus_blend_us | 299 | 0 | 95 | 138 | 38 | 163 |
| 2 | commit_to_flip_us | 299 | 0 | 147366 | 179720 | 98426 | 180727 |
| 2 | flip_seq_diff | 299 | 0 | 9 | 11 | 6 | 11 |
| 3 | blend_us | 299 | 0 | 137287 | 168571 | 130258 | 169130 |
| 3 | commit_us | 299 | 0 | 137375 | 168675 | 130325 | 169314 |
| 3 | commit_minus_blend_us | 299 | 0 | 94 | 131 | 54 | 184 |
| 3 | commit_to_flip_us | 299 | 0 | 147366 | 179744 | 130561 | 180789 |
| 3 | flip_seq_diff | 299 | 0 | 9 | 11 | 8 | 11 |
| 4 | blend_us | 299 | 0 | 137610 | 168675 | 130276 | 168907 |
| 4 | commit_us | 299 | 0 | 137678 | 168785 | 130346 | 169022 |
| 4 | commit_minus_blend_us | 299 | 0 | 93 | 135 | 56 | 152 |
| 4 | commit_to_flip_us | 299 | 0 | 147376 | 179707 | 130616 | 180772 |
| 4 | flip_seq_diff | 299 | 0 | 9 | 11 | 8 | 11 |
| 5 | blend_us | 299 | 0 | 141211 | 168600 | 130296 | 170197 |
| 5 | commit_us | 299 | 0 | 141318 | 168738 | 130351 | 170315 |
| 5 | commit_minus_blend_us | 299 | 0 | 94 | 137 | 53 | 155 |
| 5 | commit_to_flip_us | 299 | 0 | 147383 | 179733 | 130613 | 180749 |
| 5 | flip_seq_diff | 299 | 0 | 9 | 11 | 8 | 11 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 138408 | 137287 | 141211 | 2.8 |
| commit_us | 5 | 0 | 138522 | 137375 | 141318 | 2.8 |
| commit_minus_blend_us | 5 | 0 | 94 | 92 | 95 | 3.2 |
| commit_to_flip_us | 5 | 0 | 147376 | 147366 | 147399 | 0.0 |
| flip_seq_diff | 5 | 0 | 9 | 9 | 9 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 6 | 44 |
| 7 | 2 |
| 8 | 151 |
| 9 | 665 |
| 10 | 323 |
| 11 | 310 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 6 | 44 |
| 7 | 2 |
| 8 | 151 |
| 9 | 665 |
| 10 | 323 |
| 11 | 310 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 12579 |
