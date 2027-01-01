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
| 1 | 124925 | 127192 | 2267 | 127081 | n/a |
| 2 | 124426 | 136140 | 11714 | 136020 | n/a |
| 3 | 124177 | 134727 | 10550 | 134622 | n/a |
| 4 | 124514 | 129060 | 4546 | 128961 | n/a |
| 5 | 124166 | 124911 | 745 | 124810 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 124302 | 125108 | 124052 | 125369 |
| 1 | commit_us | 299 | 0 | 124502 | 125307 | 124186 | 125562 |
| 1 | commit_minus_blend_us | 299 | 0 | 189 | 266 | 134 | 296 |
| 1 | commit_to_flip_us | 299 | 0 | 128873 | 129358 | 127116 | 129492 |
| 1 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 2 | blend_us | 299 | 0 | 124513 | 125197 | 124092 | 125658 |
| 2 | commit_us | 299 | 0 | 124712 | 125386 | 124273 | 125851 |
| 2 | commit_minus_blend_us | 299 | 0 | 190 | 271 | 134 | 317 |
| 2 | commit_to_flip_us | 299 | 0 | 129058 | 129445 | 127256 | 129481 |
| 2 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 3 | blend_us | 299 | 0 | 124357 | 125235 | 124087 | 126016 |
| 3 | commit_us | 299 | 0 | 124575 | 125438 | 124229 | 126279 |
| 3 | commit_minus_blend_us | 299 | 0 | 190 | 266 | 129 | 305 |
| 3 | commit_to_flip_us | 299 | 0 | 128847 | 129398 | 126898 | 129467 |
| 3 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 4 | blend_us | 299 | 0 | 124343 | 125143 | 124084 | 127531 |
| 4 | commit_us | 299 | 0 | 124560 | 125356 | 124227 | 127733 |
| 4 | commit_minus_blend_us | 299 | 0 | 189 | 265 | 138 | 303 |
| 4 | commit_to_flip_us | 299 | 0 | 128903 | 129401 | 127051 | 144410 |
| 4 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 10 |
| 5 | blend_us | 299 | 0 | 124284 | 125093 | 124080 | 127065 |
| 5 | commit_us | 299 | 0 | 124507 | 125288 | 124220 | 127261 |
| 5 | commit_minus_blend_us | 299 | 0 | 190 | 263 | 135 | 312 |
| 5 | commit_to_flip_us | 299 | 0 | 128747 | 129309 | 126897 | 129364 |
| 5 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 124343 | 124284 | 124513 | 0.2 |
| commit_us | 5 | 0 | 124560 | 124502 | 124712 | 0.2 |
| commit_minus_blend_us | 5 | 0 | 190 | 189 | 190 | 0.5 |
| commit_to_flip_us | 5 | 0 | 128873 | 128747 | 129058 | 0.2 |
| flip_seq_diff | 5 | 0 | 9 | 9 | 9 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 9 | 1494 |
| 10 | 1 |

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
