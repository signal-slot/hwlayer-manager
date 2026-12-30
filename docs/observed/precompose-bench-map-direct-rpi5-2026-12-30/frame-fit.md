Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T10:28:25Z to 2026-12-30T10:50:50Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.05 | 0.323 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.003 | 0.054 | 0.24 | 0.065 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.04 | 0.316 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.038 | 0.003 | 0.057 | 0.23 | 0.076 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.003 | 0.117 | 0.16 | 0.142 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.003 | 0.032 | 0.45 | 0.043 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.114 | 0.035 | 4.317 | 0.02 | 4.785 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.168 | 0.550 | 0.034 | 0.752 | 0.16 | 0.877 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | 4.340 | 0.035 | 4.542 | 0.02 | 5.127 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.588 | 0.034 | 0.789 | 0.10 | 0.949 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | 1.564 | 0.036 | 1.768 | 0.15 | 2.101 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.204 | 0.035 | 0.408 | 0.40 | 0.457 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.438 | 0.075 | 15.068 | 0.05 | 15.641 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.918 | 0.072 | 2.544 | 0.26 | 2.830 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | 15.262 | 0.076 | 15.891 | 0.16 | 16.973 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.055 | 0.072 | 2.680 | 0.22 | 3.026 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.471 | 0.082 | 6.109 | 0.05 | 6.793 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.558 | 0.708 | 0.081 | 1.349 | 0.69 | 1.844 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.269 | 32.671 | 0.423 | 34.339 | 0.20 | 35.723 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.270 | 4.357 | 0.392 | 6.021 | 0.17 | 6.680 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.259 | 34.504 | 0.441 | 36.202 | 0.10 | 39.050 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.284 | 4.767 | 0.433 | 6.484 | 0.18 | 7.056 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.266 | 12.331 | 0.400 | 13.996 | 0.32 | 14.833 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.275 | 1.629 | 0.393 | 3.296 | 0.39 | 3.978 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.117 | 131.311 | 1.389 | 137.822 | 0.02 | 139.637 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.141 | 17.275 | 1.329 | 23.755 | 0.26 | 24.731 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.112 | 138.744 | 1.391 | 145.261 | 0.02 | 148.000 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.113 | 18.815 | 1.344 | 25.275 | 0.38 | 26.140 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.090 | 49.394 | 1.314 | 55.789 | 0.08 | 56.863 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.117 | 6.521 | 1.312 | 12.952 | 0.29 | 13.925 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
