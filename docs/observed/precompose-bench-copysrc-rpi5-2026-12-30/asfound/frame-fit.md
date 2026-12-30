Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-30T23:10:59Z to 2026-12-30T23:15:41Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | n/a | 0.258 | 0.003 | 0.277 | 0.04 | 0.303 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | n/a | 0.035 | 0.003 | 0.054 | 0.14 | 0.080 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.016 | 0.010 | 0.035 | 0.003 | 0.065 | 0.11 | 0.075 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | n/a | 0.272 | 0.003 | 0.291 | 0.03 | 0.316 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | n/a | 0.038 | 0.004 | 0.057 | 0.13 | 0.068 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.016 | 0.010 | 0.038 | 0.003 | 0.067 | 0.16 | 0.091 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | n/a | 0.098 | 0.004 | 0.117 | 0.13 | 0.153 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | n/a | 0.013 | 0.003 | 0.032 | 0.23 | 0.045 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.016 | 0.010 | 0.013 | 0.003 | 0.043 | 0.43 | 0.069 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.168 | n/a | 4.112 | 0.035 | 4.314 | 0.03 | 4.869 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | n/a | 0.550 | 0.034 | 0.751 | 0.13 | 0.782 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 0.168 | 0.160 | 0.551 | 0.034 | 0.912 | 0.15 | 0.970 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | n/a | 4.341 | 0.034 | 4.543 | 0.07 | 5.099 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | n/a | 0.588 | 0.034 | 0.789 | 0.16 | 0.867 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 0.168 | 0.159 | 0.589 | 0.033 | 0.949 | 0.09 | 1.205 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | n/a | 1.563 | 0.035 | 1.766 | 0.13 | 1.861 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | n/a | 0.202 | 0.034 | 0.405 | 0.14 | 0.530 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 0.168 | 0.160 | 0.202 | 0.036 | 0.566 | 0.34 | 0.659 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.553 | n/a | 14.434 | 0.075 | 15.064 | 0.07 | 17.307 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | n/a | 1.919 | 0.073 | 2.547 | 0.83 | 2.806 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 0.553 | 0.552 | 1.917 | 0.073 | 3.097 | 0.24 | 3.238 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | n/a | 15.260 | 0.074 | 15.887 | 0.10 | 16.526 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | n/a | 2.058 | 0.072 | 2.689 | 2.71 | 2.985 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 0.553 | 0.553 | 2.054 | 0.072 | 3.233 | 0.21 | 3.771 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.554 | n/a | 5.473 | 0.077 | 6.103 | 0.14 | 6.510 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.555 | n/a | 0.704 | 0.075 | 1.336 | 2.32 | 1.617 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 0.554 | 0.552 | 0.703 | 0.078 | 1.889 | 0.58 | 2.467 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.266 | n/a | 32.670 | 0.409 | 34.351 | 0.17 | 35.782 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.270 | n/a | 4.366 | 0.395 | 6.035 | 0.40 | 6.294 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 1.272 | 1.305 | 4.367 | 0.410 | 7.355 | 0.20 | 8.291 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.262 | n/a | 34.494 | 0.415 | 36.165 | 0.09 | 37.192 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.276 | n/a | 4.698 | 0.441 | 6.418 | 0.33 | 7.152 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 1.276 | 1.283 | 4.717 | 0.461 | 7.741 | 0.53 | 9.233 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.263 | n/a | 12.335 | 0.379 | 13.978 | 0.33 | 14.847 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.274 | n/a | 1.623 | 0.398 | 3.296 | 0.60 | 3.901 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 1.282 | 1.294 | 1.621 | 0.427 | 4.627 | 0.22 | 5.536 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.150 | n/a | 131.247 | 1.372 | 137.770 | 0.09 | 138.962 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.152 | n/a | 17.282 | 1.331 | 23.770 | 0.11 | 24.819 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 5.120 | 5.185 | 17.270 | 1.321 | 28.902 | 0.14 | 31.609 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.123 | n/a | 138.702 | 1.390 | 145.220 | 0.13 | 147.697 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.152 | n/a | 18.841 | 1.348 | 25.339 | 0.17 | 28.012 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 5.143 | 5.122 | 18.789 | 1.339 | 30.400 | 0.18 | 31.471 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.092 | n/a | 49.383 | 1.318 | 55.786 | 0.12 | 58.573 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.100 | n/a | 6.477 | 1.317 | 12.886 | 0.25 | 13.684 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 5.107 | 5.150 | 6.495 | 1.320 | 18.075 | 0.11 | 19.040 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; opaque copysrc: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul100 copysrc: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080; premul25 copysrc: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
