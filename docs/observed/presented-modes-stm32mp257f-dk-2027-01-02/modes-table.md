# Presented frames by blender mode

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666 us. Times in ms; for the first three, the median of the run medians (lowest to highest run median). See presented-modes-table-README.md.

## No tag

Steady frames (submission 1 left out).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 167.426 (167.338 to 167.512) | 0.281 (0.280 to 0.285) | 177.954 (177.945 to 177.973) | 11: 1479, 12: 11, 13: 4, 14: 1 | 16 (above 11) | 11: 1479, 12: 11, 13: 4, 14: 1 | 0: 1495 | 0 | 156.472 / 202.262 |
| opdirect | 5 | 1495 | 11.111 (11.103 to 11.128) | 0.227 (0.217 to 0.242) | 27.976 (27.938 to 27.986) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 0.051 / 11.582 |
| pminplace | 5 | 1495 | 172.500 (172.459 to 172.547) | 0.281 (0.280 to 0.283) | 178.017 (177.960 to 178.035) | 11: 1449, 12: 42, 13: 2, 14: 2 | 46 (above 11) | 11: 1449, 12: 42, 13: 2, 14: 2 | 0: 1495 | 0 | 161.504 / 209.627 |
| pmshadows1 | 5 | 1495 | 118.239 (118.097 to 118.480) | 0.300 (0.297 to 0.300) | 127.964 (127.937 to 127.991) | 8: 1474, 9: 18, 10: 3 | 21 (above 8) | 8: 1474, 9: 18, 10: 3 | 0: 1495 | 0 | 107.339 / 139.334 |
| pmshadows3 | 5 | 1495 | 65.486 (65.328 to 65.591) | 0.298 (0.297 to 0.299) | 77.860 (77.849 to 77.873) | 5: 1485, 6: 9, 7: 1 | 10 (above 5) | 5: 1485, 6: 9, 7: 1 | 0: 1495 | 0 | 54.674 / 82.647 |

Submission 1 of each run (includes the modeset).

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 169.429 (163.192 to 184.828) | 8.267 (4.689 to 15.274) | 184.008 (168.245 to 193.372) |
| opdirect | 5 | 11.971 (11.540 to 12.456) | 12.315 (1.468 to 15.604) | 25.052 (13.353 to 27.955) |
| pminplace | 5 | 171.565 (169.331 to 177.438) | 11.873 (7.299 to 14.994) | 184.465 (179.094 to 192.799) |
| pmshadows1 | 5 | 120.552 (116.964 to 135.171) | 4.303 (2.624 to 13.401) | 126.502 (120.578 to 142.668) |
| pmshadows3 | 5 | 66.643 (64.681 to 67.834) | 9.539 (8.494 to 15.334) | 76.038 (73.600 to 82.331) |
