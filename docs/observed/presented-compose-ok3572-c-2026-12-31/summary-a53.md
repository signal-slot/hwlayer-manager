NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | a53-run1.log | 300 | 300 | 300 | 299 |
| 2 | a53-run2.log | 300 | 300 | 300 | 299 |
| 3 | a53-run3.log | 300 | 300 | 300 | 299 |
| 4 | a53-run4.log | 300 | 300 | 300 | 299 |
| 5 | a53-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 146885 | 154440 | 7555 | 154241 | n/a |
| 2 | 146751 | 155474 | 8723 | 155258 | n/a |
| 3 | 147006 | 156056 | 9050 | 155848 | n/a |
| 4 | 146375 | 156894 | 10519 | 156672 | n/a |
| 5 | 147321 | 156869 | 9548 | 156661 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 147829 | 148454 | 147600 | 151051 |
| 1 | commit_us | 299 | 0 | 148087 | 148739 | 147819 | 151371 |
| 1 | commit_minus_blend_us | 299 | 0 | 256 | 332 | 204 | 371 |
| 1 | commit_to_flip_us | 299 | 0 | 162940 | 163040 | 162419 | 163099 |
| 1 | flip_seq_diff | 299 | 0 | 10 | 10 | 10 | 10 |
| 2 | blend_us | 299 | 0 | 147789 | 148399 | 147407 | 151078 |
| 2 | commit_us | 299 | 0 | 148042 | 148711 | 147630 | 151383 |
| 2 | commit_minus_blend_us | 299 | 0 | 256 | 337 | 200 | 348 |
| 2 | commit_to_flip_us | 299 | 0 | 162936 | 163011 | 161870 | 163058 |
| 2 | flip_seq_diff | 299 | 0 | 10 | 10 | 10 | 10 |
| 3 | blend_us | 299 | 0 | 147900 | 148601 | 147577 | 151305 |
| 3 | commit_us | 299 | 0 | 148165 | 148874 | 147788 | 151634 |
| 3 | commit_minus_blend_us | 299 | 0 | 257 | 333 | 211 | 359 |
| 3 | commit_to_flip_us | 299 | 0 | 162930 | 163027 | 162455 | 163057 |
| 3 | flip_seq_diff | 299 | 0 | 10 | 10 | 10 | 10 |
| 4 | blend_us | 299 | 0 | 147610 | 148256 | 147217 | 150828 |
| 4 | commit_us | 299 | 0 | 147886 | 148525 | 147457 | 151093 |
| 4 | commit_minus_blend_us | 299 | 0 | 260 | 343 | 206 | 391 |
| 4 | commit_to_flip_us | 299 | 0 | 162922 | 163021 | 162243 | 163057 |
| 4 | flip_seq_diff | 299 | 0 | 10 | 10 | 10 | 10 |
| 5 | blend_us | 299 | 0 | 147800 | 148499 | 147403 | 151512 |
| 5 | commit_us | 299 | 0 | 148070 | 148798 | 147614 | 151775 |
| 5 | commit_minus_blend_us | 299 | 0 | 260 | 334 | 208 | 382 |
| 5 | commit_to_flip_us | 299 | 0 | 162927 | 163018 | 162384 | 163050 |
| 5 | flip_seq_diff | 299 | 0 | 10 | 10 | 10 | 10 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 147800 | 147610 | 147900 | 0.2 |
| commit_us | 5 | 0 | 148070 | 147886 | 148165 | 0.2 |
| commit_minus_blend_us | 5 | 0 | 257 | 256 | 260 | 1.6 |
| commit_to_flip_us | 5 | 0 | 162930 | 162922 | 162940 | 0.0 |
| flip_seq_diff | 5 | 0 | 10 | 10 | 10 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 10 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 10 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 13410 |
