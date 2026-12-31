Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T00:00:06Z to 2026-12-31T00:19:21Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.115 | n/a | 0.538 | 0.004 | 0.657 | 0.06 | 0.813 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.115 | n/a | 0.115 | 0.005 | 0.235 | 0.27 | 0.357 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.115 | 0.115 | 0.115 | 0.005 | 0.350 | 0.11 | 0.438 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.115 | n/a | 0.576 | 0.004 | 0.696 | 0.11 | 0.809 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.115 | n/a | 0.127 | 0.005 | 0.247 | 0.10 | 0.345 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.115 | 0.115 | 0.127 | 0.006 | 0.363 | 0.21 | 0.488 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.115 | n/a | 0.475 | 0.004 | 0.594 | 0.04 | 0.740 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.115 | n/a | 0.047 | 0.005 | 0.168 | 0.22 | 0.239 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.115 | 0.115 | 0.048 | 0.005 | 0.283 | 0.04 | 0.392 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 1.767 | n/a | 8.662 | 0.096 | 10.521 | 0.76 | 11.236 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 1.774 | n/a | 1.913 | 0.103 | 3.807 | 0.81 | 4.298 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 1.784 | 1.846 | 1.918 | 0.152 | 5.719 | 0.17 | 6.228 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 1.769 | n/a | 9.258 | 0.122 | 11.149 | 0.31 | 11.948 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 1.785 | n/a | 2.126 | 0.137 | 4.039 | 0.55 | 4.449 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 1.794 | 1.852 | 2.122 | 0.189 | 5.969 | 0.27 | 6.491 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 1.769 | n/a | 7.620 | 0.118 | 9.513 | 0.37 | 10.257 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 1.771 | n/a | 0.750 | 0.118 | 2.665 | 1.23 | 2.981 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 1.791 | 1.838 | 0.759 | 0.172 | 4.594 | 0.99 | 5.058 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 6.369 | n/a | 30.690 | 0.574 | 37.656 | 0.17 | 38.595 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 6.383 | n/a | 6.628 | 0.493 | 13.533 | 1.15 | 14.123 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 6.393 | 6.637 | 6.629 | 0.495 | 20.201 | 0.83 | 20.771 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 6.403 | n/a | 32.684 | 0.573 | 39.675 | 0.12 | 40.275 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 6.401 | n/a | 7.603 | 0.494 | 14.533 | 1.13 | 14.856 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 6.386 | 6.634 | 7.599 | 0.501 | 21.148 | 1.06 | 21.580 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 6.422 | n/a | 26.756 | 0.441 | 33.647 | 0.43 | 34.303 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 6.432 | n/a | 2.810 | 0.333 | 9.583 | 1.93 | 11.972 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 6.439 | 6.649 | 2.793 | 0.370 | 16.279 | 1.38 | 16.721 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.630 | n/a | 69.167 | 1.185 | 84.972 | 0.63 | 86.111 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.635 | n/a | 15.094 | 1.124 | 30.880 | 1.71 | 31.683 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 14.649 | 14.857 | 15.114 | 1.121 | 45.795 | 1.12 | 46.679 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.642 | n/a | 73.680 | 1.258 | 89.590 | 0.66 | 90.598 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.605 | n/a | 17.055 | 1.140 | 32.796 | 1.78 | 33.683 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 14.608 | 14.980 | 16.999 | 1.143 | 47.772 | 1.31 | 48.882 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.636 | n/a | 60.252 | 1.183 | 76.076 | 0.85 | 79.363 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.644 | n/a | 6.319 | 1.097 | 22.069 | 3.00 | 22.955 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 14.669 | 14.979 | 6.312 | 1.105 | 37.086 | 2.07 | 38.181 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 60.041 | n/a | 276.730 | 3.515 | 340.299 | 0.92 | 343.535 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 60.025 | n/a | 59.817 | 3.499 | 123.311 | 1.88 | 124.609 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 60.092 | 59.057 | 59.884 | 3.862 | 183.573 | 1.56 | 187.600 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 60.223 | n/a | 295.078 | 3.918 | 359.268 | 0.98 | 361.053 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 60.187 | n/a | 66.664 | 3.460 | 130.218 | 1.77 | 131.864 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 60.273 | 59.229 | 66.660 | 3.406 | 190.243 | 1.63 | 191.869 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 60.347 | n/a | 240.845 | 3.516 | 304.745 | 0.87 | 309.733 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 60.094 | n/a | 24.354 | 3.872 | 88.549 | 3.01 | 90.353 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 60.268 | 59.199 | 24.342 | 3.422 | 147.943 | 2.22 | 151.283 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120; premul25 copysrc: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
