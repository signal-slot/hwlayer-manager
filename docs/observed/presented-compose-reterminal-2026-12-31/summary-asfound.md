NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | asfound-run1.log | 300 | 300 | 300 | 299 |
| 2 | asfound-run2.log | 300 | 300 | 300 | 299 |
| 3 | asfound-run3.log | 300 | 300 | 300 | 299 |
| 4 | asfound-run4.log | 300 | 300 | 300 | 299 |
| 5 | asfound-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 111613 | 114352 | 2739 | 112915 | n/a |
| 2 | 113324 | 126799 | 13475 | 125335 | n/a |
| 3 | 113425 | 125371 | 11946 | 123910 | n/a |
| 4 | 113264 | 123303 | 10039 | 121847 | n/a |
| 5 | 113460 | 123481 | 10021 | 122010 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 114158 | 116215 | 113960 | 124668 |
| 1 | commit_us | 299 | 0 | 114396 | 116490 | 114093 | 124909 |
| 1 | commit_minus_blend_us | 299 | 0 | 203 | 315 | 106 | 388 |
| 1 | commit_to_flip_us | 299 | 0 | 127822 | 127924 | 125872 | 127970 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 115826 | 116607 | 115678 | 133701 |
| 2 | commit_us | 299 | 0 | 116021 | 116892 | 115781 | 133984 |
| 2 | commit_minus_blend_us | 299 | 0 | 199 | 327 | 91 | 394 |
| 2 | commit_to_flip_us | 299 | 0 | 127830 | 127916 | 125811 | 142772 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 9 |
| 3 | blend_us | 299 | 0 | 115812 | 116545 | 115675 | 119207 |
| 3 | commit_us | 299 | 0 | 116016 | 116872 | 115785 | 119497 |
| 3 | commit_minus_blend_us | 299 | 0 | 195 | 311 | 103 | 360 |
| 3 | commit_to_flip_us | 299 | 0 | 127814 | 127907 | 123943 | 127967 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 115817 | 116501 | 115683 | 118025 |
| 4 | commit_us | 299 | 0 | 116018 | 116781 | 115779 | 118369 |
| 4 | commit_minus_blend_us | 299 | 0 | 196 | 327 | 96 | 396 |
| 4 | commit_to_flip_us | 299 | 0 | 127835 | 127910 | 125829 | 127945 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 115839 | 116600 | 115692 | 120575 |
| 5 | commit_us | 299 | 0 | 116048 | 116894 | 115786 | 120884 |
| 5 | commit_minus_blend_us | 299 | 0 | 208 | 329 | 84 | 392 |
| 5 | commit_to_flip_us | 299 | 0 | 127819 | 127912 | 125819 | 127937 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 115817 | 114158 | 115839 | 1.5 |
| commit_us | 5 | 0 | 116018 | 114396 | 116048 | 1.4 |
| commit_minus_blend_us | 5 | 0 | 199 | 195 | 208 | 6.5 |
| commit_to_flip_us | 5 | 0 | 127822 | 127814 | 127835 | 0.0 |
| flip_seq_diff | 5 | 0 | 8 | 8 | 8 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 8 | 1494 |
| 9 | 1 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 8 | 1494 |
| 9 | 1 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 10431 |
