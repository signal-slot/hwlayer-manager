# precompose-bench on the Armadillo-X2: one-frame cost after an idle gap, observed 2026-12-30

`drm-harness precompose-bench --gap-us` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53): the one-frame paths
`shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each a refresh, blend and copy
in one timed iteration, run back to back (gap 0) and with a 16667 us sleep before each iteration (`gap_us=16667`). Four
sets of 5 runs: gap 0 and gap 16667, each under the governor as found (`ondemand`, "default") and with `performance`
pinned ("performance"). **The runs are not pinned to a core** (the board has no `taskset`). Plan #504, item `paced-x2`.
Build and board conditions follow
[`precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) and the
layout follows [`precompose-bench-paced-ok3572-c-2026-12-30.md`](precompose-bench-paced-ok3572-c-2026-12-30.md) (neither
modified).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**.

**The gap is a fixed sleep before each iteration, not a display-locked schedule.** It is a minimum: timer slack and
wake-up add to it, and the start of an iteration has no relation to vblank (read from source). **The bench does not prove
that the core went idle** or lowered its clock. **This is CPU time only.** Nothing was committed or displayed; commit and
latch are not included. These are non-milestone timings of a CPU blend, which is not hardware composition, and this page
never counts toward M1, M2 or M3.

## Summary

The frame period is 16.667 ms (inferred from the 60.000 Hz of the active mode 1920x1080, observed 2026-12-30).
Comparisons, ratios and fits below are inferred from observed times.

- **Under the default `ondemand`, short iterations get slower when paced.** With a heap source the paced median total is
  1.15 to 1.22 times the back-to-back one at 64x64 and 256x256 (+0.03 to +0.89 ms). With a mapped source it is 1.07 to
  1.10 times at 64x64 and 1.02 to 1.08 times at 256x256. At 1920x120 it is 1.01 to 1.04 times (+0.29 to +0.54 ms). At
  960x540 and 1920x1080 it is 1.001 to 1.016 times, within the run-to-run spread.
- **The blend part carries it:** heap source, 64x64 and 256x256, the blend median is 1.33 to 1.36 times, about the ratio
  of the two clocks the policy has (1600000 / 1200000 = 1.33).
- **Under `performance`, pacing changes little:** 0.995 to 1.045 times. The largest ratios are at 256x256 with a
  heap source (1.02 to 1.045 times, +0.08 to +0.18 ms).
- **One fit changes:** 1920x120 `premul100`, heap source, default governor, by the largest iteration: 14.840 ms back to
  back, 17.405 ms paced. Its median still fits (14.833 ms). No fit changes under `performance`.
- **What fits the frame period when paced** (of the sizes tested, by both median and largest iteration):

| governor | source | opaque | premul100 | premul25 |
| --- | --- | --- | --- | --- |
| default (`ondemand`) | mapped | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |
| default (`ondemand`) | heap | 64x64, 256x256, 1920x120 | 64x64, 256x256 | 64x64, 256x256, 1920x120 |
| `performance` | mapped | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |
| `performance` | heap | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |

  960x540 and 1920x1080 fit in no set, for either source.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `cd25d2a04044` (the task's snapshot of `main`; harness and scripts unchanged) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; the board's sha256 equalled the host's ([`raw/binaries.sha256`](precompose-bench-paced-armadillo-x2-2026-12-30/raw/binaries.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory under `/root`, removed at the end | observed 2026-12-30 |
| Board / kernel | Armadillo-X2, Linux 6.12.105-0-at; one cpufreq policy (cpu0-3), 1200000 and 1600000 kHz | observed 2026-12-30 |
| `ondemand` tunables | `sampling_rate` 8000 us, `up_threshold` 95, `io_is_busy` 0 | observed 2026-12-30 |
| Idle states | `psci_idle`: `WFI` (latency 1 us) and `cpu-pd-wait` (latency 1500 us) | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`imx-drm`), CRTC 1920x1080 @ 60.000 Hz (the `probe` example, reads only, before the session); log header `output=1920x1080 format=XR24` | observed 2026-12-30 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,1920x1080,960x540 --paths shadow-frame,shadow-frame-heapsrc [--gap-us 16667]`, all three kinds, 100 iterations (default). The sizes are the four default ones plus 960x540 | read from source (driver) |
| Order | 4 sets x 5 runs, interleaved: 5 rounds, each with one run of every set, in a different order. One run is one call of `precompose-bench-board-run.sh --runs 1 --cpu 0 --interval 1`, with `--pin-governor` in the performance sets. One session, 20:24:56 to 21:41:35 UTC | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-paced-armadillo-x2-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) | observed 2026-12-30 |
| CPU pinning | **none**: every meta file says `affinity=unpinned (no taskset)`. `--cpu 0` names the policy for the governor pin and the clock samples. Which core ran the bench was not recorded | observed 2026-12-30 |
| Results | 20 of 20 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` file empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-30 |
| Display client | none: no process held a `/dev/dri/` node in the scans before and after each of the 20 runs. Nothing was stopped | observed 2026-12-30 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock and temperature

The governor read `ondemand` in every snapshot before and after every run. The performance sets printed `PIN performance`
and `RESTORE ondemand ok` in all 10 runs; the default sets `pin=not requested`, `restore=not-pinned` (observed
2026-12-30). Temperatures are the lowest and highest of `soc-thermal` and `cpu-thermal` over the set's five runs, during
from the 1 s samples.

`time_in_state` was read before and after **each run** (the sets are interleaved) and summed over the set's five runs; it
includes setup, sleeps and the pixel check.

| set | governor before / during / after | time at 1600000 kHz | time at 1200000 kHz | frequency transitions | samples at 1600000 kHz | temperature before, during, after (°C) | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| gap 0, default | `ondemand` / `ondemand` / `ondemand` | 1014.59 s (99.4 %) | 5.66 s | 37 | 1003 of 1008 | 48 to 52, 48 to 53, 50 to 53 | observed 2026-12-30 |
| gap 16667, default | `ondemand` / `ondemand` / `ondemand` | 1097.47 s (85.6 %) | 184.28 s | 12444 | 1043 of 1269 | 50 to 52, 49 to 53, 50 to 52 | observed 2026-12-30 |
| gap 0, performance | `ondemand` / `performance` / `ondemand` | 1012.33 s (99.5 %) | 5.57 s | 28 | 1007 of 1007 | 50 to 52, 50 to 54, 50 to 53 | observed 2026-12-30 |
| gap 16667, performance | `ondemand` / `performance` / `ondemand` | 1266.65 s (99.6 %) | 5.53 s | 28 | 1257 of 1257 | 50 to 52, 49 to 53, 50 to 52 | observed 2026-12-30 |

- The runner's before and after snapshots read either 1200000 or 1600000 kHz; they are taken while the bench is not
  running (observed 2026-12-30).
- The small time at 1200000 kHz in the other three sets falls outside the pinned or loaded part of each run (inferred).
- cpuidle entry counts, summed over four cpus and the set's five runs (`WFI` / `cpu-pd-wait`): gap 0 default
  182980 / 176960, gap 16667 default 257471 / 241285, gap 0 performance 181560 / 177618, gap 16667 performance
  228346 / 233983 (observed 2026-12-30). The paced sets have more entries. These are counts over whole runs on all cpus:
  they do not show that the core running the bench was idle before a given iteration.

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`, each of the four sets (`<set>-runs.txt`): `Verdict: OK, 5 runs, 120 cases`.
- `scripts/precompose-bench-summary.py`, each of the 20 logs
  ([`bench-summary-verdicts.txt`](precompose-bench-paced-armadillo-x2-2026-12-30/bench-summary-verdicts.txt)):
  `Verdict: OK, 120 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Results

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). A difference is "beyond spread" when the ranges of the five per-run medians of the paced and the back-to-back set
do not overlap. The largest run-to-run spread of a total, (max - min) / median of the per-run medians, is 7.4 % in the
paced default set (1920x120 `premul25` heap) and about 3 % or less in the other three (inferred).

Table 1: one-frame shadow blend total, median / largest iteration in ms, gap 0 against gap_us=16667, observed 2026-12-30; medians of 5 runs, largest of 500 iterations.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance |
|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.654 / 0.840 | 0.717 / 0.839 | 0.654 / 0.765 | 0.658 / 0.697 |
| 64x64 | opaque | heap | 0.234 / 0.306 | 0.282 / 0.352 | 0.234 / 0.300 | 0.237 / 0.318 |
| 64x64 | premul100 | mapped | 0.692 / 0.830 | 0.763 / 0.870 | 0.692 / 0.820 | 0.696 / 0.848 |
| 64x64 | premul100 | heap | 0.246 / 0.357 | 0.298 / 0.402 | 0.246 / 0.391 | 0.249 / 0.323 |
| 64x64 | premul25 | mapped | 0.590 / 0.704 | 0.632 / 0.735 | 0.590 / 0.771 | 0.594 / 0.690 |
| 64x64 | premul25 | heap | 0.166 / 0.246 | 0.192 / 0.245 | 0.166 / 0.264 | 0.169 / 0.223 |
| 256x256 | opaque | mapped | 10.526 / 11.531 | 11.337 / 12.088 | 10.490 / 11.278 | 10.543 / 11.336 |
| 256x256 | opaque | heap | 3.780 / 4.423 | 4.543 / 5.009 | 3.741 / 4.055 | 3.816 / 4.246 |
| 256x256 | premul100 | mapped | 11.091 / 11.880 | 11.920 / 12.957 | 11.058 / 12.125 | 11.141 / 11.933 |
| 256x256 | premul100 | heap | 4.006 / 4.591 | 4.894 / 5.434 | 3.957 / 6.948 | 4.135 / 4.527 |
| 256x256 | premul25 | mapped | 9.453 / 10.133 | 9.650 / 10.560 | 9.438 / 10.149 | 9.484 / 10.151 |
| 256x256 | premul25 | heap | 2.637 / 3.049 | 3.049 / 3.366 | 2.621 / 2.885 | 2.724 / 3.089 |
| 1920x120 | opaque | mapped | 37.465 / 38.037 | 37.773 / 39.107 | 37.360 / 38.438 | 37.408 / 38.715 |
| 1920x120 | opaque | heap | 13.371 / 13.920 | 13.911 / 16.213 | 13.306 / 13.941 | 13.345 / 13.949 |
| 1920x120 | premul100 | mapped | 39.474 / 40.404 | 39.762 / 41.101 | 39.331 / 40.818 | 39.415 / 40.103 |
| 1920x120 | premul100 | heap | 14.336 / 14.840 | 14.833 / 17.405 | 14.267 / 15.348 | 14.332 / 14.994 |
| 1920x120 | premul25 | mapped | 33.344 / 34.789 | 33.731 / 34.679 | 33.248 / 35.314 | 33.314 / 36.143 |
| 1920x120 | premul25 | heap | 9.427 / 9.996 | 9.819 / 11.104 | 9.385 / 10.100 | 9.525 / 9.933 |
| 960x540 | opaque | mapped | 84.513 / 86.673 | 84.988 / 87.147 | 84.317 / 85.995 | 84.382 / 86.642 |
| 960x540 | opaque | heap | 30.690 / 33.844 | 31.068 / 33.348 | 30.599 / 32.143 | 30.611 / 31.256 |
| 960x540 | premul100 | mapped | 88.979 / 92.053 | 89.411 / 91.805 | 88.742 / 90.154 | 88.899 / 91.351 |
| 960x540 | premul100 | heap | 32.615 / 33.502 | 32.916 / 34.302 | 32.471 / 33.405 | 32.460 / 33.413 |
| 960x540 | premul25 | mapped | 75.652 / 78.508 | 76.077 / 77.289 | 75.504 / 78.843 | 75.526 / 77.421 |
| 960x540 | premul25 | heap | 21.864 / 22.525 | 22.207 / 24.297 | 21.854 / 22.909 | 21.855 / 22.911 |
| 1920x1080 | opaque | mapped | 338.213 / 341.405 | 338.995 / 342.353 | 336.584 / 339.343 | 336.830 / 346.386 |
| 1920x1080 | opaque | heap | 122.719 / 124.715 | 123.685 / 125.630 | 122.374 / 126.352 | 122.191 / 124.350 |
| 1920x1080 | premul100 | mapped | 355.843 / 360.873 | 356.373 / 360.742 | 354.452 / 360.954 | 354.244 / 359.456 |
| 1920x1080 | premul100 | heap | 129.216 / 131.135 | 129.931 / 133.884 | 128.712 / 132.345 | 128.691 / 130.104 |
| 1920x1080 | premul25 | mapped | 301.820 / 306.707 | 302.806 / 307.665 | 300.888 / 306.005 | 300.875 / 304.670 |
| 1920x1080 | premul25 | heap | 87.094 / 89.096 | 87.577 / 89.716 | 86.567 / 87.692 | 86.165 / 87.706 |

Table 2: one-frame shadow blend total, gap_us=16667 over gap 0 under the same governor, observed 2026-12-30; ratios and "beyond spread" inferred.

| size | kind | source | default: ratio of medians, of largest, beyond spread | performance: ratio of medians, of largest, beyond spread |
|---|---|---|---|---|
| 64x64 | opaque | mapped | 1.097, 0.999, yes | 1.007, 0.911, yes |
| 64x64 | opaque | heap | 1.206, 1.151, yes | 1.014, 1.060, yes |
| 64x64 | premul100 | mapped | 1.103, 1.049, yes | 1.007, 1.035, yes |
| 64x64 | premul100 | heap | 1.215, 1.127, yes | 1.012, 0.827, yes |
| 64x64 | premul25 | mapped | 1.071, 1.044, yes | 1.006, 0.895, yes |
| 64x64 | premul25 | heap | 1.153, 0.994, yes | 1.019, 0.843, yes |
| 256x256 | opaque | mapped | 1.077, 1.048, yes | 1.005, 1.005, yes |
| 256x256 | opaque | heap | 1.202, 1.132, yes | 1.020, 1.047, yes |
| 256x256 | premul100 | mapped | 1.075, 1.091, yes | 1.008, 0.984, yes |
| 256x256 | premul100 | heap | 1.222, 1.184, yes | 1.045, 0.652, yes |
| 256x256 | premul25 | mapped | 1.021, 1.042, yes | 1.005, 1.000, no |
| 256x256 | premul25 | heap | 1.156, 1.104, yes | 1.039, 1.071, yes |
| 1920x120 | opaque | mapped | 1.008, 1.028, yes | 1.001, 1.007, no |
| 1920x120 | opaque | heap | 1.040, 1.165, yes | 1.003, 1.001, no |
| 1920x120 | premul100 | mapped | 1.007, 1.017, yes | 1.002, 0.982, no |
| 1920x120 | premul100 | heap | 1.035, 1.173, yes | 1.005, 0.977, no |
| 1920x120 | premul25 | mapped | 1.012, 0.997, yes | 1.002, 1.023, no |
| 1920x120 | premul25 | heap | 1.042, 1.111, yes | 1.015, 0.983, no |
| 960x540 | opaque | mapped | 1.006, 1.005, no | 1.001, 1.008, no |
| 960x540 | opaque | heap | 1.012, 0.985, no | 1.000, 0.972, no |
| 960x540 | premul100 | mapped | 1.005, 0.997, no | 1.002, 1.013, no |
| 960x540 | premul100 | heap | 1.009, 1.024, no | 1.000, 1.000, no |
| 960x540 | premul25 | mapped | 1.006, 0.984, no | 1.000, 0.982, no |
| 960x540 | premul25 | heap | 1.016, 1.079, no | 1.000, 1.000, no |
| 1920x1080 | opaque | mapped | 1.002, 1.003, no | 1.001, 1.021, no |
| 1920x1080 | opaque | heap | 1.008, 1.007, no | 0.999, 0.984, no |
| 1920x1080 | premul100 | mapped | 1.001, 1.000, no | 0.999, 0.996, no |
| 1920x1080 | premul100 | heap | 1.006, 1.021, no | 1.000, 0.983, no |
| 1920x1080 | premul25 | mapped | 1.003, 1.003, no | 1.000, 0.996, no |
| 1920x1080 | premul25 | heap | 1.006, 1.007, no | 0.995, 1.000, no |

Table 3: fits in the frame period 16.667 ms for the shadow blend, by median then by largest iteration, gap 0 against gap_us=16667, observed 2026-12-30; fits inferred.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance | paced changes a fit |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul100 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul25 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | opaque | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 1920x120 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 1920x120 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 1920x120 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x120 | premul100 | heap | yes, yes | yes, no | yes, yes | yes, yes | default, largest: yes to no |
| 1920x120 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x120 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 960x540 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | opaque | heap | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | heap | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | heap | no, no | no, no | no, no | no, no | no |
| 1920x1080 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 1920x1080 | opaque | heap | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul100 | heap | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul25 | heap | no, no | no, no | no, no | no, no | no |

A fit is for the CPU work alone and does not say that a frame can be presented at 60 Hz. Only these five sizes were run.

## Parts, and what may explain the paced default time

Part medians, paced over back to back, per size over the three kinds (inferred; all part lines are in the `-runs.txt`
files).

Table 4: part medians, gap_us=16667 over gap 0 under the same governor, observed 2026-12-30; ratios inferred.

| size | source | default: refresh | default: blend | default: copy | performance: refresh | performance: blend | performance: copy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | mapped | 1.05 to 1.05 | 1.07 to 1.11 | 1.76 to 1.87 | 1.01 to 1.01 | 1.00 to 1.00 | 1.38 to 1.48 |
| 64x64 | heap | 1.05 to 1.05 | 1.34 to 1.35 | 1.51 to 1.59 | 1.01 to 1.01 | 1.00 to 1.01 | 1.15 to 1.21 |
| 256x256 | mapped | 1.02 to 1.05 | 1.02 to 1.07 | 1.32 to 1.53 | 1.01 to 1.02 | 1.00 to 1.00 | 1.20 to 1.27 |
| 256x256 | heap | 1.04 to 1.05 | 1.33 to 1.36 | 1.50 to 1.63 | 1.01 to 1.02 | 1.02 to 1.05 | 1.38 to 1.58 |
| 1920x120 | mapped | 1.03 to 1.03 | 1.00 to 1.01 | 0.98 to 0.99 | 0.99 to 1.01 | 1.00 to 1.00 | 0.95 to 1.00 |
| 1920x120 | heap | 1.03 to 1.05 | 1.01 to 1.03 | 1.08 to 1.32 | 1.01 to 1.02 | 1.00 to 1.00 | 0.99 to 1.14 |
| 960x540 | mapped | 1.02 to 1.03 | 1.00 to 1.00 | 0.99 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 0.99 to 1.00 |
| 960x540 | heap | 1.02 to 1.02 | 1.00 to 1.00 | 0.98 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 0.98 to 1.00 |
| 1920x1080 | mapped | 1.01 to 1.01 | 1.00 to 1.00 | 0.89 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 0.89 to 1.00 |
| 1920x1080 | heap | 1.00 to 1.01 | 1.00 to 1.00 | 1.09 to 1.12 | 1.00 to 1.00 | 1.00 to 1.00 | 0.99 to 1.00 |

- **Clock: inferred.** Only in the paced default set did the policy change frequency often (12444 transitions against 28
  to 37) and spend 14 % of its time at 1200000 kHz. The 16667 us sleep is about twice `sampling_rate`, so `ondemand` can
  lower the clock during it, and a short iteration ends before the clock is raised again. The clock of a single iteration
  was not measured.
- **The refresh, which reads the mapping, grows less** (1.06 times at most, inferred): that it is bound by memory more than by the
  core clock is inferred.
- **The copy at 64x64 and 256x256 also grows under `performance`** (1.15 to 1.58 times), so the clock does not explain
  that. The absolute amounts are small. The cause (caches, write buffers, wake-up) is not measured.
- One back-to-back `performance` iteration of 256x256 `premul100` heap took 6.948 ms against a 3.957 ms median (observed
  2026-12-30); the cause is not measured.

## Logs

In [`precompose-bench-paced-armadillo-x2-2026-12-30/`](precompose-bench-paced-armadillo-x2-2026-12-30/): `bench-<set>-run<1..5>.log` for the sets `g0-def`,
`g16667-def`, `g0-perf` and `g16667-perf` (`r<N>` in a driver label is run N here); per set `-runs.txt` and
`-frame-fit.txt` (the output of `scripts/precompose-frame-fit.py --refresh-hz 60`, whose `separate sum` columns read
`n/a` because the separate paths were not run); `bench-summary-verdicts.txt`; and [`raw/`](precompose-bench-paced-armadillo-x2-2026-12-30/raw/): the driver, its
progress and end lines, the sha256 sums, and per set `-conditions.txt` (the runner's meta, `.DONE`, PIN, RESTORE, state
and snapshot files of its five runs, and the driver's load, DRM client, `time_in_state` and cpuidle lines) and
`-samples.txt` (clock and temperature samples), each part headed by its file name.

## Not measured

The in-place `blend+sync` beside the shadow paths, paced: not measured.
Also not measured: a display-locked schedule; any gap other than 0 and 16667 us; the clock or idle state of
a single iteration; which core ran the bench, and a run pinned to one core; anything shown on the display; commit-to-latch
time; the mapping's cache attribute; the separate shadow paths when paced; sizes other than these five; other governors.

## Left as found

Governor read back as `ondemand`; no `drm-harness`, runner or driver process left; the temporary directory removed; no
package installed, no module loaded, no reboot, no boot, udev or DRM setting changed (observed 2026-12-30).
