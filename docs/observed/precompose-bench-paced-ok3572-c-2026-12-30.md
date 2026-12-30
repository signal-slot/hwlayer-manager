# precompose-bench on the OK3572-C, one-frame cost after an idle gap on an A53 and an A73 core, observed 2026-12-30

`drm-harness precompose-bench --gap-us` on the Forlinx OK3572-C (RK3572): the one-frame paths `shadow-frame` (mapped
overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each a refresh, blend and copy in one timed
iteration, run back to back (gap 0) and with a 16667 us sleep before each iteration (`gap_us=16667`). One Cortex-A53
core (cpu0) and one Cortex-A73 core (cpu6). Four sets per core, 5 runs per set: gap 0 and gap 16667, each under the
default governor (`schedutil`, "default") and with `performance` pinned for the benchmarked core ("performance"). Plan
#504, item `paced-ok3572`. Build, cores and board conditions follow
[`precompose-bench-fit-bounds-ok3572-c-2026-12-30.md`](precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) (not
modified).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**.

**The gap is a fixed sleep before each iteration** (so, between two iterations, after the previous one), **not a
display-locked schedule**: the start of an iteration has no relation to vblank, and the sleep is the least gap (timer
slack and wake-up add to it, read from source). **This is CPU time only.** Nothing was committed or displayed; commit
and latch are not included. These are non-milestone timings of a CPU blend, which is not hardware composition, and this
page never counts toward M1, M2 or M3.

## Summary

The frame period is 16.667 ms (HDMI-A-1 1920x1080 at 60 Hz: pixel clock 148500 kHz over 2200 x 1125, observed
2026-12-30). Comparisons, ratios and fits below are inferred from observed times.

- **Under `performance`, pacing changes little.** The median total at gap_us=16667 is 0.997 to 1.018 times the
  back-to-back one on the A53 and 0.995 to 1.024 times on the A73. Some of these differences exceed the run-to-run
  spread (5 of 18 cases on the A53, 9 of 18 on the A73); the largest is 0.57 ms (A73 960x540 `opaque`, mapped).
- **Under the default `schedutil`, short iterations get slower.** On the A53 the paced median is up to 1.21 times
  (mapped) and 1.39 times (heap) the back-to-back one; only 256x256 (both sources) and 640x360 (heap) differ beyond the
  spread. On the A73 it is up to 1.22 times (mapped, 256x256) and 1.59 times (heap, 256x256), and
  every heap-source case differs beyond the spread (+0.47 to +4.0 ms).
- **Long iterations are unaffected:** where the back-to-back total is about 29 ms or more on the A53, or 32 ms or more
  on the A73, the paced median is within 0.996 to 1.008 times it under either governor.
- **Fits.** On the A53 no size changes. On the A73 two cases change from fitting to not fitting, both at 960x540 with a
  heap source and only under the default governor:
  - `opaque`, by the largest iteration: 16.185 ms to 18.476 ms (the median still fits: 16.464 ms);
  - `premul100`, by the median: 16.241 ms to 17.221 ms. Its largest iteration already did not fit back to back
    (16.818 ms default, 16.862 ms performance).
  No case changes from not fitting to fitting, and no fit changes under `performance`.
- **Largest tested size that fits, by both median and largest iteration, in all four sets** (kind and source as given):
  mapped source 256x256 on both cores (640x360 does not fit); heap source 640x360 on the A53 and on the A73 for
  `opaque` and `premul100`, and 960x540 for `premul25` on the A73. A73 960x540 `opaque` heap fits in three sets of
  four, and `premul100` heap in none by the largest iteration.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `908fc8d9` (tip of `main` in the task's clone; a fetch from the remote failed, so a newer remote tip was not checked) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `73fa61471501a11508d1977b548d1a64317562f0b2ed89afe7d826287420d4d0`, equal on host and board | observed 2026-12-30 |
| Scripts | `precompose-bench-board-run.sh` sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`; `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` | observed 2026-12-30 |
| Board / kernel | OK3572-C, factory Buildroot image, Linux 6.12.58; policy0 = cpu0-3 (Cortex-A53), policy4 = cpu4-5 (Cortex-A53), policy6 = cpu6-7 (Cortex-A73) | observed 2026-12-30 |
| Command | `taskset -c <0 or 6> ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 256x256,640x360,960x540 --paths shadow-frame,shadow-frame-heapsrc [--gap-us 16667]`, all three kinds | read from source (driver) |
| Iterations | 100 per case (default). A run took about 50 to 95 s, a set of 5 runs 4 to 8 minutes | observed 2026-12-30 |
| Output | log header `output=1920x1080 format=XR24`. A DSI panel (1024x600, 56 Hz) was also lit | observed 2026-12-30 |
| Order | 8 sets x 5 runs, interleaved: 5 rounds, each with one run of each of the 8 sets, the order of the four settings and of the two cores changing between rounds. One run is one call of `precompose-bench-board-run.sh --runs 1 --interval 0.2`. No set ran as a block, so a slow temperature drift falls on all sets alike (inferred). The whole session was 15:41 to 16:29 UTC | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-paced-ok3572-c-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) from a `mktemp -d` directory on the board's root file system. The runner and its sampler were on cpu4, outside both benchmarked cpufreq policies | observed 2026-12-30 |
| Results | 40 of 40 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` file empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-30 |
| Display client | the factory Weston was running before and after every run and was not stopped. It gained 11 to 41 ticks (`utime`+`stime`) over the five runs of each set | observed 2026-12-30 |
| Idle states | none exposed: `cpuidle/current_driver` reads `none`, `current_governor` `menu`, and cpu0 and cpu6 have no `cpuidle/state*` directory, before the session; after it no CPU had a `cpuidle` directory and the driver still read `none` | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

## Conditions

Temperatures are the lowest and highest of the five SoC thermal zones over the five runs of the set: before and after
each run from the runner's snapshots, during from its 0.2 s samples. "Time at top clock" is the share of
`time_in_state` of the benchmarked core's policy between the start and end of each run (sleeps, setup and pixel check
included), summed over the five runs; the top is 2112000 kHz (A53) and 2208000 kHz (A73).

| core | set | governor before / during (benchmarked policy) / after | time at top clock | time at 1200000 kHz | samples at top clock | temperature before, during, after (°C) | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A53 cpu0 | gap 0, default | `schedutil` / `schedutil` / `schedutil` | 99.0 % | 0.5 % | 1460 of 1465 | 38.8 to 45.3, 38.8 to 46.2, 40.7 to 46.2 | observed 2026-12-30 |
| A53 cpu0 | gap 16667, default | `schedutil` / `schedutil` / `schedutil` | 69.5 % | 16.3 % | 1526 of 2210 | 39.8 to 45.3, 39.8 to 46.2, 40.7 to 45.3 | observed 2026-12-30 |
| A53 cpu0 | gap 0, performance | `schedutil` / `performance` / `schedutil` | 99.1 % | 0.5 % | 1464 of 1464 | 40.7 to 45.3, 40.7 to 46.2, 41.6 to 46.2 | observed 2026-12-30 |
| A53 cpu0 | gap 16667, performance | `schedutil` / `performance` / `schedutil` | 99.4 % | 0.3 % | 2180 of 2180 | 40.7 to 45.3, 39.8 to 46.2, 40.7 to 45.3 | observed 2026-12-30 |
| A73 cpu6 | gap 0, default | `schedutil` / `schedutil` / `schedutil` | 98.7 % | 1.2 % | 1165 of 1170 | 41.6 to 45.3, 41.6 to 47.2, 42.5 to 47.2 | observed 2026-12-30 |
| A73 cpu6 | gap 16667, default | `schedutil` / `schedutil` / `schedutil` | 64.1 % | 28.6 % | 1250 of 1937 | 41.6 to 45.3, 40.7 to 46.2, 41.6 to 45.3 | observed 2026-12-30 |
| A73 cpu6 | gap 0, performance | `schedutil` / `performance` / `schedutil` | 98.8 % | 1.2 % | 1170 of 1170 | 41.6 to 45.3, 41.6 to 47.2, 42.5 to 47.2 | observed 2026-12-30 |
| A73 cpu6 | gap 16667, performance | `schedutil` / `performance` / `schedutil` | 99.3 % | 0.7 % | 1890 of 1890 | 41.6 to 46.2, 40.7 to 46.2, 41.6 to 46.2 | observed 2026-12-30 |

Clock before and after: `scaling_cur_freq` of the benchmarked policy read 1200000 kHz in every runner snapshot before and
after every run, except two of the five "after" snapshots of the A73 gap 16667 performance set, which read 2208000 kHz
(observed 2026-12-30). The snapshots are taken while the benchmarked core is not running the bench.

Governor lists of all three policies read `schedutil` before every run and after it; in the performance sets the runner
printed `PIN performance` and `RESTORE schedutil ok` for every run (20 of 20) (observed 2026-12-30). The lowest listed
frequency is 408000 kHz; no `time_in_state` increase below 1200000 kHz was seen on the benchmarked policies (observed
2026-12-30).

Left as found: all three governors `schedutil`, Weston still running, the temporary directory removed, no bench or
driver process left; no package or module installed, no reboot, no boot, DRM or udev setting changed
(observed 2026-12-30).

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`, each of the eight sets (`bench-<core>-<set>-runs.txt`):
  `Verdict: OK, 5 runs, 72 cases`.
- `scripts/precompose-bench-summary.py`, each of the 40 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 72 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Results

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). A difference is "beyond spread" when the ranges of the five per-run medians of the paced and the back-to-back set
do not overlap. The largest run-to-run spread of a total, (max - min) / median of the per-run medians, is 4.9 % in the
A53 paced default set and 2.5 % or less in the other seven sets (inferred).

Table 1: one-frame shadow blend total, A53 cpu0, median / largest iteration in ms, gap 0 against gap_us=16667, observed 2026-12-30; medians of 5 runs, largest of 500 iterations.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance |
|---|---|---|---|---|---|---|
| 256x256 | opaque | mapped | 11.302 / 12.791 | 13.709 / 15.113 | 11.308 / 11.979 | 11.374 / 12.062 |
| 256x256 | opaque | heap | 3.559 / 4.006 | 4.961 / 5.387 | 3.572 / 4.041 | 3.627 / 4.045 |
| 256x256 | premul100 | mapped | 11.949 / 12.800 | 13.956 / 15.202 | 11.972 / 12.777 | 12.020 / 12.687 |
| 256x256 | premul100 | heap | 3.790 / 4.149 | 5.261 / 6.157 | 3.781 / 4.088 | 3.850 / 4.224 |
| 256x256 | premul25 | mapped | 10.631 / 11.337 | 12.369 / 12.858 | 10.643 / 11.554 | 10.669 / 11.332 |
| 256x256 | premul25 | heap | 2.769 / 3.042 | 3.521 / 3.788 | 2.763 / 3.081 | 2.807 / 3.087 |
| 640x360 | opaque | mapped | 40.537 / 41.325 | 40.515 / 42.959 | 40.503 / 41.595 | 40.484 / 41.537 |
| 640x360 | opaque | heap | 13.255 / 13.902 | 15.170 / 16.399 | 13.238 / 13.813 | 13.228 / 13.975 |
| 640x360 | premul100 | mapped | 42.615 / 43.736 | 42.651 / 43.443 | 42.594 / 43.429 | 42.625 / 43.575 |
| 640x360 | premul100 | heap | 13.992 / 14.592 | 15.169 / 16.143 | 13.972 / 14.682 | 13.964 / 14.636 |
| 640x360 | premul25 | mapped | 37.699 / 38.716 | 37.706 / 38.611 | 37.671 / 38.420 | 37.662 / 38.557 |
| 640x360 | premul25 | heap | 9.999 / 10.688 | 12.316 / 12.862 | 9.988 / 10.657 | 9.960 / 10.573 |
| 960x540 | opaque | mapped | 90.841 / 91.652 | 91.032 / 92.354 | 90.928 / 92.092 | 90.940 / 91.842 |
| 960x540 | opaque | heap | 29.465 / 30.397 | 29.419 / 30.493 | 29.420 / 30.285 | 29.443 / 30.193 |
| 960x540 | premul100 | mapped | 95.733 / 97.042 | 95.600 / 96.562 | 95.644 / 98.960 | 95.530 / 96.688 |
| 960x540 | premul100 | heap | 31.093 / 32.473 | 31.174 / 32.073 | 31.121 / 33.312 | 31.171 / 31.892 |
| 960x540 | premul25 | mapped | 84.773 / 85.808 | 84.741 / 86.090 | 84.701 / 86.823 | 84.740 / 85.581 |
| 960x540 | premul25 | heap | 22.451 / 23.553 | 22.370 / 23.324 | 22.439 / 23.160 | 22.400 / 23.243 |

Table 2: one-frame shadow blend total, A73 cpu6, median / largest iteration in ms, gap 0 against gap_us=16667, observed 2026-12-30; medians of 5 runs, largest of 500 iterations.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance |
|---|---|---|---|---|---|---|
| 256x256 | opaque | mapped | 9.653 / 11.461 | 11.471 / 12.031 | 9.661 / 10.303 | 9.685 / 10.290 |
| 256x256 | opaque | heap | 1.966 / 2.155 | 3.124 / 3.223 | 1.984 / 2.161 | 2.005 / 2.122 |
| 256x256 | premul100 | mapped | 10.610 / 11.404 | 12.931 / 13.476 | 10.606 / 11.304 | 10.629 / 11.524 |
| 256x256 | premul100 | heap | 2.157 / 2.335 | 3.440 / 3.588 | 2.165 / 2.366 | 2.176 / 2.339 |
| 256x256 | premul25 | mapped | 9.164 / 9.972 | 10.833 / 11.428 | 9.177 / 10.111 | 9.203 / 9.949 |
| 256x256 | premul25 | heap | 1.122 / 1.246 | 1.595 / 1.704 | 1.121 / 1.292 | 1.148 / 1.279 |
| 640x360 | opaque | mapped | 34.420 / 35.212 | 34.572 / 35.496 | 34.404 / 35.181 | 34.545 / 35.221 |
| 640x360 | opaque | heap | 7.001 / 7.330 | 10.861 / 11.274 | 7.011 / 7.325 | 7.025 / 7.333 |
| 640x360 | premul100 | mapped | 37.192 / 38.076 | 37.394 / 38.329 | 37.231 / 37.987 | 37.366 / 38.285 |
| 640x360 | premul100 | heap | 7.360 / 7.726 | 11.374 / 11.702 | 7.345 / 7.742 | 7.372 / 7.695 |
| 640x360 | premul25 | mapped | 32.283 / 33.358 | 32.295 / 33.394 | 32.294 / 33.458 | 32.307 / 33.329 |
| 640x360 | premul25 | heap | 3.881 / 4.202 | 5.307 / 5.580 | 3.874 / 4.204 | 3.873 / 4.163 |
| 960x540 | opaque | mapped | 76.977 / 77.889 | 77.577 / 78.474 | 77.040 / 78.341 | 77.611 / 78.499 |
| 960x540 | opaque | heap | 15.510 / 16.185 | 16.464 / 18.476 | 15.512 / 16.177 | 15.453 / 16.021 |
| 960x540 | premul100 | mapped | 84.007 / 84.962 | 83.636 / 85.227 | 84.079 / 86.794 | 83.626 / 85.462 |
| 960x540 | premul100 | heap | 16.241 / 16.818 | 17.221 / 18.122 | 16.236 / 16.862 | 16.233 / 16.777 |
| 960x540 | premul25 | mapped | 72.711 / 73.755 | 72.555 / 73.548 | 72.617 / 74.227 | 72.535 / 73.639 |
| 960x540 | premul25 | heap | 8.632 / 9.279 | 11.802 / 12.301 | 8.639 / 9.269 | 8.634 / 9.230 |

Table 3: one-frame shadow blend total, A53 cpu0, gap_us=16667 over gap 0 under the same governor, observed 2026-12-30; ratios and "beyond spread" inferred.

| size | kind | source | default: ratio of medians, of largest, beyond spread | performance: ratio of medians, of largest, beyond spread |
|---|---|---|---|---|
| 256x256 | opaque | mapped | 1.213, 1.181, yes | 1.006, 1.007, no |
| 256x256 | opaque | heap | 1.394, 1.345, yes | 1.016, 1.001, yes |
| 256x256 | premul100 | mapped | 1.168, 1.188, yes | 1.004, 0.993, yes |
| 256x256 | premul100 | heap | 1.388, 1.484, yes | 1.018, 1.033, yes |
| 256x256 | premul25 | mapped | 1.164, 1.134, yes | 1.002, 0.981, yes |
| 256x256 | premul25 | heap | 1.272, 1.245, yes | 1.016, 1.002, yes |
| 640x360 | opaque | mapped | 0.999, 1.040, no | 1.000, 0.999, no |
| 640x360 | opaque | heap | 1.144, 1.180, yes | 0.999, 1.012, no |
| 640x360 | premul100 | mapped | 1.001, 0.993, no | 1.001, 1.003, no |
| 640x360 | premul100 | heap | 1.084, 1.106, yes | 0.999, 0.997, no |
| 640x360 | premul25 | mapped | 1.000, 0.997, no | 1.000, 1.004, no |
| 640x360 | premul25 | heap | 1.232, 1.203, yes | 0.997, 0.992, no |
| 960x540 | opaque | mapped | 1.002, 1.008, no | 1.000, 0.997, no |
| 960x540 | opaque | heap | 0.998, 1.003, no | 1.001, 0.997, no |
| 960x540 | premul100 | mapped | 0.999, 0.995, no | 0.999, 0.977, no |
| 960x540 | premul100 | heap | 1.003, 0.988, no | 1.002, 0.957, no |
| 960x540 | premul25 | mapped | 1.000, 1.003, no | 1.000, 0.986, no |
| 960x540 | premul25 | heap | 0.996, 0.990, no | 0.998, 1.004, no |

Table 4: one-frame shadow blend total, A73 cpu6, gap_us=16667 over gap 0 under the same governor, observed 2026-12-30; ratios and "beyond spread" inferred.

| size | kind | source | default: ratio of medians, of largest, beyond spread | performance: ratio of medians, of largest, beyond spread |
|---|---|---|---|---|
| 256x256 | opaque | mapped | 1.188, 1.050, yes | 1.003, 0.999, yes |
| 256x256 | opaque | heap | 1.589, 1.496, yes | 1.011, 0.982, yes |
| 256x256 | premul100 | mapped | 1.219, 1.182, yes | 1.002, 1.020, no |
| 256x256 | premul100 | heap | 1.594, 1.536, yes | 1.005, 0.989, yes |
| 256x256 | premul25 | mapped | 1.182, 1.146, yes | 1.003, 0.984, yes |
| 256x256 | premul25 | heap | 1.421, 1.367, yes | 1.024, 0.990, yes |
| 640x360 | opaque | mapped | 1.004, 1.008, yes | 1.004, 1.001, yes |
| 640x360 | opaque | heap | 1.551, 1.538, yes | 1.002, 1.001, no |
| 640x360 | premul100 | mapped | 1.005, 1.007, yes | 1.004, 1.008, yes |
| 640x360 | premul100 | heap | 1.545, 1.515, yes | 1.004, 0.994, no |
| 640x360 | premul25 | mapped | 1.000, 1.001, no | 1.000, 0.996, no |
| 640x360 | premul25 | heap | 1.368, 1.328, yes | 1.000, 0.990, no |
| 960x540 | opaque | mapped | 1.008, 1.008, yes | 1.007, 1.002, yes |
| 960x540 | opaque | heap | 1.061, 1.142, yes | 0.996, 0.990, no |
| 960x540 | premul100 | mapped | 0.996, 1.003, yes | 0.995, 0.985, yes |
| 960x540 | premul100 | heap | 1.060, 1.078, yes | 1.000, 0.995, no |
| 960x540 | premul25 | mapped | 0.998, 0.997, yes | 0.999, 0.992, no |
| 960x540 | premul25 | heap | 1.367, 1.326, yes | 0.999, 0.996, no |

Table 5: fits in the frame period 16.667 ms for the shadow blend, A53 cpu0, by median then by largest iteration, gap 0 against gap_us=16667, observed 2026-12-30; fits inferred.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance | paced changes a fit |
|---|---|---|---|---|---|---|---|
| 256x256 | opaque | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 640x360 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 640x360 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 640x360 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 640x360 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 640x360 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 640x360 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 960x540 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | opaque | heap | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | heap | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | heap | no, no | no, no | no, no | no, no | no |

Table 6: fits in the frame period 16.667 ms for the shadow blend, A73 cpu6, by median then by largest iteration, gap 0 against gap_us=16667, observed 2026-12-30; fits inferred.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance | paced changes a fit |
|---|---|---|---|---|---|---|---|
| 256x256 | opaque | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 640x360 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 640x360 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 640x360 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 640x360 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 640x360 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 640x360 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 960x540 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | opaque | heap | yes, yes | yes, no | yes, yes | yes, yes | default, largest: yes to no |
| 960x540 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | heap | yes, no | no, no | yes, no | yes, no | default, median: yes to no |
| 960x540 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |

## Where the paced default time goes, and what may explain it

Part medians, paced over back to back under the default governor (inferred; all part lines are in the `-runs.txt`
files):

- **The slowdown is mostly in the blend.** Heap source, 256x256: 1.68 to 1.72 times on the A53, 1.77 to 1.80 on the
  A73. Heap source, 640x360, A73: 1.74 to 1.76. Mapped source, 256x256: 1.16 to 1.22 on both cores. The refresh, which
  reads the mapping, grows less (1.13 to 1.16 at 256x256).
- **A73 960x540 `premul25`, heap source:** the blend is 1.74 times, against 1.08 to 1.09 for `opaque` and `premul100`.
  Its total goes from 8.632 to 11.802 ms and still fits.
- **Under `performance`** the blend parts are 0.996 to 1.029 times, the refresh parts 0.95 to 1.05 and the copy parts
  0.97 to 1.22 (the 1.1 to 1.2 ones are at 256x256, where a copy is well under 1 ms).

Explanations:

- **Clock ramp-up: inferred.** Recorded: in the paced default sets the benchmarked policy spent less time at its top
  clock (69.5 % on the A53, 64.1 % on the A73, against 98.7 % to 99.4 % in the other sets), and with `performance`
  pinned the slowdown is nearly gone. The record is per run, not per iteration, and includes the sleeps: the clock
  during any one timed iteration was not measured. That `schedutil` lowers the clock during the sleep and that a short
  iteration ends before it is back at the top is inferred.
- **Idle-state exit: not shown.** cpuidle exposes no state on this board (see Session). What the core or firmware does
  in the plain idle instruction was not measured.
- **Cold caches: not measured.** No cache counter was read. The small differences left under `performance` may come from
  caches or the wake-up path (inferred).

## Logs

In [`precompose-bench-paced-ok3572-c-2026-12-30/`](precompose-bench-paced-ok3572-c-2026-12-30/):
`bench-<a53|a73>-<g0|g16667>-<def|perf>-run<1..5>.log` (`r<N>` in a driver label is run N here); per set `-runs.txt`
and `-frame-fit.txt` (the output of `scripts/precompose-frame-fit.py --refresh-hz 60`, whose `separate sum` columns read
`n/a` because the separate paths were not run); `bench-summary-verdicts.txt`; and
[`raw/`](precompose-bench-paced-ok3572-c-2026-12-30/raw/): the driver, its progress and end lines, and per set
`-conditions.txt` (the runner's meta, `.DONE`, PIN, RESTORE, state and snapshot files of its five runs, and the driver's
load, Weston tick and `time_in_state` lines) and `-samples.txt` (clock and temperature samples), each part headed by its
file name.

## Not measured

The in-place `blend+sync` beside the shadow paths, paced: not measured.
A display-locked schedule; any gap other than 0 and 16667 us; the clock of a single iteration; anything shown on the
display; commit-to-latch time; the mapping's cache attribute; the separate shadow paths when
paced; sizes other than these three; cpu1 to cpu5 and cpu7; other governors; two or more cores sharing a frame.
