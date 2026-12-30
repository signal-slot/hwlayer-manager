# precompose-bench on the Raspberry Pi 5: one whole pre-composed frame (shadow-frame) on an A76 core, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4):
5 runs of `shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`, pinned to core 2 under the
`performance` governor. The `shadow-frame` paths time one whole frame per iteration: refresh of the overlay's rectangle
from a mapped, unblended base into a heap shadow, blend into the shadow, copy back to a mapped dumb buffer. Plan #504,
item `bench-rpi5`. Earlier pages, not modified: [`precompose-bench-rpi5-2026-12-26.md`](precompose-bench-rpi5-2026-12-26.md)
and [`precompose-bench-rpi5-2026-12-28.md`](precompose-bench-rpi5-2026-12-28.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **observed 2026-12-26** / **observed 2026-12-28**
(read from the earlier pages' logs), **read from source**, **inferred** (computed or concluded here), **not measured**.
Board identifiers (host name, addresses, serial numbers, UART path) are not written here.

A CPU blend is not hardware composition. This is a non-milestone timing of a CPU blend on dumb buffers: nothing was
committed or shown, and it never counts toward M1, M2 or M3.

## Result

- **Frame period 16.667 ms** (inferred from the active mode on HDMI-A-1, 1920x1080, pixel clock 148500 kHz, totals
  2200x1125, so 60.000 Hz; observed 2026-12-30, [`raw/drm-state.txt`](precompose-bench-rpi5-2026-12-30/raw/drm-state.txt)).
- **Mapped overlay source, median `shadow-frame` total fits** (inferred): 64x64, 256x256 and 1920x120 for all three
  kinds, and 960x540 for `premul25` only. It does not fit 960x540 `opaque` or `premul100`, nor 1920x1080.
- **Heap overlay source, median `shadow-frame-heapsrc` total fits** (inferred): 64x64, 256x256, 1920x120 and 960x540 for
  all three kinds, and 1920x1080 for `premul25` only (12.930 ms, observed 2026-12-30). It does not fit 1920x1080
  `opaque` or `premul100`.
- In this session every size that fits by median also fits by its largest single iteration (`ns_max`) (inferred). The
  narrowest case is 1920x120 `premul100` mapped: median 15.901 ms, `ns_max` 16.422 ms (observed 2026-12-30). A first
  session the same day (see Session) had an `ns_max` of 18.602 ms there, so single iterations can miss the period.
- The fit is for the CPU work alone. Commit, wait for latch and anything else a frame needs are not in it, so it is not
  a claim that a frame can be presented at 60 Hz. (inferred)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `75a521dcaf46`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; 2582688 bytes, sha256 `65adaded88295a6d54cc5205bdba892c0933093adf28a14c7095edddd89d96bd`, equal on host and board, as are the conditions script and the driver ([`binaries.sha256`](precompose-bench-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-rpi5-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home; removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; compatible `raspberrypi,5-model-b brcm,bcm2712`; 4 CPUs, one cpufreq policy (policy0 = cpu0-3), 1500000-2400000 kHz; not rebooted | observed 2026-12-30 |
| DRM device | `/dev/dri/card1` is `vc4-drm` (`card0` is `v3d`); log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans just before and after the runs ([`raw/drm-clients-before.txt`](precompose-bench-rpi5-2026-12-30/raw/drm-clients-before.txt), [`raw/drm-clients-after.txt`](precompose-bench-rpi5-2026-12-30/raw/drm-clients-after.txt), both empty). The CRTC was active with a framebuffer allocated by `fbcon` on a plane. Nothing was stopped | observed 2026-12-30 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc > run-N.log`, N = 1..5 (225 `BENCH` lines per log), 100 iterations (default); [`raw/driver.sh`](precompose-bench-rpi5-2026-12-30/raw/driver.sh) | observed 2026-12-30 |
| Runs | 06:30:47 to 06:40:14 UTC, about 1.9 min each, started detached (`nohup setsid`); all 5 exit 0, every `.err` file empty ([`raw/runs-times.txt`](precompose-bench-rpi5-2026-12-30/raw/runs-times.txt)) | observed 2026-12-30 |
| Discarded first session | an identical 5-run session (06:20:27 to 06:29:55 UTC) ran just before; its condition files were lost because the board directory was removed before they were copied, so it was repeated and its logs are not committed | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** in this session | not measured |

### Governor, clock and temperature

`precompose-board-conditions.sh` snapshots and a sample every 0.5 s during the runs, the sampler on core 0
([`raw/sample.txt`](precompose-bench-rpi5-2026-12-30/raw/sample.txt), 1130 samples). The governor file is root-owned, so `pin` and `restore` were run
with the session user's passwordless sudo; the bench and the sampler ran as the session user. Temperatures are
`cpu-thermal` in °C.

| Moment (UTC) | governor | clock kHz | temperature °C | Tag |
| --- | --- | --- | --- | --- |
| Before (06:30:45; `raw/snap-before.txt`) | ondemand | 1800000 | 46.85 | observed 2026-12-30 |
| PIN line (`raw/pin.txt`) | `PIN performance` | | | observed 2026-12-30 |
| Pinned, before run 1 (06:30:47; `raw/snap-pinned.txt`) | performance | 2400000 | 48.50 | observed 2026-12-30 |
| During the runs (samples) | performance | 2400000 in all 1130 samples | 47.40-52.35 | observed 2026-12-30 |
| End, before restore (06:40:14; `raw/snap-end.txt`) | performance | 2400000 | 50.70 | observed 2026-12-30 |
| RESTORE line (`raw/restore.txt`) | `RESTORE ondemand ok` | | | observed 2026-12-30 |
| After (06:40:14; `raw/snap-after.txt`) | **ondemand** (as found) | 2400000 | 50.15 | observed 2026-12-30 |

SoC temperature: 46.85 °C before, 47.40-52.35 °C during the runs, 50.15 °C after (observed 2026-12-30). `vcgencmd get_throttled` read `0x0` before and after (observed 2026-12-30).

## One-frame fit

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 run-1.log ... run-5.log`
([`frame-fit.md`](precompose-bench-rpi5-2026-12-30/frame-fit.md), exit 0):

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T06:30:47Z to 2026-12-30T06:38:21Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.04 | 0.325 | 16.667 | yes | yes | 0.276 | +0.13 |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.004 | 0.054 | 0.24 | 0.067 | 16.667 | yes | yes | 0.053 | +2.47 |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.05 | 0.319 | 16.667 | yes | yes | 0.291 | +0.06 |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.038 | 0.003 | 0.057 | 0.23 | 0.072 | 16.667 | yes | yes | 0.056 | +2.30 |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.004 | 0.117 | 0.09 | 0.212 | 16.667 | yes | yes | 0.117 | +0.16 |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.004 | 0.032 | 0.22 | 0.041 | 16.667 | yes | yes | 0.031 | +3.85 |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.113 | 0.034 | 4.315 | 0.06 | 4.834 | 16.667 | yes | yes | 4.314 | +0.01 |
| 256x256 | 256x256 | opaque | heap | 0.168 | 0.551 | 0.034 | 0.752 | 0.17 | 0.919 | 16.667 | yes | yes | 0.751 | +0.10 |
| 256x256 | 256x256 | premul100 | mapped | 0.167 | 4.346 | 0.034 | 4.548 | 0.05 | 4.975 | 16.667 | yes | yes | 4.549 | -0.03 |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.589 | 0.034 | 0.790 | 0.21 | 0.864 | 16.667 | yes | yes | 0.789 | +0.19 |
| 256x256 | 256x256 | premul25 | mapped | 0.167 | 1.566 | 0.036 | 1.769 | 0.08 | 2.258 | 16.667 | yes | yes | 1.775 | -0.33 |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.205 | 0.035 | 0.407 | 0.22 | 0.456 | 16.667 | yes | yes | 0.415 | -1.95 |
| 1920x120 | 1920x120 | opaque | mapped | 0.553 | 14.436 | 0.075 | 15.064 | 0.03 | 15.613 | 16.667 | yes | yes | 15.071 | -0.05 |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.922 | 0.073 | 2.547 | 0.48 | 2.772 | 16.667 | yes | yes | 2.553 | -0.23 |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | 15.273 | 0.074 | 15.901 | 0.04 | 16.422 | 16.667 | yes | yes | 15.910 | -0.06 |
| 1920x120 | 1920x120 | premul100 | heap | 0.554 | 2.056 | 0.072 | 2.684 | 1.07 | 2.973 | 16.667 | yes | yes | 2.693 | -0.31 |
| 1920x120 | 1920x120 | premul25 | mapped | 0.557 | 5.478 | 0.081 | 6.116 | 0.10 | 6.651 | 16.667 | yes | yes | 6.150 | -0.55 |
| 1920x120 | 1920x120 | premul25 | heap | 0.556 | 0.708 | 0.080 | 1.344 | 0.35 | 1.506 | 16.667 | yes | yes | 1.383 | -2.83 |
| 960x540 | 960x540 | opaque | mapped | 1.263 | 32.681 | 0.433 | 34.374 | 0.13 | 39.012 | 16.667 | no | no | 34.365 | +0.03 |
| 960x540 | 960x540 | opaque | heap | 1.275 | 4.361 | 0.393 | 6.031 | 0.26 | 6.616 | 16.667 | yes | yes | 6.055 | -0.38 |
| 960x540 | 960x540 | premul100 | mapped | 1.271 | 34.537 | 0.433 | 36.242 | 0.07 | 37.069 | 16.667 | no | no | 36.229 | +0.04 |
| 960x540 | 960x540 | premul100 | heap | 1.277 | 4.703 | 0.443 | 6.426 | 0.20 | 7.000 | 16.667 | yes | yes | 6.395 | +0.49 |
| 960x540 | 960x540 | premul25 | mapped | 1.261 | 12.353 | 0.383 | 14.009 | 0.23 | 15.159 | 16.667 | yes | yes | 13.987 | +0.16 |
| 960x540 | 960x540 | premul25 | heap | 1.276 | 1.636 | 0.397 | 3.307 | 0.39 | 4.008 | 16.667 | yes | yes | 3.293 | +0.43 |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.118 | 131.233 | 1.378 | 137.731 | 0.04 | 140.477 | 16.667 | no | no | 137.648 | +0.06 |
| 1920x1080 | 1920x1080 | opaque | heap | 5.119 | 17.309 | 1.330 | 23.754 | 0.20 | 24.646 | 16.667 | no | no | 23.771 | -0.07 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.104 | 138.941 | 1.391 | 145.446 | 0.02 | 149.976 | 16.667 | no | no | 145.357 | +0.06 |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.118 | 18.820 | 1.344 | 25.286 | 0.14 | 26.546 | 16.667 | no | no | 25.160 | +0.50 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.105 | 49.470 | 1.310 | 55.884 | 0.06 | 58.556 | 16.667 | no | no | 55.809 | +0.14 |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.100 | 6.519 | 1.311 | 12.930 | 0.16 | 13.764 | 16.667 | yes | yes | 12.862 | +0.53 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Total against the separately measured parts

The `separate sum` column is `shadow-refresh` + blend + copy medians from the `shadow` (mapped) or `shadow-heapsrc`
(heap) lines of the same logs. The one-frame total agrees with it (inferred): the difference is -0.55 % to +0.16 % in the
mapped-source rows and -2.83 % to +3.85 % in the heap-source rows. The larger relative differences are in heap rows of
at most 1.4 ms, where they are 0.04 ms or less; at 1920x1080 the difference is within 0.53 % (all inferred). The parts
differ in one respect: `shadow` blends over its own earlier result and `shadow-refresh` reads the base buffer the other
paths write, while the one-frame path blends over a freshly refreshed rectangle and reads a separate unblended buffer
(read from source: [`precompose-bench-summary-README.md`](../../scripts/precompose-bench-summary-README.md)).

What the parts say (observed 2026-12-30 medians; the reading is inferred):

- With the mapped overlay the blend is most of the frame: 1920x1080 `opaque` is 137.731 ms, of which blend 131.233 ms,
  refresh 5.118 ms, copy 1.378 ms.
- With the heap overlay the same frame is 23.754 ms: refresh 5.119 ms, blend 17.309 ms, copy 1.330 ms. The blend alone
  is already longer than the frame period.

## Comparison with earlier pages

`shadow-heapsrc`, `shadow-refresh`, the two `shadow-frame` paths and the 960x540 size are on no earlier Raspberry Pi 5
page. The `shadow` path is on both. Table 2 compares it with 2026-12-26, which pinned the same core 2 (5 runs,
`performance`); the harness binary differs.

Table 2: CPU blend, `shadow` path in ms, this session against 2026-12-26; observed 2026-12-30 and 2026-12-26.

| case | shadow-blend new | shadow-blend 26 | shadow-copy new | shadow-copy 26 | shadow new | shadow 26 |
|---|---|---|---|---|---|---|
| 64x64 opaque | 0.258 | 0.258 | 0.003 | 0.003 | 0.262 | 0.262 |
| 64x64 premul100 | 0.273 | 0.273 | 0.003 | 0.003 | 0.277 | 0.277 |
| 64x64 premul25 | 0.099 | 0.099 | 0.003 | 0.003 | 0.102 | 0.102 |
| 256x256 opaque | 4.113 | 4.113 | 0.035 | 0.035 | 4.148 | 4.147 |
| 256x256 premul100 | 4.348 | 4.351 | 0.035 | 0.035 | 4.383 | 4.386 |
| 256x256 premul25 | 1.566 | 1.566 | 0.042 | 0.042 | 1.608 | 1.607 |
| 1920x120 opaque | 14.437 | 14.439 | 0.075 | 0.076 | 14.512 | 14.514 |
| 1920x120 premul100 | 15.275 | 15.264 | 0.075 | 0.076 | 15.350 | 15.340 |
| 1920x120 premul25 | 5.479 | 5.477 | 0.115 | 0.116 | 5.595 | 5.593 |
| 1920x1080 opaque | 131.131 | 131.247 | 1.388 | 1.384 | 132.510 | 132.633 |
| 1920x1080 premul100 | 138.852 | 138.873 | 1.389 | 1.397 | 140.246 | 140.265 |
| 1920x1080 premul25 | 49.435 | 49.356 | 1.277 | 1.269 | 50.716 | 50.623 |

New over old (inferred): `shadow` and `shadow-blend` 0.999 to 1.002, `shadow-copy` 0.988 to 1.007. Against the
[2026-12-28 page](precompose-bench-rpi5-2026-12-28.md) (cores 0, 1 and 3, 1920x1080 `opaque`), new `shadow` 132.510 ms
is 0.998 of its 132.800, 132.734 and 132.787 ms (inferred). The `blend`, `blend+sync` and `heap` paths of those pages
were not run here. Their all-heap `heap` blend at 1920x1080 `opaque` was 17.297 ms (observed 2026-12-26); here
`shadow-heapsrc-blend` is 17.315 ms (observed 2026-12-30), close, though the two are different paths (inferred).

## Verbatim lines

The 1920x1080 opaque one-frame lines of run 1 (observed 2026-12-30):

```
BENCH case=1920x1080-opaque-shadow-frame-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-refresh ns_min=5101532 ns_median=5117087 ns_max=5567790
BENCH case=1920x1080-opaque-shadow-frame-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-blend ns_min=131100097 ns_median=131239987 ns_max=131856022
BENCH case=1920x1080-opaque-shadow-frame-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-copy ns_min=1339795 ns_median=1374425 ns_max=2333127
BENCH case=1920x1080-opaque-shadow-frame dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame ns_min=137566665 ns_median=137731442 ns_max=138823440
BENCH case=1920x1080-opaque-shadow-frame-heapsrc-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc-refresh ns_min=5107161 ns_median=5126161 ns_max=5653864
BENCH case=1920x1080-opaque-shadow-frame-heapsrc-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc-blend ns_min=17278277 ns_median=17286333 ns_max=17370667
BENCH case=1920x1080-opaque-shadow-frame-heapsrc-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc-copy ns_min=1312017 ns_median=1332721 ns_max=1724461
BENCH case=1920x1080-opaque-shadow-frame-heapsrc dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-frame-heapsrc ns_min=23716085 ns_median=23752252 ns_max=24303122
```

## Not measured

- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: nothing was committed or shown; no picture was judged.
- Commit to latch, and any presented composed frame.
- The other three cores for these paths, and these paths under `ondemand`.
- `blend`, `blend+sync` and `heap` in this session, so the ratio columns of the runs table below read `n/a`.
- Refreshing only what other writers changed, instead of the whole overlay rectangle.

A CPU blend is not hardware composition: it is non-milestone and never counts toward M1, M2 or M3.

## Left as found

Governor restored and read back (`ondemand`); no bench, sampler or driver process left; the temporary directories
removed; no package installed, no module loaded, no reboot, no boot, udev or DRM setting changed (observed 2026-12-30).

## Logs and runs table

Logs `run-1.log` to `run-5.log` in [`precompose-bench-rpi5-2026-12-30/`](precompose-bench-rpi5-2026-12-30/), each with a `run-N-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all exit 0:
`Verdict: OK, 225 cases parsed from a well-formed v1 log; timings only, not a display result.`).
Below is the whole output of `python3 -I scripts/precompose-bench-runs.py run-1.log ... run-5.log`
([`runs.md`](precompose-bench-rpi5-2026-12-30/runs.md), exit 0). Run-to-run spread of the `shadow-frame` totals is at most 1.07 % (inferred); the
largest spreads are in parts of a few microseconds up to about 1 ms.

Table: precompose-bench over 5 runs, observed 2026-12-30T06:30:47Z to 2026-12-30T06:38:21Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.258 | 0.258-0.258 | 0.04 | 63.06 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.003 | 0.003-0.003 | 2.13 | 0.84 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.262 | 0.262-0.262 | 0.05 | 63.91 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.035 | 0.035-0.035 | 0.05 | 8.56 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.003 | 0.003-0.004 | 1.06 | 0.85 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.039 | 0.039-0.039 | 0.10 | 9.41 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 5 | 0.015 | 0.015-0.015 | 0.63 | 3.56 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.47 | 3.82 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.258 | 0.257-0.258 | 0.04 | 62.87 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.003 | 0.003-0.004 | 2.14 | 0.85 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.277 | 0.277-0.277 | 0.04 | 67.54 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.58 | 3.86 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.035 | 0.035-0.035 | 0.05 | 8.56 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.004 | 0.003-0.004 | 1.60 | 0.85 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.054 | 0.054-0.054 | 0.24 | 13.29 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.273 | 0.273-0.273 | 0.07 | 66.67 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.003 | 0.003-0.003 | 2.67 | 0.84 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.277 | 0.277-0.277 | 0.08 | 67.52 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.038 | 0.038-0.038 | 0.15 | 9.19 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.003 | 0.003-0.004 | 1.06 | 0.85 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.041 | 0.041-0.041 | 0.23 | 10.04 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 5 | 0.015 | 0.015-0.015 | 0.51 | 3.57 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.24 | 3.82 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.272 | 0.272-0.272 | 0.06 | 66.46 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.003 | 0.003-0.003 | 1.58 | 0.84 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.291 | 0.291-0.291 | 0.05 | 71.13 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.46 | 3.86 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.038 | 0.038-0.038 | 0.15 | 9.19 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.003 | 0.003-0.004 | 2.10 | 0.85 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.057 | 0.057-0.057 | 0.23 | 13.92 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.099 | 0.099-0.099 | 0.09 | 96.48 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.003 | 0.003-0.004 | 1.06 | 3.40 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.102 | 0.102-0.102 | 0.11 | 99.92 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 5 | 0.013 | 0.013-0.013 | 0.14 | 12.82 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 5 | 0.003 | 0.003-0.004 | 1.61 | 3.40 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 5 | 0.017 | 0.017-0.017 | 0.34 | 16.22 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 5 | 0.015 | 0.015-0.017 | 20.00 | 3.57 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.016 | 0.016-0.016 | 0.47 | 15.30 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.098 | 0.098-0.098 | 0.11 | 95.54 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.004 | 0.003-0.004 | 2.10 | 3.44 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.117 | 0.117-0.117 | 0.09 | 114.35 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.016 | 0.016-0.016 | 0.35 | 15.44 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.013 | 0.013-0.013 | 0.14 | 12.82 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.004 | 0.003-0.004 | 1.06 | 3.42 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.032 | 0.032-0.032 | 0.22 | 31.68 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 4.113 | 4.112-4.113 | 0.03 | 62.75 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.035 | 0.034-0.035 | 3.85 | 0.53 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 4.148 | 4.146-4.148 | 0.05 | 63.29 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 0.551 | 0.551-0.551 | 0.04 | 8.41 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.034 | 0.033-0.034 | 4.35 | 0.51 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 0.585 | 0.584-0.586 | 0.25 | 8.92 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 5 | 0.167 | 0.167-0.167 | 0.17 | 2.55 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.167 | 0.167-0.167 | 0.13 | 2.55 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 4.113 | 4.111-4.113 | 0.05 | 62.76 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.034 | 0.034-0.035 | 2.47 | 0.53 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 4.315 | 4.313-4.315 | 0.06 | 65.84 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.168 | 0.167-0.168 | 0.22 | 2.56 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 0.551 | 0.551-0.551 | 0.04 | 8.40 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.034 | 0.033-0.034 | 3.68 | 0.52 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 0.752 | 0.752-0.753 | 0.17 | 11.48 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 4.348 | 4.347-4.349 | 0.04 | 66.34 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.035 | 0.034-0.035 | 2.41 | 0.53 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 4.383 | 4.380-4.383 | 0.07 | 66.87 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 0.588 | 0.588-0.589 | 0.13 | 8.97 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.034 | 0.033-0.035 | 5.75 | 0.52 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 0.622 | 0.621-0.623 | 0.35 | 9.49 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 5 | 0.167 | 0.167-0.167 | 0.13 | 2.55 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.167 | 0.167-0.168 | 0.08 | 2.56 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 4.346 | 4.346-4.347 | 0.03 | 66.32 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.034 | 0.034-0.035 | 2.47 | 0.53 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 4.548 | 4.547-4.550 | 0.05 | 69.39 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.168 | 0.168-0.168 | 0.17 | 2.56 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 0.589 | 0.588-0.589 | 0.16 | 8.98 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.034 | 0.033-0.034 | 2.89 | 0.52 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 0.790 | 0.789-0.791 | 0.21 | 12.06 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 1.566 | 1.566-1.566 | 0.03 | 95.57 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.042 | 0.041-0.042 | 2.57 | 2.55 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 1.608 | 1.607-1.608 | 0.07 | 98.12 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 5 | 0.204 | 0.204-0.204 | 0.07 | 12.47 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 5 | 0.044 | 0.042-0.044 | 4.25 | 2.69 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 5 | 0.248 | 0.247-0.249 | 0.78 | 15.15 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 5 | 0.167 | 0.167-0.167 | 0.07 | 2.55 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 0.167 | 0.167-0.167 | 0.13 | 10.21 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 1.566 | 1.565-1.566 | 0.02 | 95.55 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.036 | 0.035-0.036 | 3.00 | 2.18 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 1.769 | 1.768-1.770 | 0.08 | 107.96 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 0.168 | 0.168-0.168 | 0.42 | 10.25 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.205 | 0.204-0.205 | 0.09 | 12.49 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.035 | 0.034-0.035 | 4.50 | 2.14 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 0.407 | 0.407-0.408 | 0.22 | 24.86 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 5 | 14.437 | 14.436-14.441 | 0.04 | 62.66 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 5 | 0.075 | 0.074-0.076 | 3.08 | 0.33 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 5 | 14.512 | 14.509-14.517 | 0.06 | 62.99 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 1.923 | 1.920-1.930 | 0.53 | 8.34 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.071 | 0.071-0.073 | 2.65 | 0.31 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 1.994 | 1.993-2.003 | 0.45 | 8.66 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 5 | 0.559 | 0.554-0.560 | 0.98 | 2.43 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 0.553 | 0.553-0.553 | 0.06 | 2.40 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 14.436 | 14.433-14.437 | 0.02 | 62.66 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.075 | 0.074-0.076 | 2.77 | 0.33 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 5 | 15.064 | 15.061-15.066 | 0.03 | 65.38 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 0.553 | 0.553-0.553 | 0.08 | 2.40 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 1.922 | 1.919-1.931 | 0.64 | 8.34 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.073 | 0.072-0.073 | 2.31 | 0.32 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 2.547 | 2.546-2.558 | 0.48 | 11.05 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 5 | 15.275 | 15.270-15.276 | 0.04 | 66.30 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 5 | 0.075 | 0.073-0.076 | 4.36 | 0.32 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 5 | 15.350 | 15.344-15.352 | 0.05 | 66.62 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 2.058 | 2.053-2.075 | 1.05 | 8.93 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.074 | 0.072-0.079 | 9.55 | 0.32 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 2.132 | 2.127-2.150 | 1.08 | 9.26 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 5 | 0.561 | 0.556-0.566 | 1.75 | 2.43 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 0.553 | 0.553-0.554 | 0.07 | 2.40 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 15.273 | 15.272-15.275 | 0.02 | 66.29 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.074 | 0.073-0.077 | 4.57 | 0.32 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 5 | 15.901 | 15.900-15.906 | 0.04 | 69.01 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 0.554 | 0.554-0.555 | 0.15 | 2.40 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 2.056 | 2.055-2.080 | 1.21 | 8.92 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.072 | 0.071-0.074 | 4.21 | 0.31 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 2.684 | 2.681-2.709 | 1.07 | 11.65 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 5 | 5.479 | 5.479-5.480 | 0.03 | 95.12 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 5 | 0.115 | 0.114-0.116 | 2.12 | 2.00 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 5 | 5.595 | 5.593-5.596 | 0.05 | 97.13 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 5 | 0.709 | 0.708-0.711 | 0.48 | 12.30 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 5 | 0.119 | 0.119-0.120 | 1.42 | 2.06 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 5 | 0.828 | 0.827-0.830 | 0.39 | 14.37 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 5 | 0.556 | 0.555-0.557 | 0.42 | 2.41 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 5 | 0.557 | 0.556-0.558 | 0.43 | 9.67 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 5 | 5.478 | 5.477-5.480 | 0.06 | 95.10 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 5 | 0.081 | 0.079-0.083 | 5.01 | 1.41 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 5 | 6.116 | 6.115-6.121 | 0.10 | 106.18 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 5 | 0.556 | 0.554-0.556 | 0.39 | 9.65 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 5 | 0.708 | 0.708-0.709 | 0.14 | 12.30 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 5 | 0.080 | 0.079-0.082 | 4.18 | 1.38 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 5 | 1.344 | 1.343-1.347 | 0.35 | 23.33 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 5 | 32.652 | 32.643-32.669 | 0.08 | 62.99 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 5 | 0.433 | 0.431-0.437 | 1.45 | 0.84 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 5 | 33.084 | 33.072-33.105 | 0.10 | 63.82 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 4.375 | 4.369-4.378 | 0.20 | 8.44 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 0.401 | 0.398-0.404 | 1.57 | 0.77 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 4.774 | 4.772-4.781 | 0.18 | 9.21 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 5 | 1.279 | 1.278-1.280 | 0.14 | 2.47 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.263 | 1.256-1.266 | 0.83 | 2.44 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 32.681 | 32.680-32.700 | 0.06 | 63.04 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.433 | 0.409-0.436 | 6.30 | 0.84 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 34.374 | 34.350-34.393 | 0.13 | 66.31 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.275 | 1.274-1.276 | 0.15 | 2.46 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.361 | 4.357-4.367 | 0.23 | 8.41 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.393 | 0.388-0.397 | 2.42 | 0.76 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.031 | 6.018-6.034 | 0.26 | 11.63 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 5 | 34.536 | 34.528-34.557 | 0.08 | 66.62 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 5 | 0.438 | 0.427-0.447 | 4.52 | 0.84 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 5 | 34.970 | 34.950-35.005 | 0.16 | 67.46 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 4.688 | 4.687-4.695 | 0.18 | 9.04 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 0.452 | 0.448-0.454 | 1.26 | 0.87 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 5.139 | 5.138-5.149 | 0.23 | 9.91 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 5 | 1.255 | 1.254-1.257 | 0.30 | 2.42 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.271 | 1.270-1.272 | 0.19 | 2.45 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 34.537 | 34.527-34.549 | 0.06 | 66.62 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.433 | 0.424-0.436 | 2.81 | 0.84 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 36.242 | 36.224-36.250 | 0.07 | 69.91 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.277 | 1.276-1.278 | 0.11 | 2.46 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.703 | 4.700-4.705 | 0.10 | 9.07 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.443 | 0.440-0.447 | 1.60 | 0.86 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.426 | 6.419-6.432 | 0.20 | 12.40 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 5 | 12.343 | 12.341-12.345 | 0.04 | 95.24 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 5 | 0.369 | 0.362-0.378 | 4.43 | 2.85 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 5 | 12.710 | 12.704-12.726 | 0.17 | 98.07 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 1.610 | 1.609-1.611 | 0.14 | 12.42 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 0.408 | 0.407-0.411 | 1.13 | 3.15 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 2.020 | 2.018-2.023 | 0.27 | 15.59 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 5 | 1.275 | 1.273-1.278 | 0.35 | 2.46 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 1.261 | 1.258-1.263 | 0.42 | 9.73 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 12.353 | 12.351-12.356 | 0.04 | 95.32 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.383 | 0.368-0.405 | 9.69 | 2.95 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 14.009 | 13.985-14.018 | 0.23 | 108.09 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 1.276 | 1.274-1.277 | 0.29 | 9.84 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 1.636 | 1.633-1.637 | 0.25 | 12.62 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.397 | 0.390-0.397 | 1.97 | 3.06 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 3.307 | 3.299-3.312 | 0.39 | 25.52 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 5 | 131.131 | 131.069-131.247 | 0.14 | 63.24 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 5 | 1.388 | 1.383-1.390 | 0.44 | 0.67 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 5 | 132.510 | 132.458-132.634 | 0.13 | 63.90 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 17.315 | 17.286-17.345 | 0.34 | 8.35 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 1.327 | 1.319-1.328 | 0.63 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 18.641 | 18.608-18.674 | 0.36 | 8.99 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 5 | 5.129 | 5.128-5.131 | 0.05 | 2.47 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.118 | 5.116-5.119 | 0.07 | 2.47 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 131.233 | 131.209-131.240 | 0.02 | 63.29 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.378 | 1.374-1.386 | 0.87 | 0.66 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 137.731 | 137.714-137.767 | 0.04 | 66.42 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.119 | 5.113-5.126 | 0.25 | 2.47 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 17.309 | 17.286-17.350 | 0.37 | 8.35 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.330 | 1.327-1.333 | 0.41 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 23.754 | 23.752-23.800 | 0.20 | 11.46 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 5 | 138.852 | 138.841-139.073 | 0.17 | 66.96 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 5 | 1.389 | 1.382-1.393 | 0.77 | 0.67 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 5 | 140.246 | 140.237-140.464 | 0.16 | 67.63 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 18.703 | 18.660-18.745 | 0.45 | 9.02 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 1.340 | 1.336-1.349 | 0.92 | 0.65 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 20.044 | 20.000-20.082 | 0.41 | 9.67 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 5 | 5.117 | 5.113-5.120 | 0.13 | 2.47 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.104 | 5.102-5.105 | 0.06 | 2.46 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 138.941 | 138.924-138.949 | 0.02 | 67.00 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.391 | 1.384-1.397 | 0.95 | 0.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 145.446 | 145.429-145.454 | 0.02 | 70.14 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.118 | 5.116-5.120 | 0.09 | 2.47 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 18.820 | 18.808-18.837 | 0.15 | 9.08 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.344 | 1.342-1.347 | 0.34 | 0.65 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 25.286 | 25.272-25.308 | 0.14 | 12.19 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 5 | 49.435 | 49.425-49.450 | 0.05 | 95.36 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 5 | 1.277 | 1.275-1.287 | 0.94 | 2.46 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 5 | 50.716 | 50.691-50.733 | 0.08 | 97.83 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 6.454 | 6.450-6.471 | 0.32 | 12.45 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.312 | 1.304-1.314 | 0.77 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 7.769 | 7.755-7.784 | 0.38 | 14.99 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 5 | 5.097 | 5.095-5.097 | 0.05 | 2.46 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 5.105 | 5.103-5.107 | 0.08 | 9.85 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 49.470 | 49.446-49.475 | 0.06 | 95.43 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.310 | 1.307-1.313 | 0.46 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 55.884 | 55.860-55.893 | 0.06 | 107.80 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 5.100 | 5.099-5.103 | 0.08 | 9.84 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 6.519 | 6.515-6.527 | 0.18 | 12.57 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.311 | 1.302-1.316 | 1.06 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 12.930 | 12.922-12.942 | 0.16 | 24.94 | n/a | n/a |

Verdict: OK, 5 runs, 225 cases
