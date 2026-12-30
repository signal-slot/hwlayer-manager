Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:30:28Z to 2026-12-30T18:38:21Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 288x162 | 288x162 | opaque | mapped | 1.960 | 9.369 | 0.206 | 11.690 | 3.55 | 13.824 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | opaque | heap | 1.952 | 1.668 | 0.185 | 3.811 | 1.89 | 4.799 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul100 | mapped | 1.949 | 9.998 | 0.206 | 12.310 | 1.74 | 14.413 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul100 | heap | 1.935 | 1.913 | 0.193 | 4.064 | 1.17 | 5.109 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul25 | mapped | 1.933 | 8.280 | 0.195 | 10.501 | 4.04 | 12.572 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul25 | heap | 1.940 | 0.676 | 0.181 | 2.825 | 1.18 | 3.775 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | opaque | mapped | 2.442 | 11.687 | 0.271 | 14.484 | 1.13 | 17.287 | 16.667 | yes | no | n/a | n/a |
| 320x180 | 320x180 | opaque | heap | 2.450 | 2.104 | 0.254 | 4.815 | 1.92 | 6.049 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | premul100 | mapped | 2.466 | 12.432 | 0.268 | 15.211 | 2.99 | 23.689 | 16.667 | yes | no | n/a | n/a |
| 320x180 | 320x180 | premul100 | heap | 2.442 | 2.405 | 0.259 | 5.091 | 2.49 | 6.114 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | premul25 | mapped | 2.451 | 10.296 | 0.251 | 13.169 | 1.97 | 15.284 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | premul25 | heap | 2.438 | 0.832 | 0.237 | 3.527 | 2.33 | 5.737 | 16.667 | yes | yes | n/a | n/a |
| 352x198 | 352x198 | opaque | mapped | 2.931 | 14.095 | 0.311 | 17.384 | 0.33 | 20.059 | 16.667 | no | no | n/a | n/a |
| 352x198 | 352x198 | opaque | heap | 2.943 | 2.547 | 0.288 | 5.798 | 2.92 | 6.948 | 16.667 | yes | yes | n/a | n/a |
| 352x198 | 352x198 | premul100 | mapped | 2.948 | 15.021 | 0.300 | 18.286 | 0.39 | 20.458 | 16.667 | no | no | n/a | n/a |
| 352x198 | 352x198 | premul100 | heap | 2.944 | 2.863 | 0.300 | 6.142 | 1.98 | 7.580 | 16.667 | yes | yes | n/a | n/a |
| 352x198 | 352x198 | premul25 | mapped | 3.025 | 12.298 | 0.292 | 15.841 | 0.58 | 18.935 | 16.667 | yes | no | n/a | n/a |
| 352x198 | 352x198 | premul25 | heap | 2.930 | 1.012 | 0.281 | 4.240 | 1.82 | 5.382 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | mapped | 3.496 | 16.738 | 0.353 | 20.579 | 1.31 | 24.457 | 16.667 | no | no | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 3.475 | 3.002 | 0.342 | 6.860 | 1.60 | 8.227 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 3.499 | 17.817 | 0.362 | 21.626 | 1.25 | 26.349 | 16.667 | no | no | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 3.472 | 3.411 | 0.333 | 7.246 | 2.10 | 9.032 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 3.486 | 14.937 | 0.348 | 18.802 | 1.30 | 21.611 | 16.667 | no | no | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 3.454 | 1.223 | 0.323 | 5.030 | 8.67 | 9.171 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 6.178 | 29.506 | 0.598 | 36.460 | 0.45 | 46.775 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 6.224 | 5.261 | 0.588 | 12.140 | 1.15 | 13.863 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 6.180 | 31.567 | 0.556 | 38.422 | 0.80 | 48.324 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 6.112 | 5.941 | 0.587 | 12.710 | 1.38 | 14.268 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 6.192 | 26.255 | 0.555 | 33.228 | 0.44 | 38.328 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 6.181 | 2.112 | 0.535 | 8.891 | 2.90 | 10.800 | 16.667 | yes | yes | n/a | n/a |
| 576x324 | 576x324 | opaque | mapped | 7.907 | 37.407 | 0.687 | 45.961 | 0.75 | 55.374 | 16.667 | no | no | n/a | n/a |
| 576x324 | 576x324 | opaque | heap | 7.818 | 6.630 | 0.672 | 15.223 | 1.98 | 17.229 | 16.667 | yes | no | n/a | n/a |
| 576x324 | 576x324 | premul100 | mapped | 7.820 | 39.842 | 0.679 | 48.354 | 0.62 | 57.586 | 16.667 | no | no | n/a | n/a |
| 576x324 | 576x324 | premul100 | heap | 7.860 | 7.486 | 0.718 | 16.168 | 1.37 | 18.513 | 16.667 | yes | no | n/a | n/a |
| 576x324 | 576x324 | premul25 | mapped | 7.835 | 33.373 | 0.703 | 41.991 | 0.54 | 47.197 | 16.667 | no | no | n/a | n/a |
| 576x324 | 576x324 | premul25 | heap | 7.773 | 2.707 | 0.656 | 11.193 | 0.84 | 13.701 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 9.661 | 46.045 | 0.805 | 56.735 | 1.02 | 98.102 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 9.628 | 8.145 | 0.812 | 18.752 | 2.13 | 27.348 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 9.692 | 49.102 | 0.829 | 59.811 | 0.47 | 74.778 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 9.662 | 9.240 | 0.804 | 19.819 | 1.36 | 22.203 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 9.618 | 41.118 | 0.820 | 51.609 | 1.15 | 57.933 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 9.670 | 3.327 | 0.792 | 13.852 | 1.21 | 16.158 | 16.667 | yes | yes | n/a | n/a |
| 720x405 | 720x405 | opaque | mapped | 12.320 | 58.437 | 1.008 | 71.862 | 0.39 | 79.843 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | opaque | heap | 12.451 | 10.295 | 1.021 | 23.754 | 1.37 | 33.385 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul100 | mapped | 12.472 | 62.191 | 0.984 | 75.536 | 0.79 | 94.088 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul100 | heap | 12.476 | 11.578 | 1.028 | 25.068 | 0.59 | 27.137 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul25 | mapped | 12.347 | 52.045 | 0.990 | 65.428 | 0.48 | 72.111 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul25 | heap | 12.299 | 4.218 | 1.023 | 17.611 | 1.15 | 20.209 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 288x162, 320x180; opaque heap: 288x162, 320x180, 352x198, 384x216, 512x288, 576x324; premul100 mapped: 288x162, 320x180; premul100 heap: 288x162, 320x180, 352x198, 384x216, 512x288, 576x324; premul25 mapped: 288x162, 320x180, 352x198; premul25 heap: 288x162, 320x180, 352x198, 384x216, 512x288, 576x324, 640x360.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
