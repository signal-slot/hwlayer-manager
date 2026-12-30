Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:18:36Z to 2026-12-30T18:56:42Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.114 | 0.535 | 0.004 | 0.653 | 0.08 | 0.789 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.114 | 0.115 | 0.005 | 0.234 | 0.48 | 0.304 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.114 | 0.574 | 0.004 | 0.691 | 0.09 | 0.868 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.114 | 0.127 | 0.005 | 0.246 | 0.31 | 0.329 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.114 | 0.472 | 0.004 | 0.590 | 0.08 | 0.685 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.114 | 0.047 | 0.005 | 0.166 | 0.53 | 0.281 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 1.746 | 8.594 | 0.093 | 10.433 | 0.17 | 11.379 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 1.745 | 1.915 | 0.078 | 3.744 | 0.79 | 4.329 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 1.747 | 9.158 | 0.096 | 11.006 | 0.58 | 11.976 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 1.764 | 2.091 | 0.116 | 3.964 | 0.21 | 4.478 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 1.746 | 7.548 | 0.105 | 9.404 | 0.51 | 10.145 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 1.747 | 0.747 | 0.116 | 2.625 | 1.09 | 3.244 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 6.222 | 30.553 | 0.537 | 37.315 | 0.22 | 38.368 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 6.220 | 6.627 | 0.453 | 13.313 | 1.49 | 14.050 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 6.221 | 32.526 | 0.545 | 39.309 | 0.31 | 40.610 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 6.229 | 7.559 | 0.451 | 14.277 | 1.73 | 14.860 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 6.237 | 26.587 | 0.403 | 33.255 | 0.48 | 34.789 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 6.260 | 2.809 | 0.347 | 9.424 | 2.59 | 10.217 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.418 | 68.662 | 1.192 | 84.263 | 0.69 | 86.686 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.439 | 15.090 | 1.138 | 30.652 | 2.08 | 31.943 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.443 | 73.094 | 1.236 | 88.743 | 0.79 | 91.867 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.420 | 16.845 | 1.165 | 32.440 | 2.26 | 33.900 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.448 | 59.831 | 1.147 | 75.443 | 1.01 | 78.345 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.454 | 6.262 | 1.107 | 21.816 | 3.85 | 23.200 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 58.042 | 273.904 | 3.408 | 335.359 | 0.27 | 341.433 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 58.130 | 59.534 | 3.365 | 121.043 | 1.31 | 123.190 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 58.053 | 291.640 | 3.455 | 353.190 | 0.45 | 359.793 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 58.034 | 66.394 | 3.359 | 127.837 | 1.52 | 131.121 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 58.217 | 238.938 | 3.428 | 300.904 | 0.65 | 306.564 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 58.224 | 24.194 | 3.376 | 85.851 | 1.08 | 88.889 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
