Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T01:12:03Z to 2026-12-31T01:40:03Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.174 | n/a | 0.785 | 0.006 | 0.978 | 3.09 | 1.808 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.173 | n/a | 0.132 | 0.006 | 0.311 | 1.79 | 0.872 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.172 | 0.171 | 0.133 | 0.006 | 0.485 | 1.01 | 1.178 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.173 | n/a | 0.847 | 0.007 | 1.034 | 4.26 | 1.804 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.172 | n/a | 0.145 | 0.006 | 0.324 | 0.75 | 0.820 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.172 | 0.171 | 0.147 | 0.006 | 0.497 | 1.07 | 1.201 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.172 | n/a | 0.705 | 0.008 | 0.897 | 2.42 | 1.611 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.171 | n/a | 0.055 | 0.006 | 0.232 | 1.25 | 0.765 | 16.994 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.172 | 0.170 | 0.055 | 0.007 | 0.404 | 6.05 | 1.006 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 2.761 | n/a | 13.362 | 0.313 | 16.429 | 0.65 | 18.400 | 16.994 | yes | no | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 2.777 | n/a | 2.393 | 0.314 | 5.513 | 0.96 | 6.490 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 2.778 | 2.746 | 2.368 | 0.312 | 8.280 | 0.77 | 9.652 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 2.776 | n/a | 14.184 | 0.332 | 17.312 | 0.49 | 19.770 | 16.994 | no | no | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 2.762 | n/a | 2.651 | 0.314 | 5.743 | 1.00 | 7.413 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 2.797 | 2.737 | 2.612 | 0.317 | 8.529 | 1.79 | 11.583 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 2.771 | n/a | 11.753 | 0.308 | 14.958 | 0.65 | 16.904 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 2.748 | n/a | 0.950 | 0.283 | 4.012 | 4.10 | 5.122 | 16.994 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 2.772 | 2.761 | 0.948 | 0.292 | 6.825 | 0.90 | 8.431 | 16.994 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 9.645 | n/a | 45.964 | 0.776 | 56.617 | 0.45 | 59.310 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 9.599 | n/a | 8.164 | 0.841 | 18.734 | 1.71 | 21.721 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | copysrc | 9.649 | 9.672 | 8.294 | 0.785 | 28.651 | 0.79 | 31.332 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 9.640 | n/a | 48.989 | 0.795 | 59.729 | 0.65 | 64.608 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 9.624 | n/a | 9.288 | 0.815 | 19.807 | 1.30 | 21.996 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | copysrc | 9.612 | 9.705 | 9.239 | 0.788 | 29.566 | 1.17 | 32.107 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 9.678 | n/a | 41.138 | 0.792 | 51.623 | 0.95 | 54.330 | 16.994 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 9.714 | n/a | 3.343 | 0.785 | 13.955 | 2.30 | 20.139 | 16.994 | yes | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | copysrc | 9.623 | 9.673 | 3.336 | 0.777 | 23.692 | 1.32 | 26.665 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 21.893 | n/a | 103.373 | 1.619 | 127.003 | 0.64 | 132.018 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 21.881 | n/a | 18.093 | 1.619 | 41.658 | 1.72 | 44.600 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 21.849 | 21.901 | 18.151 | 1.620 | 63.655 | 1.11 | 68.971 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 21.878 | n/a | 110.239 | 1.741 | 134.222 | 0.80 | 138.058 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 21.888 | n/a | 20.420 | 1.656 | 44.032 | 1.69 | 47.176 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 21.909 | 21.811 | 20.416 | 1.645 | 65.838 | 1.28 | 71.475 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 21.891 | n/a | 92.338 | 1.638 | 115.950 | 0.83 | 120.104 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 21.841 | n/a | 7.407 | 1.607 | 30.874 | 2.52 | 36.353 | 16.994 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 21.864 | 21.914 | 7.399 | 1.627 | 52.708 | 1.99 | 56.136 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 87.160 | n/a | 413.480 | 5.312 | 506.190 | 0.66 | 526.070 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 87.146 | n/a | 70.831 | 5.328 | 163.454 | 1.55 | 170.678 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 87.202 | 87.134 | 70.882 | 5.744 | 251.916 | 0.91 | 265.125 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 87.103 | n/a | 440.640 | 5.710 | 533.729 | 0.82 | 555.165 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 86.994 | n/a | 80.024 | 5.346 | 172.645 | 1.26 | 178.704 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 87.164 | 87.371 | 80.038 | 5.272 | 260.650 | 0.90 | 266.721 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 87.162 | n/a | 369.680 | 5.358 | 462.665 | 0.65 | 485.195 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 87.314 | n/a | 29.043 | 5.757 | 122.311 | 2.16 | 129.820 | 16.994 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 87.183 | 87.373 | 29.020 | 5.260 | 209.784 | 1.40 | 215.794 | 16.994 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.994 ms (58.843 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64; premul100 heap: 64x64, 256x256; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 640x360; premul25 copysrc: 64x64, 256x256.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
