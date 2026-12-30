Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:41:34Z to 2026-12-30T18:45:03Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 960x540 | 960x540 | opaque | mapped | 1.266 | 32.685 | 0.438 | 34.383 | 0.15 | 42.728 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.276 | 4.427 | 0.394 | 6.098 | 0.51 | 6.908 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.265 | 34.484 | 0.432 | 36.173 | 0.23 | 39.040 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.289 | 4.918 | 0.435 | 6.642 | 0.54 | 7.485 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.266 | 12.342 | 0.383 | 14.001 | 0.39 | 14.810 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.281 | 1.643 | 0.409 | 3.335 | 0.41 | 4.085 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.200 | 131.404 | 1.383 | 137.985 | 0.10 | 141.170 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.223 | 17.479 | 1.325 | 24.031 | 0.07 | 24.963 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.199 | 138.640 | 1.387 | 145.232 | 0.16 | 147.981 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.224 | 19.339 | 1.339 | 25.912 | 0.31 | 26.809 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.181 | 49.393 | 1.301 | 55.882 | 0.03 | 57.196 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.229 | 6.678 | 1.292 | 13.201 | 0.13 | 14.136 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: none; opaque heap: 960x540; premul100 mapped: none; premul100 heap: 960x540; premul25 mapped: 960x540; premul25 heap: 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
