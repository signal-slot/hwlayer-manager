Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:50:38Z to 2026-12-30T18:54:27Z, paced: gap_us=4000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 960x540 | 960x540 | opaque | mapped | 1.271 | 32.700 | 0.431 | 34.401 | 0.15 | 37.372 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.279 | 4.433 | 0.401 | 6.115 | 0.38 | 6.941 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.271 | 34.481 | 0.441 | 36.182 | 0.19 | 37.350 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.293 | 4.929 | 0.439 | 6.660 | 0.38 | 7.246 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.265 | 12.348 | 0.426 | 14.038 | 0.22 | 14.851 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.284 | 1.645 | 0.418 | 3.345 | 0.25 | 3.746 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.195 | 131.412 | 1.387 | 137.992 | 0.11 | 141.877 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.199 | 17.480 | 1.327 | 24.017 | 0.10 | 26.703 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.193 | 138.622 | 1.391 | 145.242 | 0.15 | 146.599 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.219 | 19.306 | 1.338 | 25.870 | 0.04 | 26.865 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.171 | 49.367 | 1.307 | 55.855 | 0.11 | 57.210 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.212 | 6.654 | 1.295 | 13.159 | 0.08 | 13.973 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=4000: opaque mapped: none; opaque heap: 960x540; premul100 mapped: none; premul100 heap: 960x540; premul25 mapped: 960x540; premul25 heap: 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
