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
| 1 | 1593 | 5851 | 4258 | 6484 | n/a |
| 2 | 1691 | 14483 | 12792 | 15109 | n/a |
| 3 | 1598 | 18252 | 16654 | 18884 | n/a |
| 4 | 1596 | 8934 | 7338 | 9566 | n/a |
| 5 | 1596 | 4013 | 2417 | 4646 | n/a |

Table 3. Steady frames of each run (p95 is nearest-rank).

| run | metric | n | n/a | median | p95 | min | max |
|---|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 0 | 1603 | 1611 | 1600 | 1621 |
| 1 | commit_us | 299 | 0 | 1627 | 1637 | 1621 | 1652 |
| 1 | commit_minus_blend_us | 299 | 0 | 23 | 27 | 21 | 33 |
| 1 | commit_to_flip_us | 299 | 0 | 16383 | 16457 | 16259 | 16475 |
| 1 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 2 | blend_us | 299 | 0 | 1606 | 1613 | 1600 | 1659 |
| 2 | commit_us | 299 | 0 | 1630 | 1642 | 1622 | 1700 |
| 2 | commit_minus_blend_us | 299 | 0 | 23 | 29 | 21 | 41 |
| 2 | commit_to_flip_us | 299 | 0 | 16382 | 16457 | 16179 | 16468 |
| 2 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 3 | blend_us | 299 | 0 | 1605 | 1613 | 1602 | 1733 |
| 3 | commit_us | 299 | 0 | 1629 | 1641 | 1624 | 1766 |
| 3 | commit_minus_blend_us | 299 | 0 | 23 | 28 | 21 | 39 |
| 3 | commit_to_flip_us | 299 | 0 | 16384 | 16458 | 15976 | 16478 |
| 3 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 4 | blend_us | 299 | 0 | 1606 | 1611 | 1600 | 1687 |
| 4 | commit_us | 299 | 0 | 1629 | 1636 | 1622 | 1715 |
| 4 | commit_minus_blend_us | 299 | 0 | 23 | 27 | 20 | 33 |
| 4 | commit_to_flip_us | 299 | 0 | 16386 | 16458 | 16288 | 16468 |
| 4 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |
| 5 | blend_us | 299 | 0 | 1603 | 1614 | 1600 | 1793 |
| 5 | commit_us | 299 | 0 | 1626 | 1639 | 1622 | 1830 |
| 5 | commit_minus_blend_us | 299 | 0 | 23 | 27 | 20 | 56 |
| 5 | commit_to_flip_us | 299 | 0 | 16384 | 16457 | 16295 | 16476 |
| 5 | flip_seq_diff | 299 | 0 | 1 | 1 | 1 | 1 |

Table 4. Across runs, over the per-run medians; spread is (max - min) / median.

| metric | runs | runs n/a | median of medians | min | max | spread % |
|---|---|---|---|---|---|---|
| blend_us | 5 | 0 | 1605 | 1603 | 1606 | 0.2 |
| commit_us | 5 | 0 | 1629 | 1626 | 1630 | 0.2 |
| commit_minus_blend_us | 5 | 0 | 23 | 23 | 23 | 0.0 |
| commit_to_flip_us | 5 | 0 | 16384 | 16382 | 16386 | 0.0 |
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
