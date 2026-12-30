Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T19:09:01Z to 2026-12-30T19:12:55Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.04 | 0.302 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.003 | 0.055 | 0.24 | 0.065 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.04 | 0.439 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.039 | 0.003 | 0.058 | 0.32 | 0.085 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.003 | 0.117 | 0.09 | 0.140 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.003 | 0.033 | 0.51 | 0.060 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.115 | 0.035 | 4.317 | 0.05 | 4.680 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.168 | 0.557 | 0.033 | 0.758 | 0.14 | 0.804 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | 4.339 | 0.034 | 4.541 | 0.05 | 5.039 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.606 | 0.034 | 0.807 | 0.55 | 0.988 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | 1.564 | 0.035 | 1.767 | 0.11 | 4.464 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.209 | 0.035 | 0.412 | 0.17 | 0.470 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.555 | 14.440 | 0.075 | 15.070 | 0.07 | 15.653 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.941 | 0.073 | 2.568 | 0.17 | 2.777 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | 15.236 | 0.074 | 15.864 | 0.10 | 18.603 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.118 | 0.075 | 2.749 | 0.63 | 3.082 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.469 | 0.080 | 6.105 | 0.08 | 6.644 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.556 | 0.723 | 0.081 | 1.362 | 0.90 | 2.572 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.266 | 32.688 | 0.411 | 34.367 | 0.17 | 35.308 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.270 | 4.428 | 0.392 | 6.094 | 0.17 | 6.639 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.265 | 34.493 | 0.414 | 36.170 | 0.20 | 37.164 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.282 | 4.916 | 0.432 | 6.633 | 0.23 | 7.195 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.263 | 12.344 | 0.404 | 14.019 | 0.43 | 16.158 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.276 | 1.642 | 0.406 | 3.326 | 0.37 | 3.993 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.153 | 131.141 | 1.369 | 137.663 | 0.05 | 138.890 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.149 | 17.484 | 1.324 | 23.967 | 0.12 | 24.625 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.187 | 138.672 | 1.373 | 145.235 | 0.22 | 146.500 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.147 | 19.322 | 1.340 | 25.816 | 0.32 | 26.801 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.137 | 49.360 | 1.300 | 55.794 | 0.09 | 59.591 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.150 | 6.654 | 1.300 | 13.109 | 0.29 | 13.895 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
