# One-frame CPU blend with the overlay copied to heap first on the NanoPC-T6 (RK3588): Cortex-A76 and Cortex-A55, observed 2026-12-31

`drm-harness precompose-bench --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc` on the NanoPC-T6 (resource
`nanopc-t6`), on one Cortex-A76 core (cpu4) and one Cortex-A55 core (cpu0), with the governor as found (`ondemand`) and
under `performance`. `shadow-frame-copysrc` copies the mapped overlay to heap inside the timed frame: refresh, overlay
copy, blend, copy back. It is source option S3 of [`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) §7.
Plan #504, item `copysrc-t6`. Earlier pages are not modified; the method is that of
[`precompose-bench-paced-nanopc-t6-2026-12-30.md`](precompose-bench-paced-nanopc-t6-2026-12-30.md), without pacing.

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

**CPU time only, on dumb buffers.** Nothing was displayed or committed. A CPU blend is not hardware composition. This is
non-milestone timing evidence and never counts toward M1, M2 or M3.

## Answers

Computed from Tables 1 to 8 (inferred). "copysrc" is the `shadow-frame-copysrc` total; "heapsrc" is
`shadow-frame-heapsrc` (the heap copy is made before the timing); "mapped" is `shadow-frame`.

**Is copysrc faster than shadow-frame?** Yes, on both cores, under both governors, at every size and kind (60 set-cases).
The ranges of the 5 per-run medians do not overlap in any of them, and the largest iteration is also lower in all 60.

| core | copysrc / shadow-frame, by median | copysrc / heapsrc, by median |
| --- | --- | --- |
| A76 | 0.21 to 0.35 | 1.13 to 1.52 (the 1.13 is one noisy heapsrc set, A76 256x256 premul100 as found; the others are 1.27 or more) |
| A55 | 0.45 to 0.54 | 1.44 to 1.72 |

**Does copysrc fit where heapsrc fits and shadow-frame does not?** The frame period is 16.667 ms.

- **A76: yes, in every such case**, by median and by largest iteration, under both governors. The cases are 1920x120
  opaque and premul100, and 960x540 of all three kinds.
- **A55: not in every case.** By median the cases are 1920x120 of all three kinds. copysrc fits opaque (16.297 ms, 0.370 ms
  under the period) and premul25 (12.66 ms under the as-found governor) but **not premul100** (16.737 and 16.733 ms,
  about 0.07 ms over), where heapsrc takes 11.54 ms.
- **A55 by largest iteration:** as found, heapsrc fits all three 1920x120 kinds and copysrc only premul25; one opaque
  iteration took 25.565 ms and premul100 reached 26.093 ms. Under `performance`, premul25 fits and premul100 does not
  (16.997 ms); the opaque copysrc maximum (16.501 ms) fits while the heapsrc one does not (20.521 ms, one set of 500
  iterations each).

**Does the overlay copy cost the same as the refresh?** Yes, within a few percent. The `source` part over the `refresh`
part of the same frame is 0.95 to 1.05 on the A76 and 0.99 to 1.01 on the A55 (inferred; Tables 2, 4, 6, 8). The note's
assumption holds on this board for these sizes.

## Sizes that fit the frame period

Frame period 16.667 ms. By size asked. The medians give the same sizes under both governors. Observed times, fits inferred.

| core | kind | shadow-frame, median | heapsrc, median | copysrc, median |
| --- | --- | --- | --- | --- |
| A76 | opaque, premul100 | 64x64, 256x256 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |
| A76 | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |
| A55 | opaque, premul25 | 64x64, 256x256 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| A55 | premul100 | 64x64, 256x256 | 64x64, 256x256, 1920x120 | 64x64, 256x256 |

No size asked at 1920x1080 fits on either core. By largest iteration the A76 sizes are the same as by median. The A55
differs at 1920x120:

| A55 1920x120 by largest iteration | shadow-frame fits | heapsrc fits | copysrc fits |
| --- | --- | --- | --- |
| opaque, as found / performance | no / no | yes / no | no / yes |
| premul100, as found / performance | no / no | yes / yes | no / no |
| premul25, as found / performance | no / no | yes / yes | yes / yes |

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `48207f01`, harness and scripts unchanged | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1` on host and board. Runner sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`, conditions script `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, the same on both | observed 2026-12-31 |
| Board / kernel | NanoPC-T6, `6.18.55-current-rockchip64`; not rebooted (uptime about 8 h before the first set) | observed 2026-12-31 |
| DRM device, mode, period | `/dev/dri/card0`; mode 1920x1080, pixel clock 148500 kHz, total 2200x1125 (DRM debugfs `state`, read before the sets) | observed 2026-12-30 |
| Refresh rate and frame period | 148500000 / (2200 x 1125) = 60.000 Hz, frame period 16.667 ms | inferred |
| Command | `drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`; default 100 iterations; kinds opaque, premul100, premul25; 195 `BENCH` lines per log | observed 2026-12-31 |
| Method | [`raw/run-sets.sh`](precompose-bench-copysrc-nanopc-t6-2026-12-31/raw/run-sets.sh), started with `nohup setsid`: four sets of 5 runs one after the other, A76 as found, A76 `performance`, A55 as found, A55 `performance`, each through `precompose-bench-board-run.sh` (`taskset -c 4` or `-c 0`; `--pin-governor` for the `performance` sets; sample interval 0.5 s); runner and sampler started on cpu6 | observed 2026-12-31 |
| Display client | none: `display-manager` inactive in all 12 listings; `fuser` listed no holder of `card0`, `card1` or `renderD128` before or after any set, and only the bench itself about 60 s into each set. Nothing was stopped | observed 2026-12-31 |
| Result | 4 sets `status=ok`, 20 runs, all exit 0, stderr empty | observed 2026-12-31 |
| Mapping attribute | not measured | not measured |
| Left as found | governors `ondemand` on all three policies, read back after the temporary directory was removed; directory removed; no bench or driver process left; no DRM node held; `display-manager` still inactive; no package, module, reboot, DRM, boot or udev change | observed 2026-12-31 |

### Governor, clock and temperature per set

Governors are those of policy0 (cpu0-3), policy4 (cpu4-5) and policy6 (cpu6-7). Before and after every set all three were
`ondemand`. "Clock during" is the benched core's `scaling_cur_freq` about every 0.5 s (count of samples in brackets).
Temperatures are the 7 SoC thermal zones; SoC temperature stayed between 49.9 °C and 58.2 °C. All values observed 2026-12-31.

| set | governor during, benched policy | clock before, policy0/4/6 MHz | clock during | clock after, policy0/4/6 MHz | temperature before / during / after °C |
| --- | --- | --- | --- | --- | --- |
| A76 as found | `ondemand` | 1800/408/408 | 2400 (956), 408 (1) | 600/2400/408 | 49.9-50.8 / 49.9-57.3 / 55.5-56.4 |
| A76 performance | `performance` | 1800/408/408 | 2400 (963) | 408/408/600 | 54.5-55.5 / 54.5-58.2 / 55.5-56.4 |
| A55 as found | `ondemand` | 1800/408/408 | 1800 (2290) | 1800/408/816 | 54.5-55.5 / 53.6-56.4 / 53.6-54.5 |
| A55 performance | `performance` | 1800/408/408 | 1800 (2290) | 408/408/408 | 53.6-54.5 / 53.6-57.3 / 54.5 |

PIN and RESTORE lines, the same for both `performance` sets (`raw/*-pin.txt`, `raw/*-restore.txt`):

```
PIN performance
RESTORE ondemand ok
```

### Verdict lines

`python3 -I scripts/precompose-bench-runs.py` (`bench-<set>-runs.txt`):

```
a76-asfound:  Verdict: OK, 5 runs, 195 cases
a76-perf:     Verdict: OK, 5 runs, 195 cases
a55-asfound:  Verdict: OK, 5 runs, 195 cases
a55-perf:     Verdict: OK, 5 runs, 195 cases
```

`precompose-bench-summary.py` on each of the 20 logs (`-summary.txt`): `Verdict: OK, 195 cases parsed from a well-formed
v1 log; timings only, not a display result.` The bench checks the blended pixels of each one-frame case, and for
`copysrc` the heap copy of the overlay, and fails the run if they are wrong; every run exited 0 (read from source,
observed 2026-12-31). `precompose-frame-fit.py --refresh-hz 60` (`-frame-fit.txt`) exited 0 for all four sets.

Raw files are in [`precompose-bench-copysrc-nanopc-t6-2026-12-31/`](precompose-bench-copysrc-nanopc-t6-2026-12-31/): logs
`bench-<core>-<asfound|perf>-runN.log`, their summaries, runs and fit outputs, and `raw/` (runner metadata, `.DONE`
files, stderr, snapshots, PIN, RESTORE and state files, samples, client and governor listings, driver script).

## Tables

The total is one timed iteration from its first to its last clock read. Median is the median of the 5 per-run medians;
the largest iteration is the largest `ns_max` of the 5 runs. Each part line has its own median, so the parts need not add up
to the total.

Table 1: one-frame blend totals on Cortex-A76 (cpu4), governor as found (`ondemand`), 5 runs, frame period 16.667 ms, observed 2026-12-31T00:00:11Z to 2026-12-31T00:06:45Z; ratios and fits inferred. Each total is median / largest iteration in ms; "fits" is by median / by largest iteration.

| size | kind | shadow-frame ms | shadow-frame-heapsrc ms | shadow-frame-copysrc ms | copysrc/shadow-frame | copysrc/heapsrc | shadow-frame fits | heapsrc fits | copysrc fits |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.336 / 0.491 | 0.069 / 0.185 | 0.094 / 0.149 | 0.28 | 1.37 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | 0.363 / 0.472 | 0.063 / 0.181 | 0.081 / 0.248 | 0.22 | 1.29 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | 0.159 / 0.216 | 0.036 / 0.057 | 0.055 / 0.098 | 0.34 | 1.51 | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | 5.349 / 6.612 | 0.949 / 1.114 | 1.230 / 1.577 | 0.23 | 1.30 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | 5.633 / 6.984 | 1.129 / 1.264 | 1.279 / 1.623 | 0.23 | 1.13 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | 2.528 / 3.224 | 0.561 / 0.758 | 0.840 / 1.198 | 0.33 | 1.50 | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | 18.834 / 23.031 | 3.292 / 3.900 | 4.260 / 5.211 | 0.23 | 1.29 | no / no | yes / yes | yes / yes |
| 1920x120 | premul100 | 19.740 / 24.241 | 3.472 / 4.128 | 4.439 / 5.461 | 0.22 | 1.28 | no / no | yes / yes | yes / yes |
| 1920x120 | premul25 | 8.874 / 11.163 | 1.972 / 2.556 | 2.934 / 3.952 | 0.33 | 1.49 | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | 42.658 / 52.218 | 7.627 / 9.030 | 10.087 / 12.341 | 0.24 | 1.32 | no / no | yes / yes | yes / yes |
| 960x540 | premul100 | 44.898 / 55.211 | 8.074 / 9.545 | 10.331 / 12.803 | 0.23 | 1.28 | no / no | yes / yes | yes / yes |
| 960x540 | premul25 | 20.090 / 25.293 | 4.574 / 5.970 | 6.851 / 9.079 | 0.34 | 1.50 | no / no | yes / yes | yes / yes |
| 1920x1080 | opaque | 181.123 / 207.690 | 29.962 / 34.687 | 38.750 / 46.557 | 0.21 | 1.29 | no / no | no / no | no / no |
| 1920x1080 | premul100 | 197.079 / 229.664 | 32.003 / 37.096 | 40.885 / 49.096 | 0.21 | 1.28 | no / no | no / no | no / no |
| 1920x1080 | premul25 | 84.071 / 102.881 | 18.056 / 23.022 | 27.031 / 34.940 | 0.32 | 1.50 | no / no | no / no | no / no |

Table 2: parts of the shadow-frame-copysrc blend frame on Cortex-A76 (cpu4), governor as found (`ondemand`), median of 5 run medians in ms, observed 2026-12-31T00:00:11Z to 2026-12-31T00:06:45Z; source/refresh inferred.

| size | kind | refresh ms | source (overlay copy) ms | blend ms | copy ms | shadow-frame-copysrc total ms | source/refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.019 | 0.018 | 0.038 | 0.003 | 0.094 | 0.95 |
| 64x64 | premul100 | 0.019 | 0.018 | 0.041 | 0.003 | 0.081 | 0.98 |
| 64x64 | premul25 | 0.019 | 0.018 | 0.014 | 0.003 | 0.055 | 0.97 |
| 256x256 | opaque | 0.285 | 0.278 | 0.609 | 0.058 | 1.230 | 0.98 |
| 256x256 | premul100 | 0.284 | 0.281 | 0.657 | 0.057 | 1.279 | 0.99 |
| 256x256 | premul25 | 0.280 | 0.279 | 0.223 | 0.059 | 0.840 | 1.00 |
| 1920x120 | opaque | 0.982 | 0.974 | 2.107 | 0.196 | 4.260 | 0.99 |
| 1920x120 | premul100 | 0.981 | 0.976 | 2.287 | 0.195 | 4.439 | 1.00 |
| 1920x120 | premul25 | 0.983 | 0.972 | 0.776 | 0.196 | 2.934 | 0.99 |
| 960x540 | opaque | 2.267 | 2.376 | 4.841 | 0.580 | 10.087 | 1.05 |
| 960x540 | premul100 | 2.241 | 2.264 | 5.249 | 0.575 | 10.331 | 1.01 |
| 960x540 | premul25 | 2.258 | 2.214 | 1.783 | 0.594 | 6.851 | 0.98 |
| 1920x1080 | opaque | 8.762 | 8.750 | 19.012 | 2.143 | 38.750 | 1.00 |
| 1920x1080 | premul100 | 8.831 | 8.907 | 20.941 | 2.117 | 40.885 | 1.01 |
| 1920x1080 | premul25 | 8.859 | 8.872 | 7.176 | 2.067 | 27.031 | 1.00 |

Table 3: one-frame blend totals on Cortex-A76 (cpu4), `performance` governor, 5 runs, frame period 16.667 ms, observed 2026-12-31T00:08:31Z to 2026-12-31T00:15:09Z; ratios and fits inferred. Each total is median / largest iteration in ms; "fits" is by median / by largest iteration.

| size | kind | shadow-frame ms | shadow-frame-heapsrc ms | shadow-frame-copysrc ms | copysrc/shadow-frame | copysrc/heapsrc | shadow-frame fits | heapsrc fits | copysrc fits |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.336 / 0.422 | 0.060 / 0.086 | 0.079 / 0.151 | 0.23 | 1.30 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | 0.352 / 0.462 | 0.063 / 0.091 | 0.081 / 0.113 | 0.23 | 1.29 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | 0.159 / 0.332 | 0.036 / 0.070 | 0.054 / 0.077 | 0.34 | 1.50 | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | 5.356 / 6.587 | 0.949 / 1.218 | 1.232 / 1.522 | 0.23 | 1.30 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | 5.639 / 6.931 | 0.997 / 1.280 | 1.270 / 1.625 | 0.23 | 1.27 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | 3.110 / 3.252 | 0.560 / 0.790 | 0.842 / 1.195 | 0.27 | 1.50 | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | 18.897 / 23.008 | 3.296 / 3.873 | 4.275 / 5.207 | 0.23 | 1.30 | no / no | yes / yes | yes / yes |
| 1920x120 | premul100 | 19.751 / 24.182 | 3.501 / 4.132 | 4.459 / 5.509 | 0.23 | 1.27 | no / no | yes / yes | yes / yes |
| 1920x120 | premul25 | 8.890 / 11.210 | 1.968 / 2.530 | 2.943 / 4.019 | 0.33 | 1.50 | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | 42.576 / 52.205 | 7.776 / 9.134 | 10.084 / 12.436 | 0.24 | 1.30 | no / no | yes / yes | yes / yes |
| 960x540 | premul100 | 44.870 / 55.174 | 8.093 / 9.650 | 10.397 / 12.796 | 0.23 | 1.28 | no / no | yes / yes | yes / yes |
| 960x540 | premul25 | 20.180 / 25.434 | 4.608 / 5.917 | 6.991 / 9.186 | 0.35 | 1.52 | no / no | yes / yes | yes / yes |
| 1920x1080 | opaque | 180.394 / 207.346 | 29.919 / 34.534 | 38.793 / 46.532 | 0.22 | 1.30 | no / no | no / no | no / no |
| 1920x1080 | premul100 | 191.090 / 227.587 | 32.220 / 37.502 | 41.508 / 51.147 | 0.22 | 1.29 | no / no | no / no | no / no |
| 1920x1080 | premul25 | 84.299 / 102.939 | 18.119 / 22.641 | 26.941 / 34.770 | 0.32 | 1.49 | no / no | no / no | no / no |

Table 4: parts of the shadow-frame-copysrc blend frame on Cortex-A76 (cpu4), `performance` governor, median of 5 run medians in ms, observed 2026-12-31T00:08:31Z to 2026-12-31T00:15:09Z; source/refresh inferred.

| size | kind | refresh ms | source (overlay copy) ms | blend ms | copy ms | shadow-frame-copysrc total ms | source/refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.019 | 0.018 | 0.038 | 0.003 | 0.079 | 0.98 |
| 64x64 | premul100 | 0.019 | 0.018 | 0.041 | 0.003 | 0.081 | 0.98 |
| 64x64 | premul25 | 0.019 | 0.018 | 0.014 | 0.003 | 0.054 | 0.98 |
| 256x256 | opaque | 0.284 | 0.279 | 0.610 | 0.058 | 1.232 | 0.98 |
| 256x256 | premul100 | 0.283 | 0.279 | 0.652 | 0.057 | 1.270 | 0.99 |
| 256x256 | premul25 | 0.280 | 0.280 | 0.223 | 0.059 | 0.842 | 1.00 |
| 1920x120 | opaque | 0.983 | 0.977 | 2.112 | 0.197 | 4.275 | 0.99 |
| 1920x120 | premul100 | 0.983 | 0.979 | 2.295 | 0.200 | 4.459 | 1.00 |
| 1920x120 | premul25 | 0.985 | 0.976 | 0.782 | 0.199 | 2.943 | 0.99 |
| 960x540 | opaque | 2.259 | 2.371 | 4.849 | 0.574 | 10.084 | 1.05 |
| 960x540 | premul100 | 2.248 | 2.279 | 5.271 | 0.591 | 10.397 | 1.01 |
| 960x540 | premul25 | 2.308 | 2.277 | 1.797 | 0.619 | 6.991 | 0.99 |
| 1920x1080 | opaque | 8.772 | 8.791 | 19.037 | 2.142 | 38.793 | 1.00 |
| 1920x1080 | premul100 | 8.904 | 8.934 | 20.967 | 2.130 | 41.508 | 1.00 |
| 1920x1080 | premul25 | 8.835 | 8.837 | 7.163 | 2.086 | 26.941 | 1.00 |

Table 5: one-frame blend totals on Cortex-A55 (cpu0), governor as found (`ondemand`), 5 runs, frame period 16.667 ms, observed 2026-12-31T00:16:52Z to 2026-12-31T00:32:36Z; ratios and fits inferred. Each total is median / largest iteration in ms; "fits" is by median / by largest iteration.

| size | kind | shadow-frame ms | shadow-frame-heapsrc ms | shadow-frame-copysrc ms | copysrc/shadow-frame | copysrc/heapsrc | shadow-frame fits | heapsrc fits | copysrc fits |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.561 / 0.667 | 0.204 / 0.369 | 0.304 / 0.473 | 0.54 | 1.49 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | 0.594 / 0.745 | 0.215 / 0.391 | 0.314 / 0.474 | 0.53 | 1.46 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | 0.502 / 0.668 | 0.141 / 0.293 | 0.241 / 0.396 | 0.48 | 1.71 | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | 8.961 / 9.116 | 3.199 / 3.354 | 4.726 / 4.930 | 0.53 | 1.48 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | 9.468 / 9.666 | 3.347 / 7.393 | 4.869 / 5.061 | 0.51 | 1.45 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | 8.002 / 8.305 | 2.182 / 2.360 | 3.710 / 3.883 | 0.46 | 1.70 | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | 31.240 / 31.495 | 11.055 / 11.323 | 16.297 / 25.565 | 0.52 | 1.47 | no / no | yes / yes | yes / no |
| 1920x120 | premul100 | 32.968 / 42.271 | 11.539 / 11.733 | 16.737 / 26.093 | 0.51 | 1.45 | no / no | yes / yes | no / no |
| 1920x120 | premul25 | 27.913 / 28.156 | 7.476 / 7.677 | 12.664 / 12.875 | 0.45 | 1.69 | no / no | yes / yes | yes / yes |
| 960x540 | opaque | 70.414 / 71.054 | 25.131 / 25.763 | 36.667 / 37.309 | 0.52 | 1.46 | no / no | no / no | no / no |
| 960x540 | premul100 | 74.405 / 75.044 | 26.365 / 26.826 | 37.989 / 38.459 | 0.51 | 1.44 | no / no | no / no | no / no |
| 960x540 | premul25 | 62.973 / 63.631 | 17.147 / 17.452 | 28.776 / 38.354 | 0.46 | 1.68 | no / no | no / no | no / no |
| 1920x1080 | opaque | 280.378 / 290.052 | 98.990 / 99.442 | 145.918 / 146.265 | 0.52 | 1.47 | no / no | no / no | no / no |
| 1920x1080 | premul100 | 296.034 / 305.478 | 103.758 / 104.124 | 151.842 / 152.247 | 0.51 | 1.46 | no / no | no / no | no / no |
| 1920x1080 | premul25 | 251.617 / 261.401 | 68.128 / 68.651 | 117.258 / 118.029 | 0.47 | 1.72 | no / no | no / no | no / no |

Table 6: parts of the shadow-frame-copysrc blend frame on Cortex-A55 (cpu0), governor as found (`ondemand`), median of 5 run medians in ms, observed 2026-12-31T00:16:52Z to 2026-12-31T00:32:36Z; source/refresh inferred.

| size | kind | refresh ms | source (overlay copy) ms | blend ms | copy ms | shadow-frame-copysrc total ms | source/refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.099 | 0.099 | 0.102 | 0.004 | 0.304 | 1.00 |
| 64x64 | premul100 | 0.099 | 0.099 | 0.111 | 0.003 | 0.314 | 1.00 |
| 64x64 | premul25 | 0.099 | 0.100 | 0.038 | 0.004 | 0.241 | 1.00 |
| 256x256 | opaque | 1.516 | 1.521 | 1.618 | 0.064 | 4.726 | 1.00 |
| 256x256 | premul100 | 1.517 | 1.520 | 1.764 | 0.063 | 4.869 | 1.00 |
| 256x256 | premul25 | 1.517 | 1.520 | 0.599 | 0.064 | 3.710 | 1.00 |
| 1920x120 | opaque | 5.283 | 5.272 | 5.599 | 0.126 | 16.297 | 1.00 |
| 1920x120 | premul100 | 5.274 | 5.233 | 6.088 | 0.127 | 16.737 | 0.99 |
| 1920x120 | premul25 | 5.234 | 5.214 | 2.067 | 0.127 | 12.664 | 1.00 |
| 960x540 | opaque | 11.479 | 11.405 | 12.970 | 0.747 | 36.667 | 0.99 |
| 960x540 | premul100 | 11.528 | 11.487 | 14.105 | 0.833 | 37.989 | 1.00 |
| 960x540 | premul25 | 11.625 | 11.589 | 4.752 | 0.806 | 28.776 | 1.00 |
| 1920x1080 | opaque | 46.630 | 46.576 | 51.377 | 1.265 | 145.918 | 1.00 |
| 1920x1080 | premul100 | 47.194 | 47.176 | 56.115 | 1.307 | 151.842 | 1.00 |
| 1920x1080 | premul25 | 48.260 | 48.723 | 19.040 | 1.287 | 117.258 | 1.01 |

Table 7: one-frame blend totals on Cortex-A55 (cpu0), `performance` governor, 5 runs, frame period 16.667 ms, observed 2026-12-31T00:36:33Z to 2026-12-31T00:52:16Z; ratios and fits inferred. Each total is median / largest iteration in ms; "fits" is by median / by largest iteration.

| size | kind | shadow-frame ms | shadow-frame-heapsrc ms | shadow-frame-copysrc ms | copysrc/shadow-frame | copysrc/heapsrc | shadow-frame fits | heapsrc fits | copysrc fits |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.561 / 0.684 | 0.204 / 0.365 | 0.304 / 0.484 | 0.54 | 1.49 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | 0.594 / 0.664 | 0.215 / 0.424 | 0.314 / 0.404 | 0.53 | 1.46 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | 0.503 / 0.576 | 0.141 / 0.292 | 0.241 / 0.403 | 0.48 | 1.71 | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | 8.957 / 9.114 | 3.202 / 3.379 | 4.722 / 4.920 | 0.53 | 1.47 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | 9.460 / 9.646 | 3.344 / 3.497 | 4.870 / 5.802 | 0.51 | 1.46 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | 8.007 / 8.181 | 2.181 / 2.366 | 3.708 / 3.909 | 0.46 | 1.70 | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | 31.229 / 40.427 | 11.061 / 20.521 | 16.297 / 16.501 | 0.52 | 1.47 | no / no | yes / no | yes / yes |
| 1920x120 | premul100 | 32.953 / 42.111 | 11.535 / 11.767 | 16.733 / 16.997 | 0.51 | 1.45 | no / no | yes / yes | no / no |
| 1920x120 | premul25 | 27.911 / 37.216 | 7.475 / 7.679 | 12.653 / 12.896 | 0.45 | 1.69 | no / no | yes / yes | yes / yes |
| 960x540 | opaque | 70.402 / 71.106 | 25.130 / 25.968 | 36.652 / 39.141 | 0.52 | 1.46 | no / no | no / no | no / no |
| 960x540 | premul100 | 74.422 / 74.999 | 26.323 / 26.816 | 37.899 / 38.390 | 0.51 | 1.44 | no / no | no / no | no / no |
| 960x540 | premul25 | 62.970 / 63.531 | 17.099 / 26.635 | 28.770 / 30.409 | 0.46 | 1.68 | no / no | no / no | no / no |
| 1920x1080 | opaque | 280.337 / 290.029 | 98.980 / 99.238 | 145.864 / 146.168 | 0.52 | 1.47 | no / no | no / no | no / no |
| 1920x1080 | premul100 | 296.007 / 305.809 | 103.775 / 104.169 | 151.763 / 152.162 | 0.51 | 1.46 | no / no | no / no | no / no |
| 1920x1080 | premul25 | 251.632 / 261.342 | 68.102 / 68.714 | 117.195 / 117.805 | 0.47 | 1.72 | no / no | no / no | no / no |

Table 8: parts of the shadow-frame-copysrc blend frame on Cortex-A55 (cpu0), `performance` governor, median of 5 run medians in ms, observed 2026-12-31T00:36:33Z to 2026-12-31T00:52:16Z; source/refresh inferred.

| size | kind | refresh ms | source (overlay copy) ms | blend ms | copy ms | shadow-frame-copysrc total ms | source/refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.099 | 0.100 | 0.102 | 0.004 | 0.304 | 1.01 |
| 64x64 | premul100 | 0.099 | 0.100 | 0.111 | 0.004 | 0.314 | 1.01 |
| 64x64 | premul25 | 0.099 | 0.100 | 0.038 | 0.004 | 0.241 | 1.01 |
| 256x256 | opaque | 1.517 | 1.519 | 1.618 | 0.064 | 4.722 | 1.00 |
| 256x256 | premul100 | 1.517 | 1.518 | 1.764 | 0.063 | 4.870 | 1.00 |
| 256x256 | premul25 | 1.517 | 1.519 | 0.598 | 0.064 | 3.708 | 1.00 |
| 1920x120 | opaque | 5.281 | 5.269 | 5.599 | 0.126 | 16.297 | 1.00 |
| 1920x120 | premul100 | 5.272 | 5.235 | 6.087 | 0.127 | 16.733 | 0.99 |
| 1920x120 | premul25 | 5.244 | 5.224 | 2.066 | 0.127 | 12.653 | 1.00 |
| 960x540 | opaque | 11.514 | 11.406 | 12.963 | 0.771 | 36.652 | 0.99 |
| 960x540 | premul100 | 11.503 | 11.495 | 14.107 | 0.764 | 37.899 | 1.00 |
| 960x540 | premul25 | 11.627 | 11.583 | 4.752 | 0.806 | 28.770 | 1.00 |
| 1920x1080 | opaque | 46.603 | 46.547 | 51.375 | 1.262 | 145.864 | 1.00 |
| 1920x1080 | premul100 | 47.192 | 47.159 | 56.073 | 1.307 | 151.763 | 1.00 |
| 1920x1080 | premul25 | 48.208 | 48.700 | 19.035 | 1.291 | 117.195 | 1.01 |
## Not measured

A presented frame, commit to latch, producer time, the mapping attribute, a paced run (an idle gap before each frame),
other overlay sizes, the other A76 and A55 cores, the effect of a compositor's other load, and hardware performance
counters. Each set ran once, in a fixed order. The cause of the single long iterations is not measured.

A CPU blend is not hardware composition. These figures are non-milestone and the page never counts toward M1, M2 or M3.
