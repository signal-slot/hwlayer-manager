# precompose-bench on the OK3572-C, mapping cost and direct opaque copy on an A53 and an A73 core, observed 2026-12-30

`drm-harness precompose-bench` with `--paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`
on the Forlinx OK3572-C (RK3572): 5 runs on one Cortex-A53 core (cpu0) and 5 runs on one Cortex-A73 core (cpu6), in one
session. Plan #504, item `map-ok3572`. It measures the figures `M` (`map-unmap`) and `K` (`direct`, `direct-heapsrc`) of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) §11, which is not edited here. It takes no decision
on a shadow buffer. Earlier page of the same board and build procedure, not modified:
[`precompose-bench-ok3572-c-2026-12-30.md`](precompose-bench-ok3572-c-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

**These are CPU times only.** Nothing was committed or displayed, and commit and latch are not included. A CPU blend is
not hardware composition. This is non-milestone timing on dumb buffers and it never counts toward M1, M2 or M3.

Corrected 2026-12-31: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Summary

All figures are medians of 5 runs, observed 2026-12-30; ratios and sums are inferred.

| figure | A53 (cpu0) | A73 (cpu6) |
| --- | --- | --- |
| `map-unmap`, 64x64 to 1920x1080 overlay | 0.82 to 1.79 ms (4.9 to 10.7 % of the frame period) | 0.49 to 1.05 ms (3.0 to 6.3 %) |
| `map-unmap` / one-frame total, 64x64, mapped and heap source | 112 to 479 % | 74.5 to 694 % |
| `map-unmap` / one-frame total, 256x256, mapped and heap source | 7.3 to 31.1 % | 4.9 to 47.2 % |
| `direct` / `blend+sync`, opaque | 0.040 to 0.058 | 0.035 to 0.084 |
| `direct` / shadow-frame blend + copy | 0.108 to 0.118 | 0.138 to 0.152 |
| `direct-heapsrc` / shadow-frame-heapsrc blend + copy | 0.031 to 0.077 | 0.031 to 0.039 |

- For a 64x64 overlay, mapping and unmapping alone takes longer than the one-frame path with the heap source on both
  cores, and on the A53 longer than with the mapped source too (inferred from observed medians).
- `direct` at 1920x1080 is 32.6 ms on the A53 and 44.2 ms on the A73, longer than the frame period; `direct-heapsrc` is
  3.9 ms and 1.6 ms (observed 2026-12-30).
- The A73 takes longer than the A53 for `direct` (mapped overlay) at every size, and for `map-touch` at every size
  (observed 2026-12-30). Why was not measured.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ab1e0bd222c5` | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `0123eb23d6ec8eb4741b16faf847c83070c0720111cdd8ed89efc5b3f23b8c30`, equal on host and board | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh` (sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`) with `scripts/precompose-board-conditions.sh` (sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`), equal on host and board | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-map-direct-ok3572-c-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) from a `mktemp -d` directory on the board's root file system | observed 2026-12-30 |
| Board / kernel | OK3572-C, factory Buildroot image, Linux 6.12.58; cpu0-5 are Cortex-A53 (CPU part 0xd03), cpu6-7 Cortex-A73 (0xd09); policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7 | observed 2026-12-30 |
| Command | `taskset -c <0 or 6> ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`; 100 iterations (default); exit 0 in all 10 runs | observed 2026-12-30 |
| Output | log header `output=1920x1080 format=XR24`; HDMI-A-1 mode 1920x1080, 60 Hz, pixel clock 148500 kHz, totals 2200 x 1125. A DSI panel (1024x600, 56 Hz) was also lit; the bench output is not that size. Read from the DRM state after the runs | observed 2026-12-30 |
| Frame period | frame period 16.667 ms (60 Hz) | inferred |
| Display client | the factory Weston was running on both outputs and was not stopped; the bench needs no DRM master | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

`path=shadow` (the shadow blend without refresh), `shadow-heapsrc`, `shadow-refresh` and `heap` are not measured in this
session.

## Conditions

`loadavg` is the 1-minute figure at the start and end of each set (1.00 is the bench itself); it and the Weston ticks
were read per set, not per run. Temperatures are over the five SoC thermal zones (soc, gpu-npu, ddr, littlecore,
bigcore). Run start and end times are in the two meta files.

| Condition | cpu0 set | cpu6 set | Tag |
| --- | --- | --- | --- |
| Start and end UTC | 10:23:04 to 11:19:39 | 11:19:41 to 12:08:16 | observed 2026-12-30 |
| loadavg start, end | 0.04, 1.00 | 1.00, 1.00 | observed 2026-12-30 |
| Weston `utime`+`stime` ticks gained | 128 | 153 | observed 2026-12-30 |
| Governor before (policy0, 4, 6) | `schedutil`, `schedutil`, `schedutil` | `schedutil`, `schedutil`, `schedutil` | observed 2026-12-30 |
| Governor during | policy0 `performance`; policy4, 6 `schedutil` | policy6 `performance`; policy0, 4 `schedutil` | observed 2026-12-30 |
| Governor after restore | `schedutil`, `schedutil`, `schedutil` | `schedutil`, `schedutil`, `schedutil` | observed 2026-12-30 |
| Pin line | `PIN performance` | `PIN performance` | observed 2026-12-30 |
| Restore line | `RESTORE schedutil ok` | `RESTORE schedutil ok` | observed 2026-12-30 |
| Clock before (`scaling_cur_freq`, kHz; policy0, 4, 6) | 1800000, 1416000, 1200000 | 1800000, 2016000, 1200000 | observed 2026-12-30 |
| Clock during (pinned core, one sample per second) | all 3373 samples 2112000 | all 2893 samples 2208000 | observed 2026-12-30 |
| Clock in the after snapshot (policy0, 4, 6) | 1800000, 1608000, 1200000 | 1800000, 2016000, 1200000 | observed 2026-12-30 |
| Temperature before | 37.9 to 39.8 °C | 40.7 to 43.5 °C | observed 2026-12-30 |
| Temperature during | 37.9 to 46.2 °C | 40.7 to 47.2 °C | observed 2026-12-30 |
| Temperature after | 41.6 to 44.4 °C | 42.5 to 45.3 °C | observed 2026-12-30 |

`scaling_min_freq` read 408000, 1416000 and 408000 (policy0, 4, 6) in all four snapshots; before the session policy4
read 1608000. The scripts write no frequency limit (read from source); what moved it was not measured. No benchmarked
core is in policy4.

Left as found: all three governors `schedutil` (read back after the session), Weston still running with the same PID, the
temporary directory removed, no bench or sampler process left, no package or module installed, no reboot, no boot, DRM
or udev setting changed (observed 2026-12-30).

Verdict lines of `python3 -I scripts/precompose-bench-runs.py`:

- cpu0: `Verdict: OK, 5 runs, 205 cases`
- cpu6: `Verdict: OK, 5 runs, 205 cases`

Raw: [`raw/`](precompose-bench-map-direct-ok3572-c-2026-12-30/raw/) holds the driver, and per set the meta, pin, restore, snapshot, sample, display and `.DONE`
files. Standard error of all 10 runs was empty.

## How to read the lines

- `map-unmap` is the two maps plus the two unmaps of one destination and one overlay, as `DrmBlender` does them
  (read from source). It includes tearing down the pages the touch mapped in.
- `map-touch` is page faults plus the accesses themselves, so it is an upper bound on the fault cost (read from source).
- The base is always the 1920x1080 output-sized buffer; only the overlay and the touched rectangle change with the size
  (read from source). Which buffer accounts for how much of `map-unmap` was not measured.
- `direct` and `direct-heapsrc` have no sync brackets and map once outside the timing, like the shadow paths (read from
  source). They exist for `opaque` only. To compare them with a path that maps for every blend, `map-unmap` would have to
  be added; a sum of medians from separate paths is inferred, not a measured time.
- `blend` + copy of the one-frame path leaves out the refresh, which an opaque copy does not need (read from source).
  The `direct / total` columns include it.
- Spread is `(max-min)/median` over the 5 per-run medians. It is at most 5.8 % for `map-unmap` and `map`, and at most
  7.0 % for `map-touch`. It reaches 23.6 % for `direct` on the A53 (1920x1080; 20.6 % at 1920x120) and 16.4 % on the A73
  (1920x1080); for `direct-heapsrc` it reaches 12.5 % (A53, 1920x120) (inferred from the run tables of 2026-12-30). The
  cause was not measured, so read those `direct` ratios as less precise.

## Cortex-A53, cpu0

Logs: [run 1](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run1.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run1-summary.txt)), [run 2](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run2.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run2-summary.txt)), [run 3](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run3.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run3-summary.txt)), [run 4](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run4.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run4-summary.txt)), [run 5](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run5.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-run5-summary.txt)); [median and spread over runs](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-runs.txt); [one-frame fit](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a53-frame-fit.txt).

### Mapping cost

Table: mapping cost, cpu0 (no blend: map, touch, unmap), median ms of 5 runs and run-to-run spread (min-max ms; (max-min)/median), observed 2026-12-30; share of the 16.667 ms frame period inferred.

| size | kind | map-unmap ms | map-unmap min-max | spread % | map-touch ms | map-touch min-max | spread % | map ms | map min-max | spread % | map-unmap / frame period % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.826 | 0.810-0.829 | 2.22 | 0.036 | 0.036-0.036 | 0.46 | 0.862 | 0.846-0.865 | 2.14 | 5.0 |
| 64x64 | premul100 | 0.837 | 0.821-0.843 | 2.61 | 0.038 | 0.038-0.038 | 0.65 | 0.875 | 0.860-0.881 | 2.46 | 5.0 |
| 64x64 | premul25 | 0.823 | 0.811-0.824 | 1.60 | 0.036 | 0.036-0.036 | 0.81 | 0.860 | 0.847-0.860 | 1.54 | 4.9 |
| 256x256 | opaque | 0.864 | 0.845-0.868 | 2.59 | 0.194 | 0.194-0.195 | 0.62 | 1.059 | 1.039-1.063 | 2.24 | 5.2 |
| 256x256 | premul100 | 0.866 | 0.859-0.869 | 1.11 | 0.194 | 0.194-0.196 | 0.71 | 1.061 | 1.055-1.064 | 0.87 | 5.2 |
| 256x256 | premul25 | 0.852 | 0.846-0.855 | 1.02 | 0.184 | 0.183-0.184 | 0.41 | 1.036 | 1.030-1.038 | 0.80 | 5.1 |
| 1920x120 | opaque | 0.909 | 0.899-0.922 | 2.53 | 0.157 | 0.156-0.157 | 0.27 | 1.065 | 1.056-1.080 | 2.21 | 5.5 |
| 1920x120 | premul100 | 0.909 | 0.901-0.923 | 2.36 | 0.157 | 0.156-0.157 | 0.45 | 1.066 | 1.059-1.081 | 2.14 | 5.5 |
| 1920x120 | premul25 | 0.912 | 0.900-0.923 | 2.57 | 0.156 | 0.156-0.157 | 0.24 | 1.070 | 1.056-1.080 | 2.23 | 5.5 |
| 960x540 | opaque | 1.055 | 1.047-1.083 | 3.39 | 0.659 | 0.659-0.661 | 0.36 | 1.715 | 1.711-1.748 | 2.12 | 6.3 |
| 960x540 | premul100 | 1.054 | 1.048-1.077 | 2.76 | 0.660 | 0.659-0.663 | 0.61 | 1.714 | 1.710-1.743 | 1.95 | 6.3 |
| 960x540 | premul25 | 1.051 | 1.047-1.090 | 4.05 | 0.659 | 0.658-0.661 | 0.45 | 1.714 | 1.708-1.751 | 2.56 | 6.3 |
| 1920x1080 | opaque | 1.776 | 1.759-1.816 | 3.17 | 1.497 | 1.492-1.500 | 0.56 | 3.278 | 3.251-3.325 | 2.25 | 10.7 |
| 1920x1080 | premul100 | 1.783 | 1.751-1.827 | 4.28 | 1.451 | 1.448-1.455 | 0.54 | 3.245 | 3.203-3.291 | 2.71 | 10.7 |
| 1920x1080 | premul25 | 1.791 | 1.764-1.836 | 4.01 | 1.451 | 1.449-1.457 | 0.52 | 3.247 | 3.226-3.304 | 2.40 | 10.7 |

Table: map-unmap as a share of the one-frame blend totals, cpu0, inferred from observed medians of 2026-12-30.

| size | kind | map-unmap ms | shadow-frame total ms | share % | shadow-frame-heapsrc total ms | share % |
|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.826 | 0.707 | 116.7 | 0.223 | 370.8 |
| 64x64 | premul100 | 0.837 | 0.748 | 111.8 | 0.232 | 360.2 |
| 64x64 | premul25 | 0.823 | 0.666 | 123.7 | 0.172 | 478.6 |
| 256x256 | opaque | 0.864 | 11.306 | 7.6 | 3.616 | 23.9 |
| 256x256 | premul100 | 0.866 | 11.930 | 7.3 | 3.813 | 22.7 |
| 256x256 | premul25 | 0.852 | 10.609 | 8.0 | 2.736 | 31.1 |

### Direct opaque copy

Table: direct against blend+sync and the shadow-frame blend plus copy parts, opaque only, cpu0, median ms of 5 runs (spread %), observed 2026-12-30; sums and ratios inferred.

| size | direct | spread % | blend+sync | direct / blend+sync | shadow-frame refresh | blend | copy | total | blend + copy | direct / (blend + copy) | direct / total |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.068 | 2.34 | 1.710 | 0.040 | 0.132 | 0.572 | 0.003 | 0.707 | 0.575 | 0.118 | 0.096 |
| 256x256 | 1.061 | 0.50 | 18.928 | 0.056 | 2.022 | 9.183 | 0.095 | 11.306 | 9.278 | 0.114 | 0.094 |
| 1920x120 | 3.547 | 20.65 | 61.223 | 0.058 | 7.177 | 32.341 | 0.439 | 39.966 | 32.780 | 0.108 | 0.089 |
| 960x540 | 8.367 | 1.11 | 146.451 | 0.057 | 16.297 | 73.195 | 1.245 | 90.752 | 74.440 | 0.112 | 0.092 |
| 1920x1080 | 32.618 | 23.61 | 565.062 | 0.058 | 65.167 | 291.716 | 3.920 | 360.699 | 295.636 | 0.110 | 0.090 |

Table: direct-heapsrc against the shadow-frame-heapsrc blend and copy parts, opaque only, cpu0, median ms of 5 runs, observed 2026-12-30; sums and ratios inferred.

| size | direct-heapsrc | spread % | blend+sync | direct-heapsrc / blend+sync | shadow-frame-heapsrc refresh | blend | copy | total | blend + copy | direct-heapsrc / (blend + copy) | direct-heapsrc / total | direct-heapsrc / frame period % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.004 | 0.00 | 1.710 | 0.002 | 0.132 | 0.086 | 0.004 | 0.223 | 0.091 | 0.042 | 0.017 | 0.0 |
| 256x256 | 0.049 | 0.34 | 18.928 | 0.003 | 2.037 | 1.479 | 0.101 | 3.616 | 1.581 | 0.031 | 0.013 | 0.3 |
| 1920x120 | 0.353 | 12.47 | 61.223 | 0.006 | 7.121 | 5.089 | 0.440 | 12.669 | 5.529 | 0.064 | 0.028 | 2.1 |
| 960x540 | 0.958 | 3.99 | 146.451 | 0.007 | 16.391 | 11.761 | 1.208 | 29.377 | 12.969 | 0.074 | 0.033 | 5.7 |
| 1920x1080 | 3.856 | 2.14 | 565.062 | 0.007 | 65.682 | 45.775 | 4.526 | 116.203 | 50.300 | 0.077 | 0.033 | 23.1 |

### In-place blend and one-frame totals

Table: in-place blend (blend, blend+sync) and one-frame totals, cpu0, median ms of 5 runs, observed 2026-12-30.

| size | kind | blend | blend+sync | shadow-frame | shadow-frame-heapsrc |
|---|---|---|---|---|---|
| 64x64 | opaque | 1.157 | 1.710 | 0.707 | 0.223 |
| 64x64 | premul100 | 1.195 | 2.276 | 0.748 | 0.232 |
| 64x64 | premul25 | 0.673 | 1.759 | 0.666 | 0.172 |
| 256x256 | opaque | 18.336 | 18.928 | 11.306 | 3.616 |
| 256x256 | premul100 | 19.014 | 20.124 | 11.930 | 3.813 |
| 256x256 | premul25 | 10.798 | 11.912 | 10.609 | 2.736 |
| 1920x120 | opaque | 60.542 | 61.223 | 39.966 | 12.669 |
| 1920x120 | premul100 | 74.746 | 75.956 | 42.083 | 13.441 |
| 1920x120 | premul25 | 36.741 | 37.944 | 37.334 | 9.605 |
| 960x540 | opaque | 145.594 | 146.451 | 90.752 | 29.377 |
| 960x540 | premul100 | 150.701 | 152.062 | 95.622 | 30.920 |
| 960x540 | premul25 | 85.206 | 86.577 | 84.694 | 22.398 |
| 1920x1080 | opaque | 563.295 | 565.062 | 360.699 | 116.203 |
| 1920x1080 | premul100 | 665.923 | 668.263 | 379.815 | 121.720 |
| 1920x1080 | premul25 | 361.409 | 363.657 | 336.918 | 87.156 |

Fit against the frame period of 16.667 ms (inferred; output of `scripts/precompose-frame-fit.py --refresh-hz 60`,
logs of 2026-12-30). Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

## Cortex-A73, cpu6

Logs: [run 1](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run1.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run1-summary.txt)), [run 2](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run2.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run2-summary.txt)), [run 3](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run3.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run3-summary.txt)), [run 4](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run4.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run4-summary.txt)), [run 5](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run5.log) ([summary](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-run5-summary.txt)); [median and spread over runs](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-runs.txt); [one-frame fit](precompose-bench-map-direct-ok3572-c-2026-12-30/bench-a73-frame-fit.txt).

### Mapping cost

Table: mapping cost, cpu6 (no blend: map, touch, unmap), median ms of 5 runs and run-to-run spread (min-max ms; (max-min)/median), observed 2026-12-30; share of the 16.667 ms frame period inferred.

| size | kind | map-unmap ms | map-unmap min-max | spread % | map-touch ms | map-touch min-max | spread % | map ms | map min-max | spread % | map-unmap / frame period % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.493 | 0.485-0.501 | 3.29 | 0.061 | 0.061-0.062 | 0.54 | 0.554 | 0.547-0.563 | 2.94 | 3.0 |
| 64x64 | premul100 | 0.494 | 0.485-0.502 | 3.46 | 0.066 | 0.063-0.066 | 4.82 | 0.557 | 0.550-0.568 | 3.09 | 3.0 |
| 64x64 | premul25 | 0.492 | 0.482-0.498 | 3.24 | 0.062 | 0.062-0.063 | 1.48 | 0.555 | 0.544-0.560 | 2.94 | 3.0 |
| 256x256 | opaque | 0.518 | 0.499-0.528 | 5.54 | 0.324 | 0.308-0.324 | 4.76 | 0.842 | 0.821-0.852 | 3.64 | 3.1 |
| 256x256 | premul100 | 0.513 | 0.504-0.527 | 4.58 | 0.323 | 0.308-0.324 | 4.79 | 0.835 | 0.822-0.851 | 3.52 | 3.1 |
| 256x256 | premul25 | 0.513 | 0.501-0.527 | 5.03 | 0.301 | 0.301-0.311 | 3.35 | 0.824 | 0.802-0.828 | 3.12 | 3.1 |
| 1920x120 | opaque | 0.548 | 0.544-0.557 | 2.35 | 0.216 | 0.215-0.221 | 2.45 | 0.768 | 0.760-0.773 | 1.62 | 3.3 |
| 1920x120 | premul100 | 0.551 | 0.547-0.558 | 1.93 | 0.216 | 0.215-0.223 | 3.42 | 0.767 | 0.763-0.775 | 1.57 | 3.3 |
| 1920x120 | premul25 | 0.551 | 0.546-0.558 | 2.12 | 0.216 | 0.215-0.223 | 3.32 | 0.770 | 0.762-0.774 | 1.59 | 3.3 |
| 960x540 | opaque | 0.637 | 0.632-0.647 | 2.42 | 1.027 | 0.956-1.027 | 6.95 | 1.664 | 1.593-1.678 | 5.15 | 3.8 |
| 960x540 | premul100 | 0.643 | 0.631-0.649 | 2.85 | 1.027 | 0.956-1.027 | 6.95 | 1.671 | 1.587-1.684 | 5.79 | 3.9 |
| 960x540 | premul25 | 0.639 | 0.635-0.647 | 1.92 | 1.027 | 0.956-1.027 | 6.94 | 1.671 | 1.597-1.679 | 4.92 | 3.8 |
| 1920x1080 | opaque | 1.031 | 1.026-1.042 | 1.51 | 2.026 | 1.952-2.027 | 3.75 | 3.057 | 2.996-3.072 | 2.50 | 6.2 |
| 1920x1080 | premul100 | 1.042 | 1.036-1.057 | 2.04 | 1.963 | 1.962-1.967 | 0.25 | 3.006 | 3.000-3.023 | 0.76 | 6.3 |
| 1920x1080 | premul25 | 1.046 | 1.028-1.057 | 2.76 | 1.954 | 1.948-1.966 | 0.88 | 3.011 | 2.990-3.023 | 1.10 | 6.3 |

Table: map-unmap as a share of the one-frame blend totals, cpu6, inferred from observed medians of 2026-12-30.

| size | kind | map-unmap ms | shadow-frame total ms | share % | shadow-frame-heapsrc total ms | share % |
|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.493 | 0.608 | 81.1 | 0.124 | 396.6 |
| 64x64 | premul100 | 0.494 | 0.663 | 74.5 | 0.132 | 373.2 |
| 64x64 | premul25 | 0.492 | 0.576 | 85.4 | 0.071 | 694.5 |
| 256x256 | opaque | 0.518 | 9.695 | 5.3 | 1.981 | 26.1 |
| 256x256 | premul100 | 0.513 | 10.578 | 4.9 | 2.145 | 23.9 |
| 256x256 | premul25 | 0.513 | 9.162 | 5.6 | 1.088 | 47.2 |

### Direct opaque copy

Table: direct against blend+sync and the shadow-frame blend plus copy parts, opaque only, cpu6, median ms of 5 runs (spread %), observed 2026-12-30; sums and ratios inferred.

| size | direct | spread % | blend+sync | direct / blend+sync | shadow-frame refresh | blend | copy | total | blend + copy | direct / (blend + copy) | direct / total |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.080 | 1.66 | 2.277 | 0.035 | 0.037 | 0.568 | 0.004 | 0.608 | 0.572 | 0.141 | 0.132 |
| 256x256 | 1.274 | 0.77 | 22.187 | 0.057 | 0.521 | 9.087 | 0.085 | 9.695 | 9.172 | 0.139 | 0.131 |
| 1920x120 | 4.498 | 6.17 | 53.491 | 0.084 | 1.893 | 32.089 | 0.251 | 34.256 | 32.340 | 0.139 | 0.131 |
| 960x540 | 10.066 | 0.75 | 141.272 | 0.071 | 4.369 | 72.110 | 0.716 | 77.221 | 72.826 | 0.138 | 0.130 |
| 1920x1080 | 44.186 | 16.37 | 578.821 | 0.076 | 17.852 | 288.200 | 1.700 | 307.887 | 289.900 | 0.152 | 0.144 |

Table: direct-heapsrc against the shadow-frame-heapsrc blend and copy parts, opaque only, cpu6, median ms of 5 runs, observed 2026-12-30; sums and ratios inferred.

| size | direct-heapsrc | spread % | blend+sync | direct-heapsrc / blend+sync | shadow-frame-heapsrc refresh | blend | copy | total | blend + copy | direct-heapsrc / (blend + copy) | direct-heapsrc / total | direct-heapsrc / frame period % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.003 | 2.72 | 2.277 | 0.001 | 0.037 | 0.083 | 0.005 | 0.124 | 0.088 | 0.035 | 0.025 | 0.0 |
| 256x256 | 0.045 | 1.01 | 22.187 | 0.002 | 0.523 | 1.327 | 0.121 | 1.981 | 1.448 | 0.031 | 0.023 | 0.3 |
| 1920x120 | 0.185 | 5.26 | 53.491 | 0.003 | 1.907 | 4.578 | 0.209 | 6.743 | 4.787 | 0.039 | 0.028 | 1.1 |
| 960x540 | 0.403 | 1.53 | 141.272 | 0.003 | 4.389 | 10.455 | 0.696 | 15.551 | 11.151 | 0.036 | 0.026 | 2.4 |
| 1920x1080 | 1.614 | 4.21 | 578.821 | 0.003 | 18.855 | 41.313 | 1.671 | 61.834 | 42.984 | 0.038 | 0.026 | 9.7 |

### In-place blend and one-frame totals

Table: in-place blend (blend, blend+sync) and one-frame totals, cpu6, median ms of 5 runs, observed 2026-12-30.

| size | kind | blend | blend+sync | shadow-frame | shadow-frame-heapsrc |
|---|---|---|---|---|---|
| 64x64 | opaque | 1.110 | 2.277 | 0.608 | 0.124 |
| 64x64 | premul100 | 1.161 | 3.452 | 0.663 | 0.132 |
| 64x64 | premul25 | 0.671 | 2.936 | 0.576 | 0.071 |
| 256x256 | opaque | 20.920 | 22.187 | 9.695 | 1.981 |
| 256x256 | premul100 | 21.660 | 24.100 | 10.578 | 2.145 |
| 256x256 | premul25 | 11.495 | 13.881 | 9.162 | 1.088 |
| 1920x120 | opaque | 51.990 | 53.491 | 34.256 | 6.743 |
| 1920x120 | premul100 | 59.040 | 61.637 | 37.095 | 7.006 |
| 1920x120 | premul25 | 33.749 | 36.330 | 32.205 | 3.660 |
| 960x540 | opaque | 139.457 | 141.272 | 77.221 | 15.551 |
| 960x540 | premul100 | 146.235 | 149.208 | 83.876 | 16.141 |
| 960x540 | premul25 | 84.372 | 87.348 | 72.657 | 8.343 |
| 1920x1080 | opaque | 575.347 | 578.821 | 307.887 | 61.834 |
| 1920x1080 | premul100 | 523.685 | 528.431 | 333.544 | 64.487 |
| 1920x1080 | premul25 | 341.588 | 346.152 | 289.751 | 32.979 |

Fit against the frame period of 16.667 ms (inferred; output of `scripts/precompose-frame-fit.py --refresh-hz 60`,
logs of 2026-12-30). Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120, 960x540.
