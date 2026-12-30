Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:45:59Z to 2026-12-30T18:49:39Z, paced: gap_us=2000 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 960x540 | 960x540 | opaque | mapped | 1.269 | 32.690 | 0.428 | 34.388 | 0.11 | 36.033 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.278 | 4.428 | 0.399 | 6.104 | 0.17 | 6.685 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.271 | 34.490 | 0.433 | 36.192 | 0.09 | 38.840 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.294 | 4.923 | 0.439 | 6.655 | 0.44 | 7.484 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.268 | 12.352 | 0.390 | 14.022 | 0.32 | 14.905 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.284 | 1.645 | 0.414 | 3.340 | 0.22 | 3.740 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.192 | 131.431 | 1.388 | 138.016 | 0.09 | 139.009 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.208 | 17.484 | 1.329 | 24.020 | 0.12 | 24.950 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.197 | 138.644 | 1.391 | 145.230 | 0.19 | 146.264 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.219 | 19.341 | 1.335 | 25.895 | 0.27 | 28.542 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.175 | 49.367 | 1.312 | 55.848 | 0.08 | 57.492 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.209 | 6.654 | 1.294 | 13.162 | 0.26 | 15.972 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=2000: opaque mapped: none; opaque heap: 960x540; premul100 mapped: none; premul100 heap: 960x540; premul25 mapped: 960x540; premul25 heap: 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
