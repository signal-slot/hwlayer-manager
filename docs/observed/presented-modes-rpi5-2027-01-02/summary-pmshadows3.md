NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Blend mode: shadow-s3. Composed frames of all runs by path (submission 1 included): shadow-s3 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | pmshadows3-run1.log | 300 | 300 | 300 | 299 |
| 2 | pmshadows3-run2.log | 300 | 300 | 300 | 299 |
| 3 | pmshadows3-run3.log | 300 | 300 | 300 | 299 |
| 4 | pmshadows3-run4.log | 300 | 300 | 300 | 299 |
| 5 | pmshadows3-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 7968 | 21918 | 13950 | 22530 | n/a |
| 2 | 7913 | 11622 | 3709 | 12232 | n/a |
| 3 | 7972 | 8927 | 955 | 9534 | n/a |
| 4 | 7984 | 10244 | 2260 | 10855 | n/a |
| 5 | 7993 | 12044 | 4051 | 12654 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 7819 | 7904 | 7760 | 8092 |
| 1 | commit_us | 299 | 0 | 7893 | 7977 | 7833 | 8170 |
| 1 | commit_minus_blend_us | 299 | 0 | 74 | 81 | 68 | 101 |
| 1 | commit_to_flip_us | 299 | 0 | 16328 | 16411 | 16022 | 16431 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | blend_us | 299 | 0 | 7792 | 7846 | 7771 | 7960 |
| 2 | commit_us | 299 | 0 | 7866 | 7922 | 7846 | 8042 |
| 2 | commit_minus_blend_us | 299 | 0 | 74 | 81 | 69 | 101 |
| 2 | commit_to_flip_us | 299 | 0 | 16329 | 16409 | 16082 | 16431 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 3 | blend_us | 299 | 0 | 7787 | 7909 | 7764 | 8032 |
| 3 | commit_us | 299 | 0 | 7860 | 7996 | 7835 | 8120 |
| 3 | commit_minus_blend_us | 299 | 0 | 73 | 80 | 65 | 100 |
| 3 | commit_to_flip_us | 299 | 0 | 16333 | 16407 | 15968 | 16431 |
| 3 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 4 | blend_us | 299 | 0 | 7829 | 7924 | 7778 | 8257 |
| 4 | commit_us | 299 | 0 | 7905 | 8004 | 7853 | 8344 |
| 4 | commit_minus_blend_us | 299 | 0 | 75 | 84 | 68 | 100 |
| 4 | commit_to_flip_us | 299 | 0 | 16325 | 16406 | 16053 | 16412 |
| 4 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 5 | blend_us | 299 | 0 | 7820 | 7881 | 7768 | 8018 |
| 5 | commit_us | 299 | 0 | 7892 | 7957 | 7833 | 8092 |
| 5 | commit_minus_blend_us | 299 | 0 | 73 | 79 | 62 | 101 |
| 5 | commit_to_flip_us | 299 | 0 | 16331 | 16409 | 16210 | 16416 |
| 5 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 7819 | 7787 | 7829 | 0.5 |
| commit_us | 5 | 0 | 7892 | 7860 | 7905 | 0.6 |
| commit_minus_blend_us | 5 | 0 | 74 | 73 | 75 | 2.7 |
| commit_to_flip_us | 5 | 0 | 16329 | 16325 | 16333 | 0.0 |
| flip_seq_diff | 5 | 0 | 1 | 1 | 1 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 1 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 1 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 0 |
