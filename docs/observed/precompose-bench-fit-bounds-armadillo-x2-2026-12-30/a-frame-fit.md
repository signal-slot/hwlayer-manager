Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T09:10:49Z to 2026-12-30T09:22:39Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 2.200 | 10.877 | 0.111 | 13.196 | 0.91 | 14.079 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 2.216 | 2.392 | 0.135 | 4.752 | 0.92 | 5.583 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 2.202 | 11.613 | 0.150 | 13.994 | 0.89 | 14.825 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 2.217 | 2.744 | 0.178 | 5.128 | 0.59 | 5.753 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 2.202 | 9.547 | 0.122 | 11.887 | 0.27 | 13.062 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 2.216 | 0.968 | 0.156 | 3.332 | 1.23 | 3.717 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 4.023 | 19.526 | 0.433 | 24.006 | 0.85 | 24.779 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 4.012 | 4.362 | 0.418 | 8.810 | 0.70 | 9.211 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 4.029 | 20.806 | 0.450 | 25.325 | 0.67 | 26.815 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 4.007 | 5.020 | 0.436 | 9.482 | 0.84 | 9.870 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 4.052 | 16.999 | 0.362 | 21.420 | 0.84 | 22.238 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 4.023 | 1.813 | 0.294 | 6.142 | 1.47 | 6.607 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 6.284 | 30.594 | 0.674 | 37.590 | 0.32 | 38.306 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 6.305 | 6.783 | 0.607 | 13.716 | 0.78 | 14.335 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 6.294 | 32.572 | 0.672 | 39.569 | 0.33 | 40.345 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 6.286 | 7.723 | 0.627 | 14.647 | 1.05 | 15.030 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 6.298 | 26.616 | 0.568 | 33.550 | 0.38 | 34.238 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 6.317 | 2.860 | 0.468 | 9.653 | 1.44 | 10.399 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 9.936 | 47.768 | 0.956 | 58.673 | 0.47 | 59.568 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 9.928 | 10.503 | 0.842 | 21.282 | 1.68 | 22.117 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 9.930 | 50.855 | 0.914 | 61.714 | 0.49 | 64.691 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 9.931 | 11.806 | 0.817 | 22.581 | 1.70 | 23.485 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 9.950 | 41.644 | 0.813 | 52.432 | 0.58 | 53.421 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 9.935 | 4.411 | 0.778 | 15.135 | 2.35 | 15.706 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.423 | 68.778 | 1.177 | 84.400 | 0.60 | 85.281 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.392 | 14.993 | 1.168 | 30.592 | 1.81 | 32.023 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.400 | 73.174 | 1.252 | 88.841 | 0.63 | 91.090 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.374 | 16.986 | 1.128 | 32.528 | 1.80 | 33.432 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.372 | 59.880 | 1.209 | 75.500 | 0.79 | 77.769 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.401 | 6.280 | 1.100 | 21.828 | 3.05 | 22.820 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360; premul25 mapped: 384x216; premul25 heap: 384x216, 512x288, 640x360, 800x450.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
