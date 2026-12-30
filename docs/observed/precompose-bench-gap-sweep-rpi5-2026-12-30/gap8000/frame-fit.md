Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T22:04:27Z to 2026-12-30T22:09:58Z, paced: gap_us=8000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.30 | 0.370 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.31 | 0.062 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.272 | 0.003 | 0.290 | 0.10 | 0.393 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 0.13 | 0.068 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.118 | 20.29 | 0.246 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.021 | 0.004 | 0.041 | 0.59 | 0.059 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.182 | 4.608 | 0.037 | 4.828 | 0.06 | 5.554 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.191 | 0.835 | 0.037 | 1.062 | 0.06 | 1.157 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.182 | 4.877 | 0.037 | 5.096 | 0.16 | 5.549 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.191 | 0.909 | 0.036 | 1.136 | 0.05 | 1.222 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.186 | 1.805 | 0.038 | 2.030 | 0.08 | 2.316 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.191 | 0.314 | 0.038 | 0.542 | 0.37 | 0.658 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.439 | 0.078 | 15.071 | 0.04 | 18.542 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.943 | 0.076 | 2.572 | 0.52 | 2.928 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.260 | 0.076 | 15.893 | 0.09 | 18.443 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.124 | 0.078 | 2.755 | 2.50 | 3.198 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.557 | 5.471 | 0.087 | 6.116 | 0.09 | 6.731 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.558 | 0.723 | 0.090 | 1.372 | 1.08 | 1.544 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.272 | 32.703 | 0.428 | 34.397 | 0.10 | 37.804 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.277 | 4.428 | 0.404 | 6.111 | 0.30 | 6.842 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.272 | 34.489 | 0.419 | 36.190 | 0.10 | 38.783 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.290 | 4.933 | 0.439 | 6.659 | 0.25 | 7.547 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.271 | 12.347 | 0.395 | 14.010 | 0.31 | 16.777 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.279 | 1.644 | 0.417 | 3.339 | 0.19 | 3.563 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.156 | 131.121 | 1.365 | 137.636 | 0.08 | 141.645 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.148 | 17.483 | 1.329 | 23.959 | 0.08 | 24.899 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.192 | 138.641 | 1.372 | 145.204 | 0.08 | 151.027 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.147 | 19.323 | 1.341 | 25.817 | 0.20 | 27.529 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.126 | 49.341 | 1.297 | 55.769 | 0.08 | 58.569 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.142 | 6.648 | 1.305 | 13.099 | 0.06 | 13.891 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=8000: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
