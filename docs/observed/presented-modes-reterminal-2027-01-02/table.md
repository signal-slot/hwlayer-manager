# Presented frames by blender mode

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in ms; for the first three, the median of the run medians (lowest to highest run median). See presented-modes-table-README.md.

## No tag

Steady frames (submission 1 left out).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 114.246 (114.218 to 114.256) | 0.200 (0.182 to 0.203) | 127.924 (127.888 to 127.942) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 103.184 / 106.138 |
| opdirect | 5 | 1495 | 4.407 (4.405 to 4.413) | 0.115 (0.110 to 0.123) | 11.284 (11.270 to 11.309) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -6.760 / -2.712 |
| pminplace | 5 | 1495 | 119.580 (119.559 to 119.601) | 0.192 (0.186 to 0.203) | 127.927 (127.909 to 127.953) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 108.526 / 115.528 |
| pmshadows1 | 5 | 1495 | 94.520 (94.497 to 94.556) | 0.313 (0.310 to 0.315) | 111.219 (111.205 to 111.233) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 83.605 / 86.685 |
| pmshadows3 | 5 | 1495 | 24.117 (24.086 to 24.162) | 0.315 (0.309 to 0.316) | 27.839 (27.825 to 27.846) | 2: 1489, 3: 6 | 6 (above 2) | 2: 1489, 3: 6 | 0: 1495 | 0 | 13.266 / 17.217 |

Submission 1 of each run (includes the modeset).

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 111.783 (110.436 to 111.816) | 8.267 (6.180 to 14.294) | 117.656 (116.521 to 124.652) |
| opdirect | 5 | 4.303 (4.294 to 4.314) | 12.440 (10.989 to 13.872) | 14.860 (13.759 to 16.738) |
| pminplace | 5 | 117.191 (117.048 to 118.199) | 16.146 (3.064 to 19.724) | 132.650 (118.653 to 134.480) |
| pmshadows1 | 5 | 92.609 (92.468 to 92.897) | 14.830 (2.566 to 16.331) | 105.938 (93.718 to 107.465) |
| pmshadows3 | 5 | 23.739 (23.605 to 24.255) | 10.415 (6.361 to 11.176) | 32.641 (28.565 to 33.911) |
