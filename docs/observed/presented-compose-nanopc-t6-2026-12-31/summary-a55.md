NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | a55-run1.log | 300 | 300 | 300 | 299 |
| 2 | a55-run2.log | 300 | 300 | 300 | 299 |
| 3 | a55-run3.log | 300 | 300 | 300 | 299 |
| 4 | a55-run4.log | 300 | 300 | 300 | 299 |
| 5 | a55-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 112626 | 123504 | 10878 | 123407 | n/a |
| 2 | 112937 | 123990 | 11053 | 123898 | n/a |
| 3 | 112669 | 124846 | 12177 | 124761 | n/a |
| 4 | 112604 | 124336 | 11732 | 124234 | n/a |
| 5 | 112842 | 124567 | 11725 | 124483 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 112476 | 112759 | 112192 | 112859 |
| 1 | commit_us | 299 | 0 | 112631 | 112926 | 112310 | 113015 |
| 1 | commit_minus_blend_us | 299 | 0 | 156 | 203 | 87 | 247 |
| 1 | commit_to_flip_us | 299 | 0 | 126962 | 127069 | 125504 | 127117 |
| 1 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 2 | blend_us | 299 | 0 | 112778 | 113062 | 112395 | 113155 |
| 2 | commit_us | 299 | 0 | 112939 | 113237 | 112505 | 113344 |
| 2 | commit_minus_blend_us | 299 | 0 | 156 | 204 | 85 | 233 |
| 2 | commit_to_flip_us | 299 | 0 | 126817 | 127015 | 125424 | 127073 |
| 2 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 3 | blend_us | 299 | 0 | 112523 | 112763 | 112098 | 122051 |
| 3 | commit_us | 299 | 0 | 112676 | 112944 | 112184 | 122228 |
| 3 | commit_minus_blend_us | 299 | 0 | 157 | 209 | 86 | 232 |
| 3 | commit_to_flip_us | 299 | 0 | 126790 | 127015 | 125723 | 127050 |
| 3 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 4 | blend_us | 299 | 0 | 112641 | 112923 | 112150 | 113159 |
| 4 | commit_us | 299 | 0 | 112791 | 113116 | 112269 | 113333 |
| 4 | commit_minus_blend_us | 299 | 0 | 155 | 206 | 85 | 237 |
| 4 | commit_to_flip_us | 299 | 0 | 126749 | 126955 | 125673 | 127016 |
| 4 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |
| 5 | blend_us | 299 | 0 | 112591 | 112833 | 112126 | 122094 |
| 5 | commit_us | 299 | 0 | 112753 | 113014 | 112248 | 122280 |
| 5 | commit_minus_blend_us | 299 | 0 | 155 | 208 | 82 | 242 |
| 5 | commit_to_flip_us | 299 | 0 | 126793 | 126946 | 121941 | 127020 |
| 5 | flip_seq_diff | 299 | 0 | 8 | 8 | 8 | 8 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 112591 | 112476 | 112778 | 0.3 |
| commit_us | 5 | 0 | 112753 | 112631 | 112939 | 0.3 |
| commit_minus_blend_us | 5 | 0 | 156 | 155 | 157 | 1.3 |
| commit_to_flip_us | 5 | 0 | 126793 | 126749 | 126962 | 0.2 |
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
