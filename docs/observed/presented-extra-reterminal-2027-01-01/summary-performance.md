NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | performance-run1.log | 300 | 300 | 300 | 299 |
| 2 | performance-run2.log | 300 | 300 | 300 | 299 |
| 3 | performance-run3.log | 300 | 300 | 300 | 299 |
| 4 | performance-run4.log | 300 | 300 | 300 | 299 |
| 5 | performance-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 111028 | 130046 | 19018 | 128553 | n/a |
| 2 | 110866 | 124474 | 13608 | 122996 | n/a |
| 3 | 110833 | 124789 | 13956 | 123330 | n/a |
| 4 | 110950 | 126859 | 15909 | 125377 | n/a |
| 5 | 111092 | 116826 | 5734 | 115356 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 113325 | 115058 | 113105 | 115864 |
| 1 | commit_us | 299 | 0 | 113558 | 115376 | 113228 | 116169 |
| 1 | commit_minus_blend_us | 299 | 0 | 223 | 343 | 102 | 464 |
| 1 | commit_to_flip_us | 299 | 0 | 127833 | 127900 | 125706 | 127944 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 114966 | 115697 | 113128 | 117656 |
| 2 | commit_us | 299 | 0 | 115199 | 116027 | 113321 | 117980 |
| 2 | commit_minus_blend_us | 299 | 0 | 237 | 364 | 121 | 418 |
| 2 | commit_to_flip_us | 299 | 0 | 127797 | 127892 | 125807 | 127925 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 114969 | 115718 | 113215 | 117140 |
| 3 | commit_us | 299 | 0 | 115214 | 116044 | 113475 | 117497 |
| 3 | commit_minus_blend_us | 299 | 0 | 238 | 341 | 117 | 461 |
| 3 | commit_to_flip_us | 299 | 0 | 127802 | 127895 | 125823 | 127941 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 114966 | 115719 | 113426 | 118051 |
| 4 | commit_us | 299 | 0 | 115209 | 116028 | 113683 | 118394 |
| 4 | commit_minus_blend_us | 299 | 0 | 240 | 343 | 114 | 426 |
| 4 | commit_to_flip_us | 299 | 0 | 127790 | 127889 | 125794 | 127916 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 114957 | 115751 | 113369 | 117275 |
| 5 | commit_us | 299 | 0 | 115208 | 116089 | 113520 | 117531 |
| 5 | commit_minus_blend_us | 299 | 0 | 243 | 347 | 103 | 400 |
| 5 | commit_to_flip_us | 299 | 0 | 127793 | 127880 | 125786 | 127936 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 114966 | 113325 | 114969 | 1.4 |
| commit_us | 5 | 0 | 115208 | 113558 | 115214 | 1.4 |
| commit_minus_blend_us | 5 | 0 | 238 | 223 | 243 | 8.4 |
| commit_to_flip_us | 5 | 0 | 127797 | 127790 | 127833 | 0.0 |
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
