NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

Blend mode: in-place. Composed frames of all runs by path (submission 1 included): in-place 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | opinplace-run1.log | 300 | 300 | 300 | 299 |
| 2 | opinplace-run2.log | 300 | 300 | 300 | 299 |
| 3 | opinplace-run3.log | 300 | 300 | 300 | 299 |
| 4 | opinplace-run4.log | 300 | 300 | 300 | 299 |
| 5 | opinplace-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 61105 | 65691 | 4586 | 64029 | n/a |
| 2 | 60979 | 77373 | 16394 | 75725 | n/a |
| 3 | 61047 | 78567 | 17520 | 76906 | n/a |
| 4 | 61020 | 74926 | 13906 | 72827 | n/a |
| 5 | 61028 | 79271 | 18243 | 77582 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 61948 | 62173 | 61818 | 65811 |
| 1 | commit_us | 299 | 0 | 62158 | 62478 | 61927 | 66064 |
| 1 | commit_minus_blend_us | 299 | 0 | 199 | 285 | 86 | 452 |
| 1 | commit_to_flip_us | 299 | 0 | 76098 | 76216 | 74150 | 76289 |
| 1 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 2 | blend_us | 299 | 0 | 61951 | 62197 | 61829 | 67709 |
| 2 | commit_us | 299 | 0 | 62155 | 62495 | 61939 | 67958 |
| 2 | commit_minus_blend_us | 299 | 0 | 205 | 300 | 87 | 334 |
| 2 | commit_to_flip_us | 299 | 0 | 76109 | 76244 | 74174 | 76280 |
| 2 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 3 | blend_us | 299 | 0 | 61961 | 62312 | 61831 | 68285 |
| 3 | commit_us | 299 | 0 | 62164 | 62543 | 61954 | 68606 |
| 3 | commit_minus_blend_us | 299 | 0 | 198 | 294 | 91 | 324 |
| 3 | commit_to_flip_us | 299 | 0 | 76089 | 76203 | 74119 | 76271 |
| 3 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 4 | blend_us | 299 | 0 | 61957 | 62190 | 61832 | 67671 |
| 4 | commit_us | 299 | 0 | 62169 | 62460 | 61926 | 68098 |
| 4 | commit_minus_blend_us | 299 | 0 | 201 | 290 | 83 | 444 |
| 4 | commit_to_flip_us | 299 | 0 | 76088 | 76208 | 71889 | 76282 |
| 4 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 5 | blend_us | 299 | 0 | 61970 | 62177 | 61860 | 64485 |
| 5 | commit_us | 299 | 0 | 62183 | 62439 | 61962 | 64736 |
| 5 | commit_minus_blend_us | 299 | 0 | 206 | 291 | 99 | 388 |
| 5 | commit_to_flip_us | 299 | 0 | 76083 | 76227 | 74028 | 76280 |
| 5 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 61957 | 61948 | 61970 | 0.0 |
| commit_us | 5 | 0 | 62164 | 62155 | 62183 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 201 | 198 | 206 | 4.0 |
| commit_to_flip_us | 5 | 0 | 76089 | 76083 | 76109 | 0.0 |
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
