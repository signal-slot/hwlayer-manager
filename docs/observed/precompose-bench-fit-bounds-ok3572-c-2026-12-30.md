# precompose-bench on the OK3572-C, largest overlay that fits one frame on an A53 and an A73 core, observed 2026-12-30

`drm-harness precompose-bench` on the Forlinx OK3572-C (RK3572) with overlay sizes between those of
[`precompose-bench-ok3572-c-2026-12-30.md`](precompose-bench-ok3572-c-2026-12-30.md) (not modified): the one-frame paths
`shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each refresh, blend and copy
in one timed iteration, beside the in-place `blend+sync`. One Cortex-A53 core (cpu0) and one Cortex-A73 core (cpu6), 5
runs per set. Plan #504, item `bounds-ok3572`.

- **Set A:** performance governor pinned for the benchmarked core; paths `blend+sync`, `shadow-frame`,
  `shadow-frame-heapsrc`.
- **Set B:** governor as found (`schedutil`); paths `shadow-frame`, `shadow-frame-heapsrc`.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

This is CPU time only. Nothing was committed or displayed, and commit and latch are not included. These are
non-milestone timings of a CPU blend, which is not hardware composition, and this page never counts toward M1, M2 or M3.

Corrected 2026-12-31: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Summary

The frame period is 16.667 ms (HDMI-A-1 1920x1080 at 60 Hz: pixel clock 148500 kHz over 2200 x 1125, observed
2026-12-30). Largest tested size that fits it (fits are inferred from observed times). The result is the same for set A
and set B, and the same by median and by `ns_max`:

| core | kind | `shadow-frame` (mapped): fits / does not | `shadow-frame-heapsrc` (heap): fits / does not |
| --- | --- | --- | --- |
| A53 cpu0 | opaque | 384x216 / 512x288 | 640x360 / 800x450 |
| A53 cpu0 | premul100 | 384x216 / 512x288 | 640x360 / 800x450 |
| A53 cpu0 | premul25 | 384x216 / 512x288 | 800x450 / 960x540 |
| A73 cpu6 | opaque | 384x216 / 512x288 | 960x540 / 1280x720 |
| A73 cpu6 | premul100 | 384x216 / 512x288 | 960x540 / 1280x720 |
| A73 cpu6 | premul25 | 384x216 / 512x288 | 1280x720 / none tested |

- **Little margin at the A73 960x540 bound.** `premul100`, heap source: `ns_max` 16.658 ms in set A and 16.587 ms in
  set B (observed 2026-12-30), 0.009 and 0.080 ms under the period (inferred).
- **In-place `blend+sync` fits only `premul25` 384x216**, on both cores, among all sizes run (inferred).
- **The default governor changed no fit.** Set B / set A of the median total is 0.997 to 1.010 on the A53 and 0.985 to
  1.020 on the A73 (inferred).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `82646a38`; a rebuild of it after the session reproduced the sha256 below | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `988ea7f69dd184c748354a51864033c47a9838c6a91099544352bfb6b21ddd88`, equal on host and board | observed 2026-12-30 |
| Scripts | `precompose-bench-board-run.sh` sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`; `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-fit-bounds-ok3572-c-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) from a `mktemp -d` directory on the board's root file system; it runs the four labels through the runner one after the other. The runner and its sampler were on cpu1. The runner behaved as its README says | observed 2026-12-30 |
| Board / kernel | OK3572-C, factory Buildroot image, Linux 6.12.58; policy0 = cpu0-3 (Cortex-A53), policy4 = cpu4-5 (Cortex-A53), policy6 = cpu6-7 (Cortex-A73) | observed 2026-12-30 |
| Command | `taskset -c <0 or 6> ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes <sizes> --paths <paths>`; sizes 384x216, 512x288, 640x360, 800x450, 960x540, and 1280x720 on cpu6 only; all kinds; 100 iterations (default); exit 0 in all 20 runs, every `.err` file empty | observed 2026-12-30 |
| Output | log header `output=1920x1080 format=XR24`. A DSI panel (1024x600, 56 Hz) was also lit; the bench output is not that size | observed 2026-12-30 |
| Display client | the factory Weston was running before and after every set and was not stopped. It gained 50, 26, 103 and 28 ticks (`utime`+`stime`) over sets A53-A, A53-B, A73-A and A73-B | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

## Conditions

Governor lists are policy0, policy4, policy6. Temperatures are the lowest and highest of the five SoC thermal zones.

| Condition | A53 set A | A53 set B | A73 set A | A73 set B | Tag |
| --- | --- | --- | --- | --- | --- |
| Start and end (UTC) | 07:49:10 to 08:05:45 | 08:05:47 to 08:14:09 | 08:14:11 to 08:39:51 | 08:39:53 to 08:51:06 | observed 2026-12-30 |
| Governor before | `schedutil` x3 | `schedutil` x3 | `schedutil` x3 | `schedutil` x3 | observed 2026-12-30 |
| Governor during | policy0 `performance` | `schedutil` x3 | policy6 `performance` | `schedutil` x3 | observed 2026-12-30 |
| Governor after | `schedutil` x3 | `schedutil` x3 | `schedutil` x3 | `schedutil` x3 | observed 2026-12-30 |
| PIN line | `PIN performance` | not requested | `PIN performance` | not requested | observed 2026-12-30 |
| RESTORE line | `RESTORE schedutil ok` | not pinned | `RESTORE schedutil ok` | not pinned | observed 2026-12-30 |
| Clock before (kHz; policy0, 4, 6) | 2112000, 1608000, 1200000 | 2112000, 1608000, 1200000 | 2112000, 1608000, 1200000 | 1416000, 1608000, 1200000 | observed 2026-12-30 |
| Clock after (kHz; policy0, 4, 6) | 2112000, 1608000, 1200000 | 2112000, 2016000, 1200000 | 2112000, 1608000, 1200000 | 2112000, 1608000, 1200000 | observed 2026-12-30 |
| Clock of the benchmarked core, one sample per second | 990 of 990 at 2112000 | 499 of 499 at 2112000 | 1527 of 1527 at 2208000 | 667 of 668 at 2208000, the first at 1200000 | observed 2026-12-30 |
| Temperature before | 37.9 to 40.7 °C | 40.7 to 43.5 °C | 40.7 to 43.5 °C | 40.7 to 43.5 °C | observed 2026-12-30 |
| Temperature during | 37.9 to 45.3 °C | 40.7 to 45.3 °C | 40.7 to 47.2 °C | 41.6 to 47.2 °C | observed 2026-12-30 |
| Temperature after | 41.6 to 44.4 °C | 40.7 to 44.4 °C | 41.6 to 45.3 °C | 42.5 to 45.3 °C | observed 2026-12-30 |

Left as found: the three governors read `schedutil` as before, Weston still running, the temporary directory removed, no
bench or sampler process left; no package or module installed, no reboot, no boot, DRM or udev setting changed
(observed 2026-12-30).

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`: A53 set A `Verdict: OK, 5 runs, 135 cases`; A53 set B
  `Verdict: OK, 5 runs, 120 cases`; A73 set A `Verdict: OK, 5 runs, 162 cases`; A73 set B
  `Verdict: OK, 5 runs, 144 cases`.
- `scripts/precompose-bench-summary.py`, each run: `Verdict: OK, <N> cases parsed from a well-formed v1 log; timings
  only, not a display result.` with N as above.

## Largest size that fits and smallest that does not

Table 1: bounds of the one-frame blend paths against the frame period 16.667 ms, A53 cpu0, observed 2026-12-30; fits inferred.

| set | kind | source | largest fits, median | smallest does not, median | largest fits, ns_max | smallest does not, ns_max |
|---|---|---|---|---|---|---|
| A | opaque | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| A | opaque | heap | 640x360 | 800x450 | 640x360 | 800x450 |
| A | premul100 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| A | premul100 | heap | 640x360 | 800x450 | 640x360 | 800x450 |
| A | premul25 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| A | premul25 | heap | 800x450 | 960x540 | 800x450 | 960x540 |
| B | opaque | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| B | opaque | heap | 640x360 | 800x450 | 640x360 | 800x450 |
| B | premul100 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| B | premul100 | heap | 640x360 | 800x450 | 640x360 | 800x450 |
| B | premul25 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| B | premul25 | heap | 800x450 | 960x540 | 800x450 | 960x540 |

Table 2: the same, A73 cpu6, observed 2026-12-30; fits inferred.

| set | kind | source | largest fits, median | smallest does not, median | largest fits, ns_max | smallest does not, ns_max |
|---|---|---|---|---|---|---|
| A | opaque | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| A | opaque | heap | 960x540 | 1280x720 | 960x540 | 1280x720 |
| A | premul100 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| A | premul100 | heap | 960x540 | 1280x720 | 960x540 | 1280x720 |
| A | premul25 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| A | premul25 | heap | 1280x720 | none tested | 1280x720 | none tested |
| B | opaque | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| B | opaque | heap | 960x540 | 1280x720 | 960x540 | 1280x720 |
| B | premul100 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| B | premul100 | heap | 960x540 | 1280x720 | 960x540 | 1280x720 |
| B | premul25 | mapped | 384x216 | 512x288 | 384x216 | 512x288 |
| B | premul25 | heap | 1280x720 | none tested | 1280x720 | none tested |

In every row each tested size up to the fitting one fits and each size from the next one does not. Sizes between two
tested ones: not measured.

## One-frame total against in-place blend+sync

Set A, medians of 5 runs; `blend+sync ns_max` is the largest single iteration. "fits" is for `blend+sync`; ratios are
one-frame total over `blend+sync` (inferred).

Table 3: in-place blend+sync and the one-frame shadow blend totals, A53 cpu0 set A, observed 2026-12-30.

| size | kind | blend+sync ms | blend+sync ns_max ms | blend+sync median / max fits | shadow-frame total ms | shadow-frame / blend+sync | shadow-frame-heapsrc total ms | shadow-frame-heapsrc / blend+sync |
|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 24.052 | 25.322 | no / no | 14.321 | 0.595 | 4.571 | 0.190 |
| 384x216 | premul100 | 25.067 | 26.127 | no / no | 15.090 | 0.602 | 4.905 | 0.196 |
| 384x216 | premul25 | 14.713 | 15.326 | yes / yes | 13.401 | 0.911 | 3.492 | 0.237 |
| 512x288 | opaque | 41.944 | 44.458 | no / no | 25.823 | 0.616 | 8.400 | 0.200 |
| 512x288 | premul100 | 44.018 | 45.191 | no / no | 27.233 | 0.619 | 8.927 | 0.203 |
| 512x288 | premul25 | 25.290 | 25.733 | no / no | 24.016 | 0.950 | 6.321 | 0.250 |
| 640x360 | opaque | 65.066 | 67.387 | no / no | 40.451 | 0.622 | 13.184 | 0.203 |
| 640x360 | premul100 | 68.441 | 72.742 | no / no | 42.600 | 0.622 | 13.841 | 0.202 |
| 640x360 | premul25 | 38.988 | 40.087 | no / no | 37.703 | 0.967 | 9.953 | 0.255 |
| 800x450 | opaque | 95.878 | 96.855 | no / no | 63.003 | 0.657 | 20.474 | 0.214 |
| 800x450 | premul100 | 99.861 | 101.143 | no / no | 66.440 | 0.665 | 21.537 | 0.216 |
| 800x450 | premul25 | 59.018 | 59.797 | no / no | 58.808 | 0.996 | 15.566 | 0.264 |
| 960x540 | opaque | 146.734 | 148.080 | no / no | 90.726 | 0.618 | 29.321 | 0.200 |
| 960x540 | premul100 | 151.764 | 152.891 | no / no | 95.545 | 0.630 | 30.863 | 0.203 |
| 960x540 | premul25 | 86.467 | 87.541 | no / no | 84.629 | 0.979 | 22.311 | 0.258 |

Table 4: in-place blend+sync and the one-frame shadow blend totals, A73 cpu6 set A, observed 2026-12-30.

| size | kind | blend+sync ms | blend+sync ns_max ms | blend+sync median / max fits | shadow-frame total ms | shadow-frame / blend+sync | shadow-frame-heapsrc total ms | shadow-frame-heapsrc / blend+sync |
|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 19.802 | 20.697 | no / no | 12.285 | 0.620 | 2.513 | 0.127 |
| 384x216 | premul100 | 21.880 | 22.976 | no / no | 13.400 | 0.612 | 2.705 | 0.124 |
| 384x216 | premul25 | 15.011 | 15.573 | yes / yes | 11.604 | 0.773 | 1.395 | 0.093 |
| 512x288 | opaque | 48.436 | 48.958 | no / no | 22.025 | 0.455 | 4.516 | 0.093 |
| 512x288 | premul100 | 51.378 | 52.061 | no / no | 24.043 | 0.468 | 4.882 | 0.095 |
| 512x288 | premul25 | 28.220 | 29.314 | no / no | 20.691 | 0.733 | 2.494 | 0.088 |
| 640x360 | opaque | 53.040 | 55.045 | no / no | 34.544 | 0.651 | 7.021 | 0.132 |
| 640x360 | premul100 | 58.987 | 61.510 | no / no | 37.366 | 0.633 | 7.374 | 0.125 |
| 640x360 | premul25 | 37.288 | 38.752 | no / no | 32.285 | 0.866 | 3.867 | 0.104 |
| 800x450 | opaque | 92.691 | 94.276 | no / no | 53.631 | 0.579 | 10.789 | 0.116 |
| 800x450 | premul100 | 98.362 | 99.879 | no / no | 57.992 | 0.590 | 11.373 | 0.116 |
| 800x450 | premul25 | 59.957 | 60.943 | no / no | 50.556 | 0.843 | 6.034 | 0.101 |
| 960x540 | opaque | 141.965 | 143.448 | no / no | 77.207 | 0.544 | 15.553 | 0.110 |
| 960x540 | premul100 | 149.467 | 151.707 | no / no | 83.722 | 0.560 | 16.220 | 0.109 |
| 960x540 | premul25 | 87.614 | 88.321 | no / no | 72.542 | 0.828 | 8.618 | 0.098 |
| 1280x720 | opaque | 296.782 | 299.487 | no / no | 137.526 | 0.463 | 27.599 | 0.093 |
| 1280x720 | premul100 | 307.484 | 310.846 | no / no | 148.982 | 0.485 | 28.999 | 0.094 |
| 1280x720 | premul25 | 164.085 | 167.753 | no / no | 129.022 | 0.786 | 14.992 | 0.091 |

- The one-frame total with a mapped source is below `blend+sync` in every case: 0.60 to 1.00 times on the A53 and 0.45
  to 0.87 times on the A73 (inferred). `premul25` gains least (0.91 to 1.00 on the A53).
- With a heap source it is 0.19 to 0.26 times `blend+sync` on the A53 and 0.09 to 0.13 times on the A73 (inferred).
  `blend+sync` here reads a mapped source; an in-place blend from a heap source is not in this run: not measured.
- On the A73 the `opaque` `blend+sync` time per covered pixel is not steady over the sizes: about 239, 328, 230, 257,
  274 and 322 ns from 384x216 to 1280x720 (inferred). The cause was not measured.

## Set B (governor as found) against set A (pinned)

Table 5: one-frame shadow blend totals, set A and set B, A53 cpu0, observed 2026-12-30; ratios and fits inferred.

| size | kind | source | A total ms | B total ms | B / A | A ns_max ms | B ns_max ms | median fits A, B | max fits A, B |
|---|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | mapped | 14.321 | 14.279 | 0.997 | 15.176 | 15.399 | yes, yes | yes, yes |
| 384x216 | opaque | heap | 4.571 | 4.575 | 1.001 | 5.210 | 5.084 | yes, yes | yes, yes |
| 384x216 | premul100 | mapped | 15.090 | 15.067 | 0.998 | 15.980 | 15.780 | yes, yes | yes, yes |
| 384x216 | premul100 | heap | 4.905 | 4.914 | 1.002 | 5.403 | 5.464 | yes, yes | yes, yes |
| 384x216 | premul25 | mapped | 13.401 | 13.416 | 1.001 | 14.014 | 14.566 | yes, yes | yes, yes |
| 384x216 | premul25 | heap | 3.492 | 3.494 | 1.001 | 3.909 | 3.899 | yes, yes | yes, yes |
| 512x288 | opaque | mapped | 25.823 | 25.851 | 1.001 | 28.614 | 26.457 | no, no | no, no |
| 512x288 | opaque | heap | 8.400 | 8.373 | 0.997 | 8.832 | 8.849 | yes, yes | yes, yes |
| 512x288 | premul100 | mapped | 27.233 | 27.205 | 0.999 | 27.850 | 28.068 | no, no | no, no |
| 512x288 | premul100 | heap | 8.927 | 9.004 | 1.009 | 9.414 | 9.386 | yes, yes | yes, yes |
| 512x288 | premul25 | mapped | 24.016 | 24.015 | 1.000 | 24.607 | 24.577 | no, no | no, no |
| 512x288 | premul25 | heap | 6.321 | 6.383 | 1.010 | 6.944 | 6.891 | yes, yes | yes, yes |
| 640x360 | opaque | mapped | 40.451 | 40.464 | 1.000 | 41.292 | 41.213 | no, no | no, no |
| 640x360 | opaque | heap | 13.184 | 13.266 | 1.006 | 13.674 | 13.994 | yes, yes | yes, yes |
| 640x360 | premul100 | mapped | 42.600 | 42.523 | 0.998 | 43.115 | 43.107 | no, no | no, no |
| 640x360 | premul100 | heap | 13.841 | 13.957 | 1.008 | 14.760 | 14.474 | yes, yes | yes, yes |
| 640x360 | premul25 | mapped | 37.703 | 37.678 | 0.999 | 38.250 | 38.368 | no, no | no, no |
| 640x360 | premul25 | heap | 9.953 | 9.988 | 1.004 | 10.429 | 10.531 | yes, yes | yes, yes |
| 800x450 | opaque | mapped | 63.003 | 63.169 | 1.003 | 63.967 | 64.646 | no, no | no, no |
| 800x450 | opaque | heap | 20.474 | 20.480 | 1.000 | 21.108 | 20.989 | no, no | no, no |
| 800x450 | premul100 | mapped | 66.440 | 66.391 | 0.999 | 67.095 | 66.991 | no, no | no, no |
| 800x450 | premul100 | heap | 21.537 | 21.667 | 1.006 | 22.108 | 22.147 | no, no | no, no |
| 800x450 | premul25 | mapped | 58.808 | 58.858 | 1.001 | 60.448 | 59.625 | no, no | no, no |
| 800x450 | premul25 | heap | 15.566 | 15.567 | 1.000 | 16.260 | 16.125 | yes, yes | yes, yes |
| 960x540 | opaque | mapped | 90.726 | 90.787 | 1.001 | 91.677 | 91.815 | no, no | no, no |
| 960x540 | opaque | heap | 29.321 | 29.428 | 1.004 | 29.973 | 29.899 | no, no | no, no |
| 960x540 | premul100 | mapped | 95.545 | 95.538 | 1.000 | 96.150 | 96.259 | no, no | no, no |
| 960x540 | premul100 | heap | 30.863 | 31.046 | 1.006 | 31.657 | 31.725 | no, no | no, no |
| 960x540 | premul25 | mapped | 84.629 | 84.558 | 0.999 | 85.377 | 85.115 | no, no | no, no |
| 960x540 | premul25 | heap | 22.311 | 22.477 | 1.007 | 22.873 | 23.110 | no, no | no, no |

Table 6: the same, A73 cpu6, observed 2026-12-30.

| size | kind | source | A total ms | B total ms | B / A | A ns_max ms | B ns_max ms | median fits A, B | max fits A, B |
|---|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | mapped | 12.285 | 12.245 | 0.997 | 12.726 | 13.379 | yes, yes | yes, yes |
| 384x216 | opaque | heap | 2.513 | 2.516 | 1.001 | 2.616 | 2.656 | yes, yes | yes, yes |
| 384x216 | premul100 | mapped | 13.400 | 13.419 | 1.001 | 13.853 | 13.891 | yes, yes | yes, yes |
| 384x216 | premul100 | heap | 2.705 | 2.711 | 1.002 | 2.916 | 2.813 | yes, yes | yes, yes |
| 384x216 | premul25 | mapped | 11.604 | 11.611 | 1.001 | 12.073 | 12.193 | yes, yes | yes, yes |
| 384x216 | premul25 | heap | 1.395 | 1.398 | 1.002 | 1.491 | 1.517 | yes, yes | yes, yes |
| 512x288 | opaque | mapped | 22.025 | 22.043 | 1.001 | 22.493 | 22.477 | no, no | no, no |
| 512x288 | opaque | heap | 4.516 | 4.530 | 1.003 | 4.732 | 4.698 | yes, yes | yes, yes |
| 512x288 | premul100 | mapped | 24.043 | 24.040 | 1.000 | 24.542 | 24.453 | no, no | no, no |
| 512x288 | premul100 | heap | 4.882 | 4.873 | 0.998 | 5.054 | 5.081 | yes, yes | yes, yes |
| 512x288 | premul25 | mapped | 20.691 | 20.743 | 1.002 | 21.261 | 21.288 | no, no | no, no |
| 512x288 | premul25 | heap | 2.494 | 2.456 | 0.985 | 2.686 | 2.660 | yes, yes | yes, yes |
| 640x360 | opaque | mapped | 34.544 | 34.334 | 0.994 | 35.067 | 34.876 | no, no | no, no |
| 640x360 | opaque | heap | 7.021 | 7.025 | 1.001 | 7.169 | 7.275 | yes, yes | yes, yes |
| 640x360 | premul100 | mapped | 37.366 | 37.310 | 0.998 | 37.920 | 38.187 | no, no | no, no |
| 640x360 | premul100 | heap | 7.374 | 7.378 | 1.001 | 7.715 | 7.948 | yes, yes | yes, yes |
| 640x360 | premul25 | mapped | 32.285 | 32.371 | 1.003 | 33.016 | 32.986 | no, no | no, no |
| 640x360 | premul25 | heap | 3.867 | 3.874 | 1.002 | 4.085 | 4.187 | yes, yes | yes, yes |
| 800x450 | opaque | mapped | 53.631 | 53.631 | 1.000 | 54.438 | 54.681 | no, no | no, no |
| 800x450 | opaque | heap | 10.789 | 10.870 | 1.007 | 11.120 | 11.243 | yes, yes | yes, yes |
| 800x450 | premul100 | mapped | 57.992 | 58.199 | 1.004 | 58.740 | 60.662 | no, no | no, no |
| 800x450 | premul100 | heap | 11.373 | 11.347 | 0.998 | 11.621 | 11.932 | yes, yes | yes, yes |
| 800x450 | premul25 | mapped | 50.556 | 50.537 | 1.000 | 51.217 | 51.435 | no, no | no, no |
| 800x450 | premul25 | heap | 6.034 | 6.098 | 1.011 | 6.401 | 6.523 | yes, yes | yes, yes |
| 960x540 | opaque | mapped | 77.207 | 77.512 | 1.004 | 77.897 | 77.938 | no, no | no, no |
| 960x540 | opaque | heap | 15.553 | 15.580 | 1.002 | 15.986 | 15.947 | yes, yes | yes, yes |
| 960x540 | premul100 | mapped | 83.722 | 83.941 | 1.003 | 85.012 | 84.547 | no, no | no, no |
| 960x540 | premul100 | heap | 16.220 | 16.155 | 0.996 | 16.658 | 16.587 | yes, yes | yes, yes |
| 960x540 | premul25 | mapped | 72.542 | 72.659 | 1.002 | 73.739 | 73.567 | no, no | no, no |
| 960x540 | premul25 | heap | 8.618 | 8.580 | 0.996 | 9.158 | 8.919 | yes, yes | yes, yes |
| 1280x720 | opaque | mapped | 137.526 | 136.624 | 0.993 | 140.481 | 138.655 | no, no | no, no |
| 1280x720 | opaque | heap | 27.599 | 27.436 | 0.994 | 28.304 | 28.003 | no, no | no, no |
| 1280x720 | premul100 | mapped | 148.982 | 148.435 | 0.996 | 151.108 | 149.959 | no, no | no, no |
| 1280x720 | premul100 | heap | 28.999 | 28.658 | 0.988 | 29.557 | 29.278 | no, no | no, no |
| 1280x720 | premul25 | mapped | 129.022 | 128.906 | 0.999 | 130.997 | 130.703 | no, no | no, no |
| 1280x720 | premul25 | heap | 14.992 | 15.290 | 1.020 | 15.524 | 15.881 | yes, yes | yes, yes |

Under `schedutil` the benchmarked core was at its highest clock in all but one sample (see Conditions). The bench runs
its iterations back to back, so set B shows the default governor under that continuous load only. A producer that idles
between frames may get a lower clock (inferred); that case was not measured.

## Output of scripts/precompose-frame-fit.py

`python3 -I scripts/precompose-frame-fit.py --refresh-hz 60` over the five logs of each set. The `separate sum` columns
read `n/a` because the separate paths were not run. Sums and fits are inferred. The files, with the script's closing
lines, are `bench-<core>-<set>-frame-fit.txt` in the log directory.

<details><summary>Table: one-frame blend path, A53 set A, observed 2026-12-30</summary>

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 2.554 | 11.628 | 0.124 | 14.321 | 0.40 | 15.176 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 2.565 | 1.866 | 0.139 | 4.571 | 0.61 | 5.210 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 2.549 | 12.406 | 0.130 | 15.090 | 0.35 | 15.980 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 2.568 | 2.163 | 0.184 | 4.905 | 0.87 | 5.403 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 2.553 | 10.715 | 0.124 | 13.401 | 0.24 | 14.014 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 2.579 | 0.737 | 0.171 | 3.492 | 0.72 | 3.909 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 4.588 | 20.847 | 0.378 | 25.823 | 0.32 | 28.614 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 4.622 | 3.383 | 0.393 | 8.400 | 1.45 | 8.832 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 4.620 | 22.218 | 0.389 | 27.233 | 0.21 | 27.850 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 4.609 | 3.879 | 0.434 | 8.927 | 0.50 | 9.414 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 4.586 | 19.067 | 0.349 | 24.016 | 0.20 | 24.607 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 4.572 | 1.384 | 0.342 | 6.321 | 1.19 | 6.944 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 7.205 | 32.579 | 0.628 | 40.451 | 0.35 | 41.292 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 7.214 | 5.318 | 0.628 | 13.184 | 0.76 | 13.674 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 7.220 | 34.732 | 0.638 | 42.600 | 0.08 | 43.115 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 7.210 | 6.016 | 0.621 | 13.841 | 0.76 | 14.760 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 7.297 | 29.855 | 0.532 | 37.703 | 0.33 | 38.250 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 7.250 | 2.187 | 0.534 | 9.953 | 1.00 | 10.429 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 11.321 | 50.792 | 0.882 | 63.003 | 0.37 | 63.967 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 11.362 | 8.215 | 0.877 | 20.474 | 1.49 | 21.108 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 11.352 | 54.163 | 0.924 | 66.440 | 0.08 | 67.095 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 11.298 | 9.349 | 0.861 | 21.537 | 0.85 | 22.108 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 11.309 | 46.646 | 0.846 | 58.808 | 0.14 | 60.448 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 11.379 | 3.363 | 0.808 | 15.566 | 0.88 | 16.260 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 16.317 | 73.040 | 1.303 | 90.726 | 0.34 | 91.677 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 16.286 | 11.807 | 1.220 | 29.321 | 0.43 | 29.973 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 16.411 | 77.908 | 1.221 | 95.545 | 0.33 | 96.150 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 16.274 | 13.375 | 1.207 | 30.863 | 1.41 | 31.657 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 16.258 | 67.138 | 1.223 | 84.629 | 0.15 | 85.377 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 16.163 | 4.795 | 1.266 | 22.311 | 1.47 | 22.873 | 16.667 | no | no | n/a | n/a |

</details>

<details><summary>Table: one-frame blend path, A53 set B, observed 2026-12-30</summary>

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 2.555 | 11.610 | 0.107 | 14.279 | 0.26 | 15.399 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 2.564 | 1.872 | 0.146 | 4.575 | 0.63 | 5.084 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 2.560 | 12.382 | 0.116 | 15.067 | 0.42 | 15.780 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 2.577 | 2.156 | 0.187 | 4.914 | 1.03 | 5.464 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 2.557 | 10.720 | 0.130 | 13.416 | 0.42 | 14.566 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 2.579 | 0.739 | 0.181 | 3.494 | 0.53 | 3.899 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 4.607 | 20.862 | 0.380 | 25.851 | 0.30 | 26.457 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 4.590 | 3.373 | 0.408 | 8.373 | 0.70 | 8.849 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 4.604 | 22.208 | 0.385 | 27.205 | 0.05 | 28.068 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 4.607 | 3.956 | 0.438 | 9.004 | 0.21 | 9.386 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 4.594 | 19.074 | 0.343 | 24.015 | 0.33 | 24.577 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 4.623 | 1.394 | 0.341 | 6.383 | 1.59 | 6.891 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 7.233 | 32.597 | 0.622 | 40.464 | 0.12 | 41.213 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 7.301 | 5.315 | 0.633 | 13.266 | 1.19 | 13.994 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 7.223 | 34.664 | 0.622 | 42.523 | 0.25 | 43.107 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 7.240 | 6.086 | 0.626 | 13.957 | 0.90 | 14.474 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 7.273 | 29.867 | 0.538 | 37.678 | 0.20 | 38.368 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 7.264 | 2.184 | 0.531 | 9.988 | 1.55 | 10.531 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 11.292 | 50.930 | 0.931 | 63.169 | 0.18 | 64.646 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 11.351 | 8.224 | 0.899 | 20.480 | 0.50 | 20.989 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 11.308 | 54.174 | 0.903 | 66.391 | 0.26 | 66.991 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 11.403 | 9.357 | 0.895 | 21.667 | 1.55 | 22.147 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 11.384 | 46.629 | 0.843 | 58.858 | 0.21 | 59.625 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 11.333 | 3.387 | 0.837 | 15.567 | 1.48 | 16.125 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 16.332 | 73.196 | 1.249 | 90.787 | 0.33 | 91.815 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 16.310 | 11.852 | 1.243 | 29.428 | 0.22 | 29.899 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 16.316 | 77.957 | 1.224 | 95.538 | 0.23 | 96.259 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 16.354 | 13.452 | 1.204 | 31.046 | 1.11 | 31.725 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 16.242 | 67.133 | 1.185 | 84.558 | 0.14 | 85.115 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 16.456 | 4.822 | 1.186 | 22.477 | 1.84 | 23.110 | 16.667 | no | no | n/a | n/a |

</details>

<details><summary>Table: one-frame blend path, A73 set A, observed 2026-12-30</summary>

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 0.661 | 11.507 | 0.105 | 12.285 | 0.34 | 12.726 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 0.661 | 1.679 | 0.163 | 2.513 | 1.22 | 2.616 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 0.657 | 12.620 | 0.115 | 13.400 | 0.23 | 13.853 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 0.662 | 1.875 | 0.158 | 2.705 | 0.46 | 2.916 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 0.657 | 10.824 | 0.124 | 11.604 | 0.13 | 12.073 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 0.657 | 0.574 | 0.162 | 1.395 | 1.17 | 1.491 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 1.197 | 20.516 | 0.311 | 22.025 | 0.23 | 22.493 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 1.192 | 3.013 | 0.305 | 4.516 | 0.54 | 4.732 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 1.196 | 22.529 | 0.310 | 24.043 | 0.16 | 24.542 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 1.194 | 3.372 | 0.311 | 4.882 | 0.65 | 5.054 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 1.174 | 19.252 | 0.260 | 20.691 | 0.07 | 21.261 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 1.190 | 1.047 | 0.248 | 2.494 | 0.54 | 2.686 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 1.911 | 32.200 | 0.428 | 34.544 | 0.12 | 35.067 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 1.908 | 4.685 | 0.417 | 7.021 | 0.88 | 7.169 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 1.913 | 35.051 | 0.420 | 37.366 | 0.33 | 37.920 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 1.907 | 5.043 | 0.412 | 7.374 | 0.93 | 7.715 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 1.862 | 30.033 | 0.362 | 32.285 | 0.12 | 33.016 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 1.900 | 1.587 | 0.373 | 3.867 | 0.77 | 4.085 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 3.053 | 50.010 | 0.569 | 53.631 | 0.09 | 54.438 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 2.967 | 7.277 | 0.544 | 10.789 | 0.88 | 11.120 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 2.926 | 54.500 | 0.550 | 57.992 | 0.06 | 58.740 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 3.033 | 7.778 | 0.552 | 11.373 | 0.99 | 11.621 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 3.067 | 46.957 | 0.514 | 50.556 | 0.22 | 51.217 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 3.024 | 2.484 | 0.533 | 6.034 | 3.65 | 6.401 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.170 | 72.335 | 0.703 | 77.207 | 0.29 | 77.897 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.381 | 10.458 | 0.707 | 15.553 | 1.08 | 15.986 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 4.324 | 78.680 | 0.717 | 83.722 | 0.05 | 85.012 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.395 | 11.110 | 0.704 | 16.220 | 0.63 | 16.658 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.327 | 67.548 | 0.694 | 72.542 | 0.28 | 73.739 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 4.393 | 3.544 | 0.692 | 8.618 | 3.19 | 9.158 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 7.732 | 128.624 | 1.103 | 137.526 | 0.22 | 140.481 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 8.014 | 18.500 | 1.070 | 27.599 | 1.91 | 28.304 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 7.750 | 140.117 | 1.091 | 148.982 | 0.26 | 151.108 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 8.262 | 19.619 | 1.112 | 28.999 | 1.97 | 29.557 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 7.817 | 120.139 | 1.080 | 129.022 | 0.25 | 130.997 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 7.753 | 6.181 | 1.042 | 14.992 | 1.42 | 15.524 | 16.667 | yes | yes | n/a | n/a |

</details>

<details><summary>Table: one-frame blend path, A73 set B, observed 2026-12-30</summary>

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 0.646 | 11.508 | 0.090 | 12.245 | 0.23 | 13.379 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 0.663 | 1.681 | 0.163 | 2.516 | 2.14 | 2.656 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 0.662 | 12.630 | 0.127 | 13.419 | 0.14 | 13.891 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 0.660 | 1.878 | 0.162 | 2.711 | 0.43 | 2.813 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 0.659 | 10.826 | 0.127 | 11.611 | 0.27 | 12.193 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 0.659 | 0.574 | 0.163 | 1.398 | 0.78 | 1.517 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 1.197 | 20.524 | 0.311 | 22.043 | 0.17 | 22.477 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 1.198 | 3.017 | 0.309 | 4.530 | 0.95 | 4.698 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 1.194 | 22.531 | 0.309 | 24.040 | 0.21 | 24.453 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 1.192 | 3.369 | 0.305 | 4.873 | 0.96 | 5.081 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 1.201 | 19.273 | 0.265 | 20.743 | 0.12 | 21.288 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 1.165 | 1.034 | 0.242 | 2.456 | 0.91 | 2.660 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 1.866 | 32.033 | 0.425 | 34.334 | 0.12 | 34.876 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 1.907 | 4.690 | 0.415 | 7.025 | 0.87 | 7.275 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 1.895 | 34.981 | 0.429 | 37.310 | 0.18 | 38.187 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 1.920 | 5.035 | 0.412 | 7.378 | 3.87 | 7.948 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 1.911 | 30.081 | 0.368 | 32.371 | 0.42 | 32.986 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 1.897 | 1.598 | 0.367 | 3.874 | 1.21 | 4.187 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 3.058 | 50.028 | 0.556 | 53.631 | 0.12 | 54.681 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 3.033 | 7.286 | 0.548 | 10.870 | 0.68 | 11.243 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 2.968 | 54.705 | 0.550 | 58.199 | 0.19 | 60.662 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 3.028 | 7.768 | 0.546 | 11.347 | 0.57 | 11.932 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 3.053 | 46.944 | 0.531 | 50.537 | 0.09 | 51.435 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 3.083 | 2.483 | 0.536 | 6.098 | 2.11 | 6.523 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.403 | 72.393 | 0.715 | 77.512 | 0.12 | 77.938 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.422 | 10.460 | 0.697 | 15.580 | 1.76 | 15.947 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 4.416 | 78.829 | 0.712 | 83.941 | 0.31 | 84.547 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.324 | 11.132 | 0.689 | 16.155 | 0.34 | 16.587 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.322 | 67.630 | 0.694 | 72.659 | 0.25 | 73.567 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 4.319 | 3.520 | 0.697 | 8.580 | 0.79 | 8.919 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 7.576 | 127.986 | 1.087 | 136.624 | 0.30 | 138.655 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 7.817 | 18.518 | 1.074 | 27.436 | 0.84 | 28.003 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 7.761 | 139.542 | 1.061 | 148.435 | 0.25 | 149.959 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 7.922 | 19.634 | 1.074 | 28.658 | 1.08 | 29.278 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 7.745 | 120.100 | 1.079 | 128.906 | 0.13 | 130.703 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 8.002 | 6.204 | 1.069 | 15.290 | 1.19 | 15.881 | 16.667 | yes | yes | n/a | n/a |

</details>

## Other observations

- The largest run-to-run spread of a one-frame total is 1.49 % (A53 set A), 1.84 % (A53 set B), 3.65 % (A73 set A) and
  3.87 % (A73 set B), all on heap-source cases (observed 2026-12-30).
- The 960x540 totals against the earlier page of the same day (commit `702fa5c0ae96`, pinned): within about 0.7 % on the A53;
  on the A73 heap source `opaque` 15.553 against 14.946 ms (+4.1 %), `premul100` 16.220 against 15.976 ms (+1.5 %),
  `premul25` 8.618 against 8.630 ms (inferred). The cause was not measured.

## Logs

In [`precompose-bench-fit-bounds-ok3572-c-2026-12-30/`](precompose-bench-fit-bounds-ok3572-c-2026-12-30/): `bench-<a53|a73>-<a|b>-run<1..5>.log`, each with a `-summary.txt`; `bench-<core>-<set>-runs.txt` (runs
tables) and `-frame-fit.txt`; and [`raw/`](precompose-bench-fit-bounds-ok3572-c-2026-12-30/raw/) (driver, per-set meta with per-run start, end and exit, `.DONE`
files, snapshots before and after, one-second clock and temperature samples, PIN and RESTORE lines, state files, Weston
tick and load lines).

The measurement session was interrupted on the host side after the driver had been started on the board; the driver ran
on by itself, and the files were collected afterwards from the board's temporary directory (observed 2026-12-30).

## Not measured

The mapping's cache attribute; anything shown on the display; commit-to-latch time; the separate refresh, blend and copy
paths at these sizes; 1280x720 on the A53; `blend+sync` under `schedutil`; cpu1 to cpu5 and cpu7; a producer with idle
time between frames; two or more cores sharing a frame.
