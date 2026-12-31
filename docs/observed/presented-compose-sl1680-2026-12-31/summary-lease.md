NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | lease-run1.log | 300 | 300 | 300 | 299 |
| 2 | lease-run2.log | 300 | 300 | 300 | 299 |
| 3 | lease-run3.log | 300 | 300 | 300 | 299 |
| 4 | lease-run4.log | 300 | 300 | 300 | 299 |
| 5 | lease-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 118267 | 121234 | 2967 | 121135 | n/a |
| 2 | 117662 | 123432 | 5770 | 123332 | n/a |
| 3 | 117418 | 122968 | 5550 | 122873 | n/a |
| 4 | 117561 | 122633 | 5072 | 122535 | n/a |
| 5 | 117496 | 122851 | 5355 | 122763 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 117282 | 117781 | 117182 | 118135 |
| 1 | commit_us | 299 | 0 | 117467 | 117976 | 117289 | 118335 |
| 1 | commit_minus_blend_us | 299 | 0 | 183 | 238 | 91 | 262 |
| 1 | commit_to_flip_us | 299 | 0 | 128823 | 128903 | 127883 | 129522 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 117276 | 117784 | 117181 | 118170 |
| 2 | commit_us | 299 | 0 | 117461 | 117980 | 117310 | 118348 |
| 2 | commit_minus_blend_us | 299 | 0 | 181 | 240 | 95 | 261 |
| 2 | commit_to_flip_us | 299 | 0 | 128835 | 128910 | 128269 | 128979 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 117270 | 117769 | 117177 | 117926 |
| 3 | commit_us | 299 | 0 | 117444 | 117971 | 117286 | 118123 |
| 3 | commit_minus_blend_us | 299 | 0 | 180 | 238 | 93 | 300 |
| 3 | commit_to_flip_us | 299 | 0 | 128841 | 128907 | 128364 | 128936 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 117265 | 117774 | 117158 | 117956 |
| 4 | commit_us | 299 | 0 | 117453 | 118003 | 117285 | 118222 |
| 4 | commit_minus_blend_us | 299 | 0 | 184 | 246 | 101 | 266 |
| 4 | commit_to_flip_us | 299 | 0 | 128833 | 128906 | 128249 | 129378 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 117275 | 117763 | 117180 | 118114 |
| 5 | commit_us | 299 | 0 | 117459 | 117967 | 117301 | 118316 |
| 5 | commit_minus_blend_us | 299 | 0 | 183 | 240 | 94 | 268 |
| 5 | commit_to_flip_us | 299 | 0 | 128825 | 128890 | 128250 | 128976 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 117275 | 117265 | 117282 | 0.0 |
| commit_us | 5 | 0 | 117459 | 117444 | 117467 | 0.0 |
| commit_minus_blend_us | 5 | 0 | 183 | 180 | 184 | 2.2 |
| commit_to_flip_us | 5 | 0 | 128833 | 128823 | 128841 | 0.0 |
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
