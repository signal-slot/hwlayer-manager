Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T12:43:05Z to 2026-12-30T13:21:11Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.114 | 0.535 | 0.004 | 0.653 | 0.10 | 0.785 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.114 | 0.115 | 0.005 | 0.234 | 0.05 | 0.298 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.114 | 0.573 | 0.004 | 0.691 | 0.04 | 0.796 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.114 | 0.127 | 0.005 | 0.246 | 0.10 | 0.345 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.114 | 0.472 | 0.004 | 0.590 | 0.08 | 0.696 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.114 | 0.047 | 0.005 | 0.166 | 0.30 | 0.249 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 1.746 | 8.602 | 0.115 | 10.468 | 0.78 | 11.194 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 1.748 | 1.917 | 0.079 | 3.753 | 0.61 | 4.221 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 1.747 | 9.177 | 0.107 | 11.031 | 0.86 | 11.778 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 1.772 | 2.100 | 0.119 | 3.994 | 1.17 | 4.501 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 1.749 | 7.550 | 0.107 | 9.411 | 0.50 | 10.101 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 1.759 | 0.747 | 0.115 | 2.625 | 0.76 | 3.055 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 6.222 | 30.519 | 0.544 | 37.353 | 0.23 | 38.020 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 6.235 | 6.587 | 0.453 | 13.326 | 1.41 | 13.762 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 6.227 | 32.495 | 0.554 | 39.349 | 0.29 | 40.791 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 6.232 | 7.601 | 0.450 | 14.301 | 1.52 | 14.792 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 6.234 | 26.571 | 0.408 | 33.331 | 0.51 | 33.997 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 6.273 | 2.794 | 0.347 | 9.428 | 2.63 | 9.932 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.398 | 68.654 | 1.197 | 84.316 | 0.74 | 85.344 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.431 | 15.103 | 1.139 | 30.698 | 1.96 | 31.660 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.449 | 73.110 | 1.203 | 88.768 | 0.81 | 90.540 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.459 | 16.866 | 1.171 | 32.528 | 2.35 | 33.538 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.463 | 59.831 | 1.147 | 75.461 | 1.03 | 76.751 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.434 | 6.275 | 1.110 | 21.854 | 4.01 | 23.209 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 58.000 | 273.907 | 3.425 | 335.384 | 0.22 | 336.657 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 58.189 | 59.522 | 3.363 | 121.116 | 2.32 | 124.445 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 58.260 | 291.790 | 3.469 | 353.582 | 0.25 | 356.003 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 57.970 | 66.400 | 3.372 | 127.758 | 2.29 | 132.267 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 58.265 | 238.966 | 3.488 | 300.799 | 1.00 | 304.135 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 58.158 | 24.221 | 3.357 | 85.829 | 1.71 | 89.695 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
