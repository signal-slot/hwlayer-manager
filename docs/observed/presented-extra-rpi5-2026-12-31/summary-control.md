NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Control (no --precompose) runs: 3. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | control-perf1.log | 300 | 300 | 300 | 299 |
| 2 | control-perf2.log | 300 | 300 | 300 | 299 |
| 3 | control-perf3.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | commit_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|
| 1 | 2781 | 3418 | n/a |
| 2 | 10143 | 10781 | n/a |
| 3 | 4927 | 5565 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | commit_us | 299 | 0 | 16 | 20 | 16 | 28 |
| 1 | commit_to_flip_us | 299 | 0 | 16908 | 16948 | 16126 | 17083 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | commit_us | 299 | 0 | 16 | 21 | 16 | 26 |
| 2 | commit_to_flip_us | 299 | 0 | 16907 | 16946 | 16118 | 17084 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 3 | commit_us | 299 | 0 | 17 | 21 | 16 | 25 |
| 3 | commit_to_flip_us | 299 | 0 | 16906 | 16946 | 16274 | 17084 |
| 3 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| commit_us | 3 | 0 | 16 | 16 | 17 | 6.2 |
| commit_to_flip_us | 3 | 0 | 16907 | 16906 | 16908 | 0.0 |
| flip_seq_diff | 3 | 0 | 1 | 1 | 1 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 1 | 897 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 1 | 5 |
| 2 | 892 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 0 |
