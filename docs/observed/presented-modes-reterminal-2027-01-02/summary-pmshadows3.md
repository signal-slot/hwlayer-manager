NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Blend mode: shadow-s3. Composed frames of all runs by path (submission 1 included): shadow-s3 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | pmshadows3-run1.log | 300 | 300 | 300 | 299 |
| 2 | pmshadows3-run2.log | 300 | 300 | 300 | 299 |
| 3 | pmshadows3-run3.log | 300 | 300 | 300 | 299 |
| 4 | pmshadows3-run4.log | 300 | 300 | 300 | 299 |
| 5 | pmshadows3-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 23739 | 34122 | 10383 | 32641 | n/a |
| 2 | 23605 | 34020 | 10415 | 32539 | n/a |
| 3 | 23696 | 30057 | 6361 | 28565 | n/a |
| 4 | 24255 | 35431 | 11176 | 33911 | n/a |
| 5 | 23753 | 34274 | 10521 | 32794 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 24117 | 24243 | 23933 | 24891 |
| 1 | commit_us | 299 | 0 | 24433 | 24626 | 24208 | 25150 |
| 1 | commit_minus_blend_us | 299 | 0 | 316 | 422 | 246 | 476 |
| 1 | commit_to_flip_us | 299 | 0 | 27842 | 27927 | 25023 | 28011 |
| 1 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 2 | blend_us | 299 | 0 | 24108 | 24212 | 23943 | 24342 |
| 2 | commit_us | 299 | 0 | 24437 | 24554 | 24234 | 24665 |
| 2 | commit_minus_blend_us | 299 | 0 | 315 | 418 | 237 | 485 |
| 2 | commit_to_flip_us | 299 | 0 | 27846 | 27931 | 25826 | 28054 |
| 2 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 3 | blend_us | 299 | 0 | 24162 | 24272 | 24000 | 24518 |
| 3 | commit_us | 299 | 0 | 24458 | 24597 | 24250 | 24904 |
| 3 | commit_minus_blend_us | 299 | 0 | 309 | 387 | 239 | 454 |
| 3 | commit_to_flip_us | 299 | 0 | 27825 | 27902 | 25850 | 28059 |
| 3 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 4 | blend_us | 299 | 0 | 24086 | 24961 | 23939 | 27736 |
| 4 | commit_us | 299 | 0 | 24418 | 25288 | 24193 | 28049 |
| 4 | commit_minus_blend_us | 299 | 0 | 316 | 423 | 238 | 478 |
| 4 | commit_to_flip_us | 299 | 0 | 27827 | 27922 | 25591 | 44457 |
| 4 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 3 |
| 5 | blend_us | 299 | 0 | 24123 | 24250 | 23967 | 24362 |
| 5 | commit_us | 299 | 0 | 24431 | 24595 | 24248 | 24714 |
| 5 | commit_minus_blend_us | 299 | 0 | 315 | 394 | 247 | 472 |
| 5 | commit_to_flip_us | 299 | 0 | 27839 | 27928 | 25799 | 27989 |
| 5 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 24117 | 24086 | 24162 | 0.3 |
| commit_us | 5 | 0 | 24433 | 24418 | 24458 | 0.2 |
| commit_minus_blend_us | 5 | 0 | 315 | 309 | 316 | 2.2 |
| commit_to_flip_us | 5 | 0 | 27839 | 27825 | 27846 | 0.1 |
| flip_seq_diff | 5 | 0 | 2 | 2 | 2 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 2 | 1489 |
| 3 | 6 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 2 | 1489 |
| 3 | 6 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 1496 |
