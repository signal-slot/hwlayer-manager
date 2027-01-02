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
| 1 | 36526 | 47290 | 10764 | 47904 | n/a |
| 2 | 36550 | 49335 | 12785 | 49953 | n/a |
| 3 | 36466 | 39026 | 2560 | 39641 | n/a |
| 4 | 36559 | 37292 | 733 | 37915 | n/a |
| 5 | 36412 | 39069 | 2657 | 39685 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 36680 | 36893 | 36608 | 40833 |
| 1 | commit_us | 299 | 0 | 36741 | 36966 | 36667 | 40920 |
| 1 | commit_minus_blend_us | 299 | 0 | 62 | 74 | 56 | 96 |
| 1 | commit_to_flip_us | 299 | 0 | 49665 | 49752 | 49207 | 49765 |
| 1 | flip_seq_diff | 299 | 0 | 3 | 3 | 3 | 3 |
| 2 | blend_us | 299 | 0 | 36663 | 36850 | 36574 | 37169 |
| 2 | commit_us | 299 | 0 | 36726 | 36924 | 36631 | 37253 |
| 2 | commit_minus_blend_us | 299 | 0 | 62 | 74 | 56 | 87 |
| 2 | commit_to_flip_us | 299 | 0 | 49675 | 49744 | 49503 | 49760 |
| 2 | flip_seq_diff | 299 | 0 | 3 | 3 | 3 | 3 |
| 3 | blend_us | 299 | 0 | 36651 | 36869 | 36574 | 37275 |
| 3 | commit_us | 299 | 0 | 36713 | 36952 | 36632 | 37357 |
| 3 | commit_minus_blend_us | 299 | 0 | 61 | 73 | 56 | 113 |
| 3 | commit_to_flip_us | 299 | 0 | 49673 | 49750 | 49440 | 49772 |
| 3 | flip_seq_diff | 299 | 0 | 3 | 3 | 3 | 3 |
| 4 | blend_us | 299 | 0 | 36643 | 36827 | 36567 | 37345 |
| 4 | commit_us | 299 | 0 | 36701 | 36894 | 36620 | 37417 |
| 4 | commit_minus_blend_us | 299 | 0 | 59 | 69 | 51 | 84 |
| 4 | commit_to_flip_us | 299 | 0 | 49676 | 49747 | 49490 | 49759 |
| 4 | flip_seq_diff | 299 | 0 | 3 | 3 | 3 | 3 |
| 5 | blend_us | 299 | 0 | 36665 | 36835 | 36539 | 37145 |
| 5 | commit_us | 299 | 0 | 36725 | 36902 | 36596 | 37230 |
| 5 | commit_minus_blend_us | 299 | 0 | 61 | 72 | 54 | 87 |
| 5 | commit_to_flip_us | 299 | 0 | 49671 | 49751 | 49560 | 49756 |
| 5 | flip_seq_diff | 299 | 0 | 3 | 3 | 3 | 3 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 36663 | 36643 | 36680 | 0.1 |
| commit_us | 5 | 0 | 36725 | 36701 | 36741 | 0.1 |
| commit_minus_blend_us | 5 | 0 | 61 | 59 | 62 | 4.9 |
| commit_to_flip_us | 5 | 0 | 49673 | 49665 | 49676 | 0.0 |
| flip_seq_diff | 5 | 0 | 3 | 3 | 3 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 3 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 3 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 2980 |
