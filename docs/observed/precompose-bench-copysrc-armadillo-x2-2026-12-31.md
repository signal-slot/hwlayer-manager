# precompose-bench on the Armadillo-X2: one frame with the overlay copied to heap first, observed 2026-12-31

`drm-harness precompose-bench --soc fsl,imx8mp` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3), paths
`shadow-frame` (mapped overlay), `shadow-frame-heapsrc` (heap copy made before the timing) and
`shadow-frame-copysrc` (heap copy made inside the timing: option S3 of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) section 7), sizes 64x64, 256x256, 1920x120,
960x540 and 1920x1080. Set A: 5 runs under the governor as found (`ondemand`). Set B: 5 runs under `performance`.
Plan #504, item `copysrc-x2`.

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**. Board identifiers are not written here.

This is CPU time only on dumb buffers. Nothing was displayed, and commit and latch are not included. A CPU blend is
not hardware composition: this is a non-milestone timing and it never counts toward M1, M2 or M3.

## Answers

Frame period 16.667 ms (inferred from the 60.000 Hz of the active mode 1920x1080, observed 2026-12-31). "Fits" means the
time is at most that period (inferred).

1. **Is `shadow-frame-copysrc` faster than `shadow-frame`?** Yes, in all 15 cases of both sets: its median total is
   0.48 to 0.54 of the `shadow-frame` total, and its largest iteration is below that of `shadow-frame` in every case
   (inferred).
2. **Does it fit where `shadow-frame-heapsrc` fits and `shadow-frame` does not?** Only partly. The cases where heap fits and mapped does not are the
   three kinds at 1920x120. Of these, `shadow-frame-copysrc` fits for `premul25` only (inferred). `opaque` takes 20.201 ms in set A
   and 20.071 ms in set B, `premul100` 21.148 ms and 21.026 ms (observed 2026-12-31). The `premul25` fit is marginal:
   its largest iteration is 16.721 ms in set A, over the period, and 16.662 ms in set B, under it by 0.005 ms (observed
   2026-12-31; fits inferred).

**The overlay copy costs about what the refresh costs** (inferred): `-source` / `-refresh` of
`shadow-frame-copysrc` is 0.98 to 1.04 in set A and 1.00 to 1.05 in set B over the 15 cases. This agrees with the
assumption of section 7 of the options note that R(U) equals R(D) here, where the two rectangles have the same size.

For an `opaque` overlay section 7 of that note counts no refresh, R(D) = 0 (read from source). The bench refreshes for
all three kinds, so the `opaque` totals here include it. What a frame without it takes is **not measured**.

## Which sizes fit

Set A and set B (the same entries except the one marked):

| kind | path | sizes that fit by median | sizes that fit by ns_max |
| --- | --- | --- | --- |
| all three | `shadow-frame` | 64x64, 256x256 | 64x64, 256x256 |
| all three | `shadow-frame-heapsrc` | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| opaque | `shadow-frame-copysrc` | 64x64, 256x256 | 64x64, 256x256 |
| premul100 | `shadow-frame-copysrc` | 64x64, 256x256 | 64x64, 256x256 |
| premul25 | `shadow-frame-copysrc` | 64x64, 256x256, 1920x120 | 64x64, 256x256; 1920x120 in set B only |

All entries are inferred. No path fits 960x540 or 1920x1080. Sizes between those run are not measured.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `48207f01fc5f`; code and scripts unchanged | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; the board's sha256 sums equalled the host's ([`binaries.sha256`](precompose-bench-copysrc-armadillo-x2-2026-12-31/binaries.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory under `/root`, removed at the end | observed 2026-12-30 (copy), 2026-12-31 (removal) |
| Board / kernel | Armadillo-X2, `Linux 6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1 fsl,imx8mp`; one cpufreq policy (cpu0-3), 1200000-1600000 kHz | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`imx-drm`), CRTC 1920x1080 @ 60.000 Hz ([`probe.txt`](precompose-bench-copysrc-armadillo-x2-2026-12-31/probe.txt); `probe` reads only, run after the bench) | observed 2026-12-31 |
| Display client | no process held a `/dev/dri/` node in the scans before and after each set (the four `*-clients-*.txt` files are empty). fb0 is the kernel's `imx-drmdrmfb`. Nothing was stopped | observed 2026-12-31 |
| Runner | `precompose-bench-board-run.sh`, 5 runs per set, `--cpu 0`, set A without `--pin-governor`, set B with; started detached with `nohup` from a small wrapper that waited until 00:00:05 UTC ([`sets.sh.txt`](precompose-bench-copysrc-armadillo-x2-2026-12-31/sets.sh.txt)) | observed 2026-12-31 |
| Bench arguments | `--device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`; all kinds, 100 iterations (default) | observed 2026-12-31 |
| CPU pinning | **none**: the board has no `taskset`; both meta files say `affinity=unpinned (no taskset)`. `--cpu 0` served the governor pin and the clock samples | observed 2026-12-31 |
| Before the sets | the board had been up about 3 minutes when first looked at, about a quarter of an hour before set A | observed 2026-12-30 |
| First use | before the sets, one run with `--iterations 5 --sizes 64x64` and the same three paths exited 0 with 39 cases; its log was not kept | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |

## Governor, clock and temperature

Snapshots are the runner's `*-snap-before.txt` and `*-snap-after.txt`; samples are `*-sample.txt` (one per second, clock
of cpu0's policy, temperatures of `soc-thermal` and `cpu-thermal`).

| Set | Moment (UTC) | governor | clock kHz | temperature soc / cpu °C | Tag |
| --- | --- | --- | --- | --- | --- |
| A | before, 00:00:06 | `ondemand` | 1600000 | 49 / 51 | observed 2026-12-31 |
| A | 1431 samples | `ondemand` | 1600000 in 1430, 1200000 in the first | 48 to 53 / 51 to 55 | observed 2026-12-31 |
| A | after, 00:24:08 | `ondemand` | 1600000 | 52 / 54 | observed 2026-12-31 |
| B | before, 00:24:10 | `ondemand` | 1200000 | 52 / 54 | observed 2026-12-31 |
| B | 1424 samples | `performance` (PIN line) | 1600000 in all | 52 to 53 / 54 to 55 | observed 2026-12-31 |
| B | after restore, 00:48:05 | `ondemand` | 1200000 | 52 / 54 | observed 2026-12-31 |

Set B: [`b-pin.txt`](precompose-bench-copysrc-armadillo-x2-2026-12-31/b-pin.txt) says `PIN performance`, [`b-restore.txt`](precompose-bench-copysrc-armadillo-x2-2026-12-31/b-restore.txt) says
`RESTORE ondemand ok` (observed 2026-12-31). The one-second samples cannot show a clock change shorter than that
(inferred).

The medians of the three totals in set B differ from set A by -2.0 % to +0.04 % (inferred).

## Totals and parts

### Set A, `ondemand`

Table: three one-frame shadow totals (CPU blend), set A, observed 2026-12-31. Each cell is median / largest iteration in ms; fits are against the frame period 16.667 ms, by median / by largest (inferred).

| size | kind | shadow-frame | fits | shadow-frame-heapsrc | fits | shadow-frame-copysrc | fits |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.657 / 0.813 | yes / yes | 0.235 / 0.357 | yes / yes | 0.350 / 0.438 | yes / yes |
| 64x64 | premul100 | 0.696 / 0.809 | yes / yes | 0.247 / 0.345 | yes / yes | 0.363 / 0.488 | yes / yes |
| 64x64 | premul25 | 0.594 / 0.740 | yes / yes | 0.168 / 0.239 | yes / yes | 0.283 / 0.392 | yes / yes |
| 256x256 | opaque | 10.521 / 11.236 | yes / yes | 3.807 / 4.298 | yes / yes | 5.719 / 6.228 | yes / yes |
| 256x256 | premul100 | 11.149 / 11.948 | yes / yes | 4.039 / 4.449 | yes / yes | 5.969 / 6.491 | yes / yes |
| 256x256 | premul25 | 9.513 / 10.257 | yes / yes | 2.665 / 2.981 | yes / yes | 4.594 / 5.058 | yes / yes |
| 1920x120 | opaque | 37.656 / 38.595 | no / no | 13.533 / 14.123 | yes / yes | 20.201 / 20.771 | no / no |
| 1920x120 | premul100 | 39.675 / 40.275 | no / no | 14.533 / 14.856 | yes / yes | 21.148 / 21.580 | no / no |
| 1920x120 | premul25 | 33.647 / 34.303 | no / no | 9.583 / 11.972 | yes / yes | 16.279 / 16.721 | yes / no |
| 960x540 | opaque | 84.972 / 86.111 | no / no | 30.880 / 31.683 | no / no | 45.795 / 46.679 | no / no |
| 960x540 | premul100 | 89.590 / 90.598 | no / no | 32.796 / 33.683 | no / no | 47.772 / 48.882 | no / no |
| 960x540 | premul25 | 76.076 / 79.363 | no / no | 22.069 / 22.955 | no / no | 37.086 / 38.181 | no / no |
| 1920x1080 | opaque | 340.299 / 343.535 | no / no | 123.311 / 124.609 | no / no | 183.573 / 187.600 | no / no |
| 1920x1080 | premul100 | 359.268 / 361.053 | no / no | 130.218 / 131.864 | no / no | 190.243 / 191.869 | no / no |
| 1920x1080 | premul25 | 304.745 / 309.733 | no / no | 88.549 / 90.353 | no / no | 147.943 / 151.283 | no / no |

Table: parts of shadow-frame-copysrc (refresh, source, blend, copy), set A, observed 2026-12-31, median ms; the two last columns and the ratios to shadow-frame are inferred.

| size | kind | refresh | source | blend | copy | total | source / refresh | copysrc / shadow-frame | copysrc - heapsrc ms |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.115 | 0.115 | 0.115 | 0.005 | 0.350 | 0.996 | 0.533 | 0.115 |
| 64x64 | premul100 | 0.115 | 0.115 | 0.127 | 0.006 | 0.363 | 0.996 | 0.521 | 0.115 |
| 64x64 | premul25 | 0.115 | 0.115 | 0.048 | 0.005 | 0.283 | 0.996 | 0.476 | 0.115 |
| 256x256 | opaque | 1.784 | 1.846 | 1.918 | 0.152 | 5.719 | 1.035 | 0.544 | 1.912 |
| 256x256 | premul100 | 1.794 | 1.852 | 2.122 | 0.189 | 5.969 | 1.032 | 0.535 | 1.930 |
| 256x256 | premul25 | 1.791 | 1.838 | 0.759 | 0.172 | 4.594 | 1.026 | 0.483 | 1.930 |
| 1920x120 | opaque | 6.393 | 6.637 | 6.629 | 0.495 | 20.201 | 1.038 | 0.536 | 6.668 |
| 1920x120 | premul100 | 6.386 | 6.634 | 7.599 | 0.501 | 21.148 | 1.039 | 0.533 | 6.615 |
| 1920x120 | premul25 | 6.439 | 6.649 | 2.793 | 0.370 | 16.279 | 1.033 | 0.484 | 6.696 |
| 960x540 | opaque | 14.649 | 14.857 | 15.114 | 1.121 | 45.795 | 1.014 | 0.539 | 14.915 |
| 960x540 | premul100 | 14.608 | 14.980 | 16.999 | 1.143 | 47.772 | 1.025 | 0.533 | 14.976 |
| 960x540 | premul25 | 14.669 | 14.979 | 6.312 | 1.105 | 37.086 | 1.021 | 0.487 | 15.018 |
| 1920x1080 | opaque | 60.092 | 59.057 | 59.884 | 3.862 | 183.573 | 0.983 | 0.539 | 60.262 |
| 1920x1080 | premul100 | 60.273 | 59.229 | 66.660 | 3.406 | 190.243 | 0.983 | 0.530 | 60.025 |
| 1920x1080 | premul25 | 60.268 | 59.199 | 24.342 | 3.422 | 147.943 | 0.982 | 0.485 | 59.395 |

### Set B, `performance`

Table: three one-frame shadow totals (CPU blend), set B, observed 2026-12-31. Each cell is median / largest iteration in ms; fits are against the frame period 16.667 ms, by median / by largest (inferred).

| size | kind | shadow-frame | fits | shadow-frame-heapsrc | fits | shadow-frame-copysrc | fits |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.657 / 0.849 | yes / yes | 0.235 / 0.310 | yes / yes | 0.351 / 0.422 | yes / yes |
| 64x64 | premul100 | 0.695 / 0.816 | yes / yes | 0.247 / 0.317 | yes / yes | 0.362 / 0.471 | yes / yes |
| 64x64 | premul25 | 0.594 / 0.695 | yes / yes | 0.168 / 0.233 | yes / yes | 0.283 / 0.348 | yes / yes |
| 256x256 | opaque | 10.495 / 11.325 | yes / yes | 3.783 / 4.284 | yes / yes | 5.668 / 6.231 | yes / yes |
| 256x256 | premul100 | 11.097 / 11.929 | yes / yes | 4.001 / 4.493 | yes / yes | 5.949 / 6.451 | yes / yes |
| 256x256 | premul25 | 9.475 / 10.370 | yes / yes | 2.638 / 3.091 | yes / yes | 4.564 / 5.047 | yes / yes |
| 1920x120 | opaque | 37.602 / 38.256 | no / no | 13.454 / 14.076 | yes / yes | 20.071 / 20.952 | no / no |
| 1920x120 | premul100 | 39.618 / 40.354 | no / no | 14.427 / 14.848 | yes / yes | 21.026 / 21.722 | no / no |
| 1920x120 | premul25 | 33.543 / 34.224 | no / no | 9.498 / 10.035 | yes / yes | 16.129 / 16.662 | yes / yes |
| 960x540 | opaque | 84.939 / 85.903 | no / no | 30.794 / 32.485 | no / no | 45.586 / 46.648 | no / no |
| 960x540 | premul100 | 89.520 / 90.494 | no / no | 32.710 / 33.576 | no / no | 47.587 / 48.910 | no / no |
| 960x540 | premul25 | 76.009 / 77.538 | no / no | 21.971 / 22.864 | no / no | 36.963 / 37.830 | no / no |
| 1920x1080 | opaque | 338.387 / 342.132 | no / no | 121.769 / 124.328 | no / no | 181.451 / 183.443 | no / no |
| 1920x1080 | premul100 | 356.969 / 363.217 | no / no | 128.619 / 131.137 | no / no | 187.927 / 190.279 | no / no |
| 1920x1080 | premul25 | 302.988 / 307.958 | no / no | 86.753 / 89.570 | no / no | 145.159 / 148.442 | no / no |

Table: parts of shadow-frame-copysrc (refresh, source, blend, copy), set B, observed 2026-12-31, median ms; the two last columns and the ratios to shadow-frame are inferred.

| size | kind | refresh | source | blend | copy | total | source / refresh | copysrc / shadow-frame | copysrc - heapsrc ms |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.115 | 0.115 | 0.115 | 0.005 | 0.351 | 0.996 | 0.533 | 0.115 |
| 64x64 | premul100 | 0.115 | 0.115 | 0.127 | 0.006 | 0.362 | 0.996 | 0.521 | 0.115 |
| 64x64 | premul25 | 0.115 | 0.115 | 0.047 | 0.005 | 0.283 | 0.996 | 0.476 | 0.115 |
| 256x256 | opaque | 1.778 | 1.837 | 1.902 | 0.142 | 5.668 | 1.033 | 0.540 | 1.886 |
| 256x256 | premul100 | 1.793 | 1.847 | 2.117 | 0.192 | 5.949 | 1.030 | 0.536 | 1.948 |
| 256x256 | premul25 | 1.792 | 1.835 | 0.758 | 0.169 | 4.564 | 1.024 | 0.482 | 1.926 |
| 1920x120 | opaque | 6.317 | 6.629 | 6.607 | 0.487 | 20.071 | 1.049 | 0.534 | 6.617 |
| 1920x120 | premul100 | 6.325 | 6.612 | 7.583 | 0.483 | 21.026 | 1.045 | 0.531 | 6.598 |
| 1920x120 | premul25 | 6.344 | 6.629 | 2.787 | 0.355 | 16.129 | 1.045 | 0.481 | 6.631 |
| 960x540 | opaque | 14.538 | 14.820 | 15.045 | 1.106 | 45.586 | 1.019 | 0.537 | 14.792 |
| 960x540 | premul100 | 14.536 | 14.821 | 16.966 | 1.146 | 47.587 | 1.020 | 0.532 | 14.877 |
| 960x540 | premul25 | 14.597 | 14.894 | 6.294 | 1.089 | 36.963 | 1.020 | 0.486 | 14.992 |
| 1920x1080 | opaque | 58.716 | 58.786 | 59.724 | 3.796 | 181.451 | 1.001 | 0.536 | 59.683 |
| 1920x1080 | premul100 | 58.747 | 58.972 | 66.526 | 3.368 | 187.927 | 1.004 | 0.526 | 59.308 |
| 1920x1080 | premul25 | 58.507 | 58.884 | 24.286 | 3.374 | 145.159 | 1.006 | 0.479 | 58.406 |

## Set A one-frame fit tool output

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 a-run1.log ... a-run5.log`. In the `copysrc` rows the columns named `shadow-frame ...` hold the `shadow-frame-copysrc` lines, and in the `heap` rows the `shadow-frame-heapsrc` lines (read from source). The two separate-sum columns read `n/a` because the separate paths were not run.

Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T00:00:06Z to 2026-12-31T00:19:21Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.115 | n/a | 0.538 | 0.004 | 0.657 | 0.06 | 0.813 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.115 | n/a | 0.115 | 0.005 | 0.235 | 0.27 | 0.357 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.115 | 0.115 | 0.115 | 0.005 | 0.350 | 0.11 | 0.438 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.115 | n/a | 0.576 | 0.004 | 0.696 | 0.11 | 0.809 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.115 | n/a | 0.127 | 0.005 | 0.247 | 0.10 | 0.345 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.115 | 0.115 | 0.127 | 0.006 | 0.363 | 0.21 | 0.488 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.115 | n/a | 0.475 | 0.004 | 0.594 | 0.04 | 0.740 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.115 | n/a | 0.047 | 0.005 | 0.168 | 0.22 | 0.239 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.115 | 0.115 | 0.048 | 0.005 | 0.283 | 0.04 | 0.392 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 1.767 | n/a | 8.662 | 0.096 | 10.521 | 0.76 | 11.236 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 1.774 | n/a | 1.913 | 0.103 | 3.807 | 0.81 | 4.298 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 1.784 | 1.846 | 1.918 | 0.152 | 5.719 | 0.17 | 6.228 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 1.769 | n/a | 9.258 | 0.122 | 11.149 | 0.31 | 11.948 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 1.785 | n/a | 2.126 | 0.137 | 4.039 | 0.55 | 4.449 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 1.794 | 1.852 | 2.122 | 0.189 | 5.969 | 0.27 | 6.491 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 1.769 | n/a | 7.620 | 0.118 | 9.513 | 0.37 | 10.257 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 1.771 | n/a | 0.750 | 0.118 | 2.665 | 1.23 | 2.981 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 1.791 | 1.838 | 0.759 | 0.172 | 4.594 | 0.99 | 5.058 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 6.369 | n/a | 30.690 | 0.574 | 37.656 | 0.17 | 38.595 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 6.383 | n/a | 6.628 | 0.493 | 13.533 | 1.15 | 14.123 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 6.393 | 6.637 | 6.629 | 0.495 | 20.201 | 0.83 | 20.771 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 6.403 | n/a | 32.684 | 0.573 | 39.675 | 0.12 | 40.275 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 6.401 | n/a | 7.603 | 0.494 | 14.533 | 1.13 | 14.856 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 6.386 | 6.634 | 7.599 | 0.501 | 21.148 | 1.06 | 21.580 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 6.422 | n/a | 26.756 | 0.441 | 33.647 | 0.43 | 34.303 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 6.432 | n/a | 2.810 | 0.333 | 9.583 | 1.93 | 11.972 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 6.439 | 6.649 | 2.793 | 0.370 | 16.279 | 1.38 | 16.721 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.630 | n/a | 69.167 | 1.185 | 84.972 | 0.63 | 86.111 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.635 | n/a | 15.094 | 1.124 | 30.880 | 1.71 | 31.683 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 14.649 | 14.857 | 15.114 | 1.121 | 45.795 | 1.12 | 46.679 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.642 | n/a | 73.680 | 1.258 | 89.590 | 0.66 | 90.598 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.605 | n/a | 17.055 | 1.140 | 32.796 | 1.78 | 33.683 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 14.608 | 14.980 | 16.999 | 1.143 | 47.772 | 1.31 | 48.882 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.636 | n/a | 60.252 | 1.183 | 76.076 | 0.85 | 79.363 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.644 | n/a | 6.319 | 1.097 | 22.069 | 3.00 | 22.955 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 14.669 | 14.979 | 6.312 | 1.105 | 37.086 | 2.07 | 38.181 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 60.041 | n/a | 276.730 | 3.515 | 340.299 | 0.92 | 343.535 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 60.025 | n/a | 59.817 | 3.499 | 123.311 | 1.88 | 124.609 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 60.092 | 59.057 | 59.884 | 3.862 | 183.573 | 1.56 | 187.600 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 60.223 | n/a | 295.078 | 3.918 | 359.268 | 0.98 | 361.053 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 60.187 | n/a | 66.664 | 3.460 | 130.218 | 1.77 | 131.864 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 60.273 | 59.229 | 66.660 | 3.406 | 190.243 | 1.63 | 191.869 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 60.347 | n/a | 240.845 | 3.516 | 304.745 | 0.87 | 309.733 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 60.094 | n/a | 24.354 | 3.872 | 88.549 | 3.01 | 90.353 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 60.268 | 59.199 | 24.342 | 3.422 | 147.943 | 2.22 | 151.283 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120; premul25 copysrc: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Set B one-frame fit tool output

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 b-run1.log ... b-run5.log`. In the `copysrc` rows the columns named `shadow-frame ...` hold the `shadow-frame-copysrc` lines, and in the `heap` rows the `shadow-frame-heapsrc` lines (read from source). The two separate-sum columns read `n/a` because the separate paths were not run.

Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T00:24:10Z to 2026-12-31T00:43:16Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.115 | n/a | 0.538 | 0.004 | 0.657 | 0.02 | 0.849 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.115 | n/a | 0.115 | 0.005 | 0.235 | 0.32 | 0.310 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.115 | 0.115 | 0.115 | 0.005 | 0.351 | 0.07 | 0.422 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.115 | n/a | 0.576 | 0.004 | 0.695 | 0.05 | 0.816 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.115 | n/a | 0.127 | 0.005 | 0.247 | 0.10 | 0.317 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.115 | 0.115 | 0.127 | 0.006 | 0.362 | 0.07 | 0.471 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.115 | n/a | 0.475 | 0.004 | 0.594 | 0.06 | 0.695 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.115 | n/a | 0.048 | 0.005 | 0.168 | 0.37 | 0.233 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.115 | 0.115 | 0.047 | 0.005 | 0.283 | 0.22 | 0.348 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 1.762 | n/a | 8.640 | 0.087 | 10.495 | 0.48 | 11.325 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 1.772 | n/a | 1.905 | 0.100 | 3.783 | 0.90 | 4.284 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 1.778 | 1.837 | 1.902 | 0.142 | 5.668 | 0.66 | 6.231 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 1.766 | n/a | 9.228 | 0.103 | 11.097 | 0.39 | 11.929 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 1.787 | n/a | 2.097 | 0.123 | 4.001 | 0.77 | 4.493 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 1.793 | 1.847 | 2.117 | 0.192 | 5.949 | 0.68 | 6.451 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 1.764 | n/a | 7.598 | 0.106 | 9.475 | 0.42 | 10.370 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 1.767 | n/a | 0.742 | 0.112 | 2.638 | 0.40 | 3.091 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 1.792 | 1.835 | 0.758 | 0.169 | 4.564 | 1.27 | 5.047 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 6.315 | n/a | 30.670 | 0.575 | 37.602 | 0.18 | 38.256 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 6.321 | n/a | 6.617 | 0.488 | 13.454 | 1.06 | 14.076 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 6.317 | 6.629 | 6.607 | 0.487 | 20.071 | 0.85 | 20.952 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 6.318 | n/a | 32.661 | 0.573 | 39.618 | 0.26 | 40.354 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 6.312 | n/a | 7.586 | 0.482 | 14.427 | 1.16 | 14.848 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 6.325 | 6.612 | 7.583 | 0.483 | 21.026 | 0.65 | 21.722 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 6.322 | n/a | 26.728 | 0.417 | 33.543 | 0.38 | 34.224 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 6.334 | n/a | 2.809 | 0.326 | 9.498 | 2.13 | 10.035 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 6.344 | 6.629 | 2.787 | 0.355 | 16.129 | 1.01 | 16.662 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 14.577 | n/a | 69.168 | 1.195 | 84.939 | 0.50 | 85.903 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 14.561 | n/a | 15.055 | 1.111 | 30.794 | 1.61 | 32.485 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 14.538 | 14.820 | 15.045 | 1.106 | 45.586 | 1.25 | 46.648 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 14.518 | n/a | 73.663 | 1.261 | 89.520 | 0.57 | 90.494 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 14.524 | n/a | 17.027 | 1.137 | 32.710 | 1.80 | 33.576 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 14.536 | 14.821 | 16.966 | 1.146 | 47.587 | 1.46 | 48.910 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 14.546 | n/a | 60.276 | 1.171 | 76.009 | 0.74 | 77.538 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 14.545 | n/a | 6.295 | 1.087 | 21.971 | 3.12 | 22.864 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 14.597 | 14.894 | 6.294 | 1.089 | 36.963 | 1.57 | 37.830 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 58.739 | n/a | 276.223 | 3.484 | 338.387 | 0.83 | 342.132 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 58.641 | n/a | 59.647 | 3.482 | 121.769 | 1.62 | 124.328 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 58.716 | 58.786 | 59.724 | 3.796 | 181.451 | 1.08 | 183.443 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 58.836 | n/a | 294.282 | 3.873 | 356.969 | 0.90 | 363.217 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 58.770 | n/a | 66.543 | 3.429 | 128.619 | 1.66 | 131.137 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 58.747 | 58.972 | 66.526 | 3.368 | 187.927 | 1.08 | 190.279 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 58.767 | n/a | 240.697 | 3.487 | 302.988 | 0.89 | 307.958 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 58.589 | n/a | 24.270 | 3.803 | 86.753 | 2.89 | 89.570 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 58.507 | 58.884 | 24.286 | 3.374 | 145.159 | 1.82 | 148.442 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120; opaque copysrc: 64x64, 256x256; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120; premul25 copysrc: 64x64, 256x256, 1920x120.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Logs and verdict lines

In [`precompose-bench-copysrc-armadillo-x2-2026-12-31/`](precompose-bench-copysrc-armadillo-x2-2026-12-31/): `a-run1.log` to `a-run5.log` and `b-run1.log` to `b-run5.log` with their `.err` files (all empty), the
runner's meta, snapshot, sample, pin, state, restore and `.DONE` files, and the whole output of `precompose-bench-runs.py`
([`a-runs.md`](precompose-bench-copysrc-armadillo-x2-2026-12-31/a-runs.md), [`b-runs.md`](precompose-bench-copysrc-armadillo-x2-2026-12-31/b-runs.md)) and of the fit tool
([`a-frame-fit.md`](precompose-bench-copysrc-armadillo-x2-2026-12-31/a-frame-fit.md), [`b-frame-fit.md`](precompose-bench-copysrc-armadillo-x2-2026-12-31/b-frame-fit.md)). Both tools exited 0 on each set. A
failed pixel check makes the harness exit 1 (read from source,
[drm-harness README](../../tools/drm-harness/README.md)); all 10 runs exited 0 (observed 2026-12-31).

```
set A, precompose-bench-runs.py:    Verdict: OK, 5 runs, 195 cases
set B, precompose-bench-runs.py:    Verdict: OK, 5 runs, 195 cases
set A, each log (bench-summary.py): Verdict: OK, 195 cases parsed from a well-formed v1 log; timings only, not a display result.
set B, each log (bench-summary.py): Verdict: OK, 195 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## Not measured

- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: nothing was committed or shown, and no picture was judged.
- Commit to latch, and any presented composed frame.
- A run pinned to one core (no `taskset`).
- An S3 frame for an opaque overlay without the refresh.
- Sizes between those run, and the frame after an idle period.

## Left as found

Governor read back as `ondemand`; no `drm-harness`, runner or wrapper process left; the temporary directory removed; no
package installed, no module loaded, no display client stopped, no reboot, no boot, udev or DRM setting changed
(observed 2026-12-31).
