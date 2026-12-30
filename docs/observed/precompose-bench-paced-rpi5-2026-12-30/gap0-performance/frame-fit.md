Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T17:26:11Z to 2026-12-30T17:30:04Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.03 | 0.445 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.003 | 0.055 | 0.20 | 0.070 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.10 | 0.315 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.039 | 0.004 | 0.058 | 0.13 | 0.077 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.004 | 0.117 | 0.25 | 0.142 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.003 | 0.033 | 0.17 | 0.047 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.115 | 0.035 | 4.317 | 0.07 | 4.813 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.167 | 0.557 | 0.034 | 0.758 | 0.13 | 0.790 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | 4.341 | 0.034 | 4.542 | 0.06 | 5.071 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.606 | 0.033 | 0.807 | 0.12 | 0.883 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | 1.564 | 0.034 | 1.766 | 0.12 | 2.363 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.209 | 0.035 | 0.411 | 0.08 | 0.474 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.555 | 14.441 | 0.074 | 15.071 | 0.04 | 15.885 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.942 | 0.073 | 2.569 | 0.37 | 2.840 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.554 | 15.239 | 0.075 | 15.866 | 0.09 | 16.473 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.121 | 0.076 | 2.754 | 1.31 | 3.362 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.470 | 0.081 | 6.108 | 0.15 | 6.779 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.555 | 0.723 | 0.081 | 1.359 | 0.47 | 1.693 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.268 | 32.686 | 0.403 | 34.363 | 0.12 | 35.329 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.273 | 4.425 | 0.393 | 6.092 | 0.33 | 6.563 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.265 | 34.513 | 0.432 | 36.198 | 0.11 | 37.202 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.282 | 4.918 | 0.428 | 6.634 | 0.16 | 7.423 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.267 | 12.353 | 0.393 | 14.019 | 0.17 | 14.853 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.276 | 1.641 | 0.405 | 3.325 | 0.19 | 3.705 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.151 | 131.161 | 1.369 | 137.685 | 0.05 | 138.773 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.148 | 17.480 | 1.325 | 23.956 | 0.08 | 24.992 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.188 | 138.731 | 1.372 | 145.299 | 0.06 | 147.981 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.147 | 19.300 | 1.339 | 25.791 | 0.38 | 28.446 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.136 | 49.372 | 1.295 | 55.814 | 0.10 | 58.644 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.150 | 6.653 | 1.298 | 13.101 | 0.21 | 14.136 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
