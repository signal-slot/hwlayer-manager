# precompose-bench on the Raspberry Pi 5: one-frame CPU blend after an idle gap, against back to back, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4),
core 2, paths `shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (heap overlay source), kinds `opaque`,
`premul100` and `premul25`, sizes 64x64, 256x256, 1920x120, 960x540 and 1920x1080. Four sets of 5 runs in one session:
no gap and `--gap-us 16667`, each under the governor as found (`ondemand`) and pinned to `performance`. Plan #504, item
`paced-rpi5`. Earlier pages ([`precompose-bench-rpi5-2026-12-30.md`](precompose-bench-rpi5-2026-12-30.md),
[`precompose-bench-fit-bounds-rpi5-2026-12-30.md`](precompose-bench-fit-bounds-rpi5-2026-12-30.md)) are not modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **inferred** (computed or concluded here),
**read from source**, **not measured**. Board identifiers are not written here.

These figures are CPU time only. Nothing was displayed, and commit and latch are not included.
A CPU blend is not hardware composition: this is non-milestone timing and never counts toward M1, M2 or M3.

`--gap-us N` is a minimum sleep (`std::thread::sleep`) before every timed iteration. The bench does not check that the
core went idle or lowered its clock (read from source: [`tools/drm-harness/README.md`](../../tools/drm-harness/README.md)).

## Result

- **Under `ondemand`, the paced median total is larger in all 30 rows** (inferred): 1.012 to 1.231 of back to back with
  the mapped overlay (+0.024 to +1.947 ms) and 1.106 to 1.418 with the heap overlay (+0.009 to +2.912 ms).
- **Under `performance`, the gap makes no difference of that kind** (inferred): paced over back to back is 0.993 to 1.003
  mapped and 0.974 to 1.013 heap; the difference is -0.085 to +0.051 ms.
- So on this board the extra cost of a paced frame goes away when the governor is pinned, which points at clock scaling
  (inferred). The clock at the moment of an iteration was **not measured**; the 1 Hz samples of the paced `ondemand` set
  range over 1.5 to 2.4 GHz (observed 2026-12-30).
- **Frame period 16.667 ms** (inferred from the active mode on HDMI-A-1, 1920x1080, pixel clock 148500 kHz, totals
  2200x1125, so 60.000 Hz; observed 2026-12-30,
  [`raw/obs-gap0-asfound-before-drm-state.txt`](precompose-bench-paced-rpi5-2026-12-30/raw/obs-gap0-asfound-before-drm-state.txt)).

## Which sizes fit the frame period when paced

Table 1: tested sizes whose paced blend total (refresh, blend, copy) fits 16.667 ms, gap_us=16667, observed 2026-12-30;
fits inferred. "Median" is the median over 5 runs of each run's `ns_median`; `ns_max` is the largest single iteration of
all 5 runs. Each entry is the largest tested size that fits; every smaller tested size fits too.

| governor | kind | source of the blend (shadow path) | median: largest that fits | ns_max: largest that fits |
|---|---|---|---|---|
| ondemand | opaque | mapped (`shadow-frame`) | 256x256 | 256x256 |
| ondemand | opaque | heap (`shadow-frame-heapsrc`) | 960x540 | 960x540 |
| ondemand | premul100 | mapped | 256x256 | 256x256 |
| ondemand | premul100 | heap | 960x540 | 960x540 |
| ondemand | premul25 | mapped | 960x540 | 1920x120 |
| ondemand | premul25 | heap | 1920x1080 | 960x540 |
| performance | opaque | mapped | 1920x120 | 256x256 |
| performance | opaque | heap | 960x540 | 960x540 |
| performance | premul100 | mapped | 1920x120 | 1920x120 |
| performance | premul100 | heap | 960x540 | 960x540 |
| performance | premul25 | mapped | 960x540 | 960x540 |
| performance | premul25 | heap | 1920x1080 | 1920x1080 |

Paced under `ondemand`, `opaque` and `premul100` fit up to 256x256 mapped and 960x540 heap by median; `premul25` fits up
to 960x540 mapped and 1920x1080 heap (inferred).

By `ns_max` under `ondemand`, pacing also takes `premul25` mapped 960x540 (14.962 to 17.645 ms) and heap 1920x1080
(13.895 to 18.126 ms) over the period (times observed 2026-12-30, fits inferred).

Against back to back under `ondemand`, pacing moves `opaque` and `premul100` mapped 1920x120 from fitting by median
(15.074 and 15.870 ms) to not fitting (16.874 and 17.817 ms) (times observed 2026-12-30, fits inferred). Sizes between
those tested are not measured.

## Paced against back to back, governor as found

Table 2: `ondemand`, one-frame blend totals, back to back and gap_us=16667, observed 2026-12-30; medians over 5 runs of
`ns_median`, `ns_max` over all 5 runs; differences, ratios (paced : b2b) and fits inferred.

| size | kind | source | back to back median ms | paced median ms | paced - b2b ms | paced : b2b | b2b ns_max ms | paced ns_max ms | paced fits (median / ns_max) |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.277 | 0.338 | +0.061 | 1.221 | 0.359 | 0.352 | yes / yes |
| 64x64 | opaque | heap | 0.055 | 0.077 | +0.022 | 1.396 | 0.069 | 0.090 | yes / yes |
| 64x64 | premul100 | mapped | 0.291 | 0.358 | +0.067 | 1.231 | 0.338 | 0.388 | yes / yes |
| 64x64 | premul100 | heap | 0.058 | 0.082 | +0.024 | 1.407 | 0.069 | 0.091 | yes / yes |
| 64x64 | premul25 | mapped | 0.117 | 0.141 | +0.024 | 1.204 | 0.141 | 0.159 | yes / yes |
| 64x64 | premul25 | heap | 0.033 | 0.041 | +0.009 | 1.263 | 0.045 | 0.054 | yes / yes |
| 256x256 | opaque | mapped | 4.319 | 5.133 | +0.815 | 1.189 | 4.841 | 5.764 | yes / yes |
| 256x256 | opaque | heap | 0.758 | 1.069 | +0.311 | 1.410 | 0.799 | 1.181 | yes / yes |
| 256x256 | premul100 | mapped | 4.544 | 5.425 | +0.881 | 1.194 | 5.092 | 5.900 | yes / yes |
| 256x256 | premul100 | heap | 0.808 | 1.145 | +0.337 | 1.418 | 0.910 | 1.334 | yes / yes |
| 256x256 | premul25 | mapped | 1.766 | 2.099 | +0.333 | 1.188 | 2.295 | 2.437 | yes / yes |
| 256x256 | premul25 | heap | 0.412 | 0.570 | +0.158 | 1.384 | 0.526 | 0.679 | yes / yes |
| 1920x120 | opaque | mapped | 15.074 | 16.874 | +1.800 | 1.119 | 15.741 | 18.653 | no / no |
| 1920x120 | opaque | heap | 2.569 | 3.640 | +1.071 | 1.417 | 2.716 | 4.019 | yes / yes |
| 1920x120 | premul100 | mapped | 15.870 | 17.817 | +1.947 | 1.123 | 16.428 | 19.605 | no / no |
| 1920x120 | premul100 | heap | 2.747 | 3.876 | +1.129 | 1.411 | 3.088 | 4.406 | yes / yes |
| 1920x120 | premul25 | mapped | 6.108 | 7.236 | +1.127 | 1.185 | 6.809 | 8.052 | yes / yes |
| 1920x120 | premul25 | heap | 1.360 | 1.860 | +0.500 | 1.368 | 1.795 | 2.113 | yes / yes |
| 960x540 | opaque | mapped | 34.393 | 36.333 | +1.940 | 1.056 | 35.375 | 38.153 | no / no |
| 960x540 | opaque | heap | 6.099 | 8.419 | +2.319 | 1.380 | 6.371 | 9.748 | yes / yes |
| 960x540 | premul100 | mapped | 36.219 | 38.010 | +1.792 | 1.049 | 40.558 | 40.075 | no / no |
| 960x540 | premul100 | heap | 6.650 | 9.041 | +2.391 | 1.360 | 7.138 | 10.050 | yes / yes |
| 960x540 | premul25 | mapped | 14.013 | 15.910 | +1.897 | 1.135 | 14.962 | 17.645 | yes / no |
| 960x540 | premul25 | heap | 3.334 | 4.407 | +1.073 | 1.322 | 3.773 | 4.862 | yes / yes |
| 1920x1080 | opaque | mapped | 137.755 | 139.521 | +1.767 | 1.013 | 143.311 | 141.906 | no / no |
| 1920x1080 | opaque | heap | 23.992 | 26.903 | +2.912 | 1.121 | 24.999 | 29.685 | no / no |
| 1920x1080 | premul100 | mapped | 145.296 | 147.077 | +1.781 | 1.012 | 146.102 | 150.961 | no / no |
| 1920x1080 | premul100 | heap | 25.867 | 28.618 | +2.751 | 1.106 | 26.639 | 31.336 | no / no |
| 1920x1080 | premul25 | mapped | 55.814 | 57.686 | +1.872 | 1.034 | 58.656 | 59.384 | no / no |
| 1920x1080 | premul25 | heap | 13.111 | 15.714 | +2.603 | 1.199 | 13.895 | 18.126 | yes / no |

## Paced against back to back, `performance` pinned

Table 3: `performance`, one-frame blend totals, back to back and gap_us=16667, observed 2026-12-30; same columns as
Table 2; differences, ratios and fits inferred.

| size | kind | source | back to back median ms | paced median ms | paced - b2b ms | paced : b2b | b2b ns_max ms | paced ns_max ms | paced fits (median / ns_max) |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.277 | 0.276 | -0.001 | 0.997 | 0.445 | 0.285 | yes / yes |
| 64x64 | opaque | heap | 0.055 | 0.054 | -0.001 | 0.983 | 0.070 | 0.058 | yes / yes |
| 64x64 | premul100 | mapped | 0.291 | 0.290 | -0.001 | 0.997 | 0.315 | 0.375 | yes / yes |
| 64x64 | premul100 | heap | 0.058 | 0.057 | -0.001 | 0.983 | 0.077 | 0.065 | yes / yes |
| 64x64 | premul25 | mapped | 0.117 | 0.116 | -0.001 | 0.993 | 0.142 | 0.123 | yes / yes |
| 64x64 | premul25 | heap | 0.033 | 0.032 | -0.001 | 0.974 | 0.047 | 0.047 | yes / yes |
| 256x256 | opaque | mapped | 4.317 | 4.322 | +0.004 | 1.001 | 4.813 | 4.779 | yes / yes |
| 256x256 | opaque | heap | 0.758 | 0.762 | +0.003 | 1.004 | 0.790 | 0.906 | yes / yes |
| 256x256 | premul100 | mapped | 4.542 | 4.546 | +0.004 | 1.001 | 5.071 | 5.092 | yes / yes |
| 256x256 | premul100 | heap | 0.807 | 0.811 | +0.004 | 1.005 | 0.883 | 0.984 | yes / yes |
| 256x256 | premul25 | mapped | 1.766 | 1.770 | +0.004 | 1.002 | 2.363 | 2.243 | yes / yes |
| 256x256 | premul25 | heap | 0.411 | 0.415 | +0.004 | 1.010 | 0.474 | 0.468 | yes / yes |
| 1920x120 | opaque | mapped | 15.071 | 15.072 | +0.001 | 1.000 | 15.885 | 17.776 | yes / no |
| 1920x120 | opaque | heap | 2.569 | 2.572 | +0.003 | 1.001 | 2.840 | 2.951 | yes / yes |
| 1920x120 | premul100 | mapped | 15.866 | 15.888 | +0.022 | 1.001 | 16.473 | 16.570 | yes / yes |
| 1920x120 | premul100 | heap | 2.754 | 2.754 | -0.001 | 1.000 | 3.362 | 2.989 | yes / yes |
| 1920x120 | premul25 | mapped | 6.108 | 6.123 | +0.016 | 1.003 | 6.779 | 6.678 | yes / yes |
| 1920x120 | premul25 | heap | 1.359 | 1.377 | +0.018 | 1.013 | 1.693 | 1.559 | yes / yes |
| 960x540 | opaque | mapped | 34.363 | 34.414 | +0.051 | 1.001 | 35.329 | 35.354 | no / no |
| 960x540 | opaque | heap | 6.092 | 6.129 | +0.037 | 1.006 | 6.563 | 6.984 | yes / yes |
| 960x540 | premul100 | mapped | 36.198 | 36.233 | +0.035 | 1.001 | 37.202 | 37.270 | no / no |
| 960x540 | premul100 | heap | 6.634 | 6.663 | +0.030 | 1.004 | 7.423 | 7.071 | yes / yes |
| 960x540 | premul25 | mapped | 14.019 | 14.039 | +0.020 | 1.001 | 14.853 | 14.909 | yes / yes |
| 960x540 | premul25 | heap | 3.325 | 3.353 | +0.028 | 1.008 | 3.705 | 3.790 | yes / yes |
| 1920x1080 | opaque | mapped | 137.685 | 137.703 | +0.018 | 1.000 | 138.773 | 140.152 | no / no |
| 1920x1080 | opaque | heap | 23.956 | 23.969 | +0.013 | 1.001 | 24.992 | 24.643 | no / no |
| 1920x1080 | premul100 | mapped | 145.299 | 145.213 | -0.085 | 0.999 | 147.981 | 147.861 | no / no |
| 1920x1080 | premul100 | heap | 25.791 | 25.801 | +0.010 | 1.000 | 28.446 | 26.783 | no / no |
| 1920x1080 | premul25 | mapped | 55.814 | 55.788 | -0.026 | 1.000 | 58.644 | 57.132 | no / no |
| 1920x1080 | premul25 | heap | 13.101 | 13.103 | +0.002 | 1.000 | 14.136 | 14.204 | yes / yes |

## Parts, and `ns_max`

Table 4: range over the 15 size and kind rows of paced : back to back, per timed part of the blend path, gap_us=16667,
observed 2026-12-30; all ratios inferred from the per-set medians (and `ns_max` in the last column).

| governor | source | refresh | blend | copy | total ns_max |
|---|---|---|---|---|---|
| ondemand | mapped | 1.018-1.172 | 1.007-1.246 | 0.996-1.313 | 0.981-1.193 |
| ondemand | heap | 1.013-1.196 | 1.095-1.607 | 1.003-1.364 | 1.176-1.530 |
| performance | mapped | 0.940-1.007 | 0.999-1.001 | 0.980-1.135 | 0.640-1.190 |
| performance | heap | 0.931-1.009 | 1.000-1.004 | 1.000-1.163 | 0.826-1.148 |

- The heap rows gain proportionally more than the mapped rows under `ondemand` (inferred). That fits work that scales with
  the core clock against work that waits on the mapping (inferred); it was not separated by a measurement.
- `ns_max` is one iteration out of 500, and under `performance` it moves both ways (inferred).
- `ondemand` total : `performance` total is 0.997 to 1.003 back to back and 1.013 to 1.431 paced (inferred).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `5bae63f30835`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 equal on host and board, as for the two scripts and the three helpers ([`binaries.sha256`](precompose-bench-paced-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-paced-rpi5-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home; removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; one cpufreq policy (cpu0-3), 1500000-2400000 kHz; not rebooted | observed 2026-12-30 |
| cpuidle | `current_driver` reads `none` and cpu2 has no `cpuidle` directory, so there are no cpuidle states to record | observed 2026-12-30 |
| DRM device | `/dev/dri/card1` is `vc4-drm`; log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans before and after each set (`raw/obs-*-drm-clients.txt`, all empty). The CRTC was active with a framebuffer allocated by `fbcon`. Nothing was stopped | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh`, `--cpu 2 --runs 5 --interval 1`, under `taskset -c 0,1,3` so the sampler stayed off core 2; it gave the bench `taskset -c 2`. The four sets ran from [`raw/driver.sh`](precompose-bench-paced-rpi5-2026-12-30/raw/driver.sh), started detached (`nohup setsid`) | observed 2026-12-30 |
| Privilege | `ondemand` sets as the session user; `performance` sets under passwordless sudo with `--pin-governor`, and [`raw/as-user.sh`](precompose-bench-paced-rpi5-2026-12-30/raw/as-user.sh) drops to the session user before the bench starts (the method of the fit-bounds page) | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc`, plus `--gap-us 16667` in the paced sets (full line in each `*-meta.txt`), 100 iterations (default) | observed 2026-12-30 |
| Order and length | `ondemand` back to back 17:11:52-17:16:44 UTC, `ondemand` paced 17:16:48-17:26:07, `performance` back to back 17:26:11-17:31:03, `performance` paced 17:31:07-17:40:10. About 58 s a run back to back and 112 s paced; 30 groups x 100 x 16.667 ms is 50 s of the difference (inferred) | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

### Governor, clock and temperature

Temperatures are `cpu-thermal` in °C.

| Set | governor before / during / after | clock kHz before; during; after | temperature °C before; during; after | Tag |
| --- | --- | --- | --- | --- |
| back to back, as found | ondemand / ondemand / ondemand | 1500000; 2400000 in 289 samples, 1500000 in 1; 1500000 | 46.85; 46.85-51.25; 49.60 | observed 2026-12-30 |
| paced, as found | ondemand / ondemand / ondemand | 1500000; 1500000 in 131, 1600000-2300000 in 151, 2400000 in 275 of 557; 2400000 | 49.05; 45.20-50.15; 47.40 | observed 2026-12-30 |
| back to back, pinned | ondemand / performance / ondemand | 1500000; 2400000 in all 292; 2400000 | 47.95; 46.85-50.70; 47.95 | observed 2026-12-30 |
| paced, pinned | ondemand / performance / ondemand | 1500000; 2400000 in all 541; 2400000 | 49.05; 45.75-50.70; 47.95 | observed 2026-12-30 |

Both pinned sets print `PIN performance` and `RESTORE ondemand ok`; the governor also read back `ondemand` after each
set ([`raw/driver.log`](precompose-bench-paced-rpi5-2026-12-30/raw/driver.log)). `vcgencmd get_throttled` read `0x0` before and after every set
(observed 2026-12-30).

## Runner verdicts and evaluation

Each set ended with `status=ok`, `runs_ok=5`, `runs=5`, `exit=0`; `restore=not-pinned` for the `ondemand` sets and
`restore=ok` for the pinned ones (observed 2026-12-30). All 20 runs exit 0 with an empty `.err`, so the pixel checks
passed (the bench fails a run whose check fails; read from source). Each set was evaluated on its own, never mixed with
another gap, with `precompose-bench-summary.py` (per run), `precompose-bench-runs.py` and
`precompose-frame-fit.py --refresh-hz 60`, all exit 0. Last lines of the four `runs.md`, verbatim:

```
Verdict: OK, 5 runs, 120 cases
Verdict: OK, 5 runs, 120 cases
Verdict: OK, 5 runs, 120 cases
Verdict: OK, 5 runs, 120 cases
```

Logs and tables: [`gap0-asfound/`](precompose-bench-paced-rpi5-2026-12-30/gap0-asfound/runs.md), [`gap16667-asfound/`](precompose-bench-paced-rpi5-2026-12-30/gap16667-asfound/runs.md),
[`gap0-performance/`](precompose-bench-paced-rpi5-2026-12-30/gap0-performance/runs.md), [`gap16667-performance/`](precompose-bench-paced-rpi5-2026-12-30/gap16667-performance/runs.md).
The frame-fit tables' `separate sum` columns read `n/a`: the separate paths were not run.

## Not measured

- Display: nothing was committed or shown. No presented composed frame, no commit-to-latch time.
- Whether the core went idle during a gap, its clock at each iteration, hardware counters and cache behaviour.
- Gaps other than 16667 us, sets repeated in another order, other cores.
- The in-place `blend+sync` path after a gap.

## Left as found

The governor read back `ondemand`; no bench, runner or sampler process was left; the board temporary directory was
removed; no package installed, no module loaded, no reboot, no boot, udev or DRM setting changed (observed 2026-12-30).
