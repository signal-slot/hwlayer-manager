Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T00:24:10Z to 2026-12-31T00:43:16Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.115 | n/a | 0.538 | 0.004 | 0.657 | 0.02 | 0.849 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.115 | n/a | 0.115 | 0.005 | 0.235 | 0.32 | 0.310 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.115 | 0.115 | 0.115 | 0.005 | 0.351 | 0.07 | 0.422 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.115 | n/a | 0.576 | 0.004 | 0.695 | 0.05 | 0.816 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.115 | n/a | 0.127 | 0.005 | 0.247 | 0.10 | 0.317 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.115 | 0.115 | 0.127 | 0.006 | 0.362 | 0.07 | 0.471 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.115 | n/a | 0.475 | 0.004 | 0.594 | 0.06 | 0.695 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.115 | n/a | 0.048 | 0.005 | 0.168 | 0.37 | 0.233 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.115 | 0.115 | 0.047 | 0.005 | 0.283 | 0.22 | 0.348 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 1.762 | n/a | 8.640 | 0.087 | 10.495 | 0.48 | 11.325 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 1.772 | n/a | 1.905 | 0.100 | 3.783 | 0.90 | 4.284 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 1.778 | 1.837 | 1.902 | 0.142 | 5.668 | 0.66 | 6.231 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 1.766 | n/a | 9.228 | 0.103 | 11.097 | 0.39 | 11.929 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 1.787 | n/a | 2.097 | 0.123 | 4.001 | 0.77 | 4.493 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 1.793 | 1.847 | 2.117 | 0.192 | 5.949 | 0.68 | 6.451 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 1.764 | n/a | 7.598 | 0.106 | 9.475 | 0.42 | 10.370 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 1.767 | n/a | 0.742 | 0.112 | 2.638 | 0.40 | 3.091 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 1.792 | 1.835 | 0.758 | 0.169 | 4.564 | 1.27 | 5.047 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 6.315 | n/a | 30.670 | 0.575 | 37.602 | 0.18 | 38.256 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 6.321 | n/a | 6.617 | 0.488 | 13.454 | 1.06 | 14.076 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 6.317 | 6.629 | 6.607 | 0.487 | 20.071 | 0.85 | 20.952 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 6.318 | n/a | 32.661 | 0.573 | 39.618 | 0.26 | 40.354 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 6.312 | n/a | 7.586 | 0.482 | 14.427 | 1.16 | 14.848 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 6.325 | 6.612 | 7.583 | 0.483 | 21.026 | 0.65 | 21.722 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 6.322 | n/a | 26.728 | 0.417 | 33.543 | 0.38 | 34.224 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 6.334 | n/a | 2.809 | 0.326 | 9.498 | 2.13 | 10.035 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 6.344 | 6.629 | 2.787 | 0.355 | 16.129 | 1.01 | 16.662 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.577 | n/a | 69.168 | 1.195 | 84.939 | 0.50 | 85.903 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.561 | n/a | 15.055 | 1.111 | 30.794 | 1.61 | 32.485 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 14.538 | 14.820 | 15.045 | 1.106 | 45.586 | 1.25 | 46.648 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.518 | n/a | 73.663 | 1.261 | 89.520 | 0.57 | 90.494 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.524 | n/a | 17.027 | 1.137 | 32.710 | 1.80 | 33.576 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 14.536 | 14.821 | 16.966 | 1.146 | 47.587 | 1.46 | 48.910 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.546 | n/a | 60.276 | 1.171 | 76.009 | 0.74 | 77.538 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.545 | n/a | 6.295 | 1.087 | 21.971 | 3.12 | 22.864 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 14.597 | 14.894 | 6.294 | 1.089 | 36.963 | 1.57 | 37.830 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 58.739 | n/a | 276.223 | 3.484 | 338.387 | 0.83 | 342.132 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 58.641 | n/a | 59.647 | 3.482 | 121.769 | 1.62 | 124.328 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 58.716 | 58.786 | 59.724 | 3.796 | 181.451 | 1.08 | 183.443 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 58.836 | n/a | 294.282 | 3.873 | 356.969 | 0.90 | 363.217 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 58.770 | n/a | 66.543 | 3.429 | 128.619 | 1.66 | 131.137 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 58.747 | 58.972 | 66.526 | 3.368 | 187.927 | 1.08 | 190.279 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 58.767 | n/a | 240.697 | 3.487 | 302.988 | 0.89 | 307.958 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 58.589 | n/a | 24.270 | 3.803 | 86.753 | 2.89 | 89.570 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 58.507 | 58.884 | 24.286 | 3.374 | 145.159 | 1.82 | 148.442 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120; premul25 copysrc: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
