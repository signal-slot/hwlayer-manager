Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-30T23:16:55Z to 2026-12-30T23:21:36Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | n/a | 0.258 | 0.003 | 0.277 | 0.04 | 0.320 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | n/a | 0.035 | 0.003 | 0.054 | 0.14 | 0.077 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.016 | 0.010 | 0.035 | 0.004 | 0.065 | 0.06 | 0.078 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | n/a | 0.272 | 0.003 | 0.291 | 0.06 | 0.336 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | n/a | 0.038 | 0.004 | 0.057 | 0.20 | 0.092 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.016 | 0.010 | 0.038 | 0.003 | 0.067 | 0.14 | 0.092 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | n/a | 0.098 | 0.003 | 0.117 | 0.13 | 0.135 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | n/a | 0.013 | 0.003 | 0.032 | 0.17 | 0.041 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.016 | 0.010 | 0.013 | 0.004 | 0.043 | 0.22 | 0.079 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.168 | n/a | 4.112 | 0.034 | 4.313 | 0.04 | 4.858 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | n/a | 0.550 | 0.034 | 0.751 | 0.21 | 0.899 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 0.168 | 0.159 | 0.551 | 0.033 | 0.912 | 0.12 | 1.227 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | n/a | 4.341 | 0.034 | 4.542 | 0.03 | 4.943 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | n/a | 0.588 | 0.033 | 0.789 | 0.17 | 0.961 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 0.168 | 0.159 | 0.589 | 0.034 | 0.950 | 0.08 | 1.021 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | n/a | 1.564 | 0.035 | 1.767 | 0.05 | 2.189 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | n/a | 0.202 | 0.034 | 0.405 | 0.39 | 0.454 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 0.168 | 0.160 | 0.202 | 0.036 | 0.565 | 0.24 | 0.884 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.553 | n/a | 14.432 | 0.074 | 15.060 | 0.01 | 15.681 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | n/a | 1.923 | 0.072 | 2.549 | 0.28 | 2.758 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 0.553 | 0.553 | 1.918 | 0.073 | 3.097 | 0.15 | 3.550 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | n/a | 15.257 | 0.074 | 15.884 | 0.05 | 16.472 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | n/a | 2.075 | 0.073 | 2.699 | 1.09 | 3.281 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 0.553 | 0.554 | 2.056 | 0.075 | 3.238 | 0.70 | 5.980 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.555 | n/a | 5.474 | 0.080 | 6.112 | 0.10 | 6.707 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.555 | n/a | 0.703 | 0.078 | 1.336 | 1.25 | 1.714 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 0.554 | 0.552 | 0.703 | 0.078 | 1.890 | 0.73 | 2.037 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.266 | n/a | 32.679 | 0.409 | 34.359 | 0.14 | 35.791 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.270 | n/a | 4.367 | 0.390 | 6.025 | 0.35 | 6.798 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 1.274 | 1.305 | 4.361 | 0.412 | 7.353 | 0.31 | 8.427 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.259 | n/a | 34.492 | 0.418 | 36.169 | 0.23 | 39.015 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.278 | n/a | 4.703 | 0.441 | 6.424 | 0.45 | 6.959 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 1.276 | 1.282 | 4.711 | 0.461 | 7.732 | 0.34 | 8.688 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.262 | n/a | 12.337 | 0.400 | 13.988 | 0.27 | 15.238 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.272 | n/a | 1.621 | 0.394 | 3.288 | 0.19 | 3.776 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 1.281 | 1.294 | 1.619 | 0.428 | 4.625 | 0.12 | 5.510 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.151 | n/a | 131.206 | 1.369 | 137.724 | 0.08 | 140.331 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.149 | n/a | 17.283 | 1.335 | 23.773 | 0.07 | 24.970 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 5.120 | 5.186 | 17.274 | 1.321 | 28.909 | 0.10 | 30.005 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.120 | n/a | 138.718 | 1.388 | 145.235 | 0.09 | 147.866 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.153 | n/a | 18.857 | 1.353 | 25.366 | 0.19 | 26.220 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 5.143 | 5.124 | 18.792 | 1.341 | 30.397 | 0.11 | 33.044 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.091 | n/a | 49.382 | 1.312 | 55.780 | 0.06 | 56.948 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.099 | n/a | 6.470 | 1.314 | 12.883 | 0.11 | 15.618 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 5.106 | 5.153 | 6.489 | 1.315 | 18.067 | 0.09 | 19.292 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; opaque copysrc: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul100 copysrc: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080; premul25 copysrc: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
