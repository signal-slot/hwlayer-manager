NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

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
| 1 | 98308 | 113620 | 15312 | 114246 | n/a |
| 2 | 98315 | 101635 | 3320 | 102260 | n/a |
| 3 | 98340 | 106795 | 8455 | 107422 | n/a |
| 4 | 98559 | 105016 | 6457 | 105635 | n/a |
| 5 | 98297 | 99318 | 1021 | 99945 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 99726 | 99796 | 99686 | 100032 |
| 1 | commit_us | 299 | 0 | 99753 | 99831 | 99709 | 100111 |
| 1 | commit_minus_blend_us | 299 | 0 | 27 | 40 | 23 | 79 |
| 1 | commit_to_flip_us | 299 | 0 | 116376 | 116448 | 115715 | 116461 |
| 1 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 2 | blend_us | 299 | 0 | 99722 | 99771 | 99689 | 99967 |
| 2 | commit_us | 299 | 0 | 99750 | 99805 | 99713 | 100021 |
| 2 | commit_minus_blend_us | 299 | 0 | 27 | 37 | 23 | 60 |
| 2 | commit_to_flip_us | 299 | 0 | 116375 | 116452 | 116169 | 116464 |
| 2 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 3 | blend_us | 299 | 0 | 99732 | 99775 | 99696 | 102258 |
| 3 | commit_us | 299 | 0 | 99760 | 99806 | 99721 | 102303 |
| 3 | commit_minus_blend_us | 299 | 0 | 28 | 35 | 24 | 74 |
| 3 | commit_to_flip_us | 299 | 0 | 116377 | 116451 | 116052 | 116456 |
| 3 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 4 | blend_us | 299 | 0 | 99723 | 99772 | 99691 | 99904 |
| 4 | commit_us | 299 | 0 | 99750 | 99804 | 99715 | 99954 |
| 4 | commit_minus_blend_us | 299 | 0 | 27 | 35 | 24 | 50 |
| 4 | commit_to_flip_us | 299 | 0 | 116375 | 116449 | 116283 | 116454 |
| 4 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |
| 5 | blend_us | 299 | 0 | 99725 | 99771 | 99691 | 99960 |
| 5 | commit_us | 299 | 0 | 99752 | 99803 | 99716 | 100020 |
| 5 | commit_minus_blend_us | 299 | 0 | 27 | 35 | 24 | 60 |
| 5 | commit_to_flip_us | 299 | 0 | 116376 | 116448 | 116257 | 116458 |
| 5 | flip_seq_diff | 299 | 0 | 7 | 7 | 7 | 7 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 99725 | 99722 | 99732 | 0.0 |
| commit_us | 5 | 0 | 99752 | 99750 | 99760 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 27 | 27 | 28 | 3.7 |
| commit_to_flip_us | 5 | 0 | 116376 | 116375 | 116377 | 0.0 |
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
