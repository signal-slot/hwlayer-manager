Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T19:25:20Z to 2026-12-30T19:30:51Z, paced: gap_us=8000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.24 | 0.284 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.24 | 0.084 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.272 | 0.003 | 0.290 | 0.08 | 0.390 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 0.71 | 0.087 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.117 | 20.80 | 0.166 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.021 | 0.004 | 0.041 | 0.68 | 0.051 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.182 | 4.608 | 0.037 | 4.826 | 0.05 | 5.582 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.191 | 0.835 | 0.036 | 1.062 | 0.20 | 1.179 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.182 | 4.877 | 0.036 | 5.094 | 2.01 | 5.618 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.191 | 0.909 | 0.036 | 1.135 | 28.85 | 1.227 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.186 | 1.805 | 0.038 | 2.029 | 12.96 | 2.253 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.191 | 0.313 | 0.037 | 0.541 | 23.87 | 0.614 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.553 | 14.437 | 0.075 | 15.067 | 0.03 | 18.115 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.941 | 0.074 | 2.570 | 0.30 | 3.345 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.259 | 0.076 | 15.891 | 0.15 | 16.801 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.118 | 0.076 | 2.746 | 0.24 | 3.102 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.557 | 5.472 | 0.088 | 6.116 | 8.97 | 7.152 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.559 | 0.723 | 0.091 | 1.373 | 28.53 | 1.834 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.271 | 32.684 | 0.408 | 34.367 | 0.12 | 39.740 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.277 | 4.431 | 0.404 | 6.110 | 0.18 | 6.875 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.273 | 34.520 | 0.427 | 36.219 | 0.17 | 37.431 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.289 | 4.931 | 0.438 | 6.654 | 0.18 | 7.504 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.269 | 12.355 | 0.398 | 14.025 | 0.20 | 14.852 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.278 | 1.645 | 0.416 | 3.338 | 0.42 | 3.848 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.152 | 131.151 | 1.368 | 137.680 | 0.05 | 140.310 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.152 | 17.483 | 1.326 | 23.961 | 0.11 | 24.696 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.194 | 138.613 | 1.372 | 145.184 | 0.11 | 149.335 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.147 | 19.316 | 1.338 | 25.803 | 0.15 | 26.797 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.129 | 49.358 | 1.301 | 55.787 | 0.10 | 56.779 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.140 | 6.644 | 1.304 | 13.091 | 0.16 | 13.912 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=8000: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
