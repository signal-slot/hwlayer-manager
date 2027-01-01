NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | asfound-run1.log | 300 | 300 | 300 | 299 |
| 2 | asfound-run2.log | 300 | 300 | 300 | 299 |
| 3 | asfound-run3.log | 300 | 300 | 300 | 299 |
| 4 | asfound-run4.log | 300 | 300 | 300 | 299 |
| 5 | asfound-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 98629 | 101288 | 2659 | 101921 | n/a |
| 2 | 98667 | 101950 | 3283 | 102581 | n/a |
| 3 | 98616 | 114565 | 15949 | 115182 | n/a |
| 4 | 98628 | 112319 | 13691 | 112940 | n/a |
| 5 | 98682 | 112424 | 13742 | 113051 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 101259 | 101984 | 99705 | 104162 |
| 1 | commit_us | 299 | 0 | 101299 | 102039 | 99730 | 104216 |
| 1 | commit_minus_blend_us | 299 | 0 | 30 | 67 | 25 | 80 |
| 1 | commit_to_flip_us | 299 | 0 | 116284 | 116432 | 115467 | 116453 |
| 1 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 2 | blend_us | 299 | 0 | 101236 | 102089 | 99715 | 102390 |
| 2 | commit_us | 299 | 0 | 101272 | 102121 | 99739 | 102456 |
| 2 | commit_minus_blend_us | 299 | 0 | 31 | 67 | 24 | 101 |
| 2 | commit_to_flip_us | 299 | 0 | 116172 | 116400 | 115234 | 116450 |
| 2 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 3 | blend_us | 299 | 0 | 101280 | 102076 | 99706 | 105259 |
| 3 | commit_us | 299 | 0 | 101312 | 102106 | 99730 | 105313 |
| 3 | commit_minus_blend_us | 299 | 0 | 31 | 65 | 24 | 85 |
| 3 | commit_to_flip_us | 299 | 0 | 116293 | 116428 | 115406 | 116451 |
| 3 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 4 | blend_us | 299 | 0 | 101281 | 102056 | 99716 | 102622 |
| 4 | commit_us | 299 | 0 | 101310 | 102107 | 99742 | 102708 |
| 4 | commit_minus_blend_us | 299 | 0 | 30 | 66 | 24 | 86 |
| 4 | commit_to_flip_us | 299 | 0 | 116291 | 116444 | 115547 | 116453 |
| 4 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 5 | blend_us | 299 | 0 | 101276 | 102008 | 99722 | 104396 |
| 5 | commit_us | 299 | 0 | 101302 | 102036 | 99749 | 104451 |
| 5 | commit_minus_blend_us | 299 | 0 | 30 | 65 | 25 | 88 |
| 5 | commit_to_flip_us | 299 | 0 | 116284 | 116415 | 115031 | 116454 |
| 5 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 101276 | 101236 | 101281 | 0.0 |
| commit_us | 5 | 0 | 101302 | 101272 | 101312 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 30 | 30 | 31 | 3.3 |
| commit_to_flip_us | 5 | 0 | 116284 | 116172 | 116293 | 0.1 |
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
