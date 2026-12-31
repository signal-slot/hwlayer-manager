NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | lease-run1.log | 300 | 300 | 300 | 299 |
| 2 | lease-run2.log | 300 | 300 | 300 | 299 |
| 3 | lease-run3.log | 300 | 300 | 300 | 299 |
| 4 | lease-run4.log | 300 | 300 | 300 | 299 |
| 5 | lease-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 117651 | 121822 | 4171 | 121724 | n/a |
| 2 | 117439 | 121638 | 4199 | 121536 | n/a |
| 3 | 118519 | 134295 | 15776 | 134198 | n/a |
| 4 | 117509 | 121449 | 3940 | 121365 | n/a |
| 5 | 125453 | 135464 | 10011 | 135359 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 117257 | 117810 | 117163 | 117985 |
| 1 | commit_us | 299 | 0 | 117445 | 118011 | 117279 | 118178 |
| 1 | commit_minus_blend_us | 299 | 0 | 185 | 242 | 105 | 259 |
| 1 | commit_to_flip_us | 299 | 0 | 128836 | 128908 | 128446 | 128959 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 117272 | 117744 | 117168 | 118168 |
| 2 | commit_us | 299 | 0 | 117456 | 117969 | 117282 | 118980 |
| 2 | commit_minus_blend_us | 299 | 0 | 183 | 240 | 97 | 1241 |
| 2 | commit_to_flip_us | 299 | 0 | 128835 | 128913 | 128354 | 128991 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 117266 | 117788 | 117174 | 118171 |
| 3 | commit_us | 299 | 0 | 117440 | 118019 | 117267 | 118372 |
| 3 | commit_minus_blend_us | 299 | 0 | 179 | 237 | 90 | 274 |
| 3 | commit_to_flip_us | 299 | 0 | 128815 | 128902 | 128232 | 128983 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 117275 | 117770 | 117180 | 118007 |
| 4 | commit_us | 299 | 0 | 117462 | 117990 | 117292 | 118244 |
| 4 | commit_minus_blend_us | 299 | 0 | 185 | 244 | 102 | 257 |
| 4 | commit_to_flip_us | 299 | 0 | 128803 | 128896 | 128402 | 128969 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 117263 | 117786 | 117175 | 117905 |
| 5 | commit_us | 299 | 0 | 117455 | 117988 | 117289 | 118106 |
| 5 | commit_minus_blend_us | 299 | 0 | 187 | 239 | 94 | 283 |
| 5 | commit_to_flip_us | 299 | 0 | 128839 | 128926 | 128116 | 129284 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 117266 | 117257 | 117275 | 0.0 |
| commit_us | 5 | 0 | 117455 | 117440 | 117462 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 185 | 179 | 187 | 4.3 |
| commit_to_flip_us | 5 | 0 | 128835 | 128803 | 128839 | 0.0 |
| flip_seq_diff | 5 | 0 | 8 | 8 | 8 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 8 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 8 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 10430 |
