NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3.

Composed runs: 5. Output mode: width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500. Refresh period given: 16666 us.

Table 1. Runs. Steady frames are those after submission 1.

| run | log | frames requested | frame_times records | frames in the values | steady frames |
|---|---|---|---|---|---|
| 1 | a73-run1.log | 300 | 300 | 300 | 299 |
| 2 | a73-run2.log | 300 | 300 | 300 | 299 |
| 3 | a73-run3.log | 300 | 300 | 300 | 299 |
| 4 | a73-run4.log | 300 | 300 | 300 | 299 |
| 5 | a73-run5.log | 300 | 300 | 300 | 299 |

Table 2. Submission 1 of each run (includes the modeset); left out of the figures of the steady frames.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
|---|---|---|---|---|---|
| 1 | 140104 | 158238 | 18134 | 158053 | n/a |
| 2 | 140620 | 156267 | 15647 | 156087 | n/a |
| 3 | 140504 | 156395 | 15891 | 156218 | n/a |
| 4 | 140147 | 156356 | 16209 | 156170 | n/a |
| 5 | 141081 | 156439 | 15358 | 156281 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 141705 | 142237 | 141440 | 143242 |
| 1 | commit_us | 299 | 0 | 141926 | 142461 | 141616 | 143444 |
| 1 | commit_minus_blend_us | 299 | 0 | 198 | 272 | 170 | 278 |
| 1 | commit_to_flip_us | 299 | 0 | 145441 | 145517 | 145219 | 145544 |
| 1 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 2 | blend_us | 299 | 0 | 141683 | 142469 | 141459 | 145173 |
| 2 | commit_us | 299 | 0 | 141912 | 142675 | 141633 | 145374 |
| 2 | commit_minus_blend_us | 299 | 0 | 201 | 270 | 174 | 283 |
| 2 | commit_to_flip_us | 299 | 0 | 145430 | 145513 | 145202 | 161994 |
| 2 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 10 |
| 3 | blend_us | 299 | 0 | 141560 | 142232 | 141310 | 144624 |
| 3 | commit_us | 299 | 0 | 141793 | 142427 | 141490 | 144832 |
| 3 | commit_minus_blend_us | 299 | 0 | 199 | 270 | 176 | 297 |
| 3 | commit_to_flip_us | 299 | 0 | 145441 | 145517 | 145221 | 145549 |
| 3 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 4 | blend_us | 299 | 0 | 141699 | 142274 | 141461 | 144514 |
| 4 | commit_us | 299 | 0 | 141920 | 142533 | 141656 | 144766 |
| 4 | commit_minus_blend_us | 299 | 0 | 199 | 265 | 169 | 286 |
| 4 | commit_to_flip_us | 299 | 0 | 145426 | 145513 | 145120 | 145539 |
| 4 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |
| 5 | blend_us | 299 | 0 | 141704 | 142349 | 141492 | 144935 |
| 5 | commit_us | 299 | 0 | 141905 | 142564 | 141677 | 145146 |
| 5 | commit_minus_blend_us | 299 | 0 | 196 | 266 | 178 | 278 |
| 5 | commit_to_flip_us | 299 | 0 | 145436 | 145510 | 145172 | 145546 |
| 5 | flip_seq_diff | 299 | 0 | 9 | 9 | 9 | 9 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 141699 | 141560 | 141705 | 0.1 |
| commit_us | 5 | 0 | 141912 | 141793 | 141926 | 0.1 |
| commit_minus_blend_us | 5 | 0 | 199 | 196 | 201 | 2.5 |
| commit_to_flip_us | 5 | 0 | 145436 | 145426 | 145441 | 0.0 |
| flip_seq_diff | 5 | 0 | 9 | 9 | 9 | 0.0 |

Table 5. Steady frames of all runs by flip_seq_diff (refresh periods between two flips).

| flip_seq_diff | frames |
|---|---|
| 9 | 1494 |
| 10 | 1 |

Table 6. Steady frames of all runs by ceil(commit_to_flip_us / 16666).

| ceil | frames |
|---|---|
| 9 | 1494 |
| 10 | 1 |

Table 7. Totals of the rotate_result records, as the harness counted them over each whole run.

| field | total |
|---|---|
| dropped | 0 |
| missed_vblanks | 11921 |
