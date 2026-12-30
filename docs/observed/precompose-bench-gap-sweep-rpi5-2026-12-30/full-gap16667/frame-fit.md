Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T19:32:18Z to 2026-12-30T19:39:34Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.10 | 0.334 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.51 | 0.078 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.338 | 0.004 | 0.358 | 19.02 | 0.392 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.062 | 0.004 | 0.082 | 0.16 | 0.089 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.121 | 0.004 | 0.141 | 0.22 | 0.163 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.021 | 0.004 | 0.041 | 0.67 | 0.055 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.187 | 4.752 | 0.038 | 4.976 | 0.04 | 5.391 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.192 | 0.836 | 0.039 | 1.068 | 0.74 | 1.201 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.187 | 5.039 | 0.037 | 5.263 | 0.05 | 5.677 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.191 | 0.910 | 0.038 | 1.140 | 0.24 | 1.261 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.191 | 1.864 | 0.039 | 2.095 | 0.18 | 2.373 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.197 | 0.334 | 0.039 | 0.570 | 0.11 | 0.689 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.438 | 0.078 | 15.070 | 0.05 | 18.791 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.554 | 1.940 | 0.077 | 2.571 | 0.46 | 3.303 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.555 | 15.264 | 0.080 | 15.899 | 0.04 | 18.044 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.554 | 2.118 | 0.078 | 2.754 | 0.25 | 3.935 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.621 | 6.140 | 0.099 | 6.860 | 10.96 | 7.499 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.661 | 1.085 | 0.106 | 1.852 | 25.71 | 2.149 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.264 | 32.720 | 0.440 | 34.429 | 0.13 | 41.055 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.278 | 4.431 | 0.410 | 6.119 | 0.35 | 6.578 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.273 | 34.528 | 0.429 | 36.231 | 0.17 | 40.201 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.290 | 4.935 | 0.444 | 6.665 | 0.33 | 7.376 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.270 | 12.347 | 0.401 | 14.035 | 0.58 | 16.809 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.279 | 1.648 | 0.429 | 3.359 | 0.58 | 4.533 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.151 | 131.168 | 1.372 | 137.710 | 0.06 | 149.683 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.151 | 17.473 | 1.333 | 23.964 | 0.09 | 26.644 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.191 | 138.682 | 1.376 | 145.260 | 0.06 | 147.769 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.148 | 19.317 | 1.343 | 25.812 | 0.22 | 26.695 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.128 | 49.358 | 1.300 | 55.794 | 0.08 | 57.143 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.142 | 6.646 | 1.311 | 13.101 | 0.13 | 14.209 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
