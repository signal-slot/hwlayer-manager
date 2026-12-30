Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T09:10:44Z to 2026-12-30T09:25:29Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 640x360 | 640x360 | opaque | mapped | 0.561 | 14.456 | 0.099 | 15.117 | 0.04 | 15.897 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 0.562 | 1.931 | 0.113 | 2.609 | 0.26 | 3.017 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 0.562 | 15.262 | 0.101 | 15.923 | 0.10 | 16.637 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 0.564 | 2.066 | 0.134 | 2.766 | 0.35 | 3.021 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 0.561 | 5.478 | 0.102 | 6.141 | 0.13 | 6.863 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 0.562 | 0.712 | 0.130 | 1.406 | 0.58 | 1.565 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 0.872 | 22.624 | 0.220 | 23.715 | 0.20 | 24.925 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 0.876 | 3.025 | 0.238 | 4.138 | 0.30 | 4.769 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 0.872 | 23.858 | 0.214 | 24.947 | 0.18 | 27.816 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 0.881 | 3.262 | 0.280 | 4.427 | 0.20 | 4.787 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 0.880 | 8.581 | 0.200 | 9.661 | 0.11 | 10.838 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 0.887 | 1.117 | 0.265 | 2.277 | 0.36 | 2.721 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.275 | 32.669 | 0.421 | 34.367 | 0.09 | 35.337 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.280 | 4.363 | 0.393 | 6.033 | 0.22 | 6.735 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.273 | 34.469 | 0.422 | 36.163 | 0.18 | 37.077 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.284 | 4.765 | 0.431 | 6.485 | 0.29 | 7.478 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.264 | 12.349 | 0.393 | 13.999 | 0.24 | 15.026 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.279 | 1.607 | 0.410 | 3.300 | 0.19 | 3.863 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 2.289 | 58.315 | 0.808 | 61.414 | 0.07 | 62.368 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 2.287 | 7.746 | 0.745 | 10.780 | 0.43 | 13.462 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 2.288 | 61.569 | 0.815 | 64.670 | 0.06 | 67.195 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 2.344 | 8.452 | 0.772 | 11.578 | 0.39 | 12.131 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 2.327 | 21.976 | 0.768 | 25.070 | 0.05 | 25.908 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 2.336 | 2.954 | 0.717 | 6.004 | 0.46 | 6.907 | 16.667 | yes | yes | n/a | n/a |
| 1600x900 | 1600x900 | opaque | mapped | 3.712 | 91.157 | 1.134 | 96.020 | 0.04 | 101.013 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | opaque | heap | 3.702 | 12.143 | 1.054 | 16.911 | 0.22 | 18.509 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul100 | mapped | 3.706 | 96.287 | 1.139 | 101.135 | 0.05 | 104.306 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul100 | heap | 3.694 | 13.165 | 1.074 | 17.940 | 0.33 | 18.926 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul25 | mapped | 3.556 | 34.316 | 1.095 | 38.963 | 0.09 | 41.700 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul25 | heap | 3.672 | 4.600 | 1.012 | 9.283 | 0.32 | 10.191 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 640x360; opaque heap: 640x360, 800x450, 960x540, 1280x720; premul100 mapped: 640x360; premul100 heap: 640x360, 800x450, 960x540, 1280x720; premul25 mapped: 640x360, 800x450, 960x540; premul25 heap: 640x360, 800x450, 960x540, 1280x720, 1600x900.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
