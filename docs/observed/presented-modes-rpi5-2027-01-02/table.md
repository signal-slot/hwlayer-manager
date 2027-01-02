# Presented frames by blender mode

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Times in ms; for the first three, the median of the run medians (lowest to highest run median). See presented-modes-table-README.md.

## No tag

Steady frames (submission 1 left out).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 99.725 (99.722 to 99.732) | 0.027 (0.027 to 0.028) | 116.376 (116.375 to 116.377) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 83.389 / 85.848 |
| opdirect | 5 | 1495 | 1.605 (1.603 to 1.606) | 0.023 (0.023 to 0.023) | 16.384 (16.382 to 16.386) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -14.756 / -14.324 |
| pminplace | 5 | 1495 | 100.774 (100.773 to 100.777) | 0.027 (0.027 to 0.027) | 116.379 (116.378 to 116.380) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 84.429 / 87.065 |
| pmshadows1 | 5 | 1495 | 36.663 (36.643 to 36.680) | 0.061 (0.059 to 0.062) | 49.673 (49.665 to 49.676) | 3: 1495 | 0 (above 3) | 3: 1495 | 0: 1495 | 0 | 20.398 / 24.535 |
| pmshadows3 | 5 | 1495 | 7.819 (7.787 to 7.829) | 0.074 (0.073 to 0.075) | 16.329 (16.325 to 16.333) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -8.434 / -7.809 |

Submission 1 of each run (includes the modeset).

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 98.315 (98.297 to 98.559) | 6.457 (1.021 to 15.312) | 105.635 (99.945 to 114.246) |
| opdirect | 5 | 1.596 (1.593 to 1.691) | 7.338 (2.417 to 16.654) | 9.566 (4.646 to 18.884) |
| pminplace | 5 | 99.332 (99.299 to 99.388) | 14.410 (11.408 to 15.866) | 114.348 (111.339 to 115.858) |
| pmshadows1 | 5 | 36.526 (36.412 to 36.559) | 2.657 (0.733 to 12.785) | 39.685 (37.915 to 49.953) |
| pmshadows3 | 5 | 7.972 (7.913 to 7.993) | 3.709 (0.955 to 13.950) | 12.232 (9.534 to 22.530) |
