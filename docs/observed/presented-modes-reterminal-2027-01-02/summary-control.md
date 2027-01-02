NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Control (no --precompose) runs: 2. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | control-run1.log | 300 | 300 | 300 | 299 |
| 2 | control-run2.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | commit_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|
| 1 | 18528 | 17103 | n/a |
| 2 | 14802 | 13379 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | commit_us | 299 | 0 | 108 | 153 | 70 | 284 |
| 1 | commit_to_flip_us | 299 | 0 | 15088 | 15214 | 13357 | 15418 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | commit_us | 299 | 0 | 107 | 149 | 58 | 195 |
| 2 | commit_to_flip_us | 299 | 0 | 15100 | 15232 | 13326 | 15370 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| commit_us | 2 | 0 | 107.5 | 107 | 108 | 0.9 |
| commit_to_flip_us | 2 | 0 | 15094 | 15088 | 15100 | 0.1 |
| flip_seq_diff | 2 | 0 | 1 | 1 | 1 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 1 | 598 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 1 | 598 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 0 |
