Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T16:11:20Z to 2026-12-30T16:26:15Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 0.577 | 12.290 | 0.118 | 12.993 | 0.25 | 17.084 | 16.648 | yes | no | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 0.622 | 1.516 | 0.121 | 2.266 | 1.44 | 2.848 | 16.648 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 0.609 | 13.104 | 0.120 | 13.838 | 0.17 | 15.631 | 16.648 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 0.608 | 1.700 | 0.126 | 2.437 | 1.84 | 4.089 | 16.648 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 0.622 | 4.790 | 0.114 | 5.527 | 0.21 | 6.656 | 16.648 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 0.608 | 0.538 | 0.118 | 1.268 | 1.07 | 1.436 | 16.648 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 1.084 | 21.918 | 0.298 | 23.324 | 0.37 | 25.484 | 16.648 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 1.045 | 2.680 | 0.341 | 4.073 | 1.43 | 5.240 | 16.648 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 1.038 | 23.368 | 0.298 | 24.722 | 0.47 | 26.509 | 16.648 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 1.090 | 3.131 | 0.342 | 4.571 | 0.92 | 5.634 | 16.648 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 1.102 | 8.534 | 0.278 | 9.925 | 0.51 | 11.654 | 16.648 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 1.097 | 0.989 | 0.335 | 2.441 | 0.78 | 3.477 | 16.648 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 1.748 | 34.341 | 0.682 | 36.780 | 0.11 | 43.067 | 16.648 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 1.756 | 4.167 | 0.628 | 6.567 | 0.70 | 7.761 | 16.648 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 1.684 | 36.621 | 0.683 | 38.993 | 0.10 | 44.605 | 16.648 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 1.748 | 5.002 | 0.641 | 7.406 | 1.15 | 13.708 | 16.648 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 1.743 | 13.367 | 0.648 | 15.777 | 0.30 | 18.676 | 16.648 | yes | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 1.682 | 1.686 | 0.514 | 3.893 | 0.71 | 5.246 | 16.648 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 2.780 | 53.655 | 1.039 | 57.473 | 0.05 | 66.222 | 16.648 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 2.763 | 6.469 | 0.884 | 10.118 | 0.25 | 11.843 | 16.648 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 2.782 | 57.228 | 1.031 | 61.062 | 0.07 | 65.134 | 16.648 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 2.792 | 7.626 | 0.895 | 11.323 | 0.12 | 17.788 | 16.648 | yes | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 2.787 | 20.949 | 0.984 | 24.731 | 0.11 | 26.928 | 16.648 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 2.792 | 2.596 | 0.825 | 6.215 | 0.23 | 8.817 | 16.648 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.037 | 77.227 | 1.330 | 82.627 | 0.08 | 88.761 | 16.648 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.007 | 9.268 | 1.182 | 14.478 | 0.16 | 16.485 | 16.648 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 4.009 | 82.389 | 1.351 | 87.743 | 0.12 | 94.771 | 16.648 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.018 | 10.959 | 1.186 | 16.177 | 0.38 | 18.778 | 16.648 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.002 | 30.107 | 1.263 | 35.399 | 0.13 | 41.923 | 16.648 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 3.932 | 3.634 | 1.123 | 8.706 | 0.50 | 11.219 | 16.648 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 7.210 | 137.214 | 2.047 | 146.502 | 0.05 | 154.568 | 16.648 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 7.195 | 16.458 | 1.875 | 25.564 | 0.58 | 27.931 | 16.648 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 7.198 | 146.372 | 2.031 | 155.603 | 0.02 | 169.015 | 16.648 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 7.152 | 19.051 | 1.874 | 28.085 | 0.34 | 31.054 | 16.648 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 7.211 | 53.463 | 1.994 | 62.678 | 0.15 | 68.492 | 16.648 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 7.148 | 6.324 | 1.880 | 15.358 | 0.38 | 17.923 | 16.648 | yes | no | n/a | n/a |

Sizes whose median total fits the frame period 16.648 ms (60.069 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360, 800x450, 960x540; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360, 800x450, 960x540; premul25 mapped: 384x216, 512x288, 640x360; premul25 heap: 384x216, 512x288, 640x360, 800x450, 960x540, 1280x720.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.
