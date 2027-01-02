# Does the presented blend time depend on the destination buffer or on the frame's position in the run?

An analysis of the committed logs of the `presented-compose-*` and `presented-extra-*` raw directories in
[`observed/`](observed/). No board was run. Plan #506, item `blend-variation`.

**This is CPU blend evidence. A CPU blend is not hardware composition; it never counts toward M1, M2 or M3.**

Tags: a figure copied or summarised from a log is **observed** on the date in that log's directory name (2026-12-31 or
2027-01-01). Groupings, ratios, percentages and explanations are **inferred**. A cause that the logs do not show is
**not measured**. All times are in milliseconds unless a column says otherwise.

## Result in short

- **Destination buffer: no effect that matters** (inferred). Pooled over a set's runs, `destination_buffer` explains 0 to
  5 % of the variation, except in one OK3572-C run (`extra ok3572-c still-run`, 48 %), where the buffers' medians are
  only 0.22 ms (0.16 %) apart and the total variation is very small. Buffers are allocated anew in each run, so run and
  buffer together were also tried: nothing appears beyond what the run alone explains.
- **Position in the run: no common trend** (inferred). The medians of the six sixths of a run agree within 0.2 % on
  every set but the short smoke runs and the NanoPC-T6 A76 sets. Where a level changes inside a run (reTerminal), pooling
  the positions of all runs hides it, so look at runs one by one.
- **Between runs: large on two boards** (inferred). The Raspberry Pi 4 (77 to 83 % of the variation) and the reTerminal
  CM4 (28 to 48 %) have two blend levels, and the run explains most of what the grouping can. On the other boards the run
  medians are within 0.3 % of each other, apart from the NanoPC-T6 A76 (2.8 % and 7.2 %).
- **Previous frame: only where there is a level** (inferred). The blend of the frame before predicts the blend on the
  Pi 4 (62 to 69 %) and the CM4 (21 to 58 %), which is the level shift again. Elsewhere it explains at most 19 %, apart
  from 23 % at lag 3 in the OK3572-C still run (its small buffer effect).
- **The Pi 4 step is inside one run**, `perf-run3`, at submissions 4 and 5, 0.3 s after that run's first commit and 51 s
  after the set's first composed commit, **on all three buffers**. Governor and clock did not change. `cpu-thermal` read
  68.65 °C before that run and 69.14 °C after it (observed 2027-01-01).
- **The NanoPC-T6 A76 spread is none of these** (inferred). Its frames jump between levels from one frame to the next.
  Cause: not measured.
- **For the mode sessions**: interleave the modes in rounds, warm up where a board needs it, compare within a round, and
  pool the three buffers ([details](#consequence-for-the-mode-sessions)).

## What was analysed

Every log with `compose` records in the `presented-compose-*` and `presented-extra-*` directories, 8 boards. The logs of
the mode sessions (`presented-modes-*`), warm-up tests (`blend-warmup-*`) and drift test (`rpi4-blend-drift-*`) are not
analysed. Submission 1 (the modeset) is left out everywhere. A **set** is the runs of
one page with the same core and governor; its name is `<compose or extra> <board> <log name without the run number>`.
`nanopc-t6-2` has logs but no `compose` record (its harness runs found no connected connector), so it has no result. The
uncomposed controls have no blend.

| set (board) | core | governor | 1 s sampler during runs |
| --- | --- | --- | --- |
| compose armadillo-x2 `perf` / `asfound`, `still-run` | unpinned | `performance` / `ondemand` | no |
| compose nanopc-t6 `a76` / `a55` | cpu4 / cpu0 | `performance` | yes |
| extra nanopc-t6 `a76-ondemand`, `long-run`, `still-run` | cpu4 | `ondemand` | yes for the first two; `still-run` had a KVM capture |
| compose ok3572-c `a73` / `a53` | cpu6 / cpu0 | `performance` | yes |
| extra ok3572-c `sampled`, `unpinned`, `still-run` | unpinned | `schedutil` | `sampled` only; `still-run` had a KVM capture |
| compose reterminal `asfound` | cpu2 | `ondemand` | yes |
| extra reterminal `asfound` / `performance` | cpu2 | `ondemand` / `performance` | yes |
| compose rpi4 `perf` | cpu2 | `performance` | no |
| compose rpi5 `asfound` / `perf` | cpu2 | `ondemand` / `performance` | yes |
| extra rpi5 `perf`, `card-stdout-perf` / `still-run` | cpu2 | `performance` / `ondemand` | timed runs yes |
| compose sl1680 `lease`, `master` | cpu3 | `schedutil` | yes |
| extra sl1680 `lease` / `stills-run` | cpu3 | `performance` / `schedutil` | `lease` yes |
| compose stm32mp257f-dk `perf`, `smoke` | cpu0 | `performance` | yes |
| extra stm32mp257f-dk `sched`, `smoke` / `perf` | cpu0 | `schedutil` / `performance` | yes |

The core, governor and sampler columns are from the pages beside the raw directories, not from the `compose` records.
Still runs and smoke runs were not made for timing; they are kept as extra evidence. The smoke sets have 29 frames, too few
for their percentages to mean much.

## Method

- Source records: `compose submission=… destination_buffer=… blend_us=…`, and `frame_times … commit_start_ns=…` for times.
- **Explained**, for a grouping, is given as two figures `A / B`. A is the usual share of variance, 1 − (sum of squared
  distances from the group's mean) / (the same from the overall mean). B is the same with absolute distances from
  medians, which a few very slow frames move less. 100 means the grouping accounts for all of the variation.
- **Previous frame** is the squared correlation, in %, between a frame's blend and that of the frame 1, 2 or 3
  submissions earlier in the same run. Lag 3 is the previous frame with the same destination buffer.
- Position is the sixth of the run the submission falls in.
- A percentage of a very small variation is still small: read it with the millisecond columns.

## Spread of each set

n is the number of frames; p5 to p95 are percentiles.

| set | runs | n | median | p5 | p25 | p75 | p95 | min | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| compose armadillo-x2 asfound | 5 | 1495 | 124.36 | 124.13 | 124.23 | 124.73 | 125.13 | 124.05 | 127.53 |
| compose armadillo-x2 perf | 5 | 1495 | 124.14 | 124.02 | 124.08 | 124.22 | 124.48 | 123.92 | 125.51 |
| compose armadillo-x2 still-run | 1 | 449 | 124.36 | 124.13 | 124.22 | 124.74 | 125.17 | 124.07 | 126.25 |
| compose nanopc-t6 a55 | 5 | 1495 | 112.60 | 112.29 | 112.47 | 112.74 | 112.94 | 112.10 | 122.09 |
| compose nanopc-t6 a76 | 5 | 1495 | 138.34 | 130.30 | 130.51 | 159.03 | 168.63 | 81.92 | 170.20 |
| compose ok3572-c a53 | 5 | 1495 | 147.80 | 147.44 | 147.67 | 147.96 | 148.47 | 147.22 | 151.51 |
| compose ok3572-c a73 | 5 | 1495 | 141.68 | 141.48 | 141.58 | 141.85 | 142.30 | 141.31 | 145.17 |
| compose reterminal asfound | 5 | 1495 | 115.80 | 114.06 | 115.74 | 115.88 | 116.55 | 113.96 | 133.70 |
| compose rpi4 perf | 5 | 1495 | 61.90 | 59.99 | 60.08 | 61.98 | 62.19 | 59.94 | 67.94 |
| compose rpi5 asfound | 5 | 1495 | 101.26 | 100.07 | 101.06 | 101.57 | 102.03 | 99.70 | 105.26 |
| compose rpi5 perf | 5 | 1495 | 99.75 | 99.71 | 99.73 | 99.78 | 100.21 | 99.70 | 105.09 |
| compose sl1680 lease | 5 | 1495 | 117.27 | 117.20 | 117.24 | 117.34 | 117.77 | 117.16 | 118.17 |
| compose sl1680 master | 5 | 1495 | 117.28 | 117.20 | 117.24 | 117.34 | 117.78 | 117.17 | 118.87 |
| compose stm32mp257f-dk perf | 5 | 1495 | 167.44 | 166.75 | 167.07 | 168.05 | 171.18 | 166.50 | 214.84 |
| compose stm32mp257f-dk smoke | 1 | 29 | 167.27 | 166.68 | 167.01 | 167.79 | 170.37 | 166.65 | 171.08 |
| extra nanopc-t6 a76-ondemand | 3 | 897 | 139.70 | 129.56 | 129.93 | 157.72 | 167.77 | 80.85 | 170.45 |
| extra nanopc-t6 long-run | 1 | 1199 | 137.12 | 129.55 | 130.33 | 158.79 | 168.45 | 81.60 | 168.76 |
| extra nanopc-t6 still-run | 1 | 1199 | 138.88 | 130.15 | 130.37 | 158.72 | 168.49 | 81.83 | 171.32 |
| extra ok3572-c sampled | 3 | 897 | 141.74 | 141.49 | 141.64 | 141.88 | 146.75 | 141.38 | 147.12 |
| extra ok3572-c still-run | 1 | 599 | 141.78 | 141.55 | 141.66 | 141.83 | 141.94 | 141.50 | 142.73 |
| extra ok3572-c unpinned | 3 | 897 | 141.73 | 141.61 | 141.67 | 141.80 | 141.94 | 141.53 | 146.61 |
| extra reterminal asfound | 1 | 299 | 113.22 | 113.13 | 113.17 | 113.29 | 113.96 | 113.10 | 115.12 |
| extra reterminal performance | 5 | 1495 | 114.95 | 113.22 | 114.88 | 115.02 | 115.70 | 113.11 | 118.05 |
| extra rpi5 card-stdout-perf | 2 | 598 | 99.73 | 99.70 | 99.71 | 99.75 | 100.08 | 99.69 | 100.48 |
| extra rpi5 perf | 2 | 598 | 99.73 | 99.70 | 99.71 | 99.75 | 100.10 | 99.68 | 102.41 |
| extra rpi5 still-run | 1 | 1199 | 101.27 | 100.04 | 101.01 | 101.66 | 102.06 | 99.69 | 104.46 |
| extra sl1680 lease | 5 | 1495 | 117.27 | 117.20 | 117.23 | 117.32 | 117.78 | 117.16 | 118.17 |
| extra sl1680 stills-run | 1 | 899 | 117.22 | 117.13 | 117.18 | 117.28 | 117.63 | 117.06 | 120.55 |
| extra stm32mp257f-dk perf | 2 | 598 | 167.60 | 166.84 | 167.18 | 168.48 | 170.22 | 166.55 | 204.48 |
| extra stm32mp257f-dk sched | 5 | 1495 | 167.66 | 166.89 | 167.25 | 168.49 | 170.86 | 166.56 | 243.17 |
| extra stm32mp257f-dk smoke | 1 | 29 | 167.92 | 166.89 | 167.39 | 168.52 | 170.61 | 166.79 | 172.35 |

## By destination buffer

Median (interquartile range) of `blend_us` per buffer, runs pooled.

| set | buffer 1 | buffer 2 | buffer 3 |
| --- | --- | --- | --- |
| compose armadillo-x2 asfound | 124.41 (0.55) | 124.35 (0.51) | 124.33 (0.42) |
| compose armadillo-x2 perf | 124.14 (0.15) | 124.14 (0.15) | 124.14 (0.14) |
| compose armadillo-x2 still-run | 124.33 (0.46) | 124.46 (0.53) | 124.31 (0.46) |
| compose nanopc-t6 a55 | 112.59 (0.28) | 112.56 (0.28) | 112.63 (0.27) |
| compose nanopc-t6 a76 | 138.30 (29.20) | 138.41 (27.83) | 138.59 (28.12) |
| compose ok3572-c a53 | 147.86 (0.27) | 147.70 (0.31) | 147.81 (0.21) |
| compose ok3572-c a73 | 141.65 (0.27) | 141.68 (0.29) | 141.70 (0.26) |
| compose reterminal asfound | 115.81 (0.13) | 115.80 (0.14) | 115.80 (0.15) |
| compose rpi4 perf | 61.91 (1.91) | 61.90 (1.88) | 61.89 (1.91) |
| compose rpi5 asfound | 101.30 (0.49) | 101.27 (0.51) | 101.22 (0.45) |
| compose rpi5 perf | 99.74 (0.05) | 99.75 (0.05) | 99.75 (0.05) |
| compose sl1680 lease | 117.27 (0.10) | 117.28 (0.10) | 117.28 (0.10) |
| compose sl1680 master | 117.29 (0.11) | 117.28 (0.11) | 117.27 (0.09) |
| compose stm32mp257f-dk perf | 167.40 (1.12) | 167.47 (0.94) | 167.44 (0.95) |
| compose stm32mp257f-dk smoke | 167.14 (0.35) | 167.54 (0.88) | 167.38 (0.82) |
| extra nanopc-t6 a76-ondemand | 145.23 (30.84) | 136.59 (24.67) | 139.84 (27.04) |
| extra nanopc-t6 long-run | 138.14 (28.34) | 136.22 (27.58) | 136.88 (29.86) |
| extra nanopc-t6 still-run | 142.52 (30.33) | 138.92 (29.25) | 135.18 (25.72) |
| extra ok3572-c sampled | 141.76 (0.27) | 141.75 (0.22) | 141.71 (0.26) |
| extra ok3572-c still-run | 141.61 (0.09) | 141.83 (0.07) | 141.79 (0.08) |
| extra ok3572-c unpinned | 141.71 (0.13) | 141.74 (0.12) | 141.75 (0.12) |
| extra reterminal asfound | 113.21 (0.13) | 113.23 (0.10) | 113.22 (0.11) |
| extra reterminal performance | 114.94 (0.15) | 114.94 (0.16) | 114.95 (0.13) |
| extra rpi5 card-stdout-perf | 99.73 (0.04) | 99.73 (0.04) | 99.73 (0.05) |
| extra rpi5 perf | 99.73 (0.04) | 99.73 (0.04) | 99.73 (0.04) |
| extra rpi5 still-run | 101.26 (0.70) | 101.27 (0.56) | 101.26 (0.70) |
| extra sl1680 lease | 117.27 (0.12) | 117.26 (0.09) | 117.27 (0.08) |
| extra sl1680 stills-run | 117.22 (0.11) | 117.22 (0.10) | 117.22 (0.11) |
| extra stm32mp257f-dk perf | 167.53 (1.06) | 167.63 (1.32) | 167.64 (1.34) |
| extra stm32mp257f-dk sched | 167.69 (1.11) | 167.60 (1.35) | 167.67 (1.21) |
| extra stm32mp257f-dk smoke | 167.92 (1.70) | 168.24 (1.30) | 167.50 (1.73) |

## By position in the run

Medians per sixth of the run, runs pooled.

| set | frames per run | 1st sixth | 2nd | 3rd | 4th | 5th | 6th |
| --- | --- | --- | --- | --- | --- | --- | --- |
| compose armadillo-x2 asfound | 300 | 124.36 | 124.36 | 124.36 | 124.37 | 124.38 | 124.33 |
| compose armadillo-x2 perf | 300 | 124.14 | 124.15 | 124.16 | 124.16 | 124.14 | 124.10 |
| compose armadillo-x2 still-run | 450 | 124.44 | 124.26 | 124.44 | 124.46 | 124.28 | 124.27 |
| compose nanopc-t6 a55 | 300 | 112.61 | 112.59 | 112.61 | 112.58 | 112.60 | 112.61 |
| compose nanopc-t6 a76 | 300 | 134.07 | 138.10 | 141.16 | 142.42 | 139.13 | 136.51 |
| compose ok3572-c a53 | 300 | 147.80 | 147.78 | 147.84 | 147.79 | 147.80 | 147.81 |
| compose ok3572-c a73 | 300 | 141.66 | 141.67 | 141.71 | 141.66 | 141.70 | 141.68 |
| compose reterminal asfound | 300 | 115.80 | 115.80 | 115.81 | 115.80 | 115.81 | 115.82 |
| compose rpi4 perf | 300 | 61.89 | 61.90 | 61.91 | 61.91 | 61.90 | 61.89 |
| compose rpi5 asfound | 300 | 101.31 | 101.29 | 101.26 | 101.25 | 101.25 | 101.24 |
| compose rpi5 perf | 300 | 99.75 | 99.74 | 99.75 | 99.75 | 99.75 | 99.75 |
| compose sl1680 lease | 300 | 117.27 | 117.28 | 117.29 | 117.25 | 117.28 | 117.27 |
| compose sl1680 master | 300 | 117.27 | 117.26 | 117.31 | 117.27 | 117.30 | 117.26 |
| compose stm32mp257f-dk perf | 300 | 167.47 | 167.48 | 167.51 | 167.41 | 167.40 | 167.36 |
| compose stm32mp257f-dk smoke | 30 | 167.54 | 167.24 | 167.09 | 167.14 | 167.39 | 167.79 |
| extra nanopc-t6 a76-ondemand | 300 | 139.10 | 139.56 | 140.67 | 137.81 | 143.13 | 136.46 |
| extra nanopc-t6 long-run | 1200 | 133.33 | 143.45 | 132.02 | 142.68 | 138.06 | 140.45 |
| extra nanopc-t6 still-run | 1200 | 132.40 | 139.69 | 139.91 | 136.47 | 139.64 | 144.37 |
| extra ok3572-c sampled | 300 | 141.73 | 141.74 | 141.76 | 141.73 | 141.76 | 141.73 |
| extra ok3572-c still-run | 600 | 141.75 | 141.81 | 141.79 | 141.76 | 141.78 | 141.76 |
| extra ok3572-c unpinned | 300 | 141.72 | 141.72 | 141.78 | 141.73 | 141.74 | 141.71 |
| extra reterminal asfound | 300 | 113.23 | 113.22 | 113.25 | 113.23 | 113.22 | 113.20 |
| extra reterminal performance | 300 | 114.93 | 114.96 | 114.95 | 114.92 | 114.95 | 114.96 |
| extra rpi5 card-stdout-perf | 300 | 99.73 | 99.73 | 99.73 | 99.73 | 99.73 | 99.73 |
| extra rpi5 perf | 300 | 99.73 | 99.73 | 99.73 | 99.73 | 99.73 | 99.73 |
| extra rpi5 still-run | 1200 | 101.31 | 101.29 | 101.26 | 101.30 | 101.25 | 101.21 |
| extra sl1680 lease | 300 | 117.27 | 117.27 | 117.28 | 117.24 | 117.27 | 117.27 |
| extra sl1680 stills-run | 900 | 117.16 | 117.19 | 117.21 | 117.22 | 117.26 | 117.30 |
| extra stm32mp257f-dk perf | 300 | 167.64 | 167.64 | 167.62 | 167.51 | 167.58 | 167.54 |
| extra stm32mp257f-dk sched | 300 | 167.64 | 167.65 | 167.65 | 167.68 | 167.65 | 167.65 |
| extra stm32mp257f-dk smoke | 30 | 169.38 | 168.25 | 167.48 | 168.52 | 167.39 | 167.46 |

## Between runs

| set | run medians, run 1 first | run IQRs |
| --- | --- | --- |
| compose armadillo-x2 asfound | 124.30 / 124.51 / 124.36 / 124.34 / 124.28 | 0.52 / 0.46 / 0.53 / 0.44 / 0.52 |
| compose armadillo-x2 perf | 124.10 / 124.18 / 124.13 / 124.22 / 124.11 | 0.11 / 0.20 / 0.13 / 0.26 / 0.10 |
| compose armadillo-x2 still-run | 124.36 | 0.52 |
| compose nanopc-t6 a55 | 112.48 / 112.78 / 112.52 / 112.64 / 112.59 | 0.19 / 0.24 / 0.23 / 0.22 / 0.23 |
| compose nanopc-t6 a76 | 138.45 / 138.41 / 137.29 / 137.61 / 141.21 | 28.84 / 28.13 / 29.18 / 29.46 / 28.33 |
| compose ok3572-c a53 | 147.83 / 147.79 / 147.90 / 147.61 / 147.80 | 0.21 / 0.33 / 0.25 / 0.28 / 0.22 |
| compose ok3572-c a73 | 141.71 / 141.68 / 141.56 / 141.70 / 141.70 | 0.22 / 0.25 / 0.21 / 0.29 / 0.30 |
| compose reterminal asfound | 114.16 / 115.83 / 115.81 / 115.82 / 115.84 | 1.66 / 0.15 / 0.12 / 0.12 / 0.12 |
| compose rpi4 perf | 60.06 / 60.05 / 61.94 / 61.95 / 61.98 | 0.09 / 0.09 / 0.09 / 0.09 / 0.10 |
| compose rpi5 asfound | 101.26 / 101.24 / 101.28 / 101.28 / 101.28 | 0.50 / 0.50 / 0.48 / 0.53 / 0.51 |
| compose rpi5 perf | 99.74 / 99.75 / 99.75 / 99.75 / 99.75 | 0.04 / 0.05 / 0.06 / 0.05 / 0.06 |
| compose sl1680 lease | 117.28 / 117.28 / 117.27 / 117.27 / 117.28 | 0.11 / 0.10 / 0.11 / 0.11 / 0.09 |
| compose sl1680 master | 117.28 / 117.28 / 117.28 / 117.28 / 117.28 | 0.10 / 0.10 / 0.10 / 0.12 / 0.10 |
| compose stm32mp257f-dk perf | 167.42 / 167.46 / 167.44 / 167.46 / 167.38 | 1.02 / 0.92 / 0.96 / 1.01 / 1.01 |
| compose stm32mp257f-dk smoke | 167.27 | 0.78 |
| extra nanopc-t6 a76-ondemand | 145.60 / 135.59 / 138.34 | 29.35 / 25.74 / 26.63 |
| extra nanopc-t6 long-run | 137.12 | 28.46 |
| extra nanopc-t6 still-run | 138.88 | 28.36 |
| extra ok3572-c sampled | 141.74 / 141.72 / 141.75 | 0.23 / 0.25 / 0.26 |
| extra ok3572-c still-run | 141.78 | 0.18 |
| extra ok3572-c unpinned | 141.71 / 141.76 / 141.74 | 0.12 / 0.13 / 0.13 |
| extra reterminal asfound | 113.22 | 0.12 |
| extra reterminal performance | 113.33 / 114.97 / 114.97 / 114.97 / 114.96 | 1.66 / 0.13 / 0.12 / 0.14 / 0.14 |
| extra rpi5 card-stdout-perf | 99.73 / 99.73 | 0.04 / 0.04 |
| extra rpi5 perf | 99.73 / 99.73 | 0.04 / 0.04 |
| extra rpi5 still-run | 101.27 | 0.65 |
| extra sl1680 lease | 117.26 / 117.27 / 117.27 / 117.28 / 117.26 | 0.11 / 0.08 / 0.08 / 0.09 / 0.09 |
| extra sl1680 stills-run | 117.22 | 0.10 |
| extra stm32mp257f-dk perf | 167.60 / 167.58 | 1.32 / 1.24 |
| extra stm32mp257f-dk sched | 167.63 / 167.74 / 167.68 / 167.57 / 167.67 | 1.21 / 1.26 / 1.36 / 1.30 / 1.15 |
| extra stm32mp257f-dk smoke | 167.92 | 1.13 |

Run and buffer as one group, the buffer gap inside a run, the range of run medians and the run means:

| set | run and buffer | largest gap between buffer medians within a run, ms | gap between highest and lowest run median, ms (%) | run means, ms |
| --- | --- | --- | --- | --- |
| compose armadillo-x2 asfound | 8 / 8 | 0.49 | 0.23 (0.18) | 124.45 / 124.59 / 124.51 / 124.49 / 124.45 |
| compose armadillo-x2 perf | 14 / 7 | 0.03 | 0.12 (0.10) | 124.13 / 124.24 / 124.15 / 124.27 / 124.12 |
| compose armadillo-x2 still-run | 1 / 2 | 0.15 | 0.00 (0.00) | 124.50 |
| compose nanopc-t6 a55 | 10 / 24 | 0.20 | 0.30 (0.27) | 112.49 / 112.79 / 112.54 / 112.65 / 112.61 |
| compose nanopc-t6 a76 | 1 / 1 | 10.87 | 3.92 (2.84) | 140.58 / 141.65 / 144.24 / 144.42 / 145.32 |
| compose ok3572-c a53 | 9 / 18 | 0.33 | 0.29 (0.20) | 147.98 / 147.91 / 148.03 / 147.72 / 147.91 |
| compose ok3572-c a73 | 4 / 9 | 0.16 | 0.14 (0.10) | 141.78 / 141.85 / 141.70 / 141.82 / 141.84 |
| compose reterminal asfound | 31 / 33 | 0.04 | 1.68 (1.45) | 114.70 / 116.02 / 115.91 / 115.92 / 115.94 |
| compose rpi4 perf | 78 / 83 | 0.03 | 1.93 (3.12) | 60.15 / 60.15 / 62.01 / 62.04 / 62.08 |
| compose rpi5 asfound | 2 / 1 | 0.25 | 0.04 (0.04) | 101.24 / 101.25 / 101.29 / 101.27 / 101.24 |
| compose rpi5 perf | 1 / 0 | 0.01 | 0.01 (0.01) | 99.82 / 99.87 / 99.89 / 99.87 / 99.89 |
| compose sl1680 lease | 1 / 1 | 0.04 | 0.02 (0.01) | 117.35 / 117.34 / 117.34 / 117.34 / 117.34 |
| compose sl1680 master | 1 / 1 | 0.04 | 0.01 (0.01) | 117.34 / 117.35 / 117.35 / 117.37 / 117.35 |
| compose stm32mp257f-dk perf | 1 / 0 | 0.15 | 0.08 (0.05) | 168.35 / 168.24 / 168.18 / 168.18 / 168.01 |
| compose stm32mp257f-dk smoke | 5 / 4 | 0.39 | 0.00 (0.00) | 167.59 |
| extra nanopc-t6 a76-ondemand | 3 / 2 | 11.81 | 10.01 (7.17) | 145.93 / 139.09 / 144.07 |
| extra nanopc-t6 long-run | 0 / 0 | 1.92 | 0.00 (0.00) | 142.17 |
| extra nanopc-t6 still-run | 0 / 1 | 7.34 | 0.00 (0.00) | 143.19 |
| extra ok3572-c sampled | 0 / 3 | 0.25 | 0.03 (0.02) | 142.38 / 142.37 / 142.43 |
| extra ok3572-c still-run | 48 / 42 | 0.22 | 0.00 (0.00) | 141.76 |
| extra ok3572-c unpinned | 4 / 12 | 0.11 | 0.05 (0.04) | 141.73 / 141.80 / 141.77 |
| extra reterminal asfound | 0 / 0 | 0.02 | 0.00 (0.00) | 113.31 |
| extra reterminal performance | 48 / 29 | 0.04 | 1.64 (1.43) | 113.84 / 115.03 / 115.03 / 115.06 / 115.05 |
| extra rpi5 card-stdout-perf | 0 / 0 | 0.01 | 0.00 (0.00) | 99.77 / 99.77 |
| extra rpi5 perf | 0 / 0 | 0.01 | 0.01 (0.01) | 99.78 / 99.78 |
| extra rpi5 still-run | 0 / 0 | 0.01 | 0.00 (0.00) | 101.28 |
| extra sl1680 lease | 1 / 1 | 0.02 | 0.02 (0.02) | 117.34 / 117.34 / 117.34 / 117.34 / 117.34 |
| extra sl1680 stills-run | 0 / 0 | 0.01 | 0.00 (0.00) | 117.29 |
| extra stm32mp257f-dk perf | 1 / 0 | 0.16 | 0.02 (0.01) | 168.18 / 168.16 |
| extra stm32mp257f-dk sched | 1 / 0 | 0.18 | 0.16 (0.10) | 168.43 / 168.38 / 168.26 / 168.35 / 168.32 |
| extra stm32mp257f-dk smoke | 1 / 5 | 0.75 | 0.00 (0.00) | 168.20 |

The large buffer gaps of the T6 A76 (up to 12 ms) come with groups that explain 0 to 3 % of it: they are what medians of
about 100 frames of such a scattered series give (inferred).

## Share explained by each grouping, and the previous frame

| set | buffer | position | run | run and position | previous frame, lag 1 / 2 / 3 |
| --- | --- | --- | --- | --- | --- |
| compose armadillo-x2 asfound | 0 / 1 | 0 / 0 | 2 / 3 | 7 / 6 | 3 / 4 / 1 |
| compose armadillo-x2 perf | 0 / 0 | 4 / 2 | 13 / 7 | 26 / 15 | 16 / 10 / 5 |
| compose armadillo-x2 still-run | 1 / 2 | 6 / 4 | 0 / 0 | 6 / 4 | 2 / 3 / 1 |
| compose nanopc-t6 a55 | 1 / 1 | 0 / 0 | 7 / 16 | 8 / 17 | 0 / 1 / 3 |
| compose nanopc-t6 a76 | 0 / 0 | 2 / 0 | 1 / 0 | 11 / 3 | 6 / 3 / 12 |
| compose ok3572-c a53 | 1 / 3 | 0 / 0 | 3 / 6 | 4 / 7 | 0 / 0 / 0 |
| compose ok3572-c a73 | 0 / 1 | 0 / 0 | 1 / 3 | 2 / 4 | 1 / 0 / 0 |
| compose reterminal asfound | 0 / 0 | 1 / 0 | 31 / 33 | 39 / 45 | 34 / 22 / 21 |
| compose rpi4 perf | 0 / 0 | 0 / 0 | 77 / 83 | 78 / 83 | 69 / 62 / 64 |
| compose rpi5 asfound | 1 / 0 | 1 / 0 | 0 / 0 | 2 / 1 | 0 / 0 / 0 |
| compose rpi5 perf | 0 / 0 | 0 / 0 | 0 / 0 | 4 / 0 | 3 / 7 / 0 |
| compose sl1680 lease | 0 / 0 | 0 / 1 | 0 / 0 | 1 / 1 | 1 / 1 / 2 |
| compose sl1680 master | 0 / 0 | 1 / 2 | 0 / 0 | 2 / 2 | 0 / 0 / 1 |
| compose stm32mp257f-dk perf | 0 / 0 | 2 / 0 | 0 / 0 | 3 / 1 | 5 / 0 / 0 |
| compose stm32mp257f-dk smoke | 5 / 4 | 14 / 8 | 0 / 0 | 14 / 8 | 1 / 0 / 0 |
| extra nanopc-t6 a76-ondemand | 0 / 1 | 1 / 0 | 3 / 2 | 8 / 3 | 5 / 2 / 13 |
| extra nanopc-t6 long-run | 0 / 0 | 5 / 1 | 0 / 0 | 5 / 1 | 14 / 11 / 19 |
| extra nanopc-t6 still-run | 0 / 1 | 5 / 1 | 0 / 0 | 5 / 1 | 7 / 5 / 11 |
| extra ok3572-c sampled | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 3 / 3 |
| extra ok3572-c still-run | 48 / 42 | 3 / 2 | 0 / 0 | 3 / 2 | 4 / 3 / 23 |
| extra ok3572-c unpinned | 2 / 1 | 3 / 2 | 1 / 2 | 4 / 5 | 0 / 0 / 1 |
| extra reterminal asfound | 0 / 0 | 1 / 1 | 0 / 0 | 1 / 1 | 0 / 1 / 4 |
| extra reterminal performance | 0 / 0 | 4 / 0 | 48 / 28 | 63 / 45 | 58 / 54 / 50 |
| extra rpi5 card-stdout-perf | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 | 1 / 2 / 1 |
| extra rpi5 perf | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 | 0 / 0 / 1 |
| extra rpi5 still-run | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 0 / 0 |
| extra sl1680 lease | 0 / 0 | 0 / 1 | 0 / 0 | 1 / 2 | 1 / 1 / 1 |
| extra sl1680 stills-run | 0 / 0 | 12 / 8 | 0 / 0 | 12 / 8 | 8 / 2 / 2 |
| extra stm32mp257f-dk perf | 0 / 0 | 1 / 0 | 0 / 0 | 1 / 0 | 0 / 0 / 0 |
| extra stm32mp257f-dk sched | 0 / 0 | 1 / 0 | 0 / 0 | 2 / 1 | 0 / 0 / 0 |
| extra stm32mp257f-dk smoke | 1 / 5 | 34 / 27 | 0 / 0 | 34 / 27 | 2 / 8 / 2 |

## Where the levels change

A frame counts as "above" over the threshold between the two levels.

| set, run | threshold, ms | frames below / above | first 20 frames with median above start at submission | s after the run began | s after the set began | last frame below, submission |
| --- | --- | --- | --- | --- | --- | --- |
| compose rpi4 perf-run1 | 61.0 | 290 / 9 | none | - | - | 300 |
| compose rpi4 perf-run2 | 61.0 | 289 / 10 | none | - | - | 300 |
| compose rpi4 perf-run3 | 61.0 | 3 / 296 | 2 | 0.1 | 51.3 | 4 |
| compose rpi4 perf-run4 | 61.0 | 0 / 299 | 2 | 0.1 | 77.0 | 1 |
| compose rpi4 perf-run5 | 61.0 | 0 / 299 | 2 | 0.1 | 102.6 | 1 |
| compose reterminal asfound-run1 | 115.0 | 218 / 81 | 194 | 25.7 | 25.7 | 273 |
| compose reterminal asfound-run2 | 115.0 | 0 / 299 | 2 | 0.1 | 40.8 | 1 |
| compose reterminal asfound-run3 | 115.0 | 0 / 299 | 2 | 0.1 | 81.5 | 1 |
| compose reterminal asfound-run4 | 115.0 | 0 / 299 | 2 | 0.1 | 122.2 | 1 |
| compose reterminal asfound-run5 | 115.0 | 0 / 299 | 2 | 0.1 | 162.9 | 1 |
| extra reterminal performance-run1 | 114.1 | 205 / 94 | 181 | 24.0 | 24.0 | 296 |
| extra reterminal performance-run2 | 114.1 | 6 / 293 | 2 | 0.1 | 41.7 | 7 |
| extra reterminal performance-run3 | 114.1 | 7 / 292 | 2 | 0.1 | 83.4 | 9 |
| extra reterminal performance-run4 | 114.1 | 2 / 297 | 2 | 0.1 | 125.0 | 3 |
| extra reterminal performance-run5 | 114.1 | 4 / 295 | 2 | 0.1 | 166.6 | 5 |

**Raspberry Pi 4.** In `perf-run3`, submissions 2 and 3 are at 60.07 and 60.00 ms, 4 is at 60.94 ms, and 5 onwards at about
61.9 ms (observed 2027-01-01); runs 4 and 5 are at the upper level from the start. Runs 1 and 2 have 9 and 10 frames above
the threshold, scattered single frames up to 64.9 ms. The step is the same on all three buffers (the buffer medians of any
run are at most 0.03 ms apart). From [`conditions.txt`](observed/presented-compose-rpi4-2027-01-01/conditions.txt)
(observed 2027-01-01): `performance` and 1800000 kHz in every snapshot, `throttled=0x0`; `cpu-thermal` before and after
`perf` run 1 was 65.73 and 67.19 °C, run 2 67.68 and 67.68 °C, run 3 68.65 and 69.14 °C. Run 3 began at 10:09:59 UTC. No
temperature sample exists inside a run. The bench, run later and warmer (70.1 to 74.0 °C), read 60.36 ms for the same
pixels, near the lower presented level (observed 2027-01-01). So these logs alone do not show the cause. The later
[drift page](observed/rpi4-blend-drift-2027-01-01.md), which is outside this analysis, reports that the step follows
temperature with hysteresis.

**reTerminal CM4.** Both sessions begin at the lower level and go up about 25 s into a run: `compose` `asfound-run1`, and
`extra` `performance-run1`, where the switch flickers (the first and last columns of the table). The later runs are at
the upper level, in the `extra` session after up to 9 first submissions below it. This happened under `ondemand` in one session and `performance` in the
other. In the `extra` session the `ondemand` run before it had a median of 113.22 ms, the lower level. See the later
[warm-up page](observed/blend-warmup-reterminal-2027-01-01.md).

**NanoPC-T6 A76.** Frames by blend time:

| set | frames | under 100 | 100 to under 135 | 135 to under 150 | 150 to under 165 | 165 and over | frames within 2 ms of the frame before, % |
| --- | --- | --- | --- | --- | --- | --- | --- |
| compose nanopc-t6 a76 | 1495 | 44 | 636 | 261 | 277 | 277 | 25 |
| extra nanopc-t6 a76-ondemand | 897 | 22 | 380 | 165 | 173 | 157 | 24 |
| extra nanopc-t6 long-run | 1199 | 57 | 510 | 180 | 229 | 223 | 26 |
| extra nanopc-t6 still-run | 1199 | 35 | 513 | 206 | 236 | 209 | 26 |

Only about a quarter of the frames are within 2 ms of the one before. Neither buffer, position nor run accounts for the
levels. The A76 bench of the same session spans 81.75 to 168.01 ms (below), so the spread does not need presenting
(inferred). What causes it: not measured.

## Against the bench of the same session

`ns_median`, `ns_min` and `ns_max` of the bench's 960x540 opaque `blend` path (540x540 on the Pi 4, its presented size;
its 960x540 row is listed too), in ms.

| log directory, bench logs | size | per-log ns_median, ms | smallest ns_min | largest ns_max |
| --- | --- | --- | --- | --- |
| presented-compose-armadillo-x2-2027-01-01 bench | 960x540 | 122.87 / 122.81 / 122.77 | 122.69 | 124.39 |
| presented-compose-nanopc-t6-2026-12-31 bench-a55 | 960x540 | 108.88 / 109.25 / 108.94 | 108.72 | 118.58 |
| presented-compose-nanopc-t6-2026-12-31 bench-a76 | 960x540 | 129.80 / 133.39 / 129.88 | 81.75 | 168.01 |
| presented-compose-ok3572-c-2026-12-31 bench-a53 | 960x540 | 144.30 / 145.15 / 144.40 | 144.17 | 148.07 |
| presented-compose-ok3572-c-2026-12-31 bench-a73 | 960x540 | 138.67 / 139.03 / 138.68 | 138.53 | 142.32 |
| presented-compose-reterminal-2026-12-31 bench-ref | 960x540 | 111.19 / 111.18 / 111.18 | 111.08 | 131.69 |
| presented-compose-rpi4-2027-01-01 bench | 540x540 | 60.36 / 60.35 / 60.36 | 60.26 | 66.71 |
| presented-compose-rpi4-2027-01-01 bench | 960x540 | 107.26 / 107.28 / 107.28 | 107.14 | 115.68 |
| presented-compose-rpi5-2026-12-31 bench-ondemand | 960x540 | 98.12 / 98.12 / 98.13 | 98.10 | 98.91 |
| presented-compose-rpi5-2026-12-31 bench-perf | 960x540 | 98.12 / 98.11 / 98.10 | 98.07 | 100.82 |
| presented-compose-sl1680-2026-12-31 bench-ref | 960x540 | 116.01 / 115.99 / 116.00 | 115.94 | 117.81 |
| presented-compose-stm32mp257f-dk-2026-12-31 bench | 960x540 | 161.51 / 161.38 / 161.36 | 160.22 | 184.37 |
| presented-extra-reterminal-2027-01-01 bench-ref | 960x540 | 111.17 / 111.18 / 111.20 | 109.55 | 114.41 |
| presented-extra-sl1680-2026-12-31 bench-ref | 960x540 | 116.00 / 116.01 / 115.99 | 115.94 | 118.47 |

Presented median divided by the median of the bench's per-log medians, same core and governor (inferred):

| set | ratio |
| --- | --- |
| armadillo-x2 `perf` | 1.011 |
| nanopc-t6 `a76` / `a55` | 1.065 / 1.034 |
| ok3572-c `a73` / `a53` | 1.022 / 1.024 |
| reterminal compose `asfound` / extra `performance` | 1.042 / 1.034 |
| rpi4 `perf` (540x540) | 1.026 |
| rpi5 `perf` / `asfound` | 1.017 / 1.032 |
| sl1680 compose `lease` / extra `lease` | 1.011 / 1.011 |
| stm32mp257f-dk `perf` | 1.038 |

The bench's per-log medians show little of the run-to-run variation, except on the T6 A76 (129.80 to 133.39 ms). The
reTerminal's are 111.17 to 111.20 ms in both sessions, with a smallest `ns_min` of 109.55 ms in the second, which the
[warm-up page](observed/blend-warmup-reterminal-2027-01-01.md) identifies as the bench's lower level. A bench reference
taken at one moment need not be on the same level as the presented runs (inferred).

## Consequence for the mode sessions

All of this is inferred from in-place runs. How a direct or shadow frame varies is not analysed here. Mode sessions of
2027-01-02 are committed for the [Armadillo-X2](observed/presented-modes-armadillo-x2-2027-01-02.md),
[NanoPC-T6](observed/presented-modes-nanopc-t6-2027-01-02.md),
[OK3572-C](observed/presented-modes-ok3572-c-2027-01-02.md), [Raspberry Pi 4](observed/presented-modes-rpi4-2027-01-02.md),
[Raspberry Pi 5](observed/presented-modes-rpi5-2027-01-02.md) and [SL1680](observed/presented-modes-sl1680-2027-01-02.md);
this page does not check them against the advice below.

**Order of runs.** Run in rounds, each round holding every mode once, with the starting mode rotated from round to round
(AB, BA, …; ABC, BCA, CAB, …). Never run all the runs of one mode in a block: on the Pi 4 and the CM4 a block order would
turn the level step (3.1 %, 1.5 %) into a difference between modes. Keep no long pause inside the session.

**Warm-up.** Pi 4: warm to the upper level and check it, as the
[drift page](observed/rpi4-blend-drift-2027-01-01.md#recommendation-for-the-mode-session) says. reTerminal: discard 5
composed runs, as its [warm-up page](observed/blend-warmup-reterminal-2027-01-01.md) says. The warm-up pages for the
[Armadillo-X2](observed/blend-warmup-armadillo-x2-2027-01-01.md), [Pi 5](observed/blend-warmup-rpi5-2027-01-01.md),
[OK3572-C](observed/blend-warmup-ok3572-c-2027-01-01.md), [SL1680](observed/blend-warmup-sl1680-2027-01-01.md) and
[STM32MP257F-DK](observed/blend-warmup-stm32mp257f-dk-2027-01-01.md) ask for none, in the temperature range each covers.
NanoPC-T6 has no warm-up test; one discarded run costs little.

**Rounds.** The plan asks for at least 5 runs per mode. **6 rounds** balance the order for both 2 and 3 modes (each mode
is in each place equally often). On the **NanoPC-T6 A76 use 12**: its run medians differ by up to 10 ms (7 %) with nothing
changed, so a few percent between modes cannot be told apart there. The A55 core of the same board is steady (0.3 %).
Twelve rounds is a judgement, not a power calculation.

**Reporting.**

- Compare modes **within a round** (difference or ratio), then give the median and range over rounds. A level step then
  falls out of most rounds. Name the round in which a step happened and, on the Pi 4 and CM4, say which level each run
  was on; a plain per-mode median over rounds can differ by the whole step if the modes got unequal shares of each level.
- Give for every mode the run medians and their range, not only one pooled median. On the T6 A76 add p25, p75 and the
  number of frames under 100 ms.
- Do not read a mode difference smaller than the in-place range of run medians as real (column "gap between highest and
  lowest run median").
- **Per buffer: not needed.** Pool the three buffers; `destination_buffer` stays in the raw logs. This rests on the
  in-place blend only, which is also where a shadow's copy-back would write, so check it once per board with the script
  below, adapted to the mode-session directories.

## Limits

- The sets differ in length, sampler use and scene size (Pi 4: 540x540), so compare within a set, not between boards.
- The logs hold no per-frame temperature, memory clock or cache figures. Causes of the levels and of the A76 spread are
  not measured here.
- The warm-up and mode-session pages hold presented frames too; they are cited, not analysed.

## How to repeat the tables

Save the text below outside the repository, and run `python3 -I <file>` from the repository root. It needs only the
standard library and prints every generated table of this page. The set-up table, the bench ratios and the percentages
quoted in the prose are read from those tables and the pages.

```python
import glob, os, re, sys
from statistics import median
from collections import defaultdict
rec = re.compile(r'^compose submission=(\d+) .*destination_buffer=(\d+) .*blend_us=(\d+) ', re.M)
sets = defaultdict(list)
def logs(pattern):  # in-place sessions only: presented-modes-* directories are left out
    return sorted(f for kind in ('compose', 'extra') for f in glob.glob(f'docs/observed/presented-{kind}-*/{pattern}'))
for f in logs('*.log'):
    rows = [tuple(map(int, m)) for m in rec.findall(open(f).read())]
    if not rows: continue
    page, name = f.split('/')[2:]
    m = re.match(r'(.*?)-?(?:run)?(\d*)\.log$', name)
    page = re.sub(r'presented-(compose|extra)-(.*)-\d{4}-\d\d-\d\d', r'\1 \2', page)
    key = name[:-4] if name in ('long-run.log','still-run.log','stills-run.log','smoke.log') else re.sub(r'-?(run)?\d+\.log$','',name)
    sets[page, key].append((name, rows))
def pct(v, p):
    v = sorted(v); return v[min(len(v)-1, int(p*(len(v)-1)+0.5))]
def explained(vals, keys):
    g = defaultdict(list)
    for v, k in zip(vals, keys): g[k].append(v)
    mean = sum(vals)/len(vals); med = median(vals)
    sst = sum((v-mean)**2 for v in vals); sad = sum(abs(v-med) for v in vals)
    ssw = sum((v-sum(x)/len(x))**2 for x in g.values() for v in x)
    sadw = sum(abs(v-median(x)) for x in g.values() for v in x)
    return (100*(1-ssw/sst) if sst else 0), (100*(1-sadw/sad) if sad else 0)
def r2(x, y):
    n=len(x); mx=sum(x)/n; my=sum(y)/n
    sxy=sum((a-mx)*(b-my) for a,b in zip(x,y)); sxx=sum((a-mx)**2 for a in x); syy=sum((b-my)**2 for b in y)
    return 100*sxy*sxy/(sxx*syy) if sxx and syy else 0
ms = lambda u: '%.2f' % (u/1000)
T = defaultdict(list)
for (page, key), runs in sorted(sets.items()):
    d = [(r, s, b, v) for r,(n,rows) in enumerate(runs) for s,b,v in rows if s > 1]
    vals = [x[3] for x in d]
    label = f'{page} {key}'
    T['all'].append(f'| {label} | {len(runs)} | {len(vals)} | {ms(median(vals))} | {ms(pct(vals,.05))} | {ms(pct(vals,.25))} | {ms(pct(vals,.75))} | {ms(pct(vals,.95))} | {ms(min(vals))} | {ms(max(vals))} |')
    def grp(fn, keys): return [median([x[3] for x in d if fn(x)==k] or [0]) for k in keys]
    def iqr(fn,k):
        v=[x[3] for x in d if fn(x)==k]; return pct(v,.75)-pct(v,.25)
    bk = lambda x: x[2]
    T['buf'].append(f'| {label} | ' + ' | '.join(f'{ms(m)} ({ms(iqr(bk,k))})' for k,m in zip((1,2,3), grp(bk,(1,2,3)))) + ' |')
    nmax = max(x[1] for x in d)
    pos = lambda x: min(5, (x[1]-1)*6//nmax)
    T['pos'].append(f'| {label} | {nmax} | ' + ' | '.join(ms(m) for m in grp(pos, range(6))) + ' |')
    rk = lambda x: x[0]
    T['run'].append(f'| {label} | ' + ' / '.join(ms(m) for m in grp(rk, range(len(runs)))) + ' | ' + ' / '.join(ms(iqr(rk,k)) for k in range(len(runs))) + ' |')
    prev = {(x[0],x[1]): x[3] for x in d}
    lags = []
    for L in (1,2,3):
        p=[(prev[(r,s-L)], v) for r,s,b,v in d if (r,s-L) in prev]
        lags.append(r2([a for a,_ in p],[b for _,b in p]))
    cols = [explained(vals,[x[2] for x in d]), explained(vals,[pos(x) for x in d]),
            explained(vals,[x[0] for x in d]), explained(vals,[(x[0],pos(x)) for x in d])]
    T['exp'].append(f'| {label} | ' + ' | '.join('%.0f / %.0f' % c for c in cols) + ' | ' + ' / '.join('%.0f' % l for l in lags) + ' |')
hdr = {
 'all':'| set | runs | n | median | p5 | p25 | p75 | p95 | min | max |',
 'buf':'| set | buffer 1 | buffer 2 | buffer 3 |',
 'pos':'| set | frames per run | 1st sixth | 2nd | 3rd | 4th | 5th | 6th |',
 'run':'| set | run medians, run 1 first | run IQRs |',
 'exp':'| set | buffer | position | run | run and position | previous frame, lag 1 / 2 / 3 |'}
for k in hdr:
    print(f'\n### {k}\n'); print(hdr[k]); print('|'+' --- |'*(hdr[k].count('|')-1)); print('\n'.join(T[k]))

print('\n### run and buffer, spread of buffer medians\n')
print('| set | run and buffer | largest gap between buffer medians within a run, ms | gap between highest and lowest run median, ms (%) | run means, ms |')
print('| --- | --- | --- | --- | --- |')
for (page, key), runs in sorted(sets.items()):
    d = [(r, s, b, v) for r,(n,rows) in enumerate(runs) for s,b,v in rows if s > 1]
    vals = [x[3] for x in d]
    e = explained(vals, [(x[0],x[2]) for x in d])
    gap = max(max(m)-min(m) for m in ([median([x[3] for x in d if x[0]==r and x[2]==b]) for b in (1,2,3)] for r in range(len(runs))))
    rm = [median([x[3] for x in d if x[0]==r]) for r in range(len(runs))]
    mean = [sum(x[3] for x in d if x[0]==r)/sum(1 for x in d if x[0]==r) for r in range(len(runs))]
    print(f'| {page} {key} | %.0f / %.0f | {ms(gap)} | {ms(max(rm)-min(rm))} (%.2f) | ' % (*e, 100*(max(rm)-min(rm))/median(vals)) + ' / '.join(ms(m) for m in mean) + ' |')

print('\n### two-level sets: where the level changes\n')
print('| set, run | threshold, ms | frames below / above | first 20 frames with median above start at submission | s after the run began | s after the set began | last frame below, submission |')
print('| --- | --- | --- | --- | --- | --- | --- |')
start = re.compile(r'^frame_times step=rotate submission=(\d+) commit_start_ns=(\d+) ', re.M)
for page, key, thr in (('compose rpi4','perf',61000), ('compose reterminal','asfound',115000), ('extra reterminal','performance',114100)):
    t0 = None
    for name, rows in sets[page, key]:
        d = glob.glob('docs/observed/presented-%s-%s-*/%s' % (*page.split(), name))[0]
        ts = {int(a): int(b) for a,b in start.findall(open(d).read())}
        t0 = t0 or ts[1]
        body = [(s,v) for s,b,v in rows if s > 1]
        hi = sum(v > thr for s,v in body)
        low = max([s for s,v in body if v <= thr] or [1])
        s = next((body[i][0] for i in range(len(body)-19) if median([v for _,v in body[i:i+20]]) > thr), None)
        at = f'{s} | {(ts[s]-ts[1])/1e9:.1f} | {(ts[s]-t0)/1e9:.1f}' if s else 'none | - | -'
        print(f'| {page} {name[:-4]} | {thr/1000} | {len(body)-hi} / {hi} | {at} | {low} |')

print('\n### NanoPC-T6 A76: blend levels\n')
print('| set | frames | under 100 | 100 to under 135 | 135 to under 150 | 150 to under 165 | 165 and over | frames within 2 ms of the frame before, % |')
print('| --- | --- | --- | --- | --- | --- | --- | --- |')
for (page, key), runs in sorted(sets.items()):
    if 't6' not in page or not key.startswith(('a76','long','still')): continue
    v = [x[2] for n,rows in runs for x in rows[1:]]
    c = [sum(a*1000 <= x < b*1000 for x in v) for a,b in ((0,100),(100,135),(135,150),(150,165),(165,999))]
    pairs = [(a[2],b[2]) for n,rows in runs for a,b in zip(rows[1:],rows[2:])]
    print(f'| {page} {key} | {len(v)} | ' + ' | '.join(map(str,c)) + ' | %.0f |' % (100*sum(abs(a-b)<2000 for a,b in pairs)/len(pairs)))

print('\n### bench of the same session, opaque blend path\n')
print('| log directory, bench logs | size | per-log ns_median, ms | smallest ns_min | largest ns_max |')
print('| --- | --- | --- | --- | --- |')
bre = re.compile(r'^BENCH case=(\d+x\d+)-opaque-blend .* path=blend ns_min=(\d+) ns_median=(\d+) ns_max=(\d+)', re.M)
B = defaultdict(list)
for f in logs('bench*.log'):
    if '-nanopc-t6-2-' in f: continue
    dirn, name = f.split('/')[2:]
    for size, lo, md, hi in bre.findall(open(f).read()):
        B[dirn, re.sub(r'-?(run)?\d+\.log$','',name), size].append((int(lo),int(md),int(hi)))
for (dirn,k,size), v in sorted(B.items()):
    print(f'| {dirn} {k} | {size} | ' + ' / '.join('%.2f'%(x[1]/1e6) for x in v) + ' | %.2f | %.2f |' % (min(x[0] for x in v)/1e6, max(x[2] for x in v)/1e6))
```
