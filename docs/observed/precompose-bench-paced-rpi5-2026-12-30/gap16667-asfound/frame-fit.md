Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T17:16:48Z to 2026-12-30T17:24:15Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.319 | 0.004 | 0.338 | 0.08 | 0.352 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.057 | 0.004 | 0.077 | 0.10 | 0.090 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.338 | 0.004 | 0.358 | 0.05 | 0.388 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.062 | 0.004 | 0.082 | 0.16 | 0.091 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.121 | 0.004 | 0.141 | 0.13 | 0.159 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.022 | 0.004 | 0.041 | 0.27 | 0.054 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.187 | 4.910 | 0.039 | 5.133 | 0.12 | 5.764 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.191 | 0.837 | 0.039 | 1.069 | 0.95 | 1.181 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.186 | 5.192 | 0.039 | 5.425 | 3.73 | 5.900 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.191 | 0.914 | 0.038 | 1.145 | 0.56 | 1.334 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.191 | 1.865 | 0.040 | 2.099 | 0.64 | 2.437 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.197 | 0.334 | 0.039 | 0.570 | 0.33 | 0.679 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.599 | 16.157 | 0.079 | 16.874 | 0.65 | 18.653 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.635 | 2.906 | 0.098 | 3.640 | 2.97 | 4.019 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.600 | 17.117 | 0.080 | 17.817 | 1.07 | 19.605 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.637 | 3.157 | 0.102 | 3.876 | 2.42 | 4.406 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.622 | 6.443 | 0.107 | 7.236 | 3.01 | 8.052 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.664 | 1.086 | 0.109 | 1.860 | 4.72 | 2.113 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.385 | 34.523 | 0.447 | 36.333 | 1.85 | 38.153 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.388 | 6.478 | 0.439 | 8.419 | 5.10 | 9.748 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.368 | 36.216 | 0.439 | 38.010 | 1.53 | 40.075 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.419 | 7.095 | 0.470 | 9.041 | 7.91 | 10.050 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.371 | 14.030 | 0.437 | 15.910 | 1.31 | 17.645 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.475 | 2.420 | 0.451 | 4.407 | 1.97 | 4.862 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 6.040 | 132.154 | 1.374 | 139.521 | 0.38 | 141.906 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 6.073 | 19.578 | 1.333 | 26.903 | 0.30 | 29.685 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 6.000 | 139.649 | 1.375 | 147.077 | 0.25 | 150.961 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.974 | 21.212 | 1.347 | 28.618 | 0.44 | 31.336 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.939 | 50.331 | 1.306 | 57.686 | 0.62 | 59.384 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.786 | 8.472 | 1.314 | 15.714 | 1.69 | 18.126 | 16.667 | yes | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
