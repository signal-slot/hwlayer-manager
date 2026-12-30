# precompose-bench on the OK3572-C, one whole pre-composed frame on an A53 and an A73 core, observed 2026-12-30

`drm-harness precompose-bench` with the opt-in one-frame paths (`shadow-frame`, `shadow-frame-heapsrc`: refresh, blend
and copy in one timed iteration) and the separate paths `shadow`, `shadow-heapsrc` and `shadow-refresh`, on the Forlinx
OK3572-C (RK3572): 5 runs on one Cortex-A53 core (cpu0) and 5 runs on one Cortex-A73 core (cpu6). Plan #504, item
`bench-ok3572`. Earlier pages, not modified:
[`precompose-bench-ok3572-c-2026-12-27.md`](precompose-bench-ok3572-c-2026-12-27.md) (cpu0, cpu6) and
[`precompose-bench-ok3572-c-2026-12-28.md`](precompose-bench-ok3572-c-2026-12-28.md) (cpu4, cpu7).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

A CPU blend is not hardware composition. This is a non-milestone timing of a CPU blend on dumb buffers: nothing was
committed or shown, and it never counts toward M1, M2 or M3.

## Summary

- Frame period 16.667 ms (HDMI 1920x1080 at 60 Hz, observed 2026-12-30). Sizes whose median one-frame total fits
  (inferred from observed medians; the same for `opaque`, `premul100` and `premul25`):
  - **A53 (cpu0):** mapped overlay source: 64x64, 256x256. Heap source: 64x64, 256x256, 1920x120.
  - **A73 (cpu6):** mapped overlay source: 64x64, 256x256. Heap source: 64x64, 256x256, 1920x120, 960x540.
- No 1920x1080 case fits on either core with either source. The refresh of a 1920x1080 rectangle alone takes about
  16.7 to 18.1 ms on the A73 and 64 to 66 ms on the A53 (observed 2026-12-30), longer than the frame period before any
  blend (inferred).
- The one-frame total agrees with the sum of the separately measured refresh, blend and copy within -1.00 to +1.27 % on
  the A53 and -2.56 to +2.09 % on the A73 (inferred).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `702fa5c0ae96` | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `65adaded88295a6d54cc5205bdba892c0933093adf28a14c7095edddd89d96bd`, equal on host and board | observed 2026-12-30 |
| Conditions script | `scripts/precompose-board-conditions.sh`, sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, equal on host and board | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-ok3572-c-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) from a `mktemp -d` directory on the board's root file system | observed 2026-12-30 |
| Board / kernel | OK3572-C, factory Buildroot image, Linux 6.12.58; cpu0-5 are Cortex-A53 (CPU part 0xd03), cpu6-7 Cortex-A73 (0xd09); policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7 | observed 2026-12-30 |
| Command | `taskset -c <0 or 6> ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`; 100 iterations (default); exit 0 and empty stderr in all 10 runs | observed 2026-12-30 |
| Output | log header `output=1920x1080 format=XR24`; HDMI-A-1 mode 1920x1080, 60 Hz, pixel clock 148500 kHz, totals 2200 x 1125 (60.00 Hz, inferred). A DSI panel (1024x600, 56 Hz) was also lit; the bench output is not that size | observed 2026-12-30 |
| Display client | the factory Weston was running throughout on both outputs and was not stopped; the bench needs no DRM master | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

## Conditions

Session tables per core. `loadavg` is the 1-minute figure at the start and end of the run (1.00 is the bench itself).
Weston ticks are `utime`+`stime` gained over the run (10 ms ticks assumed). Temperatures are over the five SoC thermal
zones (soc, gpu-npu, ddr, littlecore, bigcore).

Session table, cpu0 set, observed 2026-12-30.

| run | start UTC | end UTC | exit | loadavg start, end | Weston ticks |
|---|---|---|---|---|---|
| 1 | 04:55:43 | 05:02:21 | 0 | 0.00, 1.00 | 24 |
| 2 | 05:02:21 | 05:09:00 | 0 | 1.00, 1.16 | 27 |
| 3 | 05:09:00 | 05:15:38 | 0 | 1.16, 1.06 | 25 |
| 4 | 05:15:38 | 05:22:16 | 0 | 1.06, 1.00 | 31 |
| 5 | 05:22:17 | 05:28:55 | 0 | 1.00, 1.00 | 20 |

Session table, cpu6 set, observed 2026-12-30.

| run | start UTC | end UTC | exit | loadavg start, end | Weston ticks |
|---|---|---|---|---|---|
| 1 | 05:28:55 | 05:34:24 | 0 | 1.00, 1.00 | 18 |
| 2 | 05:34:24 | 05:39:54 | 0 | 1.00, 1.00 | 14 |
| 3 | 05:39:54 | 05:45:23 | 0 | 1.00, 1.04 | 14 |
| 4 | 05:45:23 | 05:50:53 | 0 | 1.04, 1.00 | 13 |
| 5 | 05:50:53 | 05:56:23 | 0 | 1.00, 1.00 | 15 |

| Condition | cpu0 set | cpu6 set | Tag |
| --- | --- | --- | --- |
| Governor before (policy0, 4, 6) | `schedutil`, `schedutil`, `schedutil` | `schedutil`, `schedutil`, `schedutil` | observed 2026-12-30 |
| Governor during | policy0 `performance` (`PIN performance`); policy4, 6 `schedutil` | policy6 `performance` (`PIN performance`); policy0, 4 `schedutil` | observed 2026-12-30 |
| Governor restore line | `RESTORE schedutil ok` | `RESTORE schedutil ok` | observed 2026-12-30 |
| Clock before (`scaling_cur_freq`, kHz; policy0, 4, 6) | 2112000, 1608000, 1200000 | 2016000, 1608000, 1200000 | observed 2026-12-30 |
| Clock during (pinned core, one sample per second) | all 1978 samples 2112000 | all 1635 samples 2208000 | observed 2026-12-30 |
| Clock after the runs, before restore (policy0, 4, 6) | 2112000, 2016000, 1200000 | 2112000, 2016000, 2208000 | observed 2026-12-30 |
| Temperature before | 37.9 to 41.6 °C | 42.5 to 46.2 °C | observed 2026-12-30 |
| Temperature during | 38.8 to 46.2 °C | 42.5 to 49.0 °C | observed 2026-12-30 |
| Temperature after | 42.5 to 46.2 °C | 43.5 to 47.2 °C | observed 2026-12-30 |

`scaling_min_freq` of policy4 read 1608000 in the first snapshot, 2016000 at some later ones and 1416000 after the
session; policy0 and policy6 stayed at 408000. The scripts write no frequency limit (read from source); what moved it
was not measured. No benchmarked core is in policy4.

Left as found: all three governors `schedutil` (read back after the session), Weston still running, the temporary
directory removed, no bench or sampler process left, no package or module installed, no reboot, no boot, DRM or udev
setting changed (observed 2026-12-30).

## Cortex-A53, cpu0

Table 1: one-frame blend path against the frame period (frame period 16.667 ms), five cpu0 logs, observed 2026-12-30.
Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60`
([file](precompose-bench-ok3572-c-2026-12-30/bench-a53-frame-fit.txt)); sums, differences and fits are inferred.

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T04:55:43Z to 2026-12-30T05:22:17Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.132 | 0.572 | 0.004 | 0.708 | 0.09 | 0.776 | 16.667 | yes | yes | 0.707 | +0.18 |
| 64x64 | 64x64 | opaque | heap | 0.132 | 0.086 | 0.004 | 0.223 | 0.58 | 0.297 | 16.667 | yes | yes | 0.223 | +0.26 |
| 64x64 | 64x64 | premul100 | mapped | 0.132 | 0.613 | 0.004 | 0.749 | 0.53 | 0.821 | 16.667 | yes | yes | 0.749 | +0.09 |
| 64x64 | 64x64 | premul100 | heap | 0.132 | 0.095 | 0.005 | 0.233 | 0.05 | 0.330 | 16.667 | yes | yes | 0.231 | +0.52 |
| 64x64 | 64x64 | premul25 | mapped | 0.132 | 0.530 | 0.004 | 0.666 | 0.15 | 0.748 | 16.667 | yes | yes | 0.665 | +0.19 |
| 64x64 | 64x64 | premul25 | heap | 0.132 | 0.036 | 0.004 | 0.173 | 0.29 | 0.273 | 16.667 | yes | yes | 0.172 | +0.58 |
| 256x256 | 256x256 | opaque | mapped | 2.019 | 9.176 | 0.094 | 11.291 | 0.78 | 11.954 | 16.667 | yes | yes | 11.278 | +0.12 |
| 256x256 | 256x256 | opaque | heap | 2.034 | 1.459 | 0.109 | 3.602 | 0.96 | 4.164 | 16.667 | yes | yes | 3.557 | +1.27 |
| 256x256 | 256x256 | premul100 | mapped | 2.024 | 9.795 | 0.111 | 11.941 | 0.57 | 12.706 | 16.667 | yes | yes | 11.928 | +0.11 |
| 256x256 | 256x256 | premul100 | heap | 2.040 | 1.633 | 0.150 | 3.818 | 0.46 | 4.354 | 16.667 | yes | yes | 3.796 | +0.57 |
| 256x256 | 256x256 | premul25 | mapped | 2.025 | 8.467 | 0.107 | 10.604 | 0.26 | 11.400 | 16.667 | yes | yes | 10.597 | +0.07 |
| 256x256 | 256x256 | premul25 | heap | 2.043 | 0.569 | 0.142 | 2.760 | 1.25 | 3.162 | 16.667 | yes | yes | 2.729 | +1.14 |
| 1920x120 | 1920x120 | opaque | mapped | 7.177 | 32.363 | 0.406 | 39.937 | 0.09 | 41.607 | 16.667 | no | no | 40.064 | -0.32 |
| 1920x120 | 1920x120 | opaque | heap | 7.221 | 5.077 | 0.406 | 12.702 | 0.44 | 13.092 | 16.667 | yes | yes | 12.768 | -0.51 |
| 1920x120 | 1920x120 | premul100 | mapped | 7.151 | 34.513 | 0.424 | 42.094 | 0.10 | 44.513 | 16.667 | no | no | 42.034 | +0.14 |
| 1920x120 | 1920x120 | premul100 | heap | 7.152 | 5.789 | 0.414 | 13.375 | 1.71 | 14.358 | 16.667 | yes | yes | 13.357 | +0.13 |
| 1920x120 | 1920x120 | premul25 | mapped | 7.146 | 29.781 | 0.379 | 37.315 | 0.06 | 37.935 | 16.667 | no | no | 37.279 | +0.10 |
| 1920x120 | 1920x120 | premul25 | heap | 7.122 | 2.097 | 0.361 | 9.613 | 1.80 | 10.143 | 16.667 | yes | yes | 9.594 | +0.20 |
| 960x540 | 960x540 | opaque | mapped | 16.256 | 73.223 | 1.254 | 90.773 | 0.32 | 91.470 | 16.667 | no | no | 90.803 | -0.03 |
| 960x540 | 960x540 | opaque | heap | 16.323 | 11.823 | 1.224 | 29.393 | 0.72 | 29.940 | 16.667 | no | no | 29.312 | +0.28 |
| 960x540 | 960x540 | premul100 | mapped | 16.252 | 78.004 | 1.244 | 95.516 | 0.14 | 96.413 | 16.667 | no | no | 95.426 | +0.10 |
| 960x540 | 960x540 | premul100 | heap | 16.301 | 13.424 | 1.200 | 30.974 | 0.35 | 31.545 | 16.667 | no | no | 30.932 | +0.14 |
| 960x540 | 960x540 | premul25 | mapped | 16.279 | 67.130 | 1.201 | 84.621 | 0.17 | 85.248 | 16.667 | no | no | 84.675 | -0.06 |
| 960x540 | 960x540 | premul25 | heap | 16.420 | 4.816 | 1.184 | 22.458 | 1.00 | 22.949 | 16.667 | no | no | 22.323 | +0.60 |
| 1920x1080 | 1920x1080 | opaque | mapped | 65.458 | 291.232 | 3.726 | 360.468 | 0.20 | 361.883 | 16.667 | no | no | 360.878 | -0.11 |
| 1920x1080 | 1920x1080 | opaque | heap | 63.684 | 45.904 | 3.567 | 113.573 | 2.39 | 116.525 | 16.667 | no | no | 114.660 | -0.95 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 65.084 | 310.574 | 3.870 | 379.689 | 0.13 | 380.848 | 16.667 | no | no | 379.291 | +0.11 |
| 1920x1080 | 1920x1080 | premul100 | heap | 63.673 | 52.110 | 4.285 | 119.875 | 2.42 | 123.621 | 16.667 | no | no | 121.088 | -1.00 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 64.902 | 268.170 | 3.788 | 337.006 | 0.45 | 338.697 | 16.667 | no | no | 337.601 | -0.18 |
| 1920x1080 | 1920x1080 | premul25 | heap | 66.244 | 18.797 | 3.412 | 88.418 | 5.32 | 91.845 | 16.667 | no | no | 88.939 | -0.59 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Table 2: the two paths new on this board and the mapped-source shadow blend beside them, cpu0 (ms, median of 5 runs), observed 2026-12-30; ratios inferred.

| case | shadow (mapped) | shadow-heapsrc-blend | shadow-heapsrc-copy | shadow-heapsrc | shadow-refresh | heapsrc / shadow |
|---|---|---|---|---|---|---|
| 64x64-opaque | 0.575 | 0.086 | 0.005 | 0.091 | 0.132 | 0.158 |
| 64x64-premul100 | 0.617 | 0.095 | 0.004 | 0.100 | 0.132 | 0.162 |
| 64x64-premul25 | 0.533 | 0.036 | 0.004 | 0.040 | 0.132 | 0.075 |
| 256x256-opaque | 9.251 | 1.444 | 0.085 | 1.528 | 2.028 | 0.165 |
| 256x256-premul100 | 9.907 | 1.602 | 0.170 | 1.776 | 2.024 | 0.179 |
| 256x256-premul25 | 8.565 | 0.548 | 0.149 | 0.697 | 2.032 | 0.081 |
| 1920x120-opaque | 32.791 | 5.071 | 0.427 | 5.489 | 7.270 | 0.167 |
| 1920x120-premul100 | 34.863 | 5.769 | 0.419 | 6.200 | 7.169 | 0.178 |
| 1920x120-premul25 | 30.112 | 2.069 | 0.363 | 2.434 | 7.162 | 0.081 |
| 960x540-opaque | 74.484 | 11.740 | 1.252 | 13.014 | 16.319 | 0.175 |
| 960x540-premul100 | 79.039 | 13.332 | 1.187 | 14.538 | 16.413 | 0.184 |
| 960x540-premul25 | 68.291 | 4.773 | 1.164 | 5.946 | 16.386 | 0.087 |
| 1920x1080-opaque | 295.613 | 45.902 | 3.511 | 49.401 | 65.247 | 0.167 |
| 1920x1080-premul100 | 314.339 | 52.075 | 4.090 | 56.168 | 64.922 | 0.179 |
| 1920x1080-premul25 | 271.957 | 18.704 | 4.606 | 23.310 | 65.629 | 0.086 |

Table 3: shadow path on the Cortex-A53 core cpu0, today against earlier pages (ms, median of 5 runs; blend and copy are its parts), observed 2026-12-30; ratios inferred.

| case | shadow-blend | shadow-copy | shadow | 2026-12-27 shadow | 2026-12-28 shadow (cpu4) | today / 2026-12-27 |
|---|---|---|---|---|---|---|
| 64x64-opaque | 0.572 | 0.004 | 0.575 | 0.575 | 0.574 | 1.001 |
| 64x64-premul100 | 0.613 | 0.004 | 0.617 | 0.615 | 0.614 | 1.003 |
| 64x64-premul25 | 0.529 | 0.004 | 0.533 | 0.533 | 0.532 | 1.000 |
| 256x256-opaque | 9.165 | 0.085 | 9.251 | 9.290 | 9.535 | 0.996 |
| 256x256-premul100 | 9.799 | 0.105 | 9.907 | 9.907 | 10.144 | 1.000 |
| 256x256-premul25 | 8.458 | 0.108 | 8.565 | 8.576 | 8.699 | 0.999 |
| 1920x120-opaque | 32.350 | 0.444 | 32.791 | 32.788 | 32.805 | 1.000 |
| 1920x120-premul100 | 34.429 | 0.436 | 34.863 | 34.896 | 34.921 | 0.999 |
| 1920x120-premul25 | 29.761 | 0.356 | 30.112 | 30.128 | 30.167 | 0.999 |
| 1920x1080-opaque | 291.750 | 3.881 | 295.613 | 296.841 | 296.331 | 0.996 |
| 1920x1080-premul100 | 310.520 | 3.848 | 314.339 | 316.038 | 315.408 | 0.995 |
| 1920x1080-premul25 | 268.134 | 3.838 | 271.957 | 273.210 | 272.811 | 0.995 |

<details><summary>Output of scripts/precompose-bench-runs.py, cpu0 (all paths)</summary>

Table: precompose-bench over 5 runs, observed 2026-12-30T04:55:43Z to 2026-12-30T05:22:17Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.572 | 0.571-0.572 | 0.14 | 139.59 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.003-0.004 | 7.14 | 0.85 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.575 | 0.575-0.575 | 0.09 | 140.45 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.086 | 0.086-0.086 | 0.15 | 21.00 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.66 | 1.22 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.091 | 0.091-0.091 | 0.23 | 22.23 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 5 | 0.132 | 0.132-0.132 | 0.19 | 32.16 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.132 | 0.132-0.132 | 0.28 | 32.30 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.572 | 0.571-0.572 | 0.15 | 139.69 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 7.79 | 0.92 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.708 | 0.708-0.709 | 0.09 | 172.91 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.132 | 0.132-0.133 | 0.76 | 32.32 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.086 | 0.086-0.086 | 0.34 | 21.09 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.004 | 0.004-0.005 | 2.78 | 1.09 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.223 | 0.223-0.224 | 0.58 | 54.51 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.613 | 0.611-0.614 | 0.53 | 149.74 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 3.52 | 0.88 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.617 | 0.615-0.618 | 0.53 | 150.61 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.095 | 0.095-0.095 | 0.18 | 23.29 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 0.02 | 1.05 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.100 | 0.100-0.100 | 0.21 | 24.33 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 5 | 0.132 | 0.132-0.132 | 0.09 | 32.17 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.132 | 0.132-0.132 | 0.19 | 32.25 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.613 | 0.611-0.614 | 0.58 | 149.70 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 5.45 | 0.94 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.749 | 0.747-0.751 | 0.53 | 182.95 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.132 | 0.132-0.132 | 0.19 | 32.25 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.095 | 0.095-0.095 | 0.22 | 23.24 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 2.34 | 1.30 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.233 | 0.233-0.233 | 0.05 | 56.79 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.529 | 0.529-0.530 | 0.14 | 516.93 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.004 | 0.003-0.004 | 7.11 | 3.42 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.533 | 0.532-0.533 | 0.16 | 520.35 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 5 | 0.036 | 0.036-0.036 | 0.35 | 35.03 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 1.03 | 3.99 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 5 | 0.040 | 0.040-0.040 | 0.21 | 39.02 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 5 | 0.132 | 0.132-0.132 | 0.00 | 32.16 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.132 | 0.132-0.133 | 0.35 | 129.19 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.530 | 0.529-0.530 | 0.23 | 517.09 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 6.48 | 3.78 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.666 | 0.665-0.666 | 0.15 | 650.23 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.132 | 0.132-0.133 | 0.28 | 129.27 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.036 | 0.036-0.036 | 0.35 | 35.03 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 1.92 | 4.23 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.173 | 0.172-0.173 | 0.29 | 168.62 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 9.165 | 9.158-9.181 | 0.26 | 139.85 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.085 | 0.080-0.105 | 29.46 | 1.29 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 9.251 | 9.237-9.289 | 0.56 | 141.15 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.444 | 1.437-1.451 | 0.93 | 22.03 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.085 | 0.073-0.094 | 24.83 | 1.30 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.528 | 1.510-1.548 | 2.48 | 23.32 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 5 | 2.028 | 2.023-2.045 | 1.07 | 30.94 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 2.019 | 2.015-2.034 | 0.97 | 30.81 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.176 | 9.168-9.196 | 0.31 | 140.01 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.094 | 0.078-0.111 | 35.28 | 1.43 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 11.291 | 11.260-11.349 | 0.78 | 172.29 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 2.034 | 2.025-2.039 | 0.67 | 31.04 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.459 | 1.455-1.467 | 0.87 | 22.26 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.109 | 0.100-0.117 | 16.00 | 1.66 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 3.602 | 3.587-3.622 | 0.96 | 54.96 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 9.799 | 9.779-9.810 | 0.32 | 149.52 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.105 | 0.093-0.121 | 26.89 | 1.60 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 9.907 | 9.871-9.930 | 0.60 | 151.18 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.602 | 1.591-1.607 | 0.95 | 24.44 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.170 | 0.160-0.174 | 8.33 | 2.59 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.776 | 1.756-1.786 | 1.67 | 27.09 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 5 | 2.024 | 2.021-2.042 | 1.05 | 30.89 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 2.024 | 2.021-2.039 | 0.90 | 30.88 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.795 | 9.784-9.810 | 0.27 | 149.46 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.111 | 0.098-0.116 | 16.85 | 1.69 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 11.941 | 11.909-11.977 | 0.57 | 182.21 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 2.040 | 2.033-2.051 | 0.88 | 31.13 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.633 | 1.624-1.637 | 0.77 | 24.91 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.150 | 0.141-0.154 | 8.68 | 2.29 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 3.818 | 3.810-3.827 | 0.46 | 58.25 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 8.458 | 8.455-8.463 | 0.09 | 516.22 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.108 | 0.101-0.116 | 13.82 | 6.57 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 8.565 | 8.562-8.575 | 0.15 | 522.76 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 5 | 0.548 | 0.548-0.549 | 0.19 | 33.47 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 5 | 0.149 | 0.133-0.152 | 12.44 | 9.07 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 5 | 0.697 | 0.682-0.701 | 2.83 | 42.56 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 5 | 2.032 | 2.025-2.038 | 0.68 | 31.00 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 2.025 | 2.021-2.031 | 0.50 | 123.58 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 8.467 | 8.467-8.475 | 0.09 | 516.79 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.107 | 0.097-0.109 | 11.28 | 6.56 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 10.604 | 10.591-10.618 | 0.26 | 647.23 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 2.043 | 2.024-2.050 | 1.26 | 124.72 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.569 | 0.567-0.570 | 0.54 | 34.72 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.142 | 0.132-0.146 | 9.73 | 8.68 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 2.760 | 2.732-2.766 | 1.25 | 168.45 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 5 | 32.350 | 32.332-32.371 | 0.12 | 140.41 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 5 | 0.444 | 0.399-0.445 | 10.41 | 1.93 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 5 | 32.791 | 32.765-32.807 | 0.13 | 142.32 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 5.071 | 5.053-5.096 | 0.86 | 22.01 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.427 | 0.385-0.442 | 13.46 | 1.85 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 5.489 | 5.473-5.517 | 0.79 | 23.82 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 5 | 7.270 | 7.060-7.332 | 3.74 | 31.55 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 7.177 | 7.166-7.188 | 0.30 | 31.15 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 32.363 | 32.337-32.370 | 0.10 | 140.47 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.406 | 0.396-0.426 | 7.23 | 1.76 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 5 | 39.937 | 39.934-39.971 | 0.09 | 173.34 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 7.221 | 7.187-7.240 | 0.73 | 31.34 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 5.077 | 5.070-5.099 | 0.57 | 22.03 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.406 | 0.378-0.437 | 14.39 | 1.76 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 12.702 | 12.695-12.750 | 0.44 | 55.13 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 5 | 34.429 | 34.413-34.496 | 0.24 | 149.43 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 5 | 0.436 | 0.398-0.445 | 10.72 | 1.89 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 5 | 34.863 | 34.823-34.941 | 0.34 | 151.31 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 5.769 | 5.751-5.778 | 0.47 | 25.04 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.419 | 0.396-0.436 | 9.41 | 1.82 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 6.200 | 6.171-6.202 | 0.51 | 26.91 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 5 | 7.169 | 7.144-7.464 | 4.46 | 31.12 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 7.151 | 7.123-7.161 | 0.53 | 31.04 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 34.513 | 34.487-34.526 | 0.11 | 149.79 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.424 | 0.406-0.442 | 8.36 | 1.84 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 5 | 42.094 | 42.062-42.106 | 0.10 | 182.70 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 7.152 | 7.021-7.169 | 2.06 | 31.04 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 5.789 | 5.752-5.823 | 1.23 | 25.12 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.414 | 0.380-0.437 | 13.66 | 1.80 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 13.375 | 13.169-13.398 | 1.71 | 58.05 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 5 | 29.761 | 29.749-29.765 | 0.05 | 516.69 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 5 | 0.356 | 0.347-0.390 | 11.91 | 6.18 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 5 | 30.112 | 30.105-30.145 | 0.13 | 522.78 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 5 | 2.069 | 2.046-2.077 | 1.51 | 35.93 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 5 | 0.363 | 0.352-0.400 | 13.06 | 6.30 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 5 | 2.434 | 2.425-2.474 | 2.03 | 42.25 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 5 | 7.162 | 7.023-7.198 | 2.43 | 31.08 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 5 | 7.146 | 7.133-7.152 | 0.27 | 124.05 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 5 | 29.781 | 29.774-29.798 | 0.08 | 517.02 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 5 | 0.379 | 0.367-0.381 | 3.75 | 6.58 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 5 | 37.315 | 37.305-37.327 | 0.06 | 647.83 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 5 | 7.122 | 7.018-7.152 | 1.88 | 123.65 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 5 | 2.097 | 2.086-2.103 | 0.80 | 36.41 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 5 | 0.361 | 0.333-0.395 | 17.22 | 6.27 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 5 | 9.613 | 9.447-9.620 | 1.80 | 166.90 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 5 | 73.214 | 73.201-73.257 | 0.08 | 141.23 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 5 | 1.269 | 1.244-1.273 | 2.35 | 2.45 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 5 | 74.484 | 74.448-74.539 | 0.12 | 143.68 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 11.740 | 11.730-11.769 | 0.33 | 22.65 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.252 | 1.162-1.352 | 15.19 | 2.42 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 13.014 | 12.922-13.098 | 1.35 | 25.10 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 5 | 16.319 | 16.287-16.403 | 0.72 | 31.48 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 16.256 | 16.158-16.308 | 0.92 | 31.36 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 73.223 | 73.181-73.241 | 0.08 | 141.25 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.254 | 1.192-1.298 | 8.51 | 2.42 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 90.773 | 90.546-90.836 | 0.32 | 175.10 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 16.323 | 16.183-16.341 | 0.97 | 31.49 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 11.823 | 11.806-11.825 | 0.16 | 22.81 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.224 | 1.212-1.295 | 6.72 | 2.36 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 29.393 | 29.234-29.444 | 0.72 | 56.70 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 5 | 77.814 | 77.802-77.850 | 0.06 | 150.10 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 5 | 1.199 | 1.178-1.434 | 21.37 | 2.31 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 5 | 79.039 | 78.991-79.248 | 0.33 | 152.47 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 13.332 | 13.320-13.343 | 0.17 | 25.72 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.187 | 1.139-1.227 | 7.39 | 2.29 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 14.538 | 14.479-14.569 | 0.62 | 28.04 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 5 | 16.413 | 16.388-16.427 | 0.24 | 31.66 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 16.252 | 16.221-16.271 | 0.31 | 31.35 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 78.004 | 77.972-78.029 | 0.07 | 150.47 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.244 | 1.216-1.271 | 4.42 | 2.40 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 95.516 | 95.426-95.557 | 0.14 | 184.25 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 16.301 | 16.288-16.353 | 0.40 | 31.44 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 13.424 | 13.372-13.455 | 0.62 | 25.90 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.200 | 1.183-1.228 | 3.77 | 2.31 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 30.974 | 30.892-31.000 | 0.35 | 59.75 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 5 | 67.064 | 67.031-67.067 | 0.05 | 517.47 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 5 | 1.224 | 1.154-1.274 | 9.76 | 9.45 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 5 | 68.291 | 68.215-68.307 | 0.13 | 526.93 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 4.773 | 4.767-4.779 | 0.25 | 36.83 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 1.164 | 1.098-1.186 | 7.56 | 8.98 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 5.946 | 5.874-5.974 | 1.69 | 45.88 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 5 | 16.386 | 16.327-16.601 | 1.67 | 31.61 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 16.279 | 16.225-16.301 | 0.47 | 125.61 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 67.130 | 67.116-67.151 | 0.05 | 517.98 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 1.201 | 1.173-1.225 | 4.39 | 9.27 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 84.621 | 84.534-84.675 | 0.17 | 652.94 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 16.420 | 16.335-16.509 | 1.06 | 126.70 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 4.816 | 4.787-4.822 | 0.71 | 37.16 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 1.184 | 1.115-1.206 | 7.70 | 9.13 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 22.458 | 22.293-22.517 | 1.00 | 173.28 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 5 | 291.750 | 291.299-292.325 | 0.35 | 140.70 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 5 | 3.881 | 3.810-4.103 | 7.55 | 1.87 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 5 | 295.613 | 295.131-296.400 | 0.43 | 142.56 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 45.902 | 45.829-45.971 | 0.31 | 22.14 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 3.511 | 3.423-5.149 | 49.14 | 1.69 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 49.401 | 49.330-51.099 | 3.58 | 23.82 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 5 | 65.247 | 65.108-66.325 | 1.87 | 31.47 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 65.458 | 65.001-65.541 | 0.83 | 31.57 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 291.232 | 291.044-291.548 | 0.17 | 140.45 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 3.726 | 3.588-3.942 | 9.49 | 1.80 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 360.468 | 360.036-360.772 | 0.20 | 173.84 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 63.684 | 63.532-65.908 | 3.73 | 30.71 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 45.904 | 45.796-45.987 | 0.41 | 22.14 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 3.567 | 3.489-4.389 | 25.23 | 1.72 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 113.573 | 112.923-115.642 | 2.39 | 54.77 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 5 | 310.520 | 310.365-310.691 | 0.11 | 149.75 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 5 | 3.848 | 3.743-4.110 | 9.54 | 1.86 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 5 | 314.339 | 314.196-314.644 | 0.14 | 151.59 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 52.075 | 52.020-52.097 | 0.15 | 25.11 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 4.090 | 3.487-5.525 | 49.83 | 1.97 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 56.168 | 55.555-57.622 | 3.68 | 27.09 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 5 | 64.922 | 64.818-65.118 | 0.46 | 31.31 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 65.084 | 64.557-65.539 | 1.51 | 31.39 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 310.574 | 310.501-311.142 | 0.21 | 149.78 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 3.870 | 3.723-3.906 | 4.72 | 1.87 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 379.689 | 379.468-379.955 | 0.13 | 183.11 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 63.673 | 63.357-65.619 | 3.55 | 30.71 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 52.110 | 51.838-52.123 | 0.55 | 25.13 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 4.285 | 3.422-4.930 | 35.18 | 2.07 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 119.875 | 119.670-122.576 | 2.42 | 57.81 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 5 | 268.134 | 268.107-268.243 | 0.05 | 517.23 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 5 | 3.838 | 3.768-4.227 | 11.95 | 7.40 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 5 | 271.957 | 271.903-272.371 | 0.17 | 524.61 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 18.704 | 18.684-18.717 | 0.17 | 36.08 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 4.606 | 3.524-5.148 | 35.25 | 8.89 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 23.310 | 22.258-23.872 | 6.92 | 44.97 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 5 | 65.629 | 65.257-66.042 | 1.20 | 31.65 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 64.902 | 64.489-66.134 | 2.53 | 125.20 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 268.170 | 268.156-268.204 | 0.02 | 517.30 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 3.788 | 3.645-3.901 | 6.74 | 7.31 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 337.006 | 336.495-338.020 | 0.45 | 650.09 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 66.244 | 63.620-68.469 | 7.32 | 127.79 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 18.797 | 18.659-18.815 | 0.83 | 36.26 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 3.412 | 3.392-4.137 | 21.81 | 6.58 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 88.418 | 86.030-90.730 | 5.32 | 170.56 | n/a | n/a |

Verdict: OK, 5 runs, 225 cases

</details>

## Cortex-A73, cpu6

Table 4: one-frame blend path against the frame period, same script over the five cpu6 logs, observed 2026-12-30
([file](precompose-bench-ok3572-c-2026-12-30/bench-a73-frame-fit.txt)); sums, differences and fits are inferred.

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T05:28:55Z to 2026-12-30T05:50:53Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.037 | 0.568 | 0.004 | 0.609 | 0.26 | 0.706 | 16.667 | yes | yes | 0.607 | +0.30 |
| 64x64 | 64x64 | opaque | heap | 0.037 | 0.079 | 0.005 | 0.122 | 0.27 | 0.177 | 16.667 | yes | yes | 0.120 | +1.74 |
| 64x64 | 64x64 | premul100 | mapped | 0.037 | 0.619 | 0.004 | 0.660 | 0.19 | 0.722 | 16.667 | yes | yes | 0.658 | +0.23 |
| 64x64 | 64x64 | premul100 | heap | 0.037 | 0.088 | 0.004 | 0.130 | 0.29 | 0.200 | 16.667 | yes | yes | 0.129 | +0.58 |
| 64x64 | 64x64 | premul25 | mapped | 0.037 | 0.535 | 0.004 | 0.576 | 0.37 | 0.646 | 16.667 | yes | yes | 0.574 | +0.27 |
| 64x64 | 64x64 | premul25 | heap | 0.037 | 0.029 | 0.005 | 0.071 | 0.41 | 0.094 | 16.667 | yes | yes | 0.070 | +2.09 |
| 256x256 | 256x256 | opaque | mapped | 0.523 | 9.088 | 0.077 | 9.691 | 0.11 | 9.987 | 16.667 | yes | yes | 9.659 | +0.33 |
| 256x256 | 256x256 | opaque | heap | 0.528 | 1.260 | 0.114 | 1.907 | 0.38 | 2.036 | 16.667 | yes | yes | 1.888 | +0.98 |
| 256x256 | 256x256 | premul100 | mapped | 0.524 | 9.890 | 0.088 | 10.504 | 0.15 | 10.825 | 16.667 | yes | yes | 10.493 | +0.10 |
| 256x256 | 256x256 | premul100 | heap | 0.528 | 1.431 | 0.122 | 2.089 | 0.31 | 2.198 | 16.667 | yes | yes | 2.071 | +0.87 |
| 256x256 | 256x256 | premul25 | mapped | 0.523 | 8.534 | 0.088 | 9.146 | 0.11 | 9.654 | 16.667 | yes | yes | 9.143 | +0.03 |
| 256x256 | 256x256 | premul25 | heap | 0.525 | 0.439 | 0.136 | 1.101 | 0.87 | 1.196 | 16.667 | yes | yes | 1.087 | +1.29 |
| 1920x120 | 1920x120 | opaque | mapped | 1.861 | 32.051 | 0.246 | 34.182 | 0.43 | 34.990 | 16.667 | no | no | 34.239 | -0.17 |
| 1920x120 | 1920x120 | opaque | heap | 1.872 | 4.372 | 0.210 | 6.459 | 2.36 | 6.748 | 16.667 | yes | yes | 6.541 | -1.26 |
| 1920x120 | 1920x120 | premul100 | mapped | 1.926 | 34.954 | 0.247 | 37.152 | 0.46 | 37.671 | 16.667 | no | no | 37.167 | -0.04 |
| 1920x120 | 1920x120 | premul100 | heap | 1.896 | 4.905 | 0.210 | 7.025 | 1.78 | 7.276 | 16.667 | yes | yes | 7.100 | -1.05 |
| 1920x120 | 1920x120 | premul25 | mapped | 1.924 | 30.049 | 0.221 | 32.213 | 0.26 | 32.779 | 16.667 | no | no | 32.201 | +0.04 |
| 1920x120 | 1920x120 | premul25 | heap | 1.909 | 1.537 | 0.192 | 3.662 | 6.87 | 3.829 | 16.667 | yes | yes | 3.717 | -1.49 |
| 960x540 | 960x540 | opaque | mapped | 4.361 | 72.468 | 0.707 | 77.488 | 0.21 | 78.206 | 16.667 | no | no | 77.348 | +0.18 |
| 960x540 | 960x540 | opaque | heap | 4.296 | 9.938 | 0.700 | 14.946 | 0.80 | 15.302 | 16.667 | yes | yes | 15.064 | -0.79 |
| 960x540 | 960x540 | premul100 | mapped | 4.332 | 78.522 | 0.717 | 83.555 | 0.08 | 84.141 | 16.667 | no | no | 83.586 | -0.04 |
| 960x540 | 960x540 | premul100 | heap | 4.156 | 11.112 | 0.680 | 15.976 | 0.92 | 16.418 | 16.667 | yes | yes | 16.188 | -1.31 |
| 960x540 | 960x540 | premul25 | mapped | 4.376 | 67.549 | 0.697 | 72.640 | 0.13 | 73.446 | 16.667 | no | no | 72.647 | -0.01 |
| 960x540 | 960x540 | premul25 | heap | 4.425 | 3.520 | 0.686 | 8.630 | 1.88 | 9.029 | 16.667 | yes | yes | 8.611 | +0.21 |
| 1920x1080 | 1920x1080 | opaque | mapped | 18.036 | 288.692 | 1.706 | 308.407 | 0.22 | 309.998 | 16.667 | no | no | 308.411 | -0.00 |
| 1920x1080 | 1920x1080 | opaque | heap | 16.683 | 39.339 | 1.717 | 57.797 | 5.65 | 61.534 | 16.667 | no | no | 59.102 | -2.21 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 18.104 | 314.276 | 1.725 | 334.157 | 0.18 | 337.034 | 16.667 | no | no | 334.221 | -0.02 |
| 1920x1080 | 1920x1080 | premul100 | heap | 16.886 | 43.728 | 1.654 | 62.139 | 5.49 | 66.607 | 16.667 | no | no | 63.601 | -2.30 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 17.994 | 270.335 | 1.750 | 290.082 | 0.09 | 292.227 | 16.667 | no | no | 289.705 | +0.13 |
| 1920x1080 | 1920x1080 | premul25 | heap | 16.787 | 13.711 | 1.677 | 32.232 | 12.44 | 36.325 | 16.667 | no | no | 33.080 | -2.56 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Table 5: the two paths new on this board and the mapped-source shadow blend beside them, cpu6 (ms, median of 5 runs), observed 2026-12-30; ratios inferred.

| case | shadow (mapped) | shadow-heapsrc-blend | shadow-heapsrc-copy | shadow-heapsrc | shadow-refresh | heapsrc / shadow |
|---|---|---|---|---|---|---|
| 64x64-opaque | 0.572 | 0.079 | 0.004 | 0.084 | 0.036 | 0.146 |
| 64x64-premul100 | 0.622 | 0.088 | 0.005 | 0.093 | 0.036 | 0.149 |
| 64x64-premul25 | 0.538 | 0.029 | 0.005 | 0.034 | 0.036 | 0.062 |
| 256x256-opaque | 9.147 | 1.275 | 0.098 | 1.378 | 0.514 | 0.151 |
| 256x256-premul100 | 9.974 | 1.436 | 0.116 | 1.551 | 0.519 | 0.156 |
| 256x256-premul25 | 8.631 | 0.438 | 0.135 | 0.573 | 0.514 | 0.066 |
| 1920x120-opaque | 32.278 | 4.373 | 0.208 | 4.593 | 1.961 | 0.142 |
| 1920x120-premul100 | 35.144 | 4.883 | 0.214 | 5.099 | 2.003 | 0.145 |
| 1920x120-premul25 | 30.210 | 1.529 | 0.189 | 1.726 | 1.999 | 0.057 |
| 960x540-opaque | 72.910 | 9.939 | 0.693 | 10.638 | 4.432 | 0.146 |
| 960x540-premul100 | 79.131 | 11.052 | 0.692 | 11.746 | 4.444 | 0.148 |
| 960x540-premul25 | 68.184 | 3.453 | 0.693 | 4.150 | 4.465 | 0.061 |
| 1920x1080-opaque | 290.244 | 39.335 | 1.599 | 40.935 | 18.169 | 0.141 |
| 1920x1080-premul100 | 316.088 | 43.688 | 1.786 | 45.522 | 18.127 | 0.144 |
| 1920x1080-premul25 | 271.889 | 13.664 | 1.606 | 15.307 | 17.810 | 0.056 |

Table 6: shadow path on the Cortex-A73 core cpu6, today against earlier pages (ms, median of 5 runs; blend and copy are its parts), observed 2026-12-30; ratios inferred.

| case | shadow-blend | shadow-copy | shadow | 2026-12-27 shadow | 2026-12-28 shadow (cpu7) | today / 2026-12-27 |
|---|---|---|---|---|---|---|
| 64x64-opaque | 0.568 | 0.004 | 0.572 | 0.572 | 0.565 | 1.000 |
| 64x64-premul100 | 0.619 | 0.004 | 0.622 | 0.627 | 0.622 | 0.992 |
| 64x64-premul25 | 0.535 | 0.004 | 0.538 | 0.540 | 0.537 | 0.997 |
| 256x256-opaque | 9.083 | 0.062 | 9.147 | 9.174 | 9.058 | 0.997 |
| 256x256-premul100 | 9.896 | 0.077 | 9.974 | 10.083 | 9.973 | 0.989 |
| 256x256-premul25 | 8.527 | 0.102 | 8.631 | 8.661 | 8.632 | 0.996 |
| 1920x120-opaque | 32.030 | 0.249 | 32.278 | 32.350 | 31.934 | 0.998 |
| 1920x120-premul100 | 34.899 | 0.264 | 35.144 | 35.164 | 35.164 | 0.999 |
| 1920x120-premul25 | 30.009 | 0.193 | 30.210 | 30.237 | 30.192 | 0.999 |
| 1920x1080-opaque | 288.585 | 1.658 | 290.244 | 291.650 | 288.820 | 0.995 |
| 1920x1080-premul100 | 314.337 | 1.758 | 316.088 | 317.329 | 317.048 | 0.996 |
| 1920x1080-premul25 | 270.229 | 1.666 | 271.889 | 272.902 | 273.013 | 0.996 |

<details><summary>Output of scripts/precompose-bench-runs.py, cpu6 (all paths)</summary>

Table: precompose-bench over 5 runs, observed 2026-12-30T05:28:55Z to 2026-12-30T05:50:53Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.568 | 0.567-0.569 | 0.19 | 138.62 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.003-0.004 | 3.56 | 0.86 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.572 | 0.571-0.572 | 0.17 | 139.53 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.079 | 0.079-0.079 | 0.05 | 19.35 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 0.96 | 1.04 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.084 | 0.083-0.084 | 0.10 | 20.39 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 5 | 0.036 | 0.036-0.036 | 0.81 | 8.81 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.037 | 0.037-0.037 | 0.56 | 9.09 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.568 | 0.568-0.569 | 0.20 | 138.73 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 7.64 | 0.94 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.609 | 0.609-0.610 | 0.26 | 148.74 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.037 | 0.037-0.037 | 0.56 | 9.09 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.079 | 0.079-0.079 | 0.05 | 19.37 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.67 | 1.23 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.122 | 0.122-0.122 | 0.27 | 29.70 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.619 | 0.618-0.619 | 0.15 | 151.01 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 4.56 | 0.90 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.622 | 0.622-0.623 | 0.15 | 151.89 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.088 | 0.088-0.088 | 0.10 | 21.49 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.80 | 1.14 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.093 | 0.093-0.093 | 0.18 | 22.63 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 5 | 0.036 | 0.036-0.036 | 0.23 | 8.83 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.037 | 0.037-0.037 | 0.23 | 9.10 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.619 | 0.618-0.619 | 0.15 | 151.02 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 3.23 | 0.95 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.660 | 0.659-0.661 | 0.19 | 161.11 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.037 | 0.037-0.037 | 0.45 | 9.09 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.088 | 0.088-0.088 | 0.10 | 21.47 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 1.90 | 1.08 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.130 | 0.129-0.130 | 0.29 | 31.65 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.535 | 0.533-0.535 | 0.37 | 522.06 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 1.09 | 3.66 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.538 | 0.537-0.539 | 0.39 | 525.60 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 5 | 0.029 | 0.029-0.029 | 0.14 | 28.32 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 5 | 0.005 | 0.005-0.005 | 0.00 | 4.52 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 5 | 0.034 | 0.034-0.034 | 0.25 | 32.84 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 5 | 0.036 | 0.036-0.036 | 0.58 | 8.82 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.037 | 0.037-0.037 | 0.67 | 36.38 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.535 | 0.533-0.535 | 0.33 | 522.46 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 3.33 | 3.66 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.576 | 0.574-0.577 | 0.37 | 562.50 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.037 | 0.037-0.037 | 0.34 | 36.42 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.029 | 0.029-0.029 | 0.14 | 28.40 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.005 | 0.005-0.005 | 1.70 | 4.76 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.071 | 0.071-0.071 | 0.41 | 69.54 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 9.083 | 9.079-9.088 | 0.11 | 138.59 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.062 | 0.055-0.064 | 15.06 | 0.95 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 9.147 | 9.136-9.154 | 0.19 | 139.57 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.275 | 1.272-1.310 | 3.00 | 19.46 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.098 | 0.094-0.103 | 8.81 | 1.50 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.378 | 1.365-1.405 | 2.91 | 21.03 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 5 | 0.514 | 0.512-0.521 | 1.79 | 7.85 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.523 | 0.521-0.524 | 0.53 | 7.97 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.088 | 9.086-9.092 | 0.07 | 138.67 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.077 | 0.076-0.082 | 7.39 | 1.18 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 9.691 | 9.686-9.697 | 0.11 | 147.88 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.528 | 0.527-0.529 | 0.36 | 8.06 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.260 | 1.260-1.263 | 0.25 | 19.23 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.114 | 0.113-0.118 | 4.59 | 1.75 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 1.907 | 1.904-1.911 | 0.38 | 29.09 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 9.896 | 9.894-9.900 | 0.07 | 151.01 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.077 | 0.067-0.086 | 23.92 | 1.18 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 9.974 | 9.969-9.983 | 0.15 | 152.18 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.436 | 1.434-1.438 | 0.26 | 21.92 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.116 | 0.113-0.117 | 3.82 | 1.77 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.551 | 1.546-1.554 | 0.55 | 23.67 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 5 | 0.519 | 0.518-0.521 | 0.46 | 7.92 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.524 | 0.522-0.526 | 0.75 | 7.99 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.890 | 9.889-9.892 | 0.04 | 150.91 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.088 | 0.075-0.091 | 18.28 | 1.34 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 10.504 | 10.491-10.506 | 0.15 | 160.27 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.528 | 0.526-0.528 | 0.40 | 8.05 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.431 | 1.430-1.433 | 0.21 | 21.83 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.122 | 0.118-0.124 | 4.95 | 1.86 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 2.089 | 2.088-2.094 | 0.31 | 31.88 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 8.527 | 8.524-8.529 | 0.06 | 520.43 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.102 | 0.100-0.106 | 6.59 | 6.25 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 8.631 | 8.622-8.636 | 0.17 | 526.77 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 5 | 0.438 | 0.436-0.445 | 2.03 | 26.73 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 5 | 0.135 | 0.130-0.136 | 4.71 | 8.25 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 5 | 0.573 | 0.566-0.581 | 2.71 | 34.95 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 5 | 0.514 | 0.512-0.521 | 1.73 | 7.84 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 0.523 | 0.521-0.524 | 0.52 | 31.90 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 8.534 | 8.531-8.535 | 0.05 | 520.88 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.088 | 0.083-0.089 | 7.46 | 5.35 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 9.146 | 9.139-9.149 | 0.11 | 558.24 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 0.525 | 0.523-0.529 | 1.16 | 32.06 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.439 | 0.438-0.439 | 0.34 | 26.76 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.136 | 0.133-0.138 | 3.93 | 8.28 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 1.101 | 1.094-1.104 | 0.87 | 67.21 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 5 | 32.030 | 31.935-32.061 | 0.39 | 139.02 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 5 | 0.249 | 0.242-0.269 | 10.80 | 1.08 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 5 | 32.278 | 32.175-32.322 | 0.45 | 140.10 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 4.373 | 4.369-4.446 | 1.74 | 18.98 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.208 | 0.198-0.222 | 11.87 | 0.90 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 4.593 | 4.570-4.651 | 1.77 | 19.93 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 5 | 1.961 | 1.879-2.006 | 6.51 | 8.51 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 1.861 | 1.803-1.907 | 5.57 | 8.08 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 32.051 | 31.963-32.125 | 0.51 | 139.11 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.246 | 0.242-0.266 | 9.76 | 1.07 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 5 | 34.182 | 34.053-34.200 | 0.43 | 148.36 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 1.872 | 1.787-1.914 | 6.78 | 8.13 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 4.372 | 4.371-4.374 | 0.06 | 18.98 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.210 | 0.189-0.243 | 26.06 | 0.91 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 6.459 | 6.353-6.505 | 2.36 | 28.03 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 5 | 34.899 | 34.814-34.971 | 0.45 | 151.47 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 5 | 0.264 | 0.219-0.265 | 17.63 | 1.15 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 5 | 35.144 | 35.030-35.237 | 0.59 | 152.54 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 4.883 | 4.853-4.923 | 1.43 | 21.19 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.214 | 0.208-0.215 | 3.51 | 0.93 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 5.099 | 5.069-5.138 | 1.36 | 22.13 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 5 | 2.003 | 1.986-2.063 | 3.87 | 8.70 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 1.926 | 1.866-1.956 | 4.69 | 8.36 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 34.954 | 34.921-35.022 | 0.29 | 151.71 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.247 | 0.235-0.277 | 17.28 | 1.07 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 5 | 37.152 | 37.037-37.207 | 0.46 | 161.25 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 1.896 | 1.838-1.922 | 4.40 | 8.23 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 4.905 | 4.900-4.930 | 0.61 | 21.29 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.210 | 0.177-0.274 | 46.22 | 0.91 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 7.025 | 6.931-7.056 | 1.78 | 30.49 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 5 | 30.009 | 29.998-30.024 | 0.09 | 520.99 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 5 | 0.193 | 0.187-0.197 | 5.49 | 3.35 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 5 | 30.210 | 30.189-30.216 | 0.09 | 524.48 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 5 | 1.529 | 1.520-1.560 | 2.61 | 26.55 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 5 | 0.189 | 0.185-0.195 | 5.35 | 3.29 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 5 | 1.726 | 1.711-1.756 | 2.62 | 29.96 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 5 | 1.999 | 1.982-2.012 | 1.54 | 8.68 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 5 | 1.924 | 1.903-2.045 | 7.33 | 33.40 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 5 | 30.049 | 30.022-30.085 | 0.21 | 521.68 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 5 | 0.221 | 0.198-0.230 | 14.23 | 3.83 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 5 | 32.213 | 32.182-32.265 | 0.26 | 559.25 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 5 | 1.909 | 1.780-2.017 | 12.38 | 33.14 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 5 | 1.537 | 1.533-1.543 | 0.65 | 26.69 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 5 | 0.192 | 0.173-0.196 | 11.75 | 3.34 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 5 | 3.662 | 3.495-3.746 | 6.87 | 63.58 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 5 | 72.199 | 72.175-72.212 | 0.05 | 139.27 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 5 | 0.717 | 0.689-0.725 | 4.94 | 1.38 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 5 | 72.910 | 72.887-72.937 | 0.07 | 140.64 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 9.939 | 9.935-10.035 | 1.01 | 19.17 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 0.693 | 0.683-0.699 | 2.44 | 1.34 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 10.638 | 10.633-10.734 | 0.95 | 20.52 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 5 | 4.432 | 4.312-4.470 | 3.57 | 8.55 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 4.361 | 4.310-4.407 | 2.22 | 8.41 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 72.468 | 72.384-72.497 | 0.16 | 139.79 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.707 | 0.699-0.723 | 3.36 | 1.36 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 77.488 | 77.451-77.617 | 0.21 | 149.48 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 4.296 | 4.257-4.373 | 2.70 | 8.29 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 9.938 | 9.933-9.944 | 0.11 | 19.17 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.700 | 0.692-0.703 | 1.57 | 1.35 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 14.946 | 14.902-15.021 | 0.80 | 28.83 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 5 | 78.454 | 78.419-78.462 | 0.05 | 151.34 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 5 | 0.689 | 0.662-0.720 | 8.42 | 1.33 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 5 | 79.131 | 79.088-79.182 | 0.12 | 152.65 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 11.052 | 11.026-11.145 | 1.08 | 21.32 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 0.692 | 0.687-0.699 | 1.69 | 1.33 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 11.746 | 11.725-11.838 | 0.96 | 22.66 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 5 | 4.444 | 4.384-4.480 | 2.16 | 8.57 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 4.332 | 4.318-4.368 | 1.16 | 8.36 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 78.522 | 78.448-78.557 | 0.14 | 151.47 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.717 | 0.702-0.734 | 4.55 | 1.38 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 83.555 | 83.547-83.617 | 0.08 | 161.18 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 4.156 | 4.128-4.291 | 3.93 | 8.02 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 11.112 | 11.101-11.120 | 0.17 | 21.43 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.680 | 0.665-0.702 | 5.41 | 1.31 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 15.976 | 15.923-16.070 | 0.92 | 30.82 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 5 | 67.509 | 67.502-67.524 | 0.03 | 520.91 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 5 | 0.672 | 0.657-0.681 | 3.52 | 5.18 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 5 | 68.184 | 68.168-68.212 | 0.06 | 526.11 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 3.453 | 3.448-3.533 | 2.46 | 26.64 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 0.693 | 0.684-0.697 | 1.88 | 5.35 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 4.150 | 4.143-4.219 | 1.84 | 32.02 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 5 | 4.465 | 4.458-4.493 | 0.80 | 8.61 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 4.376 | 4.306-4.399 | 2.11 | 33.77 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 67.549 | 67.539-67.569 | 0.04 | 521.21 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.697 | 0.690-0.704 | 2.08 | 5.38 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 72.640 | 72.555-72.646 | 0.13 | 560.50 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 4.425 | 4.307-4.451 | 3.27 | 34.15 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 3.520 | 3.509-3.544 | 1.00 | 27.16 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.686 | 0.683-0.702 | 2.86 | 5.29 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 8.630 | 8.500-8.662 | 1.88 | 66.59 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 5 | 288.585 | 287.871-289.032 | 0.40 | 139.17 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 5 | 1.658 | 1.632-1.694 | 3.74 | 0.80 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 5 | 290.244 | 289.500-290.731 | 0.42 | 139.97 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 39.335 | 39.333-39.420 | 0.22 | 18.97 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 1.599 | 1.457-1.705 | 15.54 | 0.77 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 40.935 | 40.821-41.069 | 0.61 | 19.74 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 5 | 18.169 | 18.043-18.360 | 1.74 | 8.76 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 18.036 | 17.902-18.368 | 2.59 | 8.70 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 288.692 | 288.361-288.913 | 0.19 | 139.22 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.706 | 1.669-1.717 | 2.82 | 0.82 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 308.407 | 308.111-308.799 | 0.22 | 148.73 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 16.683 | 16.523-19.593 | 18.40 | 8.05 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 39.339 | 39.329-39.357 | 0.07 | 18.97 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.717 | 1.550-1.843 | 17.07 | 0.83 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 57.797 | 57.428-60.691 | 5.65 | 27.87 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 5 | 314.337 | 314.157-314.431 | 0.09 | 151.59 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 5 | 1.758 | 1.725-1.780 | 3.17 | 0.85 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 5 | 316.088 | 315.951-316.203 | 0.08 | 152.43 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 43.688 | 43.666-43.786 | 0.27 | 21.07 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 1.786 | 1.719-1.926 | 11.63 | 0.86 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 45.522 | 45.413-45.707 | 0.65 | 21.95 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 5 | 18.127 | 17.993-18.272 | 1.54 | 8.74 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 18.104 | 18.066-18.127 | 0.34 | 8.73 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 314.276 | 314.204-314.769 | 0.18 | 151.56 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.725 | 1.709-1.731 | 1.27 | 0.83 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 334.157 | 334.020-334.615 | 0.18 | 161.15 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 16.886 | 16.417-20.098 | 21.80 | 8.14 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 43.728 | 43.712-43.739 | 0.06 | 21.09 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.654 | 1.533-1.887 | 21.39 | 0.80 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 62.139 | 62.039-65.448 | 5.49 | 29.97 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 5 | 270.229 | 270.203-270.271 | 0.03 | 521.27 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 5 | 1.666 | 1.631-1.689 | 3.50 | 3.21 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 5 | 271.889 | 271.866-271.950 | 0.03 | 524.48 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 13.664 | 13.657-13.764 | 0.79 | 26.36 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.606 | 1.593-1.714 | 7.54 | 3.10 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 15.307 | 15.262-15.440 | 1.16 | 29.53 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 5 | 17.810 | 17.691-17.913 | 1.24 | 8.59 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 17.994 | 17.840-18.100 | 1.44 | 34.71 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 270.335 | 270.244-270.391 | 0.05 | 521.48 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.750 | 1.739-1.757 | 1.00 | 3.38 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 290.082 | 289.946-290.204 | 0.09 | 559.57 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 16.787 | 16.563-20.603 | 24.07 | 32.38 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 13.711 | 13.698-13.712 | 0.10 | 26.45 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.677 | 1.672-1.874 | 12.05 | 3.23 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 32.232 | 31.986-35.997 | 12.44 | 62.18 | n/a | n/a |

Verdict: OK, 5 runs, 225 cases

</details>

## What this shows

- **Frame period and sizes.** The frame period is 16.667 ms. The shadow-frame total fits it, on the median and on the
  largest single iteration alike, for 64x64 and 256x256 with the mapped source on both cores; for 64x64, 256x256 and
  1920x120 with the heap source on the A53; and for those and 960x540 with the heap source on the A73 (inferred).
- **Small margin at 960x540 on the A73.** `premul100` with the heap source takes 15.976 ms median and 16.418 ms at most,
  0.25 ms under the period (inferred). This is one pinned core doing nothing else, not a budget for an application.
- **Parts against the separate paths** (inferred; one-frame part against `shadow-refresh`, the `shadow` or
  `shadow-heapsrc` blend and copy): the blend parts agree within -1.20 to +3.72 %, the refresh parts within -8.18 to
  +3.23 %. The copy parts differ by up to 28 %, but the copy is at most 4.3 ms and under 2 % of a mapped-source total.
- **The overlay source decides most of the cost.** At 1920x1080 opaque the total is 360.5 ms (mapped) against 113.6 ms
  (heap) on the A53 and 308.4 against 57.8 ms on the A73 (observed 2026-12-30).
- **Run-to-run spread** of the total is under 2 % except: A53 1920x1080 heap source 2.4 to 5.3 %; A73 1920x1080 heap
  source 5.5 to 12.4 % (`premul25` per-run medians 31.99 to 36.00 ms) and 1920x120 heap source up to 6.9 % (observed
  2026-12-30). The cause was not measured.
- **Against the earlier pages** the `shadow` medians of the 12 shared cases are 0.970 to 1.005 times the earlier ones on
  the A53 and 0.989 to 1.012 times on the A73 (inferred; same core against 2026-12-27, the other core of the same type
  on 2026-12-28). `shadow-heapsrc`, `shadow-refresh`, the one-frame paths and the size 960x540 are new on this board.

## Logs

In [`precompose-bench-ok3572-c-2026-12-30/`](precompose-bench-ok3572-c-2026-12-30/): `bench-a53-run1.log` to
`run5.log` (cpu0) and `bench-a73-run1.log` to `run5.log` (cpu6), 225 `BENCH` lines each, each with a `-summary.txt`
(`Verdict: OK, 225 cases parsed from a well-formed v1 log; timings only, not a display result.` for all 10); the runs
tables `bench-a53-runs.txt` and `bench-a73-runs.txt` (`Verdict: OK, 5 runs, 225 cases` each); the frame-fit tables; and
[`raw/`](precompose-bench-ok3572-c-2026-12-30/raw/) (snapshots, PIN and RESTORE lines, state files, frequency and
temperature samples, per-run start and end lines, the driver).

## Not measured

The mapping's cache attribute; anything shown on the display; commit-to-latch time; cpu1 to cpu5 and cpu7; `schedutil`
during the runs; hardware performance counters; Weston's memory and GPU use; two or more cores sharing a frame.
