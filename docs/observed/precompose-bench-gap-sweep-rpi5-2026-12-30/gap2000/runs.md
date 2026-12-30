Table: precompose-bench over 5 runs, observed 2026-12-30T18:45:59Z to 2026-12-30T18:49:39Z, paced: gap_us=2000 (idle sleep before each iteration)

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.269 | 1.264-1.271 | 0.55 | 2.45 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 32.690 | 32.682-32.703 | 0.06 | 63.06 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.428 | 0.410-0.438 | 6.67 | 0.83 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 34.388 | 34.370-34.406 | 0.11 | 66.33 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.278 | 1.277-1.280 | 0.19 | 2.47 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.428 | 4.427-4.430 | 0.08 | 8.54 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.399 | 0.396-0.403 | 1.59 | 0.77 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.104 | 6.100-6.111 | 0.17 | 11.77 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.271 | 1.269-1.278 | 0.69 | 2.45 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 34.490 | 34.481-34.500 | 0.05 | 66.53 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.433 | 0.413-0.450 | 8.62 | 0.83 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 36.192 | 36.179-36.211 | 0.09 | 69.81 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.294 | 1.292-1.297 | 0.34 | 2.50 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.923 | 4.917-4.934 | 0.35 | 9.50 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.439 | 0.435-0.448 | 2.96 | 0.85 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.655 | 6.648-6.677 | 0.44 | 12.84 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 1.268 | 1.260-1.275 | 1.18 | 9.79 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 12.352 | 12.337-12.355 | 0.15 | 95.31 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.390 | 0.384-0.421 | 9.42 | 3.01 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 14.022 | 13.994-14.039 | 0.32 | 108.19 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 1.284 | 1.283-1.284 | 0.12 | 9.91 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 1.645 | 1.641-1.645 | 0.29 | 12.69 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.414 | 0.411-0.417 | 1.39 | 3.20 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 3.340 | 3.340-3.347 | 0.22 | 25.77 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.192 | 5.190-5.201 | 0.21 | 2.50 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 131.431 | 131.374-131.497 | 0.09 | 63.38 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.388 | 1.384-1.400 | 1.20 | 0.67 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 138.016 | 137.966-138.091 | 0.09 | 66.56 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.208 | 5.190-5.209 | 0.36 | 2.51 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 17.484 | 17.479-17.497 | 0.11 | 8.43 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.329 | 1.323-1.336 | 0.99 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 24.020 | 24.009-24.037 | 0.12 | 11.58 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.197 | 5.186-5.200 | 0.28 | 2.51 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 138.644 | 138.494-138.796 | 0.22 | 66.86 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.391 | 1.380-1.397 | 1.18 | 0.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 145.230 | 145.084-145.366 | 0.19 | 70.04 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.219 | 5.211-5.224 | 0.26 | 2.52 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 19.341 | 19.308-19.386 | 0.40 | 9.33 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.335 | 1.335-1.339 | 0.32 | 0.64 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 25.895 | 25.870-25.941 | 0.27 | 12.49 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 5.175 | 5.170-5.175 | 0.10 | 9.98 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 49.367 | 49.360-49.393 | 0.07 | 95.23 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.312 | 1.303-1.318 | 1.10 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 55.848 | 55.841-55.886 | 0.08 | 107.73 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 5.209 | 5.206-5.214 | 0.14 | 10.05 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 6.654 | 6.651-6.675 | 0.36 | 12.84 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.294 | 1.289-1.307 | 1.38 | 2.50 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 13.162 | 13.146-13.180 | 0.26 | 25.39 | n/a | n/a |

Verdict: OK, 5 runs, 48 cases
