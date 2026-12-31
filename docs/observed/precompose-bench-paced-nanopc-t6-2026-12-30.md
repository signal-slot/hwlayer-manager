# One-frame CPU blend after an idle gap on the NanoPC-T6 (RK3588): paced against back to back, Cortex-A76 and Cortex-A55, observed 2026-12-30

`drm-harness precompose-bench --paths shadow-frame,shadow-frame-heapsrc` on the NanoPC-T6 (resource `nanopc-t6`), on one
Cortex-A76 core (cpu4) and one Cortex-A55 core (cpu0). Each set is run back to back and again with `--gap-us 16667`, so
that every timed iteration starts after a sleep, as in a compositor that blends once per period. Both are run with the
governor as found (`ondemand`) and under `performance`. Plan #504, item `paced-t6`. Earlier pages (not modified):
[`precompose-bench-nanopc-t6-2026-12-30.md`](precompose-bench-nanopc-t6-2026-12-30.md),
[`precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md`](precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

**CPU time only.** Nothing was displayed or committed. A CPU blend is not hardware composition. This is non-milestone
timing evidence and never counts toward M1, M2 or M3.

## What the gap is, and what it is not

- `--gap-us N` sleeps N microseconds before every timed iteration, outside the timed interval. N is a **minimum** sleep;
  timer slack and wake-up add to it (read from source, `tools/drm-harness/README.md`).
- The bench **does not prove that the core went idle** or lowered its clock. What was seen around it (cpuidle counters and
  clock samples, below) is per set, not per iteration.
- A paced iteration is one blend about every 16.667 ms plus the blend time, not one locked to a display's vblank.

## Summary

All points are computed from Tables 1 to 4 (inferred). "Ratio" is paced median over back-to-back median.

- **`performance`:** an idle gap changes little. A55 ratios are 1.00 to 1.02 at every size. A76 ratios are 0.93 to 1.21;
  those furthest from 1 are at 64x64 and 256x256, where the back-to-back spread is itself 22 to 57 %. From 960x540 up,
  both cores are within 0.97 to 1.03.
- **`ondemand`, small overlays:** the gap costs time. A76 at 64x64: heap source 3.00 to 4.15 times (at most +0.2 ms),
  premul25 mapped 1.63; 256x256 premul25 1.24 to 1.26 (at most +0.67 ms). A few A76 cases came out faster paced (64x64
  mapped opaque 0.85 and premul100 0.87, 1920x120 heap premul25 0.84); in these the back-to-back `ondemand` set is
  itself slower than under `performance` or noisy, so it is not a full-speed baseline. A55: 64x64 heap premul100 2.45 and premul25
  2.08, everything from 256x256 up 1.00.
- **`ondemand`, large overlays:** at 960x540 and 1920x1080 the ratios are 0.98 to 1.03 on the A76 and 1.00 on the A55.
- **Largest iteration** (`ns_max`): under `ondemand` the gap raises it in several small and middle cases, up to 2.73
  times (A76 64x64 heap premul25), 2.23 times (A76 256x256 heap premul100) and 2.70 times (A55 64x64 heap opaque).
  Under `performance` the paced `ns_max` is at most 1.07 times the back-to-back one on the A76 and 1.34 times on the A55.
- **Fit:** by median, no case changes between paced and back to back. By `ns_max` one case is lost to the gap: A55,
  `ondemand`, 256x256 opaque mapped, 9.124 ms back to back and 16.873 ms paced, 0.21 ms over the period. (A55
  `performance` 1920x120 premul100 heap goes the other way: one back-to-back iteration of 21.228 ms.)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `0d243d88`, harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `73fa61471501a11508d1977b548d1a64317562f0b2ed89afe7d826287420d4d0` on host and board. Runner sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`, conditions script `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, the same on both | observed 2026-12-30 |
| Board / kernel | NanoPC-T6, `6.18.55-current-rockchip64`; not rebooted in this session (uptime 1 h 16 min before the first set) | observed 2026-12-30 |
| DRM device, mode, period | `/dev/dri/card0`; mode 1920x1080, pixel clock 148500 kHz, total 2200x1125 (DRM debugfs `state`, read after the sets) | observed 2026-12-30 |
| Refresh rate and frame period | 148500000 / (2200 x 1125) = 60.000 Hz, frame period 16.667 ms | inferred |
| Command | `drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc`, paced sets with `--gap-us 16667`; default 100 iterations; kinds opaque, premul100, premul25; 120 `BENCH` lines per log | observed 2026-12-30 |
| Method | [`raw/run-sets.sh`](precompose-bench-paced-nanopc-t6-2026-12-30/raw/run-sets.sh), started with `nohup setsid`: eight sets of 5 runs one after the other, A76 then A55, each through `precompose-bench-board-run.sh` (`taskset -c 4` or `-c 0`; `--pin-governor` for the `performance` sets; sample interval 0.5 s); runner and sampler started on cpu6 | observed 2026-12-30 |
| Display client | none: `display-manager` inactive in all 24 listings; `fuser` listed no holder of `card0`, `card1` or `renderD128` before or after any set, and only the bench itself about 60 s into each set. Nothing was stopped | observed 2026-12-30 |
| Result | 8 sets `status=ok`, 40 runs, all exit 0, stderr empty | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |
| Left as found | governors `ondemand` on all three policies, read back after the temporary directory was removed; directory removed; no bench or driver process left; no package, module, reboot, DRM, boot or udev change | observed 2026-12-30 |

**File names.** The driver script has a bug: its function `one` uses `n` as a loop counter, which is also the variable that
holds the core name, so six of the eight sets were run under numeric labels. The CPU number is a separate variable and
was not affected (`affinity=` in every meta file). The files were renamed after the run; their contents, including the
`label=` line of the meta files, are unchanged. Mapping: `41-gap-asfound` to `a76-gap-asfound`, `67-b2b-perf` to
`a76-b2b-perf`, `41-gap-perf` to `a76-gap-perf`, `84-gap-asfound` to `a55-gap-asfound`, `110-b2b-perf` to
`a55-b2b-perf`, `84-gap-perf` to `a55-gap-perf`. `raw/run-sets.sh` is the script as it ran. (observed 2026-12-30)

### Governor, clock and temperature per set

Governors are those of policy0 (cpu0-3), policy4 (cpu4-5) and policy6 (cpu6-7). Before and after every set all three were
`ondemand`. "Clock during" is the benched core's `scaling_cur_freq` about every 0.5 s. Temperatures are the 7 SoC thermal
zones. All values observed 2026-12-30.

| set | governor during, benched policy | clock before, policy0/4/6 MHz | clock during (samples) | clock after, policy0/4/6 MHz | temperature before / during / after °C |
| --- | --- | --- | --- | --- | --- |
| A76 back to back, as found | `ondemand` | 1800/408/408 | 2400 (783), 408 (1) | 408/2400/600 | 49.9-51.8 / 50.8-57.3 / 55.5-56.4 |
| A76 paced, as found | `ondemand` | 1800/408/408 | 2400 (1191), 816 (17), 600 (29), 408 (47) | 408/2400/600 | 54.5-55.5 / 52.7-55.5 / 54.5 |
| A76 back to back, performance | `performance` | 1800/408/408 | 2400 (782) | 408/408/816 | 53.6-54.5 / 53.6-57.3 / 55.5-56.4 |
| A76 paced, performance | `performance` | 1800/408/408 | 2400 (1280) | 600/408/408 | 54.5-55.5 / 52.7-56.4 / 54.5-55.5 |
| A55 back to back, as found | `ondemand` | 1800/408/408 | 1800 (1627) | 1800/408/408 | 53.6-54.5 / 53.6-56.4 / 54.5-55.5 |
| A55 paced, as found | `ondemand` | 1800/408/408 | 1800 (2073), 816 (5), 600 (23), 408 (16) | 1800/408/408 | 54.5-55.5 / 52.7-56.4 / 54.5-55.5 |
| A55 back to back, performance | `performance` | 1800/408/408 | 1800 (1627) | 1800/408/600 | 53.6-54.5 / 53.6-56.4 / 55.5 |
| A55 paced, performance | `performance` | 1800/408/408 | 1800 (2113) | 408/408/408 | 54.5-55.5 / 52.7-56.4 / 54.5-55.5 |

PIN and RESTORE lines, the same for each of the four `performance` sets (`raw/*-pin.txt`, `raw/*-restore.txt`):

```
PIN performance
RESTORE ondemand ok
```

### cpuidle counters of the benched core

Difference of `state1` (`cpu-sleep`, PSCI, `menu` governor) `usage` and `time` between before and after each set, read
only (`raw/cpuidle-*.txt`), observed 2026-12-30. A paced set sleeps 15000 times (30 groups of lines x 100 iterations x 5
runs), 250 s in all.

| set | cpu-sleep entries | time in cpu-sleep s |
| --- | --- | --- |
| A76 back to back, as found / performance | 290 / 312 | 6.2 / 6.2 |
| A76 paced, as found / performance | 23401 / 22923 | 257.5 / 259.1 |
| A55 back to back, as found / performance | 552 / 515 | 2.5 / 2.6 |
| A55 paced, as found / performance | 45342 / 43970 | 254.4 / 247.5 |

So in the paced sets the benched core did spend about the sleep time in its deeper idle state, with either governor
(inferred). This does not show the state before any particular iteration.

### Verdict lines

`python3 -I scripts/precompose-bench-runs.py` (`bench-<set>-runs.txt`):

```
a76-b2b-asfound:  Verdict: OK, 5 runs, 120 cases
a76-gap-asfound:  Verdict: OK, 5 runs, 120 cases
a76-b2b-perf:     Verdict: OK, 5 runs, 120 cases
a76-gap-perf:     Verdict: OK, 5 runs, 120 cases
a55-b2b-asfound:  Verdict: OK, 5 runs, 120 cases
a55-gap-asfound:  Verdict: OK, 5 runs, 120 cases
a55-b2b-perf:     Verdict: OK, 5 runs, 120 cases
a55-gap-perf:     Verdict: OK, 5 runs, 120 cases
```

`precompose-bench-summary.py` on each of the 40 logs (`-summary.txt`): `Verdict: OK, 120 cases parsed from a well-formed
v1 log; timings only, not a display result.` The bench checks the blended pixels of each one-frame case and fails the run
if they are wrong; every run exited 0 (read from source, observed). `precompose-frame-fit.py --refresh-hz 60`
(`-frame-fit.txt`) exited 0 for all eight sets. Paced and back-to-back logs were never combined.

Raw files are in [`precompose-bench-paced-nanopc-t6-2026-12-30/`](precompose-bench-paced-nanopc-t6-2026-12-30/): logs
`bench-<core>-<b2b|gap>-<asfound|perf>-runN.log`, their summaries, runs and fit outputs, and `raw/` (runner metadata,
`.DONE` files, stderr, snapshots, PIN, RESTORE and state files, samples, client, governor and cpuidle listings, driver
script).

## Sizes that fit the frame period when paced

Frame period 16.667 ms. By size asked, median of the 5 paced runs; the same with either governor and the same as back to
back. By `ns_max` the sizes differ only in the two A55 cases named in the summary. No size asked at 1920x1080 fits.
Observed times, fits inferred.

| core | kind | mapped source | heap source |
| --- | --- | --- | --- |
| A76 | opaque, premul100 | 64x64, 256x256 | 64x64, 256x256, 1920x120, 960x540 |
| A76 | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120, 960x540 |
| A55 | opaque, premul100, premul25 | 64x64, 256x256 | 64x64, 256x256, 1920x120 |

## Tables

"b2b" is back to back (no gap); "paced" is `--gap-us 16667`. The total is refresh, blend and copy in one timed
iteration. Median is the median of the 5 per-run medians, `ns_max` the largest iteration of all 5 runs, spread is
(max - min) / median of the per-run medians.

Table 1: one-frame blend total on Cortex-A76 (cpu4), governor as found (`ondemand`), back to back against paced gap_us=16667 (idle sleep before each iteration), 5 runs each, observed 2026-12-30T17:04:33Z to 2026-12-30T17:22:26Z; ratios and fits inferred.

| size | kind | source | b2b shadow-frame (refresh, blend, copy) total ms | b2b total ns_max ms | b2b spread % | paced shadow-frame total ms | paced total ns_max ms | paced spread % | paced/b2b median | paced/b2b ns_max | paced median fits | paced max fits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.405 | 0.594 | 21.1 | 0.346 | 0.755 | 48.1 | 0.85 | 1.27 | yes | yes |
| 64x64 | opaque | heap | 0.069 | 0.186 | 26.6 | 0.248 | 0.315 | 71.8 | 3.59 | 1.69 | yes | yes |
| 64x64 | premul100 | mapped | 0.424 | 0.516 | 40.5 | 0.367 | 0.824 | 89.8 | 0.87 | 1.60 | yes | yes |
| 64x64 | premul100 | heap | 0.064 | 0.129 | 28.6 | 0.267 | 0.318 | 75.5 | 4.15 | 2.47 | yes | yes |
| 64x64 | premul25 | mapped | 0.159 | 0.221 | 57.6 | 0.259 | 0.347 | 38.4 | 1.63 | 1.57 | yes | yes |
| 64x64 | premul25 | heap | 0.036 | 0.062 | 50.4 | 0.109 | 0.169 | 69.6 | 3.00 | 2.73 | yes | yes |
| 256x256 | opaque | mapped | 5.347 | 6.626 | 29.3 | 5.383 | 9.612 | 20.5 | 1.01 | 1.45 | yes | yes |
| 256x256 | opaque | heap | 1.082 | 1.253 | 26.8 | 1.082 | 2.731 | 151.9 | 1.00 | 2.18 | yes | yes |
| 256x256 | premul100 | mapped | 5.629 | 6.900 | 21.7 | 5.649 | 9.912 | 0.6 | 1.00 | 1.44 | yes | yes |
| 256x256 | premul100 | heap | 1.153 | 1.305 | 12.3 | 1.047 | 2.907 | 1.5 | 0.91 | 2.23 | yes | yes |
| 256x256 | premul25 | mapped | 2.534 | 3.233 | 23.7 | 3.204 | 3.893 | 3.5 | 1.26 | 1.20 | yes | yes |
| 256x256 | premul25 | heap | 0.573 | 0.813 | 22.0 | 0.711 | 1.328 | 89.1 | 1.24 | 1.63 | yes | yes |
| 1920x120 | opaque | mapped | 18.819 | 22.953 | 1.0 | 18.867 | 30.797 | 5.5 | 1.00 | 1.34 | no | no |
| 1920x120 | opaque | heap | 3.314 | 3.943 | 13.6 | 3.330 | 3.884 | 13.3 | 1.00 | 0.99 | yes | yes |
| 1920x120 | premul100 | mapped | 19.808 | 24.375 | 13.3 | 20.377 | 29.593 | 3.8 | 1.03 | 1.21 | no | no |
| 1920x120 | premul100 | heap | 3.549 | 4.183 | 14.7 | 3.567 | 4.295 | 14.0 | 1.01 | 1.03 | yes | yes |
| 1920x120 | premul25 | mapped | 8.883 | 11.105 | 23.0 | 9.056 | 12.083 | 21.2 | 1.02 | 1.09 | yes | yes |
| 1920x120 | premul25 | heap | 2.451 | 2.560 | 19.6 | 2.059 | 4.480 | 21.2 | 0.84 | 1.75 | yes | yes |
| 960x540 | opaque | mapped | 43.367 | 52.014 | 33.0 | 42.608 | 69.354 | 0.5 | 0.98 | 1.33 | no | no |
| 960x540 | opaque | heap | 7.661 | 9.059 | 28.2 | 7.817 | 9.108 | 17.2 | 1.02 | 1.01 | yes | yes |
| 960x540 | premul100 | mapped | 45.305 | 56.405 | 1.1 | 44.904 | 55.036 | 0.6 | 0.99 | 0.98 | no | no |
| 960x540 | premul100 | heap | 8.233 | 9.788 | 2.3 | 8.450 | 9.856 | 7.7 | 1.03 | 1.01 | yes | yes |
| 960x540 | premul25 | mapped | 20.141 | 25.281 | 0.5 | 20.212 | 25.258 | 0.9 | 1.00 | 1.00 | no | no |
| 960x540 | premul25 | heap | 4.631 | 5.927 | 21.9 | 4.662 | 8.260 | 3.1 | 1.01 | 1.39 | yes | yes |
| 1920x1080 | opaque | mapped | 178.287 | 206.672 | 2.1 | 181.588 | 206.528 | 1.8 | 1.02 | 1.00 | no | no |
| 1920x1080 | opaque | heap | 30.387 | 35.024 | 2.8 | 30.357 | 35.096 | 3.9 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul100 | mapped | 193.666 | 222.359 | 3.1 | 194.817 | 230.047 | 4.4 | 1.01 | 1.03 | no | no |
| 1920x1080 | premul100 | heap | 33.016 | 38.542 | 3.2 | 33.024 | 38.367 | 0.3 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul25 | mapped | 85.047 | 101.508 | 6.3 | 86.233 | 103.315 | 3.1 | 1.01 | 1.02 | no | no |
| 1920x1080 | premul25 | heap | 18.837 | 23.776 | 33.0 | 18.918 | 23.900 | 1.5 | 1.00 | 1.01 | no | no |

Table 2: one-frame blend total on Cortex-A76 (cpu4), `performance` governor, back to back against paced gap_us=16667 (idle sleep before each iteration), 5 runs each, observed 2026-12-30T17:22:35Z to 2026-12-30T17:40:26Z; ratios and fits inferred.

| size | kind | source | b2b shadow-frame (refresh, blend, copy) total ms | b2b total ns_max ms | b2b spread % | paced shadow-frame total ms | paced total ns_max ms | paced spread % | paced/b2b median | paced/b2b ns_max | paced median fits | paced max fits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.335 | 0.482 | 48.0 | 0.403 | 0.435 | 39.6 | 1.21 | 0.90 | yes | yes |
| 64x64 | opaque | heap | 0.061 | 0.086 | 29.8 | 0.066 | 0.088 | 9.3 | 1.08 | 1.02 | yes | yes |
| 64x64 | premul100 | mapped | 0.351 | 0.430 | 26.1 | 0.423 | 0.448 | 16.7 | 1.21 | 1.04 | yes | yes |
| 64x64 | premul100 | heap | 0.064 | 0.106 | 27.7 | 0.067 | 0.094 | 10.9 | 1.05 | 0.90 | yes | yes |
| 64x64 | premul25 | mapped | 0.158 | 0.268 | 56.6 | 0.162 | 0.217 | 6.8 | 1.03 | 0.81 | yes | yes |
| 64x64 | premul25 | heap | 0.037 | 0.087 | 49.6 | 0.040 | 0.066 | 16.8 | 1.08 | 0.77 | yes | yes |
| 256x256 | opaque | mapped | 5.376 | 6.567 | 47.6 | 5.369 | 6.653 | 0.6 | 1.00 | 1.01 | yes | yes |
| 256x256 | opaque | heap | 0.957 | 1.214 | 30.2 | 0.969 | 1.137 | 19.6 | 1.01 | 0.94 | yes | yes |
| 256x256 | premul100 | mapped | 5.623 | 6.908 | 47.2 | 6.035 | 6.960 | 18.9 | 1.07 | 1.01 | yes | yes |
| 256x256 | premul100 | heap | 1.018 | 1.224 | 29.7 | 1.046 | 1.260 | 12.0 | 1.03 | 1.03 | yes | yes |
| 256x256 | premul25 | mapped | 2.738 | 3.226 | 21.5 | 2.557 | 3.208 | 2.3 | 0.93 | 0.99 | yes | yes |
| 256x256 | premul25 | heap | 0.574 | 0.800 | 22.8 | 0.602 | 0.800 | 2.5 | 1.05 | 1.00 | yes | yes |
| 1920x120 | opaque | mapped | 18.844 | 22.969 | 0.4 | 18.824 | 22.997 | 0.3 | 1.00 | 1.00 | no | no |
| 1920x120 | opaque | heap | 3.313 | 3.973 | 14.0 | 3.314 | 3.858 | 13.5 | 1.00 | 0.97 | yes | yes |
| 1920x120 | premul100 | mapped | 19.793 | 24.327 | 12.3 | 20.316 | 25.909 | 18.4 | 1.03 | 1.07 | no | no |
| 1920x120 | premul100 | heap | 3.639 | 4.194 | 13.9 | 3.551 | 4.240 | 2.0 | 0.98 | 1.01 | yes | yes |
| 1920x120 | premul25 | mapped | 8.884 | 11.108 | 0.4 | 9.021 | 11.572 | 1.5 | 1.02 | 1.04 | yes | yes |
| 1920x120 | premul25 | heap | 1.982 | 2.566 | 0.6 | 2.002 | 2.543 | 17.7 | 1.01 | 0.99 | yes | yes |
| 960x540 | opaque | mapped | 42.635 | 54.436 | 8.7 | 42.735 | 52.086 | 3.7 | 1.00 | 0.96 | no | no |
| 960x540 | opaque | heap | 7.654 | 8.925 | 2.3 | 7.824 | 9.084 | 11.9 | 1.02 | 1.02 | yes | yes |
| 960x540 | premul100 | mapped | 45.476 | 56.266 | 1.1 | 44.873 | 55.281 | 3.6 | 0.99 | 0.98 | no | no |
| 960x540 | premul100 | heap | 8.325 | 9.774 | 26.4 | 8.438 | 9.998 | 2.3 | 1.01 | 1.02 | yes | yes |
| 960x540 | premul25 | mapped | 20.071 | 25.263 | 33.6 | 20.186 | 25.242 | 0.9 | 1.01 | 1.00 | no | no |
| 960x540 | premul25 | heap | 4.570 | 5.895 | 23.9 | 4.663 | 5.888 | 2.1 | 1.02 | 1.00 | yes | yes |
| 1920x1080 | opaque | mapped | 179.471 | 206.434 | 3.3 | 178.708 | 206.629 | 1.2 | 1.00 | 1.00 | no | no |
| 1920x1080 | opaque | heap | 31.262 | 35.187 | 10.8 | 30.336 | 35.002 | 0.2 | 0.97 | 0.99 | no | no |
| 1920x1080 | premul100 | mapped | 190.523 | 222.005 | 2.1 | 195.842 | 227.834 | 2.4 | 1.03 | 1.03 | no | no |
| 1920x1080 | premul100 | heap | 33.037 | 38.414 | 2.5 | 33.047 | 38.588 | 2.6 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul25 | mapped | 84.563 | 103.275 | 5.3 | 81.901 | 105.704 | 4.9 | 0.97 | 1.02 | no | no |
| 1920x1080 | premul25 | heap | 18.804 | 23.834 | 0.3 | 18.869 | 23.916 | 4.2 | 1.00 | 1.00 | no | no |

Table 3: one-frame blend total on Cortex-A55 (cpu0), governor as found (`ondemand`), back to back against paced gap_us=16667 (idle sleep before each iteration), 5 runs each, observed 2026-12-30T17:40:36Z to 2026-12-30T18:12:47Z; ratios and fits inferred.

| size | kind | source | b2b shadow-frame (refresh, blend, copy) total ms | b2b total ns_max ms | b2b spread % | paced shadow-frame total ms | paced total ns_max ms | paced spread % | paced/b2b median | paced/b2b ns_max | paced median fits | paced max fits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.561 | 0.703 | 0.5 | 0.564 | 1.745 | 0.5 | 1.01 | 2.48 | yes | yes |
| 64x64 | opaque | heap | 0.204 | 0.293 | 0.3 | 0.208 | 0.790 | 0.6 | 1.02 | 2.70 | yes | yes |
| 64x64 | premul100 | mapped | 0.593 | 0.755 | 0.4 | 0.598 | 1.762 | 90.9 | 1.01 | 2.33 | yes | yes |
| 64x64 | premul100 | heap | 0.214 | 0.342 | 0.4 | 0.525 | 0.857 | 100.2 | 2.45 | 2.51 | yes | yes |
| 64x64 | premul25 | mapped | 0.502 | 0.635 | 0.5 | 0.505 | 1.267 | 69.5 | 1.01 | 2.00 | yes | yes |
| 64x64 | premul25 | heap | 0.141 | 0.214 | 0.2 | 0.295 | 0.520 | 87.4 | 2.08 | 2.43 | yes | yes |
| 256x256 | opaque | mapped | 8.957 | 9.124 | 0.2 | 8.953 | 16.873 | 0.4 | 1.00 | 1.85 | yes | no |
| 256x256 | opaque | heap | 3.204 | 3.373 | 0.2 | 3.208 | 7.748 | 0.5 | 1.00 | 2.30 | yes | yes |
| 256x256 | premul100 | mapped | 9.469 | 9.706 | 0.2 | 9.468 | 13.490 | 0.3 | 1.00 | 1.39 | yes | yes |
| 256x256 | premul100 | heap | 3.350 | 3.499 | 0.1 | 3.355 | 3.548 | 0.3 | 1.00 | 1.01 | yes | yes |
| 256x256 | premul25 | mapped | 8.009 | 8.224 | 0.2 | 7.994 | 11.675 | 0.4 | 1.00 | 1.42 | yes | yes |
| 256x256 | premul25 | heap | 2.185 | 2.327 | 0.2 | 2.187 | 2.355 | 0.5 | 1.00 | 1.01 | yes | yes |
| 1920x120 | opaque | mapped | 31.249 | 31.528 | 0.1 | 31.223 | 57.949 | 0.1 | 1.00 | 1.84 | no | no |
| 1920x120 | opaque | heap | 11.066 | 16.535 | 0.1 | 11.041 | 11.456 | 0.2 | 1.00 | 0.69 | yes | yes |
| 1920x120 | premul100 | mapped | 33.000 | 33.265 | 0.1 | 32.952 | 33.246 | 0.1 | 1.00 | 1.00 | no | no |
| 1920x120 | premul100 | heap | 11.560 | 11.738 | 0.1 | 11.534 | 11.766 | 0.2 | 1.00 | 1.00 | yes | yes |
| 1920x120 | premul25 | mapped | 27.947 | 28.186 | 0.1 | 27.919 | 28.211 | 0.2 | 1.00 | 1.00 | no | no |
| 1920x120 | premul25 | heap | 7.496 | 7.720 | 0.3 | 7.518 | 7.974 | 0.4 | 1.00 | 1.03 | yes | yes |
| 960x540 | opaque | mapped | 70.813 | 80.185 | 0.2 | 70.868 | 71.344 | 0.2 | 1.00 | 0.89 | no | no |
| 960x540 | opaque | heap | 25.669 | 26.217 | 0.5 | 25.755 | 26.188 | 0.7 | 1.00 | 1.00 | no | no |
| 960x540 | premul100 | mapped | 74.940 | 75.530 | 0.3 | 74.876 | 84.505 | 0.2 | 1.00 | 1.12 | no | no |
| 960x540 | premul100 | heap | 26.900 | 27.325 | 0.2 | 26.871 | 27.206 | 0.1 | 1.00 | 1.00 | no | no |
| 960x540 | premul25 | mapped | 63.224 | 63.866 | 0.2 | 63.221 | 72.627 | 0.3 | 1.00 | 1.14 | no | no |
| 960x540 | premul25 | heap | 17.353 | 17.644 | 0.3 | 17.286 | 18.319 | 0.3 | 1.00 | 1.04 | no | no |
| 1920x1080 | opaque | mapped | 278.308 | 288.004 | 0.0 | 278.131 | 287.670 | 0.1 | 1.00 | 1.00 | no | no |
| 1920x1080 | opaque | heap | 98.761 | 107.938 | 0.2 | 98.694 | 108.065 | 0.1 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul100 | mapped | 294.208 | 303.770 | 0.0 | 294.281 | 303.662 | 0.0 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul100 | heap | 102.759 | 112.002 | 0.1 | 102.457 | 112.151 | 0.0 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul25 | mapped | 249.703 | 259.344 | 0.0 | 249.490 | 259.088 | 0.0 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul25 | heap | 66.068 | 75.454 | 0.2 | 65.908 | 66.691 | 0.1 | 1.00 | 0.88 | no | no |

Table 4: one-frame blend total on Cortex-A55 (cpu0), `performance` governor, back to back against paced gap_us=16667 (idle sleep before each iteration), 5 runs each, observed 2026-12-30T18:12:57Z to 2026-12-30T18:45:06Z; ratios and fits inferred.

| size | kind | source | b2b shadow-frame (refresh, blend, copy) total ms | b2b total ns_max ms | b2b spread % | paced shadow-frame total ms | paced total ns_max ms | paced spread % | paced/b2b median | paced/b2b ns_max | paced median fits | paced max fits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.560 | 0.693 | 0.2 | 0.564 | 0.608 | 0.3 | 1.01 | 0.88 | yes | yes |
| 64x64 | opaque | heap | 0.204 | 0.306 | 0.1 | 0.208 | 0.236 | 0.3 | 1.02 | 0.77 | yes | yes |
| 64x64 | premul100 | mapped | 0.593 | 0.668 | 0.2 | 0.599 | 0.656 | 0.4 | 1.01 | 0.98 | yes | yes |
| 64x64 | premul100 | heap | 0.214 | 0.354 | 0.1 | 0.218 | 0.245 | 0.3 | 1.02 | 0.69 | yes | yes |
| 64x64 | premul25 | mapped | 0.501 | 0.648 | 0.2 | 0.506 | 0.598 | 0.2 | 1.01 | 0.92 | yes | yes |
| 64x64 | premul25 | heap | 0.141 | 0.204 | 0.8 | 0.144 | 0.179 | 0.4 | 1.02 | 0.88 | yes | yes |
| 256x256 | opaque | mapped | 8.959 | 9.153 | 0.2 | 8.944 | 9.139 | 0.2 | 1.00 | 1.00 | yes | yes |
| 256x256 | opaque | heap | 3.204 | 3.366 | 0.1 | 3.208 | 3.354 | 0.2 | 1.00 | 1.00 | yes | yes |
| 256x256 | premul100 | mapped | 9.474 | 9.670 | 0.1 | 9.453 | 9.639 | 0.2 | 1.00 | 1.00 | yes | yes |
| 256x256 | premul100 | heap | 3.347 | 3.500 | 0.1 | 3.350 | 3.575 | 0.2 | 1.00 | 1.02 | yes | yes |
| 256x256 | premul25 | mapped | 8.007 | 8.189 | 0.2 | 8.000 | 8.177 | 0.2 | 1.00 | 1.00 | yes | yes |
| 256x256 | premul25 | heap | 2.182 | 2.347 | 0.3 | 2.188 | 2.296 | 0.3 | 1.00 | 0.98 | yes | yes |
| 1920x120 | opaque | mapped | 31.245 | 31.591 | 0.1 | 31.223 | 31.565 | 0.1 | 1.00 | 1.00 | no | no |
| 1920x120 | opaque | heap | 11.058 | 11.298 | 0.2 | 11.036 | 15.137 | 0.1 | 1.00 | 1.34 | yes | yes |
| 1920x120 | premul100 | mapped | 32.984 | 42.382 | 0.1 | 32.952 | 33.379 | 0.1 | 1.00 | 0.79 | no | no |
| 1920x120 | premul100 | heap | 11.549 | 21.228 | 0.1 | 11.534 | 11.705 | 0.1 | 1.00 | 0.55 | yes | yes |
| 1920x120 | premul25 | mapped | 27.946 | 28.199 | 0.1 | 27.921 | 28.145 | 0.1 | 1.00 | 1.00 | no | no |
| 1920x120 | premul25 | heap | 7.491 | 7.718 | 0.4 | 7.505 | 7.672 | 0.2 | 1.00 | 0.99 | yes | yes |
| 960x540 | opaque | mapped | 70.754 | 80.321 | 0.1 | 70.713 | 71.396 | 0.2 | 1.00 | 0.89 | no | no |
| 960x540 | opaque | heap | 25.690 | 26.218 | 0.3 | 25.625 | 26.349 | 0.7 | 1.00 | 1.00 | no | no |
| 960x540 | premul100 | mapped | 74.860 | 84.514 | 0.2 | 74.811 | 75.484 | 0.3 | 1.00 | 0.89 | no | no |
| 960x540 | premul100 | heap | 26.854 | 27.367 | 0.2 | 26.869 | 27.463 | 0.1 | 1.00 | 1.00 | no | no |
| 960x540 | premul25 | mapped | 63.349 | 63.809 | 0.3 | 63.225 | 63.756 | 0.1 | 1.00 | 1.00 | no | no |
| 960x540 | premul25 | heap | 17.303 | 17.700 | 0.3 | 17.278 | 17.570 | 0.2 | 1.00 | 0.99 | no | no |
| 1920x1080 | opaque | mapped | 278.248 | 287.563 | 0.0 | 278.169 | 287.730 | 0.0 | 1.00 | 1.00 | no | no |
| 1920x1080 | opaque | heap | 98.711 | 108.075 | 0.1 | 98.678 | 99.115 | 0.0 | 1.00 | 0.92 | no | no |
| 1920x1080 | premul100 | mapped | 294.165 | 295.560 | 0.0 | 294.255 | 303.662 | 0.0 | 1.00 | 1.03 | no | no |
| 1920x1080 | premul100 | heap | 102.720 | 112.053 | 0.1 | 102.461 | 111.730 | 0.1 | 1.00 | 1.00 | no | no |
| 1920x1080 | premul25 | mapped | 249.661 | 259.058 | 0.0 | 249.466 | 253.603 | 0.0 | 1.00 | 0.98 | no | no |
| 1920x1080 | premul25 | heap | 66.050 | 74.104 | 0.2 | 65.907 | 66.465 | 0.0 | 1.00 | 0.90 | no | no |

## Not measured

A presented frame, commit to latch, producer time, the mapping attribute, gaps other than 16667 us, the other A76 and A55
cores, the core's state before each single iteration, the parts' behaviour under a real compositor's other load, and
hardware performance counters. Each set ran once, in a fixed order, so slow drift between a back-to-back set and its paced
set is not separated out.

A CPU blend is not hardware composition. These figures are non-milestone and the page never counts toward M1, M2 or M3.
