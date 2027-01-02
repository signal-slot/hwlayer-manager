NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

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
| 1 | 63758 | 84773 | 21015 | 83097 | n/a |
| 2 | 63794 | 76920 | 13126 | 75238 | n/a |
| 3 | 63647 | 81842 | 18195 | 79811 | n/a |
| 4 | 63734 | 79868 | 16134 | 78187 | n/a |
| 5 | 63786 | 70748 | 6962 | 69057 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 64701 | 65102 | 64545 | 71105 |
| 1 | commit_us | 299 | 0 | 64926 | 65357 | 64645 | 71368 |
| 1 | commit_minus_blend_us | 299 | 0 | 217 | 317 | 94 | 420 |
| 1 | commit_to_flip_us | 299 | 0 | 76086 | 76202 | 74121 | 76305 |
| 1 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 2 | blend_us | 299 | 0 | 64734 | 65037 | 64607 | 70235 |
| 2 | commit_us | 299 | 0 | 64965 | 65320 | 64735 | 70472 |
| 2 | commit_minus_blend_us | 299 | 0 | 225 | 309 | 112 | 366 |
| 2 | commit_to_flip_us | 299 | 0 | 76055 | 76196 | 74119 | 76247 |
| 2 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 3 | blend_us | 299 | 0 | 64692 | 64938 | 64559 | 69628 |
| 3 | commit_us | 299 | 0 | 64906 | 65199 | 64665 | 69966 |
| 3 | commit_minus_blend_us | 299 | 0 | 207 | 291 | 93 | 375 |
| 3 | commit_to_flip_us | 299 | 0 | 76115 | 76240 | 73813 | 76322 |
| 3 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 4 | blend_us | 299 | 0 | 64704 | 64988 | 64577 | 68969 |
| 4 | commit_us | 299 | 0 | 64933 | 65280 | 64701 | 69256 |
| 4 | commit_minus_blend_us | 299 | 0 | 220 | 321 | 104 | 449 |
| 4 | commit_to_flip_us | 299 | 0 | 76089 | 76216 | 71210 | 76288 |
| 4 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 5 | blend_us | 299 | 0 | 64690 | 64937 | 64558 | 68665 |
| 5 | commit_us | 299 | 0 | 64906 | 65224 | 64677 | 68998 |
| 5 | commit_minus_blend_us | 299 | 0 | 215 | 306 | 103 | 364 |
| 5 | commit_to_flip_us | 299 | 0 | 76102 | 76241 | 74095 | 76293 |
| 5 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 64701 | 64690 | 64734 | 0.1 |
| commit_us | 5 | 0 | 64926 | 64906 | 64965 | 0.1 |
| commit_minus_blend_us | 5 | 0 | 217 | 207 | 225 | 8.3 |
| commit_to_flip_us | 5 | 0 | 76089 | 76055 | 76115 | 0.1 |
| flip_seq_diff | 5 | 0 | 5 | 5 | 5 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 5 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16647).

| ceil | frames |
|---|---|
| 5 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 5960 |
