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
| 1 | 110436 | 119127 | 8691 | 117656 | n/a |
| 2 | 111767 | 118493 | 6726 | 117022 | n/a |
| 3 | 111785 | 120052 | 8267 | 118589 | n/a |
| 4 | 111816 | 126110 | 14294 | 124652 | n/a |
| 5 | 111783 | 117963 | 6180 | 116521 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 114218 | 114362 | 112461 | 117030 |
| 1 | commit_us | 299 | 0 | 114420 | 114626 | 112605 | 117327 |
| 1 | commit_minus_blend_us | 299 | 0 | 202 | 305 | 95 | 375 |
| 1 | commit_to_flip_us | 299 | 0 | 127942 | 128074 | 125847 | 128119 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 114246 | 114434 | 114133 | 116353 |
| 2 | commit_us | 299 | 0 | 114446 | 114736 | 114247 | 116619 |
| 2 | commit_minus_blend_us | 299 | 0 | 200 | 308 | 91 | 402 |
| 2 | commit_to_flip_us | 299 | 0 | 127888 | 128020 | 125788 | 128078 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 114249 | 114470 | 114130 | 116415 |
| 3 | commit_us | 299 | 0 | 114460 | 114756 | 114241 | 116715 |
| 3 | commit_minus_blend_us | 299 | 0 | 203 | 303 | 90 | 378 |
| 3 | commit_to_flip_us | 299 | 0 | 127937 | 128079 | 125939 | 128128 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 114256 | 114510 | 114125 | 116425 |
| 4 | commit_us | 299 | 0 | 114457 | 114774 | 114226 | 116750 |
| 4 | commit_minus_blend_us | 299 | 0 | 194 | 288 | 88 | 347 |
| 4 | commit_to_flip_us | 299 | 0 | 127924 | 128056 | 125856 | 128123 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 114218 | 114352 | 114110 | 116323 |
| 5 | commit_us | 299 | 0 | 114397 | 114636 | 114236 | 116613 |
| 5 | commit_minus_blend_us | 299 | 0 | 182 | 295 | 90 | 429 |
| 5 | commit_to_flip_us | 299 | 0 | 127917 | 128080 | 125928 | 128128 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 114246 | 114218 | 114256 | 0.0 |
| commit_us | 5 | 0 | 114446 | 114397 | 114460 | 0.1 |
| commit_minus_blend_us | 5 | 0 | 200 | 182 | 203 | 10.5 |
| commit_to_flip_us | 5 | 0 | 127924 | 127888 | 127942 | 0.0 |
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
