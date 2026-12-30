Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T10:33:10Z to 2026-12-30T11:35:51Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.173 | 0.793 | 0.006 | 0.975 | 3.04 | 1.764 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.172 | 0.132 | 0.006 | 0.311 | 0.43 | 0.915 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.172 | 0.847 | 0.007 | 1.032 | 1.69 | 1.678 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.171 | 0.146 | 0.006 | 0.323 | 5.81 | 0.814 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.173 | 0.712 | 0.010 | 0.908 | 4.61 | 1.579 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.172 | 0.054 | 0.006 | 0.233 | 1.84 | 0.812 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 2.754 | 13.307 | 0.308 | 16.377 | 0.60 | 18.637 | 16.994 | yes | no | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 2.763 | 2.409 | 0.298 | 5.488 | 1.08 | 7.920 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 2.749 | 14.132 | 0.311 | 17.230 | 0.39 | 19.743 | 16.994 | no | no | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 2.745 | 2.642 | 0.302 | 5.726 | 1.28 | 6.913 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 2.778 | 11.788 | 0.303 | 14.966 | 0.65 | 16.787 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 2.782 | 0.947 | 0.297 | 4.048 | 2.61 | 5.078 | 16.994 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 9.599 | 45.793 | 0.631 | 56.051 | 0.84 | 59.379 | 16.994 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 9.502 | 7.836 | 0.644 | 18.050 | 1.56 | 19.991 | 16.994 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 9.593 | 48.755 | 0.609 | 59.093 | 0.87 | 64.347 | 16.994 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 9.543 | 8.887 | 0.630 | 19.108 | 1.63 | 21.185 | 16.994 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 9.575 | 40.971 | 0.689 | 51.215 | 0.46 | 54.562 | 16.994 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 9.562 | 3.227 | 0.604 | 13.491 | 1.87 | 16.041 | 16.994 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 21.944 | 103.284 | 1.727 | 127.048 | 0.84 | 135.972 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 21.849 | 18.048 | 1.633 | 41.505 | 0.57 | 44.130 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 21.798 | 110.027 | 1.649 | 133.670 | 0.72 | 139.076 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 21.792 | 20.376 | 1.643 | 43.874 | 0.66 | 51.463 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 21.785 | 92.256 | 1.620 | 115.756 | 0.61 | 126.650 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 21.819 | 7.395 | 1.622 | 30.888 | 1.00 | 33.956 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 87.166 | 412.177 | 5.235 | 504.811 | 0.53 | 525.790 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 87.105 | 70.713 | 5.357 | 163.364 | 1.61 | 173.654 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 86.864 | 439.078 | 5.702 | 532.230 | 0.26 | 547.450 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 87.042 | 79.844 | 5.261 | 172.282 | 1.62 | 179.359 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 86.974 | 368.256 | 5.268 | 460.985 | 0.28 | 483.964 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 87.221 | 28.956 | 5.717 | 122.060 | 2.38 | 135.553 | 16.994 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.994 ms (58.843 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256; premul100 mapped: 64x64; premul100 heap: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
