Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T17:11:52Z to 2026-12-30T17:15:46Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.05 | 0.359 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.003 | 0.055 | 0.47 | 0.069 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.03 | 0.338 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.039 | 0.003 | 0.058 | 0.16 | 0.069 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.004 | 0.117 | 0.19 | 0.141 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.003 | 0.033 | 0.40 | 0.045 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.116 | 0.035 | 4.319 | 0.04 | 4.841 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.168 | 0.557 | 0.034 | 0.758 | 0.12 | 0.799 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | 4.341 | 0.035 | 4.544 | 0.05 | 5.092 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.606 | 0.034 | 0.808 | 0.18 | 0.910 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | 1.562 | 0.036 | 1.766 | 0.16 | 2.295 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.209 | 0.035 | 0.412 | 0.21 | 0.526 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.555 | 14.444 | 0.075 | 15.074 | 0.04 | 15.741 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.940 | 0.074 | 2.569 | 0.57 | 2.716 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | 15.242 | 0.074 | 15.870 | 0.09 | 16.428 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.119 | 0.074 | 2.747 | 2.31 | 3.088 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.557 | 5.472 | 0.082 | 6.108 | 0.17 | 6.809 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.555 | 0.723 | 0.080 | 1.360 | 0.73 | 1.795 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.268 | 32.705 | 0.421 | 34.393 | 0.06 | 35.375 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.271 | 4.431 | 0.396 | 6.099 | 0.23 | 6.371 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.268 | 34.529 | 0.426 | 36.219 | 0.13 | 40.558 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.286 | 4.927 | 0.434 | 6.650 | 0.32 | 7.138 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.266 | 12.358 | 0.381 | 14.013 | 0.26 | 14.962 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.276 | 1.644 | 0.407 | 3.334 | 0.40 | 3.773 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.155 | 131.217 | 1.376 | 137.755 | 0.03 | 143.311 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.153 | 17.513 | 1.323 | 23.992 | 0.31 | 24.999 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.193 | 138.730 | 1.381 | 145.296 | 0.18 | 146.102 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.152 | 19.368 | 1.343 | 25.867 | 0.37 | 26.639 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.141 | 49.372 | 1.300 | 55.814 | 0.04 | 58.656 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.153 | 6.667 | 1.304 | 13.111 | 0.33 | 13.895 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
