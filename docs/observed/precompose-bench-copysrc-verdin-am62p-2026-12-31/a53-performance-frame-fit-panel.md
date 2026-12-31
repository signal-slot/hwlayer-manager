Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T01:47:03Z to 2026-12-31T02:14:57Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.173 | n/a | 0.786 | 0.006 | 0.964 | 2.12 | 1.642 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.172 | n/a | 0.132 | 0.006 | 0.310 | 0.69 | 0.832 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.172 | 0.171 | 0.133 | 0.007 | 0.486 | 8.57 | 1.114 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.173 | n/a | 0.844 | 0.007 | 1.029 | 3.55 | 1.794 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.171 | n/a | 0.146 | 0.006 | 0.324 | 0.72 | 0.974 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.173 | 0.170 | 0.147 | 0.006 | 0.497 | 3.03 | 1.675 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.172 | n/a | 0.702 | 0.007 | 0.893 | 2.42 | 1.562 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.172 | n/a | 0.055 | 0.006 | 0.233 | 8.41 | 0.715 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.172 | 0.170 | 0.055 | 0.007 | 0.405 | 1.05 | 0.992 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 2.762 | n/a | 13.233 | 0.310 | 16.382 | 0.58 | 18.715 | 16.994 | yes | no | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 2.765 | n/a | 2.408 | 0.300 | 5.505 | 0.90 | 6.773 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 2.756 | 2.755 | 2.355 | 0.311 | 8.216 | 0.80 | 9.522 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 2.782 | n/a | 14.155 | 0.328 | 17.248 | 0.41 | 19.169 | 16.994 | no | no | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 2.771 | n/a | 2.637 | 0.304 | 5.724 | 1.57 | 7.145 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 2.777 | 2.750 | 2.602 | 0.313 | 8.474 | 1.13 | 9.939 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 2.747 | n/a | 11.718 | 0.298 | 14.925 | 0.48 | 17.064 | 16.994 | yes | no | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 2.744 | n/a | 0.937 | 0.283 | 4.009 | 1.17 | 5.172 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 2.775 | 2.753 | 0.948 | 0.292 | 6.803 | 0.94 | 9.516 | 16.994 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 9.668 | n/a | 45.885 | 0.779 | 56.394 | 0.66 | 59.985 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 9.580 | n/a | 8.153 | 0.833 | 18.684 | 0.52 | 21.851 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | copysrc | 9.594 | 9.665 | 8.277 | 0.777 | 28.592 | 0.35 | 32.436 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 9.635 | n/a | 48.866 | 0.773 | 59.489 | 0.28 | 63.253 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 9.590 | n/a | 9.262 | 0.810 | 19.769 | 0.38 | 24.584 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | copysrc | 9.588 | 9.672 | 9.196 | 0.787 | 29.524 | 0.28 | 39.981 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 9.598 | n/a | 41.045 | 0.792 | 51.439 | 0.33 | 55.300 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 9.582 | n/a | 3.335 | 0.756 | 13.807 | 0.65 | 15.666 | 16.994 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | copysrc | 9.589 | 9.631 | 3.322 | 0.776 | 23.664 | 0.18 | 25.989 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 21.856 | n/a | 103.030 | 1.608 | 126.383 | 0.30 | 131.512 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 21.849 | n/a | 18.072 | 1.595 | 41.573 | 0.17 | 44.588 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 21.836 | 21.867 | 18.124 | 1.618 | 63.463 | 0.19 | 73.737 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 21.865 | n/a | 109.982 | 1.713 | 133.649 | 0.38 | 139.760 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 21.798 | n/a | 20.399 | 1.657 | 43.903 | 0.31 | 46.631 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 21.824 | 21.932 | 20.366 | 1.634 | 65.871 | 0.55 | 68.708 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 21.852 | n/a | 92.098 | 1.632 | 115.697 | 0.14 | 123.193 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 21.834 | n/a | 7.383 | 1.580 | 30.829 | 0.51 | 33.384 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 21.900 | 21.893 | 7.360 | 1.600 | 52.742 | 0.98 | 56.620 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 87.042 | n/a | 412.112 | 5.229 | 504.784 | 0.26 | 519.223 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 87.038 | n/a | 70.752 | 5.291 | 163.325 | 0.52 | 170.032 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 87.074 | 87.033 | 70.803 | 5.723 | 250.995 | 0.73 | 263.419 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 87.081 | n/a | 439.436 | 5.718 | 532.904 | 0.33 | 568.892 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 87.149 | n/a | 79.802 | 5.346 | 172.532 | 0.50 | 178.722 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 86.910 | 87.171 | 79.893 | 5.300 | 259.466 | 0.57 | 268.398 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 86.991 | n/a | 368.407 | 5.323 | 461.219 | 0.35 | 480.327 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 86.938 | n/a | 28.957 | 5.726 | 121.803 | 1.11 | 131.591 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 86.911 | 87.013 | 28.965 | 5.245 | 208.365 | 1.33 | 215.906 | 16.994 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.994 ms (58.843 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64; premul100 heap: 64x64, 256x256; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 640x360; premul25 copysrc: 64x64, 256x256.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
