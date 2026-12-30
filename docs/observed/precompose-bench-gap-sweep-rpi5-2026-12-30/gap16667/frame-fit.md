Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T19:00:42Z to 2026-12-30T19:05:32Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 960x540 | 960x540 | opaque | mapped | 1.272 | 32.721 | 0.443 | 34.432 | 0.18 | 37.479 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.284 | 4.434 | 0.415 | 6.135 | 0.42 | 7.726 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.275 | 34.521 | 0.446 | 36.241 | 0.14 | 39.556 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.297 | 4.929 | 0.445 | 6.670 | 0.64 | 7.477 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.272 | 12.353 | 0.420 | 14.050 | 0.28 | 15.940 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.287 | 1.648 | 0.429 | 3.366 | 26.15 | 4.546 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.194 | 131.441 | 1.392 | 138.027 | 0.11 | 145.229 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.207 | 17.473 | 1.339 | 24.018 | 0.12 | 25.017 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.195 | 138.723 | 1.392 | 145.327 | 0.05 | 148.087 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.222 | 19.294 | 1.343 | 25.868 | 0.10 | 27.341 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.177 | 49.376 | 1.311 | 55.864 | 0.07 | 57.009 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.215 | 6.650 | 1.308 | 13.166 | 0.21 | 13.897 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: none; opaque heap: 960x540; premul100 mapped: none; premul100 heap: 960x540; premul25 mapped: 960x540; premul25 heap: 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
