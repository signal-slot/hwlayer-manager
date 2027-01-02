NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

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
| 1 | 4307 | 15296 | 10989 | 13851 | n/a |
| 2 | 4303 | 18175 | 13872 | 16738 | n/a |
| 3 | 4294 | 17120 | 12826 | 13759 | n/a |
| 4 | 4314 | 16754 | 12440 | 15301 | n/a |
| 5 | 4302 | 16309 | 12007 | 14860 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 4405 | 4451 | 4372 | 4482 |
| 1 | commit_us | 299 | 0 | 4516 | 4617 | 4456 | 4713 |
| 1 | commit_minus_blend_us | 299 | 0 | 110 | 182 | 77 | 240 |
| 1 | commit_to_flip_us | 299 | 0 | 11309 | 11404 | 9257 | 11478 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | blend_us | 299 | 0 | 4409 | 4473 | 4364 | 4556 |
| 2 | commit_us | 299 | 0 | 4533 | 4652 | 4458 | 4843 |
| 2 | commit_minus_blend_us | 299 | 0 | 123 | 189 | 78 | 293 |
| 2 | commit_to_flip_us | 299 | 0 | 11270 | 11414 | 9283 | 11469 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 3 | blend_us | 299 | 0 | 4407 | 4446 | 4373 | 4652 |
| 3 | commit_us | 299 | 0 | 4525 | 4611 | 4456 | 4849 |
| 3 | commit_minus_blend_us | 299 | 0 | 115 | 189 | 78 | 236 |
| 3 | commit_to_flip_us | 299 | 0 | 11291 | 11402 | 7319 | 11451 |
| 3 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 4 | blend_us | 299 | 0 | 4413 | 4475 | 4372 | 4867 |
| 4 | commit_us | 299 | 0 | 4537 | 4636 | 4463 | 5267 |
| 4 | commit_minus_blend_us | 299 | 0 | 120 | 181 | 80 | 400 |
| 4 | commit_to_flip_us | 299 | 0 | 11276 | 11415 | 9191 | 11458 |
| 4 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 5 | blend_us | 299 | 0 | 4405 | 4443 | 4367 | 5096 |
| 5 | commit_us | 299 | 0 | 4520 | 4633 | 4454 | 5374 |
| 5 | commit_minus_blend_us | 299 | 0 | 114 | 204 | 77 | 426 |
| 5 | commit_to_flip_us | 299 | 0 | 11284 | 11415 | 9223 | 11483 |
| 5 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 4407 | 4405 | 4413 | 0.2 |
| commit_us | 5 | 0 | 4525 | 4516 | 4537 | 0.5 |
| commit_minus_blend_us | 5 | 0 | 115 | 110 | 123 | 11.3 |
| commit_to_flip_us | 5 | 0 | 11284 | 11270 | 11309 | 0.3 |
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
