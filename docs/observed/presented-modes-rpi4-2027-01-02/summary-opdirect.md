NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

Blend mode: direct. Composed frames of all runs by path (submission 1 included): direct 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | opdirect-run1.log | 300 | 300 | 300 | 299 |
| 2 | opdirect-run2.log | 300 | 300 | 300 | 299 |
| 3 | opdirect-run3.log | 300 | 300 | 300 | 299 |
| 4 | opdirect-run4.log | 300 | 300 | 300 | 299 |
| 5 | opdirect-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 2437 | 8672 | 6235 | 7027 | n/a |
| 2 | 2416 | 14358 | 11942 | 11431 | n/a |
| 3 | 2391 | 12276 | 9885 | 10619 | n/a |
| 4 | 2436 | 13388 | 10952 | 11735 | n/a |
| 5 | 2417 | 14672 | 12255 | 11393 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 2438 | 2491 | 2398 | 2678 |
| 1 | commit_us | 299 | 0 | 2544 | 2641 | 2493 | 2893 |
| 1 | commit_minus_blend_us | 299 | 0 | 107 | 184 | 68 | 215 |
| 1 | commit_to_flip_us | 299 | 0 | 9545 | 9657 | 7674 | 9767 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | blend_us | 299 | 0 | 2436 | 2495 | 2403 | 3185 |
| 2 | commit_us | 299 | 0 | 2543 | 2674 | 2491 | 3625 |
| 2 | commit_minus_blend_us | 299 | 0 | 109 | 192 | 68 | 440 |
| 2 | commit_to_flip_us | 299 | 0 | 9534 | 9667 | 6230 | 9709 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 3 | blend_us | 299 | 0 | 2432 | 2482 | 2398 | 3299 |
| 3 | commit_us | 299 | 0 | 2540 | 2628 | 2485 | 3561 |
| 3 | commit_minus_blend_us | 299 | 0 | 112 | 167 | 64 | 304 |
| 3 | commit_to_flip_us | 299 | 0 | 9566 | 9663 | 7497 | 9750 |
| 3 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 4 | blend_us | 299 | 0 | 2435 | 2482 | 2403 | 3282 |
| 4 | commit_us | 299 | 0 | 2544 | 2624 | 2478 | 3597 |
| 4 | commit_minus_blend_us | 299 | 0 | 109 | 177 | 64 | 315 |
| 4 | commit_to_flip_us | 299 | 0 | 9547 | 9678 | 7613 | 9721 |
| 4 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 5 | blend_us | 299 | 0 | 2425 | 2468 | 2393 | 6501 |
| 5 | commit_us | 299 | 0 | 2536 | 2622 | 2475 | 6735 |
| 5 | commit_minus_blend_us | 299 | 0 | 110 | 172 | 66 | 312 |
| 5 | commit_to_flip_us | 299 | 0 | 9555 | 9700 | 5922 | 9745 |
| 5 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 2435 | 2425 | 2438 | 0.5 |
| commit_us | 5 | 0 | 2543 | 2536 | 2544 | 0.3 |
| commit_minus_blend_us | 5 | 0 | 109 | 107 | 112 | 4.6 |
| commit_to_flip_us | 5 | 0 | 9547 | 9534 | 9566 | 0.3 |
| flip_seq_diff | 5 | 0 | 1 | 1 | 1 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 1 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16647).

| ceil | frames |
|---|---|
| 1 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 0 |
