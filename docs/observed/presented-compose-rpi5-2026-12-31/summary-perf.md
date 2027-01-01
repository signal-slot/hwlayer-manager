NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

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
| 1 | 98378 | 114813 | 16435 | 115441 | n/a |
| 2 | 98292 | 104417 | 6125 | 105049 | n/a |
| 3 | 100215 | 106749 | 6534 | 107361 | n/a |
| 4 | 98327 | 107283 | 8956 | 107914 | n/a |
| 5 | 98331 | 106430 | 8099 | 107058 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 99741 | 100123 | 99700 | 103641 |
| 1 | commit_us | 299 | 0 | 99770 | 100184 | 99725 | 103726 |
| 1 | commit_minus_blend_us | 299 | 0 | 28 | 64 | 23 | 90 |
| 1 | commit_to_flip_us | 299 | 0 | 116371 | 116448 | 115542 | 116467 |
| 1 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 2 | blend_us | 299 | 0 | 99747 | 100225 | 99704 | 103550 |
| 2 | commit_us | 299 | 0 | 99776 | 100293 | 99729 | 103641 |
| 2 | commit_minus_blend_us | 299 | 0 | 29 | 73 | 23 | 91 |
| 2 | commit_to_flip_us | 299 | 0 | 116368 | 116445 | 115176 | 116462 |
| 2 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 3 | blend_us | 299 | 0 | 99747 | 100636 | 99703 | 104944 |
| 3 | commit_us | 299 | 0 | 99778 | 100717 | 99727 | 105029 |
| 3 | commit_minus_blend_us | 299 | 0 | 29 | 78 | 23 | 113 |
| 3 | commit_to_flip_us | 299 | 0 | 116358 | 116448 | 115610 | 116456 |
| 3 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 4 | blend_us | 299 | 0 | 99747 | 100227 | 99700 | 102899 |
| 4 | commit_us | 299 | 0 | 99775 | 100292 | 99723 | 102985 |
| 4 | commit_minus_blend_us | 299 | 0 | 28 | 78 | 23 | 96 |
| 4 | commit_to_flip_us | 299 | 0 | 116363 | 116446 | 115066 | 116466 |
| 4 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 5 | blend_us | 299 | 0 | 99746 | 100223 | 99700 | 105095 |
| 5 | commit_us | 299 | 0 | 99774 | 100286 | 99724 | 105180 |
| 5 | commit_minus_blend_us | 299 | 0 | 28 | 72 | 23 | 86 |
| 5 | commit_to_flip_us | 299 | 0 | 116367 | 116448 | 115547 | 116466 |
| 5 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 99747 | 99741 | 99747 | 0.0 |
| commit_us | 5 | 0 | 99775 | 99770 | 99778 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 28 | 28 | 29 | 3.6 |
| commit_to_flip_us | 5 | 0 | 116367 | 116358 | 116371 | 0.0 |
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
