# precompose-bench on the Verdin AM62P (Torizon OS): one frame with the overlay copied to heap first, observed 2026-12-31

`drm-harness precompose-bench --soc ti,am62p5 --output 1920x1080` on the Verdin AM62P (resource `verdin-am62p`) under
its running Torizon OS, on one Cortex-A53 core (cpu0): the three one-frame paths in one log, sizes 64x64, 256x256,
640x360, 960x540 and 1920x1080, kinds `opaque`, `premul100` and `premul25`. Two sets of 5 runs: under the governor as
found (`schedutil`) and under `performance`. `shadow-frame` blends from the mapped overlay, `shadow-frame-heapsrc` from
a heap overlay prepared before the timing, and `shadow-frame-copysrc` copies the mapped overlay to heap inside the timed
iteration and blends from that copy (option S3 of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md), read from source). Plan #504, item
`copysrc-am62p`. Build and run follow
[`precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) (not
modified).

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**. Board identifiers are not written here.

**`--output 1920x1080` gives full-size buffers on a 1024x600 panel, not a displayed frame**: no mode was set and nothing
was committed. Commit and latch are not included. This is CPU time on dumb buffers.
A CPU blend is not hardware composition: this is a non-milestone timing and it never counts toward M1, M2 or M3.

## Summary

Two periods are compared (both inferred), as on the earlier page: the frame period 16.667 ms of a hypothetical 60 Hz
display, and the panel's frame period 16.994 ms (58.843 Hz). Ratios and fits are inferred from observed times. The two
governors give the same answers except where stated.

- **Is `shadow-frame-copysrc` faster than `shadow-frame`? Yes, in all 15 cases under both governors.** Its median total
  is 0.451 to 0.506 times that of `shadow-frame` as found and 0.452 to 0.507 under `performance`, and in every case the
  ranges of the five per-run medians do not overlap. It is 1.480 to 1.744 times `shadow-frame-heapsrc`.
- **Does it fit where `shadow-frame-heapsrc` fits and `shadow-frame` does not? Not everywhere.**
  - By median (same for both governors and both periods) there are 2 such cases: `copysrc` fits in 256x256 `premul100`
    (8.5 ms) and **not** in 640x360 `premul25` (23.7 ms; heap 13.8 to 14.0 ms).
  - By largest iteration, `performance`, both periods: 4 such cases; `copysrc` fits in the three 256x256 kinds and not
    in 640x360 `premul25`.
  - By largest iteration, as found: at 16.667 ms there are 3 such cases (the three 256x256 kinds) and `copysrc` fits in
    all 3; at 16.994 ms there are 2 (256x256 `premul25` `shadow-frame` then fits, 16.904 ms). 640x360 `premul25` heap
    does not fit by largest iteration here (20.139 ms, one iteration of run 2).
- **Overlay copy against refresh** (two parts of the same `copysrc` iterations, ratio of medians): 0.978 to 1.010 as
  found, 0.986 to 1.009 under `performance`; run by run 0.956 to 1.036. The assumption of equal cost holds to about
  2 % by median (inferred).
- **960x540 and 1920x1080** fit with no path (30.8 ms and more by median).

## Which sizes fit

All fits inferred. "Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs
(one iteration of 500). A cell is "yes" when the time is at most the period.

| total | kind | sizes that fit 16.667 ms by median (both governors) | by largest iteration, as found | by largest iteration, `performance` |
| --- | --- | --- | --- | --- |
| `shadow-frame` | opaque | 64x64, 256x256 | 64x64 | 64x64 |
| `shadow-frame` | premul100 | 64x64 | 64x64 | 64x64 |
| `shadow-frame` | premul25 | 64x64, 256x256 | 64x64 | 64x64 |
| `shadow-frame-heapsrc` | opaque | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame-heapsrc` | premul100 | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame-heapsrc` | premul25 | 64x64, 256x256, 640x360 | 64x64, 256x256 | 64x64, 256x256, 640x360 |
| `shadow-frame-copysrc` | opaque | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame-copysrc` | premul100 | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame-copysrc` | premul25 | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256 |

Against the panel's 16.994 ms every entry is the same, except that as found `shadow-frame` `premul25` also fits at
256x256 by largest iteration (16.904 ms).

## Totals

Table 1: one-frame shadow blend totals under the governor as found (`schedutil`), median / largest iteration in ms, observed 2026-12-31; ratios of medians inferred.

| size | kind | shadow-frame blend total | shadow-frame-heapsrc blend total | shadow-frame-copysrc blend total | copysrc / shadow-frame | copysrc / heapsrc |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.978 / 1.808 | 0.311 / 0.872 | 0.485 / 1.178 | 0.496 | 1.559 |
| 64x64 | premul100 | 1.034 / 1.804 | 0.324 / 0.820 | 0.497 / 1.201 | 0.481 | 1.533 |
| 64x64 | premul25 | 0.897 / 1.611 | 0.232 / 0.765 | 0.404 / 1.006 | 0.451 | 1.744 |
| 256x256 | opaque | 16.429 / 18.400 | 5.513 / 6.490 | 8.280 / 9.652 | 0.504 | 1.502 |
| 256x256 | premul100 | 17.312 / 19.770 | 5.743 / 7.413 | 8.529 / 11.583 | 0.493 | 1.485 |
| 256x256 | premul25 | 14.958 / 16.904 | 4.012 / 5.122 | 6.825 / 8.431 | 0.456 | 1.701 |
| 640x360 | opaque | 56.617 / 59.310 | 18.734 / 21.721 | 28.651 / 31.332 | 0.506 | 1.529 |
| 640x360 | premul100 | 59.729 / 64.608 | 19.807 / 21.996 | 29.566 / 32.107 | 0.495 | 1.493 |
| 640x360 | premul25 | 51.623 / 54.330 | 13.955 / 20.139 | 23.692 / 26.665 | 0.459 | 1.698 |
| 960x540 | opaque | 127.003 / 132.018 | 41.658 / 44.600 | 63.655 / 68.971 | 0.501 | 1.528 |
| 960x540 | premul100 | 134.222 / 138.058 | 44.032 / 47.176 | 65.838 / 71.475 | 0.491 | 1.495 |
| 960x540 | premul25 | 115.950 / 120.104 | 30.874 / 36.353 | 52.708 / 56.136 | 0.455 | 1.707 |
| 1920x1080 | opaque | 506.190 / 526.070 | 163.454 / 170.678 | 251.916 / 265.125 | 0.498 | 1.541 |
| 1920x1080 | premul100 | 533.729 / 555.165 | 172.645 / 178.704 | 260.650 / 266.721 | 0.488 | 1.510 |
| 1920x1080 | premul25 | 462.665 / 485.195 | 122.311 / 129.820 | 209.784 / 215.794 | 0.453 | 1.715 |

Table 2: one-frame shadow blend totals under `performance`, median / largest iteration in ms, observed 2026-12-31; ratios of medians inferred.

| size | kind | shadow-frame blend total | shadow-frame-heapsrc blend total | shadow-frame-copysrc blend total | copysrc / shadow-frame | copysrc / heapsrc |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.964 / 1.642 | 0.310 / 0.832 | 0.486 / 1.114 | 0.504 | 1.564 |
| 64x64 | premul100 | 1.029 / 1.794 | 0.324 / 0.974 | 0.497 / 1.675 | 0.483 | 1.535 |
| 64x64 | premul25 | 0.893 / 1.562 | 0.233 / 0.715 | 0.405 / 0.992 | 0.453 | 1.740 |
| 256x256 | opaque | 16.382 / 18.715 | 5.505 / 6.773 | 8.216 / 9.522 | 0.501 | 1.492 |
| 256x256 | premul100 | 17.248 / 19.169 | 5.724 / 7.145 | 8.474 / 9.939 | 0.491 | 1.480 |
| 256x256 | premul25 | 14.925 / 17.064 | 4.009 / 5.172 | 6.803 / 9.516 | 0.456 | 1.697 |
| 640x360 | opaque | 56.394 / 59.985 | 18.684 / 21.851 | 28.592 / 32.436 | 0.507 | 1.530 |
| 640x360 | premul100 | 59.489 / 63.253 | 19.769 / 24.584 | 29.524 / 39.981 | 0.496 | 1.493 |
| 640x360 | premul25 | 51.439 / 55.300 | 13.807 / 15.666 | 23.664 / 25.989 | 0.460 | 1.714 |
| 960x540 | opaque | 126.383 / 131.512 | 41.573 / 44.588 | 63.463 / 73.737 | 0.502 | 1.527 |
| 960x540 | premul100 | 133.649 / 139.760 | 43.903 / 46.631 | 65.871 / 68.708 | 0.493 | 1.500 |
| 960x540 | premul25 | 115.697 / 123.193 | 30.829 / 33.384 | 52.742 / 56.620 | 0.456 | 1.711 |
| 1920x1080 | opaque | 504.784 / 519.223 | 163.325 / 170.032 | 250.995 / 263.419 | 0.497 | 1.537 |
| 1920x1080 | premul100 | 532.904 / 568.892 | 172.532 / 178.722 | 259.466 / 268.398 | 0.487 | 1.504 |
| 1920x1080 | premul25 | 461.219 / 480.327 | 121.803 / 131.591 | 208.365 / 215.906 | 0.452 | 1.711 |

Table 3: fits of the shadow blend totals in the frame period 16.667 ms, as found: by median, then by largest iteration, observed 2026-12-31; fits inferred.

| size | kind | shadow-frame | shadow-frame-heapsrc | shadow-frame-copysrc |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | yes, yes | yes, yes | yes, yes |
| 64x64 | premul100 | yes, yes | yes, yes | yes, yes |
| 64x64 | premul25 | yes, yes | yes, yes | yes, yes |
| 256x256 | opaque | yes, no | yes, yes | yes, yes |
| 256x256 | premul100 | no, no | yes, yes | yes, yes |
| 256x256 | premul25 | yes, no | yes, yes | yes, yes |
| 640x360 | opaque | no, no | no, no | no, no |
| 640x360 | premul100 | no, no | no, no | no, no |
| 640x360 | premul25 | no, no | yes, no | no, no |
| 960x540 | opaque | no, no | no, no | no, no |
| 960x540 | premul100 | no, no | no, no | no, no |
| 960x540 | premul25 | no, no | no, no | no, no |
| 1920x1080 | opaque | no, no | no, no | no, no |
| 1920x1080 | premul100 | no, no | no, no | no, no |
| 1920x1080 | premul25 | no, no | no, no | no, no |

Table 4: fits of the shadow blend totals in the frame period 16.667 ms, `performance`: by median, then by largest iteration, observed 2026-12-31; fits inferred.

| size | kind | shadow-frame | shadow-frame-heapsrc | shadow-frame-copysrc |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | yes, yes | yes, yes | yes, yes |
| 64x64 | premul100 | yes, yes | yes, yes | yes, yes |
| 64x64 | premul25 | yes, yes | yes, yes | yes, yes |
| 256x256 | opaque | yes, no | yes, yes | yes, yes |
| 256x256 | premul100 | no, no | yes, yes | yes, yes |
| 256x256 | premul25 | yes, no | yes, yes | yes, yes |
| 640x360 | opaque | no, no | no, no | no, no |
| 640x360 | premul100 | no, no | no, no | no, no |
| 640x360 | premul25 | no, no | yes, yes | no, no |
| 960x540 | opaque | no, no | no, no | no, no |
| 960x540 | premul100 | no, no | no, no | no, no |
| 960x540 | premul25 | no, no | no, no | no, no |
| 1920x1080 | opaque | no, no | no, no | no, no |
| 1920x1080 | premul100 | no, no | no, no | no, no |
| 1920x1080 | premul25 | no, no | no, no | no, no |

## Parts of the copied-source path

`source` is the copy of the overlay from its mapping to heap. Each column has its own median, so the parts need not add
up to the total.

Table 5: parts of the shadow-frame-copysrc blend path, as found, medians in ms, observed 2026-12-31; "source / refresh" inferred.

| size | kind | refresh | source | blend | copy | total | source / refresh |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.1724 | 0.1709 | 0.133 | 0.0065 | 0.485 | 0.991 |
| 64x64 | premul100 | 0.1721 | 0.1705 | 0.147 | 0.0062 | 0.497 | 0.991 |
| 64x64 | premul25 | 0.1718 | 0.1699 | 0.055 | 0.0069 | 0.404 | 0.989 |
| 256x256 | opaque | 2.7776 | 2.7465 | 2.368 | 0.3124 | 8.280 | 0.989 |
| 256x256 | premul100 | 2.7967 | 2.7366 | 2.612 | 0.3167 | 8.529 | 0.978 |
| 256x256 | premul25 | 2.7715 | 2.7607 | 0.948 | 0.2920 | 6.825 | 0.996 |
| 640x360 | opaque | 9.6495 | 9.6716 | 8.294 | 0.7853 | 28.651 | 1.002 |
| 640x360 | premul100 | 9.6117 | 9.7046 | 9.239 | 0.7883 | 29.566 | 1.010 |
| 640x360 | premul25 | 9.6232 | 9.6732 | 3.336 | 0.7767 | 23.692 | 1.005 |
| 960x540 | opaque | 21.8488 | 21.9011 | 18.151 | 1.6201 | 63.655 | 1.002 |
| 960x540 | premul100 | 21.9091 | 21.8110 | 20.416 | 1.6446 | 65.838 | 0.996 |
| 960x540 | premul25 | 21.8637 | 21.9140 | 7.399 | 1.6270 | 52.708 | 1.002 |
| 1920x1080 | opaque | 87.2023 | 87.1342 | 70.882 | 5.7441 | 251.916 | 0.999 |
| 1920x1080 | premul100 | 87.1636 | 87.3714 | 80.038 | 5.2724 | 260.650 | 1.002 |
| 1920x1080 | premul25 | 87.1834 | 87.3725 | 29.020 | 5.2598 | 209.784 | 1.002 |

Table 6: parts of the shadow-frame-copysrc blend path, `performance`, medians in ms, observed 2026-12-31; "source / refresh" inferred.

| size | kind | refresh | source | blend | copy | total | source / refresh |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.1723 | 0.1707 | 0.133 | 0.0066 | 0.486 | 0.991 |
| 64x64 | premul100 | 0.1727 | 0.1703 | 0.147 | 0.0063 | 0.497 | 0.986 |
| 64x64 | premul25 | 0.1721 | 0.1698 | 0.055 | 0.0071 | 0.405 | 0.986 |
| 256x256 | opaque | 2.7558 | 2.7554 | 2.355 | 0.3114 | 8.216 | 1.000 |
| 256x256 | premul100 | 2.7775 | 2.7500 | 2.602 | 0.3125 | 8.474 | 0.990 |
| 256x256 | premul25 | 2.7751 | 2.7530 | 0.948 | 0.2919 | 6.803 | 0.992 |
| 640x360 | opaque | 9.5945 | 9.6654 | 8.277 | 0.7774 | 28.592 | 1.007 |
| 640x360 | premul100 | 9.5882 | 9.6720 | 9.196 | 0.7872 | 29.524 | 1.009 |
| 640x360 | premul25 | 9.5893 | 9.6306 | 3.322 | 0.7761 | 23.664 | 1.004 |
| 960x540 | opaque | 21.8357 | 21.8671 | 18.124 | 1.6180 | 63.463 | 1.001 |
| 960x540 | premul100 | 21.8243 | 21.9324 | 20.366 | 1.6342 | 65.871 | 1.005 |
| 960x540 | premul25 | 21.8997 | 21.8930 | 7.360 | 1.6000 | 52.742 | 1.000 |
| 1920x1080 | opaque | 87.0737 | 87.0334 | 70.803 | 5.7227 | 250.995 | 1.000 |
| 1920x1080 | premul100 | 86.9102 | 87.1706 | 79.893 | 5.2999 | 259.466 | 1.003 |
| 1920x1080 | premul25 | 86.9107 | 87.0130 | 28.965 | 5.2454 | 208.365 | 1.001 |

The options note says S3 beats S1 when the overlay copy costs less than the mapped-source blend minus the heap-source
blend. With the `source` part and the two blend parts of these logs that holds in all 15 cases under both governors
(inferred; 640x360 `premul25` as found: 9.673 ms against 37.796 ms).

The per-run spread of a total, (max - min) / median of the per-run medians, is at most 6.0 % as found and 8.6 % under
`performance`, both at 64x64 (inferred). The medians of the two governors differ by about 1 % or less (inferred): the
clock was at its maximum in every sample of both sets.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `108dabc18d77` (tip of `main` in the task's clone; the remote could not be read, so a newer tip is not ruled out) | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 of the binary and the scripts equal on host and board ([`raw/binaries.sha256`](precompose-bench-copysrc-verdin-am62p-2026-12-31/raw/binaries.sha256)) | observed 2026-12-31 |
| Transfer | scp into one `mktemp -d` directory in the session user's home (on disk), removed at the end | observed 2026-12-31 |
| Board / OS / kernel | Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), kernel 6.6.138-7.6.1. Up 6 minutes at the first login (what booted it: not measured); not rebooted by this session: same boot id before and after | observed 2026-12-31 |
| Torizon check | `scripts/am62p-torizon-check.sh` before the sets and after the clean-up (02:22:11Z): `TORIZON UP` both times, R5F `offline` ([before](precompose-bench-copysrc-verdin-am62p-2026-12-31/raw/torizon-check-before.txt), [after](precompose-bench-copysrc-verdin-am62p-2026-12-31/raw/torizon-check-after.txt); boot id lines removed) | observed 2026-12-31 |
| Panel | `LVDS-1`, mode `1024x600` | observed 2026-12-31 |
| Display client | **running**: the `slint-fx-demo` container (process `shader-effects`), not stopped. CPU load over the two sets 88 % of one core (process ticks every 10 s, 419 samples). It is not pinned; the samples never found it last on the bench's cpu0. A `tailscale` container was also up | observed 2026-12-31 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 --output 1920x1080 --sizes 64x64,256x256,640x360,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`; 100 iterations (default) | observed 2026-12-31 |
| Runner | `precompose-bench-board-run.sh --runs 5 --cpu 0`, one label per governor, from [`raw/wrap.sh.txt`](precompose-bench-copysrc-verdin-am62p-2026-12-31/raw/wrap.sh.txt) run as a transient systemd unit (`sudo systemd-run --collect --uid=torizon`, on cpu1-3). The wrapper pins and restores the governor with `sudo`, so the runner's own files say `pin=not requested` and `restore=not-pinned` | observed 2026-12-31 |
| Before the sets | one short check, `--sizes 64x64 --iterations 5`, same three paths: exit 0 (not used in any figure) | observed 2026-12-31 |
| Time | as found 01:12:03 to 01:47:02 UTC; `performance` 01:47:03 to 02:21:55 UTC; about 7 minutes per run | observed 2026-12-31 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock and temperature

SoC temperature over both sets: 77.1 to 83.3 °C (observed 2026-12-31).

| Moment (UTC) | governor | clock kHz | temperature, SoC zones main0, main1, main2 | Tag |
| --- | --- | --- | --- | --- |
| before the set as found, 01:12:03 | `schedutil` | 1400000 | 78.1, 78.5, 78.3 °C | observed 2026-12-31 |
| during it, 2050 samples, one per second | not sampled | 1400000 in all (the maximum) | 77.1 to 81.4 °C over the three zones | observed 2026-12-31 |
| after the set as found, 01:47:02 | `schedutil` | 1400000 | 81.2, 80.8, 80.0 °C | observed 2026-12-31 |
| pinned, before the `performance` set, 01:47:02 | `performance` | 1400000 | 80.8, 81.2, 81.0 °C | observed 2026-12-31 |
| during it, 2043 samples | not sampled | 1400000 in all | 79.8 to 83.3 °C | observed 2026-12-31 |
| pinned, after it, 02:21:55 | `performance` | 1400000 | 82.3, 81.7, 81.7 °C | observed 2026-12-31 |
| after restore, 02:21:55 | `schedutil` | 1400000 | 81.6, 82.5, 81.7 °C | observed 2026-12-31 |

`time_in_state` of the policy grew by a few ticks below 1400000 kHz during the set as found (5 at 1250000, 2 at 200000,
1 at 1000000) and only at 1400000 kHz during the `performance` set (files in `raw/`, observed 2026-12-31). Pin and restore
lines: `PIN performance`, `RESTORE schedutil ok`.

## Runs, pixel checks and verdict lines

Each set: 5 of 5 runs `status=ok`, `runs_ok=5`, exit 0, every `.err` empty (observed 2026-12-31;
[`a53-found.DONE`](precompose-bench-copysrc-verdin-am62p-2026-12-31/raw/a53-found.DONE), [`a53-performance.DONE`](precompose-bench-copysrc-verdin-am62p-2026-12-31/raw/a53-performance.DONE)). A one-frame case
fails the run unless its pixel check holds (read from source, `tools/drm-harness/src/precompose.rs`), so every case
passed it (inferred).

```
precompose-bench-runs.py, a53-found:       Verdict: OK, 5 runs, 195 cases
precompose-bench-runs.py, a53-performance: Verdict: OK, 5 runs, 195 cases
each of the 10 logs (precompose-bench-summary.py): Verdict: OK, 195 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## Logs

In [`precompose-bench-copysrc-verdin-am62p-2026-12-31/`](precompose-bench-copysrc-verdin-am62p-2026-12-31/), for `found` and `performance`: `a53-<set>-run1.log` to `-run5.log` with summaries,
`a53-<set>-runs.md`, `a53-<set>-frame-fit-60hz.md` and `-panel.md` (`precompose-frame-fit.py`; its separate-sum columns
read `n/a` because the separate paths were not run), and `raw/` (runner meta, `.DONE`, snapshots, samples, pin, state
and restore files, stderr, demo load, `time_in_state`, Torizon checks, wrapper, hashes).

## Not measured

An idle gap before the frame; a display-locked schedule; another core; a path that skips the refresh for an opaque
overlay; other sizes; the display demo stopped; anything shown on the display; commit to latch; the mapping's cache
attribute; the separate shadow paths.

## Left as found

Governor read back as `schedutil`; no `drm-harness`, runner, sampler, wrapper or unit left; the temporary directory
removed; `slint-fx-demo` and `tailscale` with the same start times and restart counts; no failed unit; no package or
module installed, no display client stopped, no reboot, no other boot chain, no display setting changed (observed
2026-12-31).
