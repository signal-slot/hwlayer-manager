Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T22:11:24Z to 2026-12-30T22:18:41Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.004 | 0.276 | 22.63 | 0.350 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 42.01 | 0.093 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.338 | 0.004 | 0.358 | 0.05 | 0.422 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.062 | 0.004 | 0.081 | 0.23 | 0.089 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.121 | 0.004 | 0.141 | 0.12 | 0.172 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.021 | 0.004 | 0.041 | 0.45 | 0.063 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.187 | 4.752 | 0.038 | 4.976 | 0.05 | 5.425 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.191 | 0.835 | 0.039 | 1.067 | 0.54 | 1.221 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.187 | 5.040 | 0.038 | 5.263 | 0.06 | 5.813 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.191 | 0.909 | 0.037 | 1.140 | 0.29 | 1.262 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.191 | 1.864 | 0.039 | 2.095 | 0.09 | 2.211 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.197 | 0.335 | 0.040 | 0.571 | 0.27 | 0.628 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.438 | 0.077 | 15.070 | 0.03 | 18.829 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.554 | 1.942 | 0.077 | 2.574 | 0.19 | 3.301 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.259 | 0.079 | 15.894 | 0.14 | 18.641 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.555 | 2.122 | 0.082 | 2.761 | 0.19 | 3.751 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.628 | 6.152 | 0.100 | 6.889 | 2.43 | 7.543 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.661 | 1.085 | 0.106 | 1.853 | 25.36 | 2.089 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.273 | 32.703 | 0.422 | 34.393 | 0.28 | 39.615 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.279 | 4.431 | 0.409 | 6.122 | 0.28 | 6.471 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.265 | 34.531 | 0.439 | 36.233 | 0.19 | 39.796 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.291 | 4.928 | 0.443 | 6.661 | 0.12 | 8.283 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.271 | 12.358 | 0.413 | 14.047 | 0.27 | 15.541 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.280 | 1.646 | 0.429 | 3.361 | 1.07 | 4.514 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.156 | 131.149 | 1.367 | 137.669 | 0.09 | 152.034 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.149 | 17.479 | 1.328 | 23.962 | 0.09 | 25.286 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.195 | 138.542 | 1.374 | 145.119 | 0.15 | 150.022 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.148 | 19.315 | 1.341 | 25.808 | 0.18 | 26.521 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.129 | 49.363 | 1.299 | 55.792 | 0.06 | 58.301 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.141 | 6.656 | 1.310 | 13.103 | 0.17 | 14.324 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
