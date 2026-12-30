Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:55:28Z to 2026-12-30T18:59:36Z, paced: gap_us=8000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 960x540 | 960x540 | opaque | mapped | 1.269 | 32.700 | 0.443 | 34.411 | 0.11 | 37.451 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.279 | 4.434 | 0.407 | 6.122 | 0.34 | 6.516 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.273 | 34.499 | 0.435 | 36.205 | 0.07 | 37.255 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.295 | 4.926 | 0.442 | 6.661 | 0.09 | 7.249 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.274 | 12.346 | 0.408 | 14.030 | 0.27 | 14.901 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.285 | 1.645 | 0.426 | 3.357 | 1.00 | 3.761 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.196 | 131.439 | 1.385 | 137.996 | 0.09 | 141.280 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.209 | 17.480 | 1.333 | 24.031 | 0.11 | 24.705 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.196 | 138.590 | 1.388 | 145.189 | 0.18 | 146.082 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.221 | 19.312 | 1.336 | 25.866 | 0.35 | 26.799 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.174 | 49.383 | 1.312 | 55.865 | 0.05 | 56.975 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.213 | 6.654 | 1.302 | 13.168 | 0.05 | 13.913 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=8000: opaque mapped: none; opaque heap: 960x540; premul100 mapped: none; premul100 heap: 960x540; premul25 mapped: 960x540; premul25 heap: 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
