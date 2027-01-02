# Presented frames by blender mode

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666 us. Times in ms; for the first three, the median of the run medians (lowest to highest run median). See presented-modes-table-README.md.

## No tag

Steady frames (submission 1 left out).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 117.358 (117.347 to 117.375) | 0.166 (0.161 to 0.170) | 128.814 (128.787 to 128.840) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 105.388 / 107.685 |
| opdirect | 5 | 1495 | 11.058 (11.056 to 11.063) | 0.091 (0.082 to 0.098) | 12.197 (12.165 to 12.207) | 1: 1494, 2: 1 | 1 (above 1) | 1: 1494, 2: 1 | 0: 1495 | 0 | -1.047 / 0.384 |
| pminplace | 5 | 1495 | 123.299 (123.294 to 123.309) | 0.165 (0.163 to 0.171) | 128.809 (128.808 to 128.825) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 111.322 / 114.170 |
| pmshadows1 | 5 | 1495 | 83.659 (83.632 to 83.709) | 0.203 (0.200 to 0.203) | 95.453 (95.435 to 95.468) | 6: 1495 | 0 (above 6) | 6: 1495 | 0: 1495 | 0 | 71.790 / 73.223 |
| pmshadows3 | 5 | 1495 | 23.123 (23.061 to 23.253) | 0.200 (0.196 to 0.203) | 28.738 (28.718 to 28.745) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 11.293 / 12.664 |

Submission 1 of each run (includes the modeset).

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 117.530 (117.510 to 117.683) | 2.332 (0.489 to 16.899) | 119.720 (118.016 to 134.434) |
| opdirect | 5 | 11.112 (11.036 to 11.162) | 9.142 (7.207 to 10.824) | 20.199 (18.174 to 21.880) |
| pminplace | 5 | 123.499 (123.393 to 123.742) | 11.790 (11.314 to 13.567) | 135.272 (134.872 to 136.842) |
| pmshadows1 | 5 | 84.019 (83.734 to 84.542) | 8.737 (2.710 to 13.224) | 92.864 (87.113 to 97.092) |
| pmshadows3 | 5 | 23.643 (23.275 to 23.797) | 1.544 (0.848 to 16.597) | 25.088 (23.984 to 40.019) |
