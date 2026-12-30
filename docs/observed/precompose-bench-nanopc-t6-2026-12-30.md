# precompose-bench on the NanoPC-T6 (RK3588): one-frame path (refresh, blend, copy) on Cortex-A76 and Cortex-A55, observed 2026-12-30

`drm-harness precompose-bench` on the NanoPC-T6 (resource `nanopc-t6`), on one Cortex-A76 core (cpu4) and one
Cortex-A55 core (cpu0), 6 runs per core, `performance` governor, `--paths
shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`. The two one-frame paths refresh a heap shadow from
an unblended mapped base, blend the overlay into it and copy the rectangle back to the mapped target, in one timed
iteration. Plan #504, item `bench-t6`. Earlier pages (not modified):
[`precompose-bench-nanopc-t6-2026-12-29.md`](precompose-bench-nanopc-t6-2026-12-29.md),
[`precompose-bench-nanopc-t6-2026-12-27.md`](precompose-bench-nanopc-t6-2026-12-27.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

A CPU blend is not hardware composition. This is non-milestone timing evidence: a CPU blend on a dumb buffer, nothing
committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `959f141d16d0` (harness and scripts unchanged) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `65adaded88295a6d54cc5205bdba892c0933093adf28a14c7095edddd89d96bd` on host and on the board; `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` on both | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory on the board's disk (not the tmpfs `/tmp` of the earlier pages); removed at the end | observed 2026-12-30 |
| Board / kernel | NanoPC-T6, Armbian, `6.18.55-current-rockchip64`; not rebooted | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card0`; HDMI-A-1 connected, mode 1920x1080, pixel clock 148500 kHz, total 2200x1125 (from the DRM debugfs `state` file) | observed 2026-12-30 |
| Refresh rate and frame period | 148500000 / (2200 x 1125) = 60.000 Hz, frame period 16.667 ms | inferred (computed from the observed mode) |
| Command | `taskset -c CPU ./drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`; CPU 4 (A76) or 0 (A55); kinds opaque, premul100, premul25; 100 iterations (default); 225 `BENCH` lines per log. Driver script: [`raw/run-sets.sh`](precompose-bench-nanopc-t6-2026-12-30/raw/run-sets.sh), started with `nohup setsid` | observed 2026-12-30 |
| Runs (UTC) | A76: 04:44:21 to 04:59:57, about 156 s per run. A55: 04:59:58 to 05:31:18, about 313 s per run. The sets ran one after the other. 12 runs, all exit 0, stderr empty | observed 2026-12-30 |
| Display client | none: `display-manager` inactive and `fuser` listed no holder of `card0`, `card1` or `renderD128` before, during (after run 3) and after each set. The HDMI output stayed enabled with its 1920x1080 mode. Nothing was stopped | observed 2026-12-30 |
| Other load | the 1-minute load average was 0.28 before the session and 1.11 to 1.39 during and between sets (the bench itself is one thread). The clock and temperature sampler ran on cpu6, away from both benched cores; the session's waiting ssh shell slept 60 s at a time | observed 2026-12-30 |
| cpufreq governor | before: `ondemand` on all three policies (policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7). A76 set: `PIN performance` (policy4), then `RESTORE ondemand ok`. A55 set: `PIN performance` (policy0), then `RESTORE ondemand ok`. Read back after the directory was removed: `ondemand` on all three | observed 2026-12-30 |
| Clock before | policy0 1800000 kHz; policy4 and policy6 408000 kHz | observed 2026-12-30 |
| Clock during | benched core's `scaling_cur_freq` about every 0.5 s. A76: 1812 samples, all 2400000 kHz. A55: 3649 samples, all 1800000 kHz | observed 2026-12-30 |
| Clock after | final snapshot: policy0 1800000, policy4 408000, policy6 600000 kHz | observed 2026-12-30 |
| Temperature (7 SoC thermal zones) | before 49.9 to 50.8 °C; during the A76 set 49.9 to 57.3 °C; during the A55 set 54.5 to 57.3 °C; after (final snapshot) 55.5 to 56.4 °C | observed 2026-12-30 |
| Mapping attribute | not measured (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)) | not measured |
| Left as found | governors `ondemand`; temporary directory removed; no bench process left; no package installed, no module loaded, no reboot, no DRM, boot or udev setting changed | observed 2026-12-30 |

Raw files are in [`precompose-bench-nanopc-t6-2026-12-30/`](precompose-bench-nanopc-t6-2026-12-30/): `bench-a76-perf-run1.log` to `-run6.log` and `bench-a55-perf-run1.log` to `-run6.log`, a
`-summary.txt` for each (`precompose-bench-summary.py`, all 12 `Verdict: OK, 225 cases parsed from a well-formed v1 log;
timings only, not a display result.`), `bench-CORE-perf-runs.txt` (`precompose-bench-runs.py`, both `Verdict: OK, 6 runs,
225 cases`), `bench-CORE-perf-frame-fit.txt` (`precompose-frame-fit.py --refresh-hz 60`, exit 0), and in
[`raw/`](precompose-bench-nanopc-t6-2026-12-30/raw/) the snapshots, PIN and RESTORE lines, state files, samples, client listings and per-run start, end,
exit and stderr.

## Fit against the frame period

The frame period is 16.667 ms (60 Hz). "Fits" below means the median of the one-frame total over 6 runs is at most
that period. For every case listed as fitting, the largest single iteration (`total ns_max`) is also within the period, on
both cores (inferred from the observed values in Tables 1 and 3). It is CPU time only: it leaves out producer work and the
commit, so a fit does not show that a frame would be presented in time.

| core | overlay source | sizes that fit (opaque, premul100) | sizes that fit (premul25) | tag |
| --- | --- | --- | --- | --- |
| A76 | mapped | 64x64, 256x256 | 64x64, 256x256, 1920x120 | inferred |
| A76 | heap | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 | inferred |
| A55 | mapped | 64x64, 256x256 | 64x64, 256x256 | inferred |
| A55 | heap | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 | inferred |

No kind fits at 1920x1080 on either core with either source. The nearest misses are A76 heap premul25 at 18.076 ms
(1.4 ms over, total spread 1.18 %) and A55 heap premul25 960x540 at 17.152 ms (0.49 ms over, spread 0.34 %).
The small A76 cases are noisy (total spread up to 58 %), but their largest iteration is far inside the period
(at most 0.46 ms at 64x64 and 6.9 ms at 256x256), so the spread does not change their fit. (observed numbers, fit inferred)

## Cortex-A76 (cpu4)

Table 1: precompose-bench one-frame path (refresh, blend, copy) over 6 runs, observed 2026-12-30T04:44:21Z to 2026-12-30T04:57:21Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.019 | 0.313 | 0.003 | 0.335 | 27.81 | 0.444 | 16.667 | yes | yes | 0.334 | +0.09 |
| 64x64 | 64x64 | opaque | heap | 0.019 | 0.038 | 0.003 | 0.060 | 29.95 | 0.079 | 16.667 | yes | yes | 0.060 | +0.73 |
| 64x64 | 64x64 | premul100 | mapped | 0.019 | 0.329 | 0.003 | 0.351 | 48.01 | 0.464 | 16.667 | yes | yes | 0.351 | -0.04 |
| 64x64 | 64x64 | premul100 | heap | 0.019 | 0.041 | 0.003 | 0.063 | 29.03 | 0.086 | 16.667 | yes | yes | 0.063 | +0.46 |
| 64x64 | 64x64 | premul25 | mapped | 0.019 | 0.136 | 0.003 | 0.158 | 58.17 | 0.219 | 16.667 | yes | yes | 0.158 | -0.09 |
| 64x64 | 64x64 | premul25 | heap | 0.019 | 0.015 | 0.003 | 0.036 | 50.60 | 0.068 | 16.667 | yes | yes | 0.036 | +0.81 |
| 256x256 | 256x256 | opaque | mapped | 0.285 | 5.012 | 0.057 | 5.355 | 48.37 | 6.565 | 16.667 | yes | yes | 5.384 | -0.54 |
| 256x256 | 256x256 | opaque | heap | 0.284 | 0.607 | 0.057 | 0.949 | 16.78 | 1.137 | 16.667 | yes | yes | 0.949 | -0.05 |
| 256x256 | 256x256 | premul100 | mapped | 0.334 | 5.804 | 0.070 | 6.208 | 42.37 | 6.924 | 16.667 | yes | yes | 5.625 | +10.37 |
| 256x256 | 256x256 | premul100 | heap | 0.333 | 0.660 | 0.071 | 1.066 | 13.35 | 1.249 | 16.667 | yes | yes | 0.994 | +7.20 |
| 256x256 | 256x256 | premul25 | mapped | 0.284 | 2.188 | 0.057 | 2.531 | 24.05 | 3.236 | 16.667 | yes | yes | 2.578 | -1.84 |
| 256x256 | 256x256 | premul25 | heap | 0.283 | 0.226 | 0.058 | 0.567 | 0.41 | 0.754 | 16.667 | yes | yes | 0.620 | -8.51 |
| 1920x120 | 1920x120 | opaque | mapped | 0.979 | 17.641 | 0.203 | 18.827 | 1.50 | 23.047 | 16.667 | no | no | 19.014 | -0.98 |
| 1920x120 | 1920x120 | opaque | heap | 0.976 | 2.112 | 0.195 | 3.285 | 0.67 | 3.862 | 16.667 | yes | yes | 3.462 | -5.10 |
| 1920x120 | 1920x120 | premul100 | mapped | 0.975 | 18.601 | 0.203 | 19.775 | 1.20 | 24.275 | 16.667 | no | no | 19.801 | -0.13 |
| 1920x120 | 1920x120 | premul100 | heap | 0.999 | 2.322 | 0.210 | 3.522 | 15.00 | 4.108 | 16.667 | yes | yes | 3.457 | +1.89 |
| 1920x120 | 1920x120 | premul25 | mapped | 1.160 | 8.494 | 0.248 | 9.908 | 21.52 | 11.183 | 16.667 | yes | yes | 8.909 | +11.21 |
| 1920x120 | 1920x120 | premul25 | heap | 0.985 | 0.789 | 0.204 | 1.978 | 24.40 | 2.571 | 16.667 | yes | yes | 1.977 | +0.05 |
| 960x540 | 960x540 | opaque | mapped | 2.287 | 39.759 | 0.612 | 42.618 | 3.64 | 52.624 | 16.667 | no | no | 42.647 | -0.07 |
| 960x540 | 960x540 | opaque | heap | 2.290 | 4.848 | 0.573 | 7.742 | 3.83 | 9.070 | 16.667 | yes | yes | 7.711 | +0.41 |
| 960x540 | 960x540 | premul100 | mapped | 2.268 | 42.040 | 0.622 | 44.960 | 0.93 | 55.012 | 16.667 | no | no | 45.864 | -1.97 |
| 960x540 | 960x540 | premul100 | heap | 2.235 | 5.237 | 0.587 | 8.061 | 12.49 | 10.946 | 16.667 | yes | yes | 8.463 | -4.75 |
| 960x540 | 960x540 | premul25 | mapped | 2.255 | 17.335 | 0.600 | 20.172 | 0.40 | 25.278 | 16.667 | no | no | 20.154 | +0.09 |
| 960x540 | 960x540 | premul25 | heap | 2.301 | 1.812 | 0.621 | 4.753 | 21.37 | 5.975 | 16.667 | yes | yes | 4.737 | +0.35 |
| 1920x1080 | 1920x1080 | opaque | mapped | 8.727 | 166.535 | 2.158 | 178.275 | 4.27 | 211.266 | 16.667 | no | no | 180.853 | -1.43 |
| 1920x1080 | 1920x1080 | opaque | heap | 8.780 | 19.024 | 2.104 | 29.959 | 10.56 | 34.355 | 16.667 | no | no | 30.201 | -0.80 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 8.809 | 179.810 | 2.130 | 192.322 | 3.38 | 222.465 | 16.667 | no | no | 189.004 | +1.76 |
| 1920x1080 | 1920x1080 | premul100 | heap | 8.838 | 21.065 | 2.094 | 31.988 | 0.75 | 37.146 | 16.667 | no | no | 32.003 | -0.05 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 8.849 | 69.822 | 2.098 | 81.685 | 5.55 | 100.088 | 16.667 | no | no | 80.788 | +1.11 |
| 1920x1080 | 1920x1080 | premul25 | heap | 8.783 | 7.202 | 2.049 | 18.076 | 1.18 | 22.843 | 16.667 | no | no | 18.008 | +0.38 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Table 2: shadow, shadow-heapsrc and shadow-refresh blend times on Cortex-A76 (cpu4), this session against 2026-12-27, performance governor, medians in ms, observed 2026-12-30 (2026-12-27 columns observed 2026-12-27; ratios inferred, computed).

| case | shadow 12-30 (spread %) | shadow 12-27 | ratio | shadow-heapsrc 12-30 (spread %) | shadow-heapsrc 12-27 | ratio | shadow-refresh 12-30 (spread %) | shadow-refresh 12-27 | ratio |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 0.316 (46.91) | 0.347 | 0.91 | 0.041 (9.15) | 0.041 | 1.00 | 0.019 (77.16) | 0.019 | 0.99 |
| 64x64-premul100 | 0.333 (46.38) | 0.332 | 1.00 | 0.044 (7.89) | 0.044 | 1.00 | 0.019 (76.56) | 0.019 | 1.00 |
| 64x64-premul25 | 0.140 (55.32) | 0.155 | 0.90 | 0.017 (20.00) | 0.018 | 0.96 | 0.019 (77.16) | 0.022 | 0.85 |
| 256x256-opaque | 5.099 (46.60) | 5.061 | 1.01 | 0.665 (10.79) | 0.665 | 1.00 | 0.285 (75.45) | 0.280 | 1.02 |
| 256x256-premul100 | 5.340 (26.65) | 5.301 | 1.01 | 0.710 (11.63) | 0.709 | 1.00 | 0.285 (75.61) | 0.333 | 0.85 |
| 256x256-premul25 | 2.245 (22.88) | 2.232 | 1.01 | 0.286 (10.50) | 0.288 | 0.99 | 0.334 (29.36) | 0.284 | 1.18 |
| 1920x120-opaque | 17.860 (5.85) | 17.772 | 1.00 | 2.312 (4.62) | 2.353 | 0.98 | 1.152 (32.29) | 0.965 | 1.19 |
| 1920x120-premul100 | 18.823 (18.84) | 18.685 | 1.01 | 2.487 (5.95) | 2.502 | 0.99 | 0.970 (38.08) | 0.969 | 1.00 |
| 1920x120-premul25 | 7.931 (22.48) | 7.847 | 1.01 | 1.002 (11.29) | 1.001 | 1.00 | 0.976 (37.90) | 0.970 | 1.01 |
| 1920x1080-opaque | 172.086 (6.06) | 163.901 | 1.05 | 21.188 (3.84) | 21.065 | 1.01 | 9.032 (34.94) | 8.830 | 1.02 |
| 1920x1080-premul100 | 180.801 (5.79) | 170.380 | 1.06 | 23.182 (0.84) | 23.001 | 1.01 | 8.811 (4.92) | 8.821 | 1.00 |
| 1920x1080-premul25 | 72.020 (9.80) | 71.524 | 1.01 | 9.174 (11.18) | 9.202 | 1.00 | 8.842 (1.92) | 8.864 | 1.00 |

<details>
<summary>Cortex-A76: full output of precompose-bench-runs.py (225 rows, shadow and blend times per case and path)</summary>

Table: precompose-bench over 6 runs, observed 2026-12-30T04:44:21Z to 2026-12-30T04:57:21Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 6 | 0.313 | 0.230-0.375 | 46.25 | 76.37 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.001-0.004 | 110.01 | 0.71 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 6 | 0.316 | 0.231-0.379 | 46.91 | 77.11 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 6 | 0.038 | 0.038-0.038 | 0.76 | 9.40 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 6 | 0.003 | 0.001-0.004 | 110.01 | 0.71 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 6 | 0.041 | 0.039-0.043 | 9.15 | 10.11 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 6 | 0.019 | 0.011-0.025 | 77.16 | 4.52 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 6 | 0.019 | 0.011-0.019 | 43.08 | 4.63 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 6 | 0.313 | 0.230-0.314 | 26.59 | 76.33 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 6 | 0.003 | 0.001-0.003 | 70.00 | 0.71 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 6 | 0.335 | 0.242-0.335 | 27.81 | 81.67 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 6 | 0.019 | 0.011-0.025 | 77.52 | 4.59 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 6 | 0.038 | 0.038-0.038 | 0.00 | 9.40 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 6 | 0.003 | 0.001-0.005 | 119.99 | 0.71 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 6 | 0.060 | 0.050-0.069 | 29.95 | 14.74 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 6 | 0.330 | 0.245-0.396 | 45.82 | 80.50 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.001-0.004 | 109.98 | 0.71 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 6 | 0.333 | 0.246-0.400 | 46.38 | 81.21 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 6 | 0.041 | 0.041-0.041 | 0.71 | 10.11 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 6 | 0.003 | 0.001-0.004 | 110.01 | 0.71 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 6 | 0.044 | 0.042-0.046 | 7.89 | 10.82 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 6 | 0.019 | 0.011-0.025 | 76.56 | 4.56 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 6 | 0.019 | 0.011-0.025 | 78.13 | 4.56 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 6 | 0.329 | 0.245-0.396 | 45.70 | 80.39 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 6 | 0.003 | 0.001-0.004 | 110.01 | 0.71 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 6 | 0.351 | 0.257-0.426 | 48.01 | 85.73 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 6 | 0.019 | 0.011-0.026 | 79.07 | 4.59 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 6 | 0.041 | 0.041-0.041 | 0.71 | 10.11 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 6 | 0.003 | 0.001-0.004 | 109.98 | 0.71 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 6 | 0.063 | 0.053-0.071 | 29.03 | 15.45 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 6 | 0.137 | 0.094-0.167 | 54.00 | 133.44 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 6 | 0.003 | 0.001-0.004 | 110.01 | 2.85 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 6 | 0.140 | 0.095-0.172 | 55.32 | 136.43 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 6 | 0.015 | 0.014-0.015 | 2.00 | 14.24 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 6 | 0.003 | 0.001-0.005 | 119.99 | 2.85 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 6 | 0.017 | 0.015-0.019 | 20.00 | 17.09 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 6 | 0.019 | 0.011-0.025 | 77.16 | 4.52 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 6 | 0.019 | 0.011-0.026 | 79.07 | 18.37 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 6 | 0.136 | 0.094-0.167 | 54.23 | 132.87 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 6 | 0.003 | 0.001-0.005 | 114.29 | 2.99 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 6 | 0.158 | 0.106-0.197 | 58.17 | 154.23 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 6 | 0.019 | 0.011-0.026 | 79.07 | 18.37 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 6 | 0.015 | 0.014-0.015 | 2.00 | 14.24 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 6 | 0.003 | 0.001-0.005 | 114.29 | 2.99 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 6 | 0.036 | 0.026-0.045 | 50.60 | 35.46 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 6 | 5.041 | 3.669-5.983 | 45.90 | 76.93 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 6 | 0.058 | 0.021-0.083 | 106.53 | 0.89 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 6 | 5.099 | 3.690-6.066 | 46.60 | 77.81 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 6 | 0.607 | 0.603-0.610 | 1.15 | 9.27 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 6 | 0.058 | 0.022-0.087 | 112.12 | 0.88 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 6 | 0.665 | 0.625-0.697 | 10.79 | 10.15 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 6 | 0.285 | 0.167-0.382 | 75.45 | 4.34 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 6 | 0.285 | 0.167-0.381 | 75.22 | 4.35 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 6 | 5.012 | 3.671-5.980 | 46.07 | 76.47 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 6 | 0.057 | 0.022-0.084 | 108.95 | 0.87 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 6 | 5.355 | 3.859-6.450 | 48.37 | 81.71 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 6 | 0.284 | 0.167-0.285 | 41.58 | 4.33 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 6 | 0.607 | 0.603-0.608 | 0.72 | 9.27 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 6 | 0.057 | 0.022-0.058 | 62.76 | 0.87 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 6 | 0.949 | 0.793-0.953 | 16.78 | 14.48 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 6 | 5.283 | 3.912-5.299 | 26.26 | 80.62 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 6 | 0.057 | 0.022-0.058 | 63.78 | 0.87 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 6 | 5.340 | 3.933-5.356 | 26.65 | 81.49 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 6 | 0.652 | 0.644-0.664 | 3.00 | 9.96 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 6 | 0.057 | 0.022-0.085 | 109.92 | 0.87 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 6 | 0.710 | 0.666-0.748 | 11.63 | 10.83 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 6 | 0.285 | 0.167-0.382 | 75.61 | 4.34 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 6 | 0.334 | 0.169-0.382 | 63.93 | 5.09 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 6 | 5.804 | 3.961-6.315 | 40.56 | 88.57 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 6 | 0.070 | 0.023-0.083 | 85.30 | 1.07 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 6 | 6.208 | 4.151-6.782 | 42.37 | 94.73 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 6 | 0.333 | 0.283-0.383 | 30.02 | 5.08 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 6 | 0.660 | 0.652-0.667 | 2.30 | 10.08 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 6 | 0.071 | 0.056-0.084 | 39.67 | 1.08 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 6 | 1.066 | 0.991-1.134 | 13.35 | 16.27 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 6 | 2.187 | 2.162-2.647 | 22.16 | 133.48 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 6 | 0.057 | 0.057-0.085 | 48.85 | 3.50 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 6 | 2.245 | 2.221-2.734 | 22.88 | 137.00 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 6 | 0.225 | 0.225-0.227 | 1.04 | 13.75 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 6 | 0.061 | 0.061-0.089 | 46.78 | 3.73 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 6 | 0.286 | 0.286-0.316 | 10.50 | 17.46 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 6 | 0.334 | 0.284-0.382 | 29.36 | 5.09 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 6 | 0.284 | 0.284-0.382 | 34.56 | 17.36 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 6 | 2.188 | 2.165-2.646 | 22.00 | 133.54 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 6 | 0.057 | 0.057-0.084 | 48.72 | 3.47 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 6 | 2.531 | 2.506-3.115 | 24.05 | 154.45 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 6 | 0.283 | 0.282-0.283 | 0.31 | 17.26 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 6 | 0.226 | 0.225-0.226 | 0.52 | 13.79 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 6 | 0.058 | 0.057-0.059 | 2.50 | 3.56 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 6 | 0.567 | 0.566-0.568 | 0.41 | 34.63 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 6 | 17.659 | 17.639-18.689 | 5.95 | 76.65 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 6 | 0.203 | 0.197-0.217 | 9.78 | 0.88 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 6 | 17.860 | 17.839-18.883 | 5.85 | 77.52 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 6 | 2.114 | 2.105-2.114 | 0.44 | 9.17 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 6 | 0.196 | 0.195-0.292 | 49.81 | 0.85 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 6 | 2.312 | 2.301-2.407 | 4.62 | 10.04 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 6 | 1.152 | 0.965-1.337 | 32.29 | 5.00 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 6 | 0.979 | 0.969-0.984 | 1.52 | 4.25 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 6 | 17.641 | 17.472-17.737 | 1.50 | 76.57 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 6 | 0.203 | 0.197-0.207 | 4.75 | 0.88 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 6 | 18.827 | 18.641-18.923 | 1.50 | 81.72 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 6 | 0.976 | 0.965-0.979 | 1.43 | 4.24 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 6 | 2.112 | 2.107-2.114 | 0.35 | 9.17 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 6 | 0.195 | 0.195-0.198 | 1.64 | 0.85 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 6 | 3.285 | 3.267-3.289 | 0.67 | 14.26 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 6 | 18.626 | 18.589-22.042 | 18.53 | 80.84 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 6 | 0.204 | 0.202-0.292 | 44.17 | 0.89 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 6 | 18.823 | 18.789-22.335 | 18.84 | 81.70 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 6 | 2.292 | 2.289-2.339 | 2.19 | 9.95 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 6 | 0.195 | 0.195-0.292 | 49.63 | 0.85 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 6 | 2.487 | 2.485-2.633 | 5.95 | 10.80 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 6 | 0.970 | 0.967-1.337 | 38.08 | 4.21 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 6 | 0.975 | 0.969-0.978 | 0.87 | 4.23 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 6 | 18.601 | 18.511-18.669 | 0.85 | 80.73 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 6 | 0.203 | 0.199-0.208 | 4.59 | 0.88 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 6 | 19.775 | 19.671-19.909 | 1.20 | 85.83 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 6 | 0.999 | 0.970-1.342 | 37.22 | 4.34 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 6 | 2.322 | 2.289-2.347 | 2.47 | 10.08 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 6 | 0.210 | 0.195-0.291 | 45.83 | 0.91 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 6 | 3.522 | 3.453-3.981 | 15.00 | 15.29 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 6 | 7.718 | 7.615-9.290 | 21.69 | 133.99 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 6 | 0.215 | 0.213-0.313 | 46.16 | 3.73 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 6 | 7.931 | 7.829-9.612 | 22.48 | 137.69 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 6 | 0.785 | 0.781-0.793 | 1.56 | 13.62 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 6 | 0.216 | 0.213-0.315 | 46.99 | 3.75 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 6 | 1.002 | 0.995-1.109 | 11.29 | 17.40 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 6 | 0.976 | 0.973-1.343 | 37.90 | 4.24 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 6 | 1.160 | 0.973-1.338 | 31.51 | 20.13 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 6 | 8.494 | 7.633-9.303 | 19.66 | 147.46 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 6 | 0.248 | 0.204-0.293 | 35.68 | 4.31 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 6 | 9.908 | 8.804-10.936 | 21.52 | 172.01 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 6 | 0.985 | 0.973-1.345 | 37.69 | 17.10 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 6 | 0.789 | 0.784-0.795 | 1.48 | 13.70 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 6 | 0.204 | 0.197-0.292 | 46.11 | 3.55 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 6 | 1.978 | 1.953-2.436 | 24.40 | 34.34 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 6 | 39.723 | 39.426-39.759 | 0.84 | 76.63 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 6 | 0.611 | 0.587-0.614 | 4.39 | 1.18 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 6 | 40.342 | 40.038-40.374 | 0.83 | 77.82 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 4.844 | 4.827-4.857 | 0.61 | 9.34 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 0.554 | 0.530-0.749 | 39.57 | 1.07 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 5.403 | 5.362-5.604 | 4.48 | 10.42 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 6 | 2.313 | 2.291-3.169 | 37.98 | 4.46 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 2.287 | 2.248-2.312 | 2.79 | 4.41 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 39.759 | 39.589-40.925 | 3.36 | 76.70 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 0.612 | 0.602-0.637 | 5.76 | 1.18 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 6 | 42.618 | 42.460-44.012 | 3.64 | 82.21 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 2.290 | 2.201-2.330 | 5.62 | 4.42 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 4.848 | 4.816-4.858 | 0.86 | 9.35 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 0.573 | 0.382-0.610 | 39.79 | 1.11 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 7.742 | 7.534-7.831 | 3.83 | 14.94 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 6 | 42.631 | 31.190-48.069 | 39.59 | 82.24 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 6 | 0.620 | 0.373-0.751 | 60.87 | 1.20 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 6 | 43.247 | 31.555-48.622 | 39.46 | 83.42 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 5.263 | 5.225-5.284 | 1.14 | 10.15 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 0.587 | 0.568-0.597 | 5.07 | 1.13 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 5.856 | 5.798-5.872 | 1.27 | 11.30 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 6 | 2.613 | 2.218-3.018 | 30.63 | 5.04 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 2.268 | 2.245-2.291 | 2.02 | 4.37 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 42.040 | 41.999-42.092 | 0.22 | 81.10 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 0.622 | 0.600-0.640 | 6.37 | 1.20 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 6 | 44.960 | 44.888-45.305 | 0.93 | 86.73 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 2.235 | 2.222-3.036 | 36.44 | 4.31 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 5.237 | 5.233-5.312 | 1.52 | 10.10 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 0.587 | 0.583-0.792 | 35.55 | 1.13 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 8.061 | 8.043-9.050 | 12.49 | 15.55 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 6 | 17.339 | 17.324-18.251 | 5.35 | 133.79 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 6 | 0.595 | 0.556-0.633 | 12.89 | 4.59 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 6 | 17.910 | 17.873-19.022 | 6.41 | 138.20 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 6 | 1.815 | 1.786-1.824 | 2.07 | 14.01 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 6 | 0.702 | 0.582-0.837 | 36.32 | 5.42 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 6 | 2.520 | 2.380-2.661 | 11.13 | 19.44 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 6 | 2.220 | 2.214-2.634 | 18.91 | 4.28 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 6 | 2.255 | 2.232-2.265 | 1.47 | 17.40 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 6 | 17.335 | 17.327-17.377 | 0.28 | 133.76 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 6 | 0.600 | 0.564-0.625 | 10.25 | 4.63 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 6 | 20.172 | 20.140-20.220 | 0.40 | 155.65 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 6 | 2.301 | 2.248-3.027 | 33.87 | 17.75 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 6 | 1.812 | 1.795-1.817 | 1.19 | 13.98 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 6 | 0.621 | 0.565-0.771 | 33.07 | 4.79 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 6 | 4.753 | 4.607-5.623 | 21.37 | 36.68 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 6 | 169.652 | 163.080-173.553 | 6.17 | 81.82 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 6 | 2.169 | 2.150-2.219 | 3.17 | 1.05 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 6 | 172.086 | 165.277-175.698 | 6.06 | 82.99 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 6 | 19.034 | 18.984-19.054 | 0.37 | 9.18 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 6 | 2.135 | 2.110-2.953 | 39.45 | 1.03 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 6 | 21.188 | 21.161-21.974 | 3.84 | 10.22 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 6 | 9.032 | 8.679-11.836 | 34.94 | 4.36 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 6 | 8.727 | 8.682-8.802 | 1.38 | 4.21 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 6 | 166.535 | 163.442-171.382 | 4.77 | 80.31 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 6 | 2.158 | 2.153-2.169 | 0.73 | 1.04 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 6 | 178.275 | 175.640-183.253 | 4.27 | 85.97 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 6 | 8.780 | 8.736-11.479 | 31.24 | 4.23 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 6 | 19.024 | 19.006-19.042 | 0.19 | 9.17 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 6 | 2.104 | 2.084-2.949 | 41.06 | 1.01 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 6 | 29.959 | 29.869-33.034 | 10.56 | 14.45 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 6 | 178.041 | 170.354-181.790 | 6.42 | 85.86 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 6 | 2.152 | 2.125-2.164 | 1.82 | 1.04 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 6 | 180.801 | 173.446-183.918 | 5.79 | 87.19 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 6 | 21.077 | 21.008-21.128 | 0.57 | 10.16 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 6 | 2.114 | 2.079-2.151 | 3.42 | 1.02 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 6 | 23.182 | 23.117-23.313 | 0.84 | 11.18 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 6 | 8.811 | 8.773-9.206 | 4.92 | 4.25 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 6 | 8.809 | 8.798-8.892 | 1.07 | 4.25 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 6 | 179.810 | 177.919-184.994 | 3.94 | 86.71 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 6 | 2.130 | 2.122-2.177 | 2.60 | 1.03 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 6 | 192.322 | 191.085-197.578 | 3.38 | 92.75 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 6 | 8.838 | 8.816-8.923 | 1.21 | 4.26 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 6 | 21.065 | 21.003-21.136 | 0.63 | 10.16 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 6 | 2.094 | 2.075-2.121 | 2.20 | 1.01 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 6 | 31.988 | 31.945-32.185 | 0.75 | 15.43 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 6 | 69.858 | 69.594-75.740 | 8.80 | 134.76 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 6 | 2.088 | 2.070-2.118 | 2.32 | 4.03 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 6 | 72.020 | 71.644-78.701 | 9.80 | 138.93 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 7.127 | 7.107-7.227 | 1.68 | 13.75 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 2.039 | 2.029-2.946 | 44.98 | 3.93 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 9.174 | 9.149-10.175 | 11.18 | 17.70 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 6 | 8.842 | 8.809-8.978 | 1.92 | 4.26 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 8.849 | 8.796-8.896 | 1.13 | 17.07 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 69.822 | 69.715-70.994 | 1.83 | 134.69 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 2.098 | 2.085-2.124 | 1.86 | 4.05 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 6 | 81.685 | 80.628-85.159 | 5.55 | 157.57 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 8.783 | 8.759-8.897 | 1.57 | 16.94 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 7.202 | 7.191-7.230 | 0.54 | 13.89 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 2.049 | 2.029-2.082 | 2.61 | 3.95 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 18.076 | 17.996-18.209 | 1.18 | 34.87 | n/a | n/a |

Verdict: OK, 6 runs, 225 cases

</details>

## Cortex-A55 (cpu0)

Table 3: precompose-bench one-frame path (refresh, blend, copy) over 6 runs, observed 2026-12-30T04:59:58Z to 2026-12-30T05:26:04Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.100 | 0.458 | 0.003 | 0.561 | 0.26 | 0.705 | 16.667 | yes | yes | 0.560 | +0.13 |
| 64x64 | 64x64 | opaque | heap | 0.100 | 0.101 | 0.004 | 0.205 | 0.29 | 0.279 | 16.667 | yes | yes | 0.204 | +0.43 |
| 64x64 | 64x64 | premul100 | mapped | 0.100 | 0.491 | 0.003 | 0.593 | 0.29 | 0.766 | 16.667 | yes | yes | 0.592 | +0.15 |
| 64x64 | 64x64 | premul100 | heap | 0.100 | 0.111 | 0.004 | 0.215 | 0.27 | 0.320 | 16.667 | yes | yes | 0.214 | +0.27 |
| 64x64 | 64x64 | premul25 | mapped | 0.100 | 0.399 | 0.003 | 0.502 | 0.35 | 0.638 | 16.667 | yes | yes | 0.501 | +0.23 |
| 64x64 | 64x64 | premul25 | heap | 0.100 | 0.038 | 0.004 | 0.142 | 0.21 | 0.230 | 16.667 | yes | yes | 0.141 | +0.21 |
| 256x256 | 256x256 | opaque | mapped | 1.520 | 7.376 | 0.065 | 8.968 | 0.28 | 9.192 | 16.667 | yes | yes | 8.954 | +0.15 |
| 256x256 | 256x256 | opaque | heap | 1.520 | 1.617 | 0.064 | 3.208 | 0.27 | 3.404 | 16.667 | yes | yes | 3.193 | +0.50 |
| 256x256 | 256x256 | premul100 | mapped | 1.521 | 7.888 | 0.064 | 9.476 | 0.14 | 9.696 | 16.667 | yes | yes | 9.467 | +0.09 |
| 256x256 | 256x256 | premul100 | heap | 1.520 | 1.763 | 0.064 | 3.350 | 0.15 | 3.592 | 16.667 | yes | yes | 3.342 | +0.24 |
| 256x256 | 256x256 | premul25 | mapped | 1.524 | 6.408 | 0.063 | 8.015 | 0.23 | 8.222 | 16.667 | yes | yes | 7.985 | +0.37 |
| 256x256 | 256x256 | premul25 | heap | 1.522 | 0.597 | 0.062 | 2.187 | 0.35 | 2.357 | 16.667 | yes | yes | 2.173 | +0.66 |
| 1920x120 | 1920x120 | opaque | mapped | 5.286 | 25.823 | 0.125 | 31.243 | 0.09 | 31.498 | 16.667 | no | no | 31.232 | +0.03 |
| 1920x120 | 1920x120 | opaque | heap | 5.286 | 5.641 | 0.126 | 11.066 | 0.25 | 11.356 | 16.667 | yes | yes | 11.052 | +0.13 |
| 1920x120 | 1920x120 | premul100 | mapped | 5.285 | 27.570 | 0.127 | 32.988 | 0.15 | 40.994 | 16.667 | no | no | 32.964 | +0.07 |
| 1920x120 | 1920x120 | premul100 | heap | 5.282 | 6.124 | 0.127 | 11.541 | 0.12 | 11.762 | 16.667 | yes | yes | 11.524 | +0.15 |
| 1920x120 | 1920x120 | premul25 | mapped | 5.276 | 22.518 | 0.127 | 27.929 | 0.27 | 28.202 | 16.667 | no | no | 27.909 | +0.07 |
| 1920x120 | 1920x120 | premul25 | heap | 5.261 | 2.077 | 0.125 | 7.464 | 0.37 | 7.637 | 16.667 | yes | yes | 7.473 | -0.12 |
| 960x540 | 960x540 | opaque | mapped | 11.589 | 58.229 | 0.601 | 70.439 | 0.18 | 80.110 | 16.667 | no | no | 70.507 | -0.10 |
| 960x540 | 960x540 | opaque | heap | 11.483 | 12.953 | 0.707 | 25.156 | 0.16 | 34.769 | 16.667 | no | no | 25.277 | -0.48 |
| 960x540 | 960x540 | premul100 | mapped | 11.615 | 62.192 | 0.656 | 74.438 | 0.14 | 75.041 | 16.667 | no | no | 74.508 | -0.09 |
| 960x540 | 960x540 | premul100 | heap | 11.543 | 14.091 | 0.724 | 26.375 | 0.40 | 26.894 | 16.667 | no | no | 26.425 | -0.19 |
| 960x540 | 960x540 | premul25 | mapped | 11.671 | 50.736 | 0.592 | 63.045 | 0.07 | 72.607 | 16.667 | no | no | 63.003 | +0.07 |
| 960x540 | 960x540 | premul25 | heap | 11.651 | 4.748 | 0.740 | 17.152 | 0.34 | 17.544 | 16.667 | no | no | 17.111 | +0.24 |
| 1920x1080 | 1920x1080 | opaque | mapped | 46.608 | 232.800 | 1.272 | 280.687 | 0.04 | 290.099 | 16.667 | no | no | 280.470 | +0.08 |
| 1920x1080 | 1920x1080 | opaque | heap | 46.758 | 51.108 | 1.318 | 99.217 | 0.11 | 108.800 | 16.667 | no | no | 98.938 | +0.28 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 47.110 | 248.267 | 1.259 | 296.660 | 0.04 | 306.252 | 16.667 | no | no | 296.207 | +0.15 |
| 1920x1080 | 1920x1080 | premul100 | heap | 47.498 | 55.540 | 1.330 | 104.369 | 0.11 | 113.876 | 16.667 | no | no | 103.785 | +0.56 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 48.232 | 202.334 | 1.271 | 251.829 | 0.03 | 261.244 | 16.667 | no | no | 252.316 | -0.19 |
| 1920x1080 | 1920x1080 | premul25 | heap | 48.850 | 18.909 | 1.309 | 69.071 | 0.16 | 69.618 | 16.667 | no | no | 68.559 | +0.75 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Table 4: shadow, shadow-heapsrc and shadow-refresh blend times on Cortex-A55 (cpu0), this session against 2026-12-27, performance governor, medians in ms, observed 2026-12-30 (2026-12-27 columns observed 2026-12-27; ratios inferred, computed).

| case | shadow 12-30 (spread %) | shadow 12-27 | ratio | shadow-heapsrc 12-30 (spread %) | shadow-heapsrc 12-27 | ratio | shadow-refresh 12-30 (spread %) | shadow-refresh 12-27 | ratio |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 0.461 (0.32) | 0.449 | 1.03 | 0.104 (0.28) | 0.102 | 1.02 | 0.099 (0.59) | 0.096 | 1.03 |
| 64x64-premul100 | 0.494 (0.47) | 0.481 | 1.03 | 0.115 (0.51) | 0.112 | 1.03 | 0.099 (1.77) | 0.096 | 1.03 |
| 64x64-premul25 | 0.402 (0.44) | 0.393 | 1.02 | 0.042 (0.00) | 0.042 | 1.01 | 0.099 (0.88) | 0.096 | 1.03 |
| 256x256-opaque | 7.446 (0.26) | 7.240 | 1.03 | 1.680 (0.52) | 1.642 | 1.02 | 1.514 (0.27) | 1.463 | 1.04 |
| 256x256-premul100 | 7.953 (0.19) | 7.738 | 1.03 | 1.826 (0.43) | 1.787 | 1.02 | 1.516 (0.38) | 1.463 | 1.04 |
| 256x256-premul25 | 6.481 (0.24) | 6.331 | 1.02 | 0.657 (0.13) | 0.652 | 1.01 | 1.516 (0.38) | 1.463 | 1.04 |
| 1920x120-opaque | 25.951 (0.12) | 25.238 | 1.03 | 5.769 (0.24) | 5.625 | 1.03 | 5.285 (0.47) | 5.083 | 1.04 |
| 1920x120-premul100 | 27.695 (0.14) | 26.975 | 1.03 | 6.253 (0.08) | 6.116 | 1.02 | 5.272 (0.53) | 5.082 | 1.04 |
| 1920x120-premul25 | 22.645 (0.11) | 22.105 | 1.02 | 2.205 (0.17) | 2.191 | 1.01 | 5.269 (1.20) | 5.087 | 1.04 |
| 1920x1080-opaque | 234.032 (0.06) | 227.060 | 1.03 | 52.500 (0.05) | 51.238 | 1.02 | 46.453 (0.10) | 47.036 | 0.99 |
| 1920x1080-premul100 | 249.391 (0.06) | 242.606 | 1.03 | 56.951 (0.06) | 55.669 | 1.02 | 46.839 (0.04) | 47.075 | 1.00 |
| 1920x1080-premul25 | 203.978 (0.02) | 199.080 | 1.02 | 20.222 (0.21) | 20.106 | 1.01 | 48.351 (0.08) | 46.312 | 1.04 |

<details>
<summary>Cortex-A55: full output of precompose-bench-runs.py (225 rows, shadow and blend times per case and path)</summary>

Table: precompose-bench over 6 runs, observed 2026-12-30T04:59:58Z to 2026-12-30T05:26:04Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 6 | 0.458 | 0.458-0.459 | 0.32 | 111.86 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.00 | 0.64 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 6 | 0.461 | 0.460-0.461 | 0.32 | 112.47 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 6 | 0.101 | 0.101-0.101 | 0.29 | 24.78 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.00 | 0.78 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 6 | 0.104 | 0.104-0.105 | 0.28 | 25.49 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 6 | 0.099 | 0.099-0.100 | 0.59 | 24.25 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 6 | 0.100 | 0.099-0.100 | 0.88 | 24.35 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 6 | 0.458 | 0.457-0.459 | 0.38 | 111.90 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.03 | 0.71 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 6 | 0.561 | 0.560-0.562 | 0.26 | 136.93 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 6 | 0.100 | 0.099-0.100 | 0.58 | 24.39 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 6 | 0.101 | 0.101-0.101 | 0.00 | 24.78 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 6 | 0.004 | 0.004-0.004 | 7.98 | 0.89 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 6 | 0.205 | 0.204-0.205 | 0.29 | 50.02 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 6 | 0.491 | 0.490-0.492 | 0.42 | 119.91 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.00 | 0.64 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 6 | 0.494 | 0.493-0.495 | 0.47 | 120.59 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 6 | 0.112 | 0.111-0.112 | 0.26 | 27.27 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 6 | 0.004 | 0.004-0.004 | 0.00 | 0.85 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 6 | 0.115 | 0.115-0.115 | 0.51 | 28.13 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 6 | 0.099 | 0.098-0.100 | 1.77 | 24.10 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 6 | 0.100 | 0.099-0.100 | 0.29 | 24.35 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 6 | 0.491 | 0.490-0.492 | 0.30 | 119.80 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 6 | 0.003 | 0.003-0.003 | 0.00 | 0.71 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 6 | 0.593 | 0.593-0.594 | 0.29 | 144.87 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 6 | 0.100 | 0.099-0.100 | 0.58 | 24.35 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 6 | 0.111 | 0.111-0.112 | 0.26 | 27.20 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 6 | 0.004 | 0.004-0.004 | 0.00 | 0.85 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 6 | 0.215 | 0.214-0.215 | 0.27 | 52.37 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 6 | 0.399 | 0.398-0.400 | 0.51 | 389.63 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 6 | 0.003 | 0.003-0.003 | 0.00 | 2.56 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 6 | 0.402 | 0.401-0.402 | 0.44 | 392.34 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 6 | 0.038 | 0.038-0.038 | 0.00 | 37.60 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 6 | 0.004 | 0.004-0.004 | 0.00 | 3.42 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 6 | 0.042 | 0.042-0.042 | 0.00 | 41.01 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 6 | 0.099 | 0.099-0.100 | 0.88 | 24.25 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 6 | 0.100 | 0.099-0.100 | 0.58 | 97.41 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 6 | 0.399 | 0.398-0.400 | 0.51 | 390.06 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 6 | 0.003 | 0.003-0.003 | 0.03 | 2.85 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 6 | 0.502 | 0.501-0.503 | 0.35 | 490.32 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 6 | 0.100 | 0.100-0.100 | 0.29 | 97.41 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 6 | 0.038 | 0.038-0.038 | 0.00 | 37.60 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 6 | 0.004 | 0.004-0.004 | 0.00 | 3.42 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 6 | 0.142 | 0.141-0.142 | 0.21 | 138.28 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 6 | 7.377 | 7.363-7.383 | 0.26 | 112.56 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 6 | 0.063 | 0.063-0.063 | 0.46 | 0.96 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 6 | 7.446 | 7.429-7.448 | 0.26 | 113.62 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 6 | 1.616 | 1.614-1.622 | 0.54 | 24.65 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 6 | 0.063 | 0.062-0.063 | 0.46 | 0.96 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 6 | 1.680 | 1.676-1.685 | 0.52 | 25.63 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 6 | 1.514 | 1.513-1.517 | 0.27 | 23.11 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 6 | 1.520 | 1.515-1.523 | 0.50 | 23.19 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 6 | 7.376 | 7.353-7.383 | 0.40 | 112.54 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 6 | 0.065 | 0.065-0.065 | 0.45 | 0.99 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 6 | 8.968 | 8.947-8.972 | 0.28 | 136.84 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 6 | 1.520 | 1.516-1.522 | 0.42 | 23.20 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 6 | 1.617 | 1.615-1.620 | 0.31 | 24.67 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 6 | 0.064 | 0.064-0.064 | 0.45 | 0.98 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 6 | 3.208 | 3.203-3.211 | 0.27 | 48.96 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 6 | 7.888 | 7.875-7.895 | 0.24 | 120.36 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 6 | 0.063 | 0.063-0.063 | 0.46 | 0.96 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 6 | 7.953 | 7.947-7.962 | 0.19 | 121.36 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 6 | 1.764 | 1.758-1.764 | 0.38 | 26.92 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 6 | 0.062 | 0.062-0.062 | 0.00 | 0.95 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 6 | 1.826 | 1.820-1.828 | 0.43 | 27.87 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 6 | 1.516 | 1.512-1.518 | 0.38 | 23.14 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 6 | 1.521 | 1.515-1.522 | 0.46 | 23.20 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 6 | 7.888 | 7.877-7.891 | 0.17 | 120.37 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 6 | 0.064 | 0.064-0.065 | 0.90 | 0.98 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 6 | 9.476 | 9.469-9.482 | 0.14 | 144.59 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 6 | 1.520 | 1.517-1.523 | 0.38 | 23.19 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 6 | 1.763 | 1.758-1.767 | 0.55 | 26.90 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 6 | 0.064 | 0.064-0.064 | 0.45 | 0.98 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 6 | 3.350 | 3.350-3.355 | 0.15 | 51.12 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 6 | 6.408 | 6.399-6.413 | 0.22 | 391.08 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 6 | 0.061 | 0.061-0.063 | 2.87 | 3.72 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 6 | 6.481 | 6.469-6.485 | 0.24 | 395.60 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 6 | 0.596 | 0.596-0.597 | 0.10 | 36.40 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 6 | 0.060 | 0.060-0.061 | 1.46 | 3.67 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 6 | 0.657 | 0.656-0.657 | 0.13 | 40.07 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 6 | 1.516 | 1.513-1.519 | 0.38 | 23.14 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 6 | 1.524 | 1.520-1.530 | 0.63 | 93.00 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 6 | 6.408 | 6.392-6.415 | 0.37 | 391.13 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 6 | 0.063 | 0.063-0.063 | 0.46 | 3.85 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 6 | 8.015 | 8.000-8.018 | 0.23 | 489.18 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 6 | 1.522 | 1.519-1.524 | 0.31 | 92.89 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 6 | 0.597 | 0.597-0.597 | 0.05 | 36.42 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 6 | 0.062 | 0.062-0.062 | 0.00 | 3.76 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 6 | 2.187 | 2.183-2.191 | 0.35 | 133.50 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 6 | 25.824 | 25.801-25.834 | 0.13 | 112.08 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 6 | 0.124 | 0.123-0.124 | 0.71 | 0.54 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 6 | 25.951 | 25.930-25.961 | 0.12 | 112.63 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 6 | 5.641 | 5.638-5.647 | 0.17 | 24.48 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 6 | 0.126 | 0.125-0.128 | 1.85 | 0.55 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 6 | 5.769 | 5.764-5.778 | 0.24 | 25.04 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 6 | 5.285 | 5.277-5.302 | 0.47 | 22.94 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 6 | 5.286 | 5.277-5.301 | 0.47 | 22.94 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 6 | 25.823 | 25.807-25.827 | 0.08 | 112.08 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 6 | 0.125 | 0.124-0.126 | 1.17 | 0.54 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 6 | 31.243 | 31.227-31.254 | 0.09 | 135.60 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 6 | 5.286 | 5.277-5.301 | 0.45 | 22.94 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 6 | 5.641 | 5.637-5.644 | 0.11 | 24.48 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 6 | 0.126 | 0.125-0.127 | 2.32 | 0.55 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 6 | 11.066 | 11.055-11.082 | 0.25 | 48.03 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 6 | 27.569 | 27.550-27.590 | 0.14 | 119.66 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 6 | 0.124 | 0.123-0.124 | 0.47 | 0.54 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 6 | 27.695 | 27.678-27.717 | 0.14 | 120.20 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 6 | 6.126 | 6.124-6.128 | 0.05 | 26.59 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 6 | 0.126 | 0.126-0.129 | 2.54 | 0.55 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 6 | 6.253 | 6.251-6.257 | 0.08 | 27.14 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 6 | 5.272 | 5.251-5.279 | 0.53 | 22.88 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 6 | 5.285 | 5.274-5.296 | 0.41 | 22.94 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 6 | 27.570 | 27.542-27.587 | 0.16 | 119.66 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 6 | 0.127 | 0.127-0.128 | 0.91 | 0.55 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 6 | 32.988 | 32.962-33.011 | 0.15 | 143.18 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 6 | 5.282 | 5.274-5.294 | 0.38 | 22.93 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 6 | 6.124 | 6.121-6.131 | 0.17 | 26.58 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 6 | 0.127 | 0.127-0.128 | 0.92 | 0.55 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 6 | 11.541 | 11.535-11.549 | 0.12 | 50.09 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 6 | 22.516 | 22.504-22.534 | 0.13 | 390.91 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 6 | 0.124 | 0.123-0.126 | 2.36 | 2.15 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 6 | 22.645 | 22.634-22.660 | 0.11 | 393.13 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 6 | 2.077 | 2.076-2.078 | 0.11 | 36.07 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 6 | 0.127 | 0.126-0.128 | 1.84 | 2.20 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 6 | 2.205 | 2.203-2.207 | 0.17 | 38.29 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 6 | 5.269 | 5.212-5.275 | 1.20 | 22.87 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 6 | 5.276 | 5.206-5.287 | 1.52 | 91.60 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 6 | 22.518 | 22.509-22.533 | 0.10 | 390.94 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 6 | 0.127 | 0.127-0.130 | 2.29 | 2.21 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 6 | 27.929 | 27.865-27.940 | 0.27 | 484.88 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 6 | 5.261 | 5.238-5.265 | 0.52 | 91.33 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 6 | 2.077 | 2.076-2.080 | 0.20 | 36.06 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 6 | 0.125 | 0.125-0.127 | 2.10 | 2.17 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 6 | 7.464 | 7.440-7.467 | 0.37 | 129.58 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 6 | 58.276 | 58.255-58.286 | 0.05 | 112.41 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 6 | 0.644 | 0.621-0.659 | 5.88 | 1.24 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 6 | 58.929 | 58.880-58.969 | 0.15 | 113.67 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 12.983 | 12.942-13.000 | 0.44 | 25.04 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 0.707 | 0.700-0.717 | 2.43 | 1.36 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 13.696 | 13.650-13.722 | 0.53 | 26.42 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 6 | 11.587 | 11.556-11.604 | 0.42 | 22.35 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 11.589 | 11.546-11.619 | 0.63 | 22.36 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 58.229 | 58.177-58.276 | 0.17 | 112.32 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 0.601 | 0.558-0.663 | 17.38 | 1.16 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 6 | 70.439 | 70.323-70.451 | 0.18 | 135.88 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 11.483 | 11.472-11.562 | 0.78 | 22.15 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 12.953 | 12.894-12.972 | 0.60 | 24.99 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 0.707 | 0.699-0.717 | 2.60 | 1.36 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 25.156 | 25.146-25.185 | 0.16 | 48.53 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 6 | 62.273 | 62.254-62.322 | 0.11 | 120.12 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 6 | 0.671 | 0.667-0.674 | 1.09 | 1.29 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 6 | 62.948 | 62.926-63.013 | 0.14 | 121.43 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 14.131 | 14.121-14.151 | 0.21 | 27.26 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 0.729 | 0.720-0.736 | 2.12 | 1.41 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 14.873 | 14.848-14.893 | 0.30 | 28.69 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 6 | 11.565 | 11.554-11.572 | 0.16 | 22.31 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 11.615 | 11.563-11.624 | 0.52 | 22.41 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 62.192 | 62.149-62.228 | 0.13 | 119.97 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 0.656 | 0.626-0.668 | 6.31 | 1.27 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 6 | 74.438 | 74.376-74.478 | 0.14 | 143.59 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 11.543 | 11.523-11.601 | 0.67 | 22.27 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 14.091 | 14.086-14.105 | 0.13 | 27.18 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 0.724 | 0.715-0.743 | 3.95 | 1.40 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 26.375 | 26.351-26.458 | 0.40 | 50.88 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 6 | 50.727 | 50.712-50.738 | 0.05 | 391.41 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 6 | 0.636 | 0.615-0.721 | 16.74 | 4.91 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 6 | 51.396 | 51.376-51.447 | 0.14 | 396.57 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 6 | 4.748 | 4.740-4.779 | 0.82 | 36.64 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 6 | 0.723 | 0.720-0.729 | 1.33 | 5.58 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 6 | 5.477 | 5.466-5.507 | 0.75 | 42.26 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 6 | 11.640 | 11.533-11.647 | 0.97 | 22.45 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 6 | 11.671 | 11.664-11.678 | 0.11 | 90.05 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 6 | 50.736 | 50.722-50.740 | 0.03 | 391.48 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 6 | 0.592 | 0.577-0.604 | 4.48 | 4.57 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 6 | 63.045 | 63.032-63.073 | 0.07 | 486.46 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 6 | 11.651 | 11.637-11.688 | 0.44 | 89.90 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 6 | 4.748 | 4.742-4.755 | 0.26 | 36.64 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 6 | 0.740 | 0.735-0.749 | 1.97 | 5.71 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 6 | 17.152 | 17.132-17.190 | 0.34 | 132.35 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 6 | 232.744 | 232.651-232.791 | 0.06 | 112.24 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 6 | 1.272 | 1.266-1.290 | 1.86 | 0.61 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 6 | 234.032 | 233.935-234.074 | 0.06 | 112.86 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 6 | 51.162 | 51.149-51.175 | 0.05 | 24.67 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 6 | 1.323 | 1.316-1.339 | 1.72 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 6 | 52.500 | 52.492-52.518 | 0.05 | 25.32 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 6 | 46.453 | 46.417-46.465 | 0.10 | 22.40 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 6 | 46.608 | 46.520-46.618 | 0.21 | 22.48 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 6 | 232.800 | 232.751-232.857 | 0.05 | 112.27 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 6 | 1.272 | 1.272-1.278 | 0.48 | 0.61 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 6 | 280.687 | 280.669-280.787 | 0.04 | 135.36 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 6 | 46.758 | 46.683-46.780 | 0.21 | 22.55 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 6 | 51.108 | 51.078-51.130 | 0.10 | 24.65 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 6 | 1.318 | 1.304-1.338 | 2.61 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 6 | 99.217 | 99.177-99.291 | 0.11 | 47.85 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 6 | 248.110 | 248.047-248.189 | 0.06 | 119.65 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 6 | 1.257 | 1.256-1.258 | 0.14 | 0.61 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 6 | 249.391 | 249.316-249.475 | 0.06 | 120.27 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 6 | 55.611 | 55.592-55.626 | 0.06 | 26.82 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 6 | 1.335 | 1.328-1.340 | 0.85 | 0.64 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 6 | 56.951 | 56.931-56.965 | 0.06 | 27.46 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 6 | 46.839 | 46.833-46.851 | 0.04 | 22.59 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 6 | 47.110 | 47.038-47.144 | 0.22 | 22.72 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 6 | 248.267 | 248.150-248.304 | 0.06 | 119.73 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 6 | 1.259 | 1.258-1.262 | 0.28 | 0.61 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 6 | 296.660 | 296.592-296.718 | 0.04 | 143.07 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 6 | 47.498 | 47.374-47.525 | 0.32 | 22.91 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 6 | 55.540 | 55.512-55.555 | 0.08 | 26.78 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 6 | 1.330 | 1.311-1.340 | 2.17 | 0.64 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 6 | 104.369 | 104.304-104.424 | 0.11 | 50.33 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 6 | 202.701 | 202.683-202.744 | 0.03 | 391.01 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 6 | 1.265 | 1.245-1.289 | 3.53 | 2.44 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 6 | 203.978 | 203.941-203.987 | 0.02 | 393.48 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 18.920 | 18.911-18.937 | 0.14 | 36.50 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 1.289 | 1.271-1.307 | 2.83 | 2.49 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 20.222 | 20.194-20.238 | 0.21 | 39.01 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 6 | 48.351 | 48.317-48.356 | 0.08 | 23.32 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 48.232 | 48.197-48.284 | 0.18 | 93.04 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 202.334 | 202.269-202.373 | 0.05 | 390.31 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 1.271 | 1.267-1.279 | 0.96 | 2.45 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 6 | 251.829 | 251.795-251.880 | 0.03 | 485.78 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 48.850 | 48.781-48.862 | 0.17 | 94.23 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 18.909 | 18.879-18.930 | 0.27 | 36.48 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 1.309 | 1.301-1.324 | 1.69 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 69.071 | 68.984-69.094 | 0.16 | 133.24 | n/a | n/a |

Verdict: OK, 6 runs, 225 cases

</details>

## Does the total agree with the sum of the separate parts?

The "separate sum" is `shadow-refresh` + `shadow-blend` + `shadow-copy` (or the `shadow-heapsrc-` blend and copy) from
the same logs; all figures in this section are inferred (computed).

- **A55:** yes. All 30 rows are within -0.48 to +0.75 %.
- **A76, 960x540 and 1920x1080:** close. The 12 rows are within -4.75 to +1.76 %; the -4.75 % row (960x540 premul100 heap)
  has a total spread of 12 %.
- **A76, 1920x120 and smaller:** not everywhere. The rows range from -8.51 to +11.21 % (1920x120 premul25 mapped
  +11.21 %, 256x256 premul100 mapped +10.37 %, 256x256 premul25 heap -8.51 %). In this set the `shadow-refresh` medians
  of the small cases jump between two levels from run to run (spread 29 to 77 %, e.g. about 0.97 and 1.33 ms per-run medians at
  1920x120), so these differences are within the run-to-run noise and are not read as a cost of doing the three steps in
  one iteration.

## Comparison with earlier pages

Only `shadow`, `shadow-heapsrc` and `shadow-refresh` existed before; the one-frame paths and the 960x540 size have no
earlier figure on this board. Table 2 (A76) and Table 4 (A55) compare with 2026-12-27 on the same cores (ratios
inferred).

- **A76:** `shadow-heapsrc` is within 4 % in all 12 cases. `shadow` is within 1 % for most cases (64x64 opaque and premul25 are 9 to 10 % lower, with spreads of 47 to 55 %), but 1920x1080 opaque and
  premul100 are 5 and 6 % slower (172.1 and 180.8 ms against 163.9 and 170.4; spread 6 % now). `shadow-refresh` differs by
  up to 19 % where its spread is 29 % or more. The cause of the 5 to 6 % was not measured; the run now has other sizes and
  paths than the earlier one.
- **A55:** 1 to 4 % slower than on 2026-12-27 in `shadow` and `shadow-heapsrc`, and -1 to +4 % in `shadow-refresh`, with
  spreads of at most 1.8 %. The cause was not measured.
- The 2026-12-29 page ran these paths on cpu6 and cpu2 (and cpu4 under `ondemand`); it is not re-tabulated here.

## Not measured

The mapping attribute of the dumb buffers; display of any of these frames; commit to latch; producer time; the other A76
and A55 cores; `ondemand` for the one-frame paths; hardware performance counters.

A CPU blend is not hardware composition. These figures are non-milestone and never count toward M1, M2 or M3.
