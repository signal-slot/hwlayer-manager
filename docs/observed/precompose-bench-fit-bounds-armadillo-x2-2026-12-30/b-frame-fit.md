Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T09:25:38Z to 2026-12-30T09:31:55Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 2.216 | 10.934 | 0.158 | 13.312 | 1.02 | 14.124 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 2.222 | 2.408 | 0.157 | 4.790 | 1.62 | 5.253 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 2.218 | 11.652 | 0.171 | 14.047 | 0.35 | 14.845 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 2.220 | 2.770 | 0.185 | 5.170 | 0.81 | 5.665 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 2.226 | 9.588 | 0.149 | 11.941 | 0.74 | 12.719 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 2.224 | 0.975 | 0.162 | 3.377 | 0.97 | 3.801 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 4.038 | 19.585 | 0.440 | 24.085 | 0.28 | 24.958 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 4.048 | 4.338 | 0.412 | 8.800 | 2.06 | 9.480 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 4.030 | 20.841 | 0.437 | 25.326 | 0.28 | 26.045 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 4.044 | 5.040 | 0.432 | 9.526 | 1.64 | 9.935 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 4.054 | 17.041 | 0.346 | 21.447 | 0.22 | 22.096 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 4.047 | 1.814 | 0.294 | 6.177 | 2.14 | 6.719 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 6.339 | 30.615 | 0.658 | 37.668 | 0.58 | 38.442 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 6.410 | 6.778 | 0.620 | 13.803 | 1.88 | 14.258 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 6.331 | 32.587 | 0.659 | 39.633 | 0.54 | 40.241 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 6.422 | 7.763 | 0.612 | 14.792 | 1.62 | 15.185 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 6.353 | 26.649 | 0.549 | 33.626 | 0.59 | 34.319 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 6.436 | 2.848 | 0.524 | 9.820 | 2.16 | 10.259 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 9.997 | 47.779 | 0.902 | 58.688 | 0.21 | 61.494 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 9.990 | 10.522 | 0.844 | 21.359 | 0.35 | 24.555 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 9.998 | 50.855 | 0.914 | 61.766 | 0.23 | 62.416 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 9.978 | 11.898 | 0.874 | 22.745 | 0.22 | 23.202 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 10.044 | 41.637 | 0.835 | 52.547 | 0.32 | 53.636 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 10.001 | 4.419 | 0.767 | 15.205 | 0.13 | 15.613 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.437 | 68.738 | 1.256 | 84.430 | 0.77 | 85.862 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.439 | 15.035 | 1.120 | 30.607 | 2.07 | 31.627 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.447 | 73.185 | 1.240 | 88.870 | 0.78 | 90.529 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.442 | 16.980 | 1.115 | 32.522 | 2.04 | 35.853 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.459 | 59.887 | 1.151 | 75.488 | 0.95 | 76.809 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.450 | 6.300 | 1.072 | 21.833 | 3.02 | 22.823 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360; premul25 mapped: 384x216; premul25 heap: 384x216, 512x288, 640x360, 800x450.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
