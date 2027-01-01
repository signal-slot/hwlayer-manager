# precompose-bench on the STM32MP257F-DK Cortex-A35: one-frame, map and direct paths, observed 2026-12-31

`drm-harness precompose-bench --soc st,stm32mp257f-dk` on the STM32MP257F-DK (2x Cortex-A35, LTDC), core 0: the opt-in
paths that [`precompose-bench-stm32mp257f-dk-2026-12-27.md`](precompose-bench-stm32mp257f-dk-2026-12-27.md) did not
measure (that page has the default six paths). Set `g0`: 5 back-to-back runs of the one-frame, shadow-source, refresh,
`map` and `direct` paths. Set `g16667`: 5 runs of the three one-frame paths with a 16667 us sleep before each iteration.
One reference run of `blend+sync` and `heap`. Stock Weston kept running. Plan #505, item `bench-stm32`. No code change.

Tags: **observed 2026-12-31** (seen in this session), **inferred** (ratios, differences, sums, fits and explanations),
**read from source**, **not measured**. **The board clock is not synchronised.** The task machine's `date -u` gives
2026-12-31; the board's log headers, meta files and snapshots say 2026-12-30, about 1 day 4 h 36 min behind (one paired
reading, inferred). The script outputs quoted below copy the board's dates. Board identifiers are not written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** This is a timing on dumb buffers and
heap memory. Nothing was committed or shown.

## Summary

Frame period: 16.667 ms (1920x1080 at 60 Hz, inferred). Medians over 5 runs of the per-run medians (observed
2026-12-31); ratios inferred.

- **No one-frame path fits a 960x540 or 1920x1080 overlay.** By median 64x64 and 256x256 fit in every kind and source.
  The one larger case that fits is 1920x120 `premul25` with a heap source (12.4 ms back to back).
- **Full screen, mapped source:** 443 ms (`opaque`), 463 ms (`premul100`), 385 ms (`premul25`) per frame.
- **Heap source** (the overlay already in cacheable memory, its copy not timed): 171, 177 and 114 ms, 0.30 to 0.39 of
  the mapped total.
- **Overlay copied to heap inside the frame** (`copysrc`): 244, 250 and 187 ms, 0.49 to 0.55 of the mapped total.
- **Refresh and source copy cost the same, about 73 ms at full screen each:** both read the whole rectangle from a mapped
  dumb buffer (read from source; equal cost observed).
- **`direct`** (opaque, full screen): 40.7 ms from the mapped overlay, 4.71 ms from heap. **`map`** (map, touch, unmap):
  3.7 to 3.9 ms at full screen, of which the map and unmap calls are 0.36 ms.
- **Paced (gap_us=16667) against back to back:** one-frame total medians are 0.994 to 1.032 times the back-to-back ones;
  from 1920x120 up 0.994 to 1.007. No fit by median changes.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `470bec6f` (`main` as cloned for this item; no fetch was made, so a newer tip is not ruled out) | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (rustc 1.100.1), static aarch64-musl, 2615088 bytes. sha256 of the binary and the three scripts equal on host and board ([`raw/binaries.sha256`](precompose-bench-stm32mp257f-dk-2026-12-31/raw/binaries.sha256)) | observed 2026-12-31 |
| Transfer | `scp` into one `mktemp -d` directory under `/tmp`, removed at the end | observed 2026-12-31 |
| Board / kernel | STM32MP257F-DK, ST OpenSTLinux image, kernel `6.6.129`, 2 CPUs in one cpufreq policy. Up 35 min when first reached; not rebooted by this session | observed 2026-12-31 |
| Common arguments | `--device /dev/dri/card0 --soc st,stm32mp257f-dk --sizes 64x64,256x256,1920x120,960x540,1920x1080 --iterations 30`, all three kinds. Log header `output=1920x1080 format=XR24` | observed 2026-12-31 |
| `g0` | `--paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc,map,direct,direct-heapsrc`, 5 runs, 355 lines each, 225 s each | observed 2026-12-31 |
| `g16667` | `--paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc --gap-us 16667`, 5 runs, 195 lines each, 161 s each | observed 2026-12-31 |
| `ref` | `--paths blend+sync,heap`, 1 run, 87 s | observed 2026-12-31 |
| Iterations | 30 in every set (the item's minimum), from a 2-iteration timing run of the `g0` paths (67 s). The 2026-12-27 runs used 100 | observed 2026-12-31 |
| Runner | `precompose-bench-board-run.sh --cpu 0 --pin-governor`, sampling every 1 s; the three sets one after another from one detached driver ([`raw/drive.sh.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/raw/drive.sh.txt)). Set `g0` was not interleaved with `g16667` | observed 2026-12-31 |
| Results | `status=ok` for all three sets (`g0` `runs_ok=5`, `g16667` `runs_ok=5`, `ref` `runs_ok=1`), every `.err` empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-31 |
| Logins during runs | Two: one right after the start (the driver was launched and its output read about 1 s later) and one about 1 min into `g16667` run 1. Their effect was not measured | observed 2026-12-31 |

## Governor, clock and temperature

| Item | Value | Tag |
| --- | --- | --- |
| Governor | `schedutil` as found. Each set: `PIN performance`, then `RESTORE schedutil ok` (`raw/*-pin.txt`, `raw/*-restore.txt`). Read back `schedutil` after the directory was removed | observed 2026-12-31 |
| Clock | All samples during the runs read 1500000 kHz, the policy's maximum: 1114 of 1114 (`g0`), 797 of 797 (`g16667`), 87 of 87 (`ref`). A 1 s sample can miss short changes; the clock inside a timed iteration was not measured | observed 2026-12-31 |
| Temperature | Samples over the three sets: soc-thermal temperature 47.0 to 49.5 °C, cpu-thermal 47.2 to 50.0 °C. Before `g0`: 46.7 and 47.2 °C. After `ref`: 48.2 and 49.0 °C | observed 2026-12-31 |
| Mapping attribute | mapping attribute: not measured (see the 2026-12-26 page: no interface of this kernel showed it) | not measured |
| Paced clock | The governor was pinned to `performance` in `g16667` too, so these paced figures say nothing about `schedutil` lowering the clock in the sleeps. That the core went idle was not measured | inferred |

## One-frame paths: parts and totals

Each iteration refreshes the shadow from the mapped base (`refresh`), for `copysrc` copies the overlay to heap
(`source`), blends into the shadow (`blend`) and copies the rectangle back (`copy`) (read from source). The parts are
medians of their own and need not add up to the total. The `separate sum` column compares with the separate
`shadow-refresh`, `shadow-blend` and `shadow-copy` paths of the same runs.

Table 1: blend, one-frame paths back to back, observed 2026-12-31 (board dates below), frame-fit output: `precompose-frame-fit.py --refresh-hz 60` over the 5 runs of `g0` ([`g0-frame-fit.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/g0-frame-fit.txt)), quoted whole.

> precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-30T11:08:31Z to 2026-12-30T11:23:31Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.141 | n/a | 0.720 | 0.006 | 0.867 | 0.61 | 1.004 | 16.667 | yes | yes | 0.864 | +0.32 |
| 64x64 | 64x64 | opaque | heap | 0.142 | n/a | 0.180 | 0.006 | 0.328 | 0.37 | 0.508 | 16.667 | yes | yes | 0.327 | +0.36 |
| 64x64 | 64x64 | opaque | copysrc | 0.141 | 0.145 | 0.181 | 0.007 | 0.474 | 0.46 | 0.720 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.141 | n/a | 0.765 | 0.006 | 0.914 | 0.76 | 1.198 | 16.667 | yes | yes | 0.910 | +0.49 |
| 64x64 | 64x64 | premul100 | heap | 0.141 | n/a | 0.191 | 0.006 | 0.339 | 0.31 | 0.589 | 16.667 | yes | yes | 0.337 | +0.72 |
| 64x64 | 64x64 | premul100 | copysrc | 0.141 | 0.145 | 0.191 | 0.007 | 0.484 | 0.41 | 0.660 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.140 | n/a | 0.608 | 0.006 | 0.755 | 0.29 | 0.923 | 16.667 | yes | yes | 0.757 | -0.29 |
| 64x64 | 64x64 | premul25 | heap | 0.140 | n/a | 0.070 | 0.006 | 0.216 | 0.79 | 0.383 | 16.667 | yes | yes | 0.216 | -0.07 |
| 64x64 | 64x64 | premul25 | copysrc | 0.142 | 0.145 | 0.070 | 0.006 | 0.364 | 0.58 | 0.632 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 2.209 | n/a | 11.411 | 0.136 | 13.767 | 1.11 | 18.831 | 16.667 | yes | no | 13.790 | -0.17 |
| 256x256 | 256x256 | opaque | heap | 2.238 | n/a | 2.932 | 0.125 | 5.295 | 11.97 | 7.244 | 16.667 | yes | yes | 5.259 | +0.68 |
| 256x256 | 256x256 | opaque | copysrc | 2.249 | 2.305 | 2.979 | 0.215 | 7.787 | 1.40 | 8.393 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 2.228 | n/a | 12.167 | 0.170 | 14.581 | 2.29 | 15.989 | 16.667 | yes | yes | 14.463 | +0.82 |
| 256x256 | 256x256 | premul100 | heap | 2.232 | n/a | 3.123 | 0.160 | 5.506 | 3.21 | 10.020 | 16.667 | yes | yes | 5.559 | -0.96 |
| 256x256 | 256x256 | premul100 | copysrc | 2.257 | 2.267 | 3.152 | 0.231 | 7.936 | 0.49 | 8.442 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 2.213 | n/a | 9.654 | 0.148 | 12.018 | 1.17 | 17.014 | 16.667 | yes | no | 12.035 | -0.14 |
| 256x256 | 256x256 | premul25 | heap | 2.234 | n/a | 1.116 | 0.166 | 3.525 | 3.14 | 3.984 | 16.667 | yes | yes | 3.467 | +1.68 |
| 256x256 | 256x256 | premul25 | copysrc | 2.263 | 2.293 | 1.111 | 0.226 | 5.921 | 1.70 | 7.380 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 7.833 | n/a | 40.471 | 0.663 | 49.097 | 0.39 | 53.001 | 16.667 | no | no | 49.066 | +0.06 |
| 1920x120 | 1920x120 | opaque | heap | 7.841 | n/a | 10.287 | 0.592 | 18.752 | 0.78 | 21.513 | 16.667 | no | no | 19.018 | -1.40 |
| 1920x120 | 1920x120 | opaque | copysrc | 7.861 | 8.139 | 10.270 | 0.610 | 27.045 | 1.28 | 36.573 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 7.824 | n/a | 42.653 | 0.672 | 51.207 | 0.97 | 53.317 | 16.667 | no | no | 51.379 | -0.33 |
| 1920x120 | 1920x120 | premul100 | heap | 7.844 | n/a | 11.087 | 0.588 | 19.533 | 0.67 | 21.147 | 16.667 | no | no | 19.617 | -0.43 |
| 1920x120 | 1920x120 | premul100 | copysrc | 7.839 | 8.167 | 11.037 | 0.601 | 27.669 | 2.17 | 29.676 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 7.868 | n/a | 33.970 | 0.517 | 42.408 | 0.84 | 44.566 | 16.667 | no | no | 42.492 | -0.20 |
| 1920x120 | 1920x120 | premul25 | heap | 7.868 | n/a | 4.046 | 0.479 | 12.409 | 0.83 | 12.947 | 16.667 | yes | yes | 12.482 | -0.58 |
| 1920x120 | 1920x120 | premul25 | copysrc | 7.870 | 8.160 | 4.017 | 0.514 | 20.557 | 3.42 | 24.720 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 18.052 | n/a | 91.175 | 1.606 | 110.895 | 0.94 | 124.800 | 16.667 | no | no | 110.925 | -0.03 |
| 960x540 | 960x540 | opaque | heap | 18.035 | n/a | 23.451 | 1.546 | 43.148 | 1.71 | 47.933 | 16.667 | no | no | 43.369 | -0.51 |
| 960x540 | 960x540 | opaque | copysrc | 18.121 | 18.323 | 23.541 | 1.504 | 61.795 | 1.01 | 68.608 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 18.094 | n/a | 96.375 | 1.601 | 115.948 | 0.55 | 126.333 | 16.667 | no | no | 116.008 | -0.05 |
| 960x540 | 960x540 | premul100 | heap | 18.006 | n/a | 25.111 | 1.543 | 44.729 | 0.59 | 49.698 | 16.667 | no | no | 44.714 | +0.04 |
| 960x540 | 960x540 | premul100 | copysrc | 18.114 | 18.339 | 25.130 | 1.571 | 63.275 | 0.34 | 67.990 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 18.045 | n/a | 76.579 | 1.527 | 96.308 | 0.59 | 117.634 | 16.667 | no | no | 96.319 | -0.01 |
| 960x540 | 960x540 | premul25 | heap | 18.075 | n/a | 9.180 | 1.498 | 28.846 | 1.60 | 30.426 | 16.667 | no | no | 28.794 | +0.18 |
| 960x540 | 960x540 | premul25 | copysrc | 18.037 | 18.350 | 9.149 | 1.506 | 47.152 | 1.15 | 49.238 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 73.351 | n/a | 364.376 | 5.205 | 443.362 | 0.64 | 476.612 | 16.667 | no | no | 441.812 | +0.35 |
| 1920x1080 | 1920x1080 | opaque | heap | 73.365 | n/a | 92.766 | 4.845 | 170.969 | 0.75 | 181.549 | 16.667 | no | no | 170.499 | +0.28 |
| 1920x1080 | 1920x1080 | opaque | copysrc | 73.316 | 73.425 | 92.669 | 4.853 | 244.451 | 0.71 | 256.456 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 73.417 | n/a | 384.510 | 4.990 | 463.338 | 0.37 | 492.096 | 16.667 | no | no | 462.005 | +0.29 |
| 1920x1080 | 1920x1080 | premul100 | heap | 73.340 | n/a | 98.165 | 5.114 | 176.706 | 0.58 | 201.450 | 16.667 | no | no | 176.062 | +0.37 |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 73.236 | 73.273 | 98.112 | 4.992 | 249.717 | 0.58 | 255.583 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 73.222 | n/a | 306.250 | 4.962 | 384.671 | 0.41 | 411.923 | 16.667 | no | no | 384.084 | +0.15 |
| 1920x1080 | 1920x1080 | premul25 | heap | 73.220 | n/a | 35.634 | 5.015 | 114.122 | 1.53 | 122.024 | 16.667 | no | no | 113.745 | +0.33 |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 73.115 | 73.067 | 35.591 | 4.949 | 187.020 | 0.93 | 195.665 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120; premul25 copysrc: 64x64, 256x256.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Table 2: blend, one-frame paths with gap_us=16667, observed 2026-12-31 (board dates below), frame-fit output: `precompose-frame-fit.py --refresh-hz 60` over the 5 runs of `g16667` ([`g16667-frame-fit.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/g16667-frame-fit.txt)), quoted whole.

> precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-30T11:27:17Z to 2026-12-30T11:38:01Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.142 | n/a | 0.721 | 0.007 | 0.874 | 1.48 | 1.070 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.142 | n/a | 0.182 | 0.008 | 0.333 | 1.51 | 0.603 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.143 | 0.146 | 0.182 | 0.007 | 0.479 | 1.53 | 0.601 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.143 | n/a | 0.768 | 0.007 | 0.923 | 0.72 | 1.150 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.143 | n/a | 0.193 | 0.007 | 0.342 | 4.03 | 0.500 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.142 | 0.145 | 0.193 | 0.007 | 0.490 | 3.01 | 0.716 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.143 | n/a | 0.610 | 0.007 | 0.760 | 0.64 | 0.891 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.142 | n/a | 0.072 | 0.007 | 0.222 | 4.13 | 0.356 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.143 | 0.146 | 0.071 | 0.007 | 0.367 | 1.20 | 0.477 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 2.245 | n/a | 11.489 | 0.178 | 13.949 | 0.65 | 14.950 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 2.243 | n/a | 3.027 | 0.162 | 5.446 | 0.78 | 6.025 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 2.256 | 2.291 | 3.014 | 0.220 | 7.790 | 1.49 | 9.040 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 2.239 | n/a | 12.141 | 0.193 | 14.595 | 1.44 | 19.862 | 16.667 | yes | no | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 2.248 | n/a | 3.213 | 0.213 | 5.682 | 1.68 | 6.702 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 2.272 | 2.292 | 3.144 | 0.260 | 7.982 | 1.13 | 11.167 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 2.235 | n/a | 9.667 | 0.182 | 12.108 | 0.69 | 14.822 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 2.234 | n/a | 1.124 | 0.196 | 3.567 | 1.54 | 3.919 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 2.262 | 2.293 | 1.120 | 0.246 | 5.927 | 0.65 | 6.468 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 7.919 | n/a | 40.429 | 0.695 | 49.109 | 0.23 | 55.482 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 7.936 | n/a | 10.277 | 0.624 | 18.852 | 1.29 | 20.620 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 7.943 | 8.127 | 10.271 | 0.633 | 26.994 | 0.60 | 31.878 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 7.943 | n/a | 42.737 | 0.694 | 51.331 | 0.19 | 66.979 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 7.934 | n/a | 11.081 | 0.629 | 19.650 | 0.65 | 20.399 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 7.951 | 8.132 | 11.029 | 0.636 | 27.796 | 1.17 | 32.359 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 7.965 | n/a | 34.025 | 0.554 | 42.588 | 0.47 | 47.694 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 7.921 | n/a | 4.050 | 0.481 | 12.478 | 1.45 | 17.131 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 7.939 | 8.117 | 4.019 | 0.541 | 20.698 | 0.88 | 22.779 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 18.050 | n/a | 91.144 | 1.634 | 111.130 | 0.54 | 130.722 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 18.127 | n/a | 23.522 | 1.577 | 43.388 | 0.92 | 44.669 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 18.076 | 18.312 | 23.538 | 1.519 | 61.566 | 0.77 | 67.068 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 18.213 | n/a | 96.279 | 1.615 | 116.244 | 0.38 | 127.808 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 18.142 | n/a | 25.056 | 1.531 | 44.943 | 0.83 | 49.310 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 18.155 | 18.350 | 25.134 | 1.542 | 63.351 | 0.75 | 69.010 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 18.117 | n/a | 76.578 | 1.608 | 96.452 | 0.30 | 121.100 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 18.097 | n/a | 9.129 | 1.494 | 28.742 | 1.75 | 32.968 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 18.096 | 18.308 | 9.133 | 1.513 | 47.149 | 0.99 | 51.980 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 73.825 | n/a | 364.274 | 5.263 | 443.988 | 0.73 | 473.499 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 72.987 | n/a | 92.746 | 5.140 | 170.947 | 0.30 | 193.154 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 73.792 | 73.930 | 92.734 | 4.929 | 244.764 | 1.18 | 264.474 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 73.811 | n/a | 384.782 | 5.013 | 463.748 | 0.69 | 475.755 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 72.664 | n/a | 98.090 | 4.886 | 175.679 | 0.29 | 181.219 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 73.777 | 73.854 | 98.037 | 5.030 | 250.392 | 0.94 | 258.167 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 73.658 | n/a | 306.024 | 5.062 | 385.045 | 0.51 | 404.021 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 72.876 | n/a | 35.575 | 5.154 | 113.612 | 0.23 | 121.759 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 73.753 | 74.013 | 35.551 | 4.895 | 187.779 | 1.56 | 192.917 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120; premul25 copysrc: 64x64, 256x256.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

### Which overlay sizes fit

By median, the sizes that fit the 16.667 ms frame period are the ones in the `Sizes whose median total fits` lines above,
the same in both sets (inferred). By the largest single iteration (`total ns_max`, one of 150) these cases, which fit by
median, do not fit (inferred):

- back to back: 256x256 `opaque` mapped (18.8 ms) and 256x256 `premul25` mapped (17.0 ms);
- gap_us=16667: 256x256 `premul100` mapped (19.9 ms) and 1920x120 `premul25` heap (17.1 ms).

The margin of 256x256 with a mapped source is small: medians 12.0 to 14.6 ms.

## Paced against back to back

Table 3: one-frame blend totals, median (min-max of the 5 per-run medians) in ms, back to back and gap_us=16667, observed 2026-12-31; the ratio (paced over back to back) and "beyond spread" (the two ranges do not overlap) are inferred.

| size | kind | source | back to back ms | gap_us=16667 ms | ratio | beyond spread |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | mapped | 0.867 (0.865-0.870) | 0.874 (0.870-0.883) | 1.008 | no |
| 64x64 | opaque | heap | 0.328 (0.327-0.328) | 0.333 (0.331-0.336) | 1.015 | yes |
| 64x64 | opaque | copysrc | 0.474 (0.472-0.474) | 0.479 (0.476-0.484) | 1.010 | yes |
| 64x64 | premul100 | mapped | 0.914 (0.911-0.918) | 0.923 (0.917-0.924) | 1.009 | no |
| 64x64 | premul100 | heap | 0.339 (0.338-0.339) | 0.342 (0.340-0.354) | 1.007 | yes |
| 64x64 | premul100 | copysrc | 0.484 (0.483-0.485) | 0.490 (0.488-0.502) | 1.013 | yes |
| 64x64 | premul25 | mapped | 0.755 (0.754-0.756) | 0.760 (0.759-0.764) | 1.007 | yes |
| 64x64 | premul25 | heap | 0.216 (0.216-0.217) | 0.222 (0.220-0.229) | 1.028 | yes |
| 64x64 | premul25 | copysrc | 0.364 (0.362-0.365) | 0.367 (0.366-0.370) | 1.008 | yes |
| 256x256 | opaque | mapped | 13.767 (13.727-13.879) | 13.949 (13.874-13.965) | 1.013 | no |
| 256x256 | opaque | heap | 5.295 (5.228-5.861) | 5.446 (5.415-5.458) | 1.029 | no |
| 256x256 | opaque | copysrc | 7.787 (7.709-7.819) | 7.790 (7.759-7.875) | 1.000 | no |
| 256x256 | premul100 | mapped | 14.581 (14.435-14.769) | 14.595 (14.495-14.706) | 1.001 | no |
| 256x256 | premul100 | heap | 5.506 (5.489-5.665) | 5.682 (5.653-5.748) | 1.032 | no |
| 256x256 | premul100 | copysrc | 7.936 (7.921-7.960) | 7.982 (7.942-8.032) | 1.006 | no |
| 256x256 | premul25 | mapped | 12.018 (11.997-12.138) | 12.108 (12.061-12.144) | 1.007 | no |
| 256x256 | premul25 | heap | 3.525 (3.518-3.629) | 3.567 (3.546-3.601) | 1.012 | no |
| 256x256 | premul25 | copysrc | 5.921 (5.878-5.979) | 5.927 (5.918-5.956) | 1.001 | no |
| 1920x120 | opaque | mapped | 49.097 (48.937-49.130) | 49.109 (49.016-49.127) | 1.000 | no |
| 1920x120 | opaque | heap | 18.752 (18.691-18.837) | 18.852 (18.721-18.964) | 1.005 | no |
| 1920x120 | opaque | copysrc | 27.045 (26.836-27.182) | 26.994 (26.902-27.064) | 0.998 | no |
| 1920x120 | premul100 | mapped | 51.207 (51.120-51.614) | 51.331 (51.296-51.394) | 1.002 | no |
| 1920x120 | premul100 | heap | 19.533 (19.494-19.625) | 19.650 (19.612-19.739) | 1.006 | no |
| 1920x120 | premul100 | copysrc | 27.669 (27.585-28.185) | 27.796 (27.615-27.941) | 1.005 | no |
| 1920x120 | premul25 | mapped | 42.408 (42.332-42.686) | 42.588 (42.449-42.650) | 1.004 | no |
| 1920x120 | premul25 | heap | 12.409 (12.374-12.476) | 12.478 (12.379-12.560) | 1.005 | no |
| 1920x120 | premul25 | copysrc | 20.557 (20.506-21.209) | 20.698 (20.532-20.714) | 1.007 | no |
| 960x540 | opaque | mapped | 110.895 (110.790-111.832) | 111.130 (110.837-111.441) | 1.002 | no |
| 960x540 | opaque | heap | 43.148 (43.028-43.765) | 43.388 (43.146-43.546) | 1.006 | no |
| 960x540 | opaque | copysrc | 61.795 (61.481-62.104) | 61.566 (61.469-61.946) | 0.996 | no |
| 960x540 | premul100 | mapped | 115.948 (115.908-116.550) | 116.244 (115.929-116.373) | 1.003 | no |
| 960x540 | premul100 | heap | 44.729 (44.651-44.915) | 44.943 (44.695-45.068) | 1.005 | no |
| 960x540 | premul100 | copysrc | 63.275 (63.249-63.467) | 63.351 (63.130-63.603) | 1.001 | no |
| 960x540 | premul25 | mapped | 96.308 (96.128-96.696) | 96.452 (96.341-96.631) | 1.001 | no |
| 960x540 | premul25 | heap | 28.846 (28.645-29.107) | 28.742 (28.669-29.172) | 0.996 | no |
| 960x540 | premul25 | copysrc | 47.152 (47.077-47.619) | 47.149 (46.979-47.445) | 1.000 | no |
| 1920x1080 | opaque | mapped | 443.362 (441.134-443.979) | 443.988 (441.386-444.607) | 1.001 | no |
| 1920x1080 | opaque | heap | 170.969 (170.120-171.408) | 170.947 (170.566-171.076) | 1.000 | no |
| 1920x1080 | opaque | copysrc | 244.451 (243.004-244.751) | 244.764 (243.297-246.186) | 1.001 | no |
| 1920x1080 | premul100 | mapped | 463.338 (461.692-463.415) | 463.748 (461.088-464.279) | 1.001 | no |
| 1920x1080 | premul100 | heap | 176.706 (176.104-177.121) | 175.679 (175.658-176.164) | 0.994 | no |
| 1920x1080 | premul100 | copysrc | 249.717 (248.584-250.044) | 250.392 (249.592-251.952) | 1.003 | no |
| 1920x1080 | premul25 | mapped | 384.671 (383.632-385.211) | 385.045 (383.547-385.515) | 1.001 | no |
| 1920x1080 | premul25 | heap | 114.122 (113.279-115.022) | 113.612 (113.528-113.794) | 0.996 | no |
| 1920x1080 | premul25 | copysrc | 187.020 (186.330-188.063) | 187.779 (186.064-188.989) | 1.004 | no |

The ratios are furthest from 1 at 64x64 and 256x256, where the totals differ by at most 0.18 ms. Over all sizes the
blend parts are 0.994 to 1.033 times the back-to-back ones, refresh 0.991 to 1.017 and source 0.994 to 1.013. The copy part is 0.955 to
1.334; the large ratios are at 64x64 and 256x256, where the copy is under 0.3 ms (inferred from the two `-runs.txt`).

## Separate source, refresh, map and direct paths

Table 4: blend and related paths of set `g0`, median of 5 per-run medians in ms, observed 2026-12-31. `shadow` is shadow blend plus copy with a mapped source, `shadow-heapsrc` the same from heap; `map` is `map-unmap` plus `map-touch` timed as one; `direct` exists for `opaque` only and reads no destination.

| overlay | kind | shadow | shadow-heapsrc | shadow-refresh | map-unmap | map-touch | map | direct | direct-heapsrc |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.725 | 0.187 | 0.140 | 0.202 | 0.102 | 0.304 | 0.075 | 0.007 |
| 64x64 | premul100 | 0.770 | 0.197 | 0.140 | 0.202 | 0.101 | 0.304 | - | - |
| 64x64 | premul25 | 0.617 | 0.076 | 0.140 | 0.202 | 0.101 | 0.303 | - | - |
| 256x256 | opaque | 11.578 | 3.049 | 2.205 | 0.209 | 0.509 | 0.718 | 1.173 | 0.087 |
| 256x256 | premul100 | 12.237 | 3.348 | 2.222 | 0.208 | 0.509 | 0.719 | - | - |
| 256x256 | premul25 | 9.837 | 1.257 | 2.211 | 0.208 | 0.508 | 0.717 | - | - |
| 1920x120 | opaque | 40.988 | 10.911 | 8.108 | 0.229 | 0.388 | 0.616 | 4.033 | 0.474 |
| 1920x120 | premul100 | 43.262 | 11.507 | 8.123 | 0.230 | 0.388 | 0.617 | - | - |
| 1920x120 | premul25 | 34.504 | 4.425 | 8.059 | 0.230 | 0.388 | 0.618 | - | - |
| 960x540 | opaque | 92.786 | 25.261 | 18.272 | 0.257 | 1.670 | 1.932 | 9.231 | 1.191 |
| 960x540 | premul100 | 97.780 | 26.486 | 18.219 | 0.258 | 1.669 | 1.933 | - | - |
| 960x540 | premul25 | 78.062 | 10.516 | 18.337 | 0.256 | 1.663 | 1.924 | - | - |
| 1920x1080 | opaque | 369.422 | 97.799 | 72.756 | 0.363 | 3.540 | 3.901 | 40.706 | 4.709 |
| 1920x1080 | premul100 | 389.102 | 103.060 | 72.941 | 0.362 | 3.379 | 3.746 | - | - |
| 1920x1080 | premul25 | 311.010 | 40.560 | 73.180 | 0.362 | 3.378 | 3.748 | - | - |

`-`: the path does not exist for that kind (read from source).

- `direct` at full screen is 0.11 of `shadow` (40.7 against 369.4 ms) and `direct-heapsrc` 0.013 (4.71 ms); against the
  reference `blend+sync` (744.5 ms) they are 0.055 and 0.0063 (inferred, across different sets).
- `map` does not depend on the kind much. `map-touch` grows with the rectangle, `map-unmap` from 0.20 to 0.36 ms. Its
  1920x1080 `opaque` value (3.90 ms) is 0.15 ms above the other two kinds (inferred); cause not measured.

## Run-to-run spread

The largest spread, (max - min) / median of the per-run medians, of a one-frame total is 12.0 % (`g0`, 256x256 `opaque`
heap) and 4.1 % in `g16667`. Single short parts have more: up to 177 % (`g0`, a 256x256 heap-source copy of under 1 ms)
and 31 % (`g16667`, a 64x64 copy). Full tables: [`g0-runs.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/g0-runs.txt)
and [`g16667-runs.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/g16667-runs.txt) (observed 2026-12-31).

## Reference run against 2026-12-27

Table 5: blend+sync and heap, this session's one reference run (30 iterations) against the 2026-12-27 medians over 5 runs (100 iterations), ms, observed 2026-12-31 and observed 2026-12-27; differences inferred.

| overlay | kind | blend+sync | 2026-12-27 | difference % | heap | 2026-12-27 | difference % |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 1.317 | 1.317 | +0.01 | 0.181 | 0.181 | +0.00 |
| 64x64 | premul100 | 1.376 | 1.362 | +1.04 | 0.191 | 0.191 | +0.14 |
| 64x64 | premul25 | 0.762 | 0.763 | -0.14 | 0.069 | 0.069 | -0.07 |
| 256x256 | opaque | 21.085 | 20.921 | +0.79 | 2.926 | 2.942 | -0.57 |
| 256x256 | premul100 | 21.531 | 21.580 | -0.22 | 3.114 | 3.093 | +0.68 |
| 256x256 | premul25 | 11.989 | 12.017 | -0.23 | 1.103 | 1.083 | +1.87 |
| 1920x120 | opaque | 72.337 | 72.529 | -0.27 | 10.255 | 10.275 | -0.19 |
| 1920x120 | premul100 | 74.590 | 74.757 | -0.22 | 10.941 | 10.959 | -0.16 |
| 1920x120 | premul25 | 41.872 | 41.996 | -0.30 | 3.886 | 3.890 | -0.12 |
| 960x540 | opaque | 165.374 | not measured | - | 23.593 | not measured | - |
| 960x540 | premul100 | 170.373 | not measured | - | 25.119 | not measured | - |
| 960x540 | premul25 | 95.127 | not measured | - | 9.014 | not measured | - |
| 1920x1080 | opaque | 744.486 | 745.784 | -0.17 | 92.699 | 92.823 | -0.13 |
| 1920x1080 | premul100 | 764.828 | 765.911 | -0.14 | 97.963 | 98.056 | -0.09 |
| 1920x1080 | premul25 | 401.501 | 401.927 | -0.11 | 35.399 | 35.482 | -0.23 |

For the 12 cases both sessions have, `blend+sync` differs by -0.30 to +1.04 % and `heap` by -0.57 to +1.87 %; the
`shadow` medians of `g0` differ by -0.89 to +0.32 % (inferred). So the two sessions agree within about 2 %.
960x540 was not in the 2026-12-27 size list. This run's 960x540 `opaque` `blend+sync` is 165.4 ms; the bench runs of
[`presented-compose-stm32mp257f-dk-2026-12-31.md`](presented-compose-stm32mp257f-dk-2026-12-31.md) give 161.2 to
161.4 ms (observed), 2.4 to 2.5 % less (inferred). The cause is not measured.

## Script verdicts

- `scripts/precompose-bench-runs.py`, `g0`: `Verdict: OK, 5 runs, 355 cases`; `g16667`: `Verdict: OK, 5 runs, 195 cases`.
- `scripts/precompose-bench-summary.py`, each log
  ([`summary-verdicts.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/summary-verdicts.txt)), exit 0 for all 11:
  `g0` `Verdict: OK, 355 cases parsed from a well-formed v1 log`, `g16667` `... 195 cases ...`, `ref` `... 30 cases ...`.

## Left as found

| Item | State | Tag |
| --- | --- | --- |
| Governor | `schedutil`, read back | observed 2026-12-31 |
| Weston and seatd units | `weston-units-snapshot.sh compare` before against after the three sets: `SAME` ([`raw/units-compare.txt`](precompose-bench-stm32mp257f-dk-2026-12-31/raw/units-compare.txt)); both active again after the removal. Nothing was stopped or started | observed 2026-12-31 |
| Temporary directory | removed; no `drm-harness` or runner process left | observed 2026-12-31 |
| Other | nothing installed, no module loaded, no reboot or reset, no boot, DRM or udev setting changed | observed 2026-12-31 |

## Not measured

`schedutil` or a 1200 MHz clock; gaps other than 0 and 16667 us; a display-locked schedule; core 1; the board without
Weston, and Weston's CPU load in this session; a presented frame through a shadow buffer; the mapping attribute; other
sizes.

## Files

[`precompose-bench-stm32mp257f-dk-2026-12-31/`](precompose-bench-stm32mp257f-dk-2026-12-31/): `g0-run1.log` to
`g0-run5.log`, `g16667-run1.log` to `g16667-run5.log`, `ref-run1.log`, `g0`/`g16667` `-runs.txt` and `-frame-fit.txt`,
`summary-verdicts.txt`, and `raw/`: per set the meta, pin, state, restore, snapshot, sample and `.DONE` files and empty
stderr files, the Weston unit snapshots and compare, the driver script and its `progress.txt`, and the sha256 list.
