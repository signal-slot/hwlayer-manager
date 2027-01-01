NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | perf-run1.log | 300 | 300 | 300 | 299 |
| 2 | perf-run2.log | 300 | 300 | 300 | 299 |
| 3 | perf-run3.log | 300 | 300 | 300 | 299 |
| 4 | perf-run4.log | 300 | 300 | 300 | 299 |
| 5 | perf-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 59153 | 66909 | 7756 | 65251 | n/a |
| 2 | 59192 | 73192 | 14000 | 71534 | n/a |
| 3 | 59099 | 73588 | 14489 | 70244 | n/a |
| 4 | 60995 | 77307 | 16312 | 75641 | n/a |
| 5 | 60989 | 78923 | 17934 | 77245 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 60058 | 60400 | 59944 | 64607 |
| 1 | commit_us | 299 | 0 | 60258 | 60628 | 60055 | 65130 |
| 1 | commit_minus_blend_us | 299 | 0 | 196 | 272 | 97 | 1463 |
| 1 | commit_to_flip_us | 299 | 0 | 76137 | 76242 | 74103 | 76298 |
| 1 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 2 | blend_us | 299 | 0 | 60049 | 60340 | 59941 | 64855 |
| 2 | commit_us | 299 | 0 | 60239 | 60652 | 60060 | 65100 |
| 2 | commit_minus_blend_us | 299 | 0 | 187 | 280 | 93 | 444 |
| 2 | commit_to_flip_us | 299 | 0 | 76097 | 76229 | 74173 | 76301 |
| 2 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 3 | blend_us | 299 | 0 | 61943 | 62238 | 59999 | 67945 |
| 3 | commit_us | 299 | 0 | 62139 | 62501 | 60124 | 68246 |
| 3 | commit_minus_blend_us | 299 | 0 | 197 | 294 | 95 | 350 |
| 3 | commit_to_flip_us | 299 | 0 | 76093 | 76219 | 72495 | 76322 |
| 3 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 4 | blend_us | 299 | 0 | 61955 | 62300 | 61823 | 66181 |
| 4 | commit_us | 299 | 0 | 62168 | 62530 | 61928 | 66465 |
| 4 | commit_minus_blend_us | 299 | 0 | 207 | 284 | 91 | 323 |
| 4 | commit_to_flip_us | 299 | 0 | 76097 | 76227 | 74178 | 76291 |
| 4 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |
| 5 | blend_us | 299 | 0 | 61982 | 62341 | 61844 | 67151 |
| 5 | commit_us | 299 | 0 | 62199 | 62617 | 61976 | 67485 |
| 5 | commit_minus_blend_us | 299 | 0 | 205 | 295 | 116 | 379 |
| 5 | commit_to_flip_us | 299 | 0 | 76062 | 76181 | 74079 | 76248 |
| 5 | flip_seq_diff | 299 | 0 | 5 | 5 | 5 | 5 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 61943 | 60049 | 61982 | 3.1 |
| commit_us | 5 | 0 | 62139 | 60239 | 62199 | 3.2 |
| commit_minus_blend_us | 5 | 0 | 197 | 187 | 207 | 10.2 |
| commit_to_flip_us | 5 | 0 | 76097 | 76062 | 76137 | 0.1 |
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
