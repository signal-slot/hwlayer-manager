Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T19:19:24Z to 2026-12-30T19:24:06Z, paced: gap_us=4000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 18.54 | 0.334 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 41.48 | 0.085 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.272 | 0.003 | 0.290 | 19.40 | 0.374 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 42.72 | 0.092 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.116 | 21.24 | 0.162 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.021 | 0.004 | 0.041 | 12.56 | 0.047 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.115 | 0.036 | 4.317 | 0.06 | 5.433 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | 0.557 | 0.036 | 0.759 | 0.19 | 0.802 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.167 | 4.340 | 0.035 | 4.542 | 0.04 | 5.053 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.167 | 0.606 | 0.034 | 0.808 | 0.14 | 0.956 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.167 | 1.563 | 0.036 | 1.767 | 0.12 | 2.071 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.167 | 0.209 | 0.037 | 0.413 | 0.41 | 0.526 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.438 | 0.076 | 15.069 | 0.05 | 16.595 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.942 | 0.074 | 2.570 | 0.17 | 2.795 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.259 | 0.076 | 15.892 | 0.09 | 16.648 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.125 | 0.075 | 2.756 | 0.86 | 3.106 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.557 | 5.470 | 0.084 | 6.112 | 0.15 | 6.520 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.557 | 0.724 | 0.086 | 1.367 | 0.37 | 1.677 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.269 | 32.704 | 0.433 | 34.396 | 0.10 | 35.472 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.275 | 4.435 | 0.403 | 6.114 | 0.38 | 6.948 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.266 | 34.495 | 0.432 | 36.179 | 0.17 | 38.978 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.288 | 4.930 | 0.438 | 6.656 | 0.40 | 7.386 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.270 | 12.345 | 0.388 | 14.002 | 0.14 | 14.858 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.278 | 1.643 | 0.411 | 3.337 | 0.56 | 3.767 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.151 | 131.156 | 1.365 | 137.669 | 0.08 | 140.287 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.151 | 17.470 | 1.329 | 23.953 | 0.09 | 25.262 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.190 | 138.689 | 1.373 | 145.257 | 0.17 | 150.052 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.149 | 19.307 | 1.339 | 25.795 | 0.15 | 28.581 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.124 | 49.353 | 1.294 | 55.773 | 0.16 | 56.928 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.139 | 6.650 | 1.303 | 13.090 | 0.07 | 13.849 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=4000: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
