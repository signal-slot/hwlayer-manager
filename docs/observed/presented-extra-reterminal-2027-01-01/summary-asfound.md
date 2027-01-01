NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 1. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | asfound-run1.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 110786 | 125091 | 14305 | 123628 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 113225 | 113978 | 113102 | 115119 |
| 1 | commit_us | 299 | 0 | 113444 | 114291 | 113210 | 115454 |
| 1 | commit_minus_blend_us | 299 | 0 | 216 | 339 | 105 | 411 |
| 1 | commit_to_flip_us | 299 | 0 | 127819 | 127908 | 125828 | 127947 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 1 | 0 | 113225 | 113225 | 113225 | 0.0 |
| commit_us | 1 | 0 | 113444 | 113444 | 113444 | 0.0 |
| commit_minus_blend_us | 1 | 0 | 216 | 216 | 216 | 0.0 |
| commit_to_flip_us | 1 | 0 | 127819 | 127819 | 127819 | 0.0 |
| flip_seq_diff | 1 | 0 | 8 | 8 | 8 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 8 | 299 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 8 | 299 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 2086 |
