Table: precompose-bench over 5 runs, observed 2026-12-30T18:50:38Z to 2026-12-30T18:54:27Z, paced: gap_us=4000 (idle sleep before each iteration)

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.271 | 1.268-1.273 | 0.43 | 2.45 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 32.700 | 32.677-32.703 | 0.08 | 63.08 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.431 | 0.412-0.443 | 7.15 | 0.83 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 34.401 | 34.357-34.410 | 0.15 | 66.36 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.279 | 1.275-1.281 | 0.44 | 2.47 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.433 | 4.429-4.442 | 0.29 | 8.55 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.401 | 0.400-0.411 | 2.59 | 0.77 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.115 | 6.106-6.129 | 0.38 | 11.80 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.271 | 1.267-1.277 | 0.83 | 2.45 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 34.481 | 34.459-34.509 | 0.14 | 66.52 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.441 | 0.412-0.444 | 7.34 | 0.85 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 36.182 | 36.148-36.217 | 0.19 | 69.80 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.293 | 1.290-1.296 | 0.46 | 2.49 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.929 | 4.928-4.943 | 0.31 | 9.51 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.439 | 0.436-0.444 | 1.76 | 0.85 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.660 | 6.658-6.683 | 0.38 | 12.85 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 1.265 | 1.261-1.273 | 0.89 | 9.76 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 12.348 | 12.346-12.357 | 0.09 | 95.28 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.426 | 0.395-0.430 | 8.18 | 3.29 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 14.038 | 14.020-14.051 | 0.22 | 108.32 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 1.284 | 1.283-1.285 | 0.21 | 9.91 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 1.645 | 1.644-1.647 | 0.19 | 12.69 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.418 | 0.414-0.420 | 1.47 | 3.23 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 3.345 | 3.344-3.352 | 0.25 | 25.81 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.195 | 5.186-5.203 | 0.33 | 2.51 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 131.412 | 131.332-131.466 | 0.10 | 63.37 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.387 | 1.378-1.394 | 1.13 | 0.67 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 137.992 | 137.904-138.062 | 0.11 | 66.55 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.199 | 5.195-5.209 | 0.26 | 2.51 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 17.480 | 17.467-17.489 | 0.13 | 8.43 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.327 | 1.320-1.327 | 0.56 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 24.017 | 23.995-24.019 | 0.10 | 11.58 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.193 | 5.190-5.196 | 0.12 | 2.50 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 138.622 | 138.541-138.760 | 0.16 | 66.85 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.391 | 1.382-1.396 | 1.02 | 0.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 145.242 | 145.119-145.336 | 0.15 | 70.04 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.219 | 5.217-5.225 | 0.14 | 2.52 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 19.306 | 19.297-19.311 | 0.07 | 9.31 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.338 | 1.329-1.343 | 1.07 | 0.65 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 25.870 | 25.861-25.871 | 0.04 | 12.48 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 5.171 | 5.166-5.174 | 0.16 | 9.98 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 49.367 | 49.349-49.392 | 0.09 | 95.23 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.307 | 1.302-1.313 | 0.87 | 2.52 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 55.855 | 55.816-55.880 | 0.11 | 107.75 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 5.212 | 5.208-5.215 | 0.14 | 10.05 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 6.654 | 6.648-6.657 | 0.14 | 12.84 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.295 | 1.288-1.297 | 0.72 | 2.50 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 13.159 | 13.154-13.165 | 0.08 | 25.38 | n/a | n/a |

Verdict: OK, 5 runs, 48 cases
