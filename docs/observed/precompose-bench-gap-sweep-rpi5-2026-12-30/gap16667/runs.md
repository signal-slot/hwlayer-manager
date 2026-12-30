Table: precompose-bench over 5 runs, observed 2026-12-30T19:00:42Z to 2026-12-30T19:05:32Z, paced: gap_us=16667 (idle sleep before each iteration)

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.272 | 1.266-1.279 | 1.00 | 2.45 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 32.721 | 32.691-32.728 | 0.11 | 63.12 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.443 | 0.428-0.457 | 6.42 | 0.85 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 34.432 | 34.386-34.447 | 0.18 | 66.42 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.284 | 1.282-1.285 | 0.20 | 2.48 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.434 | 4.426-4.440 | 0.30 | 8.55 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.415 | 0.411-0.421 | 2.52 | 0.80 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.135 | 6.120-6.146 | 0.42 | 11.84 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.275 | 1.271-1.282 | 0.89 | 2.46 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 34.521 | 34.482-34.534 | 0.15 | 66.59 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.446 | 0.433-0.451 | 4.02 | 0.86 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 36.241 | 36.194-36.247 | 0.14 | 69.91 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.297 | 1.293-1.302 | 0.68 | 2.50 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.929 | 4.919-4.943 | 0.49 | 9.51 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.445 | 0.444-0.454 | 2.24 | 0.86 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.670 | 6.657-6.700 | 0.64 | 12.87 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 1.272 | 1.265-1.279 | 1.04 | 9.81 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 12.353 | 12.349-12.361 | 0.09 | 95.32 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.420 | 0.403-0.439 | 8.72 | 3.24 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 14.050 | 14.036-14.075 | 0.28 | 108.41 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 1.287 | 1.284-1.474 | 14.76 | 9.93 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 1.648 | 1.645-2.315 | 40.67 | 12.72 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.429 | 0.417-0.438 | 4.76 | 3.31 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 3.366 | 3.347-4.227 | 26.15 | 25.97 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.194 | 5.193-5.204 | 0.21 | 2.50 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 131.441 | 131.309-131.463 | 0.12 | 63.39 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.392 | 1.384-1.397 | 0.95 | 0.67 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 138.027 | 137.913-138.061 | 0.11 | 66.56 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.207 | 5.196-5.210 | 0.25 | 2.51 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 17.473 | 17.468-17.477 | 0.05 | 8.43 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.339 | 1.325-1.348 | 1.75 | 0.65 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 24.018 | 24.004-24.034 | 0.12 | 11.58 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.195 | 5.191-5.198 | 0.15 | 2.51 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 138.723 | 138.670-138.745 | 0.05 | 66.90 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.392 | 1.386-1.398 | 0.82 | 0.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 145.327 | 145.261-145.339 | 0.05 | 70.08 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.222 | 5.219-5.227 | 0.16 | 2.52 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 19.294 | 19.290-19.310 | 0.11 | 9.30 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.343 | 1.335-1.353 | 1.34 | 0.65 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 25.868 | 25.851-25.878 | 0.10 | 12.47 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 5.177 | 5.174-5.180 | 0.10 | 9.99 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 49.376 | 49.361-49.384 | 0.05 | 95.25 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.311 | 1.307-1.321 | 1.06 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 55.864 | 55.850-55.889 | 0.07 | 107.76 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 5.215 | 5.211-5.218 | 0.15 | 10.06 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 6.650 | 6.642-6.651 | 0.13 | 12.83 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.308 | 1.296-1.310 | 1.06 | 2.52 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 13.166 | 13.154-13.182 | 0.21 | 25.40 | n/a | n/a |

Verdict: OK, 5 runs, 48 cases
