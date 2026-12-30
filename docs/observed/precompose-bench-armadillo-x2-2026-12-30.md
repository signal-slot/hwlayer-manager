# precompose-bench on the Armadillo-X2: one whole pre-composed frame (shadow-frame) under performance, observed 2026-12-30

`drm-harness precompose-bench --soc fsl,imx8mp` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3): 6 runs of
`shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc` under the `performance` governor. The
`shadow-frame` paths time one whole frame per iteration: refresh of the overlay's rectangle from a mapped, unblended
base into a heap shadow, blend into the shadow, copy back to a mapped dumb buffer. Plan #504, item `bench-x2`. Earlier
pages, not modified: [`precompose-bench-armadillo-x2-2026-12-29.md`](precompose-bench-armadillo-x2-2026-12-29.md) and
[`precompose-bench-armadillo-x2-2026-12-27.md`](precompose-bench-armadillo-x2-2026-12-27.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **observed 2026-12-27** / **observed 2026-12-29**
(read from the earlier pages' logs), **read from source**, **inferred** (computed or concluded here), **not measured**.
Board identifiers (host name, addresses, serial numbers, UART path) are not written here.

A CPU blend is not hardware composition. This is a non-milestone timing of a CPU blend on dumb buffers: nothing was
committed or shown, and it never counts toward M1, M2 or M3.

## Result

- **Frame period 16.667 ms** (inferred from 60.000 Hz, the rate of the active mode 1920x1080 on the HDMI connector,
  observed 2026-12-30).
- **Mapped overlay source:** the median `shadow-frame` total fits the frame period for 64x64 and 256x256 (all three
  kinds). It does not fit for 1920x120, 960x540 or 1920x1080.
- **Heap overlay source:** the median `shadow-frame-heapsrc` total fits for 64x64, 256x256 and 1920x120 (all three
  kinds). It does not fit for 960x540 or 1920x1080.
- For every size that fits by median, the largest single iteration (`ns_max` over all runs) fits too. (inferred)
- The fit is for the CPU work alone. Commit, wait for latch and anything else the frame needs are not in it, so it is
  not a claim that a frame can be presented at 60 Hz. (inferred)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `fae5db94c646`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `65adaded88295a6d54cc5205bdba892c0933093adf28a14c7095edddd89d96bd`, equal on host and board, as are the conditions script and the `probe` example ([`binaries.sha256`](precompose-bench-armadillo-x2-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-armadillo-x2-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory under `/root` (not `/tmp`); removed at the end | observed 2026-12-30 |
| Board / kernel | Armadillo-X2, `Linux 6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1 fsl,imx8mp`; 4 CPUs, one cpufreq policy (policy0 = cpu0-3), 1200000-1600000 kHz; not rebooted | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`imx-drm`); `card0` is the GPU (`galcore`), not used. CRTC active at 1920x1080 @ 60.000 Hz on HDMI, output XR24 1920x1080 ([`raw/probe.txt`](precompose-bench-armadillo-x2-2026-12-30/raw/probe.txt), [`raw/probe-raw.txt`](precompose-bench-armadillo-x2-2026-12-30/raw/probe-raw.txt); `probe` reads only, run after the bench) | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans just before and after the runs ([`raw/drm-clients-before.txt`](precompose-bench-armadillo-x2-2026-12-30/raw/drm-clients-before.txt), [`raw/drm-clients-after.txt`](precompose-bench-armadillo-x2-2026-12-30/raw/drm-clients-after.txt), both empty). The CRTC stayed scanning out a framebuffer on its primary plane (the kernel's `imx-drmdrmfb` console by `/sys/class/graphics/fb0/name`; that this is the framebuffer on the plane is inferred). Nothing was stopped | observed 2026-12-30 |
| Commands | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc > run-N.log`, N = 1..6 (225 `BENCH` lines per log), 100 iterations (default) | observed 2026-12-30 |
| CPU pinning | **none**: the board has no `taskset` (also not a busybox applet here); nothing installed. Unpinned on the four A53 cores | observed 2026-12-30 |
| Runs | 04:44:14 to 05:22:05 UTC, about 6.3 min each, started detached (`nohup setsid`); all 6 exit 0, every `.err` file empty ([`raw/runs-times.txt`](precompose-bench-armadillo-x2-2026-12-30/raw/runs-times.txt)) | observed 2026-12-30 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)) | not measured |

### Governor, clock and temperature

`precompose-board-conditions.sh` snapshots and a sample every 0.5 s during the runs
([`raw/sample.txt`](precompose-bench-armadillo-x2-2026-12-30/raw/sample.txt), 4479 samples). Temperatures are `soc-thermal` / `cpu-thermal` in °C.

| Moment (UTC) | governor | clock kHz | temperature soc / cpu °C | Tag |
| --- | --- | --- | --- | --- |
| Before (04:44:12; `raw/snap-before.txt`) | ondemand | 1200000 | 52 / 53 | observed 2026-12-30 |
| PIN line (`raw/pin.txt`) | `PIN performance` | | | observed 2026-12-30 |
| At the start of run 1 (`raw/snap-start.txt`) | performance | 1600000 | 52 / 53 | observed 2026-12-30 |
| During the runs (samples) | performance | 1600000 in all 4479 samples | 52-55 / 53-58 | observed 2026-12-30 |
| End, before restore (05:22:05; `raw/snap-end.txt`) | performance | 1600000 | 55 / 57 | observed 2026-12-30 |
| RESTORE line (`raw/restore.txt`) | `RESTORE ondemand ok` | | | observed 2026-12-30 |
| After (05:22:06; `raw/snap-after.txt`) | **ondemand** (as found) | 1600000 | 55 / 58 | observed 2026-12-30 |

## One-frame fit

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 run-1.log ... run-6.log`
([`frame-fit.md`](precompose-bench-armadillo-x2-2026-12-30/frame-fit.md), exit 0):

Table: precompose-bench one-frame path (refresh, blend, copy) over 6 runs, observed 2026-12-30T04:44:14Z to 2026-12-30T05:15:46Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.116 | 0.538 | 0.004 | 0.658 | 0.09 | 0.755 | 16.667 | yes | yes | 0.657 | +0.10 |
| 64x64 | 64x64 | opaque | heap | 0.116 | 0.115 | 0.005 | 0.236 | 0.21 | 0.321 | 16.667 | yes | yes | 0.235 | +0.32 |
| 64x64 | 64x64 | premul100 | mapped | 0.116 | 0.577 | 0.004 | 0.697 | 0.05 | 0.986 | 16.667 | yes | yes | 0.696 | +0.13 |
| 64x64 | 64x64 | premul100 | heap | 0.116 | 0.127 | 0.005 | 0.248 | 0.15 | 0.318 | 16.667 | yes | yes | 0.247 | +0.18 |
| 64x64 | 64x64 | premul25 | mapped | 0.115 | 0.474 | 0.004 | 0.594 | 0.06 | 0.710 | 16.667 | yes | yes | 0.594 | +0.03 |
| 64x64 | 64x64 | premul25 | heap | 0.116 | 0.047 | 0.005 | 0.168 | 0.22 | 0.230 | 16.667 | yes | yes | 0.168 | +0.34 |
| 256x256 | 256x256 | opaque | mapped | 1.770 | 8.657 | 0.104 | 10.537 | 0.54 | 12.016 | 16.667 | yes | yes | 10.519 | +0.17 |
| 256x256 | 256x256 | opaque | heap | 1.771 | 1.919 | 0.097 | 3.791 | 0.75 | 4.637 | 16.667 | yes | yes | 3.755 | +0.97 |
| 256x256 | 256x256 | premul100 | mapped | 1.770 | 9.230 | 0.108 | 11.115 | 0.33 | 12.110 | 16.667 | yes | yes | 11.084 | +0.28 |
| 256x256 | 256x256 | premul100 | heap | 1.769 | 2.113 | 0.125 | 4.022 | 0.91 | 4.688 | 16.667 | yes | yes | 3.978 | +1.12 |
| 256x256 | 256x256 | premul25 | mapped | 1.769 | 7.596 | 0.109 | 9.486 | 0.42 | 10.268 | 16.667 | yes | yes | 9.456 | +0.31 |
| 256x256 | 256x256 | premul25 | heap | 1.781 | 0.751 | 0.128 | 2.663 | 1.37 | 3.087 | 16.667 | yes | yes | 2.617 | +1.76 |
| 1920x120 | 1920x120 | opaque | mapped | 6.333 | 30.670 | 0.579 | 37.595 | 0.36 | 38.372 | 16.667 | no | no | 37.700 | -0.28 |
| 1920x120 | 1920x120 | opaque | heap | 6.373 | 6.624 | 0.500 | 13.499 | 0.42 | 14.082 | 16.667 | yes | yes | 13.682 | -1.34 |
| 1920x120 | 1920x120 | premul100 | mapped | 6.344 | 32.690 | 0.587 | 39.609 | 0.31 | 41.143 | 16.667 | no | no | 39.675 | -0.17 |
| 1920x120 | 1920x120 | premul100 | heap | 6.355 | 7.576 | 0.500 | 14.453 | 0.51 | 14.849 | 16.667 | yes | yes | 14.406 | +0.33 |
| 1920x120 | 1920x120 | premul25 | mapped | 6.350 | 26.752 | 0.441 | 33.575 | 0.49 | 34.284 | 16.667 | no | no | 33.612 | -0.11 |
| 1920x120 | 1920x120 | premul25 | heap | 6.360 | 2.805 | 0.339 | 9.527 | 1.74 | 10.045 | 16.667 | yes | yes | 9.583 | -0.58 |
| 960x540 | 960x540 | opaque | mapped | 14.683 | 69.044 | 1.296 | 85.068 | 0.87 | 86.103 | 16.667 | no | no | 84.964 | +0.12 |
| 960x540 | 960x540 | opaque | heap | 14.674 | 15.024 | 1.228 | 30.961 | 2.16 | 32.020 | 16.667 | no | no | 30.967 | -0.02 |
| 960x540 | 960x540 | premul100 | mapped | 14.636 | 73.615 | 1.237 | 89.568 | 0.89 | 90.976 | 16.667 | no | no | 89.389 | +0.20 |
| 960x540 | 960x540 | premul100 | heap | 14.654 | 16.937 | 1.151 | 32.768 | 2.25 | 33.967 | 16.667 | no | no | 32.599 | +0.52 |
| 960x540 | 960x540 | premul25 | mapped | 14.629 | 60.198 | 1.181 | 76.068 | 1.04 | 77.695 | 16.667 | no | no | 75.907 | +0.21 |
| 960x540 | 960x540 | premul25 | heap | 14.620 | 6.273 | 1.127 | 22.055 | 3.46 | 23.528 | 16.667 | no | no | 21.879 | +0.81 |
| 1920x1080 | 1920x1080 | opaque | mapped | 59.018 | 276.124 | 3.502 | 338.742 | 0.82 | 342.673 | 16.667 | no | no | 338.458 | +0.08 |
| 1920x1080 | 1920x1080 | opaque | heap | 58.926 | 59.569 | 3.400 | 122.042 | 1.67 | 126.522 | 16.667 | no | no | 122.297 | -0.21 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 58.723 | 294.067 | 3.506 | 356.339 | 0.95 | 360.329 | 16.667 | no | no | 356.514 | -0.05 |
| 1920x1080 | 1920x1080 | premul100 | heap | 59.015 | 66.392 | 3.453 | 129.041 | 1.81 | 131.384 | 16.667 | no | no | 128.567 | +0.37 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 58.654 | 240.705 | 3.884 | 303.356 | 0.75 | 307.103 | 16.667 | no | no | 303.531 | -0.06 |
| 1920x1080 | 1920x1080 | premul25 | heap | 58.842 | 24.241 | 3.465 | 86.617 | 2.82 | 91.065 | 16.667 | no | no | 86.418 | +0.23 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120. (inferred)

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Total against the separately measured parts

The `separate sum` column is `shadow-refresh` + blend + copy medians from the `shadow` (mapped) or `shadow-heapsrc` (heap)
lines of the same logs. The one-frame total agrees with it: the difference is -1.34 % to +1.76 % over all 30 rows
(inferred). In the mapped-source rows it is within 0.31 %; the larger differences are in heap-source rows, where the
totals' run-to-run spread is also larger (up to 3.46 %). No direction is claimed. The parts differ in one respect:
`shadow` blends over its own earlier result and `shadow-refresh` reads the base buffer the other paths write, while the
one-frame path blends over a freshly refreshed rectangle and reads a separate unblended buffer (read from source:
[`precompose-bench-summary-README.md`](../../scripts/precompose-bench-summary-README.md)).

What the parts say (medians from the one-frame fit table, observed 2026-12-30; the reading is inferred):

- With the mapped overlay the blend is most of the frame for 1920x1080 opaque (inferred): blend 276.1 of 338.7 ms (observed 2026-12-30).
- With the heap overlay the same frame is 122.0 ms (observed 2026-12-30): 58.9 ms refresh (observed 2026-12-30),
  59.6 ms blend (observed 2026-12-30), 3.4 ms copy (observed 2026-12-30).
- The refresh of the full frame alone, 58.7 to 59.0 ms (observed 2026-12-30), is about 3.5 frame periods (inferred), so
  neither overlay source brings the full-rectangle one-frame path near the 16.667 ms frame period (inferred). A
  full-frame `premul25` blend covers a quarter of the pixels, but refresh and copy still move the whole rectangle
  (read from source).

## Comparison with earlier pages

The paths below are on earlier pages; `shadow-frame` and `shadow-frame-heapsrc` and the 960x540 size are not. New: median
of 6 runs, `performance`, 2026-12-30. 27: 5 runs, `performance`, 2026-12-27. 29: 6 runs, `ondemand`, 2026-12-29. All
unpinned. The harness binary differs from the one of those two pages (it has the new paths).

Table 2: CPU blend, `shadow`, `shadow-heapsrc` and `shadow-refresh` in ms, this session against 2026-12-27 and 2026-12-29; observed 2026-12-30, 2026-12-27 and 2026-12-29.

| case | shadow new | shadow 27 | shadow 29 | shadow-heapsrc new | shadow-heapsrc 27 | shadow-heapsrc 29 | shadow-refresh new | shadow-refresh 27 | shadow-refresh 29 |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 opaque | 0.542 | 0.542 | 0.542 | 0.120 | 0.120 | 0.120 | 0.115 | 0.115 | 0.115 |
| 64x64 premul100 | 0.581 | 0.581 | 0.580 | 0.132 | 0.133 | 0.133 | 0.115 | 0.115 | 0.115 |
| 64x64 premul25 | 0.479 | 0.479 | 0.478 | 0.053 | 0.053 | 0.053 | 0.115 | 0.115 | 0.115 |
| 256x256 opaque | 8.763 | 8.745 | 8.807 | 1.995 | 1.968 | 1.990 | 1.760 | 1.762 | 1.762 |
| 256x256 premul100 | 9.327 | 9.310 | 9.383 | 2.226 | 2.218 | 2.223 | 1.758 | 1.764 | 1.763 |
| 256x256 premul25 | 7.697 | 7.690 | 7.709 | 0.860 | 0.859 | 0.867 | 1.758 | 1.762 | 1.755 |
| 1920x120 opaque | 31.106 | 31.083 | 31.132 | 7.126 | 7.104 | 7.117 | 6.569 | 6.497 | 6.597 |
| 1920x120 premul100 | 33.086 | 33.060 | 33.116 | 7.834 | 7.812 | 7.819 | 6.571 | 6.593 | 6.587 |
| 1920x120 premul25 | 27.037 | 27.040 | 27.069 | 3.023 | 3.048 | 3.021 | 6.567 | 6.607 | 6.574 |
| 1920x1080 opaque | 279.605 | 279.704 | 279.656 | 63.415 | 62.962 | 63.749 | 58.927 | 59.562 | 59.269 |
| 1920x1080 premul100 | 297.583 | 298.253 | 297.342 | 69.606 | 69.992 | 69.969 | 58.967 | 59.634 | 59.429 |
| 1920x1080 premul25 | 244.539 | 244.032 | 244.278 | 27.400 | 27.551 | 28.066 | 59.049 | 59.550 | 59.338 |

For these three paths the new medians are 0.976 to 1.014 of the earlier ones in all 12 cases against both sessions
(inferred). The small copy parts (`shadow-copy`, `shadow-heapsrc-copy`) differ more, 0.71 to 1.12, and have large
relative spreads (inferred). The 2026-12-27 `blend+sync` and `heap` paths were not run here.

## Verbatim lines

The 1920x1080 opaque one-frame lines of run 1 (observed 2026-12-30):

```
BENCH case=1920x1080-opaque-shadow-frame-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-refresh ns_min=58573691 ns_median=58940822 ns_max=59525704
BENCH case=1920x1080-opaque-shadow-frame-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-blend ns_min=275385714 ns_median=275794595 ns_max=276442853
BENCH case=1920x1080-opaque-shadow-frame-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-copy ns_min=3477423 ns_median=3637800 ns_max=3885179
BENCH case=1920x1080-opaque-shadow-frame dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame ns_min=337729583 ns_median=338577595 ns_max=339095727
BENCH case=1920x1080-opaque-shadow-frame-heapsrc-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc-refresh ns_min=59648206 ns_median=60006586 ns_max=61856487
BENCH case=1920x1080-opaque-shadow-frame-heapsrc-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc-blend ns_min=59481330 ns_median=59577455 ns_max=59699457
BENCH case=1920x1080-opaque-shadow-frame-heapsrc-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc-copy ns_min=4060056 ns_median=4119432 ns_max=5659704
BENCH case=1920x1080-opaque-shadow-frame-heapsrc dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc ns_min=123325719 ns_median=123716850 ns_max=125717252
```

## Not measured

- The dumb-buffer mapping attribute (not measured), hardware counters and cache behaviour.
- Display: nothing was committed or shown; no picture was judged.
- Commit to latch, and any presented composed frame.
- A run pinned to one core (no `taskset`), and these paths under `ondemand`.
- `blend`, `blend+sync` and `heap` in this session, so the ratio columns of the runs table below read `n/a`.
- Refreshing only what other writers changed, instead of the whole overlay rectangle.

A CPU blend is not hardware composition: it is non-milestone and never counts toward M1, M2 or M3.

## Left as found

Governor restored and read back (`ondemand`); the bench and the sampler ended (no process of this session left); the
temporary directories removed; no package installed, no module loaded, no reboot, no boot, udev or DRM setting changed.

## Logs and runs table

Logs `run-1.log` to `run-6.log` in [`precompose-bench-armadillo-x2-2026-12-30/`](precompose-bench-armadillo-x2-2026-12-30/), each with a `run-N-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all exit 0:
`Verdict: OK, 225 cases parsed from a well-formed v1 log; timings only, not a display result.`).
Below is the whole output of `python3 -I scripts/precompose-bench-runs.py run-1.log ... run-6.log`
([`runs.md`](precompose-bench-armadillo-x2-2026-12-30/runs.md), exit 0).

Table: precompose-bench over 6 runs, observed 2026-12-30T04:44:14Z to 2026-12-30T05:15:46Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 6 | 0.538 | 0.538-0.538 | 0.02 | 131.38 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 6 | 0.004 | 0.004-0.004 | 3.12 | 0.98 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 6 | 0.542 | 0.542-0.542 | 0.05 | 132.37 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 6 | 0.115 | 0.114-0.115 | 0.44 | 28.03 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 6 | 0.005 | 0.005-0.005 | 7.59 | 1.21 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 6 | 0.120 | 0.119-0.120 | 0.73 | 29.24 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 6 | 0.115 | 0.115-0.115 | 0.11 | 28.14 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 6 | 0.116 | 0.116-0.116 | 0.11 | 28.20 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 6 | 0.538 | 0.538-0.539 | 0.07 | 131.41 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 6 | 0.004 | 0.004-0.004 | 5.71 | 1.07 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 6 | 0.658 | 0.658-0.659 | 0.09 | 160.65 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 6 | 0.116 | 0.116-0.116 | 0.11 | 28.20 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 6 | 0.115 | 0.115-0.115 | 0.22 | 28.02 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 6 | 0.005 | 0.005-0.005 | 4.65 | 1.31 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 6 | 0.236 | 0.236-0.236 | 0.21 | 57.56 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 6 | 0.576 | 0.576-0.577 | 0.04 | 140.72 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 6 | 0.004 | 0.004-0.004 | 6.06 | 1.01 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 6 | 0.581 | 0.580-0.581 | 0.06 | 141.74 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 6 | 0.127 | 0.127-0.127 | 0.39 | 30.96 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 6 | 0.005 | 0.005-0.005 | 4.76 | 1.28 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 6 | 0.132 | 0.132-0.132 | 0.47 | 32.24 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 6 | 0.115 | 0.115-0.119 | 3.47 | 28.14 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 6 | 0.116 | 0.115-0.116 | 0.22 | 28.20 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 6 | 0.577 | 0.576-0.577 | 0.07 | 140.75 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 6 | 0.004 | 0.004-0.005 | 5.71 | 1.07 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 6 | 0.697 | 0.696-0.697 | 0.05 | 170.08 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 6 | 0.116 | 0.116-0.116 | 0.11 | 28.20 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 6 | 0.127 | 0.127-0.127 | 0.10 | 30.99 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 6 | 0.005 | 0.005-0.005 | 0.00 | 1.28 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 6 | 0.248 | 0.248-0.248 | 0.15 | 60.49 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 6 | 0.474 | 0.474-0.475 | 0.03 | 463.32 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 6 | 0.004 | 0.004-0.004 | 2.94 | 4.15 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 6 | 0.479 | 0.478-0.479 | 0.05 | 467.41 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 6 | 0.048 | 0.048-0.048 | 0.26 | 46.39 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 6 | 0.005 | 0.005-0.005 | 2.53 | 4.82 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 6 | 0.053 | 0.052-0.053 | 0.24 | 51.27 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 6 | 0.115 | 0.115-0.115 | 0.11 | 28.14 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 6 | 0.115 | 0.115-0.115 | 0.00 | 112.67 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 6 | 0.474 | 0.474-0.475 | 0.03 | 463.26 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 6 | 0.004 | 0.004-0.004 | 2.94 | 4.15 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 6 | 0.594 | 0.594-0.594 | 0.06 | 580.21 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 6 | 0.116 | 0.115-0.116 | 0.22 | 112.79 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 6 | 0.047 | 0.047-0.047 | 0.00 | 46.27 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 6 | 0.005 | 0.005-0.005 | 2.38 | 5.13 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 6 | 0.168 | 0.168-0.168 | 0.22 | 164.31 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 6 | 8.657 | 8.639-8.665 | 0.30 | 132.09 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 6 | 0.102 | 0.091-0.121 | 29.67 | 1.56 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 6 | 8.763 | 8.726-8.781 | 0.62 | 133.72 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 6 | 1.917 | 1.908-1.919 | 0.57 | 29.26 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 6 | 0.077 | 0.073-0.089 | 21.63 | 1.17 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 6 | 1.995 | 1.988-2.006 | 0.90 | 30.44 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 6 | 1.760 | 1.758-1.765 | 0.40 | 26.86 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 6 | 1.770 | 1.767-1.771 | 0.19 | 27.00 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 6 | 8.657 | 8.648-8.672 | 0.28 | 132.10 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 6 | 0.104 | 0.097-0.127 | 28.78 | 1.59 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 6 | 10.537 | 10.517-10.575 | 0.54 | 160.79 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 6 | 1.771 | 1.770-1.775 | 0.26 | 27.03 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 6 | 1.919 | 1.916-1.922 | 0.32 | 29.28 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 6 | 0.097 | 0.093-0.107 | 15.16 | 1.47 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 6 | 3.791 | 3.783-3.811 | 0.75 | 57.85 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 6 | 9.226 | 9.200-9.233 | 0.36 | 140.77 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 6 | 0.100 | 0.082-0.122 | 39.95 | 1.52 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 6 | 9.327 | 9.277-9.354 | 0.83 | 142.32 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 6 | 2.073 | 2.071-2.084 | 0.66 | 31.63 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 6 | 0.146 | 0.138-0.158 | 13.75 | 2.23 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 6 | 2.226 | 2.213-2.242 | 1.29 | 33.96 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 6 | 1.758 | 1.757-1.764 | 0.38 | 26.83 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 6 | 1.770 | 1.767-1.774 | 0.40 | 27.00 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 6 | 9.230 | 9.224-9.242 | 0.20 | 140.84 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 6 | 0.108 | 0.104-0.125 | 19.65 | 1.65 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 6 | 11.115 | 11.107-11.144 | 0.33 | 169.60 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 6 | 1.769 | 1.761-1.792 | 1.77 | 27.00 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 6 | 2.113 | 2.108-2.128 | 0.94 | 32.24 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 6 | 0.125 | 0.120-0.133 | 10.93 | 1.90 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 6 | 4.022 | 4.000-4.036 | 0.91 | 61.37 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 6 | 7.583 | 7.577-7.585 | 0.11 | 462.81 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 6 | 0.115 | 0.097-0.124 | 23.68 | 7.02 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 6 | 7.697 | 7.673-7.709 | 0.47 | 469.80 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 6 | 0.729 | 0.728-0.730 | 0.26 | 44.51 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 6 | 0.129 | 0.124-0.133 | 6.58 | 7.89 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 6 | 0.860 | 0.854-0.864 | 1.15 | 52.48 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 6 | 1.758 | 1.758-1.763 | 0.31 | 26.83 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 6 | 1.769 | 1.766-1.771 | 0.27 | 107.95 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 6 | 7.596 | 7.588-7.599 | 0.14 | 463.60 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 6 | 0.109 | 0.102-0.126 | 22.24 | 6.62 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 6 | 9.486 | 9.462-9.502 | 0.42 | 578.96 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 6 | 1.781 | 1.770-1.790 | 1.12 | 108.73 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 6 | 0.751 | 0.743-0.762 | 2.46 | 45.83 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 6 | 0.128 | 0.120-0.133 | 9.96 | 7.81 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 6 | 2.663 | 2.656-2.693 | 1.37 | 162.54 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 6 | 30.548 | 30.476-30.574 | 0.32 | 132.59 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 6 | 0.584 | 0.539-0.624 | 14.71 | 2.53 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 6 | 31.106 | 31.053-31.167 | 0.37 | 135.01 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 6 | 6.604 | 6.599-6.615 | 0.24 | 28.66 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 6 | 0.510 | 0.489-0.540 | 10.00 | 2.21 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 6 | 7.126 | 7.101-7.142 | 0.58 | 30.93 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 6 | 6.569 | 6.502-6.637 | 2.06 | 28.51 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 6 | 6.333 | 6.269-6.370 | 1.60 | 27.49 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 6 | 30.670 | 30.637-30.745 | 0.35 | 133.12 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 6 | 0.579 | 0.536-0.626 | 15.49 | 2.51 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 6 | 37.595 | 37.559-37.695 | 0.36 | 163.17 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 6 | 6.373 | 6.343-6.401 | 0.91 | 27.66 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 6 | 6.624 | 6.603-6.634 | 0.46 | 28.75 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 6 | 0.500 | 0.476-0.525 | 9.85 | 2.17 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 6 | 13.499 | 13.477-13.533 | 0.42 | 58.59 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 6 | 32.518 | 32.462-32.558 | 0.30 | 141.14 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 6 | 0.586 | 0.544-0.613 | 11.88 | 2.54 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 6 | 33.086 | 33.015-33.140 | 0.38 | 143.60 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 6 | 7.330 | 7.323-7.335 | 0.17 | 31.81 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 6 | 0.506 | 0.476-0.524 | 9.57 | 2.19 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 6 | 7.834 | 7.803-7.853 | 0.63 | 34.00 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 6 | 6.571 | 6.512-6.631 | 1.82 | 28.52 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 6 | 6.344 | 6.276-6.356 | 1.26 | 27.53 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 6 | 32.690 | 32.635-32.767 | 0.40 | 141.88 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 6 | 0.587 | 0.538-0.619 | 13.70 | 2.55 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 6 | 39.609 | 39.575-39.698 | 0.31 | 171.91 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 6 | 6.355 | 6.332-6.437 | 1.65 | 27.58 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 6 | 7.576 | 7.560-7.611 | 0.68 | 32.88 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 6 | 0.500 | 0.471-0.531 | 12.03 | 2.17 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 6 | 14.453 | 14.439-14.512 | 0.51 | 62.73 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 6 | 26.664 | 26.647-26.685 | 0.14 | 462.91 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 6 | 0.381 | 0.339-0.391 | 13.84 | 6.62 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 6 | 27.037 | 27.008-27.094 | 0.32 | 469.39 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 6 | 2.674 | 2.670-2.684 | 0.54 | 46.43 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 6 | 0.342 | 0.322-0.379 | 16.61 | 5.93 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 6 | 3.023 | 3.001-3.052 | 1.70 | 52.49 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 6 | 6.567 | 6.511-6.657 | 2.23 | 28.50 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 6 | 6.350 | 6.287-6.387 | 1.57 | 110.25 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 6 | 26.752 | 26.711-26.800 | 0.33 | 464.44 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 6 | 0.441 | 0.398-0.477 | 17.93 | 7.65 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 6 | 33.575 | 33.495-33.658 | 0.49 | 582.90 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 6 | 6.360 | 6.337-6.428 | 1.42 | 110.42 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 6 | 2.805 | 2.801-2.810 | 0.34 | 48.69 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 6 | 0.339 | 0.326-0.388 | 18.42 | 5.88 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 6 | 9.527 | 9.484-9.649 | 1.74 | 165.40 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 6 | 68.919 | 68.908-69.020 | 0.16 | 132.95 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 6 | 1.307 | 1.251-1.430 | 13.69 | 2.52 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 6 | 70.252 | 70.158-70.433 | 0.39 | 135.52 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 15.065 | 15.037-15.072 | 0.23 | 29.06 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 1.164 | 1.126-1.277 | 12.99 | 2.25 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 16.235 | 16.188-16.356 | 1.03 | 31.32 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 6 | 14.738 | 14.678-14.787 | 0.73 | 28.43 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 14.683 | 14.519-14.927 | 2.77 | 28.32 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 69.044 | 69.016-69.191 | 0.25 | 133.19 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 1.296 | 1.231-1.421 | 14.68 | 2.50 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 6 | 85.068 | 84.801-85.538 | 0.87 | 164.10 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 14.674 | 14.509-14.940 | 2.94 | 28.31 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 15.024 | 15.020-15.063 | 0.28 | 28.98 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 1.228 | 1.177-1.369 | 15.63 | 2.37 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 30.961 | 30.706-31.375 | 2.16 | 59.73 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 6 | 73.459 | 73.454-73.601 | 0.20 | 141.70 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 6 | 1.221 | 1.170-1.343 | 14.18 | 2.36 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 6 | 74.714 | 74.629-74.933 | 0.41 | 144.13 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 16.717 | 16.699-16.745 | 0.28 | 32.25 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 1.172 | 1.143-1.312 | 14.38 | 2.26 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 17.919 | 17.858-18.050 | 1.07 | 34.57 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 6 | 14.709 | 14.694-14.782 | 0.60 | 28.37 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 14.636 | 14.484-14.990 | 3.46 | 28.23 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 73.615 | 73.598-73.743 | 0.20 | 142.00 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 1.237 | 1.205-1.387 | 14.69 | 2.39 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 6 | 89.568 | 89.305-90.101 | 0.89 | 172.78 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 14.654 | 14.495-15.026 | 3.62 | 28.27 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 16.937 | 16.924-16.952 | 0.17 | 32.67 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 1.151 | 1.124-1.301 | 15.37 | 2.22 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 32.768 | 32.568-33.306 | 2.25 | 63.21 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 6 | 60.067 | 60.055-60.167 | 0.19 | 463.48 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 6 | 1.176 | 1.142-1.310 | 14.25 | 9.07 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 6 | 61.290 | 61.212-61.462 | 0.41 | 472.92 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 6 | 6.086 | 6.081-6.099 | 0.29 | 46.96 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 6 | 1.128 | 1.103-1.281 | 15.76 | 8.71 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 6 | 7.228 | 7.194-7.376 | 2.52 | 55.77 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 6 | 14.664 | 14.654-14.827 | 1.18 | 28.29 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 6 | 14.629 | 14.494-15.046 | 3.77 | 112.88 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 6 | 60.198 | 60.195-60.284 | 0.15 | 464.49 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 6 | 1.181 | 1.155-1.326 | 14.51 | 9.11 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 6 | 76.068 | 75.850-76.639 | 1.04 | 586.94 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 6 | 14.620 | 14.510-15.055 | 3.73 | 112.81 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 6 | 6.273 | 6.269-6.285 | 0.26 | 48.40 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 6 | 1.127 | 1.097-1.282 | 16.45 | 8.69 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 6 | 22.055 | 21.894-22.656 | 3.46 | 170.18 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 6 | 276.047 | 275.717-277.030 | 0.48 | 133.12 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 6 | 3.483 | 3.456-3.587 | 3.77 | 1.68 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 6 | 279.605 | 279.183-280.527 | 0.48 | 134.84 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 6 | 59.564 | 59.501-59.689 | 0.32 | 28.72 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 6 | 3.806 | 3.730-4.593 | 22.68 | 1.84 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 6 | 63.415 | 63.259-64.168 | 1.43 | 30.58 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 6 | 58.927 | 58.734-60.159 | 2.42 | 28.42 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 6 | 59.018 | 58.669-60.136 | 2.49 | 28.46 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 6 | 276.124 | 275.795-277.242 | 0.52 | 133.16 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 6 | 3.502 | 3.470-3.638 | 4.80 | 1.69 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 6 | 338.742 | 338.121-340.888 | 0.82 | 163.36 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 6 | 58.926 | 58.799-60.133 | 2.26 | 28.42 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 6 | 59.569 | 59.511-59.740 | 0.38 | 28.73 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 6 | 3.400 | 3.347-4.119 | 22.72 | 1.64 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 6 | 122.042 | 121.674-123.717 | 1.67 | 58.86 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 6 | 294.044 | 293.711-295.253 | 0.52 | 141.80 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 6 | 3.503 | 3.467-3.601 | 3.83 | 1.69 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 6 | 297.583 | 297.202-298.787 | 0.53 | 143.51 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 6 | 66.142 | 66.096-66.325 | 0.35 | 31.90 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 6 | 3.458 | 3.379-4.207 | 23.95 | 1.67 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 6 | 69.606 | 69.489-70.373 | 1.27 | 33.57 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 6 | 58.967 | 58.815-60.402 | 2.69 | 28.44 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 6 | 58.723 | 58.522-60.082 | 2.66 | 28.32 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 6 | 294.067 | 293.835-295.535 | 0.58 | 141.81 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 6 | 3.506 | 3.481-3.631 | 4.29 | 1.69 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 6 | 356.339 | 355.790-359.180 | 0.95 | 171.85 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 6 | 59.015 | 58.621-60.443 | 3.09 | 28.46 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 6 | 66.392 | 66.346-66.547 | 0.30 | 32.02 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 6 | 3.453 | 3.368-4.197 | 24.00 | 1.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 6 | 129.041 | 128.417-130.758 | 1.81 | 62.23 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 6 | 240.622 | 240.345-240.884 | 0.22 | 464.16 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 6 | 3.860 | 3.839-3.993 | 3.98 | 7.45 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 6 | 244.539 | 244.215-244.781 | 0.23 | 471.72 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 6 | 23.971 | 23.948-24.035 | 0.36 | 46.24 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 6 | 3.398 | 3.345-4.309 | 28.35 | 6.55 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 6 | 27.400 | 27.314-28.277 | 3.52 | 52.85 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 6 | 59.049 | 58.917-60.484 | 2.65 | 28.48 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 6 | 58.654 | 58.576-60.451 | 3.20 | 113.14 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 6 | 240.705 | 240.503-241.046 | 0.23 | 464.32 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 6 | 3.884 | 3.854-4.004 | 3.85 | 7.49 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 6 | 303.356 | 303.172-305.462 | 0.75 | 585.18 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 6 | 58.842 | 58.502-60.188 | 2.86 | 113.51 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 6 | 24.241 | 24.231-24.334 | 0.42 | 46.76 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 6 | 3.465 | 3.324-4.207 | 25.49 | 6.68 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 6 | 86.617 | 86.178-88.622 | 2.82 | 167.09 | n/a | n/a |

Verdict: OK, 6 runs, 225 cases
