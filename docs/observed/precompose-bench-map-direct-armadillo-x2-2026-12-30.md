# precompose-bench on the Armadillo-X2: mapping cost and direct opaque copy, observed 2026-12-30

`drm-harness precompose-bench` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53): 5 runs of
`blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc` under the `performance` governor, for the
figures `M` (line `map-unmap`) and `K` (lines `direct`, `direct-heapsrc`) of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) section 11. Plan #504, item `map-x2`.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (sums of
medians, ratios, shares, fits and explanations), **not measured**. Board identifiers are not written here.

All timings are CPU times only. Nothing was displayed or committed; commit and latch are not included.
This is a non-milestone timing of a CPU blend and CPU copies on dumb buffers. A CPU blend is not hardware composition.
The result never counts toward M1, M2 or M3.
The page makes no decision about a shadow buffer.

## Result

- **`M` (`map-unmap`, one destination and one overlay):** 0.152 ms at 64x64 to 0.278 ms at 1920x1080, that is
  0.91 to 1.67 % of the frame period (opaque; the other kinds differ by at most 0.001 ms). (observed; shares inferred)
- **`K` from the mapped overlay (`direct`):** 0.059, 0.934, 3.190, 7.336, 32.933 ms for the five sizes. (observed)
- **`K` from a heap overlay (`direct-heapsrc`):** 0.005, 0.065, 0.336, 0.848, 3.314 ms. (observed)
- **Frame period 16.667 ms** (inferred from the active mode 1920x1080 at 60.000 Hz). By median, `direct` alone fits it
  for 64x64, 256x256, 1920x120 and 960x540, not for 1920x1080; `direct-heapsrc` alone fits all five sizes. A fit
  here is the copy alone, not a frame. (inferred)
- `map-unmap` against the one-frame totals of the same size and kind: 22 to 26 % of `shadow-frame` and 62 to 92 % of
  `shadow-frame-heapsrc` at 64x64; 1.4 to 1.7 % and 4.0 to 6.1 % at 256x256. (inferred)
- `direct` takes 0.059 to 0.067 of the in-place `blend+sync` time (opaque, the five sizes). (inferred)
- The one-frame `shadow-frame` total fits for 64x64 and 256x256 (all three kinds); `shadow-frame-heapsrc` also fits for
  1920x120. Neither fits 960x540 or 1920x1080. (inferred)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `262df338e245`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; hashes on the build host ([`binaries.sha256`](precompose-bench-map-direct-armadillo-x2-2026-12-30/binaries.sha256)) and on the board ([`board.sha256`](precompose-bench-map-direct-armadillo-x2-2026-12-30/board.sha256)) are equal, also for the two scripts and the `probe` example | observed 2026-12-30 |
| Board / kernel | Armadillo-X2, Linux 6.12.105-0-at; one cpufreq policy (cpu0-3), 1200000-1600000 kHz; not rebooted | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`imx-drm`), 1920x1080 at 60.000 Hz, output XR24 1920x1080, the same before and after ([`raw/probe.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/probe.txt), [`raw/probe-after.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/probe-after.txt)) | observed 2026-12-30 |
| Display client | none: no process held a `/dev/dri/` node in the scans before and after the runs ([`raw/drm-clients-before.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/drm-clients-before.txt), [`raw/drm-clients-after.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/drm-clients-after.txt), both empty). The framebuffer console is `imx-drmdrmfb`. Nothing was stopped | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh --label a53 --cpu 0 --pin-governor` (5 runs), started detached (`nohup setsid`); the logs were then renamed `run-N.log` and the other runner files moved to `raw/` | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc` (205 `BENCH` lines per log, 100 iterations) | observed 2026-12-30 |
| CPU pinning | **none**: the board has no `taskset` (no busybox applet either); nothing installed. The runner records `unpinned (no taskset)`; `--cpu 0` only selects the sampled clock and the policy to pin | observed 2026-12-30 |
| Runs | 12:43:05 to 13:30:43 UTC, about 9.5 min each, all 5 exit 0, every `.err` file empty ([`raw/a53-meta.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/a53-meta.txt)) | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |
| Cleanup | temporary directory removed, no bench or sampler process left, governor read back `ondemand` | observed 2026-12-30 |

### Governor, clock and temperature

Temperatures are `soc-thermal` / `cpu-thermal` in °C.

| Moment (UTC) | governor | clock kHz | temperature soc / cpu °C | Tag |
| --- | --- | --- | --- | --- |
| Before (12:43:05, `raw/a53-snap-before.txt`) | ondemand | 1600000 | 52 / 54 | observed 2026-12-30 |
| Pin (`raw/a53-pin.txt`) | `PIN performance` |  |  | observed 2026-12-30 |
| During the runs (2837 samples, `raw/a53-sample.txt`) | performance | 1600000 in all | 52-55 / 54-58 | observed 2026-12-30 |
| Restore (`raw/a53-restore.txt`) | `RESTORE ondemand ok` |  |  | observed 2026-12-30 |
| After (13:30:43, `raw/a53-snap-after.txt`) | ondemand (as found) | 1200000 | 55 / 57 | observed 2026-12-30 |

## Mapping cost

Table: `map` path, observed 2026-12-30. Median of the 5 per-run medians in ms (min-max of the run medians, spread =
(max-min)/median). `map-touch` is page faults plus the accesses themselves, so it is an upper bound on the fault cost.
`map-unmap` comes after the touch, so it includes tearing down the touched pages. (read from source)

| size | kind | map-unmap ms | map-touch ms | map ms |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.152 (0.152-0.153, 0.90 %) | 0.065 (0.065-0.065, 0.19 %) | 0.217 (0.217-0.218, 0.52 %) |
| 64x64 | premul100 | 0.153 (0.153-0.154, 0.49 %) | 0.066 (0.066-0.066, 0.19 %) | 0.219 (0.219-0.220, 0.40 %) |
| 64x64 | premul25 | 0.153 (0.153-0.154, 0.33 %) | 0.066 (0.066-0.066, 0.19 %) | 0.219 (0.219-0.220, 0.40 %) |
| 256x256 | opaque | 0.159 (0.159-0.163, 2.36 %) | 0.333 (0.333-0.333, 0.11 %) | 0.492 (0.492-0.496, 0.79 %) |
| 256x256 | premul100 | 0.159 (0.159-0.163, 2.59 %) | 0.333 (0.333-0.333, 0.04 %) | 0.492 (0.492-0.496, 0.84 %) |
| 256x256 | premul25 | 0.159 (0.159-0.163, 2.59 %) | 0.333 (0.333-0.334, 0.45 %) | 0.492 (0.491-0.499, 1.53 %) |
| 1920x120 | opaque | 0.176 (0.173-0.180, 4.33 %) | 0.255 (0.255-0.259, 1.67 %) | 0.431 (0.428-0.442, 3.42 %) |
| 1920x120 | premul100 | 0.176 (0.172-0.177, 2.78 %) | 0.255 (0.255-0.255, 0.29 %) | 0.431 (0.427-0.433, 1.36 %) |
| 1920x120 | premul25 | 0.176 (0.172-0.177, 2.34 %) | 0.255 (0.255-0.255, 0.15 %) | 0.431 (0.427-0.432, 0.99 %) |
| 960x540 | opaque | 0.201 (0.201-0.202, 0.62 %) | 1.088 (1.087-1.088, 0.13 %) | 1.290 (1.288-1.293, 0.42 %) |
| 960x540 | premul100 | 0.201 (0.201-0.201, 0.06 %) | 1.088 (1.087-1.090, 0.29 %) | 1.290 (1.289-1.293, 0.34 %) |
| 960x540 | premul25 | 0.201 (0.201-0.201, 0.37 %) | 1.088 (1.087-1.088, 0.05 %) | 1.289 (1.288-1.291, 0.20 %) |
| 1920x1080 | opaque | 0.278 (0.278-0.279, 0.36 %) | 2.310 (2.310-2.313, 0.15 %) | 2.590 (2.588-2.594, 0.24 %) |
| 1920x1080 | premul100 | 0.279 (0.278-0.279, 0.27 %) | 2.313 (2.310-2.317, 0.30 %) | 2.592 (2.589-2.597, 0.30 %) |
| 1920x1080 | premul25 | 0.279 (0.278-0.280, 0.63 %) | 2.313 (2.311-2.322, 0.49 %) | 2.594 (2.589-2.604, 0.60 %) |

### `map-unmap` as a share

Share of the 16.667 ms frame period, and, for the 64x64 and 256x256 overlays, of the one-frame total of the same size and
kind. The totals do not contain a map or unmap: the bench maps once, outside the timing (read from source). All inferred.

| size | kind | % of frame period | % of shadow-frame total | % of shadow-frame-heapsrc total |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.91 | 23.3 | 65.1 |
| 64x64 | premul100 | 0.92 | 22.2 | 62.3 |
| 64x64 | premul25 | 0.92 | 26.0 | 92.3 |
| 256x256 | opaque | 0.95 | 1.5 | 4.2 |
| 256x256 | premul100 | 0.95 | 1.4 | 4.0 |
| 256x256 | premul25 | 0.95 | 1.7 | 6.1 |
| 1920x120 | opaque | 1.06 | - | - |
| 1920x120 | premul100 | 1.05 | - | - |
| 1920x120 | premul25 | 1.06 | - | - |
| 960x540 | opaque | 1.21 | - | - |
| 960x540 | premul100 | 1.21 | - | - |
| 960x540 | premul25 | 1.21 | - | - |
| 1920x1080 | opaque | 1.67 | - | - |
| 1920x1080 | premul100 | 1.67 | - | - |
| 1920x1080 | premul25 | 1.67 | - | - |

## Direct opaque copy (opaque only)

The `direct` paths have no sync brackets and map once, outside the timing (read from source). The premultiplied kinds have
no `direct` line.

Table: `direct` and `direct-heapsrc` against the in-place blend, observed 2026-12-30. Same notation as above; `max` is the
largest single iteration over all runs.

| size | direct ms | direct max ms | direct-heapsrc ms | direct-heapsrc max ms | blend ms | blend+sync ms |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.059 (0.059-0.060, 0.63 %) | 0.255 | 0.005 (0.005-0.005, 0.00 %) | 0.006 | 0.966 (0.965-0.967, 0.16 %) | 0.969 (0.968-0.970, 0.13 %) |
| 256x256 | 0.934 (0.933-0.934, 0.04 %) | 1.330 | 0.065 (0.065-0.067, 3.29 %) | 0.174 | 15.422 (15.419-15.427, 0.05 %) | 15.426 (15.421-15.434, 0.08 %) |
| 1920x120 | 3.190 (3.189-3.195, 0.19 %) | 3.856 | 0.336 (0.327-0.352, 7.47 %) | 0.782 | 54.123 (54.117-54.165, 0.09 %) | 54.128 (54.122-54.198, 0.14 %) |
| 960x540 | 7.336 (7.334-7.343, 0.12 %) | 7.830 | 0.848 (0.844-0.853, 1.03 %) | 1.562 | 121.935 (121.925-122.009, 0.07 %) | 121.939 (121.934-122.013, 0.07 %) |
| 1920x1080 | 32.933 (32.926-32.938, 0.04 %) | 33.586 | 3.314 (3.256-4.174, 27.71 %) | 5.962 | 490.879 (490.841-491.465, 0.13 %) | 490.951 (490.944-491.383, 0.09 %) |

Table: `direct` against the `shadow-frame` parts and total from the same logs, opaque, observed 2026-12-30. Medians in ms; `blend+copy` and the ratios are inferred.

| size | direct | refresh | blend | copy | blend+copy | total | direct : (blend+copy) | direct : total | direct : copy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.059 | 0.114 | 0.535 | 0.004 | 0.539 | 0.653 | 0.110 | 0.091 | 15.83 |
| 256x256 | 0.934 | 1.746 | 8.602 | 0.115 | 8.716 | 10.468 | 0.107 | 0.089 | 8.15 |
| 1920x120 | 3.190 | 6.222 | 30.519 | 0.544 | 31.063 | 37.353 | 0.103 | 0.085 | 5.86 |
| 960x540 | 7.336 | 14.398 | 68.654 | 1.197 | 69.851 | 84.316 | 0.105 | 0.087 | 6.13 |
| 1920x1080 | 32.933 | 58.000 | 273.907 | 3.425 | 277.333 | 335.384 | 0.119 | 0.098 | 9.61 |

Table: `direct-heapsrc` against the `shadow-frame-heapsrc` parts and total from the same logs, opaque, observed 2026-12-30. Medians in ms; `blend+copy` and the ratios are inferred.

| size | direct-heapsrc | refresh | blend | copy | blend+copy | total | direct-heapsrc : (blend+copy) | direct-heapsrc : total | direct-heapsrc : copy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.005 | 0.114 | 0.115 | 0.005 | 0.120 | 0.234 | 0.040 | 0.020 | 0.93 |
| 256x256 | 0.065 | 1.748 | 1.917 | 0.079 | 1.996 | 3.753 | 0.032 | 0.017 | 0.82 |
| 1920x120 | 0.336 | 6.235 | 6.587 | 0.453 | 7.041 | 13.326 | 0.048 | 0.025 | 0.74 |
| 960x540 | 0.848 | 14.431 | 15.103 | 1.139 | 16.243 | 30.698 | 0.052 | 0.028 | 0.74 |
| 1920x1080 | 3.314 | 58.189 | 59.522 | 3.363 | 62.885 | 121.116 | 0.053 | 0.027 | 0.99 |

Table: `direct` against `blend+sync`, opaque, observed 2026-12-30; ratios inferred.

| size | direct : blend+sync | blend+sync : direct | direct % of frame period | direct-heapsrc % of frame period |
| --- | --- | --- | --- | --- |
| 64x64 | 0.061 | 16.32 | 0.4 | 0.0 |
| 256x256 | 0.061 | 16.53 | 5.6 | 0.4 |
| 1920x120 | 0.059 | 16.97 | 19.1 | 2.0 |
| 960x540 | 0.060 | 16.62 | 44.0 | 5.1 |
| 1920x1080 | 0.067 | 14.91 | 197.6 | 19.9 |

Reading (inferred):

- `direct` is far below the in-place blend and below blend plus copy because it never loads the destination (read from
  source; the arm64 machine code was not inspected). Loads from the mapped destination being slow on this board would
  explain the gap; the mapping attribute is not measured.
- `direct` still reads the mapped overlay, and costs several times `direct-heapsrc`. `direct-heapsrc` takes 0.74 to 0.99
  of the `shadow-frame-heapsrc` copy part alone: both read heap memory and write the mapping.
- `direct-heapsrc` needs the overlay in heap memory already. The cost of getting it there is not in the line.

## Spread and limits

- Run-to-run spread of the medians is at most 7.5 % for every line in the tables above except `direct-heapsrc` at
  1920x1080: 27.71 % (3.256-4.174 ms). The cause is not measured. (observed; bound inferred)
- The runs were unpinned, so the scheduler could move the bench between the four cores. (inferred)
- The separate `shadow`, `shadow-heapsrc` and `shadow-refresh` paths were not measured in this session.
- One session on one board at one mode. Cold caches after a real display frame, a concurrent GL client, presentation,
  commit and latch are not measured.
- `M` here is for one destination and one overlay, with mappings touched as described; how `DrmBlender` would use it is not
  decided here.

## Verdict lines

- `precompose-bench-runs.py` over the 5 logs ([`runs.md`](precompose-bench-map-direct-armadillo-x2-2026-12-30/runs.md)): `Verdict: OK, 5 runs, 205 cases`
- Runner (`raw/a53.DONE`): `status=ok`, `runs_ok=5`, `runs=5`, `restore=ok`, `exit=0`
- `PIN performance`; `RESTORE ondemand ok`
- One-frame fit table: [`frame-fit.md`](precompose-bench-map-direct-armadillo-x2-2026-12-30/frame-fit.md) (`precompose-frame-fit.py --refresh-hz 60`; its `separate sum`
  columns are `n/a` because the separate `shadow` paths were not run)
- Per-run tables: `precompose-bench-map-direct-armadillo-x2-2026-12-30/run-N-summary.md`
