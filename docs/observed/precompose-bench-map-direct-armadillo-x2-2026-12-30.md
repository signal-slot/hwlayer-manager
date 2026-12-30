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
- **`K` from the mapped overlay (`direct`):** 0.059, 0.933, 3.191, 7.337, 32.942 ms for the five sizes. (observed)
- **`K` from a heap overlay (`direct-heapsrc`):** 0.004, 0.064, 0.339, 0.848, 3.289 ms. (observed)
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
| Tested commit | `a177b5542603`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; hashes on the build host ([`binaries.sha256`](precompose-bench-map-direct-armadillo-x2-2026-12-30/binaries.sha256)) and on the board ([`board.sha256`](precompose-bench-map-direct-armadillo-x2-2026-12-30/board.sha256)) are equal, also for the two scripts and the `probe` example | observed 2026-12-30 |
| Board / kernel | Armadillo-X2, Linux 6.12.105-0-at; one cpufreq policy (cpu0-3), 1200000-1600000 kHz; booted a few minutes before the session, not rebooted by it | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`imx-drm`), 1920x1080 at 60.000 Hz, output XR24 1920x1080, the same before and after ([`raw/probe.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/probe.txt), [`raw/probe-after.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/probe-after.txt)) | observed 2026-12-30 |
| Display client | none: no process held a `/dev/dri/` node in the scans before and after the runs ([`raw/drm-clients-before.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/drm-clients-before.txt), [`raw/drm-clients-after.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/drm-clients-after.txt), both empty). The framebuffer console is `imx-drmdrmfb`. Nothing was stopped | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh --label a53 --cpu 0 --pin-governor` (5 runs), started detached (`nohup setsid`); the logs were then renamed `run-N.log` and the other runner files moved to `raw/` | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc` (205 `BENCH` lines per log, 100 iterations) | observed 2026-12-30 |
| CPU pinning | **none**: the board has no `taskset` (no busybox applet either); nothing installed. The runner records `unpinned (no taskset)`; `--cpu 0` only selects the sampled clock and the policy to pin | observed 2026-12-30 |
| Runs | 18:18:36 to 19:06:14 UTC, about 9.5 min each, all 5 exit 0, every `.err` file empty ([`raw/a53-meta.txt`](precompose-bench-map-direct-armadillo-x2-2026-12-30/raw/a53-meta.txt)) | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |
| Cleanup | temporary directory (on the eMMC, under `/var/app/volumes`) removed, no bench or sampler process left, governor read back `ondemand` | observed 2026-12-30 |

### Governor, clock and temperature

Temperatures are `soc-thermal` / `cpu-thermal` in °C.

| Moment (UTC) | governor | clock kHz | temperature soc / cpu °C | Tag |
| --- | --- | --- | --- | --- |
| Before (18:18:36, `raw/a53-snap-before.txt`) | ondemand | 1600000 | 49 / 50 | observed 2026-12-30 |
| Pin (`raw/a53-pin.txt`) | `PIN performance` |  |  | observed 2026-12-30 |
| During the runs (2837 samples, `raw/a53-sample.txt`) | not sampled (pinned to `performance` by the line above) | 1600000 in all | 48-52 / 51-54 | observed 2026-12-30 |
| Restore (`raw/a53-restore.txt`) | `RESTORE ondemand ok` |  |  | observed 2026-12-30 |
| After (19:06:14, `raw/a53-snap-after.txt`) | ondemand (as found) | 1200000 | 51 / 53 | observed 2026-12-30 |

## Mapping cost

Table: `map` path, observed 2026-12-30. Median of the 5 per-run medians in ms (min-max of the run medians, spread =
(max-min)/median). `map-touch` is page faults plus the accesses themselves, so it is an upper bound on the fault cost.
`map-unmap` comes after the touch, so it includes tearing down the touched pages. (read from source)

| size | kind | map-unmap ms | map-touch ms | map ms |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.152 (0.152-0.153, 0.49 %) | 0.065 (0.065-0.065, 0.38 %) | 0.218 (0.217-0.218, 0.17 %) |
| 64x64 | premul100 | 0.153 (0.153-0.153, 0.16 %) | 0.066 (0.066-0.066, 0.57 %) | 0.219 (0.219-0.220, 0.29 %) |
| 64x64 | premul25 | 0.153 (0.149-0.153, 2.61 %) | 0.066 (0.066-0.067, 1.70 %) | 0.219 (0.217-0.220, 1.31 %) |
| 256x256 | opaque | 0.159 (0.158-0.161, 1.49 %) | 0.333 (0.332-0.336, 1.16 %) | 0.492 (0.491-0.496, 1.19 %) |
| 256x256 | premul100 | 0.159 (0.159-0.159, 0.47 %) | 0.334 (0.332-0.334, 0.67 %) | 0.493 (0.490-0.493, 0.58 %) |
| 256x256 | premul25 | 0.159 (0.158-0.159, 0.71 %) | 0.334 (0.332-0.334, 0.79 %) | 0.493 (0.490-0.494, 0.79 %) |
| 1920x120 | opaque | 0.173 (0.172-0.177, 2.46 %) | 0.255 (0.255-0.255, 0.10 %) | 0.428 (0.427-0.432, 1.02 %) |
| 1920x120 | premul100 | 0.173 (0.172-0.176, 2.25 %) | 0.255 (0.255-0.256, 0.20 %) | 0.428 (0.428-0.432, 1.05 %) |
| 1920x120 | premul25 | 0.172 (0.172-0.176, 2.54 %) | 0.255 (0.255-0.256, 0.49 %) | 0.428 (0.427-0.432, 1.20 %) |
| 960x540 | opaque | 0.202 (0.201-0.202, 0.50 %) | 1.089 (1.088-1.091, 0.31 %) | 1.294 (1.290-1.295, 0.43 %) |
| 960x540 | premul100 | 0.201 (0.201-0.201, 0.31 %) | 1.088 (1.088-1.094, 0.52 %) | 1.293 (1.291-1.296, 0.44 %) |
| 960x540 | premul25 | 0.201 (0.201-0.202, 0.43 %) | 1.088 (1.078-1.090, 1.15 %) | 1.293 (1.283-1.295, 0.86 %) |
| 1920x1080 | opaque | 0.278 (0.278-0.278, 0.31 %) | 2.312 (2.286-2.318, 1.36 %) | 2.591 (2.568-2.597, 1.12 %) |
| 1920x1080 | premul100 | 0.278 (0.278-0.279, 0.36 %) | 2.309 (2.290-2.319, 1.26 %) | 2.592 (2.571-2.599, 1.07 %) |
| 1920x1080 | premul25 | 0.278 (0.277-0.280, 0.85 %) | 2.314 (2.289-2.316, 1.16 %) | 2.594 (2.567-2.597, 1.18 %) |

### `map-unmap` as a share

Share of the 16.667 ms frame period, and, for the 64x64 and 256x256 overlays, of the one-frame total of the same size and
kind. The totals do not contain a map or unmap: the bench maps once, outside the timing (read from source). All inferred.

| size | kind | % of frame period | % of shadow-frame total | % of shadow-frame-heapsrc total |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.91 | 23.3 | 65.2 |
| 64x64 | premul100 | 0.92 | 22.2 | 62.4 |
| 64x64 | premul25 | 0.92 | 26.0 | 92.3 |
| 256x256 | opaque | 0.95 | 1.5 | 4.2 |
| 256x256 | premul100 | 0.95 | 1.4 | 4.0 |
| 256x256 | premul25 | 0.95 | 1.7 | 6.1 |
| 1920x120 | opaque | 1.04 | - | - |
| 1920x120 | premul100 | 1.04 | - | - |
| 1920x120 | premul25 | 1.03 | - | - |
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
| 64x64 | 0.059 (0.059-0.059, 0.21 %) | 0.096 | 0.004 (0.004-0.004, 0.00 %) | 0.227 | 0.966 (0.965-0.968, 0.27 %) | 0.969 (0.969-0.970, 0.13 %) |
| 256x256 | 0.933 (0.933-0.934, 0.08 %) | 1.299 | 0.064 (0.064-0.064, 0.39 %) | 0.109 | 15.428 (15.425-15.442, 0.11 %) | 15.432 (15.428-15.440, 0.08 %) |
| 1920x120 | 3.191 (3.190-3.192, 0.08 %) | 3.630 | 0.339 (0.332-0.378, 13.52 %) | 0.756 | 54.143 (54.139-54.193, 0.10 %) | 54.145 (54.142-54.178, 0.07 %) |
| 960x540 | 7.337 (7.336-7.339, 0.04 %) | 8.039 | 0.848 (0.844-0.870, 3.05 %) | 1.404 | 121.969 (121.966-122.142, 0.14 %) | 121.973 (121.961-122.127, 0.14 %) |
| 1920x1080 | 32.942 (32.938-32.965, 0.08 %) | 34.916 | 3.289 (3.261-4.180, 27.94 %) | 5.921 | 491.002 (490.914-491.509, 0.12 %) | 491.035 (490.987-491.544, 0.11 %) |

Table: `direct` against the `shadow-frame` parts and total from the same logs, opaque, observed 2026-12-30. Medians in ms; `blend+copy` and the ratios are inferred.

| size | direct | refresh | blend | copy | blend+copy | total | direct : (blend+copy) | direct : total | direct : copy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.059 | 0.114 | 0.535 | 0.004 | 0.539 | 0.653 | 0.109 | 0.090 | 15.16 |
| 256x256 | 0.933 | 1.746 | 8.594 | 0.093 | 8.687 | 10.433 | 0.107 | 0.089 | 10.08 |
| 1920x120 | 3.191 | 6.222 | 30.553 | 0.537 | 31.090 | 37.315 | 0.103 | 0.086 | 5.94 |
| 960x540 | 7.337 | 14.418 | 68.662 | 1.192 | 69.854 | 84.263 | 0.105 | 0.087 | 6.16 |
| 1920x1080 | 32.942 | 58.042 | 273.904 | 3.408 | 277.312 | 335.359 | 0.119 | 0.098 | 9.67 |

Table: `direct-heapsrc` against the `shadow-frame-heapsrc` parts and total from the same logs, opaque, observed 2026-12-30. Medians in ms; `blend+copy` and the ratios are inferred.

| size | direct-heapsrc | refresh | blend | copy | blend+copy | total | direct-heapsrc : (blend+copy) | direct-heapsrc : total | direct-heapsrc : copy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.004 | 0.114 | 0.115 | 0.005 | 0.120 | 0.234 | 0.038 | 0.019 | 0.88 |
| 256x256 | 0.064 | 1.745 | 1.915 | 0.078 | 1.993 | 3.744 | 0.032 | 0.017 | 0.82 |
| 1920x120 | 0.339 | 6.220 | 6.627 | 0.453 | 7.080 | 13.313 | 0.048 | 0.025 | 0.75 |
| 960x540 | 0.848 | 14.439 | 15.090 | 1.138 | 16.229 | 30.652 | 0.052 | 0.028 | 0.74 |
| 1920x1080 | 3.289 | 58.130 | 59.534 | 3.365 | 62.899 | 121.043 | 0.052 | 0.027 | 0.98 |

Table: `direct` against `blend+sync`, opaque, observed 2026-12-30; ratios inferred.

| size | direct : blend+sync | blend+sync : direct | direct % of frame period | direct-heapsrc % of frame period |
| --- | --- | --- | --- | --- |
| 64x64 | 0.061 | 16.50 | 0.4 | 0.0 |
| 256x256 | 0.060 | 16.54 | 5.6 | 0.4 |
| 1920x120 | 0.059 | 16.97 | 19.1 | 2.0 |
| 960x540 | 0.060 | 16.62 | 44.0 | 5.1 |
| 1920x1080 | 0.067 | 14.91 | 197.6 | 19.7 |

Reading (inferred):

- `direct` is far below the in-place blend and below blend plus copy because it never loads the destination (read from
  source; the arm64 machine code was not inspected). Loads from the mapped destination being slow on this board would
  explain the gap; the mapping attribute is not measured.
- `direct` still reads the mapped overlay, and costs several times `direct-heapsrc`. `direct-heapsrc` takes 0.74 to 0.98
  of the `shadow-frame-heapsrc` copy part alone: both read heap memory and write the mapping. The copy part varies by up
  to 18.33 % between runs ("Spread and limits"), and this ratio carries that spread.
- `direct-heapsrc` needs the overlay in heap memory already. The cost of getting it there is not in the line.

## Spread and limits

- Run-to-run spread of the medians, (max-min)/median, of the lines behind the tables above: at most 3.85 % except for
  the lines below. The cause is not measured. (observed; spreads inferred)
  - `direct-heapsrc`: 13.52 % at 1920x120 (0.332-0.378 ms) and 27.94 % at 1920x1080 (3.261-4.180 ms).
  - The `copy` parts of the one-frame paths (opaque), in the table below. Where they exceed 7.5 %, so can the ratios
    built on them: the `direct : copy` and `direct-heapsrc : copy` columns. `blend+copy` contains them too.

| size | `shadow-frame-copy` spread % | `shadow-frame-heapsrc-copy` spread % |
| --- | --- | --- |
| 64x64 | 3.23 | 12.20 |
| 256x256 | 10.66 | 8.49 |
| 1920x120 | 8.14 | 8.50 |
| 960x540 | 14.17 | 18.33 |
| 1920x1080 | 1.70 | 12.43 |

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
