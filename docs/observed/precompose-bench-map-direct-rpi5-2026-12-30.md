# precompose-bench on the Raspberry Pi 5: mapping cost and direct opaque copy on an A76 core, observed 2026-12-30

`drm-harness precompose-bench` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4): 5 runs in one set of
`blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`, pinned to core 2 under the `performance`
governor. These are the figures `M` (`map-unmap`) and `K` (`direct`, `direct-heapsrc`) of section 11 of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md). Plan #504, item `map-rpi5`. Earlier pages, not
modified; the latest is [`precompose-bench-rpi5-2026-12-30.md`](precompose-bench-rpi5-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (computed or
concluded here), **not measured**. Board identifiers (host name, addresses, serial numbers, UART path) are not written
here.

These are CPU times only. **Nothing was displayed**: nothing was committed or shown, and **commit and latch are not
included**. A CPU blend is not hardware composition. This is non-milestone evidence and it never counts toward M1, M2 or
M3. It takes no decision on a shadow buffer.

## Result

All timings observed 2026-12-30 (medians of 5 runs); differences, shares and ratios inferred.

- **`map-unmap` (`M`, one destination and one overlay)** is 0.075 ms at 64x64, 0.079 ms at 256x256, 0.084-0.085 ms at
  1920x120, 0.096 ms at 960x540 and 0.149-0.150 ms at 1920x1080, about the same for the three kinds. That is 0.45 % to
  0.90 % of the 16.667 ms frame period.
- Against the one-frame totals `M` is large only for small overlays: at 64x64 it is 26-64 % of the mapped-source total
  and 132-231 % of the heap-source total; at 256x256, 1.7-4.5 % and 10.0-19.5 %.
- **`direct` (`K`, mapped overlay, opaque)**: 0.013, 0.191, 0.732, 1.476 and 6.591 ms at 64x64, 256x256, 1920x120,
  960x540 and 1920x1080. It is 4.5-5.0 % of the one-frame blend plus copy `b + c` and about 1.5 % of `blend+sync`.
- **`direct-heapsrc`**: 0.004, 0.035, 0.093, 0.303 and 1.287 ms. It is 4.7-11.5 % of `shadow-frame-heapsrc` `b + c`.
- In every size `direct` and `direct-heapsrc` are below `b + c` of the same source by more than both spreads. This is
  what rule 9 of section 12 compares; the rules are not applied here.
- Frame period 16.667 ms. Both direct copies, plus `map-unmap` of the same size, are below it at every size including
  1920x1080 (6.741 ms and 1.437 ms, sums of medians; with the largest single direct iteration, 7.784 ms and 1.567 ms).
  That says the CPU copy and mapping alone fit, not that a frame fits.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ab1e0bd222c5`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; 2596256 bytes; sha256 of it and of the scripts equal on host and board ([`binaries.sha256`](precompose-bench-map-direct-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-map-direct-rpi5-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home; removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; compatible `raspberrypi,5-model-b brcm,bcm2712`; 4 CPUs, one cpufreq policy (cpu0-3), 1500000-2400000 kHz; not rebooted | observed 2026-12-30 |
| DRM device | `/dev/dri/card1` is `vc4-drm` (`card0` is `v3d`); log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-30 |
| Frame period | 16.667 ms, from the active mode on HDMI-A-1: 148500 kHz, totals 2200x1125 ([`raw/drm-state-before.txt`](precompose-bench-map-direct-rpi5-2026-12-30/raw/drm-state-before.txt)) | inferred |
| Display client | none: no process held a `/dev/dri/` node in the scans before and after ([`raw/drm-clients-before.txt`](precompose-bench-map-direct-rpi5-2026-12-30/raw/drm-clients-before.txt), [`raw/drm-clients-after.txt`](precompose-bench-map-direct-rpi5-2026-12-30/raw/drm-clients-after.txt), both empty). A framebuffer allocated by `fbcon` was on a plane. Nothing was stopped | observed 2026-12-30 |
| Runner | [`precompose-bench-board-run.sh`](../../scripts/precompose-bench-board-run-README.md), detached with `nohup setsid`: `--cpu 2 --pin-governor --interval 0.5 --conditions ./conditions-sudo.sh --label a76` | observed 2026-12-30 |
| Command of each run | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`, 100 iterations (default), 205 `BENCH` lines per log | observed 2026-12-30 |
| Root use | the governor file is root-owned. [`raw/conditions-sudo.sh`](precompose-bench-map-direct-rpi5-2026-12-30/raw/conditions-sudo.sh) runs only `pin` and `restore` with the session user's passwordless sudo; the bench and the sampler ran as the session user. [`raw/around.sh`](precompose-bench-map-direct-rpi5-2026-12-30/raw/around.sh) used sudo to read open files, the DRM state and the kernel log | observed 2026-12-30 |
| Runs | 10:28:25 to 10:56:26 UTC, about 5.6 min each; all 5 exit 0, every `.err` file empty ([`raw/a76-meta.txt`](precompose-bench-map-direct-rpi5-2026-12-30/raw/a76-meta.txt), [`raw/a76.DONE`](precompose-bench-map-direct-rpi5-2026-12-30/raw/a76.DONE)) | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

### Governor, clock and temperature

PIN line ([`raw/a76-pin.txt`](precompose-bench-map-direct-rpi5-2026-12-30/raw/a76-pin.txt)): `PIN performance`. RESTORE line
([`raw/a76-restore.txt`](precompose-bench-map-direct-rpi5-2026-12-30/raw/a76-restore.txt)): `RESTORE ondemand ok`.

| Moment (UTC) | governor | clock kHz | temperature °C | Tag |
| --- | --- | --- | --- | --- |
| Before (10:28:25; `raw/a76-snap-before.txt`) | ondemand | 1500000 | 47.40 | observed 2026-12-30 |
| During the runs (3346 samples, `raw/a76-sample.txt`) | performance | 2400000 in all samples | 46.85-51.80 | observed 2026-12-30 |
| After, restored (10:56:26; `raw/a76-snap-after.txt`) | **ondemand** (as found) | 2400000 | 49.05 | observed 2026-12-30 |

SoC temperature: 47.40 °C before, 46.85-51.80 °C during the runs, 49.05 °C after (observed 2026-12-30). The governor during the runs is from the PIN line; the samples record clock and temperature only. The sampler was not
pinned to a core. `vcgencmd get_throttled` read `0x0` before and after, and the kernel log had no undervoltage line at
either time (observed 2026-12-30).

## Mapping cost

How to read the lines (read from source: [`precompose.rs`](../../tools/drm-harness/src/precompose.rs)):

- `map-unmap` is the two `map_dumb_buffer` calls plus the two unmaps. It includes tearing down the pages that the touch
  faulted in, because the unmap follows the touch.
- `map-touch` is one word read per page of the overlay and one word written per page of its rectangle in the base: page
  faults plus the accesses themselves, so an **upper bound** on the fault cost.
- `map` is all of it. Nothing is blended.
- `blend+sync` does **not** contain `M`: it binds DMA-BUFs, which are mapped once when bound. Its medians are within
  0.03 ms of `blend` here (inferred).

Table 1: mapping cost per size and kind, median over 5 runs in ms and run-to-run spread ((max - min) / median of the per-run medians) in %; observed 2026-12-30.

| size | kind | map-unmap ms | spread % | map-touch ms | spread % | map ms | spread % | map-unmap ns_max ms |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.075 | 8.75 | 0.001 | 2.57 | 0.076 | 8.67 | 0.095 |
| 64x64 | premul100 | 0.075 | 8.66 | 0.001 | 7.42 | 0.076 | 8.58 | 0.102 |
| 64x64 | premul25 | 0.075 | 0.62 | 0.001 | 12.55 | 0.075 | 0.52 | 0.098 |
| 256x256 | opaque | 0.079 | 0.94 | 0.005 | 1.39 | 0.085 | 0.90 | 0.106 |
| 256x256 | premul100 | 0.079 | 0.51 | 0.005 | 1.74 | 0.085 | 0.41 | 0.111 |
| 256x256 | premul25 | 0.079 | 0.61 | 0.005 | 1.72 | 0.085 | 0.50 | 0.107 |
| 1920x120 | opaque | 0.084 | 1.94 | 0.005 | 0.75 | 0.089 | 1.85 | 0.113 |
| 1920x120 | premul100 | 0.084 | 1.56 | 0.005 | 1.45 | 0.089 | 1.52 | 0.116 |
| 1920x120 | premul25 | 0.085 | 0.50 | 0.005 | 1.44 | 0.090 | 0.53 | 0.121 |
| 960x540 | opaque | 0.096 | 0.67 | 0.025 | 0.74 | 0.121 | 0.52 | 0.127 |
| 960x540 | premul100 | 0.096 | 0.62 | 0.025 | 0.89 | 0.121 | 0.52 | 0.140 |
| 960x540 | premul25 | 0.096 | 0.58 | 0.025 | 0.89 | 0.121 | 0.43 | 0.128 |
| 1920x1080 | opaque | 0.149 | 2.04 | 0.070 | 0.32 | 0.219 | 1.40 | 0.191 |
| 1920x1080 | premul100 | 0.149 | 2.11 | 0.070 | 0.40 | 0.219 | 1.66 | 0.200 |
| 1920x1080 | premul25 | 0.150 | 2.38 | 0.070 | 0.21 | 0.220 | 1.56 | 0.200 |

At 64x64 the `opaque` and `premul100` spreads of 8.7-8.8 % come from run 5, which read 0.081-0.082 ms against
0.074-0.076 ms in runs 1-4 (observed 2026-12-30; cause **not measured**).

Table 2: `map-unmap` as a share of the 16.667 ms frame period and of the same size and kind's one-frame total; shares inferred from medians observed 2026-12-30.

| size | kind | map-unmap ms | of frame period % | shadow-frame total ms | of it % | shadow-frame-heapsrc total ms | of it % |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.075 | 0.45 | 0.277 | 27.2 | 0.054 | 138.6 |
| 64x64 | premul100 | 0.075 | 0.45 | 0.291 | 25.9 | 0.057 | 132.2 |
| 64x64 | premul25 | 0.075 | 0.45 | 0.117 | 64.0 | 0.032 | 231.0 |
| 256x256 | opaque | 0.079 | 0.47 | 4.317 | 1.8 | 0.752 | 10.5 |
| 256x256 | premul100 | 0.079 | 0.48 | 4.542 | 1.7 | 0.789 | 10.0 |
| 256x256 | premul25 | 0.079 | 0.48 | 1.768 | 4.5 | 0.408 | 19.5 |

The share of the frame period at the other sizes is 0.50-0.51 % (1920x120), 0.58 % (960x540) and 0.90 % (1920x1080)
(inferred). The shares set `M` beside a total; `M` was not timed inside a one-frame iteration, so adding the two is a sum
of separate figures (inferred).

## Direct opaque copy

The direct paths have **no sync brackets** and **map once outside the timing**, like the shadow-frame paths; a blender
that maps per blend would add `M`. They write `source | 0xFF000000` over the rectangle and never load the destination in
the Rust source (read from source; the arm64 machine code was not inspected). `blend` and `blend+sync` use the mapped
overlay, so `direct` is the like-for-like comparison with them and `direct-heapsrc` is not compared with them. The
two-step `shadow` paths were **not measured** in this session.

Table 3: opaque, `direct` (mapped overlay) against `blend+sync` and against the `shadow-frame` blend plus copy parts of the same logs; ms; medians observed 2026-12-30, sums and ratios inferred.

| size | direct | spread % | direct ns_max | blend | blend+sync | spread % | direct : blend+sync | shadow-frame refresh | blend (b) | copy (c) | b + c | direct : (b + c) | shadow-frame total | direct : total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.013 | 1.01 | 0.017 | 0.787 | 0.788 | 0.02 | 0.016 | 0.016 | 0.258 | 0.003 | 0.261 | 0.049 | 0.277 | 0.047 |
| 256x256 | 0.191 | 0.06 | 0.232 | 12.437 | 12.438 | 0.01 | 0.015 | 0.167 | 4.114 | 0.035 | 4.149 | 0.046 | 4.317 | 0.044 |
| 1920x120 | 0.732 | 0.02 | 0.818 | 48.936 | 48.937 | 0.01 | 0.015 | 0.554 | 14.438 | 0.075 | 14.513 | 0.050 | 15.068 | 0.049 |
| 960x540 | 1.476 | 0.09 | 2.115 | 98.122 | 98.119 | 0.01 | 0.015 | 1.269 | 32.671 | 0.423 | 33.094 | 0.045 | 34.339 | 0.043 |
| 1920x1080 | 6.591 | 0.01 | 7.634 | 440.740 | 440.717 | 0.01 | 0.015 | 5.117 | 131.311 | 1.389 | 132.701 | 0.050 | 137.822 | 0.048 |

Table 4: opaque, `direct-heapsrc` (heap overlay) against the `shadow-frame-heapsrc` blend plus copy parts of the same logs; ms; medians observed 2026-12-30, sums and ratios inferred.

| size | direct-heapsrc | spread % | direct-heapsrc ns_max | shadow-frame-heapsrc refresh | blend (b) | copy (c) | b + c | direct-heapsrc : (b + c) | shadow-frame-heapsrc total | direct-heapsrc : total |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 0.004 | 4.16 | 0.011 | 0.016 | 0.035 | 0.003 | 0.038 | 0.115 | 0.054 | 0.082 |
| 256x256 | 0.035 | 0.58 | 0.062 | 0.168 | 0.550 | 0.034 | 0.584 | 0.060 | 0.752 | 0.047 |
| 1920x120 | 0.093 | 24.67 | 0.172 | 0.553 | 1.918 | 0.072 | 1.991 | 0.047 | 2.544 | 0.037 |
| 960x540 | 0.303 | 1.18 | 0.398 | 1.270 | 4.357 | 0.392 | 4.749 | 0.064 | 6.021 | 0.050 |
| 1920x1080 | 1.287 | 1.06 | 1.418 | 5.141 | 17.275 | 1.329 | 18.603 | 0.069 | 23.755 | 0.054 |

The `direct-heapsrc` spread at 1920x120 is 24.67 %: run 1 read 0.111 ms, runs 2-5 0.088-0.096 ms (observed 2026-12-30;
cause **not measured**). It does not change the comparison, which is a factor of about twenty (inferred).

## One-frame totals of the same logs

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 run-1.log ... run-5.log`
([`frame-fit.md`](precompose-bench-map-direct-rpi5-2026-12-30/frame-fit.md), exit 0). The `separate sum` columns read `n/a` because the `shadow` and
`shadow-refresh` paths were not run. 1920x120 `premul100` mapped fits by median (15.891 ms) but not by its largest single
iteration (16.973 ms, observed 2026-12-30).

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T10:28:25Z to 2026-12-30T10:50:50Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.016 | 0.258 | 0.003 | 0.277 | 0.05 | 0.323 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.016 | 0.035 | 0.003 | 0.054 | 0.24 | 0.065 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.016 | 0.272 | 0.003 | 0.291 | 0.04 | 0.316 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.016 | 0.038 | 0.003 | 0.057 | 0.23 | 0.076 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.016 | 0.098 | 0.003 | 0.117 | 0.16 | 0.142 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.016 | 0.013 | 0.003 | 0.032 | 0.45 | 0.043 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.167 | 4.114 | 0.035 | 4.317 | 0.02 | 4.785 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.168 | 0.550 | 0.034 | 0.752 | 0.16 | 0.877 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.168 | 4.340 | 0.035 | 4.542 | 0.02 | 5.127 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.168 | 0.588 | 0.034 | 0.789 | 0.10 | 0.949 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.168 | 1.564 | 0.036 | 1.768 | 0.15 | 2.101 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.168 | 0.204 | 0.035 | 0.408 | 0.40 | 0.457 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 0.554 | 14.438 | 0.075 | 15.068 | 0.05 | 15.641 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 0.553 | 1.918 | 0.072 | 2.544 | 0.26 | 2.830 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 0.553 | 15.262 | 0.076 | 15.891 | 0.16 | 16.973 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 0.553 | 2.055 | 0.072 | 2.680 | 0.22 | 3.026 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 0.556 | 5.471 | 0.082 | 6.109 | 0.05 | 6.793 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 0.558 | 0.708 | 0.081 | 1.349 | 0.69 | 1.844 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 1.269 | 32.671 | 0.423 | 34.339 | 0.20 | 35.723 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 1.270 | 4.357 | 0.392 | 6.021 | 0.17 | 6.680 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 1.259 | 34.504 | 0.441 | 36.202 | 0.10 | 39.050 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 1.284 | 4.767 | 0.433 | 6.484 | 0.18 | 7.056 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 1.266 | 12.331 | 0.400 | 13.996 | 0.32 | 14.833 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 1.275 | 1.629 | 0.393 | 3.296 | 0.39 | 3.978 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 5.117 | 131.311 | 1.389 | 137.822 | 0.02 | 139.637 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 5.141 | 17.275 | 1.329 | 23.755 | 0.26 | 24.731 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 5.112 | 138.744 | 1.391 | 145.261 | 0.02 | 148.000 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 5.113 | 18.815 | 1.344 | 25.275 | 0.38 | 26.140 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 5.090 | 49.394 | 1.314 | 55.789 | 0.08 | 56.863 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 5.117 | 6.521 | 1.312 | 12.952 | 0.29 | 13.925 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256, 1920x120; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256, 1920x120; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120, 960x540; premul25 heap: 64x64, 256x256, 1920x120, 960x540, 1920x1080.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Verbatim lines

The 1920x1080 opaque mapping and direct lines of run 1 (observed 2026-12-30):

```
BENCH case=1920x1080-opaque-map-unmap dst=1920x1080 src=1920x1080 covered=2073600 path=map-unmap ns_min=150258 ns_median=151980 ns_max=189184
BENCH case=1920x1080-opaque-map-touch dst=1920x1080 src=1920x1080 covered=2073600 path=map-touch ns_min=68740 ns_median=69722 ns_max=71000
BENCH case=1920x1080-opaque-map dst=1920x1080 src=1920x1080 covered=2073600 path=map ns_min=220184 ns_median=221905 ns_max=259702
BENCH case=1920x1080-opaque-direct dst=1920x1080 src=1920x1080 covered=2073600 path=direct ns_min=6577734 ns_median=6591327 ns_max=7634450
BENCH case=1920x1080-opaque-direct-heapsrc dst=1920x1080 src=1920x1080 covered=2073600 path=direct-heapsrc ns_min=1268584 ns_median=1287214 ns_max=1417695
```

## Not measured

- The mapping attribute, hardware counters and cache behaviour.
- Display, commit, wait for latch and any presented composed frame.
- `M` for more than one overlay, and `M` inside a blend or a one-frame iteration.
- The direct copy with per-blend mapping or sync brackets.
- The other three cores, and these paths under `ondemand`.
- The `shadow`, `shadow-heapsrc`, `shadow-refresh` and `heap` paths in this session.

## Left as found

Governor read back as `ondemand`, as before; no bench, runner, sampler or conditions process left; the temporary
directory removed; no package installed, no module loaded, no reboot, no boot, udev or DRM setting changed (observed
2026-12-30).

## Logs and runs table

Logs `run-1.log` to `run-5.log` in [`precompose-bench-map-direct-rpi5-2026-12-30/`](precompose-bench-map-direct-rpi5-2026-12-30/), each with a `run-N-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all exit 0:
`Verdict: OK, 205 cases parsed from a well-formed v1 log; timings only, not a display result.`). Below is the whole output
of `python3 -I scripts/precompose-bench-runs.py run-1.log ... run-5.log` ([`runs.md`](precompose-bench-map-direct-rpi5-2026-12-30/runs.md), exit 0):
`Verdict: OK, 5 runs, 205 cases`.

Table: precompose-bench over 5 runs, observed 2026-12-30T10:28:25Z to 2026-12-30T10:50:50Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-blend | blend | 4096 | 5 | 0.787 | 0.787-0.787 | 0.03 | 192.19 | n/a | n/a |
| 64x64-opaque-blend+sync | blend+sync | 4096 | 5 | 0.788 | 0.788-0.788 | 0.02 | 192.47 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.36 | 3.82 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.258 | 0.258-0.258 | 0.04 | 62.92 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.003 | 0.003-0.003 | 1.60 | 0.84 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.277 | 0.277-0.277 | 0.05 | 67.57 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.70 | 3.86 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.035 | 0.035-0.035 | 0.05 | 8.55 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.003 | 0.003-0.004 | 2.11 | 0.85 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.054 | 0.054-0.054 | 0.24 | 13.27 | n/a | n/a |
| 64x64-opaque-map-unmap | map-unmap | 4096 | 5 | 0.075 | 0.075-0.082 | 8.75 | 18.40 | n/a | n/a |
| 64x64-opaque-map-touch | map-touch | 4096 | 5 | 0.001 | 0.001-0.001 | 2.57 | 0.18 | n/a | n/a |
| 64x64-opaque-map | map | 4096 | 5 | 0.076 | 0.076-0.082 | 8.67 | 18.57 | n/a | n/a |
| 64x64-opaque-direct | direct | 4096 | 5 | 0.013 | 0.013-0.013 | 1.01 | 3.15 | n/a | n/a |
| 64x64-opaque-direct-heapsrc | direct-heapsrc | 4096 | 5 | 0.004 | 0.004-0.005 | 4.16 | 1.08 | n/a | n/a |
| 64x64-premul100-blend | blend | 4096 | 5 | 0.796 | 0.796-0.796 | 0.04 | 194.31 | n/a | n/a |
| 64x64-premul100-blend+sync | blend+sync | 4096 | 5 | 0.797 | 0.797-0.797 | 0.05 | 194.59 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.60 | 3.80 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.272 | 0.272-0.272 | 0.03 | 66.33 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.003 | 0.003-0.003 | 1.60 | 0.84 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.291 | 0.291-0.291 | 0.04 | 70.98 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.016 | 0.016-0.016 | 0.59 | 3.86 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.038 | 0.038-0.038 | 0.05 | 9.18 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.003 | 0.003-0.004 | 1.58 | 0.85 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.057 | 0.057-0.057 | 0.23 | 13.89 | n/a | n/a |
| 64x64-premul100-map-unmap | map-unmap | 4096 | 5 | 0.075 | 0.074-0.081 | 8.66 | 18.37 | n/a | n/a |
| 64x64-premul100-map-touch | map-touch | 4096 | 5 | 0.001 | 0.001-0.001 | 7.42 | 0.18 | n/a | n/a |
| 64x64-premul100-map | map | 4096 | 5 | 0.076 | 0.075-0.082 | 8.58 | 18.55 | n/a | n/a |
| 64x64-premul25-blend | blend | 1024 | 5 | 0.229 | 0.229-0.229 | 0.02 | 223.34 | n/a | n/a |
| 64x64-premul25-blend+sync | blend+sync | 1024 | 5 | 0.230 | 0.230-0.230 | 0.04 | 224.32 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.016 | 0.016-0.016 | 0.59 | 15.30 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.098 | 0.098-0.098 | 0.10 | 95.45 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.003 | 0.003-0.004 | 0.55 | 3.40 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.117 | 0.117-0.117 | 0.16 | 114.15 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.016 | 0.016-0.016 | 0.70 | 15.39 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.013 | 0.013-0.013 | 0.14 | 12.82 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.003 | 0.003-0.004 | 1.61 | 3.40 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.032 | 0.032-0.032 | 0.45 | 31.61 | n/a | n/a |
| 64x64-premul25-map-unmap | map-unmap | 4096 | 5 | 0.075 | 0.074-0.075 | 0.62 | 18.25 | n/a | n/a |
| 64x64-premul25-map-touch | map-touch | 4096 | 5 | 0.001 | 0.001-0.001 | 12.55 | 0.18 | n/a | n/a |
| 64x64-premul25-map | map | 4096 | 5 | 0.075 | 0.075-0.076 | 0.52 | 18.43 | n/a | n/a |
| 256x256-opaque-blend | blend | 65536 | 5 | 12.437 | 12.435-12.438 | 0.02 | 189.77 | n/a | n/a |
| 256x256-opaque-blend+sync | blend+sync | 65536 | 5 | 12.438 | 12.438-12.438 | 0.01 | 189.79 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.167 | 0.167-0.167 | 0.18 | 2.55 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 4.114 | 4.114-4.114 | 0.02 | 62.77 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.035 | 0.035-0.035 | 0.79 | 0.54 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 4.317 | 4.316-4.317 | 0.02 | 65.86 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.168 | 0.167-0.168 | 0.25 | 2.56 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 0.550 | 0.550-0.551 | 0.08 | 8.40 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.034 | 0.033-0.034 | 2.63 | 0.51 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 0.752 | 0.751-0.752 | 0.16 | 11.47 | n/a | n/a |
| 256x256-opaque-map-unmap | map-unmap | 65536 | 5 | 0.079 | 0.079-0.080 | 0.94 | 1.21 | n/a | n/a |
| 256x256-opaque-map-touch | map-touch | 65536 | 5 | 0.005 | 0.005-0.005 | 1.39 | 0.08 | n/a | n/a |
| 256x256-opaque-map | map | 65536 | 5 | 0.085 | 0.084-0.085 | 0.90 | 1.29 | n/a | n/a |
| 256x256-opaque-direct | direct | 65536 | 5 | 0.191 | 0.190-0.191 | 0.06 | 2.91 | n/a | n/a |
| 256x256-opaque-direct-heapsrc | direct-heapsrc | 65536 | 5 | 0.035 | 0.035-0.035 | 0.58 | 0.54 | n/a | n/a |
| 256x256-premul100-blend | blend | 65536 | 5 | 12.571 | 12.569-12.572 | 0.02 | 191.81 | n/a | n/a |
| 256x256-premul100-blend+sync | blend+sync | 65536 | 5 | 12.570 | 12.570-12.573 | 0.03 | 191.81 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.168 | 0.167-0.168 | 0.23 | 2.56 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 4.340 | 4.339-4.340 | 0.02 | 66.22 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.035 | 0.034-0.035 | 2.47 | 0.53 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 4.542 | 4.541-4.542 | 0.02 | 69.31 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.168 | 0.167-0.168 | 0.30 | 2.56 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 0.588 | 0.588-0.588 | 0.10 | 8.97 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.034 | 0.033-0.034 | 2.54 | 0.51 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 0.789 | 0.789-0.790 | 0.10 | 12.05 | n/a | n/a |
| 256x256-premul100-map-unmap | map-unmap | 65536 | 5 | 0.079 | 0.079-0.080 | 0.51 | 1.21 | n/a | n/a |
| 256x256-premul100-map-touch | map-touch | 65536 | 5 | 0.005 | 0.005-0.005 | 1.74 | 0.08 | n/a | n/a |
| 256x256-premul100-map | map | 65536 | 5 | 0.085 | 0.085-0.085 | 0.41 | 1.29 | n/a | n/a |
| 256x256-premul25-blend | blend | 16384 | 5 | 3.622 | 3.620-3.623 | 0.09 | 221.07 | n/a | n/a |
| 256x256-premul25-blend+sync | blend+sync | 16384 | 5 | 3.623 | 3.621-3.624 | 0.08 | 221.14 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 0.168 | 0.167-0.168 | 0.38 | 10.24 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 1.564 | 1.562-1.564 | 0.16 | 95.46 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.036 | 0.035-0.036 | 3.62 | 2.19 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 1.768 | 1.765-1.768 | 0.15 | 107.90 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 0.168 | 0.168-0.168 | 0.46 | 10.24 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.204 | 0.204-0.204 | 0.11 | 12.47 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.035 | 0.034-0.036 | 5.49 | 2.12 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 0.408 | 0.406-0.408 | 0.40 | 24.88 | n/a | n/a |
| 256x256-premul25-map-unmap | map-unmap | 65536 | 5 | 0.079 | 0.079-0.079 | 0.61 | 1.21 | n/a | n/a |
| 256x256-premul25-map-touch | map-touch | 65536 | 5 | 0.005 | 0.005-0.005 | 1.72 | 0.08 | n/a | n/a |
| 256x256-premul25-map | map | 65536 | 5 | 0.085 | 0.084-0.085 | 0.50 | 1.29 | n/a | n/a |
| 1920x120-opaque-blend | blend | 230400 | 5 | 48.936 | 48.934-48.939 | 0.01 | 212.40 | n/a | n/a |
| 1920x120-opaque-blend+sync | blend+sync | 230400 | 5 | 48.937 | 48.933-48.939 | 0.01 | 212.40 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 0.554 | 0.553-0.554 | 0.23 | 2.40 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 14.438 | 14.436-14.442 | 0.04 | 62.67 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.075 | 0.075-0.077 | 3.43 | 0.33 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 5 | 15.068 | 15.067-15.075 | 0.05 | 65.40 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 0.553 | 0.552-0.554 | 0.37 | 2.40 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 1.918 | 1.917-1.919 | 0.10 | 8.33 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.072 | 0.071-0.073 | 2.51 | 0.31 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 2.544 | 2.541-2.548 | 0.26 | 11.04 | n/a | n/a |
| 1920x120-opaque-map-unmap | map-unmap | 230400 | 5 | 0.084 | 0.084-0.085 | 1.94 | 0.36 | n/a | n/a |
| 1920x120-opaque-map-touch | map-touch | 230400 | 5 | 0.005 | 0.005-0.005 | 0.75 | 0.02 | n/a | n/a |
| 1920x120-opaque-map | map | 230400 | 5 | 0.089 | 0.089-0.091 | 1.85 | 0.39 | n/a | n/a |
| 1920x120-opaque-direct | direct | 230400 | 5 | 0.732 | 0.732-0.732 | 0.02 | 3.18 | n/a | n/a |
| 1920x120-opaque-direct-heapsrc | direct-heapsrc | 230400 | 5 | 0.093 | 0.088-0.111 | 24.67 | 0.40 | n/a | n/a |
| 1920x120-premul100-blend | blend | 230400 | 5 | 49.405 | 49.405-49.409 | 0.01 | 214.43 | n/a | n/a |
| 1920x120-premul100-blend+sync | blend+sync | 230400 | 5 | 49.407 | 49.405-49.410 | 0.01 | 214.44 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 0.553 | 0.553-0.554 | 0.23 | 2.40 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 15.262 | 15.242-15.268 | 0.17 | 66.24 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.076 | 0.075-0.077 | 2.59 | 0.33 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 5 | 15.891 | 15.873-15.898 | 0.16 | 68.97 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 0.553 | 0.553-0.553 | 0.12 | 2.40 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 2.055 | 2.054-2.056 | 0.11 | 8.92 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.072 | 0.071-0.076 | 6.23 | 0.31 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 2.680 | 2.679-2.685 | 0.22 | 11.63 | n/a | n/a |
| 1920x120-premul100-map-unmap | map-unmap | 230400 | 5 | 0.084 | 0.084-0.085 | 1.56 | 0.36 | n/a | n/a |
| 1920x120-premul100-map-touch | map-touch | 230400 | 5 | 0.005 | 0.005-0.005 | 1.45 | 0.02 | n/a | n/a |
| 1920x120-premul100-map | map | 230400 | 5 | 0.089 | 0.089-0.090 | 1.52 | 0.39 | n/a | n/a |
| 1920x120-premul25-blend | blend | 57600 | 5 | 14.010 | 14.010-14.011 | 0.01 | 243.23 | n/a | n/a |
| 1920x120-premul25-blend+sync | blend+sync | 57600 | 5 | 14.011 | 14.010-14.012 | 0.02 | 243.25 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 5 | 0.556 | 0.555-0.557 | 0.30 | 9.66 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 5 | 5.471 | 5.470-5.472 | 0.04 | 94.98 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 5 | 0.082 | 0.080-0.083 | 3.35 | 1.42 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 5 | 6.109 | 6.108-6.111 | 0.05 | 106.05 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 5 | 0.558 | 0.556-0.560 | 0.61 | 9.69 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 5 | 0.708 | 0.707-0.710 | 0.40 | 12.29 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 5 | 0.081 | 0.080-0.087 | 8.39 | 1.41 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 5 | 1.349 | 1.345-1.355 | 0.69 | 23.43 | n/a | n/a |
| 1920x120-premul25-map-unmap | map-unmap | 230400 | 5 | 0.085 | 0.085-0.085 | 0.50 | 0.37 | n/a | n/a |
| 1920x120-premul25-map-touch | map-touch | 230400 | 5 | 0.005 | 0.005-0.005 | 1.44 | 0.02 | n/a | n/a |
| 1920x120-premul25-map | map | 230400 | 5 | 0.090 | 0.090-0.091 | 0.53 | 0.39 | n/a | n/a |
| 960x540-opaque-blend | blend | 518400 | 5 | 98.122 | 98.115-98.127 | 0.01 | 189.28 | n/a | n/a |
| 960x540-opaque-blend+sync | blend+sync | 518400 | 5 | 98.119 | 98.118-98.127 | 0.01 | 189.27 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.269 | 1.262-1.271 | 0.76 | 2.45 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 32.671 | 32.629-32.696 | 0.20 | 63.02 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.423 | 0.415-0.438 | 5.45 | 0.82 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 34.339 | 34.327-34.396 | 0.20 | 66.24 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.270 | 1.264-1.276 | 0.95 | 2.45 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.357 | 4.352-4.372 | 0.47 | 8.40 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.392 | 0.386-0.394 | 1.99 | 0.76 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.021 | 6.019-6.030 | 0.17 | 11.61 | n/a | n/a |
| 960x540-opaque-map-unmap | map-unmap | 518400 | 5 | 0.096 | 0.096-0.096 | 0.67 | 0.19 | n/a | n/a |
| 960x540-opaque-map-touch | map-touch | 518400 | 5 | 0.025 | 0.025-0.025 | 0.74 | 0.05 | n/a | n/a |
| 960x540-opaque-map | map | 518400 | 5 | 0.121 | 0.121-0.121 | 0.52 | 0.23 | n/a | n/a |
| 960x540-opaque-direct | direct | 518400 | 5 | 1.476 | 1.475-1.477 | 0.09 | 2.85 | n/a | n/a |
| 960x540-opaque-direct-heapsrc | direct-heapsrc | 518400 | 5 | 0.303 | 0.302-0.306 | 1.18 | 0.59 | n/a | n/a |
| 960x540-premul100-blend | blend | 518400 | 5 | 99.164 | 99.158-99.173 | 0.01 | 191.29 | n/a | n/a |
| 960x540-premul100-blend+sync | blend+sync | 518400 | 5 | 99.167 | 99.164-99.175 | 0.01 | 191.29 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 1.259 | 1.258-1.274 | 1.20 | 2.43 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 34.504 | 34.494-34.522 | 0.08 | 66.56 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.441 | 0.431-0.443 | 2.73 | 0.85 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 36.202 | 36.197-36.232 | 0.10 | 69.83 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 1.284 | 1.279-1.285 | 0.43 | 2.48 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 4.767 | 4.763-4.770 | 0.15 | 9.19 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.433 | 0.430-0.434 | 1.15 | 0.84 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 6.484 | 6.476-6.488 | 0.18 | 12.51 | n/a | n/a |
| 960x540-premul100-map-unmap | map-unmap | 518400 | 5 | 0.096 | 0.096-0.097 | 0.62 | 0.19 | n/a | n/a |
| 960x540-premul100-map-touch | map-touch | 518400 | 5 | 0.025 | 0.025-0.025 | 0.89 | 0.05 | n/a | n/a |
| 960x540-premul100-map | map | 518400 | 5 | 0.121 | 0.121-0.122 | 0.52 | 0.23 | n/a | n/a |
| 960x540-premul25-blend | blend | 129600 | 5 | 28.523 | 28.520-28.525 | 0.02 | 220.09 | n/a | n/a |
| 960x540-premul25-blend+sync | blend+sync | 129600 | 5 | 28.522 | 28.520-28.525 | 0.02 | 220.08 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 1.266 | 1.259-1.271 | 0.95 | 9.77 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 12.331 | 12.330-12.336 | 0.05 | 95.14 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.400 | 0.359-0.413 | 13.51 | 3.09 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 13.996 | 13.960-14.005 | 0.32 | 108.00 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 1.275 | 1.273-1.276 | 0.19 | 9.83 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 1.629 | 1.625-1.632 | 0.46 | 12.57 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.393 | 0.390-0.398 | 2.05 | 3.03 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 3.296 | 3.290-3.303 | 0.39 | 25.43 | n/a | n/a |
| 960x540-premul25-map-unmap | map-unmap | 518400 | 5 | 0.096 | 0.096-0.097 | 0.58 | 0.19 | n/a | n/a |
| 960x540-premul25-map-touch | map-touch | 518400 | 5 | 0.025 | 0.025-0.025 | 0.89 | 0.05 | n/a | n/a |
| 960x540-premul25-map | map | 518400 | 5 | 0.121 | 0.121-0.122 | 0.43 | 0.23 | n/a | n/a |
| 1920x1080-opaque-blend | blend | 2073600 | 5 | 440.740 | 440.730-440.746 | 0.00 | 212.55 | n/a | n/a |
| 1920x1080-opaque-blend+sync | blend+sync | 2073600 | 5 | 440.717 | 440.707-440.732 | 0.01 | 212.54 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.117 | 5.115-5.126 | 0.21 | 2.47 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 131.311 | 131.293-131.320 | 0.02 | 63.33 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.389 | 1.385-1.392 | 0.53 | 0.67 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 137.822 | 137.820-137.843 | 0.02 | 66.47 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.141 | 5.128-5.146 | 0.35 | 2.48 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 17.275 | 17.268-17.303 | 0.20 | 8.33 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.329 | 1.318-1.334 | 1.25 | 0.64 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 23.755 | 23.723-23.785 | 0.26 | 11.46 | n/a | n/a |
| 1920x1080-opaque-map-unmap | map-unmap | 2073600 | 5 | 0.149 | 0.149-0.152 | 2.04 | 0.07 | n/a | n/a |
| 1920x1080-opaque-map-touch | map-touch | 2073600 | 5 | 0.070 | 0.070-0.070 | 0.32 | 0.03 | n/a | n/a |
| 1920x1080-opaque-map | map | 2073600 | 5 | 0.219 | 0.219-0.222 | 1.40 | 0.11 | n/a | n/a |
| 1920x1080-opaque-direct | direct | 2073600 | 5 | 6.591 | 6.590-6.591 | 0.01 | 3.18 | n/a | n/a |
| 1920x1080-opaque-direct-heapsrc | direct-heapsrc | 2073600 | 5 | 1.287 | 1.279-1.293 | 1.06 | 0.62 | n/a | n/a |
| 1920x1080-premul100-blend | blend | 2073600 | 5 | 444.970 | 444.955-444.985 | 0.01 | 214.59 | n/a | n/a |
| 1920x1080-premul100-blend+sync | blend+sync | 2073600 | 5 | 444.960 | 444.960-444.965 | 0.00 | 214.58 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 5.112 | 5.111-5.117 | 0.12 | 2.47 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 138.744 | 138.735-138.752 | 0.01 | 66.91 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.391 | 1.386-1.394 | 0.54 | 0.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 145.261 | 145.247-145.269 | 0.02 | 70.05 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 5.113 | 5.110-5.117 | 0.14 | 2.47 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 18.815 | 18.784-18.878 | 0.50 | 9.07 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.344 | 1.338-1.347 | 0.64 | 0.65 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 25.275 | 25.237-25.335 | 0.38 | 12.19 | n/a | n/a |
| 1920x1080-premul100-map-unmap | map-unmap | 2073600 | 5 | 0.149 | 0.149-0.152 | 2.11 | 0.07 | n/a | n/a |
| 1920x1080-premul100-map-touch | map-touch | 2073600 | 5 | 0.070 | 0.070-0.070 | 0.40 | 0.03 | n/a | n/a |
| 1920x1080-premul100-map | map | 2073600 | 5 | 0.219 | 0.219-0.222 | 1.66 | 0.11 | n/a | n/a |
| 1920x1080-premul25-blend | blend | 518400 | 5 | 126.114 | 126.109-126.123 | 0.01 | 243.28 | n/a | n/a |
| 1920x1080-premul25-blend+sync | blend+sync | 518400 | 5 | 126.114 | 126.104-126.120 | 0.01 | 243.27 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 5.090 | 5.087-5.096 | 0.16 | 9.82 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 49.394 | 49.376-49.418 | 0.08 | 95.28 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.314 | 1.307-1.322 | 1.18 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 55.789 | 55.781-55.827 | 0.08 | 107.62 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 5.117 | 5.115-5.126 | 0.21 | 9.87 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 6.521 | 6.508-6.528 | 0.30 | 12.58 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.312 | 1.299-1.315 | 1.25 | 2.53 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 12.952 | 12.926-12.964 | 0.29 | 24.98 | n/a | n/a |
| 1920x1080-premul25-map-unmap | map-unmap | 2073600 | 5 | 0.150 | 0.149-0.152 | 2.38 | 0.07 | n/a | n/a |
| 1920x1080-premul25-map-touch | map-touch | 2073600 | 5 | 0.070 | 0.070-0.070 | 0.21 | 0.03 | n/a | n/a |
| 1920x1080-premul25-map | map | 2073600 | 5 | 0.220 | 0.218-0.222 | 1.56 | 0.11 | n/a | n/a |

Verdict: OK, 5 runs, 205 cases
