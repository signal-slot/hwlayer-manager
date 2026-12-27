Table: precompose-bench over 5 runs, observed 2026-12-27T19:04:55Z to 2026-12-27T19:22:33Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.538 | 0.538-0.539 | 0.12 | 131.35 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 3.23 | 0.95 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.542 | 0.542-0.543 | 0.12 | 132.33 | n/a | n/a |
| 64x64-opaque-blend+sync | blend+sync | 4096 | 5 | 0.977 | 0.976-0.977 | 0.14 | 238.50 | n/a | n/a |
| 64x64-opaque-heap | heap | 4096 | 5 | 0.115 | 0.115-0.115 | 0.11 | 28.05 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.576 | 0.576-0.576 | 0.02 | 140.69 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 3.12 | 0.98 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.580 | 0.580-0.580 | 0.04 | 141.66 | n/a | n/a |
| 64x64-premul100-blend+sync | blend+sync | 4096 | 5 | 1.013 | 1.013-1.014 | 0.11 | 247.38 | n/a | n/a |
| 64x64-premul100-heap | heap | 4096 | 5 | 0.127 | 0.127-0.127 | 0.10 | 31.07 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.474 | 0.474-0.475 | 0.05 | 463.26 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 6.06 | 4.03 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.479 | 0.478-0.479 | 0.08 | 467.29 | n/a | n/a |
| 64x64-premul25-blend+sync | blend+sync | 1024 | 5 | 0.586 | 0.586-0.586 | 0.09 | 572.03 | n/a | n/a |
| 64x64-premul25-heap | heap | 1024 | 5 | 0.047 | 0.047-0.047 | 0.80 | 45.90 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 8.669 | 8.663-8.670 | 0.09 | 132.28 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.109 | 0.100-0.114 | 13.22 | 1.66 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 8.773 | 8.767-8.784 | 0.20 | 133.87 | n/a | n/a |
| 256x256-opaque-blend+sync | blend+sync | 65536 | 5 | 15.573 | 15.567-15.578 | 0.07 | 237.63 | n/a | n/a |
| 256x256-opaque-heap | heap | 65536 | 5 | 1.875 | 1.869-1.879 | 0.51 | 28.61 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 9.269 | 9.244-9.273 | 0.31 | 141.43 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.136 | 0.105-0.163 | 43.04 | 2.07 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 9.406 | 9.354-9.428 | 0.79 | 143.53 | n/a | n/a |
| 256x256-premul100-blend+sync | blend+sync | 65536 | 5 | 16.155 | 16.152-16.156 | 0.03 | 246.50 | n/a | n/a |
| 256x256-premul100-heap | heap | 65536 | 5 | 2.065 | 2.054-2.077 | 1.10 | 31.51 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 7.598 | 7.596-7.601 | 0.07 | 463.77 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.134 | 0.117-0.141 | 18.47 | 8.18 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 7.731 | 7.709-7.737 | 0.36 | 471.88 | n/a | n/a |
| 256x256-premul25-blend+sync | blend+sync | 16384 | 5 | 9.323 | 9.321-9.324 | 0.03 | 569.01 | n/a | n/a |
| 256x256-premul25-heap | heap | 16384 | 5 | 0.730 | 0.728-0.733 | 0.70 | 44.58 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 5 | 30.540 | 30.530-30.698 | 0.55 | 132.55 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 5 | 0.579 | 0.555-0.614 | 10.21 | 2.51 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 5 | 31.156 | 31.106-31.248 | 0.45 | 135.23 | n/a | n/a |
| 1920x120-opaque-blend+sync | blend+sync | 230400 | 5 | 54.666 | 54.658-54.722 | 0.12 | 237.26 | n/a | n/a |
| 1920x120-opaque-heap | heap | 230400 | 5 | 6.632 | 6.623-6.672 | 0.74 | 28.79 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 5 | 32.566 | 32.516-32.627 | 0.34 | 141.35 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 5 | 0.584 | 0.571-0.607 | 6.14 | 2.54 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 5 | 33.145 | 33.102-33.206 | 0.31 | 143.86 | n/a | n/a |
| 1920x120-premul100-blend+sync | blend+sync | 230400 | 5 | 56.758 | 56.742-56.800 | 0.10 | 246.35 | n/a | n/a |
| 1920x120-premul100-heap | heap | 230400 | 5 | 7.459 | 7.450-7.501 | 0.69 | 32.38 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 5 | 26.705 | 26.693-26.796 | 0.38 | 463.63 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 5 | 0.372 | 0.349-0.415 | 17.66 | 6.45 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 5 | 27.080 | 27.073-27.166 | 0.34 | 470.15 | n/a | n/a |
| 1920x120-premul25-blend+sync | blend+sync | 57600 | 5 | 32.746 | 32.744-32.762 | 0.05 | 568.50 | n/a | n/a |
| 1920x120-premul25-heap | heap | 57600 | 5 | 2.648 | 2.647-2.652 | 0.19 | 45.97 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 5 | 276.425 | 276.015-276.853 | 0.30 | 133.31 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 5 | 4.190 | 3.871-4.554 | 16.30 | 2.02 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 5 | 280.659 | 279.898-281.402 | 0.54 | 135.35 | n/a | n/a |
| 1920x1080-opaque-blend+sync | blend+sync | 2073600 | 5 | 494.718 | 494.412-495.126 | 0.14 | 238.58 | n/a | n/a |
| 1920x1080-opaque-heap | heap | 2073600 | 5 | 59.866 | 59.810-59.996 | 0.31 | 28.87 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 5 | 294.297 | 293.955-294.420 | 0.16 | 141.93 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 5 | 3.486 | 3.479-3.822 | 9.84 | 1.68 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 5 | 297.789 | 297.422-298.237 | 0.27 | 143.61 | n/a | n/a |
| 1920x1080-premul100-blend+sync | blend+sync | 2073600 | 5 | 514.088 | 514.016-514.547 | 0.10 | 247.92 | n/a | n/a |
| 1920x1080-premul100-heap | heap | 2073600 | 5 | 66.615 | 66.581-66.724 | 0.21 | 32.13 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 5 | 240.661 | 240.555-240.971 | 0.17 | 464.24 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 5 | 3.453 | 3.446-3.837 | 11.35 | 6.66 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 5 | 244.184 | 244.127-244.575 | 0.18 | 471.03 | n/a | n/a |
| 1920x1080-premul25-blend+sync | blend+sync | 518400 | 5 | 295.911 | 295.876-295.977 | 0.03 | 570.82 | n/a | n/a |
| 1920x1080-premul25-heap | heap | 518400 | 5 | 24.305 | 24.255-24.348 | 0.38 | 46.88 | n/a | n/a |

Verdict: OK, 5 runs, 60 cases
