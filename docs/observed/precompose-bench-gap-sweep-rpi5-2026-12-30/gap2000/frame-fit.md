Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T21:53:03Z to 2026-12-30T21:57:21Z, paced: gap_us=2000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.015 | 0.258 | 0.003 | 0.276 | 0.05 | 0.294 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.015 | 0.036 | 0.004 | 0.054 | 0.28 | 0.062 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.015 | 0.272 | 0.003 | 0.290 | 0.04 | 0.418 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.015 | 0.039 | 0.004 | 0.057 | 0.16 | 0.062 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.015 | 0.098 | 0.004 | 0.116 | 0.19 | 0.177 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.015 | 0.013 | 0.004 | 0.032 | 0.29 | 0.039 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.115 | 0.035 | 4.317 | 0.02 | 4.906 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | 0.557 | 0.035 | 0.758 | 26.47 | 1.002 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.167 | 4.341 | 0.035 | 4.543 | 0.04 | 5.145 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.167 | 0.606 | 0.034 | 0.808 | 0.19 | 0.969 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.167 | 1.563 | 0.036 | 1.767 | 0.18 | 2.185 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.167 | 0.209 | 0.035 | 0.411 | 16.33 | 0.574 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.553 | 14.436 | 0.074 | 15.065 | 0.02 | 17.528 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.941 | 0.073 | 2.570 | 0.24 | 2.725 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.258 | 0.075 | 15.888 | 0.11 | 16.624 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.120 | 0.077 | 2.760 | 1.07 | 3.009 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.470 | 0.082 | 6.109 | 0.09 | 7.208 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.557 | 0.724 | 0.086 | 1.368 | 1.11 | 1.669 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.272 | 32.695 | 0.411 | 34.382 | 0.16 | 35.346 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.275 | 4.424 | 0.397 | 6.093 | 0.26 | 6.556 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.275 | 34.502 | 0.406 | 36.192 | 0.15 | 37.185 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.287 | 4.922 | 0.435 | 6.637 | 0.28 | 7.332 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.268 | 12.354 | 0.380 | 14.006 | 0.40 | 14.868 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.277 | 1.640 | 0.409 | 3.327 | 0.20 | 3.898 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.153 | 131.101 | 1.368 | 137.629 | 0.04 | 138.897 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.150 | 17.479 | 1.322 | 23.965 | 0.23 | 24.994 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.192 | 138.587 | 1.365 | 145.160 | 0.06 | 149.979 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.150 | 19.309 | 1.338 | 25.795 | 0.31 | 28.504 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.126 | 49.356 | 1.302 | 55.787 | 0.11 | 58.497 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.140 | 6.651 | 1.303 | 13.097 | 0.13 | 13.922 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=2000: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
