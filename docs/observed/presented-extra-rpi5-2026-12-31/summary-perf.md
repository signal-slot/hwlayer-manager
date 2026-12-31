NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 2. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | perf-run1.log | 300 | 300 | 300 | 299 |
| 2 | perf-run2.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 98252 | 107434 | 9182 | 108066 | n/a |
| 2 | 98239 | 101677 | 3438 | 102310 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 99727 | 100106 | 99681 | 102367 |
| 1 | commit_us | 299 | 0 | 99755 | 100166 | 99705 | 102404 |
| 1 | commit_minus_blend_us | 299 | 0 | 28 | 60 | 22 | 81 |
| 1 | commit_to_flip_us | 299 | 0 | 116371 | 116449 | 115663 | 116455 |
| 1 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 2 | blend_us | 299 | 0 | 99733 | 100104 | 99676 | 102413 |
| 2 | commit_us | 299 | 0 | 99762 | 100164 | 99700 | 102454 |
| 2 | commit_minus_blend_us | 299 | 0 | 30 | 63 | 24 | 77 |
| 2 | commit_to_flip_us | 299 | 0 | 116361 | 116443 | 115624 | 116461 |
| 2 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 2 | 0 | 99730 | 99727 | 99733 | 0.0 |
| commit_us | 2 | 0 | 99758.5 | 99755 | 99762 | 0.0 |
| commit_minus_blend_us | 2 | 0 | 29 | 28 | 30 | 6.9 |
| commit_to_flip_us | 2 | 0 | 116366 | 116361 | 116371 | 0.0 |
| flip_seq_diff | 2 | 0 | 7 | 7 | 7 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 7 | 598 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 7 | 598 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 3576 |
