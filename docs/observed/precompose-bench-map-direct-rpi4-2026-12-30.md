# precompose-bench on the Raspberry Pi 4 (BCM2711, Cortex-A72): mapping cost and direct opaque copy, observed 2026-12-30

What mapping the dumb buffers costs (`map-unmap`, the figure `M` of
[section 11 of the shadow options note](../drm-blender-shadow-options.md)) and what a direct opaque copy costs
(`direct`, `direct-heapsrc`, the figure `K`), measured in the same logs as the in-place `blend+sync` and the one-frame
shadow path. One set of 5 runs on one Cortex-A72 core (cpu2), `--output 1920x1080`. Plan #504, item `map-rpi4`.
Earlier page on this board (not modified): [`precompose-bench-rpi4-2026-12-30.md`](precompose-bench-rpi4-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

These are **CPU times only**. **Nothing was committed or displayed**, and **commit and latch are not included**. The
attached sink is 1080x1080, so the 1920x1080 buffers are **full-size buffers that were not displayed**, and every
comparison with a 60 Hz period (16.667 ms) is **hypothetical**. A CPU blend is not hardware composition. These are
non-milestone timings; this page never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ab1e0bd2` | observed 2026-12-30 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `0123eb23d6ec8eb4741b16faf847c83070c0720111cdd8ed89efc5b3f23b8c30`, equal on host and board | observed 2026-12-30 |
| Transfer | scp into a `mktemp -d` directory on the board's disk, with the runner and conditions scripts (sha256 equal); removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 4 Model B, `Linux 6.12.62+rpt-rpi-v8`; not rebooted | observed 2026-12-30 |
| Mapping attribute of the dumb buffers | **not measured** | not measured |
| DRM device | `/dev/dri/card1`, driver `vc4-drm` (checked in sysfs) | observed 2026-12-30 |
| Display client | none before or after; checked every 30 s during the set (78 checks, all 0; `pgrep -x` for the usual compositor and X server names); none stopped or started. The board's other services were left running | observed 2026-12-30 |
| cpufreq governor | `ondemand` before, during and after. Writable by root only: `PIN skipped scaling_governor not writable`, `sudo` not used; `RESTORE ondemand ok` | observed 2026-12-30 |
| Clock | 1800000 kHz before and after; 2314 samples at 1 s on policy0 during the set, all 1800000 kHz (the maximum) | observed 2026-12-30 |
| Temperature (`cpu-thermal`) | before 65.7 °C; during 65.7 to 79.9 °C (median 76.9 °C); after 78.9 °C | observed 2026-12-30 |
| Firmware throttle flags | `vcgencmd get_throttled` = `0x0` before, at each check during, and after | observed 2026-12-30 |
| Restored | governor read back `ondemand`; no bench, sampler or session process left; directory removed; nothing installed, no reboot, no boot, DRM or udev change | observed 2026-12-30 |

Command, run 5 times by [`scripts/precompose-bench-board-run.sh`](../../scripts/precompose-bench-board-run-README.md)
(`--label a72 --cpu 2 --pin-governor`, started detached; [`raw/session.sh`](precompose-bench-map-direct-rpi4-2026-12-30/raw/session.sh)):

```
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b
  --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080
  --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc
```

100 iterations, 205 `BENCH` lines per log, 2026-12-30T10:24:54Z to 11:03:41Z, about 465 s per run; all exit 0 with empty
stderr. Logs, summaries and tables are in
[`precompose-bench-map-direct-rpi4-2026-12-30/`](precompose-bench-map-direct-rpi4-2026-12-30/).

## Verdict lines

- `precompose-bench-runs.py` over the 5 logs ([`runs.md`](precompose-bench-map-direct-rpi4-2026-12-30/runs.md)):
  `Verdict: OK, 5 runs, 205 cases`
- `precompose-bench-summary.py`, each of the 5 logs:
  `Verdict: OK, 205 cases parsed from a well-formed v1 log; timings only, not a display result.`
- Runner: `PIN skipped scaling_governor not writable`, `RESTORE ondemand ok`, `status=ok`, `runs_ok=5`.

## How to read the lines (read from source)

- `map-unmap` (`M`) is two `map_dumb_buffer` calls and two unmaps, for one destination (1920x1080) and one overlay. It
  includes tearing down the pages the touch faulted in.
- `map-touch` is one access in each page: page faults **plus** the accesses, so an **upper bound** on the fault cost.
  `map` is all of it.
- `direct` and `direct-heapsrc` write `source | 0xFF000000` over the rectangle without loading the destination. No sync
  brackets; buffers mapped once outside the timing. Opaque overlays only.
- `blend+sync` is `DrmBlender` over DMA-BUFs, which are mapped once at binding (`crates/composition-drm/src/blend.rs`).
  Its time does not contain `M`; `M` is what a blender bound to dumb buffers (`bind_dumb`) maps and unmaps per blend.

Medians and spreads are over the 5 per-run medians (spread = (max - min) / median). Timings are observed; sums, ratios,
shares and explanations are **inferred**.

## Mapping cost

Table 1: `map-unmap`, `map-touch` and `map` per size and kind, in the same logs as the blend paths, observed 2026-12-30.

| size | kind | map-unmap ms | spread % | map-touch ms | spread % | map ms | spread % |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.090 | 0.41 | 0.053 | 3.09 | 0.143 | 1.09 |
| 64x64 | premul100 | 0.093 | 6.43 | 0.053 | 3.85 | 0.147 | 5.09 |
| 64x64 | premul25 | 0.091 | 3.78 | 0.053 | 4.07 | 0.145 | 3.61 |
| 256x256 | opaque | 0.097 | 6.28 | 0.269 | 4.23 | 0.366 | 3.18 |
| 256x256 | premul100 | 0.096 | 6.70 | 0.268 | 4.27 | 0.366 | 2.86 |
| 256x256 | premul25 | 0.097 | 7.45 | 0.268 | 4.59 | 0.366 | 3.18 |
| 1920x120 | opaque | 0.105 | 6.21 | 0.193 | 4.78 | 0.300 | 3.11 |
| 1920x120 | premul100 | 0.104 | 7.11 | 0.191 | 3.64 | 0.301 | 2.87 |
| 1920x120 | premul25 | 0.104 | 7.05 | 0.191 | 4.14 | 0.297 | 4.66 |
| 960x540 | opaque | 0.123 | 2.05 | 0.847 | 3.77 | 0.970 | 3.27 |
| 960x540 | premul100 | 0.123 | 2.06 | 0.844 | 3.48 | 0.966 | 2.89 |
| 960x540 | premul25 | 0.123 | 2.04 | 0.843 | 3.58 | 0.966 | 3.13 |
| 1920x1080 | opaque | 0.167 | 3.56 | 1.728 | 3.71 | 1.899 | 3.41 |
| 1920x1080 | premul100 | 0.167 | 2.26 | 1.722 | 3.32 | 1.890 | 3.08 |
| 1920x1080 | premul25 | 0.166 | 4.16 | 1.723 | 3.48 | 1.889 | 3.42 |

- `map-unmap` is 0.09 to 0.17 ms and grows with the overlay size; `map-touch` grows from 0.05 ms to 1.73 ms (observed).
  The kind makes little difference (inferred).

### `map-unmap` as a share

Table 2: `map-unmap` as a share of the hypothetical frame period and of the one-frame (refresh, blend, copy) totals of the
same size and kind, observed 2026-12-30 (shares inferred).

| size | kind | map-unmap ms | of 16.667 ms | shadow-frame total ms | share | shadow-frame-heapsrc total ms | share |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.090 | 0.54 % | 0.642 | 14.0 % | 0.113 | 79.4 % |
| 64x64 | premul100 | 0.093 | 0.56 % | 0.685 | 13.6 % | 0.122 | 76.3 % |
| 64x64 | premul25 | 0.091 | 0.55 % | 0.276 | 33.1 % | 0.066 | 137.9 % |
| 256x256 | opaque | 0.097 | 0.58 % | 10.258 | 0.9 % | 1.779 | 5.5 % |
| 256x256 | premul100 | 0.096 | 0.58 % | 10.940 | 0.9 % | 1.913 | 5.0 % |
| 256x256 | premul25 | 0.097 | 0.58 % | 4.370 | 2.2 % | 1.000 | 9.7 % |

- Of the 16.667 ms period, `map-unmap` is 0.5 to 0.6 % at 64x64 and 256x256, and 1.0 % at 1920x1080 (inferred).
- At 64x64 it is 14 to 33 % of the mapped-source one-frame total and 76 to 138 % of the heap-source one. At 256x256 it
  is 0.9 to 2.2 % and 5 to 10 % (inferred). The shares are of totals that do not contain `M` themselves.

## Direct opaque copy, mapped overlay (`K`)

Table 3: opaque `direct` against `blend+sync` and the `shadow-frame` blend and copy parts, observed 2026-12-30 (sums and
ratios inferred).

| size | direct ms | spread % | min-max ms | ns_max ms | blend+sync ms | direct : blend+sync | shadow-frame blend ms | copy ms | blend+copy ms (b+c) | direct : b+c | shadow-frame refresh ms | total ms | direct : total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.023 | 4.99 | 0.022-0.023 | 0.057 | 0.851 | 0.027 | 0.607 | 0.005 | 0.612 | 0.038 | 0.030 | 0.642 | 0.036 |
| 256x256 | 0.342 | 57.42 | 0.332-0.528 | 0.797 | 13.565 | 0.025 | 9.706 | 0.089 | 9.795 | 0.035 | 0.457 | 10.258 | 0.033 |
| 1920x120 | 1.186 | 0.77 | 1.183-1.192 | 2.025 | 46.482 | 0.026 | 34.240 | 0.528 | 34.768 | 0.034 | 1.625 | 36.424 | 0.033 |
| 960x540 | 2.693 | 0.35 | 2.692-2.702 | 3.658 | 107.272 | 0.025 | 77.278 | 1.327 | 78.605 | 0.034 | 3.934 | 82.602 | 0.033 |
| 1920x1080 | 11.061 | 0.06 | 11.059-11.066 | 13.680 | 504.247 | 0.022 | 308.667 | 3.646 | 312.314 | 0.035 | 16.113 | 328.412 | 0.034 |

## Direct opaque copy, heap overlay

Table 4: opaque `direct-heapsrc` against `blend+sync` (mapped overlay) and the `shadow-frame-heapsrc` blend and copy
parts, observed 2026-12-30 (sums and ratios inferred).

| size | direct-heapsrc ms | spread % | min-max ms | ns_max ms | blend+sync ms | direct-heapsrc : blend+sync | shadow-frame-heapsrc blend ms | copy ms | blend+copy ms (b+c) | direct-heapsrc : b+c | shadow-frame-heapsrc refresh ms | total ms | direct-heapsrc : total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.005 | 308.28 | 0.005-0.022 | 0.022 | 0.851 | 0.006 | 0.074 | 0.005 | 0.080 | 0.067 | 0.034 | 0.113 | 0.047 |
| 256x256 | 0.089 | 2.49 | 0.087-0.089 | 0.357 | 13.565 | 0.007 | 1.180 | 0.090 | 1.269 | 0.070 | 0.497 | 1.779 | 0.050 |
| 1920x120 | 0.325 | 4.48 | 0.317-0.332 | 1.331 | 46.482 | 0.007 | 4.089 | 0.525 | 4.613 | 0.070 | 1.632 | 6.251 | 0.052 |
| 960x540 | 0.782 | 1.56 | 0.777-0.790 | 3.965 | 107.272 | 0.007 | 9.268 | 1.186 | 10.454 | 0.075 | 4.008 | 14.507 | 0.054 |
| 1920x1080 | 3.209 | 0.84 | 3.192-3.219 | 6.675 | 504.247 | 0.006 | 36.812 | 3.453 | 40.265 | 0.080 | 16.147 | 56.422 | 0.057 |

- `direct` takes 2.2 to 2.7 % of `blend+sync` and 3.4 to 3.8 % of the `shadow-frame` blend plus copy (inferred).
  `direct-heapsrc` takes 6.7 to 8.0 % of the `shadow-frame-heapsrc` blend plus copy (inferred).
- At 1920x1080 the medians are 11.06 ms (`direct`) and 3.21 ms (`direct-heapsrc`), against 312.3 ms and 40.3 ms for
  blend plus copy (observed; sums inferred). On the hypothetical 16.667 ms period both direct copies are below it and
  the other two are not (inferred). This leaves out commit, latch and everything else in a frame.
- Why `direct` is so much faster than the opaque blend from the same mapped overlay is **not measured**. A difference in
  load width in the compiled loops is one possible cause (inferred; the machine code was not checked).

## In-place and one-frame figures of the same logs

Table 5: in-place `blend` and `blend+sync` and the one-frame shadow totals, observed 2026-12-30 (differences inferred).

| size | kind | blend ms | blend+sync ms | sync - blend ms | shadow-frame ms | spread % | shadow-frame-heapsrc ms | spread % |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.848 | 0.851 | 0.003 | 0.642 | 3.18 | 0.113 | 4.83 |
| 64x64 | premul100 | 0.884 | 0.887 | 0.003 | 0.685 | 3.93 | 0.122 | 4.16 |
| 64x64 | premul25 | 0.296 | 0.299 | 0.002 | 0.276 | 4.83 | 0.066 | 9.01 |
| 256x256 | opaque | 13.564 | 13.565 | 0.001 | 10.258 | 3.63 | 1.779 | 2.79 |
| 256x256 | premul100 | 14.145 | 14.149 | 0.004 | 10.940 | 3.27 | 1.913 | 2.57 |
| 256x256 | premul25 | 4.731 | 4.733 | 0.002 | 4.370 | 3.32 | 1.000 | 4.99 |
| 1920x120 | opaque | 46.477 | 46.482 | 0.005 | 36.424 | 0.26 | 6.251 | 0.58 |
| 1920x120 | premul100 | 48.560 | 48.564 | 0.005 | 38.703 | 0.27 | 7.099 | 1.27 |
| 1920x120 | premul25 | 16.341 | 16.342 | 0.002 | 15.499 | 0.65 | 3.759 | 1.22 |
| 960x540 | opaque | 107.271 | 107.272 | 0.001 | 82.602 | 0.25 | 14.507 | 0.58 |
| 960x540 | premul100 | 111.951 | 111.963 | 0.012 | 87.622 | 0.06 | 16.071 | 0.35 |
| 960x540 | premul25 | 37.438 | 37.446 | 0.007 | 35.400 | 0.31 | 8.780 | 0.53 |
| 1920x1080 | opaque | 504.263 | 504.247 | -0.016 | 328.412 | 0.10 | 56.422 | 0.29 |
| 1920x1080 | premul100 | 522.591 | 522.579 | -0.012 | 348.898 | 0.04 | 61.962 | 0.63 |
| 1920x1080 | premul25 | 168.364 | 168.367 | 0.003 | 139.888 | 0.13 | 33.339 | 0.61 |

Frame period used for comparison: 16.667 ms (60 Hz, hypothetical). One-frame totals that fit it (inferred): mapped
source 64x64 and 256x256 (all kinds) and 1920x120 `premul25`; heap source 64x64, 256x256, 1920x120 (all kinds), and
960x540 (all kinds; by `ns_max` only `premul25`); 1920x1080 fits in no case.

- `blend+sync` differs from `blend` by -0.016 to +0.012 ms (inferred).
- The full one-frame table with `ns_max` and hypothetical fits is in
  [`frame-fit.md`](precompose-bench-map-direct-rpi4-2026-12-30/frame-fit.md) (`precompose-frame-fit.py --refresh-hz 60`).
  Its "separate sum" column is `n/a`: the separate `shadow-refresh` path was not run.

## Run to run

111 of 205 cases spread more than 2 % and 29 more than 5 % (observed). Two cases of run 5 are far off (observed; cause
not measured):

- `64x64-opaque-direct-heapsrc`: per-run medians 5.3 to 5.4 us in runs 1 to 4 and 21.8 us in run 5 (spread 308 %). The
  median over runs, 0.005 ms, is that of runs 1 to 4.
- `256x256-opaque-direct`: 0.332 to 0.343 ms in runs 1 to 4 and 0.528 ms in run 5 (spread 57 %).

The next largest spreads are refresh and copy parts of the one-frame paths (up to 19 %).

## Not measured

- The mapping attribute of the dumb buffers; page-fault counts; hardware performance counters.
- `M` with more than one overlay, or for DMA-BUF mappings.
- A direct copy of premultiplied kinds (there is none), a displayed frame, commit to latch.
- The `performance` governor, other cores, sizes and formats.
- A shadow buffer decision: none is made here.
