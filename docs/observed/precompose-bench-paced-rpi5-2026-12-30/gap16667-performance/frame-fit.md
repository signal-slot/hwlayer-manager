Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T17:31:07Z to 2026-12-30T17:38:21Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.09 | 0.285 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.31 | 0.058 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.272 | 0.003 | 0.290 | 0.06 | 0.375 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 0.29 | 0.065 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.116 | 0.10 | 0.123 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.015 | 0.013 | 0.004 | 0.032 | 0.30 | 0.047 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.117 | 0.037 | 4.322 | 0.03 | 4.779 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | 0.557 | 0.037 | 0.762 | 0.17 | 0.906 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.167 | 4.342 | 0.037 | 4.546 | 0.02 | 5.092 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.167 | 0.607 | 0.037 | 0.811 | 0.16 | 0.984 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.167 | 1.564 | 0.039 | 1.770 | 0.07 | 2.243 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.167 | 0.209 | 0.039 | 0.415 | 0.35 | 0.468 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.441 | 0.077 | 15.072 | 0.06 | 17.776 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.941 | 0.077 | 2.572 | 0.33 | 2.951 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.258 | 0.077 | 15.888 | 0.06 | 16.570 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.554 | 2.121 | 0.079 | 2.754 | 0.14 | 2.989 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.560 | 5.472 | 0.092 | 6.123 | 0.06 | 6.678 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.560 | 0.724 | 0.094 | 1.377 | 0.60 | 1.559 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.273 | 32.713 | 0.425 | 34.414 | 0.11 | 35.354 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.281 | 4.433 | 0.414 | 6.129 | 0.44 | 6.984 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.274 | 34.533 | 0.423 | 36.233 | 0.23 | 37.270 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.291 | 4.929 | 0.442 | 6.663 | 0.51 | 7.071 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.270 | 12.360 | 0.414 | 14.039 | 0.31 | 14.909 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.279 | 1.647 | 0.426 | 3.353 | 0.75 | 3.790 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.156 | 131.179 | 1.370 | 137.703 | 0.06 | 140.152 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.154 | 17.479 | 1.331 | 23.969 | 0.06 | 24.643 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.195 | 138.642 | 1.376 | 145.213 | 0.12 | 147.861 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.149 | 19.313 | 1.339 | 25.801 | 0.10 | 26.783 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.130 | 49.353 | 1.301 | 55.788 | 0.04 | 57.132 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.142 | 6.653 | 1.308 | 13.103 | 0.12 | 14.204 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
