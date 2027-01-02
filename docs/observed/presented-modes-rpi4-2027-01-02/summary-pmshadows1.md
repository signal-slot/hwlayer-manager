NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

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
| 1 | 51154 | 72836 | 21682 | 71149 | n/a |
| 2 | 51287 | 56885 | 5598 | 55200 | n/a |
| 3 | 51335 | 69491 | 18156 | 67809 | n/a |
| 4 | 51468 | 57189 | 5721 | 55505 | n/a |
| 5 | 51296 | 57969 | 6673 | 56291 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 51727 | 51957 | 51549 | 54921 |
| 1 | commit_us | 299 | 0 | 52030 | 52264 | 51814 | 55234 |
| 1 | commit_minus_blend_us | 299 | 0 | 307 | 397 | 232 | 595 |
| 1 | commit_to_flip_us | 299 | 0 | 59414 | 59521 | 57448 | 59679 |
| 1 | flip_seq_diff | 299 | 0 | 4 | 4 | 4 | 4 |
| 2 | blend_us | 299 | 0 | 51741 | 51975 | 51574 | 56608 |
| 2 | commit_us | 299 | 0 | 52046 | 52304 | 51827 | 56898 |
| 2 | commit_minus_blend_us | 299 | 0 | 306 | 394 | 230 | 441 |
| 2 | commit_to_flip_us | 299 | 0 | 59405 | 59516 | 57410 | 76062 |
| 2 | flip_seq_diff | 299 | 0 | 4 | 4 | 4 | 5 |
| 3 | blend_us | 299 | 0 | 51737 | 51961 | 51569 | 55809 |
| 3 | commit_us | 299 | 0 | 52041 | 52270 | 51858 | 56058 |
| 3 | commit_minus_blend_us | 299 | 0 | 305 | 398 | 232 | 448 |
| 3 | commit_to_flip_us | 299 | 0 | 59419 | 59530 | 58926 | 73946 |
| 3 | flip_seq_diff | 299 | 0 | 4 | 4 | 4 | 5 |
| 4 | blend_us | 299 | 0 | 51728 | 52024 | 51519 | 58030 |
| 4 | commit_us | 299 | 0 | 52036 | 52278 | 51828 | 58268 |
| 4 | commit_minus_blend_us | 299 | 0 | 306 | 389 | 233 | 490 |
| 4 | commit_to_flip_us | 299 | 0 | 59396 | 59496 | 57446 | 76017 |
| 4 | flip_seq_diff | 299 | 0 | 4 | 4 | 4 | 5 |
| 5 | blend_us | 299 | 0 | 51719 | 51950 | 51520 | 55316 |
| 5 | commit_us | 299 | 0 | 52021 | 52266 | 51809 | 55643 |
| 5 | commit_minus_blend_us | 299 | 0 | 306 | 392 | 234 | 458 |
| 5 | commit_to_flip_us | 299 | 0 | 59425 | 59536 | 57454 | 59673 |
| 5 | flip_seq_diff | 299 | 0 | 4 | 4 | 4 | 4 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 51728 | 51719 | 51741 | 0.0 |
| commit_us | 5 | 0 | 52036 | 52021 | 52046 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 306 | 305 | 307 | 0.7 |
| commit_to_flip_us | 5 | 0 | 59414 | 59396 | 59425 | 0.0 |
| flip_seq_diff | 5 | 0 | 4 | 4 | 4 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 4 | 1492 |
| 5 | 3 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16647).

| ceil | frames |
|---|---|
| 4 | 1492 |
| 5 | 3 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 4472 |
