Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T21:58:30Z to 2026-12-30T22:03:12Z, paced: gap_us=4000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.07 | 0.333 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.48 | 0.060 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.271 | 0.003 | 0.290 | 15.25 | 0.350 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 42.36 | 0.083 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.116 | 21.22 | 0.147 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.021 | 0.004 | 0.041 | 1.28 | 0.046 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.116 | 0.036 | 4.318 | 0.05 | 5.747 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | 0.557 | 0.035 | 0.759 | 0.31 | 0.921 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.167 | 4.341 | 0.035 | 4.543 | 0.03 | 5.089 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.167 | 0.606 | 0.034 | 0.808 | 0.33 | 0.970 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.167 | 1.563 | 0.036 | 1.767 | 0.14 | 2.069 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.167 | 0.209 | 0.036 | 0.412 | 0.52 | 0.565 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.438 | 0.075 | 15.067 | 0.05 | 16.938 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.941 | 0.075 | 2.570 | 0.13 | 3.032 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.255 | 0.076 | 15.885 | 0.08 | 16.487 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.118 | 0.074 | 2.748 | 0.50 | 3.006 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.471 | 0.086 | 6.113 | 0.11 | 6.628 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.557 | 0.723 | 0.087 | 1.367 | 1.12 | 1.663 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.270 | 32.695 | 0.409 | 34.375 | 0.17 | 37.186 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.276 | 4.424 | 0.399 | 6.098 | 0.43 | 6.549 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.270 | 34.505 | 0.417 | 36.191 | 0.11 | 38.375 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.287 | 4.928 | 0.436 | 6.650 | 0.24 | 9.351 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.268 | 12.344 | 0.384 | 13.999 | 0.15 | 14.911 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.278 | 1.647 | 0.412 | 3.335 | 0.56 | 4.078 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.155 | 131.115 | 1.360 | 137.630 | 0.09 | 142.184 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.149 | 17.475 | 1.327 | 23.961 | 0.45 | 26.668 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.194 | 138.614 | 1.368 | 145.198 | 0.10 | 148.871 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.149 | 19.328 | 1.340 | 25.820 | 0.23 | 26.579 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.126 | 49.357 | 1.296 | 55.787 | 0.12 | 58.620 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.140 | 6.655 | 1.303 | 13.093 | 0.19 | 15.694 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=4000: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
