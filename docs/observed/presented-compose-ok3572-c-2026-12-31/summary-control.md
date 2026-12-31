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
| 1 | 4794 | 4723 | n/a |
| 2 | 5104 | 5037 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | commit_us | 299 | 0 | 91 | 97 | 82 | 137 |
| 1 | commit_to_flip_us | 299 | 0 | 14059 | 14193 | 13772 | 14235 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | commit_us | 299 | 0 | 91 | 97 | 84 | 125 |
| 2 | commit_to_flip_us | 299 | 0 | 14081 | 14194 | 13859 | 14223 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| commit_us | 2 | 0 | 91 | 91 | 91 | 0.0 |
| commit_to_flip_us | 2 | 0 | 14070 | 14059 | 14081 | 0.2 |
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
