NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Blend mode: in-place. Composed frames of all runs by path (submission 1 included): in-place 1500.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | pminplace-run1.log | 300 | 300 | 300 | 299 |
| 2 | pminplace-run2.log | 300 | 300 | 300 | 299 |
| 3 | pminplace-run3.log | 300 | 300 | 300 | 299 |
| 4 | pminplace-run4.log | 300 | 300 | 300 | 299 |
| 5 | pminplace-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 117048 | 120112 | 3064 | 118653 | n/a |
| 2 | 117191 | 136915 | 19724 | 134480 | n/a |
| 3 | 117070 | 134111 | 17041 | 132650 | n/a |
| 4 | 117206 | 132742 | 15536 | 131256 | n/a |
| 5 | 118199 | 134345 | 16146 | 132813 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 119559 | 119764 | 119450 | 121833 |
| 1 | commit_us | 299 | 0 | 119746 | 120055 | 119559 | 122066 |
| 1 | commit_minus_blend_us | 299 | 0 | 186 | 304 | 88 | 427 |
| 1 | commit_to_flip_us | 299 | 0 | 127927 | 128049 | 126009 | 128084 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 119593 | 119865 | 119463 | 126464 |
| 2 | commit_us | 299 | 0 | 119802 | 120146 | 119554 | 126731 |
| 2 | commit_minus_blend_us | 299 | 0 | 203 | 299 | 86 | 391 |
| 2 | commit_to_flip_us | 299 | 0 | 127909 | 128029 | 124922 | 128076 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 119577 | 119788 | 119441 | 120341 |
| 3 | commit_us | 299 | 0 | 119773 | 120087 | 119583 | 120674 |
| 3 | commit_minus_blend_us | 299 | 0 | 192 | 320 | 94 | 375 |
| 3 | commit_to_flip_us | 299 | 0 | 127918 | 128033 | 125950 | 128101 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 119580 | 119753 | 119437 | 121759 |
| 4 | commit_us | 299 | 0 | 119777 | 120039 | 119559 | 121986 |
| 4 | commit_minus_blend_us | 299 | 0 | 190 | 278 | 85 | 335 |
| 4 | commit_to_flip_us | 299 | 0 | 127953 | 128064 | 125887 | 128134 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 119601 | 119940 | 119454 | 121609 |
| 5 | commit_us | 299 | 0 | 119799 | 120203 | 119587 | 121822 |
| 5 | commit_minus_blend_us | 299 | 0 | 199 | 304 | 92 | 396 |
| 5 | commit_to_flip_us | 299 | 0 | 127946 | 128063 | 125767 | 128140 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 119580 | 119559 | 119601 | 0.0 |
| commit_us | 5 | 0 | 119777 | 119746 | 119802 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 192 | 186 | 203 | 8.9 |
| commit_to_flip_us | 5 | 0 | 127927 | 127909 | 127953 | 0.0 |
| flip_seq_diff | 5 | 0 | 8 | 8 | 8 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 8 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 8 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 10430 |
