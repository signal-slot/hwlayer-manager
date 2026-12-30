Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T09:29:21Z to 2026-12-30T09:34:02Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 640x360 | 640x360 | opaque | mapped | 0.561 | 14.462 | 0.104 | 15.129 | 0.10 | 16.666 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 0.562 | 1.931 | 0.116 | 2.615 | 0.47 | 2.920 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 0.562 | 15.267 | 0.102 | 15.932 | 0.06 | 16.703 | 16.667 | yes | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 0.563 | 2.072 | 0.138 | 2.774 | 0.31 | 3.027 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 0.562 | 5.478 | 0.106 | 6.147 | 0.13 | 7.126 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 0.565 | 0.712 | 0.132 | 1.412 | 0.52 | 1.584 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 0.872 | 22.631 | 0.215 | 23.720 | 0.15 | 26.528 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 0.875 | 3.026 | 0.237 | 4.141 | 0.33 | 4.367 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 0.874 | 23.893 | 0.223 | 24.991 | 0.16 | 25.974 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 0.881 | 3.267 | 0.278 | 4.430 | 0.23 | 4.756 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 0.873 | 8.588 | 0.211 | 9.673 | 0.18 | 10.479 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 0.880 | 1.121 | 0.257 | 2.263 | 0.54 | 2.867 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.277 | 32.679 | 0.419 | 34.374 | 0.07 | 37.048 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.279 | 4.353 | 0.393 | 6.027 | 0.20 | 6.670 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.266 | 34.521 | 0.438 | 36.224 | 0.22 | 37.358 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.283 | 4.694 | 0.441 | 6.424 | 0.23 | 7.202 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.267 | 12.344 | 0.409 | 14.012 | 0.22 | 14.903 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.281 | 1.635 | 0.395 | 3.313 | 0.60 | 3.982 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 2.348 | 58.369 | 0.811 | 61.533 | 0.09 | 64.064 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 2.345 | 7.770 | 0.746 | 10.857 | 0.39 | 11.510 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 2.344 | 61.581 | 0.812 | 64.738 | 0.14 | 67.538 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 2.353 | 8.461 | 0.777 | 11.597 | 0.25 | 12.359 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 2.332 | 21.986 | 0.770 | 25.090 | 0.10 | 26.065 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 2.344 | 2.959 | 0.717 | 6.021 | 0.34 | 6.943 | 16.667 | yes | yes | n/a | n/a |
| 1600x900 | 1600x900 | opaque | mapped | 3.720 | 91.263 | 1.136 | 96.122 | 0.05 | 97.276 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | opaque | heap | 3.713 | 12.121 | 1.051 | 16.893 | 0.20 | 17.867 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul100 | mapped | 3.717 | 96.248 | 1.141 | 101.098 | 0.07 | 104.720 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul100 | heap | 3.576 | 13.100 | 1.082 | 17.759 | 0.44 | 18.412 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul25 | mapped | 3.689 | 34.378 | 1.077 | 39.141 | 0.09 | 43.441 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul25 | heap | 3.562 | 4.528 | 1.028 | 9.121 | 0.21 | 9.880 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 640x360; opaque heap: 640x360, 800x450, 960x540, 1280x720; premul100 mapped: 640x360; premul100 heap: 640x360, 800x450, 960x540, 1280x720; premul25 mapped: 640x360, 800x450, 960x540; premul25 heap: 640x360, 800x450, 960x540, 1280x720, 1600x900.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
