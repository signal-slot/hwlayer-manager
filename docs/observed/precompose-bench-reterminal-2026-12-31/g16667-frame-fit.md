Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T04:40:23Z to 2026-12-31T04:52:44Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.031 | n/a | 0.636 | 0.005 | 0.672 | 0.07 | 1.124 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.040 | n/a | 0.089 | 0.006 | 0.135 | 0.85 | 0.303 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.040 | 0.032 | 0.090 | 0.006 | 0.166 | 47.76 | 0.381 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.040 | n/a | 0.682 | 0.006 | 0.728 | 30.11 | 1.209 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.031 | n/a | 0.100 | 0.005 | 0.137 | 0.77 | 0.177 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.040 | 0.034 | 0.100 | 0.006 | 0.179 | 105.81 | 0.430 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.062 | n/a | 0.340 | 0.009 | 0.410 | 33.78 | 0.636 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.042 | n/a | 0.071 | 0.008 | 0.121 | 54.55 | 0.208 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.062 | 0.044 | 0.072 | 0.009 | 0.190 | 50.42 | 0.253 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.530 | n/a | 10.149 | 0.090 | 10.768 | 18.44 | 16.406 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.483 | n/a | 1.426 | 0.093 | 2.007 | 68.97 | 3.979 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 0.482 | 0.508 | 1.416 | 0.093 | 2.511 | 61.22 | 5.030 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.539 | n/a | 10.895 | 0.092 | 11.527 | 17.42 | 15.010 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.476 | n/a | 1.636 | 0.094 | 2.202 | 68.96 | 4.462 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 0.537 | 0.499 | 1.607 | 0.094 | 2.741 | 61.68 | 5.058 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.480 | n/a | 3.945 | 0.094 | 4.523 | 28.24 | 6.525 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.532 | n/a | 0.510 | 0.105 | 1.153 | 69.52 | 2.447 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 0.484 | 0.504 | 0.509 | 0.106 | 1.611 | 5.99 | 3.023 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 1.696 | n/a | 35.787 | 0.543 | 38.044 | 1.05 | 47.969 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 1.706 | n/a | 4.907 | 0.583 | 7.201 | 1.08 | 8.505 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 1.707 | 1.798 | 4.882 | 0.569 | 8.987 | 0.86 | 11.885 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 1.713 | n/a | 38.530 | 0.602 | 40.883 | 1.94 | 47.462 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 1.700 | n/a | 5.884 | 0.569 | 8.153 | 1.69 | 9.718 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 1.719 | 1.804 | 5.890 | 0.592 | 9.973 | 2.42 | 13.289 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 1.682 | n/a | 13.899 | 0.458 | 16.063 | 1.79 | 20.329 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 1.712 | n/a | 2.078 | 0.459 | 4.262 | 1.54 | 6.327 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 1.708 | 1.821 | 2.105 | 0.481 | 6.130 | 27.25 | 8.672 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.169 | n/a | 80.685 | 1.657 | 86.612 | 0.34 | 103.844 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.097 | n/a | 11.127 | 1.315 | 16.558 | 1.07 | 18.872 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 4.199 | 4.115 | 11.107 | 1.342 | 20.706 | 1.41 | 23.514 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 4.188 | n/a | 87.217 | 1.567 | 93.002 | 0.47 | 94.959 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.134 | n/a | 12.931 | 1.312 | 18.362 | 0.50 | 20.680 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 3.999 | 4.129 | 13.042 | 1.384 | 22.536 | 0.74 | 25.096 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.120 | n/a | 31.514 | 1.453 | 37.082 | 0.67 | 39.385 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 4.038 | n/a | 4.339 | 1.270 | 9.664 | 3.00 | 12.081 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 4.141 | 4.090 | 4.361 | 1.237 | 13.919 | 2.49 | 16.342 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 16.407 | n/a | 323.319 | 4.131 | 343.791 | 0.55 | 361.586 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 16.102 | n/a | 44.227 | 3.486 | 63.843 | 2.02 | 67.470 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 16.554 | 16.366 | 43.985 | 3.766 | 80.868 | 1.69 | 83.594 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 16.083 | n/a | 349.291 | 3.961 | 369.257 | 0.35 | 372.420 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 16.077 | n/a | 50.532 | 3.503 | 70.156 | 1.99 | 75.278 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 16.487 | 16.190 | 50.251 | 3.631 | 86.687 | 1.36 | 92.132 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 16.692 | n/a | 126.399 | 4.073 | 147.262 | 1.20 | 149.333 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 16.351 | n/a | 16.289 | 3.640 | 36.368 | 3.03 | 40.614 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 16.521 | 16.526 | 16.237 | 3.798 | 53.129 | 1.21 | 56.098 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; opaque copysrc: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540; premul25 copysrc: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
