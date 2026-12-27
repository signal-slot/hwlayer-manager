# precompose-bench on the NanoPC-T6 (RK3588): new shadow paths and shadow under ondemand and performance, observed 2026-12-27

`drm-harness precompose-bench` on the NanoPC-T6 (resource `nanopc-t6`), on one Cortex-A76 core (cpu4) and one
Cortex-A55 core (cpu0), 6 runs per set. Under `performance`: `--paths shadow,shadow-heapsrc,shadow-refresh,blend+sync,heap`
(the two opt-in paths `shadow-heapsrc` and `shadow-refresh` added by plan #500 item `bench-paths`). Under `ondemand`:
`--paths shadow,blend+sync,heap`. Plan #500, item `bench-t6-new`. Earlier page with the same procedure (default six paths,
`performance` only, not modified): [`precompose-bench-nanopc-t6-2026-12-26.md`](precompose-bench-nanopc-t6-2026-12-26.md).

Tags: **observed 2026-12-27** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `7a60bc633210` (tip of `main` this item started from; includes `shadow-heapsrc` and `shadow-refresh`) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, equal on host and on the board | observed 2026-12-27 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (with `precompose-board-conditions.sh`); the directory was removed at the end | observed 2026-12-27 |
| Board / kernel | NanoPC-T6, Armbian, `Linux 6.18.55-current-rockchip64 #1 SMP PREEMPT Sat Oct 3 10:39:03 UTC 2026`; devicetree compatible `friendlyarm,nanopc-t6 rockchip,rk3588`; not rebooted | observed 2026-12-27 |
| DRM device | `/dev/dri/card0` (`rockchip-drm`); the bench needs no DRM master, nothing was stopped | observed 2026-12-27 |
| Command | `taskset -c 4 ./drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --paths PATHS > bench-a76-GOV-runN.log` (A76) and the same with `taskset -c 0` (A55); GOV is `perf` (PATHS = `shadow,shadow-heapsrc,shadow-refresh,blend+sync,heap`, 108 `BENCH` lines per log) or `ondemand` (PATHS = `shadow,blend+sync,heap`, 60 lines); N = 1..6; defaults otherwise: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; 100 iterations | observed 2026-12-27 |
| Runs | UTC: A76 `performance` 20:22:00 to 20:44:01; A76 `ondemand` 20:44:01 to 21:04:59; A55 `performance` 21:04:59 to 21:30:49; A55 `ondemand` 21:30:50 to 21:53:02. 24 runs, all exit 0, stderr empty. Per run times in [`raw/`](precompose-bench-nanopc-t6-2026-12-27/raw/) `run-*.meta` | observed 2026-12-27 |
| cpufreq governor | before: `ondemand` on all three policies (policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7). A76 `performance` set: `PIN performance` for policy4, then `RESTORE ondemand ok`. A55 `performance` set: `PIN performance` for policy0, then `RESTORE ondemand ok`. The `ondemand` sets ran with the governor as found, nothing written. After (final snapshot, 21:53:02 UTC): policy0 `ondemand`, policy4 `ondemand`, policy6 `ondemand` | observed 2026-12-27 |
| Clock before | policy0 (A55) 1800000 kHz; policy4 and policy6 (A76) 408000 kHz (idle) | observed 2026-12-27 |
| Clock during | `scaling_cur_freq` of the benched core every 0.5 s. A76 `performance`: 2499 samples, all 2400000 kHz. A76 `ondemand`: 2379 samples, 2378 at 2400000 kHz and 1 at 408000 kHz. A55 `performance`: 3046 samples, all 1800000 kHz. A55 `ondemand`: 2618 samples, all 1800000 kHz. So `ondemand` sat at the maximum clock for the whole of the benched core's runs (the first sample of the A76 `ondemand` set was taken before the load) | observed 2026-12-27 |
| Clock after | policy0 1800000 kHz; policy4 and policy6 408000 kHz (idle, `ondemand` again) | observed 2026-12-27 |
| Temperature (SoC thermal zones, 7) | before the A76 runs 49.9 to 50.8 °C; after the A76 `performance` set 53.6 to 54.5 °C; after the A76 `ondemand` set 52.7 to 54.5 °C; after the A55 `performance` set 51.8 to 53.6 °C; after the A55 `ondemand` set (final snapshot) 51.8 to 52.7 °C. During (all zones, all samples): A76 `performance` 49.0 to 55.5 °C, A76 `ondemand` 51.8 to 55.5 °C, A55 `performance` 50.8 to 53.6 °C, A55 `ondemand` 50.8 to 53.6 °C. Range over the session 49.0 to 55.5 °C | observed 2026-12-27 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)); not read again in this session. The 2026-12-26 page recorded `smaps` flags and an absent `dma-coherent`, from which a write-combine mapping is inferred, not read | not measured (attribute), inferred |
| Restored | governors back to `ondemand` (RESTORE ok for both pins, shown by the after snapshot above); no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no power cycle, no DRM, boot or udev setting changed | observed 2026-12-27 |
| Raw side files | [`raw/`](precompose-bench-nanopc-t6-2026-12-27/raw/): snapshots before and after each set and before and after the session, PIN and RESTORE lines, state files, frequency and temperature samples, start/end/exit per run, stderr per run | observed 2026-12-27 |

An earlier attempt of this session (same harness, same sets) ran with `precompose-board-conditions.sh` not executable on the
board, so no pin, snapshot or sample was made; its logs were discarded and all four sets re-run from the start. Nothing of
it is in this page.

## Results

Logs: `bench-a76-perf-run1.log` to `-run6.log`, `bench-a76-ondemand-run1.log` to `-run6.log` and the same for `a55` in
[`precompose-bench-nanopc-t6-2026-12-27/`](precompose-bench-nanopc-t6-2026-12-27/); each has a `-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all 24 exit 0, `Verdict: OK, 108 cases parsed from a well-formed v1
log` for the `performance` logs, `Verdict: OK, 60 cases ...` for the `ondemand` logs). Runs tables with min-max and spread:
`bench-a76-perf-runs.md`, `bench-a76-ondemand-runs.md`, `bench-a55-perf-runs.md`, `bench-a55-ondemand-runs.md` in the same
directory (`python3 -I scripts/precompose-bench-runs.py` over the six logs of a set, exit 0, `Verdict: OK, 6 runs, 108 cases`
and `Verdict: OK, 6 runs, 60 cases`). The runs script prints `n/a` in its ratio columns because each path has its own case
name; every ratio below is computed by hand from its medians (inferred).

Each time is the median over the 6 runs of the per-run median of 100 blends (ms); "(spread %)" is
(max - min) / median of the six per-run medians. `shadow-heapsrc-blend`, `shadow-heapsrc-copy` and `shadow-heapsrc` (and
`shadow-blend`, `shadow-copy`, `shadow`) are lines from the same iterations, so the total is not the sum of the other two
medians exactly. `shadow-refresh` has its own covered count: it moves the whole rectangle (for premul25 the full
rectangle, four times the covered pixels of the blend lines), so its ns/px is per pixel of the rectangle and compares with
`shadow-copy`, not with the blend lines.

Table 1: new paths on one Cortex-A76 core (cpu4), performance governor, 6 runs, blend times, observed 2026-12-27 (ratios inferred, computed).

| case | covered px | shadow ms (spread %) | shadow-heapsrc-blend ms | shadow-heapsrc-copy ms | shadow-heapsrc ms (spread %) | heap ms | shadow-copy ms | shadow-refresh ms (spread %) | refresh ns/px | shadow-blend : heapsrc-blend | shadow : heapsrc | refresh : shadow-copy |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.347 (43.38) | 0.038 | 0.003 | 0.041 (8.45) | 0.038 | 0.004 | 0.019 (76.56) | 4.56 | 9.0 | 8.5 | 4.8 |
| 64x64-premul100 | 4096 | 0.332 (26.64) | 0.041 | 0.003 | 0.044 (4.61) | 0.041 | 0.003 | 0.019 (42.19) | 4.56 | 8.0 | 7.5 | 6.3 |
| 64x64-premul25 | 1024 | 0.155 (50.09) | 0.015 | 0.004 | 0.018 (19.20) | 0.015 | 0.004 | 0.022 (65.33) | 5.34 | 10.1 | 8.6 | 5.5 |
| 256x256-opaque | 65536 | 5.061 (47.52) | 0.608 | 0.057 | 0.665 (10.88) | 0.607 | 0.057 | 0.280 (78.15) | 4.28 | 8.2 | 7.6 | 4.9 |
| 256x256-premul100 | 65536 | 5.301 (1.68) | 0.653 | 0.057 | 0.709 (5.55) | 0.651 | 0.057 | 0.333 (29.32) | 5.08 | 8.0 | 7.5 | 5.8 |
| 256x256-premul25 | 16384 | 2.232 (1.72) | 0.226 | 0.062 | 0.288 (10.74) | 0.226 | 0.059 | 0.284 (34.50) | 4.33 | 9.6 | 7.8 | 4.8 |
| 1920x1080-opaque | 2073600 | 163.901 (2.22) | 18.994 | 2.059 | 21.065 (0.35) | 18.999 | 2.115 | 8.830 (1.30) | 4.26 | 8.5 | 7.8 | 4.2 |
| 1920x1080-premul100 | 2073600 | 170.380 (4.07) | 20.935 | 2.065 | 23.001 (0.67) | 20.969 | 2.108 | 8.821 (20.29) | 4.25 | 8.0 | 7.4 | 4.2 |
| 1920x1080-premul25 | 518400 | 71.524 (1.82) | 7.175 | 2.023 | 9.202 (10.94) | 7.157 | 2.045 | 8.864 (0.88) | 4.27 | 9.7 | 7.8 | 4.3 |
| 1920x120-opaque | 230400 | 17.772 (1.76) | 2.109 | 0.244 | 2.353 (4.59) | 2.105 | 0.199 | 0.965 (35.75) | 4.19 | 8.3 | 7.6 | 4.8 |
| 1920x120-premul100 | 230400 | 18.685 (1.87) | 2.305 | 0.196 | 2.502 (5.68) | 2.279 | 0.200 | 0.969 (36.01) | 4.21 | 8.0 | 7.5 | 4.8 |
| 1920x120-premul25 | 57600 | 7.847 (2.29) | 0.786 | 0.215 | 1.001 (16.25) | 0.782 | 0.213 | 0.970 (63.10) | 4.21 | 9.7 | 7.8 | 4.6 |

Table 2: new paths on one Cortex-A55 core (cpu0), performance governor, 6 runs, blend times, observed 2026-12-27 (ratios inferred, computed).

| case | covered px | shadow ms (spread %) | shadow-heapsrc-blend ms | shadow-heapsrc-copy ms | shadow-heapsrc ms (spread %) | heap ms | shadow-copy ms | shadow-refresh ms (spread %) | refresh ns/px | shadow-blend : heapsrc-blend | shadow : heapsrc | refresh : shadow-copy |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.449 (1.30) | 0.099 | 0.003 | 0.102 (0.00) | 0.099 | 0.003 | 0.096 (1.82) | 23.50 | 4.5 | 4.4 | 32.0 |
| 64x64-premul100 | 4096 | 0.481 (1.46) | 0.109 | 0.003 | 0.112 (0.26) | 0.109 | 0.003 | 0.096 (1.82) | 23.50 | 4.4 | 4.3 | 32.0 |
| 64x64-premul25 | 1024 | 0.393 (1.41) | 0.038 | 0.004 | 0.042 (0.70) | 0.038 | 0.003 | 0.096 (1.82) | 23.50 | 10.3 | 9.4 | 32.0 |
| 256x256-opaque | 65536 | 7.240 (1.23) | 1.578 | 0.062 | 1.642 (0.44) | 1.575 | 0.063 | 1.463 (2.29) | 22.32 | 4.5 | 4.4 | 23.2 |
| 256x256-premul100 | 65536 | 7.738 (1.28) | 1.720 | 0.062 | 1.787 (0.57) | 1.722 | 0.062 | 1.463 (2.11) | 22.33 | 4.5 | 4.3 | 23.6 |
| 256x256-premul25 | 16384 | 6.331 (1.35) | 0.592 | 0.060 | 0.652 (0.72) | 0.592 | 0.061 | 1.463 (2.25) | 22.33 | 10.6 | 9.7 | 24.0 |
| 1920x1080-opaque | 2073600 | 227.060 (0.82) | 49.892 | 1.327 | 51.238 (0.05) | 50.195 | 1.247 | 47.036 (1.82) | 22.68 | 4.5 | 4.4 | 37.7 |
| 1920x1080-premul100 | 2073600 | 242.606 (0.05) | 54.327 | 1.341 | 55.669 (0.07) | 54.953 | 1.263 | 47.075 (0.27) | 22.70 | 4.4 | 4.4 | 37.3 |
| 1920x1080-premul25 | 518400 | 199.080 (0.02) | 18.816 | 1.284 | 20.106 (0.55) | 18.972 | 1.266 | 46.312 (0.12) | 22.33 | 10.5 | 9.9 | 36.6 |
| 1920x120-opaque | 230400 | 25.238 (1.10) | 5.500 | 0.124 | 5.625 (0.20) | 5.525 | 0.126 | 5.083 (1.84) | 22.06 | 4.6 | 4.5 | 40.3 |
| 1920x120-premul100 | 230400 | 26.975 (1.30) | 5.987 | 0.128 | 6.116 (0.16) | 5.948 | 0.124 | 5.082 (1.88) | 22.06 | 4.5 | 4.4 | 41.0 |
| 1920x120-premul25 | 57600 | 22.105 (1.15) | 2.064 | 0.126 | 2.191 (0.28) | 2.054 | 0.126 | 5.087 (1.27) | 22.08 | 10.6 | 10.1 | 40.4 |

Table 3: shadow, blend+sync and heap on one Cortex-A76 core (cpu4), performance against ondemand governor, 6 runs each, blend times, observed 2026-12-27 (ratios inferred, computed). "ondemand : performance" is the ondemand median over the performance median of the same path.

| case | shadow ms perf (spread %) | shadow ms ondemand (spread %) | shadow ondemand : perf | blend+sync ms perf (spread %) | blend+sync ms ondemand (spread %) | blend+sync ondemand : perf | heap ms perf | heap ms ondemand | shadow : blend+sync perf | shadow : blend+sync ondemand |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 0.347 (43.38) | 0.347 (47.40) | 1.00 | 1.037 (66.32) | 1.034 (65.97) | 1.00 | 0.038 | 0.038 | 0.335 | 0.336 |
| 64x64-premul100 | 0.332 (26.64) | 0.331 (26.23) | 1.00 | 1.048 (67.26) | 1.044 (37.16) | 1.00 | 0.041 | 0.041 | 0.317 | 0.317 |
| 64x64-premul25 | 0.155 (50.09) | 0.140 (53.96) | 0.90 | 0.320 (65.60) | 0.317 (65.01) | 0.99 | 0.015 | 0.015 | 0.484 | 0.442 |
| 256x256-opaque | 5.061 (47.52) | 5.055 (45.58) | 1.00 | 16.383 (36.90) | 16.353 (36.72) | 1.00 | 0.607 | 0.606 | 0.309 | 0.309 |
| 256x256-premul100 | 5.301 (1.68) | 5.298 (0.55) | 1.00 | 16.574 (0.49) | 16.558 (0.72) | 1.00 | 0.651 | 0.650 | 0.320 | 0.320 |
| 256x256-premul25 | 2.232 (1.72) | 2.232 (1.06) | 1.00 | 5.008 (28.65) | 5.023 (27.66) | 1.00 | 0.226 | 0.226 | 0.446 | 0.444 |
| 1920x1080-opaque | 163.901 (2.22) | 161.157 (5.54) | 0.98 | 592.493 (2.19) | 590.827 (0.54) | 1.00 | 18.999 | 18.993 | 0.277 | 0.273 |
| 1920x1080-premul100 | 170.380 (4.07) | 172.213 (3.10) | 1.01 | 598.624 (0.42) | 596.796 (0.39) | 1.00 | 20.969 | 20.849 | 0.285 | 0.289 |
| 1920x1080-premul25 | 71.524 (1.82) | 71.138 (0.50) | 0.99 | 170.128 (4.71) | 168.487 (4.82) | 0.99 | 7.157 | 7.157 | 0.420 | 0.422 |
| 1920x120-opaque | 17.772 (1.76) | 17.722 (0.92) | 1.00 | 61.629 (1.68) | 61.470 (0.72) | 1.00 | 2.105 | 2.105 | 0.288 | 0.288 |
| 1920x120-premul100 | 18.685 (1.87) | 18.603 (0.48) | 1.00 | 62.178 (0.91) | 62.027 (0.48) | 1.00 | 2.279 | 2.275 | 0.301 | 0.300 |
| 1920x120-premul25 | 7.847 (2.29) | 7.825 (0.66) | 1.00 | 18.531 (1.55) | 18.548 (1.20) | 1.00 | 0.782 | 0.782 | 0.423 | 0.422 |

Table 4: shadow, blend+sync and heap on one Cortex-A55 core (cpu0), performance against ondemand governor, 6 runs each, blend times, observed 2026-12-27 (ratios inferred, computed). "ondemand : performance" is the ondemand median over the performance median of the same path.

| case | shadow ms perf (spread %) | shadow ms ondemand (spread %) | shadow ondemand : perf | blend+sync ms perf (spread %) | blend+sync ms ondemand (spread %) | blend+sync ondemand : perf | heap ms perf | heap ms ondemand | shadow : blend+sync perf | shadow : blend+sync ondemand |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 0.449 (1.30) | 0.450 (0.71) | 1.00 | 0.839 (1.50) | 0.841 (2.32) | 1.00 | 0.099 | 0.099 | 0.535 | 0.535 |
| 64x64-premul100 | 0.481 (1.46) | 0.482 (0.73) | 1.00 | 0.872 (1.51) | 0.872 (1.71) | 1.00 | 0.109 | 0.109 | 0.552 | 0.553 |
| 64x64-premul25 | 0.393 (1.41) | 0.394 (0.67) | 1.00 | 0.492 (1.30) | 0.490 (2.38) | 1.00 | 0.038 | 0.038 | 0.799 | 0.804 |
| 256x256-opaque | 7.240 (1.23) | 7.235 (0.21) | 1.00 | 13.376 (1.57) | 13.363 (0.77) | 1.00 | 1.575 | 1.576 | 0.541 | 0.541 |
| 256x256-premul100 | 7.738 (1.28) | 7.739 (0.27) | 1.00 | 13.912 (1.59) | 13.907 (0.98) | 1.00 | 1.722 | 1.723 | 0.556 | 0.556 |
| 256x256-premul25 | 6.331 (1.35) | 6.326 (0.24) | 1.00 | 7.820 (1.50) | 7.819 (0.47) | 1.00 | 0.592 | 0.592 | 0.810 | 0.809 |
| 1920x1080-opaque | 227.060 (0.82) | 227.796 (0.02) | 1.00 | 426.137 (0.77) | 425.621 (0.63) | 1.00 | 50.195 | 50.216 | 0.533 | 0.535 |
| 1920x1080-premul100 | 242.606 (0.05) | 243.543 (0.04) | 1.00 | 440.533 (0.59) | 440.841 (0.63) | 1.00 | 54.953 | 54.999 | 0.551 | 0.552 |
| 1920x1080-premul25 | 199.080 (0.02) | 199.194 (0.02) | 1.00 | 248.197 (0.37) | 247.648 (0.47) | 1.00 | 18.972 | 18.962 | 0.802 | 0.804 |
| 1920x120-opaque | 25.238 (1.10) | 25.249 (0.06) | 1.00 | 47.295 (1.55) | 47.125 (1.44) | 1.00 | 5.525 | 5.458 | 0.534 | 0.536 |
| 1920x120-premul100 | 26.975 (1.30) | 26.980 (0.12) | 1.00 | 48.965 (1.44) | 48.771 (0.68) | 1.00 | 5.948 | 5.948 | 0.551 | 0.553 |
| 1920x120-premul25 | 22.105 (1.15) | 22.107 (0.16) | 1.00 | 27.518 (0.70) | 27.456 (1.08) | 1.00 | 2.054 | 2.053 | 0.803 | 0.805 |

## What this shows

- **The overlay source's memory explains the whole shadow-blend cost.** Moving the overlay source from the mapped buffer
  to cacheable heap takes `shadow` from 163.9 to 21.1 ms for 1920x1080 opaque on the A76 (7.8 times) and from 227.1 to
  51.2 ms on the A55 (4.4 times). `shadow-heapsrc-blend` equals `heap` to within 1 % in the large cases (A76 18.994 against
  18.999 ms; A55 49.892 against 50.195 ms), as expected: same code, same memory. The `shadow-blend` over `shadow-heapsrc-blend` ratio is 8.0 to 10.1 on the A76 and 4.4 to 10.6 on the A55 over the 12 cases;
  is in Tables 1 and 2. (observed numbers, ratios inferred; that the uncached read of the mapped overlay causes the gap is
  inferred, the mapping attribute was not read.)
- **`shadow-heapsrc-copy` is `shadow-copy`.** 2.06 against 2.12 ms (A76) and 1.33 against 1.25 ms (A55) for the 1920x1080
  opaque case: same code into the same mapped buffer, so the two agree to within noise. (observed)
- **Refreshing the shadow from the mapped base is much dearer than writing to it, and the gap is far larger on the
  A55.** `shadow-refresh` of a full 1920x1080 frame is 8.83 ms on the A76 (4.26 ns/px) and 47.04 ms on the A55 (22.7 ns/px),
  against 2.1 and 1.25 ms for the copy of the same rectangle in the other direction: 4.2 times on the A76 and 37.7 times
  on the A55 (inferred, computed). That is about 0.94 GB/s read on the A76 and 0.18 GB/s on the A55 (8.29 MB over the
  median, inferred). On the A55 a full-frame refresh costs as much as the heap-source blend itself (47.0 against
  49.9 ms for 1920x1080 opaque), so a shadow that is refreshed from the mapped base every frame gives most of the
  gain back there; on the A76 the refresh (8.8 ms) is 1.5 % of the mapped `blend+sync` (592 ms). Whether a pipeline
  must refresh the shadow each frame is not measured here. (observed numbers, comparisons inferred)
- **A refresh of 64x64 on the A76 is noisy.** Spread 43 to 77 % over runs for `shadow-refresh` and `shadow` at 64x64 and
  256x256 (also in `blend+sync` at those sizes in the 2026-12-26 page, 27 to 114 %); the 1920x1080 opaque rows are 1.3 %.
  The A55 rows spread 0.02 to 2.3 %. The cause was not measured. (observed numbers)
- **`ondemand` did not change `shadow`, on either core.** The medians for the 12 cases are within 1 % on the A55 and
  within 2 % on the A76 (the one larger row, 64x64 premul25, 0.90, has a spread of 50 to 54 % in both sets, so it is noise).
  The benched core's clock was at the maximum for the whole `ondemand` set (see Session), so `ondemand` and `performance`
  ran at the same clock here; this says nothing about `ondemand` when the core starts idle for a short run, which these
  100-iteration runs never did. The `shadow : blend+sync` ratio is the same under both governors: 0.27 to 0.48 on the A76 and
  0.53 to 0.81 on the A55 (inferred). Spread per row is in Tables 3 and 4. (observed numbers, conclusion inferred)
- **Agrees with 2026-12-26:** A76 1920x1080 opaque `shadow` 163.9 against 159.1 ms, `blend+sync` 592.5 against 587.1 ms,
  `heap` 19.0 against 19.0 ms; A55 227.1 against 229.5, 426.1 against 427.2, 50.2 against 51.3 ms. (observed)
- **Not measured:** the mapping's cache attribute (above); hardware performance counters; the other A76 pair (cpu6-7,
  policy6) and the other A55 cores; `ondemand` for `shadow-heapsrc` and `shadow-refresh`; a pipeline that refreshes the
  shadow and blends in one frame.

A CPU blend is not hardware composition: nothing here was shown on the display, and every number is a CPU blend that never
counts toward M1, M2 or M3.
