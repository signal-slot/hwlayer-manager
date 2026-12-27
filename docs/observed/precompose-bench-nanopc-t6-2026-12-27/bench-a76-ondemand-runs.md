Table: precompose-bench over 6 runs, observed 2026-12-27T20:44:01Z to 2026-12-27T21:01:32Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 6 | 0.343 | 0.310-0.474 | 47.66 | 83.81 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 6 | 0.004 | 0.003-0.004 | 41.66 | 0.85 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 6 | 0.347 | 0.313-0.478 | 47.40 | 84.73 | n/a | n/a |
| 64x64-opaque-blend+sync | blend+sync | 4096 | 6 | 1.034 | 0.651-1.333 | 65.97 | 252.35 | n/a | n/a |
| 64x64-opaque-heap | heap | 4096 | 6 | 0.038 | 0.038-0.038 | 0.00 | 9.40 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 6 | 0.328 | 0.246-0.330 | 25.86 | 80.14 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.001-0.003 | 70.00 | 0.71 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 6 | 0.331 | 0.246-0.333 | 26.23 | 80.89 | n/a | n/a |
| 64x64-premul100-blend+sync | blend+sync | 4096 | 6 | 1.044 | 0.660-1.048 | 37.16 | 254.88 | n/a | n/a |
| 64x64-premul100-heap | heap | 4096 | 6 | 0.041 | 0.041-0.041 | 0.71 | 10.08 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 6 | 0.137 | 0.094-0.166 | 52.55 | 133.87 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 6 | 0.003 | 0.001-0.004 | 109.98 | 2.85 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 6 | 0.140 | 0.095-0.171 | 53.96 | 136.71 | n/a | n/a |
| 64x64-premul25-blend+sync | blend+sync | 1024 | 6 | 0.317 | 0.199-0.405 | 65.01 | 309.31 | n/a | n/a |
| 64x64-premul25-heap | heap | 1024 | 6 | 0.015 | 0.015-0.015 | 0.01 | 14.24 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 6 | 4.994 | 3.705-5.946 | 44.87 | 76.20 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 6 | 0.059 | 0.022-0.084 | 105.71 | 0.90 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 6 | 5.055 | 3.726-6.030 | 45.58 | 77.13 | n/a | n/a |
| 256x256-opaque-blend+sync | blend+sync | 65536 | 6 | 16.353 | 10.384-16.389 | 36.72 | 249.53 | n/a | n/a |
| 256x256-opaque-heap | heap | 65536 | 6 | 0.606 | 0.605-0.608 | 0.53 | 9.25 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 6 | 5.238 | 5.218-5.247 | 0.55 | 79.93 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 6 | 0.057 | 0.057-0.059 | 3.60 | 0.87 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 6 | 5.298 | 5.275-5.304 | 0.55 | 80.84 | n/a | n/a |
| 256x256-premul100-blend+sync | blend+sync | 65536 | 6 | 16.558 | 16.519-16.638 | 0.72 | 252.65 | n/a | n/a |
| 256x256-premul100-heap | heap | 65536 | 6 | 0.650 | 0.649-0.654 | 0.72 | 9.92 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 6 | 2.171 | 2.161-2.184 | 1.07 | 132.50 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 6 | 0.060 | 0.060-0.062 | 3.86 | 3.68 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 6 | 2.232 | 2.221-2.245 | 1.06 | 136.21 | n/a | n/a |
| 256x256-premul25-blend+sync | blend+sync | 16384 | 6 | 5.023 | 4.991-6.380 | 27.66 | 306.59 | n/a | n/a |
| 256x256-premul25-heap | heap | 16384 | 6 | 0.226 | 0.226-0.226 | 0.26 | 13.80 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 6 | 17.519 | 17.471-17.639 | 0.96 | 76.04 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 6 | 0.199 | 0.196-0.204 | 3.96 | 0.86 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 6 | 17.722 | 17.671-17.834 | 0.92 | 76.92 | n/a | n/a |
| 1920x120-opaque-blend+sync | blend+sync | 230400 | 6 | 61.470 | 61.336-61.780 | 0.72 | 266.80 | n/a | n/a |
| 1920x120-opaque-heap | heap | 230400 | 6 | 2.105 | 2.104-2.107 | 0.17 | 9.14 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 6 | 18.403 | 18.376-18.457 | 0.44 | 79.87 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 6 | 0.198 | 0.197-0.200 | 1.62 | 0.86 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 6 | 18.603 | 18.571-18.661 | 0.48 | 80.74 | n/a | n/a |
| 1920x120-premul100-blend+sync | blend+sync | 230400 | 6 | 62.027 | 61.927-62.226 | 0.48 | 269.21 | n/a | n/a |
| 1920x120-premul100-heap | heap | 230400 | 6 | 2.275 | 2.273-2.281 | 0.35 | 9.88 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 6 | 7.609 | 7.594-7.646 | 0.69 | 132.10 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 6 | 0.216 | 0.214-0.218 | 1.75 | 3.76 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 6 | 7.825 | 7.809-7.861 | 0.66 | 135.84 | n/a | n/a |
| 1920x120-premul25-blend+sync | blend+sync | 57600 | 6 | 18.548 | 18.467-18.689 | 1.20 | 322.01 | n/a | n/a |
| 1920x120-premul25-heap | heap | 57600 | 6 | 0.782 | 0.782-0.784 | 0.34 | 13.58 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 6 | 158.505 | 157.545-165.483 | 5.01 | 76.44 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 6 | 2.164 | 2.146-2.187 | 1.86 | 1.04 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 6 | 161.157 | 159.694-168.630 | 5.54 | 77.72 | n/a | n/a |
| 1920x1080-opaque-blend+sync | blend+sync | 2073600 | 6 | 590.827 | 590.327-593.517 | 0.54 | 284.93 | n/a | n/a |
| 1920x1080-opaque-heap | heap | 2073600 | 6 | 18.993 | 18.982-19.007 | 0.14 | 9.16 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 6 | 169.798 | 169.017-174.315 | 3.12 | 81.89 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 6 | 2.162 | 2.140-2.169 | 1.35 | 1.04 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 6 | 172.213 | 171.173-176.516 | 3.10 | 83.05 | n/a | n/a |
| 1920x1080-premul100-blend+sync | blend+sync | 2073600 | 6 | 596.796 | 595.966-598.313 | 0.39 | 287.81 | n/a | n/a |
| 1920x1080-premul100-heap | heap | 2073600 | 6 | 20.849 | 20.806-21.021 | 1.04 | 10.05 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 6 | 69.041 | 68.919-69.236 | 0.46 | 133.18 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 6 | 2.091 | 2.079-2.098 | 0.91 | 4.03 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 6 | 71.138 | 70.998-71.351 | 0.50 | 137.23 | n/a | n/a |
| 1920x1080-premul25-blend+sync | blend+sync | 518400 | 6 | 168.487 | 166.299-174.416 | 4.82 | 325.01 | n/a | n/a |
| 1920x1080-premul25-heap | heap | 518400 | 6 | 7.157 | 7.062-7.174 | 1.55 | 13.81 | n/a | n/a |

Verdict: OK, 6 runs, 60 cases
