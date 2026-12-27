Table: precompose-bench over 6 runs, observed 2026-12-27T21:30:50Z to 2026-12-27T21:49:20Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 6 | 0.447 | 0.445-0.448 | 0.78 | 109.12 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.00 | 0.64 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 6 | 0.450 | 0.447-0.451 | 0.71 | 109.76 | n/a | n/a |
| 64x64-opaque-blend+sync | blend+sync | 4096 | 6 | 0.841 | 0.831-0.850 | 2.32 | 205.35 | n/a | n/a |
| 64x64-opaque-heap | heap | 4096 | 6 | 0.099 | 0.099-0.099 | 0.00 | 24.21 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 6 | 0.479 | 0.477-0.481 | 0.73 | 116.99 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.00 | 0.64 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 6 | 0.482 | 0.480-0.483 | 0.73 | 117.63 | n/a | n/a |
| 64x64-premul100-blend+sync | blend+sync | 4096 | 6 | 0.872 | 0.866-0.881 | 1.71 | 212.94 | n/a | n/a |
| 64x64-premul100-heap | heap | 4096 | 6 | 0.109 | 0.109-0.109 | 0.27 | 26.63 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 6 | 0.391 | 0.389-0.392 | 0.67 | 381.80 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 6 | 0.003 | 0.003-0.003 | 0.00 | 2.56 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 6 | 0.394 | 0.392-0.395 | 0.67 | 384.36 | n/a | n/a |
| 64x64-premul25-blend+sync | blend+sync | 1024 | 6 | 0.490 | 0.488-0.500 | 2.38 | 478.50 | n/a | n/a |
| 64x64-premul25-heap | heap | 1024 | 6 | 0.038 | 0.038-0.038 | 0.00 | 37.03 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 6 | 7.172 | 7.165-7.180 | 0.21 | 109.44 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 6 | 0.063 | 0.062-0.063 | 0.47 | 0.96 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 6 | 7.235 | 7.228-7.243 | 0.21 | 110.40 | n/a | n/a |
| 256x256-opaque-blend+sync | blend+sync | 65536 | 6 | 13.363 | 13.322-13.426 | 0.77 | 203.91 | n/a | n/a |
| 256x256-opaque-heap | heap | 65536 | 6 | 1.576 | 1.573-1.581 | 0.54 | 24.05 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 6 | 7.676 | 7.665-7.683 | 0.24 | 117.13 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 6 | 0.063 | 0.063-0.063 | 0.93 | 0.96 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 6 | 7.739 | 7.728-7.748 | 0.27 | 118.09 | n/a | n/a |
| 256x256-premul100-blend+sync | blend+sync | 65536 | 6 | 13.907 | 13.869-14.005 | 0.98 | 212.20 | n/a | n/a |
| 256x256-premul100-heap | heap | 65536 | 6 | 1.723 | 1.717-1.724 | 0.42 | 26.29 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 6 | 6.264 | 6.258-6.268 | 0.16 | 382.32 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 6 | 0.061 | 0.061-0.064 | 4.30 | 3.73 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 6 | 6.326 | 6.323-6.338 | 0.24 | 386.13 | n/a | n/a |
| 256x256-premul25-blend+sync | blend+sync | 16384 | 6 | 7.819 | 7.805-7.842 | 0.47 | 477.21 | n/a | n/a |
| 256x256-premul25-heap | heap | 16384 | 6 | 0.592 | 0.592-0.602 | 1.67 | 36.15 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 6 | 25.122 | 25.114-25.129 | 0.06 | 109.04 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 6 | 0.124 | 0.124-0.125 | 0.47 | 0.54 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 6 | 25.249 | 25.242-25.256 | 0.06 | 109.59 | n/a | n/a |
| 1920x120-opaque-blend+sync | blend+sync | 230400 | 6 | 47.125 | 46.819-47.499 | 1.44 | 204.54 | n/a | n/a |
| 1920x120-opaque-heap | heap | 230400 | 6 | 5.458 | 5.454-5.461 | 0.12 | 23.69 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 6 | 26.853 | 26.846-26.874 | 0.10 | 116.55 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 6 | 0.124 | 0.124-0.125 | 0.94 | 0.54 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 6 | 26.980 | 26.971-27.003 | 0.12 | 117.10 | n/a | n/a |
| 1920x120-premul100-blend+sync | blend+sync | 230400 | 6 | 48.771 | 48.701-49.030 | 0.68 | 211.68 | n/a | n/a |
| 1920x120-premul100-heap | heap | 230400 | 6 | 5.948 | 5.945-5.951 | 0.10 | 25.81 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 6 | 21.979 | 21.959-21.994 | 0.16 | 381.58 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 6 | 0.126 | 0.126-0.129 | 2.08 | 2.19 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 6 | 22.107 | 22.086-22.121 | 0.16 | 383.80 | n/a | n/a |
| 1920x120-premul25-blend+sync | blend+sync | 57600 | 6 | 27.456 | 27.249-27.545 | 1.08 | 476.66 | n/a | n/a |
| 1920x120-premul25-heap | heap | 57600 | 6 | 2.053 | 2.052-2.054 | 0.13 | 35.64 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 6 | 226.525 | 226.504-226.536 | 0.01 | 109.24 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 6 | 1.259 | 1.258-1.270 | 0.93 | 0.61 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 6 | 227.796 | 227.770-227.818 | 0.02 | 109.86 | n/a | n/a |
| 1920x1080-opaque-blend+sync | blend+sync | 2073600 | 6 | 425.621 | 424.668-427.358 | 0.63 | 205.26 | n/a | n/a |
| 1920x1080-opaque-heap | heap | 2073600 | 6 | 50.216 | 50.122-50.294 | 0.34 | 24.22 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 6 | 242.263 | 242.222-242.306 | 0.03 | 116.83 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 6 | 1.264 | 1.263-1.268 | 0.44 | 0.61 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 6 | 243.543 | 243.502-243.595 | 0.04 | 117.45 | n/a | n/a |
| 1920x1080-premul100-blend+sync | blend+sync | 2073600 | 6 | 440.841 | 439.815-442.582 | 0.63 | 212.60 | n/a | n/a |
| 1920x1080-premul100-heap | heap | 2073600 | 6 | 54.999 | 54.945-55.119 | 0.32 | 26.52 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 6 | 197.930 | 197.905-197.937 | 0.02 | 381.81 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 6 | 1.261 | 1.254-1.264 | 0.83 | 2.43 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 6 | 199.194 | 199.170-199.206 | 0.02 | 384.25 | n/a | n/a |
| 1920x1080-premul25-blend+sync | blend+sync | 518400 | 6 | 247.648 | 246.761-247.929 | 0.47 | 477.72 | n/a | n/a |
| 1920x1080-premul25-heap | heap | 518400 | 6 | 18.962 | 18.949-18.988 | 0.21 | 36.58 | n/a | n/a |

Verdict: OK, 6 runs, 60 cases
