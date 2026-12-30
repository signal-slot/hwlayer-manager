Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T21:48:08Z to 2026-12-30T21:52:01Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.04 | 0.330 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.003 | 0.055 | 0.20 | 0.068 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.07 | 0.352 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.039 | 0.004 | 0.058 | 0.06 | 0.094 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.003 | 0.117 | 0.08 | 0.125 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.003 | 0.033 | 0.34 | 0.043 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.114 | 0.035 | 4.316 | 0.06 | 4.997 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.168 | 0.557 | 0.034 | 0.758 | 0.11 | 0.895 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | 4.339 | 0.034 | 4.541 | 0.02 | 5.117 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.606 | 0.034 | 0.807 | 0.13 | 0.993 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | 1.563 | 0.035 | 1.767 | 0.19 | 2.195 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.209 | 0.035 | 0.411 | 0.19 | 0.452 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.439 | 0.074 | 15.068 | 0.03 | 15.718 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.941 | 0.072 | 2.568 | 0.37 | 2.745 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | 15.235 | 0.074 | 15.862 | 0.14 | 16.506 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.125 | 0.072 | 2.753 | 1.19 | 3.068 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.467 | 0.080 | 6.103 | 0.05 | 6.735 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.556 | 0.723 | 0.083 | 1.364 | 0.34 | 1.788 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.264 | 32.693 | 0.425 | 34.382 | 0.24 | 35.380 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.271 | 4.428 | 0.393 | 6.093 | 0.27 | 6.606 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.265 | 34.501 | 0.418 | 36.188 | 0.09 | 37.164 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.283 | 4.916 | 0.432 | 6.634 | 0.50 | 7.271 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.266 | 12.345 | 0.383 | 14.009 | 0.26 | 14.906 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.276 | 1.643 | 0.407 | 3.327 | 0.48 | 3.844 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.150 | 131.176 | 1.366 | 137.692 | 0.11 | 138.886 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.149 | 17.483 | 1.325 | 23.960 | 0.10 | 24.936 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.187 | 138.643 | 1.373 | 145.224 | 0.14 | 146.434 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.146 | 19.325 | 1.337 | 25.809 | 0.21 | 26.813 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.135 | 49.344 | 1.298 | 55.784 | 0.10 | 58.550 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.149 | 6.652 | 1.294 | 13.100 | 0.10 | 15.754 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
