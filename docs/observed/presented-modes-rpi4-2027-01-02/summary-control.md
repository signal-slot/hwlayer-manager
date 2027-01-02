NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Control (no --precompose) runs: 2. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | control-run1.log | 300 | 300 | 300 | 299 |
| 2 | control-run2.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | commit_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|
| 1 | 19519 | 17881 | n/a |
| 2 | 10161 | 8539 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | commit_us | 299 | 0 | 61 | 88 | 49 | 159 |
| 1 | commit_to_flip_us | 299 | 0 | 15379 | 15511 | 13597 | 15754 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | commit_us | 299 | 0 | 63 | 89 | 49 | 156 |
| 2 | commit_to_flip_us | 299 | 0 | 15374 | 15502 | 13629 | 15767 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| commit_us | 2 | 0 | 62 | 61 | 63 | 3.2 |
| commit_to_flip_us | 2 | 0 | 15376.5 | 15374 | 15379 | 0.0 |
| flip_seq_diff | 2 | 0 | 1 | 1 | 1 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 1 | 598 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16647).

| ceil | frames |
|---|---|
| 1 | 598 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 0 |
