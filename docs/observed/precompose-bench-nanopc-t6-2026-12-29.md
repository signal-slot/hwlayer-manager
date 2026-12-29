# precompose-bench on the NanoPC-T6 (RK3588): shadow paths on cpu6 and cpu2, heapsrc and refresh under ondemand, observed 2026-12-29

`drm-harness precompose-bench` on the NanoPC-T6 (resource `nanopc-t6`), 6 runs per set, three sets: (A) the other
Cortex-A76 pair, on cpu6 (policy6), `--paths shadow,shadow-heapsrc,shadow-refresh,blend+sync,heap` under `performance`;
(B) another Cortex-A55 core, cpu2 (policy0), the same paths under `performance`; (C) cpu4 (policy4) under `ondemand`, the
governor as found, `--paths shadow,shadow-heapsrc,shadow-refresh` (`shadow` as the same-session base). Plan #502, item
`bench-t6-rest`. Earlier page with the same procedure (not modified):
[`precompose-bench-nanopc-t6-2026-12-27.md`](precompose-bench-nanopc-t6-2026-12-27.md), which measured cpu4 and cpu0
under `performance` (and `shadow,blend+sync,heap` under `ondemand`).

Tags: **observed 2026-12-29** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `66fb3edf05e9` (tip of `main` this item started from; harness unchanged) | observed 2026-12-29 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a` on host and on the board (the same hash as the 2026-12-27 page); `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` on host and on the board | observed 2026-12-29 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp`, both files made executable there before use; the directory was removed at the end | observed 2026-12-29 |
| Board / kernel | NanoPC-T6, Armbian, `Linux 6.18.55-current-rockchip64 #1 SMP PREEMPT Sat Oct 3 10:39:03 UTC 2026`; not rebooted | observed 2026-12-29 |
| DRM device | `/dev/dri/card0`; the bench needs no DRM master, nothing was stopped | observed 2026-12-29 |
| Command | `taskset -c CPU ./drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --paths PATHS > bench-SET-runN.log`; SET is `a76c6-perf` (CPU 6, PATHS = `shadow,shadow-heapsrc,shadow-refresh,blend+sync,heap`, 108 `BENCH` lines per log), `a55c2-perf` (CPU 2, same PATHS, 108 lines) or `a76c4-ondemand` (CPU 4, PATHS = `shadow,shadow-heapsrc,shadow-refresh`, 84 lines); N = 1..6; defaults otherwise: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; 100 iterations | observed 2026-12-29 |
| Runs | UTC: set A (cpu6, `performance`) 04:59:16 to 05:21:23; set B (cpu2, `performance`) 05:21:24 to 05:47:41; set C (cpu4, `ondemand`) 05:47:41 to 05:53:43. 18 runs, all exit 0, stderr empty. Per run times in [`raw/`](precompose-bench-nanopc-t6-2026-12-29/raw/) `run-*.meta` | observed 2026-12-29 |
| cpufreq governor | before: `ondemand` on all three policies (policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7), as on 2026-12-27. Set A: `PIN performance` for policy6, then `RESTORE ondemand ok`. Set B: `PIN performance` for policy0, then `RESTORE ondemand ok`. Set C ran with the governor as found, nothing written. After (final snapshot, 05:53:43 UTC): policy0 `ondemand`, policy4 `ondemand`, policy6 `ondemand` | observed 2026-12-29 |
| Clock before | policy0 (A55) 1800000 kHz; policy4 600000 kHz; policy6 408000 kHz (idle) | observed 2026-12-29 |
| Clock during | `scaling_cur_freq` of the benched core every 0.5 s. Set A (cpu6, `performance`): 2506 samples, all 2400000 kHz. Set B (cpu2, `performance`): 3099 samples, all 1800000 kHz. Set C (cpu4, `ondemand`): 685 samples, 684 at 2400000 kHz and 1 at 408000 kHz (the first sample, before the load). So `ondemand` sat at the maximum clock for the whole of set C's runs | observed 2026-12-29 |
| Clock after | final snapshot: policy0 600000 kHz, policy4 2400000 kHz (read at the end of set C, `ondemand` not yet ramped down), policy6 408000 kHz | observed 2026-12-29 |
| Temperature (SoC thermal zones, 7) | before the session 49.9 to 50.8 °C; after set A 54.5 to 55.5 °C; after set B 53.6 to 55.5 °C; after set C (final snapshot) 55.5 °C. During (all zones, all samples): set A 49.9 to 57.3 °C, set B 53.6 to 56.4 °C, set C 53.6 to 56.4 °C. Range over the session 49.9 to 57.3 °C | observed 2026-12-29 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)); not read in this session | not measured |
| Restored | governors back to `ondemand` (RESTORE ok for both pins, shown by the after snapshot above); no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no power cycle, no DRM, boot or udev setting changed | observed 2026-12-29 |
| Raw side files | [`raw/`](precompose-bench-nanopc-t6-2026-12-29/raw/): snapshots before and after each set and before and after the session, PIN and RESTORE lines, state files, frequency and temperature samples, start/end/exit per run, stderr per run | observed 2026-12-29 |

## Results

Logs: `bench-a76c6-perf-run1.log` to `-run6.log`, `bench-a55c2-perf-run1.log` to `-run6.log`,
`bench-a76c4-ondemand-run1.log` to `-run6.log` in
[`precompose-bench-nanopc-t6-2026-12-29/`](precompose-bench-nanopc-t6-2026-12-29/); each has a `-summary.txt`
(`python3 -I scripts/precompose-bench-summary.py`, all 18 exit 0, `Verdict: OK, 108 cases parsed from a well-formed v1
log` for sets A and B, `Verdict: OK, 84 cases parsed from a well-formed v1 log` for set C). Runs tables with min-max and
spread: `bench-a76c6-perf-runs.txt`, `bench-a55c2-perf-runs.txt`, `bench-a76c4-ondemand-runs.txt` (`python3 -I
scripts/precompose-bench-runs.py` over the six logs of a set, exit 0, `Verdict: OK, 6 runs, 108 cases` for A and B,
`Verdict: OK, 6 runs, 84 cases` for C). The runs script prints `n/a` in its ratio columns; every ratio below is computed
by hand from the medians (inferred). Each time is the median over the 6 runs of the per-run median of 100 blends (ms);
"(spread %)" is (max - min) / median of the six per-run medians. cpu4 and cpu0 columns are the medians of the 2026-12-27
page (`bench-a76-perf-runs.md`, `bench-a55-perf-runs.md`), read from its runs tables. `shadow-refresh` has its own covered
count (the full rectangle, four times the covered pixels for premul25), so its ns/px is per pixel of the rectangle and its
ratio is against `shadow-copy`.

Table 1: new paths on the other Cortex-A76 pair (cpu6) against cpu4 of 2026-12-27, performance governor, 6 runs each, blend times, observed 2026-12-29 (cpu4 column observed 2026-12-27; ratios inferred, computed).

| case | covered px | shadow ms cpu6 (spread %) | shadow ms cpu4 | cpu6 : cpu4 | shadow-heapsrc ms cpu6 | heapsrc cpu4 | refresh ms cpu6 (spread %) | refresh cpu4 | refresh ns/px cpu6 | blend+sync ms cpu6 | blend+sync cpu4 | heap ms cpu6 | heap cpu4 | shadow : heapsrc cpu6 | refresh : shadow-copy cpu6 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.318 (47.93) | 0.347 | 0.92 | 0.041 | 0.041 | 0.019 (76.56) | 0.019 | 4.56 | 1.037 | 1.037 | 0.038 | 0.038 | 7.8 | 6.3 |
| 64x64-premul100 | 4096 | 0.334 (47.27) | 0.332 | 1.01 | 0.045 | 0.044 | 0.022 (65.34) | 0.019 | 5.34 | 1.200 | 1.048 | 0.041 | 0.041 | 7.4 | 7.3 |
| 64x64-premul25 | 1024 | 0.141 (56.43) | 0.155 | 0.91 | 0.017 | 0.018 | 0.019 (42.19) | 0.022 | 4.56 | 0.318 | 0.320 | 0.015 | 0.015 | 8.3 | 6.3 |
| 256x256-opaque | 65536 | 5.082 (46.68) | 5.061 | 1.00 | 0.677 | 0.665 | 0.282 (78.62) | 0.280 | 4.31 | 16.391 | 16.383 | 0.608 | 0.607 | 7.5 | 4.9 |
| 256x256-premul100 | 65536 | 5.333 (20.80) | 5.301 | 1.01 | 0.708 | 0.709 | 0.285 (34.51) | 0.333 | 4.35 | 16.586 | 16.574 | 0.649 | 0.651 | 7.5 | 5.1 |
| 256x256-premul25 | 16384 | 2.246 (22.03) | 2.232 | 1.01 | 0.287 | 0.288 | 0.284 (0.51) | 0.284 | 4.34 | 5.013 | 5.008 | 0.225 | 0.226 | 7.8 | 4.8 |
| 1920x1080-opaque | 2073600 | 164.888 (5.63) | 163.901 | 1.01 | 21.019 | 21.065 | 8.839 (0.67) | 8.830 | 4.26 | 593.874 | 592.493 | 18.957 | 18.999 | 7.8 | 4.2 |
| 1920x1080-premul100 | 2073600 | 172.643 (3.26) | 170.380 | 1.01 | 22.973 | 23.001 | 8.826 (31.98) | 8.821 | 4.26 | 600.308 | 598.624 | 20.949 | 20.969 | 7.5 | 4.2 |
| 1920x1080-premul25 | 518400 | 72.115 (1.65) | 71.524 | 1.01 | 9.199 | 9.202 | 8.891 (0.80) | 8.864 | 4.29 | 170.024 | 170.128 | 7.156 | 7.157 | 7.8 | 4.3 |
| 1920x120-opaque | 230400 | 17.851 (7.62) | 17.772 | 1.00 | 2.303 | 2.353 | 0.973 (43.88) | 0.965 | 4.22 | 61.693 | 61.629 | 2.101 | 2.105 | 7.8 | 4.9 |
| 1920x120-premul100 | 230400 | 18.782 (1.06) | 18.685 | 1.01 | 2.514 | 2.502 | 0.975 (81.13) | 0.969 | 4.23 | 62.348 | 62.178 | 2.273 | 2.279 | 7.5 | 4.9 |
| 1920x120-premul25 | 57600 | 7.899 (1.09) | 7.847 | 1.01 | 1.001 | 1.001 | 0.980 (1.25) | 0.970 | 4.25 | 18.569 | 18.531 | 0.781 | 0.782 | 7.9 | 4.6 |

Table 2: new paths on another Cortex-A55 core (cpu2) against cpu0 of 2026-12-27, performance governor, 6 runs each, blend times, observed 2026-12-29 (cpu0 column observed 2026-12-27; ratios inferred, computed).

| case | covered px | shadow ms cpu2 (spread %) | shadow ms cpu0 | cpu2 : cpu0 | shadow-heapsrc ms cpu2 | heapsrc cpu0 | refresh ms cpu2 (spread %) | refresh cpu0 | refresh ns/px cpu2 | blend+sync ms cpu2 | blend+sync cpu0 | heap ms cpu2 | heap cpu0 | shadow : heapsrc cpu2 | refresh : shadow-copy cpu2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.458 (0.76) | 0.449 | 1.02 | 0.102 | 0.102 | 0.100 (1.75) | 0.096 | 24.35 | 0.860 | 0.839 | 0.099 | 0.099 | 4.5 | 33.3 |
| 64x64-premul100 | 4096 | 0.491 (1.01) | 0.481 | 1.02 | 0.112 | 0.112 | 0.100 (0.88) | 0.096 | 24.32 | 0.897 | 0.872 | 0.109 | 0.109 | 4.4 | 33.3 |
| 64x64-premul25 | 1024 | 0.401 (1.02) | 0.393 | 1.02 | 0.042 | 0.042 | 0.100 (0.88) | 0.096 | 24.35 | 0.502 | 0.492 | 0.038 | 0.038 | 9.5 | 33.3 |
| 256x256-opaque | 65536 | 7.384 (0.28) | 7.240 | 1.02 | 1.643 | 1.642 | 1.516 (0.33) | 1.463 | 23.14 | 13.726 | 13.376 | 1.576 | 1.575 | 4.5 | 24.1 |
| 256x256-premul100 | 65536 | 7.894 (0.23) | 7.738 | 1.02 | 1.785 | 1.787 | 1.517 (0.37) | 1.463 | 23.15 | 14.261 | 13.912 | 1.721 | 1.722 | 4.4 | 24.5 |
| 256x256-premul25 | 16384 | 6.466 (0.19) | 6.331 | 1.02 | 0.654 | 0.652 | 1.517 (0.17) | 1.463 | 23.15 | 8.017 | 7.820 | 0.593 | 0.592 | 9.9 | 24.9 |
| 1920x1080-opaque | 2073600 | 230.874 (0.03) | 227.060 | 1.02 | 51.261 | 51.238 | 48.641 (0.07) | 47.036 | 23.46 | 434.252 | 426.137 | 50.219 | 50.195 | 4.5 | 38.9 |
| 1920x1080-premul100 | 2073600 | 246.118 (0.02) | 242.606 | 1.01 | 55.656 | 55.669 | 48.542 (0.05) | 47.075 | 23.41 | 451.335 | 440.533 | 55.127 | 54.953 | 4.4 | 38.4 |
| 1920x1080-premul25 | 518400 | 203.206 (0.03) | 199.080 | 1.02 | 20.087 | 20.106 | 46.736 (0.29) | 46.312 | 22.54 | 253.410 | 248.197 | 18.989 | 18.972 | 10.1 | 36.8 |
| 1920x120-opaque | 230400 | 25.746 (0.17) | 25.238 | 1.02 | 5.634 | 5.625 | 5.266 (0.73) | 5.083 | 22.85 | 48.120 | 47.295 | 5.527 | 5.525 | 4.6 | 41.8 |
| 1920x120-premul100 | 230400 | 27.535 (0.11) | 26.975 | 1.02 | 6.122 | 6.116 | 5.279 (0.15) | 5.082 | 22.91 | 49.993 | 48.965 | 5.954 | 5.948 | 4.5 | 42.2 |
| 1920x120-premul25 | 57600 | 22.595 (0.11) | 22.105 | 1.02 | 2.193 | 2.191 | 5.282 (0.24) | 5.087 | 22.92 | 28.109 | 27.518 | 2.055 | 2.054 | 10.3 | 41.9 |

Table 3: shadow, shadow-heapsrc and shadow-refresh on one Cortex-A76 core (cpu4), ondemand (as found) against the performance medians of 2026-12-27, 6 runs each, blend times, observed 2026-12-29 (performance columns observed 2026-12-27; ratios inferred, computed). "ondemand : perf" is the ondemand median over the performance median of the same path.

| case | covered px | shadow ms ondemand (spread %) | shadow ms perf 2026-12-27 | ondemand : perf | shadow-heapsrc ms ondemand (spread %) | shadow-heapsrc ms perf | ondemand : perf | shadow-refresh ms ondemand (spread %) | shadow-refresh ms perf | ondemand : perf | shadow : shadow-heapsrc ondemand |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.316 (51.43) | 0.347 | 0.91 | 0.041 (7.75) | 0.041 | 1.00 | 0.019 (76.56) | 0.019 | 1.00 | 7.7 |
| 64x64-premul100 | 4096 | 0.399 (33.32) | 0.332 | 1.20 | 0.046 (3.19) | 0.044 | 1.05 | 0.022 (29.34) | 0.019 | 1.16 | 8.7 |
| 64x64-premul25 | 1024 | 0.156 (20.34) | 0.155 | 1.01 | 0.018 (8.00) | 0.018 | 1.00 | 0.022 (29.34) | 0.022 | 1.00 | 8.7 |
| 256x256-opaque | 65536 | 5.067 (0.59) | 5.061 | 1.00 | 0.682 (4.79) | 0.665 | 1.03 | 0.333 (29.54) | 0.280 | 1.19 | 7.4 |
| 256x256-premul100 | 65536 | 5.325 (0.40) | 5.301 | 1.00 | 0.712 (0.78) | 0.709 | 1.00 | 0.284 (34.84) | 0.333 | 0.85 | 7.5 |
| 256x256-premul25 | 16384 | 2.247 (1.43) | 2.232 | 1.01 | 0.315 (9.26) | 0.288 | 1.09 | 0.334 (29.62) | 0.284 | 1.18 | 7.1 |
| 1920x1080-opaque | 2073600 | 162.076 (2.21) | 163.901 | 0.99 | 21.104 (0.26) | 21.065 | 1.00 | 8.758 (44.92) | 8.830 | 0.99 | 7.7 |
| 1920x1080-premul100 | 2073600 | 171.600 (3.34) | 170.380 | 1.01 | 23.180 (0.31) | 23.001 | 1.01 | 8.768 (0.39) | 8.821 | 0.99 | 7.4 |
| 1920x1080-premul25 | 518400 | 71.862 (0.32) | 71.524 | 1.00 | 9.260 (10.50) | 9.202 | 1.01 | 8.798 (0.64) | 8.864 | 0.99 | 7.8 |
| 1920x120-opaque | 230400 | 17.836 (0.54) | 17.772 | 1.00 | 2.352 (4.19) | 2.353 | 1.00 | 0.973 (0.42) | 0.965 | 1.01 | 7.6 |
| 1920x120-premul100 | 230400 | 18.767 (0.44) | 18.685 | 1.00 | 2.496 (5.92) | 2.502 | 1.00 | 1.143 (32.58) | 0.969 | 1.18 | 7.5 |
| 1920x120-premul25 | 57600 | 7.909 (0.53) | 7.847 | 1.01 | 1.061 (10.97) | 1.001 | 1.06 | 0.968 (38.28) | 0.970 | 1.00 | 7.5 |

## What this shows

- **cpu6 is cpu4.** The two A76 pairs agree to within 1 % on `shadow` in all large cases (1920x1080 opaque 164.9 against
  163.9 ms), on `shadow-heapsrc` (21.02 against 21.07 ms), `shadow-refresh` (8.84 against 8.83 ms, 4.26 ns/px) and
  `blend+sync` (593.9 against 592.5 ms). The `shadow : shadow-heapsrc` ratio is 7.4 to 8.3 on cpu6 (inferred), against
  7.4 to 8.6 on cpu4 (page of 2026-12-27). Table 1 shows the same noisy small cases (spread 42 to 81 % for 64x64 and
  256x256 `shadow` and `shadow-refresh`) on cpu6; the 1920x1080 opaque rows are 0.67 to 5.6 %. (observed numbers, ratios inferred)
- **cpu2 is cpu0, 1 to 4 % slower.** 1920x1080 opaque: `shadow` 230.9 against 227.1 ms (1.02), `shadow-heapsrc` 51.26
  against 51.24 ms, `shadow-refresh` 48.64 against 47.04 ms (23.5 against 22.7 ns/px), `blend+sync` 434.3 against
  426.1 ms (1.02), `heap` 50.22 against 50.20 ms. Spreads are 0.02 to 1.8 % in the large cases. The A55 refresh is
  still 38.9 times its `shadow-copy` for a full frame (inferred), as on cpu0 (37.7). Whether the 2 % is the core or the
  session was not separated (both cores run at 1800000 kHz). (observed numbers, ratios inferred)
- **`ondemand` against `performance` on cpu4 for the two new paths: no difference.** `shadow-heapsrc` is within 1 % for the
  six large cases and `shadow-refresh` within 1 % for the large cases with a small spread (1920x1080 premul100 and premul25,
  1920x120 opaque). The rows that differ (0.85 to 1.20) have a spread of 29 to 77 % in the `ondemand` set or are small
  `shadow-heapsrc` cases at 64x64 and 256x256 premul25 (spread 3 to 11 %, up to 1.09), so they are read as noise, not
  as a governor effect (inferred). The benched core was at 2400000 kHz for the whole of set C (see Session), so this is the
  same clock as under `performance`: the two governors ran at the same clock, which says nothing about a short run that
  starts from an idle core. The 100-iteration runs never did. `shadow : shadow-heapsrc` is 7.1 to 8.7 under `ondemand`
  (inferred). (observed numbers, conclusion inferred)
- **Not measured:** the mapping's cache attribute (above); hardware performance counters; the A55 cores cpu1 and cpu3 and the A76 cores cpu5 and cpu7; `ondemand` on the A55 cores for the two new paths; a pipeline that refreshes the
  shadow and blends in one frame.

A CPU blend is not hardware composition: nothing here was shown on the display, and every number is a CPU blend that never
counts toward M1, M2 or M3.
