# Presented frames by blender mode

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16647.5 us. Times in ms; for the first three, the median of the run medians (lowest to highest run median). See presented-modes-table-README.md.

## No tag

Steady frames (submission 1 left out).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 61.957 (61.948 to 61.970) | 0.201 (0.198 to 0.206) | 76.089 (76.083 to 76.109) | 5: 1495 | 0 (above 5) | 5: 1495 | 0: 1495 | 0 | 52.668 / 59.307 |
| opdirect | 5 | 1495 | 2.435 (2.425 to 2.438) | 0.109 (0.107 to 0.112) | 9.547 (9.534 to 9.566) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -7.008 / -2.775 |
| pminplace | 5 | 1495 | 64.701 (64.690 to 64.734) | 0.217 (0.207 to 0.225) | 76.089 (76.055 to 76.115) | 5: 1495 | 0 (above 5) | 5: 1495 | 0: 1495 | 0 | 55.431 / 61.737 |
| pmshadows1 | 5 | 1495 | 51.728 (51.719 to 51.741) | 0.306 (0.305 to 0.307) | 59.414 (59.396 to 59.425) | 4: 1492, 5: 3 | 3 (above 4) | 4: 1492, 5: 3 | 0: 1495 | 0 | 42.561 / 48.839 |
| pmshadows3 | 5 | 1495 | 13.472 (13.430 to 13.502) | 0.304 (0.300 to 0.304) | 26.104 (26.092 to 26.124) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 4.316 / 10.982 |

Submission 1 of each run (includes the modeset).

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 61.028 (60.979 to 61.105) | 16.394 (4.586 to 18.243) | 75.725 (64.029 to 77.582) |
| opdirect | 5 | 2.417 (2.391 to 2.437) | 10.952 (6.235 to 12.255) | 11.393 (7.027 to 11.735) |
| pminplace | 5 | 63.758 (63.647 to 63.794) | 16.134 (6.962 to 21.015) | 78.187 (69.057 to 83.097) |
| pmshadows1 | 5 | 51.296 (51.154 to 51.468) | 6.673 (5.598 to 21.682) | 56.291 (55.200 to 71.149) |
| pmshadows3 | 5 | 13.396 (13.365 to 13.816) | 5.884 (4.609 to 20.068) | 17.569 (16.332 to 31.781) |
