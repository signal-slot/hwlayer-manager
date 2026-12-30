# precompose-bench on the Armadillo-X2: the largest overlay that fits one frame, and the ondemand governor, observed 2026-12-30

`drm-harness precompose-bench --soc fsl,imx8mp` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3), sizes
384x216, 512x288, 640x360, 800x450 and 960x540. Set A: 5 runs under `performance` with `blend+sync`, `shadow-frame` and
`shadow-frame-heapsrc`. Set B: 5 runs under the governor as found (`ondemand`) with the two one-frame paths. Plan #504,
item `bounds-x2`. It narrows the gaps left by
[`precompose-bench-armadillo-x2-2026-12-30.md`](precompose-bench-armadillo-x2-2026-12-30.md), which is not modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**. Board identifiers are not written here.

This is CPU time only. Nothing was displayed, and commit and latch are not included. A CPU blend is
not hardware composition: this is a non-milestone timing on dumb buffers and it never counts toward M1, M2 or M3.

Corrected 2026-12-30: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Largest size that fits

Frame period 16.667 ms (inferred from the 60.000 Hz of the active mode 1920x1080, observed 2026-12-30). "Fits" means
the time is at most that period (inferred). Set A, `performance`:

| kind | source (path) | largest fit by median | smallest not fitting by median | largest fit by ns_max | smallest not fitting by ns_max |
| --- | --- | --- | --- | --- | --- |
| opaque | mapped (`shadow-frame`) | 384x216 | 512x288 | 384x216 | 512x288 |
| opaque | heap (`shadow-frame-heapsrc`) | 640x360 | 800x450 | 640x360 | 800x450 |
| premul100 | mapped (`shadow-frame`) | 384x216 | 512x288 | 384x216 | 512x288 |
| premul100 | heap (`shadow-frame-heapsrc`) | 640x360 | 800x450 | 640x360 | 800x450 |
| premul25 | mapped (`shadow-frame`) | 384x216 | 512x288 | 384x216 | 512x288 |
| premul25 | heap (`shadow-frame-heapsrc`) | 800x450 | 960x540 | 800x450 | 960x540 |

- Set B (`ondemand`) gives the same entry in every cell (inferred).
- Only the five sizes were run. Where the limit lies between a fitting size and the next one is not measured.
- All sizes are 16:9 (read from source: the `--sizes` given); other shapes of the same area are not measured.
- A fit is for the CPU work alone. It does not say that a frame can be presented at 60 Hz. (inferred)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `09226808225c`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; the board's sha256 sums equalled the host's ([`binaries.sha256`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/binaries.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory under `/root`, removed at the end | observed 2026-12-30 |
| Board / kernel | Armadillo-X2, `Linux 6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1 fsl,imx8mp`; one cpufreq policy (cpu0-3), 1200000-1600000 kHz | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`imx-drm`), CRTC 1920x1080 @ 60.000 Hz ([`probe.txt`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/probe.txt); `probe` reads only, run after the bench) | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans before and after each set (the four `*-clients-*.txt` files are empty). fb0 is the kernel's `imx-drmdrmfb`. Nothing was stopped | observed 2026-12-30 |
| Runner | `precompose-bench-board-run.sh`, 5 runs per set, `--cpu 0`, set A with `--pin-governor`, set B without; started detached with `nohup` (no `setsid` found on the board) from a small wrapper ([`sets.sh.txt`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/sets.sh.txt)) | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc fsl,imx8mp --sizes 384x216,512x288,640x360,800x450,960x540`; set A `--paths blend+sync,shadow-frame,shadow-frame-heapsrc`, set B `--paths shadow-frame,shadow-frame-heapsrc`; all kinds, 100 iterations (default) | observed 2026-12-30 |
| CPU pinning | **none**: both meta files say `affinity=unpinned (no taskset)`. Nothing installed. `--cpu 0` served the governor pin and the clock samples | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |

## Governor, clock and temperature

Snapshots are the runner's `*-snap-before.txt` and `*-snap-after.txt`; samples are `*-sample.txt` (one per second, clock
of cpu0's policy, temperatures of `soc-thermal` and `cpu-thermal`). The sets ran back to back, so set B started warm.

| Set | Moment (UTC) | governor | clock kHz | temperature soc / cpu °C | Tag |
| --- | --- | --- | --- | --- | --- |
| A | before, 09:10:49 | `ondemand` | 1200000 | 52 / 54 | observed 2026-12-30 |
| A | 881 samples, 09:10:49 to 09:25:36 | `performance` (PIN line) | 1600000 in all | 52 to 57 (both zones) | observed 2026-12-30 |
| A | after restore, 09:25:36 | `ondemand` | 1200000 | 54 / 56 | observed 2026-12-30 |
| B | before, 09:25:38 | `ondemand` | 1600000 | 54 / 56 | observed 2026-12-30 |
| B | 469 samples, 09:25:38 to 09:33:30 | `ondemand` | 1600000 in all | 54 to 57 (both zones) | observed 2026-12-30 |
| B | after, 09:33:30 | `ondemand` | 1200000 | 55 / 56 | observed 2026-12-30 |

- Set A, [`a-pin.txt`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/a-pin.txt): `PIN performance` (observed 2026-12-30)
- Set A, [`a-restore.txt`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/a-restore.txt): `RESTORE ondemand ok` (observed 2026-12-30)
- Set B: `pin=not requested`, `restore=not-pinned` (observed 2026-12-30)

The one-second samples cannot show a clock change shorter than that (inferred).

## Set A one-frame fit (performance)

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 a-run1.log ... a-run5.log`. The two separate-sum
columns read `n/a` because the separate paths were not run.

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T09:10:49Z to 2026-12-30T09:22:39Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 2.200 | 10.877 | 0.111 | 13.196 | 0.91 | 14.079 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 2.216 | 2.392 | 0.135 | 4.752 | 0.92 | 5.583 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 2.202 | 11.613 | 0.150 | 13.994 | 0.89 | 14.825 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 2.217 | 2.744 | 0.178 | 5.128 | 0.59 | 5.753 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 2.202 | 9.547 | 0.122 | 11.887 | 0.27 | 13.062 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 2.216 | 0.968 | 0.156 | 3.332 | 1.23 | 3.717 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 4.023 | 19.526 | 0.433 | 24.006 | 0.85 | 24.779 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 4.012 | 4.362 | 0.418 | 8.810 | 0.70 | 9.211 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 4.029 | 20.806 | 0.450 | 25.325 | 0.67 | 26.815 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 4.007 | 5.020 | 0.436 | 9.482 | 0.84 | 9.870 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 4.052 | 16.999 | 0.362 | 21.420 | 0.84 | 22.238 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 4.023 | 1.813 | 0.294 | 6.142 | 1.47 | 6.607 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 6.284 | 30.594 | 0.674 | 37.590 | 0.32 | 38.306 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 6.305 | 6.783 | 0.607 | 13.716 | 0.78 | 14.335 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 6.294 | 32.572 | 0.672 | 39.569 | 0.33 | 40.345 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 6.286 | 7.723 | 0.627 | 14.647 | 1.05 | 15.030 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 6.298 | 26.616 | 0.568 | 33.550 | 0.38 | 34.238 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 6.317 | 2.860 | 0.468 | 9.653 | 1.44 | 10.399 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 9.936 | 47.768 | 0.956 | 58.673 | 0.47 | 59.568 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 9.928 | 10.503 | 0.842 | 21.282 | 1.68 | 22.117 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 9.930 | 50.855 | 0.914 | 61.714 | 0.49 | 64.691 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 9.931 | 11.806 | 0.817 | 22.581 | 1.70 | 23.485 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 9.950 | 41.644 | 0.813 | 52.432 | 0.58 | 53.421 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 9.935 | 4.411 | 0.778 | 15.135 | 2.35 | 15.706 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.423 | 68.778 | 1.177 | 84.400 | 0.60 | 85.281 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.392 | 14.993 | 1.168 | 30.592 | 1.81 | 32.023 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.400 | 73.174 | 1.252 | 88.841 | 0.63 | 91.090 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.374 | 16.986 | 1.128 | 32.528 | 1.80 | 33.432 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.372 | 59.880 | 1.209 | 75.500 | 0.79 | 77.769 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.401 | 6.280 | 1.100 | 21.828 | 3.05 | 22.820 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360; premul25 mapped: 384x216; premul25 heap: 384x216, 512x288, 640x360, 800x450.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Set B one-frame fit (ondemand)

The same command on `b-run1.log ... b-run5.log`.

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T09:25:38Z to 2026-12-30T09:31:55Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 2.216 | 10.934 | 0.158 | 13.312 | 1.02 | 14.124 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 2.222 | 2.408 | 0.157 | 4.790 | 1.62 | 5.253 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 2.218 | 11.652 | 0.171 | 14.047 | 0.35 | 14.845 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 2.220 | 2.770 | 0.185 | 5.170 | 0.81 | 5.665 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 2.226 | 9.588 | 0.149 | 11.941 | 0.74 | 12.719 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 2.224 | 0.975 | 0.162 | 3.377 | 0.97 | 3.801 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 4.038 | 19.585 | 0.440 | 24.085 | 0.28 | 24.958 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 4.048 | 4.338 | 0.412 | 8.800 | 2.06 | 9.480 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 4.030 | 20.841 | 0.437 | 25.326 | 0.28 | 26.045 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 4.044 | 5.040 | 0.432 | 9.526 | 1.64 | 9.935 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 4.054 | 17.041 | 0.346 | 21.447 | 0.22 | 22.096 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 4.047 | 1.814 | 0.294 | 6.177 | 2.14 | 6.719 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 6.339 | 30.615 | 0.658 | 37.668 | 0.58 | 38.442 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 6.410 | 6.778 | 0.620 | 13.803 | 1.88 | 14.258 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 6.331 | 32.587 | 0.659 | 39.633 | 0.54 | 40.241 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 6.422 | 7.763 | 0.612 | 14.792 | 1.62 | 15.185 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 6.353 | 26.649 | 0.549 | 33.626 | 0.59 | 34.319 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 6.436 | 2.848 | 0.524 | 9.820 | 2.16 | 10.259 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 9.997 | 47.779 | 0.902 | 58.688 | 0.21 | 61.494 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 9.990 | 10.522 | 0.844 | 21.359 | 0.35 | 24.555 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 9.998 | 50.855 | 0.914 | 61.766 | 0.23 | 62.416 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 9.978 | 11.898 | 0.874 | 22.745 | 0.22 | 23.202 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 10.044 | 41.637 | 0.835 | 52.547 | 0.32 | 53.636 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 10.001 | 4.419 | 0.767 | 15.205 | 0.13 | 15.613 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.437 | 68.738 | 1.256 | 84.430 | 0.77 | 85.862 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.439 | 15.035 | 1.120 | 30.607 | 2.07 | 31.627 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.447 | 73.185 | 1.240 | 88.870 | 0.78 | 90.529 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.442 | 16.980 | 1.115 | 32.522 | 2.04 | 35.853 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.459 | 59.887 | 1.151 | 75.488 | 0.95 | 76.809 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.450 | 6.300 | 1.072 | 21.833 | 3.02 | 22.823 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360; premul25 mapped: 384x216; premul25 heap: 384x216, 512x288, 640x360, 800x450.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## One-frame total against in-place blend+sync

Table: in-place CPU blend (`blend+sync`) against the one-frame shadow total, set A, observed 2026-12-30. Medians over 5
runs of `ns_median`; `ns_max` is the largest over all runs; fits and ratios are inferred.

| size | kind | blend+sync ms | ns_max ms | fits (median / ns_max) | shadow-frame ms | frame / blend+sync | frame-heapsrc ms | heapsrc / blend+sync |
|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 19.517 | 20.235 | no / no | 13.196 | 0.676 | 4.752 | 0.243 |
| 384x216 | premul100 | 20.255 | 20.832 | no / no | 13.994 | 0.691 | 5.128 | 0.253 |
| 384x216 | premul25 | 11.702 | 12.439 | yes / yes | 11.887 | 1.016 | 3.332 | 0.285 |
| 512x288 | opaque | 34.697 | 35.960 | no / no | 24.006 | 0.692 | 8.810 | 0.254 |
| 512x288 | premul100 | 36.023 | 37.175 | no / no | 25.325 | 0.703 | 9.482 | 0.263 |
| 512x288 | premul25 | 20.805 | 21.566 | no / no | 21.420 | 1.030 | 6.142 | 0.295 |
| 640x360 | opaque | 54.228 | 55.135 | no / no | 37.590 | 0.693 | 13.716 | 0.253 |
| 640x360 | premul100 | 56.277 | 57.260 | no / no | 39.569 | 0.703 | 14.647 | 0.260 |
| 640x360 | premul25 | 32.512 | 33.550 | no / no | 33.550 | 1.032 | 9.653 | 0.297 |
| 800x450 | opaque | 84.728 | 86.030 | no / no | 58.673 | 0.692 | 21.282 | 0.251 |
| 800x450 | premul100 | 87.956 | 89.189 | no / no | 61.714 | 0.702 | 22.581 | 0.257 |
| 800x450 | premul25 | 50.871 | 51.783 | no / no | 52.432 | 1.031 | 15.135 | 0.298 |
| 960x540 | opaque | 122.012 | 123.500 | no / no | 84.400 | 0.692 | 30.592 | 0.251 |
| 960x540 | premul100 | 126.703 | 128.117 | no / no | 88.841 | 0.701 | 32.528 | 0.257 |
| 960x540 | premul25 | 73.187 | 74.734 | no / no | 75.500 | 1.032 | 21.828 | 0.298 |

- `opaque` and `premul100`: the one-frame total is 0.68 to 0.70 of `blend+sync` with the mapped overlay and 0.24 to 0.26
  with the heap overlay (inferred).
- `premul25`: with the mapped overlay the one-frame total is 1.02 to 1.03 of `blend+sync`, so the shadow does not help
  there; with the heap overlay it is 0.28 to 0.30 (inferred). This kind blends a quarter of the pixels (`covered`), while
  the one-frame path refreshes and copies the rectangle (read from source); that this is the cause is inferred.
- `blend+sync` fits the frame period only for `premul25` at 384x216 (inferred).
- The two sides are not the same work (read from source,
  [`precompose-bench-summary-README.md`](../../scripts/precompose-bench-summary-README.md)): `blend+sync` blends in place
  over its own earlier result and reads the overlay from a mapped buffer, and the one-frame path blends over a freshly
  refreshed rectangle.

## Set B against set A

Table: one-frame shadow total under `ondemand` (set B) against `performance` (set A), observed 2026-12-30. The `B vs A`
column is inferred.

| size | kind | source | set A median ms | set B median ms | B vs A % | set A ns_max ms | set B ns_max ms |
|---|---|---|---|---|---|---|---|
| 384x216 | opaque | mapped | 13.196 | 13.312 | +0.88 | 14.079 | 14.124 |
| 384x216 | opaque | heap | 4.752 | 4.790 | +0.81 | 5.583 | 5.253 |
| 384x216 | premul100 | mapped | 13.994 | 14.047 | +0.38 | 14.825 | 14.845 |
| 384x216 | premul100 | heap | 5.128 | 5.170 | +0.83 | 5.753 | 5.665 |
| 384x216 | premul25 | mapped | 11.887 | 11.941 | +0.46 | 13.062 | 12.719 |
| 384x216 | premul25 | heap | 3.332 | 3.377 | +1.34 | 3.717 | 3.801 |
| 512x288 | opaque | mapped | 24.006 | 24.085 | +0.33 | 24.779 | 24.958 |
| 512x288 | opaque | heap | 8.810 | 8.800 | -0.11 | 9.211 | 9.480 |
| 512x288 | premul100 | mapped | 25.325 | 25.326 | +0.00 | 26.815 | 26.045 |
| 512x288 | premul100 | heap | 9.482 | 9.526 | +0.45 | 9.870 | 9.935 |
| 512x288 | premul25 | mapped | 21.420 | 21.447 | +0.13 | 22.238 | 22.096 |
| 512x288 | premul25 | heap | 6.142 | 6.177 | +0.57 | 6.607 | 6.719 |
| 640x360 | opaque | mapped | 37.590 | 37.668 | +0.21 | 38.306 | 38.442 |
| 640x360 | opaque | heap | 13.716 | 13.803 | +0.63 | 14.335 | 14.258 |
| 640x360 | premul100 | mapped | 39.569 | 39.633 | +0.16 | 40.345 | 40.241 |
| 640x360 | premul100 | heap | 14.647 | 14.792 | +0.98 | 15.030 | 15.185 |
| 640x360 | premul25 | mapped | 33.550 | 33.626 | +0.23 | 34.238 | 34.319 |
| 640x360 | premul25 | heap | 9.653 | 9.820 | +1.73 | 10.399 | 10.259 |
| 800x450 | opaque | mapped | 58.673 | 58.688 | +0.03 | 59.568 | 61.494 |
| 800x450 | opaque | heap | 21.282 | 21.359 | +0.36 | 22.117 | 24.555 |
| 800x450 | premul100 | mapped | 61.714 | 61.766 | +0.08 | 64.691 | 62.416 |
| 800x450 | premul100 | heap | 22.581 | 22.745 | +0.73 | 23.485 | 23.202 |
| 800x450 | premul25 | mapped | 52.432 | 52.547 | +0.22 | 53.421 | 53.636 |
| 800x450 | premul25 | heap | 15.135 | 15.205 | +0.46 | 15.706 | 15.613 |
| 960x540 | opaque | mapped | 84.400 | 84.430 | +0.04 | 85.281 | 85.862 |
| 960x540 | opaque | heap | 30.592 | 30.607 | +0.05 | 32.023 | 31.627 |
| 960x540 | premul100 | mapped | 88.841 | 88.870 | +0.03 | 91.090 | 90.529 |
| 960x540 | premul100 | heap | 32.528 | 32.522 | -0.02 | 33.432 | 35.853 |
| 960x540 | premul25 | mapped | 75.500 | 75.488 | -0.02 | 77.769 | 76.809 |
| 960x540 | premul25 | heap | 21.828 | 21.833 | +0.02 | 22.820 | 22.823 |

The set B medians differ from set A by -0.11 % to +1.73 % (inferred). The clock read 1600000 kHz in every set B sample
(observed 2026-12-30), so under this back-to-back load `ondemand` shows no clear cost (inferred). This is not a
measurement of a frame that arrives after an idle period, where the governor could start at 1200000 kHz: not measured.

## Logs and verdict lines

In [`precompose-bench-fit-bounds-armadillo-x2-2026-12-30/`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/): `a-run1.log` to `a-run5.log` and `b-run1.log` to `b-run5.log` with their `.err` files (all empty), the
runner's meta, snapshot, sample, pin, restore and `.DONE` files, the whole output of `precompose-bench-runs.py`
([`a-runs.md`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/a-runs.md), [`b-runs.md`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/b-runs.md)) and of the fit tool ([`a-frame-fit.md`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/a-frame-fit.md),
[`b-frame-fit.md`](precompose-bench-fit-bounds-armadillo-x2-2026-12-30/b-frame-fit.md)). Both tools exited 0 on each set.

```
set A, precompose-bench-runs.py:    Verdict: OK, 5 runs, 135 cases
set B, precompose-bench-runs.py:    Verdict: OK, 5 runs, 120 cases
set A, each log (bench-summary.py): Verdict: OK, 135 cases parsed from a well-formed v1 log; timings only, not a display result.
set B, each log (bench-summary.py): Verdict: OK, 120 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## Not measured

- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: nothing was committed or shown, and no picture was judged.
- Commit to latch, and any presented composed frame.
- A run pinned to one core (no `taskset`).
- `blend+sync` under `ondemand`, and the separately measured parts at these sizes.
- Sizes between those run, and the one-frame time after an idle period.

## Left as found

Governor read back as `ondemand`; no `drm-harness`, runner or wrapper process left; the temporary directory removed; no
package installed, no module loaded, no reboot, no boot, udev or DRM setting changed (observed 2026-12-30).
