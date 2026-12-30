Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T19:13:57Z to 2026-12-30T19:18:15Z, paced: gap_us=2000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.08 | 0.354 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.14 | 0.061 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.272 | 0.003 | 0.290 | 0.10 | 0.370 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 36.46 | 0.084 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.116 | 17.78 | 0.181 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.015 | 0.013 | 0.004 | 0.032 | 27.98 | 0.046 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.115 | 0.035 | 4.317 | 0.03 | 5.229 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | 0.556 | 0.034 | 0.758 | 0.22 | 0.810 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.167 | 4.341 | 0.035 | 4.543 | 0.05 | 4.904 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.167 | 0.606 | 0.034 | 0.808 | 0.23 | 0.926 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.167 | 1.563 | 0.036 | 1.767 | 0.17 | 4.449 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.167 | 0.209 | 0.036 | 0.412 | 0.24 | 0.458 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.437 | 0.075 | 15.067 | 0.03 | 15.633 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.940 | 0.073 | 2.566 | 0.27 | 2.696 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.256 | 0.076 | 15.888 | 0.05 | 16.447 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.116 | 0.076 | 2.746 | 0.87 | 3.000 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.557 | 5.471 | 0.083 | 6.111 | 0.08 | 6.691 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.557 | 0.723 | 0.085 | 1.366 | 1.31 | 1.669 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.268 | 32.702 | 0.422 | 34.393 | 0.13 | 35.327 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.273 | 4.430 | 0.399 | 6.102 | 0.30 | 6.559 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.265 | 34.507 | 0.428 | 36.190 | 0.20 | 37.670 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.286 | 4.925 | 0.435 | 6.645 | 0.16 | 7.042 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.266 | 12.352 | 0.388 | 14.015 | 0.37 | 16.051 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.278 | 1.643 | 0.412 | 3.332 | 0.30 | 3.654 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.151 | 131.165 | 1.369 | 137.689 | 0.05 | 138.703 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.151 | 17.476 | 1.328 | 23.960 | 0.03 | 24.982 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.188 | 138.661 | 1.372 | 145.225 | 0.11 | 147.824 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.147 | 19.312 | 1.340 | 25.804 | 0.15 | 28.611 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.127 | 49.359 | 1.295 | 55.780 | 0.04 | 58.562 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.138 | 6.650 | 1.298 | 13.090 | 0.12 | 15.759 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=2000: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
