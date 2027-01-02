NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Blend mode: shadow-s1. Composed frames of all runs by path (submission 1 included): shadow-s1 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | pmshadows1-run1.log | 300 | 300 | 300 | 299 |
| 2 | pmshadows1-run2.log | 300 | 300 | 300 | 299 |
| 3 | pmshadows1-run3.log | 300 | 300 | 300 | 299 |
| 4 | pmshadows1-run4.log | 300 | 300 | 300 | 299 |
| 5 | pmshadows1-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 92588 | 107418 | 14830 | 105938 | n/a |
| 2 | 92468 | 107745 | 15277 | 106261 | n/a |
| 3 | 92623 | 95189 | 2566 | 93718 | n/a |
| 4 | 92609 | 108940 | 16331 | 107465 | n/a |
| 5 | 92897 | 106750 | 13853 | 105275 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 94556 | 94660 | 94403 | 94858 |
| 1 | commit_us | 299 | 0 | 94864 | 94992 | 94703 | 95206 |
| 1 | commit_minus_blend_us | 299 | 0 | 315 | 396 | 242 | 466 |
| 1 | commit_to_flip_us | 299 | 0 | 111233 | 111321 | 109129 | 111366 |
| 1 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 2 | blend_us | 299 | 0 | 94497 | 94603 | 94364 | 96462 |
| 2 | commit_us | 299 | 0 | 94801 | 94936 | 94670 | 96721 |
| 2 | commit_minus_blend_us | 299 | 0 | 311 | 401 | 239 | 459 |
| 2 | commit_to_flip_us | 299 | 0 | 111230 | 111335 | 109137 | 111377 |
| 2 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 3 | blend_us | 299 | 0 | 94520 | 94625 | 94382 | 97561 |
| 3 | commit_us | 299 | 0 | 94821 | 94959 | 94632 | 97960 |
| 3 | commit_minus_blend_us | 299 | 0 | 313 | 395 | 232 | 432 |
| 3 | commit_to_flip_us | 299 | 0 | 111215 | 111308 | 109154 | 111351 |
| 3 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 4 | blend_us | 299 | 0 | 94512 | 94600 | 94357 | 94742 |
| 4 | commit_us | 299 | 0 | 94807 | 94942 | 94672 | 95043 |
| 4 | commit_minus_blend_us | 299 | 0 | 310 | 418 | 237 | 497 |
| 4 | commit_to_flip_us | 299 | 0 | 111219 | 111322 | 109154 | 111426 |
| 4 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 5 | blend_us | 299 | 0 | 94524 | 94735 | 94351 | 95254 |
| 5 | commit_us | 299 | 0 | 94833 | 95063 | 94659 | 95653 |
| 5 | commit_minus_blend_us | 299 | 0 | 315 | 399 | 239 | 454 |
| 5 | commit_to_flip_us | 299 | 0 | 111205 | 111306 | 109052 | 111345 |
| 5 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 94520 | 94497 | 94556 | 0.1 |
| commit_us | 5 | 0 | 94821 | 94801 | 94864 | 0.1 |
| commit_minus_blend_us | 5 | 0 | 313 | 310 | 315 | 1.6 |
| commit_to_flip_us | 5 | 0 | 111219 | 111205 | 111233 | 0.0 |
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
