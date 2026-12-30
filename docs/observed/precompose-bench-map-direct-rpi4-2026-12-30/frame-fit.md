Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T10:24:54Z to 2026-12-30T10:55:55Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.030 | 0.607 | 0.005 | 0.642 | 3.18 | 0.752 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.034 | 0.074 | 0.005 | 0.113 | 4.83 | 0.182 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.033 | 0.647 | 0.005 | 0.685 | 3.93 | 0.805 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.034 | 0.083 | 0.005 | 0.122 | 4.16 | 0.190 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.034 | 0.237 | 0.005 | 0.276 | 4.83 | 0.362 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.034 | 0.027 | 0.005 | 0.066 | 9.01 | 0.118 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.457 | 9.706 | 0.089 | 10.258 | 3.63 | 11.499 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.497 | 1.180 | 0.090 | 1.779 | 2.79 | 2.123 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.497 | 10.346 | 0.089 | 10.940 | 3.27 | 12.238 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.497 | 1.333 | 0.090 | 1.913 | 2.57 | 6.025 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.499 | 3.782 | 0.089 | 4.370 | 3.32 | 6.156 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.492 | 0.426 | 0.090 | 1.000 | 4.99 | 1.175 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 1.625 | 34.240 | 0.528 | 36.424 | 0.26 | 38.269 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 1.632 | 4.089 | 0.525 | 6.251 | 0.58 | 7.596 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 1.627 | 36.531 | 0.518 | 38.703 | 0.27 | 41.409 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 1.638 | 4.926 | 0.514 | 7.099 | 1.27 | 8.193 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 1.638 | 13.334 | 0.491 | 15.499 | 0.65 | 17.663 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 1.655 | 1.675 | 0.415 | 3.759 | 1.22 | 5.701 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 3.934 | 77.278 | 1.327 | 82.602 | 0.25 | 89.842 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.008 | 9.268 | 1.186 | 14.507 | 0.58 | 16.790 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 3.938 | 82.362 | 1.310 | 87.622 | 0.06 | 94.509 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.026 | 10.840 | 1.186 | 16.071 | 0.35 | 18.696 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.018 | 30.096 | 1.258 | 35.400 | 0.31 | 40.764 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 4.033 | 3.616 | 1.125 | 8.780 | 0.53 | 11.529 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 16.113 | 308.667 | 3.646 | 328.412 | 0.10 | 336.886 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 16.147 | 36.812 | 3.453 | 56.422 | 0.29 | 61.224 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 16.101 | 329.068 | 3.664 | 348.898 | 0.04 | 359.457 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 16.118 | 42.449 | 3.457 | 61.962 | 0.63 | 68.928 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 16.124 | 120.126 | 3.652 | 139.888 | 0.13 | 148.938 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 16.144 | 13.764 | 3.458 | 33.339 | 0.61 | 37.644 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
