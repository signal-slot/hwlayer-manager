NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | master-run1.log | 300 | 300 | 300 | 299 |
| 2 | master-run2.log | 300 | 300 | 300 | 299 |
| 3 | master-run3.log | 300 | 300 | 300 | 299 |
| 4 | master-run4.log | 300 | 300 | 300 | 299 |
| 5 | master-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 117613 | 124737 | 7124 | 124594 | n/a |
| 2 | 117518 | 121662 | 4144 | 121520 | n/a |
| 3 | 117681 | 121404 | 3723 | 121259 | n/a |
| 4 | 117740 | 118147 | 407 | 117997 | n/a |
| 5 | 117524 | 118740 | 1216 | 118603 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 117277 | 117769 | 117175 | 118328 |
| 1 | commit_us | 299 | 0 | 117453 | 117978 | 117293 | 118581 |
| 1 | commit_minus_blend_us | 299 | 0 | 177 | 240 | 96 | 282 |
| 1 | commit_to_flip_us | 299 | 0 | 128813 | 128900 | 128448 | 128973 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 117281 | 117811 | 117174 | 118244 |
| 2 | commit_us | 299 | 0 | 117465 | 118016 | 117284 | 118449 |
| 2 | commit_minus_blend_us | 299 | 0 | 178 | 239 | 92 | 284 |
| 2 | commit_to_flip_us | 299 | 0 | 128819 | 128905 | 128165 | 129226 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 117276 | 117783 | 117180 | 118866 |
| 3 | commit_us | 299 | 0 | 117459 | 118015 | 117293 | 119046 |
| 3 | commit_minus_blend_us | 299 | 0 | 181 | 238 | 102 | 287 |
| 3 | commit_to_flip_us | 299 | 0 | 128828 | 128900 | 128317 | 128950 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 117285 | 117785 | 117186 | 118563 |
| 4 | commit_us | 299 | 0 | 117472 | 118011 | 117297 | 118763 |
| 4 | commit_minus_blend_us | 299 | 0 | 187 | 245 | 110 | 275 |
| 4 | commit_to_flip_us | 299 | 0 | 128821 | 128892 | 126836 | 128995 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 117277 | 117768 | 117179 | 118475 |
| 5 | commit_us | 299 | 0 | 117458 | 117987 | 117294 | 118671 |
| 5 | commit_minus_blend_us | 299 | 0 | 180 | 239 | 98 | 267 |
| 5 | commit_to_flip_us | 299 | 0 | 128813 | 128899 | 128380 | 129014 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 117277 | 117276 | 117285 | 0.0 |
| commit_us | 5 | 0 | 117459 | 117453 | 117472 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 180 | 177 | 187 | 5.6 |
| commit_to_flip_us | 5 | 0 | 128819 | 128813 | 128828 | 0.0 |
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
