NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1080 height=1080 refresh_mhz=60069 mode=1080x1080 vrefresh=60 clock_khz=85500. Refresh period given: 16647 us.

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
| 1 | 13420 | 19777 | 6357 | 18101 | n/a |
| 2 | 13816 | 18996 | 5180 | 17315 | n/a |
| 3 | 13365 | 19249 | 5884 | 17569 | n/a |
| 4 | 13393 | 33461 | 20068 | 31781 | n/a |
| 5 | 13396 | 18005 | 4609 | 16332 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 13501 | 13616 | 13368 | 20139 |
| 1 | commit_us | 299 | 0 | 13805 | 13956 | 13631 | 20384 |
| 1 | commit_minus_blend_us | 299 | 0 | 304 | 389 | 231 | 455 |
| 1 | commit_to_flip_us | 299 | 0 | 26104 | 26224 | 24178 | 26278 |
| 1 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 2 | blend_us | 299 | 0 | 13453 | 13613 | 13319 | 19884 |
| 2 | commit_us | 299 | 0 | 13751 | 13921 | 13586 | 20125 |
| 2 | commit_minus_blend_us | 299 | 0 | 304 | 390 | 227 | 434 |
| 2 | commit_to_flip_us | 299 | 0 | 26115 | 26228 | 24173 | 26333 |
| 2 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 3 | blend_us | 299 | 0 | 13472 | 13589 | 13345 | 13899 |
| 3 | commit_us | 299 | 0 | 13774 | 13915 | 13593 | 14217 |
| 3 | commit_minus_blend_us | 299 | 0 | 304 | 391 | 229 | 416 |
| 3 | commit_to_flip_us | 299 | 0 | 26094 | 26213 | 24080 | 26282 |
| 3 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 4 | blend_us | 299 | 0 | 13502 | 13621 | 13404 | 13730 |
| 4 | commit_us | 299 | 0 | 13805 | 13919 | 13673 | 14087 |
| 4 | commit_minus_blend_us | 299 | 0 | 303 | 387 | 230 | 412 |
| 4 | commit_to_flip_us | 299 | 0 | 26092 | 26217 | 24106 | 26368 |
| 4 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |
| 5 | blend_us | 299 | 0 | 13430 | 13560 | 13303 | 15082 |
| 5 | commit_us | 299 | 0 | 13719 | 13880 | 13560 | 15346 |
| 5 | commit_minus_blend_us | 299 | 0 | 300 | 390 | 230 | 443 |
| 5 | commit_to_flip_us | 299 | 0 | 26124 | 26242 | 24206 | 26324 |
| 5 | flip_seq_diff | 299 | 0 | 2 | 2 | 2 | 2 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 13472 | 13430 | 13502 | 0.5 |
| commit_us | 5 | 0 | 13774 | 13719 | 13805 | 0.6 |
| commit_minus_blend_us | 5 | 0 | 304 | 300 | 304 | 1.3 |
| commit_to_flip_us | 5 | 0 | 26104 | 26092 | 26124 | 0.1 |
| flip_seq_diff | 5 | 0 | 2 | 2 | 2 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 2 | 1495 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16647).

| ceil | frames |
|---|---|
| 2 | 1495 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 1490 |
