# precompose-bench one-frame path on the Verdin AM62P (Cortex-A53, Torizon OS), observed 2026-12-30

`drm-harness precompose-bench` with the one-frame paths (refresh, blend, copy in one timed iteration) on the Verdin
AM62P (resource `verdin-am62p`) under its running Torizon OS, on one Cortex-A53 core (cpu0) with the
`performance` governor. Two sets of 5 runs each: **set A** with `--output 1920x1080`, **set B** with the panel's
1024x600 mode. Plan #504, item `bench-am62p`. Earlier page of this board:
[`precompose-bench-verdin-am62p-2026-12-27.md`](precompose-bench-verdin-am62p-2026-12-27.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. All ratios, sums, differences and fits on this page are **inferred** (computed from observed
medians).

A CPU blend is not hardware composition. This is a non-milestone timing of a CPU blend on dumb buffers, not a display
result: nothing was committed or shown, and it never counts toward M1, M2 or M3.

**`--output 1920x1080` was allowed.** The driver (`tidss`) let the bench allocate its dumb buffers at 1920x1080
although the only connected output is a 1024x600 LVDS panel: all 5 runs of set A exited 0 with empty stderr, no
refusal message (observed 2026-12-30). Set A is therefore a full-size blend timing. **It is not a displayed frame**:
no 1920x1080 mode was set, nothing was committed, and the panel cannot show that size.

## Result in short

- **A full 1920x1080 frame fits no frame period, with either overlay source.** One-frame total, opaque: 505.6 ms with
  the mapped overlay and 163.1 ms with the heap overlay; premul25: 461.8 and 121.4 ms. The refresh alone is about
  87 ms. (observed 2026-12-30; fit inferred against 16.667 ms)
- **Mapped overlay:** fits 64x64 (all kinds) and 256x256 opaque and premul25 by the median, but not 256x256
  premul100. No 256x256 case fits by the worst iteration (`ns_max`). Same in both sets. (inferred)
- **Heap overlay:** fits 64x64 and 256x256 (all kinds) in both sets; 1920x120 fits only premul25 at full width
  (set A), and all kinds when clipped to 1024x120 (set B). (inferred)
- **The one-frame total agrees with the sum of the separately timed parts** to within 2.5 % in all rows but one
  (set B, 64x64 premul25, heap: +15 %). (inferred)
- The `shadow` path at 1024x600 repeats the 2026-12-27 figures to within 0.21 %. (inferred)

## Session (both sets)

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `e8378b3cf2c9` (tip of `main` this item started from) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `65adaded88295a6d54cc5205bdba892c0933093adf28a14c7095edddd89d96bd`, equal on host and board. `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, equal on both sides | observed 2026-12-30 |
| Transfer | scp over the leased ssh into one `mktemp -d` directory under `/tmp`; removed at the end; nothing installed | observed 2026-12-30 |
| Board / OS / kernel | Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel 6.6.138-7.6.1, 4 Cortex-A53 cores. Not rebooted by this item: same boot before and after (uptime 23 min at the check before, 1:50 after) | observed 2026-12-30 |
| Torizon check before and after | `sh scripts/am62p-torizon-check.sh` at 05:44:23Z and 07:10:48Z: `OSTREE * torizon`, `SYSTEMD running`, remoteproc0 (R5F) `state offline`; verdict `TORIZON UP` both times ([`raw/torizon-check-after.txt`](precompose-bench-verdin-am62p-2026-12-30/raw/torizon-check-after.txt)) | observed 2026-12-30 |
| DRM device | `/dev/dri/card0` (`tidss`); one connector, `LVDS-1`, connected, mode `1024x600`, 51200 kHz pixel clock, 1349x645 total: 58.843 Hz | observed 2026-12-30 (mode), inferred (rate) |
| Display client | **running**: the `slint-fx-demo` container (process `shader-effects`) holds the DRM master and animated throughout. It was not stopped. Its load over the runs was 88.6 % of one core (process CPU ticks every 10 s, 405 samples, 05:55 to 07:02 UTC). It is not pinned: the samples found it last on cpu1 (73), cpu2 (153) or cpu3 (179), never on the bench's cpu0. A `tailscale` container was also up | observed 2026-12-30 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc` (set A adds `--output 1920x1080`); 100 iterations (default); 225 `BENCH` lines per log. Samplers were pinned to cpu1-3 | observed 2026-12-30 |
| How it was run | the runner [`raw/runner.sh`](precompose-bench-verdin-am62p-2026-12-30/raw/runner.sh) as a transient systemd unit (`sudo systemd-run --collect --uid=torizon`), detached from ssh; see "Aborted first start" | observed 2026-12-30 |
| cpufreq governor | before: `schedutil` on the only policy (policy0 = cpu0-3). `PIN performance` with `sudo` (the file is root-only). After: **`RESTORE schedutil ok`** (rc 0), read back `schedutil` again after the unit ended | observed 2026-12-30 |
| Clock | before, during and after: 1400000 kHz. During: cpu0 `scaling_cur_freq` once a second, 3969 samples (2724 in set A, 1245 in set B), all 1400000 | observed 2026-12-30 |
| Temperature (SoC thermal zones main0, main1, main2) | before 81.6 to 81.9 °C; during 79.4 to 83.1 °C (set A 79.8 to 83.1, set B 79.4 to 81.9); after the last run, still pinned, 80.2 to 81.6 °C; after restore 80.2 to 80.6 °C. No throttling seen in the clock samples | observed 2026-12-30 |
| Mapping attribute | not measured in this session; see the 2026-12-27 page for what was tried | not measured |
| Left as found | governor `schedutil`; no bench, sampler or unit left; temporary directory removed; `slint-fx-demo` untouched and up (same start time, restart count 1 as before the runs); no package or module installed, no R5F firmware loaded, no reboot, no other boot chain, no display setting changed | observed 2026-12-30 |

## Set A: `--output 1920x1080` (dumb buffers only, not displayed)

| Run | start to end (UTC) | exit | log |
| --- | --- | --- | --- |
| 1 | 05:55:04 to 06:04:22 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run1.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run1-summary.md) |
| 2 | 06:04:22 to 06:13:40 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run2.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run2-summary.md) |
| 3 | 06:13:40 to 06:22:56 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run3.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run3-summary.md) |
| 4 | 06:22:56 to 06:32:13 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run4.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run4-summary.md) |
| 5 | 06:32:13 to 06:41:29 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run5.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-run5-summary.md) |

Runs table (`python3 -I scripts/precompose-bench-runs.py`, all paths with min-max and spread):
[`bench-a53-full-runs.md`](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-runs.md); exit 0,
`Verdict: OK, 5 runs, 225 cases`. Each log's `precompose-bench-summary.py` verdict is
`Verdict: OK, 225 cases parsed from a well-formed v1 log; timings only, not a display result.`
Its ratio columns are `n/a` because the two ratios need paths that were not run.

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60` (also in
[`bench-a53-full-frame-fit.md`](precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-frame-fit.md); only the
caption's first words are reworded here):

The 60 Hz is **hypothetical**: a 1920x1080 display at 60 Hz, frame period 16.667 ms. This board has no such output
here.

Table 1: blend and whole-frame times of the one-frame path (refresh, blend, copy), set A, over 5 runs, observed 2026-12-30T05:55:04Z to 2026-12-30T06:32:13Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.173 | 0.787 | 0.007 | 0.977 | 2.21 | 1.655 | 16.667 | yes | yes | 0.968 | +0.89 |
| 64x64 | 64x64 | opaque | heap | 0.172 | 0.132 | 0.006 | 0.311 | 1.26 | 0.802 | 16.667 | yes | yes | 0.310 | +0.43 |
| 64x64 | 64x64 | premul100 | mapped | 0.173 | 0.836 | 0.008 | 1.019 | 2.22 | 1.787 | 16.667 | yes | yes | 1.021 | -0.26 |
| 64x64 | 64x64 | premul100 | heap | 0.173 | 0.146 | 0.006 | 0.325 | 1.35 | 0.814 | 16.667 | yes | yes | 0.324 | +0.33 |
| 64x64 | 64x64 | premul25 | mapped | 0.173 | 0.705 | 0.008 | 0.897 | 2.58 | 1.592 | 16.667 | yes | yes | 0.884 | +1.50 |
| 64x64 | 64x64 | premul25 | heap | 0.172 | 0.055 | 0.006 | 0.232 | 0.82 | 0.713 | 16.667 | yes | yes | 0.232 | +0.38 |
| 256x256 | 256x256 | opaque | mapped | 2.798 | 13.233 | 0.329 | 16.409 | 0.80 | 18.278 | 16.667 | yes | no | 16.322 | +0.53 |
| 256x256 | 256x256 | opaque | heap | 2.773 | 2.384 | 0.310 | 5.470 | 0.89 | 6.924 | 16.667 | yes | yes | 5.459 | +0.20 |
| 256x256 | 256x256 | premul100 | mapped | 2.771 | 14.143 | 0.316 | 17.263 | 0.60 | 19.244 | 16.667 | no | no | 17.197 | +0.38 |
| 256x256 | 256x256 | premul100 | heap | 2.787 | 2.644 | 0.318 | 5.804 | 2.62 | 7.602 | 16.667 | yes | yes | 5.699 | +1.85 |
| 256x256 | 256x256 | premul25 | mapped | 2.757 | 11.732 | 0.306 | 14.962 | 0.61 | 18.111 | 16.667 | yes | no | 14.774 | +1.27 |
| 256x256 | 256x256 | premul25 | heap | 2.745 | 0.949 | 0.283 | 4.001 | 1.60 | 4.904 | 16.667 | yes | yes | 3.942 | +1.51 |
| 1920x120 | 1920x120 | opaque | mapped | 9.554 | 45.716 | 0.587 | 55.855 | 0.80 | 60.503 | 16.667 | no | no | 55.900 | -0.08 |
| 1920x120 | 1920x120 | opaque | heap | 9.493 | 7.823 | 0.598 | 18.047 | 1.07 | 20.892 | 16.667 | no | no | 18.023 | +0.13 |
| 1920x120 | 1920x120 | premul100 | mapped | 9.596 | 48.618 | 0.583 | 59.018 | 0.73 | 64.803 | 16.667 | no | no | 58.823 | +0.33 |
| 1920x120 | 1920x120 | premul100 | heap | 9.519 | 8.863 | 0.597 | 19.074 | 0.85 | 22.178 | 16.667 | no | no | 19.017 | +0.30 |
| 1920x120 | 1920x120 | premul25 | mapped | 9.563 | 40.962 | 0.580 | 51.173 | 0.39 | 55.583 | 16.667 | no | no | 51.070 | +0.20 |
| 1920x120 | 1920x120 | premul25 | heap | 9.550 | 3.235 | 0.583 | 13.437 | 1.40 | 15.427 | 16.667 | yes | yes | 13.386 | +0.38 |
| 960x540 | 960x540 | opaque | mapped | 22.078 | 103.142 | 1.869 | 127.214 | 0.65 | 154.413 | 16.667 | no | no | 126.731 | +0.38 |
| 960x540 | 960x540 | opaque | heap | 22.060 | 18.024 | 1.826 | 41.963 | 1.40 | 45.166 | 16.667 | no | no | 41.648 | +0.76 |
| 960x540 | 960x540 | premul100 | mapped | 22.047 | 109.920 | 1.736 | 133.970 | 0.46 | 145.721 | 16.667 | no | no | 133.412 | +0.42 |
| 960x540 | 960x540 | premul100 | heap | 22.096 | 20.427 | 1.707 | 44.329 | 0.82 | 48.606 | 16.667 | no | no | 43.913 | +0.95 |
| 960x540 | 960x540 | premul25 | mapped | 22.010 | 92.168 | 1.707 | 116.213 | 0.52 | 120.241 | 16.667 | no | no | 115.740 | +0.41 |
| 960x540 | 960x540 | premul25 | heap | 21.976 | 7.364 | 1.696 | 31.087 | 2.30 | 33.691 | 16.667 | no | no | 30.947 | +0.45 |
| 1920x1080 | 1920x1080 | opaque | mapped | 87.308 | 412.434 | 5.297 | 505.556 | 0.28 | 535.383 | 16.667 | no | no | 504.967 | +0.12 |
| 1920x1080 | 1920x1080 | opaque | heap | 86.788 | 70.694 | 5.323 | 163.070 | 0.81 | 167.889 | 16.667 | no | no | 163.664 | -0.36 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 87.261 | 439.461 | 5.724 | 533.106 | 0.26 | 565.453 | 16.667 | no | no | 531.527 | +0.30 |
| 1920x1080 | 1920x1080 | premul100 | heap | 86.923 | 79.813 | 5.351 | 172.086 | 0.82 | 180.571 | 16.667 | no | no | 172.136 | -0.03 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 87.228 | 368.716 | 5.302 | 461.767 | 0.31 | 490.275 | 16.667 | no | no | 460.610 | +0.25 |
| 1920x1080 | 1920x1080 | premul25 | heap | 86.914 | 28.970 | 5.237 | 121.363 | 1.47 | 138.615 | 16.667 | no | no | 121.340 | +0.02 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256; premul100 mapped: 64x64; premul100 heap: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Frame period 16.667 ms (hypothetical 1920x1080 at 60 Hz). Overlay sizes whose median one-frame total fits it
(inferred):

- **mapped** overlay source: 64x64 (all kinds), 256x256 (opaque and premul25 only). By `ns_max` only 64x64 fits.
- **heap** overlay source: 64x64 and 256x256 (all kinds), 1920x120 (premul25 only).

960x540 and 1920x1080 fit with neither source.

## Set B: the panel's 1024x600 mode

**Clipped sizes.** The `dst` column says what was timed: `1920x1080` asked is 1024x600 (614400 pixels, not a 1920x1080
frame) and `1920x120` is 1024x120. `960x540` is **not** clipped (960 < 1024, 540 < 600), so it and the clipped
`1920x1080` are two similar rectangles (518400 and 614400 pixels, 84 % of each other). Their rows are not two
different size classes.

| Run | start to end (UTC) | exit | log |
| --- | --- | --- | --- |
| 1 | 06:41:29 to 06:45:44 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run1.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run1-summary.md) |
| 2 | 06:45:44 to 06:49:58 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run2.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run2-summary.md) |
| 3 | 06:49:58 to 06:54:13 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run3.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run3-summary.md) |
| 4 | 06:54:13 to 06:58:27 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run4.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run4-summary.md) |
| 5 | 06:58:27 to 07:02:41 | 0 | [log](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run5.log), [summary](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-run5-summary.md) |

Runs table (`python3 -I scripts/precompose-bench-runs.py`, all paths with min-max and spread):
[`bench-a53-panel-runs.md`](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-runs.md); exit 0,
`Verdict: OK, 5 runs, 225 cases`. Each log's `precompose-bench-summary.py` verdict is
`Verdict: OK, 225 cases parsed from a well-formed v1 log; timings only, not a display result.`
Its ratio columns are `n/a` because the two ratios need paths that were not run.

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 58.843` (also in
[`bench-a53-panel-frame-fit.md`](precompose-bench-verdin-am62p-2026-12-30/bench-a53-panel-frame-fit.md); only the
caption's first words are reworded here):

The 58.843 Hz is the panel's real rate (frame period 16.994 ms).

Table 2: blend and whole-frame times of the one-frame path (refresh, blend, copy), set B, over 5 runs, observed 2026-12-30T06:41:29Z to 2026-12-30T06:58:27Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.173 | 0.801 | 0.026 | 1.010 | 1.44 | 1.706 | 16.994 | yes | yes | 0.998 | +1.16 |
| 64x64 | 64x64 | opaque | heap | 0.173 | 0.139 | 0.010 | 0.324 | 7.13 | 0.831 | 16.994 | yes | yes | 0.316 | +2.47 |
| 64x64 | 64x64 | premul100 | mapped | 0.173 | 0.858 | 0.026 | 1.063 | 1.68 | 1.779 | 16.994 | yes | yes | 1.052 | +1.04 |
| 64x64 | 64x64 | premul100 | heap | 0.173 | 0.151 | 0.011 | 0.338 | 2.61 | 0.845 | 16.994 | yes | yes | 0.332 | +1.82 |
| 64x64 | 64x64 | premul25 | mapped | 0.173 | 0.717 | 0.026 | 0.915 | 3.68 | 1.729 | 16.994 | yes | yes | 0.900 | +1.59 |
| 64x64 | 64x64 | premul25 | heap | 0.189 | 0.060 | 0.019 | 0.272 | 12.05 | 0.490 | 16.994 | yes | yes | 0.236 | +14.99 |
| 256x256 | 256x256 | opaque | mapped | 2.766 | 13.159 | 0.313 | 16.315 | 0.36 | 17.845 | 16.994 | yes | no | 16.167 | +0.92 |
| 256x256 | 256x256 | opaque | heap | 2.766 | 2.361 | 0.318 | 5.460 | 0.62 | 6.449 | 16.994 | yes | yes | 5.423 | +0.67 |
| 256x256 | 256x256 | premul100 | mapped | 2.753 | 14.023 | 0.308 | 17.144 | 0.53 | 19.068 | 16.994 | no | no | 17.079 | +0.38 |
| 256x256 | 256x256 | premul100 | heap | 2.755 | 2.631 | 0.314 | 5.727 | 3.98 | 6.788 | 16.994 | yes | yes | 5.683 | +0.77 |
| 256x256 | 256x256 | premul25 | mapped | 2.747 | 11.631 | 0.286 | 14.852 | 0.85 | 17.149 | 16.994 | yes | no | 14.672 | +1.22 |
| 256x256 | 256x256 | premul25 | heap | 2.742 | 0.922 | 0.289 | 3.989 | 1.77 | 5.225 | 16.994 | yes | yes | 3.953 | +0.92 |
| 1920x120 | 1024x120 | opaque | mapped | 5.034 | 24.310 | 0.325 | 29.750 | 0.34 | 32.281 | 16.994 | no | no | 29.678 | +0.24 |
| 1920x120 | 1024x120 | opaque | heap | 5.056 | 4.169 | 0.325 | 9.585 | 0.96 | 11.494 | 16.994 | yes | yes | 9.567 | +0.18 |
| 1920x120 | 1024x120 | premul100 | mapped | 5.051 | 25.908 | 0.350 | 31.368 | 0.65 | 34.154 | 16.994 | no | no | 31.318 | +0.16 |
| 1920x120 | 1024x120 | premul100 | heap | 5.056 | 4.725 | 0.346 | 10.159 | 0.98 | 11.486 | 16.994 | yes | yes | 10.110 | +0.48 |
| 1920x120 | 1024x120 | premul25 | mapped | 5.055 | 21.795 | 0.318 | 27.240 | 0.49 | 31.239 | 16.994 | no | no | 27.162 | +0.29 |
| 1920x120 | 1024x120 | premul25 | heap | 5.045 | 1.710 | 0.327 | 7.117 | 0.63 | 8.614 | 16.994 | yes | yes | 7.053 | +0.90 |
| 960x540 | 960x540 | opaque | mapped | 21.815 | 102.549 | 1.425 | 125.906 | 0.37 | 131.369 | 16.994 | no | no | 125.866 | +0.03 |
| 960x540 | 960x540 | opaque | heap | 21.792 | 18.155 | 1.443 | 41.399 | 0.55 | 44.284 | 16.994 | no | no | 41.433 | -0.08 |
| 960x540 | 960x540 | premul100 | mapped | 21.798 | 109.372 | 1.568 | 132.779 | 0.09 | 138.005 | 16.994 | no | no | 132.630 | +0.11 |
| 960x540 | 960x540 | premul100 | heap | 21.790 | 20.286 | 1.459 | 43.576 | 0.40 | 53.257 | 16.994 | no | no | 43.682 | -0.24 |
| 960x540 | 960x540 | premul25 | mapped | 21.796 | 91.765 | 1.556 | 115.212 | 0.34 | 123.576 | 16.994 | no | no | 114.957 | +0.22 |
| 960x540 | 960x540 | premul25 | heap | 21.796 | 7.310 | 1.425 | 30.598 | 0.56 | 32.935 | 16.994 | no | no | 30.556 | +0.14 |
| 1920x1080 | 1024x600 | opaque | mapped | 25.749 | 121.566 | 1.626 | 148.989 | 0.33 | 160.001 | 16.994 | no | no | 148.979 | +0.01 |
| 1920x1080 | 1024x600 | opaque | heap | 25.719 | 20.890 | 1.618 | 48.317 | 0.78 | 51.644 | 16.994 | no | no | 48.326 | -0.02 |
| 1920x1080 | 1024x600 | premul100 | mapped | 25.760 | 129.489 | 1.582 | 156.889 | 0.40 | 166.591 | 16.994 | no | no | 156.833 | +0.04 |
| 1920x1080 | 1024x600 | premul100 | heap | 25.743 | 23.640 | 1.757 | 51.129 | 0.64 | 55.178 | 16.994 | no | no | 51.038 | +0.18 |
| 1920x1080 | 1024x600 | premul25 | mapped | 25.706 | 108.655 | 1.580 | 136.020 | 0.21 | 140.537 | 16.994 | no | no | 136.142 | -0.09 |
| 1920x1080 | 1024x600 | premul25 | heap | 25.686 | 8.602 | 1.768 | 36.166 | 0.59 | 38.997 | 16.994 | no | no | 35.920 | +0.68 |

Sizes whose median total fits the frame period 16.994 ms (58.843 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Frame period 16.994 ms (the panel at 58.843 Hz). Overlay sizes, as asked, whose median one-frame total fits it
(inferred):

- **mapped** overlay source: 64x64 (all kinds), 256x256 (opaque and premul25 only). By `ns_max` only 64x64 fits.
- **heap** overlay source: 64x64, 256x256 and 1920x120 (clipped to 1024x120), all kinds.

960x540 and 1920x1080 (clipped to 1024x600) fit with neither source.

## Total against the sum of the parts

"separate sum ms" above is `shadow-refresh` + `shadow-blend` + `shadow-copy` (heap: the `shadow-heapsrc-` blend and
copy), each timed by itself in the same logs. Set A: the one-frame total is -0.36 % to +1.85 % from that sum. Set B:
-0.24 % to +2.47 %, except 64x64 premul25 with the heap source, +14.99 % (0.272 against 0.236 ms; that total also has
the largest spread over runs, 12 %). So the three steps cost the same in one iteration as apart, within a few percent
(inferred). The cause of the one outlier is not measured.

For a full frame with the mapped overlay (set A, opaque) the parts are refresh 87 ms, blend 412 ms, copy 5 ms
(observed). That the refresh and the mapped-overlay blend are dominated by reads of an uncached mapping is inferred;
the mapping attribute was not read.

## ns per covered pixel, the two sets side by side

Table 3: one-frame total (refresh, blend, copy) median divided by the blend's covered pixels, ns/px, observed
2026-12-30 (quotients inferred). A is `--output 1920x1080`, B the 1024x600 mode; `shadow-frame` (mapped) and
`shadow-frame-heapsrc` (heap). For premul25 the blend covers a quarter of the rectangle while refresh and copy move
all of `dst`, so divide its figures by 4 for ns per `dst` pixel.

| size asked | kind | A dst | B dst | A mapped | B mapped | A heap | B heap |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 64x64 | 64x64 | 238.4 | 246.5 | 76.0 | 79.1 |
| 64x64 | premul100 | 64x64 | 64x64 | 248.7 | 259.6 | 79.3 | 82.4 |
| 64x64 | premul25 | 64x64 | 64x64 | 876.0 | 893.2 | 227.0 | 265.2 |
| 256x256 | opaque | 256x256 | 256x256 | 250.4 | 248.9 | 83.5 | 83.3 |
| 256x256 | premul100 | 256x256 | 256x256 | 263.4 | 261.6 | 88.6 | 87.4 |
| 256x256 | premul25 | 256x256 | 256x256 | 913.2 | 906.5 | 244.2 | 243.5 |
| 1920x120 | opaque | 1920x120 | 1024x120 | 242.4 | 242.1 | 78.3 | 78.0 |
| 1920x120 | premul100 | 1920x120 | 1024x120 | 256.2 | 255.3 | 82.8 | 82.7 |
| 1920x120 | premul25 | 1920x120 | 1024x120 | 888.4 | 886.7 | 233.3 | 231.7 |
| 960x540 | opaque | 960x540 | 960x540 | 245.4 | 242.9 | 80.9 | 79.9 |
| 960x540 | premul100 | 960x540 | 960x540 | 258.4 | 256.1 | 85.5 | 84.1 |
| 960x540 | premul25 | 960x540 | 960x540 | 896.7 | 889.0 | 239.9 | 236.1 |
| 1920x1080 | opaque | 1920x1080 | 1024x600 | 243.8 | 242.5 | 78.6 | 78.6 |
| 1920x1080 | premul100 | 1920x1080 | 1024x600 | 257.1 | 255.4 | 83.0 | 83.2 |
| 1920x1080 | premul25 | 1920x1080 | 1024x600 | 890.8 | 885.5 | 234.1 | 235.5 |

The per-pixel cost does not depend on the buffer size in any useful way: from 256x256 up, A and B differ by at most about
1.7 % (inferred). The largest difference is 64x64 premul25 with the heap source (the outlier above).

## Against the 2026-12-27 page

Only `shadow`, `shadow-blend` and `shadow-copy` exist on both pages (the other paths are newer, and the 2026-12-27
`blend`, `blend+sync` and `heap` paths were not run here). Same output (1024x600), so set B is compared; 960x540 is
new.

Table 4: shadow and blend parts, 2026-12-27 (6 runs) against 2026-12-30 set B (5 runs), medians in ms.

| case | dst | shadow-blend ms 12-27 | 12-30 | shadow-copy ms 12-27 | 12-30 | shadow ms 12-27 | 12-30 | shadow change % |
|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 64x64 | 0.801 | 0.801 | 0.025 | 0.025 | 0.829 | 0.830 | +0.2 |
| 64x64-premul100 | 64x64 | 0.854 | 0.855 | 0.026 | 0.024 | 0.882 | 0.883 | +0.1 |
| 64x64-premul25 | 64x64 | 0.701 | 0.703 | 0.026 | 0.025 | 0.729 | 0.729 | +0.0 |
| 256x256-opaque | 256x256 | 13.134 | 13.114 | 0.311 | 0.303 | 13.456 | 13.444 | -0.1 |
| 256x256-premul100 | 256x256 | 14.017 | 14.022 | 0.311 | 0.301 | 14.351 | 14.325 | -0.2 |
| 256x256-premul25 | 256x256 | 11.655 | 11.624 | 0.302 | 0.294 | 11.971 | 11.946 | -0.2 |
| 1920x120-opaque | 1024x120 | 24.312 | 24.294 | 0.319 | 0.325 | 24.631 | 24.642 | +0.0 |
| 1920x120-premul100 | 1024x120 | 25.907 | 25.902 | 0.328 | 0.326 | 26.247 | 26.256 | +0.0 |
| 1920x120-premul25 | 1024x120 | 21.752 | 21.748 | 0.316 | 0.347 | 22.090 | 22.100 | +0.0 |
| 1920x1080-opaque | 1024x600 | 121.664 | 121.497 | 1.665 | 1.623 | 123.356 | 123.162 | -0.2 |
| 1920x1080-premul100 | 1024x600 | 129.713 | 129.433 | 1.607 | 1.615 | 131.381 | 131.163 | -0.2 |
| 1920x1080-premul25 | 1024x600 | 108.705 | 108.644 | 1.585 | 1.708 | 110.361 | 110.425 | +0.1 |

`shadow` differs by -0.20 % to +0.16 % (inferred). The `shadow-copy` part, the smallest, moves by up to 10 % on values
under 2 ms or so.

## Aborted first start

The runner was first started as the item asked, with `nohup setsid` over ssh. The ssh call did not return, and ending
it closed the session, which terminated the runner during set A run 2; its exit trap restored the governor
(`RESTORE schedutil ok`). A test `sleep` started with `nohup setsid` was also gone after its ssh session closed, so
on this board that does not detach (observed 2026-12-30). That this also explains the lost run of 2026-12-27 is
inferred. The board's runs were then restarted from zero as a transient systemd unit. Nothing from the first start is
used above; it is kept as [`raw/aborted-*`](precompose-bench-verdin-am62p-2026-12-30/raw/) (its run 1 log is complete,
its run 2 log is empty).

## Not measured

- The dumb-buffer mapping attribute.
- A displayed 1920x1080 frame: none of set A was committed or shown, and the panel is 1024x600.
- Commit to latch, scanout and any presented composed frame.
- Runs with the display demo stopped; another governor or core; hardware performance counters.

## Files

[`precompose-bench-verdin-am62p-2026-12-30/`](precompose-bench-verdin-am62p-2026-12-30/): `bench-a53-full-*` (set A),
`bench-a53-panel-*` (set B), and `raw/` (snapshots, PIN and RESTORE lines, state file, frequency and temperature
samples, run times, stderr, demo load samples, Torizon checks with the boot id removed, runner).

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
