# precompose-bench on the NanoPC-T6 (RK3588): mapping cost and direct opaque copy on Cortex-A76 and Cortex-A55, observed 2026-12-30

`drm-harness precompose-bench` on the NanoPC-T6 (resource `nanopc-t6`), on one Cortex-A76 core (cpu4) and one
Cortex-A55 core (cpu0), 6 runs per core, `performance` governor, `--paths
blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`. It measures the two figures that section 11 of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) names `M` (the `map-unmap` line: map and unmap of one
destination and one overlay) and `K` (the `direct` and `direct-heapsrc` lines: a direct opaque copy), next to the in-place
blend and the one-frame shadow path. Plan #504, item `map-t6`. Earlier page on the one-frame path (not modified):
[`precompose-bench-nanopc-t6-2026-12-30.md`](precompose-bench-nanopc-t6-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

**These are CPU times only. Nothing was displayed or committed, and commit and latch are not included.** A CPU blend or
copy is not hardware composition. This is non-milestone timing evidence, and it never counts toward M1, M2 or M3. No decision
on a shadow buffer is made here.

Corrected 2026-12-31: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ab1e0bd222c5` (harness and scripts unchanged) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `0123eb23d6ec8eb4741b16faf847c83070c0720111cdd8ed89efc5b3f23b8c30` on host and on the board; `precompose-bench-board-run.sh` `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a` and `precompose-board-conditions.sh` `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` on both | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory on the board's disk; removed at the end | observed 2026-12-30 |
| Board / kernel | NanoPC-T6, Armbian, `6.18.55-current-rockchip64`; not rebooted | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card0`; mode 1920x1080, pixel clock 148500 kHz, total 2200x1125 (DRM debugfs `state` file) | observed 2026-12-30 |
| Frame period | 148500000 / (2200 x 1125) = 60.000 Hz, 16.667 ms | inferred (computed from the observed mode) |
| Command | per run `taskset -c CPU ./drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`; CPU 4 (A76) or 0 (A55); 100 iterations (default); 205 `BENCH` lines per log. Run by [`precompose-bench-board-run.sh`](../../scripts/precompose-bench-board-run-README.md) with `--runs 6 --pin-governor`, from [`raw/run-sets.sh`](precompose-bench-map-direct-nanopc-t6-2026-12-30/raw/run-sets.sh), started with `nohup setsid` | observed 2026-12-30 |
| Runs (UTC) | A76: 10:24:10 to 11:11:02. A55: 11:11:03 to 12:00:54. One set after the other. 12 runs, all exit 0, stderr empty | observed 2026-12-30 |
| Display client | none: `display-manager` inactive and `fuser` listed no holder of `card0`, `card1` or `renderD128` before and after each set; during each set (about 90 s in) the only holder was the bench itself. Nothing was stopped | observed 2026-12-30 |
| Other load | 1-minute load average 0.30 before the session and 0.96 to 1.20 during and between the sets (the bench is one thread). The runner and its sampler ran on cpu6, away from both benched cores | observed 2026-12-30 |
| cpufreq governor | before: `ondemand` on all three policies (policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7). A76 set: `PIN performance` (policy4), then `RESTORE ondemand ok`. A55 set: `PIN performance` (policy0), then `RESTORE ondemand ok`. Read back after the directory was removed: `ondemand` on all three | observed 2026-12-30 |
| Clock before | policy0 1800000 kHz; policy4 and policy6 408000 kHz | observed 2026-12-30 |
| Clock during | benched core's clock, sampled about every second. A76: 2766 samples, all 2400000 kHz. A55: 2947 samples, all 1800000 kHz | observed 2026-12-30 |
| Clock after | policy0 600000, policy4 408000, policy6 408000 kHz | observed 2026-12-30 |
| Temperature (7 SoC thermal zones) | before 48.1 to 49.9 °C; samples during the A76 set 48.1 to 56.4 °C; during the A55 set 53.6 to 55.5 °C; after 53.6 to 54.5 °C | observed 2026-12-30 |
| Mapping attribute | dumb-buffer cache attribute not measured | not measured |
| Left as found | governors `ondemand`; temporary directory removed; no bench process left; no package installed, no module loaded, no reboot, no DRM, boot or udev setting changed | observed 2026-12-30 |

Raw files are in [`precompose-bench-map-direct-nanopc-t6-2026-12-30/`](precompose-bench-map-direct-nanopc-t6-2026-12-30/):
`bench-a76-perf-run1.log` to `-run6.log` and `bench-a55-perf-run1.log` to `-run6.log`; a `-summary.txt` for each
(`precompose-bench-summary.py`, all 12 `Verdict: OK, 205 cases parsed from a well-formed v1 log; timings only, not a display
result.`); `bench-CORE-perf-runs.txt` (`precompose-bench-runs.py`, both `Verdict: OK, 6 runs, 205 cases`);
`bench-CORE-perf-frame-fit.txt` (`precompose-frame-fit.py --refresh-hz 60`, exit 0; its `separate sum` columns are `n/a` because
`shadow-refresh` was not selected); and in [`raw/`](precompose-bench-map-direct-nanopc-t6-2026-12-30/raw/) the meta, snapshot,
sample, PIN, RESTORE, `.DONE`, stderr and client files.

## How to read the lines

Read from source (`drm-harness precompose-bench --help` and `tools/drm-harness/src/precompose.rs`):

- `map-unmap` (`M`) is the two maps plus the two unmaps of dumb buffers: the 1920x1080 destination and one overlay of the
  given size. The unmap follows the touch, so it **includes tearing down the touched pages**.
- `map-touch` is one word read per page of the overlay and one word written per page of its rectangle in the destination:
  **page faults plus the accesses themselves**, so it is an upper bound on the fault cost. `map` is all of it.
- `direct` and `direct-heapsrc` (`K`) write `source | 0xFF000000` over the rectangle without loading the destination. They
  **have no `DMA_BUF_IOCTL_SYNC` brackets and map once outside the timing**, like the shadow paths.
- `blend+sync` is `DrmBlender` over DMA-BUFs, which are mapped once at bind time. It has the sync brackets but **does not
  contain `M`**. `M` is what `DrmBlender` pays on buffers bound as dumb buffers, which it maps again in every blend.
- The kinds `premul100` and `premul25` have no direct line. `map` lines do not blend, so their kinds repeat the same work.

"One-frame total" is the `shadow-frame` (mapped overlay) or `shadow-frame-heapsrc` (heap overlay) line. Each median is over
the 6 per-run medians; spread is (max - min) / median of those.

## Summary

Figures are medians observed 2026-12-30; ranges, shares and ratios are inferred (computed) from the tables below.

- **`M` on A76** is 0.45 to 1.00 ms, 2.7 to 6.0 % of the frame period, growing with the overlay size. **On A55** it is 1.97
  to 3.92 ms, 11.8 to 23.5 %.
- **`M` against the 64x64 one-frame total:** larger than the total. A76: 112 to 282 % (mapped overlay), 660 to 1231 % (heap);
  A55: 332 to 392 % (mapped), 922 to 1403 % (heap).
- **`M` against the 256x256 one-frame total:** A76 7.6 to 18.8 % (mapped), 47 to 83 % (heap); A55 21.5 to 25.4 % (mapped),
  61 to 93 % (heap).
- **`map-touch`** is at most 0.076 ms on A76 and 2.6 ms on A55 (both at 1920x1080).
- **`K` against the one-frame blend plus copy (`b+c`)** is lower at every size, on both cores, with both sources, by more
  than either spread. `direct` is 0.039 to 0.047 of `b+c` on A76 and 0.104 to 0.111 on A55; `direct-heapsrc` against the
  `shadow-frame-heapsrc` parts is 0.085 to 0.116 on A76 and 0.031 to 0.039 on A55.
- **`K` against in-place `blend+sync`** (mapped overlay, sync brackets included): `direct` is 0.012 to 0.015 of it on A76 and
  0.056 to 0.059 on A55.
- **A76 run-to-run noise:** the direct paths spread 19 to 46 % (`direct`) and 43 to 94 % (`direct-heapsrc`)
  across runs, against at most 2.1 % on A55. At 1920x1080 the fifth A76 run gave 4.81 ms (`direct`) and 0.87 ms
  (`direct-heapsrc`) against about 7.7 and 2.0 ms in most others. The cause was not measured; take the A76 direct medians
  as that uncertain.

A likely reason for `map-unmap` being large even for a 64x64 overlay is that the destination mapping is always the full
1920x1080 buffer. That, and when the kernel populates the pages (the small A76 `map-touch` values), is inferred and was not
checked in the driver.

## Cortex-A76 (cpu4)

Table 1: mapping cost on Cortex-A76 (cpu4), medians over 6 runs in ms (run-to-run spread %), observed 2026-12-30T10:24:10Z to 2026-12-30T11:03:15Z (first and last log header). The shares are inferred (computed). `total` is the one-frame total; shares of it are given for 64x64 and 256x256 only.

| size | kind | map-unmap | map-touch | map | map-unmap % of 16.667 ms | map-unmap % of shadow-frame total | map-unmap % of shadow-frame-heapsrc total |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.452 (3.6) | 0.002 (18.2) | 0.453 (3.6) | 2.71 | 112.4 | 660.3 |
| 64x64 | premul100 | 0.450 (12.6) | 0.001 (0.1) | 0.452 (12.5) | 2.70 | 128.2 | 714.8 |
| 64x64 | premul25 | 0.447 (8.0) | 0.001 (0.1) | 0.449 (7.9) | 2.68 | 281.6 | 1230.5 |
| 256x256 | opaque | 0.474 (4.0) | 0.007 (4.0) | 0.481 (4.0) | 2.85 | 8.8 | 50.0 |
| 256x256 | premul100 | 0.469 (3.7) | 0.007 (4.0) | 0.476 (3.8) | 2.81 | 7.6 | 47.2 |
| 256x256 | premul25 | 0.476 (16.0) | 0.007 (3.9) | 0.484 (15.9) | 2.86 | 18.8 | 83.3 |
| 1920x120 | opaque | 0.517 (4.7) | 0.008 (14.3) | 0.525 (4.7) | 3.10 | - | - |
| 1920x120 | premul100 | 0.513 (10.0) | 0.008 (10.7) | 0.521 (9.8) | 3.08 | - | - |
| 1920x120 | premul25 | 0.511 (5.0) | 0.008 (14.3) | 0.519 (5.1) | 3.06 | - | - |
| 960x540 | opaque | 0.644 (18.7) | 0.029 (8.9) | 0.674 (18.3) | 3.87 | - | - |
| 960x540 | premul100 | 0.590 (7.4) | 0.028 (9.5) | 0.617 (7.5) | 3.54 | - | - |
| 960x540 | premul25 | 0.595 (5.0) | 0.027 (1.1) | 0.623 (4.9) | 3.57 | - | - |
| 1920x1080 | opaque | 1.000 (7.9) | 0.076 (14.1) | 1.077 (8.3) | 6.00 | - | - |
| 1920x1080 | premul100 | 1.000 (9.8) | 0.071 (15.5) | 1.072 (10.3) | 6.00 | - | - |
| 1920x1080 | premul25 | 0.977 (6.5) | 0.071 (14.8) | 1.048 (6.7) | 5.86 | - | - |

Table 2: in-place blend and one-frame blend totals on Cortex-A76 (cpu4), medians over 6 runs in ms (spread %), observed 2026-12-30T10:24:10Z to 2026-12-30T11:03:15Z (first and last log header).

| size | kind | blend | blend+sync | shadow-frame total | shadow-frame-heapsrc total |
|---|---|---|---|---|---|
| 64x64 | opaque | 1.034 (30.6) | 1.036 (30.5) | 0.402 (18.1) | 0.068 (11.9) |
| 64x64 | premul100 | 1.200 (25.5) | 1.051 (28.4) | 0.351 (19.7) | 0.063 (13.9) |
| 64x64 | premul25 | 0.316 (29.4) | 0.317 (29.2) | 0.159 (25.7) | 0.036 (23.3) |
| 256x256 | opaque | 16.407 (12.5) | 16.416 (0.8) | 5.369 (20.4) | 0.949 (14.2) |
| 256x256 | premul100 | 16.602 (29.1) | 16.642 (18.4) | 6.159 (18.9) | 0.995 (0.4) |
| 256x256 | premul25 | 5.013 (28.7) | 6.349 (21.9) | 2.529 (24.5) | 0.571 (22.6) |
| 1920x120 | opaque | 61.647 (5.9) | 61.735 (2.4) | 18.816 (2.6) | 3.513 (14.0) |
| 1920x120 | premul100 | 62.616 (2.2) | 62.520 (6.5) | 19.735 (8.6) | 3.472 (6.7) |
| 1920x120 | premul25 | 18.630 (1.3) | 18.639 (2.5) | 8.872 (23.3) | 1.968 (24.8) |
| 960x540 | opaque | 135.588 (8.3) | 141.004 (10.0) | 42.651 (7.7) | 7.583 (4.6) |
| 960x540 | premul100 | 142.663 (11.1) | 137.869 (11.5) | 44.795 (3.9) | 8.141 (1.3) |
| 960x540 | premul25 | 39.748 (2.8) | 39.747 (9.0) | 20.112 (0.3) | 5.049 (21.4) |
| 1920x1080 | opaque | 600.618 (2.1) | 601.988 (1.6) | 181.350 (4.0) | 29.958 (10.4) |
| 1920x1080 | premul100 | 609.934 (1.6) | 607.164 (0.3) | 193.315 (6.6) | 32.476 (0.5) |
| 1920x1080 | premul25 | 178.069 (5.4) | 180.207 (4.6) | 82.100 (6.0) | 18.223 (0.8) |

Table 3: direct opaque copy against blend+sync and the one-frame blend plus copy parts on Cortex-A76 (cpu4), opaque only, medians over 6 runs in ms (spread %), observed 2026-12-30T10:24:10Z to 2026-12-30T11:03:15Z (first and last log header). `b+c` is the sum of the blend and copy medians of the same logs; sums and ratios are inferred (computed).

| size | source | direct copy path | time | blend+sync (mapped overlay) | one-frame blend | one-frame copy | b+c | direct / blend+sync | direct / (b+c) |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | mapped | direct | 0.015 (19.2) | 1.036 | 0.372 (17.3) | 0.004 (33.3) | 0.376 | 0.015 | 0.040 |
| 64x64 | heap | direct-heapsrc | 0.005 (47.0) | 1.036 | 0.038 (0.0) | 0.004 (40.0) | 0.043 | 0.005 | 0.116 |
| 256x256 | mapped | direct | 0.198 (21.6) | 16.416 | 5.027 (19.3) | 0.056 (47.0) | 5.083 | 0.012 | 0.039 |
| 256x256 | heap | direct-heapsrc | 0.056 (49.2) | 16.416 | 0.606 (0.5) | 0.058 (51.9) | 0.665 | 0.003 | 0.085 |
| 1920x120 | mapped | direct | 0.798 (20.0) | 61.735 | 17.632 (2.1) | 0.200 (5.5) | 17.833 | 0.013 | 0.045 |
| 1920x120 | heap | direct-heapsrc | 0.246 (42.9) | 61.735 | 2.109 (0.5) | 0.243 (39.9) | 2.352 | 0.004 | 0.105 |
| 960x540 | mapped | direct | 1.890 (27.9) | 141.004 | 39.738 (6.4) | 0.642 (5.8) | 40.381 | 0.013 | 0.047 |
| 960x540 | heap | direct-heapsrc | 0.489 (52.6) | 141.004 | 4.805 (0.5) | 0.576 (16.9) | 5.380 | 0.003 | 0.091 |
| 1920x1080 | mapped | direct | 7.683 (46.3) | 601.988 | 168.302 (4.3) | 2.100 (4.7) | 170.401 | 0.013 | 0.045 |
| 1920x1080 | heap | direct-heapsrc | 2.010 (94.5) | 601.988 | 18.995 (0.2) | 2.069 (43.2) | 21.063 | 0.003 | 0.095 |

## Cortex-A55 (cpu0)

Table 4: mapping cost on Cortex-A55 (cpu0), medians over 6 runs in ms (run-to-run spread %), observed 2026-12-30T11:11:03Z to 2026-12-30T11:52:36Z (first and last log header). The shares are inferred (computed). `total` is the one-frame total; shares of it are given for 64x64 and 256x256 only.

| size | kind | map-unmap | map-touch | map | map-unmap % of 16.667 ms | map-unmap % of shadow-frame total | map-unmap % of shadow-frame-heapsrc total |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 1.969 (1.0) | 0.075 (0.4) | 2.045 (0.9) | 11.82 | 351.2 | 967.4 |
| 64x64 | premul100 | 1.971 (0.8) | 0.076 (0.4) | 2.049 (0.8) | 11.82 | 332.2 | 922.5 |
| 64x64 | premul25 | 1.968 (1.1) | 0.076 (1.5) | 2.046 (0.9) | 11.81 | 392.2 | 1402.8 |
| 256x256 | opaque | 2.036 (1.3) | 0.377 (0.3) | 2.418 (1.2) | 12.22 | 22.7 | 63.6 |
| 256x256 | premul100 | 2.032 (1.3) | 0.376 (0.6) | 2.413 (1.1) | 12.19 | 21.5 | 60.8 |
| 256x256 | premul25 | 2.031 (1.5) | 0.376 (1.2) | 2.413 (1.4) | 12.19 | 25.4 | 93.1 |
| 1920x120 | opaque | 2.186 (0.9) | 0.285 (1.1) | 2.475 (0.8) | 13.11 | - | - |
| 1920x120 | premul100 | 2.185 (1.3) | 0.285 (1.2) | 2.472 (1.1) | 13.11 | - | - |
| 1920x120 | premul25 | 2.187 (0.9) | 0.284 (1.2) | 2.475 (0.7) | 13.12 | - | - |
| 960x540 | opaque | 2.473 (0.7) | 1.226 (1.6) | 3.719 (0.4) | 14.84 | - | - |
| 960x540 | premul100 | 2.473 (0.6) | 1.226 (1.4) | 3.721 (0.3) | 14.84 | - | - |
| 960x540 | premul25 | 2.473 (0.6) | 1.226 (1.2) | 3.718 (0.4) | 14.84 | - | - |
| 1920x1080 | opaque | 3.925 (0.8) | 2.616 (1.4) | 6.534 (0.6) | 23.55 | - | - |
| 1920x1080 | premul100 | 3.924 (0.7) | 2.607 (0.8) | 6.520 (0.6) | 23.55 | - | - |
| 1920x1080 | premul25 | 3.924 (0.7) | 2.603 (0.9) | 6.517 (0.7) | 23.54 | - | - |

Table 5: in-place blend and one-frame blend totals on Cortex-A55 (cpu0), medians over 6 runs in ms (spread %), observed 2026-12-30T11:11:03Z to 2026-12-30T11:52:36Z (first and last log header).

| size | kind | blend | blend+sync | shadow-frame total | shadow-frame-heapsrc total |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.863 (1.4) | 0.864 (1.6) | 0.561 (0.5) | 0.204 (0.3) |
| 64x64 | premul100 | 0.897 (1.6) | 0.899 (1.6) | 0.593 (0.3) | 0.214 (0.3) |
| 64x64 | premul25 | 0.501 (1.2) | 0.503 (1.2) | 0.502 (0.6) | 0.140 (0.8) |
| 256x256 | opaque | 13.799 (0.5) | 13.805 (0.6) | 8.954 (0.2) | 3.201 (0.2) |
| 256x256 | premul100 | 14.350 (0.5) | 14.359 (0.7) | 9.465 (0.2) | 3.343 (0.1) |
| 256x256 | premul25 | 8.037 (0.4) | 8.040 (0.4) | 7.996 (0.3) | 2.181 (0.1) |
| 1920x120 | opaque | 48.490 (1.1) | 48.540 (1.1) | 31.222 (0.2) | 11.003 (0.2) |
| 1920x120 | premul100 | 50.368 (1.5) | 50.410 (1.4) | 32.959 (0.1) | 11.483 (0.2) |
| 1920x120 | premul25 | 28.217 (1.4) | 28.225 (1.3) | 27.907 (0.2) | 7.444 (0.6) |
| 960x540 | opaque | 109.031 (0.4) | 109.028 (0.5) | 70.462 (0.4) | 25.336 (1.1) |
| 960x540 | premul100 | 113.442 (0.5) | 113.472 (0.4) | 74.617 (0.6) | 26.790 (1.8) |
| 960x540 | premul25 | 63.472 (0.2) | 63.468 (0.2) | 63.110 (0.3) | 17.223 (0.4) |
| 1920x1080 | opaque | 435.730 (0.7) | 435.767 (0.6) | 278.261 (0.8) | 98.151 (1.6) |
| 1920x1080 | premul100 | 452.780 (0.5) | 452.946 (0.3) | 296.116 (0.1) | 103.465 (2.4) |
| 1920x1080 | premul25 | 253.955 (0.6) | 254.035 (0.6) | 251.295 (0.6) | 67.872 (2.3) |

Table 6: direct opaque copy against blend+sync and the one-frame blend plus copy parts on Cortex-A55 (cpu0), opaque only, medians over 6 runs in ms (spread %), observed 2026-12-30T11:11:03Z to 2026-12-30T11:52:36Z (first and last log header). `b+c` is the sum of the blend and copy medians of the same logs; sums and ratios are inferred (computed).

| size | source | direct copy path | time | blend+sync (mapped overlay) | one-frame blend | one-frame copy | b+c | direct / blend+sync | direct / (b+c) |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | mapped | direct | 0.049 (1.8) | 0.864 | 0.459 (0.5) | 0.003 (0.0) | 0.461 | 0.057 | 0.106 |
| 64x64 | heap | direct-heapsrc | 0.004 (0.0) | 0.864 | 0.101 (0.0) | 0.003 (8.3) | 0.105 | 0.005 | 0.039 |
| 256x256 | mapped | direct | 0.770 (0.3) | 13.805 | 7.368 (0.2) | 0.064 (3.6) | 7.432 | 0.056 | 0.104 |
| 256x256 | heap | direct-heapsrc | 0.055 (2.1) | 13.805 | 1.619 (0.5) | 0.063 (0.5) | 1.682 | 0.004 | 0.033 |
| 1920x120 | mapped | direct | 2.854 (0.8) | 48.540 | 25.812 (0.1) | 0.127 (3.2) | 25.939 | 0.059 | 0.110 |
| 1920x120 | heap | direct-heapsrc | 0.182 (0.3) | 48.540 | 5.600 (0.1) | 0.127 (3.7) | 5.727 | 0.004 | 0.032 |
| 960x540 | mapped | direct | 6.165 (0.2) | 109.028 | 58.181 (0.2) | 0.586 (11.8) | 58.767 | 0.057 | 0.105 |
| 960x540 | heap | direct-heapsrc | 0.419 (1.0) | 109.028 | 12.908 (0.5) | 0.724 (8.9) | 13.632 | 0.004 | 0.031 |
| 1920x1080 | mapped | direct | 25.726 (0.3) | 435.767 | 231.335 (0.4) | 1.302 (4.3) | 232.636 | 0.059 | 0.111 |
| 1920x1080 | heap | direct-heapsrc | 1.798 (1.0) | 435.767 | 51.080 (0.1) | 1.411 (7.0) | 52.491 | 0.004 | 0.034 |


## Which overlay sizes fit (one-frame path alone, without `M`)

From the `-frame-fit.txt` files, median one-frame total against the 16.667 ms frame period (inferred): on A76, mapped overlay:
64x64 and 256x256 fit for opaque and premul100, and also 1920x120 for premul25; heap overlay: every size up to 960x540 fits.
On A55, mapped: 64x64 and 256x256 fit; heap: 64x64, 256x256 and 1920x120 fit. No 1920x1080 case fits. A fit leaves out `M`,
commit, latch and producer time.

## Not measured

Display of any of these frames; commit and latch; producer time; the mapping's cache attribute; the other A76 and A55 cores;
the `ondemand` governor; `map` on DMA-BUF mappings; a direct copy with sync brackets or with the mapping inside the timing;
the arm64 machine code of the direct copy; the cause of the A76 run-to-run spread; hardware performance counters.  Whether a
sum of `M` and a one-frame total fits a frame was not measured in one timed iteration.

A CPU blend is not hardware composition. These figures are non-milestone and never count toward M1, M2 or M3.
