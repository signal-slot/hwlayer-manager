# precompose-bench on the Raspberry Pi 4 (BCM2711, Cortex-A72): one-frame CPU blend, full-size and 1080x1080, observed 2026-12-30

`drm-harness precompose-bench` with the opt-in one-frame paths (`shadow-frame`, `shadow-frame-heapsrc`: refresh, blend
and copy in one timed iteration) and the separate shadow paths, on one Cortex-A72 core (cpu2). Two sets of 5 runs:
**set A** with `--output 1920x1080`, **set B** at the connector's 1080x1080. Plan #504, item `bench-rpi4`. Earlier pages
(not modified): [`precompose-bench-rpi4-2026-12-25.md`](precompose-bench-rpi4-2026-12-25.md),
[`precompose-bench-rpi4-2026-12-27.md`](precompose-bench-rpi4-2026-12-27.md),
[`precompose-bench-rpi4-2026-12-28.md`](precompose-bench-rpi4-2026-12-28.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. These are non-milestone timings of a CPU blend on dumb buffers, not a display
result: nothing was committed or shown, and they never count toward M1, M2 or M3.

## `--output 1920x1080`: allowed

The vc4 driver allowed the bench to allocate its 1920x1080 XR24 dumb buffers: exit 0, empty stderr, header
`output=1920x1080`, in all 5 runs of set A (observed 2026-12-30). A short probe (`--sizes 1920x1080 --paths
shadow-frame,shadow-frame-heapsrc --iterations 2`) also exited 0 before the session; its output is not part of the logs.

**Set A is a full-size blend timing, not a displayed frame.** The bench commits nothing and needs no mode (read from
source, `tools/drm-harness/src/precompose.rs`). The attached sink is a 1080x1080 panel with no 1920x1080 mode
(2026-12-28 page). No 1920x1080 picture existed on this board.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `74d7001d` (tip this item started from; has the one-frame paths) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `988ea7f69dd184c748354a51864033c47a9838c6a91099544352bfb6b21ddd88`, equal on host and on the board | observed 2026-12-30 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory on the board's disk (not the tmpfs `/tmp`), with `precompose-board-conditions.sh` (sha256 equal on both sides); removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 4 Model B, `Linux 6.12.62+rpt-rpi-v8`; not rebooted | observed 2026-12-30 |
| DRM device | `/dev/dri/card1`, driver `vc4-drm` (checked in sysfs) | observed 2026-12-30 |
| Display client | none running before, at the start of each run, or after (`pgrep -x` for weston, labwc, wayfire, Xorg, Xwayland, sway, cage, kwin_wayland, gnome-shell, lightdm, drm-harness); none stopped or started | observed 2026-12-30 |
| cpufreq governor | before `ondemand`; during `ondemand` (read at each run start); after `ondemand`. The governor file is writable by root only: `pin` printed `PIN skipped scaling_governor not writable`, and `sudo` was not used. `restore` printed `RESTORE ondemand ok` | observed 2026-12-30 |
| Clock | before 1800000 kHz; during, 2261 samples at 1 s on policy0, **every one 1800000 kHz** (the maximum), none below; after 1800000 kHz | observed 2026-12-30 |
| Temperature (`cpu-thermal`) | before 65.2 °C; during 65.7 to 80.3 °C (median 76.9 °C); after 78.4 °C | observed 2026-12-30 |
| Firmware throttle flags | `vcgencmd get_throttled` = `0x0` before, after each of the 10 runs and after the session | observed 2026-12-30 |
| Sampler | pinned to cpu0, the bench to cpu2 (`taskset`) | observed 2026-12-30 |
| Mapping attribute | **not measured** (see the 2026-12-27 page) | not measured |
| Restored | governor never changed (read back `ondemand`); no process left; directory removed; no package or module installed, no reboot, no mode, EDID, boot, DRM or udev change | observed 2026-12-30 |

Both sets use `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b
--sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`
(set A adds `--output 1920x1080`), 100 iterations, 225 `BENCH` lines per log. The runs were started detached
(`nohup setsid`, [`raw/session.sh`](precompose-bench-rpi4-2026-12-30/raw/session.sh)) and alternated A1, B1, ... A5, B5.

| set | output | runs | time (UTC) | per run | exit, stderr |
| --- | --- | --- | --- | --- | --- |
| A | 1920x1080 (`--output`) | 5 | 06:31:32 to 07:06:25, alternating with B | 273 s | all 0, empty |
| B | 1080x1080 (connector mode) | 5 | 06:36:05 to 07:09:27, alternating with A | 182 s | all 0, empty |

Logs and per-run summaries (`precompose-bench-summary.py`, all exit 0) are in
[`precompose-bench-rpi4-2026-12-30/`](precompose-bench-rpi4-2026-12-30/); snapshots, samples, per-run times, `PIN` and
`RESTORE` lines are in [`raw/`](precompose-bench-rpi4-2026-12-30/raw/). Each summary ends
`Verdict: OK, 225 cases parsed from a well-formed v1 log; timings only, not a display result.` `precompose-bench-runs.py`
ends `Verdict: OK, 5 runs, 225 cases` for each set (observed 2026-12-30).

## Set A: full-size buffers, 1920x1080 (a timing, not a displayed frame)

**Frame period: 16.667 ms**, a hypothetical 1920x1080 at 60 Hz (no such mode exists on this sink).

`python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 bench-a-run*.log`, observed 2026-12-30 (sums, differences and fits inferred):

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T06:31:32Z to 2026-12-30T07:01:52Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.034 | 0.607 | 0.005 | 0.647 | 3.90 | 0.753 | 16.667 | yes | yes | 0.647 | -0.04 |
| 64x64 | 64x64 | opaque | heap | 0.035 | 0.074 | 0.005 | 0.114 | 5.69 | 0.153 | 16.667 | yes | yes | 0.114 | +0.24 |
| 64x64 | 64x64 | premul100 | mapped | 0.035 | 0.647 | 0.005 | 0.687 | 3.91 | 1.154 | 16.667 | yes | yes | 0.683 | +0.67 |
| 64x64 | 64x64 | premul100 | heap | 0.034 | 0.083 | 0.005 | 0.122 | 4.66 | 0.190 | 16.667 | yes | yes | 0.118 | +3.80 |
| 64x64 | 64x64 | premul25 | mapped | 0.030 | 0.237 | 0.005 | 0.272 | 3.39 | 0.344 | 16.667 | yes | yes | 0.277 | -1.64 |
| 64x64 | 64x64 | premul25 | heap | 0.034 | 0.027 | 0.005 | 0.067 | 9.57 | 0.093 | 16.667 | yes | yes | 0.066 | +0.98 |
| 256x256 | 256x256 | opaque | mapped | 0.498 | 9.713 | 0.089 | 10.302 | 3.19 | 11.576 | 16.667 | yes | yes | 10.305 | -0.04 |
| 256x256 | 256x256 | opaque | heap | 0.499 | 1.179 | 0.090 | 1.771 | 1.68 | 2.185 | 16.667 | yes | yes | 1.779 | -0.48 |
| 256x256 | 256x256 | premul100 | mapped | 0.506 | 10.347 | 0.089 | 10.945 | 3.26 | 11.600 | 16.667 | yes | yes | 10.906 | +0.36 |
| 256x256 | 256x256 | premul100 | heap | 0.498 | 1.322 | 0.092 | 1.916 | 2.74 | 2.426 | 16.667 | yes | yes | 1.922 | -0.30 |
| 256x256 | 256x256 | premul25 | mapped | 0.506 | 3.782 | 0.089 | 4.378 | 3.20 | 4.945 | 16.667 | yes | yes | 4.341 | +0.85 |
| 256x256 | 256x256 | premul25 | heap | 0.498 | 0.423 | 0.095 | 1.015 | 2.77 | 1.170 | 16.667 | yes | yes | 0.979 | +3.69 |
| 1920x120 | 1920x120 | opaque | mapped | 1.632 | 34.234 | 0.519 | 36.409 | 3.62 | 41.388 | 16.667 | no | no | 36.496 | -0.24 |
| 1920x120 | 1920x120 | opaque | heap | 1.629 | 4.092 | 0.530 | 6.266 | 1.81 | 8.604 | 16.667 | yes | yes | 6.342 | -1.20 |
| 1920x120 | 1920x120 | premul100 | mapped | 1.630 | 36.529 | 0.525 | 38.718 | 0.27 | 42.994 | 16.667 | no | no | 38.757 | -0.10 |
| 1920x120 | 1920x120 | premul100 | heap | 1.632 | 4.943 | 0.532 | 7.132 | 0.55 | 8.056 | 16.667 | yes | yes | 7.002 | +1.86 |
| 1920x120 | 1920x120 | premul25 | mapped | 1.632 | 13.335 | 0.465 | 15.460 | 0.67 | 17.253 | 16.667 | yes | no | 15.406 | +0.35 |
| 1920x120 | 1920x120 | premul25 | heap | 1.640 | 1.702 | 0.401 | 3.767 | 0.75 | 4.509 | 16.667 | yes | yes | 3.629 | +3.78 |
| 960x540 | 960x540 | opaque | mapped | 3.929 | 77.249 | 1.319 | 82.506 | 0.14 | 89.366 | 16.667 | no | no | 82.605 | -0.12 |
| 960x540 | 960x540 | opaque | heap | 3.939 | 9.264 | 1.177 | 14.390 | 0.25 | 17.057 | 16.667 | yes | no | 14.564 | -1.19 |
| 960x540 | 960x540 | premul100 | mapped | 4.021 | 82.331 | 1.316 | 87.676 | 0.06 | 90.155 | 16.667 | no | no | 87.587 | +0.10 |
| 960x540 | 960x540 | premul100 | heap | 4.029 | 10.986 | 1.188 | 16.206 | 0.33 | 19.195 | 16.667 | yes | no | 15.802 | +2.55 |
| 960x540 | 960x540 | premul25 | mapped | 4.033 | 30.077 | 1.262 | 35.383 | 0.10 | 39.859 | 16.667 | no | no | 35.183 | +0.57 |
| 960x540 | 960x540 | premul25 | heap | 4.014 | 3.614 | 1.136 | 8.774 | 0.51 | 11.804 | 16.667 | yes | yes | 8.525 | +2.92 |
| 1920x1080 | 1920x1080 | opaque | mapped | 16.127 | 308.560 | 3.634 | 328.377 | 0.09 | 337.437 | 16.667 | no | no | 328.064 | +0.10 |
| 1920x1080 | 1920x1080 | opaque | heap | 16.123 | 36.829 | 3.451 | 56.407 | 0.48 | 61.299 | 16.667 | no | no | 56.385 | +0.04 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 15.995 | 328.961 | 3.643 | 348.716 | 0.04 | 357.442 | 16.667 | no | no | 348.823 | -0.03 |
| 1920x1080 | 1920x1080 | premul100 | heap | 16.012 | 42.386 | 3.455 | 61.880 | 0.36 | 64.520 | 16.667 | no | no | 61.996 | -0.19 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 16.122 | 120.102 | 3.649 | 139.872 | 0.21 | 156.930 | 16.667 | no | no | 139.753 | +0.08 |
| 1920x1080 | 1920x1080 | premul25 | heap | 16.146 | 13.737 | 3.443 | 33.340 | 0.18 | 37.663 | 16.667 | no | no | 33.064 | +0.84 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Set A, overlay sizes whose median one-frame total fits the 16.667 ms frame period (inferred):

| overlay source | opaque | premul100 | premul25 |
| --- | --- | --- | --- |
| mapped (`shadow-frame`) | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256, 1920x120 (its `ns_max` 17.3 ms does not fit) |
| heap (`shadow-frame-heapsrc`) | 64x64, 256x256, 1920x120, 960x540 (`ns_max` 17.1 ms does not) | 64x64, 256x256, 1920x120, 960x540 (16.2 ms, 0.46 ms spare; `ns_max` 19.2 ms does not) | 64x64, 256x256, 1920x120, 960x540 |

The full 1920x1080 overlay fits in no case: 140 to 349 ms mapped, 33 to 62 ms heap.

<details><summary>Set A: full output of <code>precompose-bench-runs.py</code> (225 rows)</summary>

Table: precompose-bench over 5 runs, observed 2026-12-30T06:31:32Z to 2026-12-30T07:01:52Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.608 | 0.588-0.608 | 3.19 | 148.35 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.72 | 1.31 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.613 | 0.594-0.613 | 3.18 | 149.67 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.075 | 0.074-0.075 | 0.30 | 18.21 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.03 | 1.31 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.080 | 0.080-0.080 | 0.19 | 19.50 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 5 | 0.034 | 0.032-0.035 | 7.61 | 8.32 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.034 | 0.029-0.035 | 17.58 | 8.38 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.607 | 0.588-0.607 | 3.17 | 148.20 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.05 | 1.31 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.647 | 0.622-0.648 | 3.90 | 157.92 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.035 | 0.029-0.035 | 18.16 | 8.44 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.074 | 0.074-0.074 | 0.32 | 18.15 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.39 | 1.30 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.114 | 0.108-0.115 | 5.69 | 27.90 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.648 | 0.627-0.648 | 3.24 | 158.15 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.03 | 1.31 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.653 | 0.632-0.653 | 3.22 | 159.46 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.083 | 0.083-0.083 | 0.42 | 20.25 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.03 | 1.30 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.088 | 0.088-0.088 | 0.34 | 21.55 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.029-0.030 | 3.70 | 7.22 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.035 | 0.029-0.035 | 17.72 | 8.42 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.647 | 0.627-0.648 | 3.18 | 158.04 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 1.39 | 1.30 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.687 | 0.661-0.688 | 3.91 | 167.79 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.034 | 0.029-0.034 | 16.15 | 8.31 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.083 | 0.083-0.083 | 0.58 | 20.20 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 0.36 | 1.31 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.122 | 0.117-0.123 | 4.66 | 29.86 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.237 | 0.230-0.238 | 3.30 | 231.86 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.005 | 0.005-0.005 | 0.34 | 5.17 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.243 | 0.235-0.243 | 3.23 | 237.05 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 5 | 0.027 | 0.027-0.027 | 1.17 | 26.28 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 5 | 0.005 | 0.005-0.005 | 0.36 | 5.17 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 5 | 0.032 | 0.032-0.032 | 0.98 | 31.43 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 5 | 0.034 | 0.033-0.035 | 3.48 | 8.32 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.030 | 0.028-0.030 | 4.83 | 29.17 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.237 | 0.229-0.237 | 3.32 | 231.53 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.005 | 0.005-0.005 | 0.36 | 5.17 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.272 | 0.263-0.272 | 3.39 | 265.88 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.034 | 0.029-0.035 | 18.26 | 33.58 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.027 | 0.027-0.027 | 0.96 | 26.44 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.005 | 0.005-0.005 | 0.72 | 5.17 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.067 | 0.061-0.067 | 9.57 | 65.36 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 9.704 | 9.397-9.710 | 3.22 | 148.06 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.089 | 0.085-0.090 | 5.51 | 1.35 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 9.792 | 9.482-9.800 | 3.25 | 149.42 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.177 | 1.169-1.179 | 0.92 | 17.97 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.089 | 0.085-0.091 | 6.53 | 1.36 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.267 | 1.254-1.270 | 1.26 | 19.34 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 5 | 0.513 | 0.499-0.534 | 6.73 | 7.83 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.498 | 0.484-0.499 | 3.02 | 7.60 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.713 | 9.406-9.717 | 3.20 | 148.21 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.089 | 0.085-0.089 | 4.68 | 1.36 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 10.302 | 9.977-10.306 | 3.19 | 157.19 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.499 | 0.484-0.499 | 2.99 | 7.61 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.179 | 1.175-1.182 | 0.57 | 17.99 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.090 | 0.085-0.091 | 6.52 | 1.37 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 1.771 | 1.746-1.776 | 1.68 | 27.02 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 10.345 | 10.015-10.349 | 3.23 | 157.86 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.090 | 0.085-0.091 | 6.39 | 1.37 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 10.436 | 10.101-10.440 | 3.25 | 159.24 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.358 | 1.325-1.382 | 4.14 | 20.72 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.093 | 0.085-0.097 | 13.69 | 1.41 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.455 | 1.410-1.479 | 4.74 | 22.21 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 5 | 0.471 | 0.453-0.475 | 4.69 | 7.18 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.506 | 0.493-0.506 | 2.57 | 7.72 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 10.347 | 10.017-10.350 | 3.22 | 157.88 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.089 | 0.085-0.090 | 5.06 | 1.36 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 10.945 | 10.596-10.953 | 3.26 | 167.01 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.498 | 0.483-0.498 | 3.13 | 7.60 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.322 | 1.312-1.337 | 1.90 | 20.17 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.092 | 0.087-0.097 | 11.33 | 1.41 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 1.916 | 1.886-1.938 | 2.74 | 29.23 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 3.782 | 3.659-3.785 | 3.35 | 230.85 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.089 | 0.087-0.089 | 2.07 | 5.41 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 3.871 | 3.746-3.874 | 3.32 | 236.24 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 5 | 0.418 | 0.417-0.424 | 1.77 | 25.54 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 5 | 0.091 | 0.086-0.092 | 6.41 | 5.56 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 5 | 0.510 | 0.508-0.513 | 1.02 | 31.13 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 5 | 0.470 | 0.454-0.494 | 8.61 | 7.17 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 0.506 | 0.492-0.507 | 2.78 | 30.88 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 3.782 | 3.660-3.782 | 3.24 | 230.85 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.089 | 0.086-0.089 | 3.69 | 5.42 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 4.378 | 4.238-4.378 | 3.20 | 267.19 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 0.498 | 0.483-0.499 | 3.07 | 30.42 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.423 | 0.420-0.425 | 1.13 | 25.79 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.095 | 0.091-0.098 | 8.15 | 5.78 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 1.015 | 0.994-1.022 | 2.77 | 61.96 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 5 | 34.212 | 33.119-34.223 | 3.23 | 148.49 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 5 | 0.537 | 0.487-0.551 | 11.95 | 2.33 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 5 | 34.763 | 33.611-34.795 | 3.41 | 150.88 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 4.084 | 4.065-4.094 | 0.70 | 17.72 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.512 | 0.494-0.533 | 7.52 | 2.22 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 4.598 | 4.562-4.621 | 1.27 | 19.95 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 5 | 1.747 | 1.695-1.770 | 4.29 | 7.58 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 1.632 | 1.560-1.645 | 5.16 | 7.08 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 34.234 | 33.125-34.270 | 3.34 | 148.59 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.519 | 0.465-0.543 | 15.12 | 2.25 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 5 | 36.409 | 35.141-36.458 | 3.62 | 158.03 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 1.629 | 1.565-1.646 | 4.96 | 7.07 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 4.092 | 4.089-4.097 | 0.19 | 17.76 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.530 | 0.499-0.549 | 9.43 | 2.30 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 6.266 | 6.184-6.297 | 1.81 | 27.20 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 5 | 36.463 | 36.425-36.464 | 0.11 | 158.26 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 5 | 0.532 | 0.502-0.547 | 8.42 | 2.31 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 5 | 36.999 | 36.943-37.014 | 0.19 | 160.58 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 4.716 | 4.692-4.746 | 1.16 | 20.47 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.524 | 0.499-0.529 | 5.73 | 2.27 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 5.243 | 5.195-5.279 | 1.61 | 22.75 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 5 | 1.762 | 1.748-1.780 | 1.79 | 7.65 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 1.630 | 1.617-1.637 | 1.21 | 7.08 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 36.529 | 36.500-36.543 | 0.12 | 158.54 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.525 | 0.493-0.560 | 12.71 | 2.28 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 5 | 38.718 | 38.630-38.733 | 0.27 | 168.05 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 1.632 | 1.622-1.634 | 0.72 | 7.08 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 4.943 | 4.939-4.977 | 0.77 | 21.45 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.532 | 0.516-0.540 | 4.57 | 2.31 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 7.132 | 7.109-7.148 | 0.55 | 30.95 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 5 | 13.311 | 13.310-13.315 | 0.04 | 231.10 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 5 | 0.353 | 0.343-0.380 | 10.48 | 6.12 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 5 | 13.670 | 13.657-13.693 | 0.27 | 237.33 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 5 | 1.501 | 1.496-1.517 | 1.40 | 26.06 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 5 | 0.386 | 0.382-0.390 | 2.05 | 6.70 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 5 | 1.889 | 1.887-1.906 | 1.05 | 32.80 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 5 | 1.743 | 1.741-1.752 | 0.63 | 7.56 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 5 | 1.632 | 1.624-1.635 | 0.65 | 28.34 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 5 | 13.335 | 13.323-13.344 | 0.16 | 231.51 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 5 | 0.465 | 0.436-0.502 | 14.18 | 8.08 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 5 | 15.460 | 15.396-15.499 | 0.67 | 268.40 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 5 | 1.640 | 1.635-1.656 | 1.34 | 28.48 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 5 | 1.702 | 1.699-1.704 | 0.33 | 29.54 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 5 | 0.401 | 0.399-0.425 | 6.56 | 6.96 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 5 | 3.767 | 3.756-3.784 | 0.75 | 65.39 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 5 | 77.174 | 77.147-77.202 | 0.07 | 148.87 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 5 | 1.331 | 1.325-1.344 | 1.43 | 2.57 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 5 | 78.501 | 78.466-78.513 | 0.06 | 151.43 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 9.287 | 9.266-9.304 | 0.42 | 17.92 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.176 | 1.174-1.184 | 0.86 | 2.27 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 10.476 | 10.456-10.497 | 0.39 | 20.21 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 5 | 4.100 | 4.085-4.109 | 0.58 | 7.91 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 3.929 | 3.927-3.937 | 0.25 | 7.58 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 77.249 | 77.196-77.327 | 0.17 | 149.01 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.319 | 1.303-1.333 | 2.27 | 2.54 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 82.506 | 82.479-82.594 | 0.14 | 159.16 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 3.939 | 3.920-3.949 | 0.74 | 7.60 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 9.264 | 9.262-9.283 | 0.24 | 17.87 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.177 | 1.164-1.184 | 1.73 | 2.27 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 14.390 | 14.378-14.414 | 0.25 | 27.76 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 5 | 82.213 | 82.211-82.245 | 0.04 | 158.59 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 5 | 1.356 | 1.320-1.360 | 2.89 | 2.62 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 5 | 83.572 | 83.552-83.578 | 0.03 | 161.21 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 10.594 | 10.587-10.606 | 0.19 | 20.44 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.191 | 1.176-1.208 | 2.69 | 2.30 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 11.783 | 11.778-11.802 | 0.20 | 22.73 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 5 | 4.018 | 4.012-4.030 | 0.44 | 7.75 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 4.021 | 4.010-4.036 | 0.64 | 7.76 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 82.331 | 82.309-82.349 | 0.05 | 158.82 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.316 | 1.296-1.327 | 2.41 | 2.54 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 87.676 | 87.645-87.697 | 0.06 | 169.13 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 4.029 | 4.017-4.035 | 0.43 | 7.77 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 10.986 | 10.948-10.997 | 0.44 | 21.19 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.188 | 1.175-1.193 | 1.55 | 2.29 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 16.206 | 16.172-16.225 | 0.33 | 31.26 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 5 | 29.979 | 29.967-30.013 | 0.15 | 231.32 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 5 | 1.191 | 1.185-1.208 | 1.89 | 9.19 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 5 | 31.182 | 31.164-31.202 | 0.12 | 240.60 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 3.385 | 3.383-3.391 | 0.26 | 26.12 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 1.126 | 1.119-1.133 | 1.21 | 8.69 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 4.516 | 4.504-4.534 | 0.65 | 34.85 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 5 | 4.013 | 4.004-4.027 | 0.59 | 7.74 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 4.033 | 4.030-4.040 | 0.25 | 31.12 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 30.077 | 30.059-30.106 | 0.15 | 232.08 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 1.262 | 1.235-1.280 | 3.58 | 9.74 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 35.383 | 35.381-35.416 | 0.10 | 273.02 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 4.014 | 4.007-4.021 | 0.33 | 30.97 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 3.614 | 3.604-3.633 | 0.81 | 27.88 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 1.136 | 1.128-1.138 | 0.85 | 8.76 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 8.774 | 8.754-8.799 | 0.51 | 67.70 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 5 | 308.254 | 308.216-308.362 | 0.05 | 148.66 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 5 | 3.684 | 3.666-3.701 | 0.94 | 1.78 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 5 | 311.927 | 311.880-312.086 | 0.07 | 150.43 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 36.817 | 36.746-36.837 | 0.25 | 17.76 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 3.441 | 3.436-3.456 | 0.58 | 1.66 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 40.265 | 40.201-40.298 | 0.24 | 19.42 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 5 | 16.127 | 16.113-16.147 | 0.21 | 7.78 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 16.127 | 16.108-16.144 | 0.22 | 7.78 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 308.560 | 308.439-308.744 | 0.10 | 148.80 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 3.634 | 3.632-3.657 | 0.69 | 1.75 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 328.377 | 328.242-328.532 | 0.09 | 158.36 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 16.123 | 16.085-16.159 | 0.45 | 7.78 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 36.829 | 36.696-36.887 | 0.52 | 17.76 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 3.451 | 3.445-3.461 | 0.46 | 1.66 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 56.407 | 56.281-56.551 | 0.48 | 27.20 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 5 | 328.850 | 328.803-328.927 | 0.04 | 158.59 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 5 | 3.662 | 3.645-3.677 | 0.86 | 1.77 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 5 | 332.532 | 332.409-332.617 | 0.06 | 160.36 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 42.234 | 42.096-42.363 | 0.63 | 20.37 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 3.450 | 3.439-3.456 | 0.51 | 1.66 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 45.705 | 45.561-45.824 | 0.58 | 22.04 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 5 | 16.312 | 16.265-16.335 | 0.42 | 7.87 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 15.995 | 15.973-16.030 | 0.35 | 7.71 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 328.961 | 328.928-329.060 | 0.04 | 158.64 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 3.643 | 3.639-3.667 | 0.76 | 1.76 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 348.716 | 348.612-348.743 | 0.04 | 168.17 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 16.012 | 15.998-16.026 | 0.17 | 7.72 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 42.386 | 42.308-42.532 | 0.53 | 20.44 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 3.455 | 3.446-3.483 | 1.06 | 1.67 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 61.880 | 61.800-62.022 | 0.36 | 29.84 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 5 | 119.964 | 119.951-120.000 | 0.04 | 231.41 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 5 | 3.649 | 3.630-3.659 | 0.81 | 7.04 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 5 | 123.614 | 123.587-123.633 | 0.04 | 238.45 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 13.475 | 13.427-13.526 | 0.73 | 25.99 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 3.448 | 3.428-3.476 | 1.41 | 6.65 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 16.924 | 16.882-16.993 | 0.66 | 32.65 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 5 | 16.140 | 16.119-16.169 | 0.31 | 7.78 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 16.122 | 16.103-16.202 | 0.61 | 31.10 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 120.102 | 120.051-120.189 | 0.11 | 231.68 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 3.649 | 3.604-3.686 | 2.23 | 7.04 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 139.872 | 139.829-140.122 | 0.21 | 269.81 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 16.146 | 16.121-16.200 | 0.49 | 31.15 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 13.737 | 13.701-13.765 | 0.47 | 26.50 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 3.443 | 3.426-3.448 | 0.62 | 6.64 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 33.340 | 33.302-33.364 | 0.18 | 64.31 | n/a | n/a |

Verdict: OK, 5 runs, 225 cases

</details>

## Set B: connector mode, 1080x1080 (1920-wide sizes clipped)

**Frame period: 16.647 ms** (60.07 Hz, the connector's preferred mode, 2026-12-28 page). `1920x120` is clipped to
1080x120 and `1920x1080` to 1080x1080 (`dst=` in the logs); "fits" for them means the clipped overlay only.

`python3 -I scripts/precompose-frame-fit.py --refresh-hz 60.07 bench-b-run*.log`, observed 2026-12-30 (sums, differences and fits inferred):

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T06:36:05Z to 2026-12-30T07:06:25Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.032 | 0.607 | 0.015 | 0.655 | 0.15 | 0.783 | 16.647 | yes | yes | 0.654 | +0.21 |
| 64x64 | 64x64 | opaque | heap | 0.032 | 0.074 | 0.015 | 0.121 | 0.38 | 0.234 | 16.647 | yes | yes | 0.119 | +1.88 |
| 64x64 | 64x64 | premul100 | mapped | 0.031 | 0.647 | 0.016 | 0.695 | 0.10 | 0.768 | 16.647 | yes | yes | 0.694 | +0.12 |
| 64x64 | 64x64 | premul100 | heap | 0.031 | 0.083 | 0.015 | 0.130 | 0.94 | 0.204 | 16.647 | yes | yes | 0.128 | +1.29 |
| 64x64 | 64x64 | premul25 | mapped | 0.032 | 0.237 | 0.015 | 0.284 | 0.27 | 0.369 | 16.647 | yes | yes | 0.284 | +0.29 |
| 64x64 | 64x64 | premul25 | heap | 0.032 | 0.027 | 0.015 | 0.074 | 1.00 | 0.136 | 16.647 | yes | yes | 0.072 | +3.11 |
| 256x256 | 256x256 | opaque | mapped | 0.488 | 9.705 | 0.190 | 10.384 | 0.13 | 12.270 | 16.647 | yes | yes | 10.390 | -0.07 |
| 256x256 | 256x256 | opaque | heap | 0.488 | 1.173 | 0.192 | 1.855 | 2.21 | 2.533 | 16.647 | yes | yes | 1.860 | -0.28 |
| 256x256 | 256x256 | premul100 | mapped | 0.488 | 10.345 | 0.191 | 11.025 | 0.07 | 12.382 | 16.647 | yes | yes | 11.030 | -0.05 |
| 256x256 | 256x256 | premul100 | heap | 0.488 | 1.307 | 0.191 | 1.987 | 0.67 | 2.582 | 16.647 | yes | yes | 2.006 | -0.97 |
| 256x256 | 256x256 | premul25 | mapped | 0.503 | 3.782 | 0.186 | 4.472 | 0.09 | 5.424 | 16.647 | yes | yes | 4.448 | +0.54 |
| 256x256 | 256x256 | premul25 | heap | 0.487 | 0.420 | 0.192 | 1.100 | 0.79 | 1.277 | 16.647 | yes | yes | 1.091 | +0.77 |
| 1920x120 | 1080x120 | opaque | mapped | 0.914 | 19.207 | 0.727 | 20.862 | 0.90 | 23.867 | 16.647 | no | no | 20.772 | +0.43 |
| 1920x120 | 1080x120 | opaque | heap | 0.913 | 2.302 | 0.764 | 3.984 | 4.66 | 4.775 | 16.647 | yes | yes | 3.968 | +0.41 |
| 1920x120 | 1080x120 | premul100 | mapped | 0.914 | 20.474 | 0.733 | 22.117 | 0.24 | 28.857 | 16.647 | no | no | 22.054 | +0.28 |
| 1920x120 | 1080x120 | premul100 | heap | 0.915 | 2.655 | 0.798 | 4.361 | 1.54 | 5.721 | 16.647 | yes | yes | 4.322 | +0.90 |
| 1920x120 | 1080x120 | premul25 | mapped | 0.916 | 7.482 | 0.725 | 9.114 | 0.40 | 10.072 | 16.647 | yes | yes | 9.003 | +1.24 |
| 1920x120 | 1080x120 | premul25 | heap | 0.916 | 0.846 | 0.787 | 2.560 | 1.46 | 3.040 | 16.647 | yes | yes | 2.420 | +5.81 |
| 960x540 | 960x540 | opaque | mapped | 3.967 | 77.180 | 1.594 | 82.743 | 0.07 | 88.094 | 16.647 | no | no | 82.760 | -0.02 |
| 960x540 | 960x540 | opaque | heap | 3.954 | 9.173 | 1.426 | 14.567 | 0.23 | 16.635 | 16.647 | yes | yes | 14.662 | -0.64 |
| 960x540 | 960x540 | premul100 | mapped | 3.978 | 82.284 | 1.584 | 87.895 | 0.06 | 93.331 | 16.647 | no | no | 87.818 | +0.09 |
| 960x540 | 960x540 | premul100 | heap | 3.984 | 10.773 | 1.420 | 16.188 | 0.09 | 18.698 | 16.647 | yes | no | 15.979 | +1.30 |
| 960x540 | 960x540 | premul25 | mapped | 3.977 | 30.089 | 1.525 | 35.617 | 0.11 | 40.365 | 16.647 | no | no | 35.469 | +0.42 |
| 960x540 | 960x540 | premul25 | heap | 3.959 | 3.641 | 1.362 | 8.960 | 0.40 | 11.170 | 16.647 | yes | yes | 8.803 | +1.78 |
| 1920x1080 | 1080x1080 | opaque | mapped | 9.027 | 173.433 | 5.308 | 187.917 | 0.56 | 195.293 | 16.647 | no | no | 187.306 | +0.33 |
| 1920x1080 | 1080x1080 | opaque | heap | 9.026 | 20.734 | 4.901 | 34.717 | 2.19 | 40.170 | 16.647 | no | no | 33.911 | +2.38 |
| 1920x1080 | 1080x1080 | premul100 | mapped | 9.044 | 185.053 | 4.642 | 199.104 | 0.25 | 205.000 | 16.647 | no | no | 198.294 | +0.41 |
| 1920x1080 | 1080x1080 | premul100 | heap | 9.060 | 24.043 | 4.089 | 37.209 | 0.40 | 43.486 | 16.647 | no | no | 37.123 | +0.23 |
| 1920x1080 | 1080x1080 | premul25 | mapped | 9.055 | 67.606 | 4.764 | 81.461 | 0.35 | 84.772 | 16.647 | no | no | 81.251 | +0.26 |
| 1920x1080 | 1080x1080 | premul25 | heap | 9.041 | 7.956 | 4.618 | 21.656 | 1.75 | 23.633 | 16.647 | no | no | 20.645 | +4.90 |

Sizes whose median total fits the frame period 16.647 ms (60.07 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120, 960x540; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Set B, overlay sizes whose median one-frame total fits the 16.647 ms frame period (inferred):

| overlay source | opaque | premul100 | premul25 |
| --- | --- | --- | --- |
| mapped | 64x64, 256x256 | 64x64, 256x256 | 64x64, 256x256, 1920x120 (as 1080x120) |
| heap | 64x64, 256x256, 1920x120 (as 1080x120), 960x540 (`ns_max` 16.635 ms, 0.012 ms spare) | 64x64, 256x256, 1920x120 (as 1080x120), 960x540 (16.19 ms, 0.46 ms spare; `ns_max` 18.7 ms does not) | 64x64, 256x256, 1920x120 (as 1080x120), 960x540 |

The 1080x1080 overlay (asked as 1920x1080) fits in no case: 81 to 199 ms mapped, 22 to 37 ms heap.

<details><summary>Set B: full output of <code>precompose-bench-runs.py</code> (225 rows)</summary>

Table: precompose-bench over 5 runs, observed 2026-12-30T06:36:05Z to 2026-12-30T07:06:25Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.609 | 0.608-0.609 | 0.05 | 148.59 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.015 | 0.015-0.015 | 1.34 | 3.72 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.624 | 0.624-0.624 | 0.08 | 152.33 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.074 | 0.074-0.074 | 0.35 | 18.06 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.015 | 0.015-0.015 | 0.72 | 3.75 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.089 | 0.089-0.090 | 0.31 | 21.81 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.030-0.030 | 0.75 | 7.26 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.032 | 0.032-0.032 | 2.02 | 7.83 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.607 | 0.607-0.607 | 0.05 | 148.24 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.015 | 0.015-0.016 | 2.18 | 3.75 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.655 | 0.655-0.656 | 0.15 | 159.90 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.032 | 0.032-0.032 | 1.79 | 7.81 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.074 | 0.074-0.074 | 0.30 | 18.08 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.015 | 0.015-0.015 | 1.94 | 3.73 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.121 | 0.121-0.122 | 0.38 | 29.61 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.649 | 0.649-0.649 | 0.03 | 158.37 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.015 | 0.015-0.015 | 0.73 | 3.75 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.664 | 0.664-0.665 | 0.08 | 162.20 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.083 | 0.083-0.083 | 0.71 | 20.24 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.015 | 0.015-0.015 | 1.08 | 3.76 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.098 | 0.098-0.099 | 0.72 | 23.98 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.030-0.032 | 9.42 | 7.24 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.031 | 0.031-0.032 | 1.60 | 7.65 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.647 | 0.647-0.648 | 0.03 | 158.06 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.016 | 0.015-0.016 | 1.42 | 3.81 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.695 | 0.694-0.695 | 0.10 | 169.57 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.031 | 0.031-0.032 | 2.20 | 7.61 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.083 | 0.083-0.083 | 0.54 | 20.24 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.015 | 0.015-0.015 | 0.97 | 3.75 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.130 | 0.129-0.130 | 0.94 | 31.64 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.238 | 0.238-0.239 | 0.09 | 232.91 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.015 | 0.015-0.016 | 1.32 | 15.06 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.254 | 0.254-0.254 | 0.09 | 248.08 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 5 | 0.027 | 0.027-0.027 | 0.55 | 26.29 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 5 | 0.015 | 0.015-0.015 | 0.84 | 15.03 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 5 | 0.042 | 0.042-0.042 | 0.35 | 41.32 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.030-0.030 | 1.06 | 7.25 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.032 | 0.032-0.032 | 1.21 | 31.27 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.237 | 0.237-0.237 | 0.13 | 231.44 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.015 | 0.015-0.015 | 1.58 | 14.92 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.284 | 0.284-0.285 | 0.27 | 277.76 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.032 | 0.032-0.032 | 2.56 | 31.05 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.027 | 0.027-0.027 | 1.23 | 26.46 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.015 | 0.015-0.015 | 2.55 | 14.90 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.074 | 0.074-0.075 | 1.00 | 72.50 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 9.705 | 9.704-9.716 | 0.12 | 148.09 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.186 | 0.186-0.189 | 1.58 | 2.84 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 9.893 | 9.890-9.905 | 0.16 | 150.96 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.171 | 1.167-1.172 | 0.44 | 17.87 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.190 | 0.190-0.191 | 0.62 | 2.90 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.362 | 1.358-1.363 | 0.39 | 20.79 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 5 | 0.499 | 0.494-0.501 | 1.47 | 7.61 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.488 | 0.487-0.488 | 0.18 | 7.45 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.705 | 9.703-9.714 | 0.11 | 148.08 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.190 | 0.189-0.191 | 1.36 | 2.90 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 10.384 | 10.380-10.394 | 0.13 | 158.44 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.488 | 0.488-0.499 | 2.26 | 7.45 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.173 | 1.171-1.185 | 1.14 | 17.90 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.192 | 0.191-0.195 | 2.40 | 2.93 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 1.855 | 1.852-1.893 | 2.21 | 28.30 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 10.343 | 10.340-10.356 | 0.16 | 157.82 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.187 | 0.184-0.188 | 2.12 | 2.85 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 10.529 | 10.526-10.548 | 0.20 | 160.67 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.313 | 1.308-1.335 | 2.05 | 20.04 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.192 | 0.192-0.193 | 0.64 | 2.93 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.507 | 1.500-1.528 | 1.85 | 22.99 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 5 | 0.500 | 0.497-0.522 | 5.00 | 7.63 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.488 | 0.488-0.489 | 0.23 | 7.45 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 10.345 | 10.340-10.350 | 0.09 | 157.85 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.191 | 0.190-0.191 | 0.60 | 2.91 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 11.025 | 11.022-11.029 | 0.07 | 168.23 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.488 | 0.488-0.488 | 0.11 | 7.45 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.307 | 1.300-1.311 | 0.84 | 19.94 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.191 | 0.190-0.191 | 0.66 | 2.91 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 1.987 | 1.982-1.995 | 0.67 | 30.31 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 3.783 | 3.781-3.785 | 0.09 | 230.91 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.184 | 0.184-0.185 | 0.47 | 11.24 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 3.967 | 3.965-3.968 | 0.07 | 242.12 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 5 | 0.420 | 0.416-0.429 | 3.19 | 25.61 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 5 | 0.191 | 0.190-0.193 | 1.51 | 11.66 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 5 | 0.611 | 0.606-0.624 | 2.88 | 37.32 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 5 | 0.481 | 0.476-0.482 | 1.18 | 7.33 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 0.503 | 0.503-0.503 | 0.19 | 30.70 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 3.782 | 3.782-3.783 | 0.03 | 230.86 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.186 | 0.185-0.187 | 0.87 | 11.36 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 4.472 | 4.470-4.474 | 0.09 | 272.94 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 0.487 | 0.487-0.488 | 0.08 | 29.75 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.420 | 0.419-0.424 | 1.32 | 25.65 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.192 | 0.190-0.193 | 1.26 | 11.71 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 1.100 | 1.097-1.106 | 0.79 | 67.11 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 129600 | 5 | 19.205 | 19.186-19.224 | 0.20 | 148.18 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 129600 | 5 | 0.588 | 0.554-0.732 | 30.26 | 4.54 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 129600 | 5 | 19.856 | 19.755-19.958 | 1.02 | 153.21 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 2.293 | 2.291-2.308 | 0.77 | 17.69 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 0.696 | 0.567-0.783 | 31.06 | 5.37 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 2.980 | 2.879-3.073 | 6.51 | 22.99 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 129600 | 5 | 0.979 | 0.971-0.989 | 1.75 | 7.55 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 0.914 | 0.913-0.917 | 0.43 | 7.05 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 19.207 | 19.194-19.270 | 0.39 | 148.20 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.727 | 0.718-0.800 | 11.16 | 5.61 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 129600 | 5 | 20.862 | 20.828-21.016 | 0.90 | 160.97 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 0.913 | 0.913-0.932 | 2.03 | 7.05 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 2.302 | 2.280-2.313 | 1.41 | 17.76 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.764 | 0.585-0.772 | 24.54 | 5.89 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 3.984 | 3.807-3.992 | 4.66 | 30.74 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 129600 | 5 | 20.475 | 20.466-20.492 | 0.13 | 157.99 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 129600 | 5 | 0.608 | 0.552-0.740 | 30.96 | 4.69 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 129600 | 5 | 21.155 | 21.042-21.206 | 0.77 | 163.24 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 2.639 | 2.605-2.657 | 1.97 | 20.36 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 0.711 | 0.588-0.805 | 30.48 | 5.49 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 3.314 | 3.229-3.458 | 6.91 | 25.57 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 129600 | 5 | 0.972 | 0.968-0.977 | 0.91 | 7.50 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 0.914 | 0.913-0.916 | 0.35 | 7.05 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 20.474 | 20.457-20.483 | 0.12 | 157.98 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.733 | 0.718-0.754 | 4.84 | 5.66 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 129600 | 5 | 22.117 | 22.096-22.150 | 0.24 | 170.65 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 0.915 | 0.914-0.919 | 0.53 | 7.06 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 2.655 | 2.631-2.669 | 1.44 | 20.48 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.798 | 0.763-0.808 | 5.71 | 6.16 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 4.361 | 4.337-4.404 | 1.54 | 33.65 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 32400 | 5 | 7.476 | 7.474-7.480 | 0.08 | 230.73 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 32400 | 5 | 0.551 | 0.547-0.724 | 32.23 | 17.02 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 32400 | 5 | 8.042 | 8.025-8.202 | 2.20 | 248.20 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 32400 | 5 | 0.824 | 0.823-0.826 | 0.40 | 25.43 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 32400 | 5 | 0.620 | 0.570-0.779 | 33.69 | 19.14 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 32400 | 5 | 1.452 | 1.393-1.605 | 14.60 | 44.81 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 129600 | 5 | 0.976 | 0.973-0.978 | 0.53 | 7.53 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 32400 | 5 | 0.916 | 0.914-0.919 | 0.48 | 28.26 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 32400 | 5 | 7.482 | 7.475-7.484 | 0.11 | 230.92 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 32400 | 5 | 0.725 | 0.709-0.742 | 4.55 | 22.38 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 32400 | 5 | 9.114 | 9.106-9.142 | 0.40 | 281.30 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 32400 | 5 | 0.916 | 0.915-0.920 | 0.56 | 28.26 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 32400 | 5 | 0.846 | 0.833-0.858 | 2.95 | 26.13 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 32400 | 5 | 0.787 | 0.779-0.807 | 3.60 | 24.28 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 32400 | 5 | 2.560 | 2.547-2.584 | 1.46 | 79.02 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 5 | 77.072 | 77.068-77.079 | 0.01 | 148.67 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 5 | 1.599 | 1.583-1.631 | 3.00 | 3.09 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 5 | 78.673 | 78.658-78.702 | 0.06 | 151.76 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 9.169 | 9.169-9.175 | 0.07 | 17.69 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.404 | 1.395-1.409 | 1.03 | 2.71 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 10.581 | 10.570-10.587 | 0.16 | 20.41 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 5 | 4.089 | 4.081-4.095 | 0.35 | 7.89 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 3.967 | 3.951-3.975 | 0.63 | 7.65 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 77.180 | 77.148-77.196 | 0.06 | 148.88 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.594 | 1.591-1.623 | 2.04 | 3.08 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 82.743 | 82.722-82.781 | 0.07 | 159.61 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 3.954 | 3.945-3.964 | 0.47 | 7.63 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 9.173 | 9.171-9.180 | 0.10 | 17.69 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.426 | 1.414-1.436 | 1.55 | 2.75 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 14.567 | 14.548-14.581 | 0.23 | 28.10 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 5 | 82.160 | 82.149-82.183 | 0.04 | 158.49 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 5 | 1.586 | 1.580-1.611 | 1.96 | 3.06 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 5 | 83.758 | 83.730-83.778 | 0.06 | 161.57 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 10.501 | 10.497-10.505 | 0.08 | 20.26 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.406 | 1.396-1.422 | 1.85 | 2.71 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 11.911 | 11.903-11.924 | 0.18 | 22.98 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 5 | 4.072 | 4.069-4.084 | 0.38 | 7.86 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 3.978 | 3.970-3.990 | 0.50 | 7.67 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 82.284 | 82.260-82.334 | 0.09 | 158.73 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.584 | 1.565-1.631 | 4.18 | 3.05 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 87.895 | 87.856-87.909 | 0.06 | 169.55 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 3.984 | 3.978-4.002 | 0.62 | 7.68 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 10.773 | 10.760-10.780 | 0.18 | 20.78 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.420 | 1.413-1.430 | 1.20 | 2.74 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 16.188 | 16.185-16.200 | 0.09 | 31.23 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 5 | 29.966 | 29.964-29.971 | 0.02 | 231.22 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 5 | 1.429 | 1.414-1.438 | 1.71 | 11.03 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 5 | 31.404 | 31.390-31.405 | 0.05 | 242.32 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 3.368 | 3.365-3.369 | 0.13 | 25.99 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 1.361 | 1.350-1.374 | 1.78 | 10.50 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 4.731 | 4.716-4.746 | 0.63 | 36.50 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 5 | 4.075 | 4.068-4.084 | 0.40 | 7.86 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 3.977 | 3.969-3.992 | 0.57 | 30.69 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 30.089 | 30.063-30.097 | 0.11 | 232.17 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 1.525 | 1.501-1.534 | 2.17 | 11.77 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 35.617 | 35.586-35.625 | 0.11 | 274.83 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 3.959 | 3.954-3.964 | 0.26 | 30.55 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 3.641 | 3.623-3.647 | 0.66 | 28.09 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 1.362 | 1.358-1.369 | 0.79 | 10.51 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 8.960 | 8.944-8.980 | 0.40 | 69.14 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 1166400 | 5 | 173.590 | 173.583-173.612 | 0.02 | 148.83 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 1166400 | 5 | 4.554 | 4.452-5.111 | 14.47 | 3.90 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 1166400 | 5 | 178.389 | 178.089-178.724 | 0.36 | 152.94 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 1166400 | 5 | 20.706 | 20.668-20.741 | 0.35 | 17.75 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 1166400 | 5 | 4.042 | 4.019-4.322 | 7.48 | 3.47 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 1166400 | 5 | 24.762 | 24.697-25.037 | 1.37 | 21.23 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 1166400 | 5 | 9.162 | 9.138-9.170 | 0.35 | 7.85 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 1166400 | 5 | 9.027 | 9.004-9.039 | 0.40 | 7.74 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 1166400 | 5 | 173.433 | 173.402-173.463 | 0.04 | 148.69 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 1166400 | 5 | 5.308 | 4.312-5.376 | 20.04 | 4.55 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 1166400 | 5 | 187.917 | 186.880-187.927 | 0.56 | 161.11 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1166400 | 5 | 9.026 | 9.014-9.060 | 0.51 | 7.74 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1166400 | 5 | 20.734 | 20.722-20.792 | 0.33 | 17.78 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1166400 | 5 | 4.901 | 4.409-4.983 | 11.73 | 4.20 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 1166400 | 5 | 34.717 | 34.202-34.964 | 2.19 | 29.76 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 1166400 | 5 | 184.955 | 184.884-184.985 | 0.05 | 158.57 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 1166400 | 5 | 4.169 | 4.095-4.412 | 7.60 | 3.57 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 1166400 | 5 | 189.301 | 189.050-189.576 | 0.28 | 162.29 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 1166400 | 5 | 23.724 | 23.657-23.859 | 0.85 | 20.34 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 1166400 | 5 | 4.228 | 4.117-4.272 | 3.67 | 3.63 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 1166400 | 5 | 27.994 | 27.955-28.025 | 0.25 | 24.00 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 1166400 | 5 | 9.170 | 9.159-9.188 | 0.31 | 7.86 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 1166400 | 5 | 9.044 | 9.030-9.056 | 0.29 | 7.75 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 1166400 | 5 | 185.053 | 185.046-185.127 | 0.04 | 158.65 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 1166400 | 5 | 4.642 | 4.427-4.990 | 12.13 | 3.98 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 1166400 | 5 | 199.104 | 198.761-199.260 | 0.25 | 170.70 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1166400 | 5 | 9.060 | 9.042-9.099 | 0.63 | 7.77 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1166400 | 5 | 24.043 | 24.018-24.110 | 0.38 | 20.61 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1166400 | 5 | 4.089 | 4.013-4.114 | 2.49 | 3.51 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 1166400 | 5 | 37.209 | 37.186-37.334 | 0.40 | 31.90 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 291600 | 5 | 67.463 | 67.453-67.507 | 0.08 | 231.35 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 291600 | 5 | 4.633 | 4.576-4.744 | 3.63 | 15.89 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 291600 | 5 | 72.092 | 72.038-72.226 | 0.26 | 247.23 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 291600 | 5 | 7.605 | 7.571-7.624 | 0.70 | 26.08 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 291600 | 5 | 3.885 | 3.847-4.388 | 13.93 | 13.32 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 291600 | 5 | 11.471 | 11.461-12.005 | 4.74 | 39.34 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 1166400 | 5 | 9.155 | 9.146-9.171 | 0.27 | 7.85 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 291600 | 5 | 9.055 | 9.051-9.097 | 0.51 | 31.05 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 291600 | 5 | 67.606 | 67.580-67.615 | 0.05 | 231.84 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 291600 | 5 | 4.764 | 4.707-4.919 | 4.44 | 16.34 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 291600 | 5 | 81.461 | 81.403-81.689 | 0.35 | 279.36 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 291600 | 5 | 9.041 | 9.006-9.049 | 0.48 | 31.01 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 291600 | 5 | 7.956 | 7.916-8.009 | 1.17 | 27.29 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 291600 | 5 | 4.618 | 4.525-4.651 | 2.74 | 15.84 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 291600 | 5 | 21.656 | 21.463-21.841 | 1.75 | 74.27 | n/a | n/a |

Verdict: OK, 5 runs, 225 cases

</details>

## One-frame total against the separately measured parts

The "separate sum" column of the two frame-fit tables is `shadow-refresh` + blend + copy from the same logs (inferred).
The one-frame total is within -1.6 % to +3.8 % of it in set A and -1.0 % to +5.8 % in set B (30 rows each; inferred).
The largest differences are in heap-source cases of small or clipped size. For the full 1920x1080 overlay of set A it is
-0.2 % to +0.8 %. So on this board the one-frame figure agrees with the sum of the separate parts to within 6 %.

## ns per covered pixel, set A and set B side by side

Table 2: median ns per covered pixel of the `shadow` blend-plus-copy, refresh and one-frame paths, set A (1920x1080 output) / set B (1080x1080), observed 2026-12-30, cpu2 at 1800000 kHz.

For `premul25`, `covered` is a quarter of the rectangle on blend paths, while refresh and copy move the whole rectangle;
`shadow-refresh` counts the whole rectangle (read from source).

| size asked, kind | covered px A / B | `shadow` A / B | `shadow-heapsrc` A / B | `shadow-refresh` A / B | `shadow-frame` A / B | `shadow-frame-heapsrc` A / B |
|---|---|---|---|---|---|---|
| 64x64 opaque | 4096 / 4096 | 149.7 / 152.3 | 19.5 / 21.8 | 8.3 / 7.3 | 157.9 / 159.9 | 27.9 / 29.6 |
| 64x64 premul100 | 4096 / 4096 | 159.5 / 162.2 | 21.6 / 24.0 | 7.2 / 7.2 | 167.8 / 169.6 | 29.9 / 31.6 |
| 64x64 premul25 | 1024 / 1024 | 237.1 / 248.1 | 31.4 / 41.3 | 8.3 / 7.2 | 265.9 / 277.8 | 65.4 / 72.5 |
| 256x256 opaque | 65536 / 65536 | 149.4 / 151.0 | 19.3 / 20.8 | 7.8 / 7.6 | 157.2 / 158.4 | 27.0 / 28.3 |
| 256x256 premul100 | 65536 / 65536 | 159.2 / 160.7 | 22.2 / 23.0 | 7.2 / 7.6 | 167.0 / 168.2 | 29.2 / 30.3 |
| 256x256 premul25 | 16384 / 16384 | 236.2 / 242.1 | 31.1 / 37.3 | 7.2 / 7.3 | 267.2 / 272.9 | 62.0 / 67.1 |
| 1920x120 opaque | 230400 / 129600 | 150.9 / 153.2 | 19.9 / 23.0 | 7.6 / 7.5 | 158.0 / 161.0 | 27.2 / 30.7 |
| 1920x120 premul100 | 230400 / 129600 | 160.6 / 163.2 | 22.8 / 25.6 | 7.7 / 7.5 | 168.1 / 170.7 | 30.9 / 33.6 |
| 1920x120 premul25 | 57600 / 32400 | 237.3 / 248.2 | 32.8 / 44.8 | 7.6 / 7.5 | 268.4 / 281.3 | 65.4 / 79.0 |
| 960x540 opaque | 518400 / 518400 | 151.4 / 151.8 | 20.2 / 20.4 | 7.9 / 7.9 | 159.2 / 159.6 | 27.8 / 28.1 |
| 960x540 premul100 | 518400 / 518400 | 161.2 / 161.6 | 22.7 / 23.0 | 7.8 / 7.9 | 169.1 / 169.6 | 31.3 / 31.2 |
| 960x540 premul25 | 129600 / 129600 | 240.6 / 242.3 | 34.9 / 36.5 | 7.7 / 7.9 | 273.0 / 274.8 | 67.7 / 69.1 |
| 1920x1080 opaque | 2073600 / 1166400 | 150.4 / 152.9 | 19.4 / 21.2 | 7.8 / 7.8 | 158.4 / 161.1 | 27.2 / 29.8 |
| 1920x1080 premul100 | 2073600 / 1166400 | 160.4 / 162.3 | 22.0 / 24.0 | 7.9 / 7.9 | 168.2 / 170.7 | 29.8 / 31.9 |
| 1920x1080 premul25 | 518400 / 291600 | 238.4 / 247.2 | 32.6 / 39.3 | 7.8 / 7.8 | 269.8 / 279.4 | 64.3 / 74.3 |

- Opaque and premul100 totals differ by 3.0 ns per covered pixel or less between the sets for the mapped source
  (at most 1.9 %), so a full-size buffer costs about the same per pixel as the clipped one (inferred).
- The small overlays have the same `dst` in both sets, yet the copy is faster in set A: 0.005 ms against 0.015 ms at
  64x64 and 0.09 ms against 0.19 ms at 256x256 (observed). The centred rectangle starts on a 64-byte boundary of the
  row in set A and not in set B (inferred from the output widths); that this causes the gap is inferred, not measured.

## Comparison with earlier pages (same path)

Only `shadow-blend`, `shadow-copy` and `shadow` were run before on this board (2026-12-27, 1080x1080, `performance`
governor, 6 runs). `shadow-heapsrc`, `shadow-refresh` and the one-frame paths are first figures here. Set B against it:

Table 3: `shadow` blend and copy, 2026-12-27 against set B, observed 2026-12-30 (changes inferred).

| case (set B) | covered px | shadow blend ms, 12-27 / now | shadow copy ms, 12-27 / now | `shadow` total ms, 12-27 / now | total change |
|---|---|---|---|---|---|
| 64x64 opaque | 4096 | 0.609 / 0.609 | 0.015 / 0.015 | 0.624 / 0.624 | +0.0 % |
| 64x64 premul100 | 4096 | 0.649 / 0.649 | 0.015 / 0.015 | 0.664 / 0.664 | +0.0 % |
| 64x64 premul25 | 1024 | 0.238 / 0.238 | 0.015 / 0.015 | 0.254 / 0.254 | +0.0 % |
| 256x256 opaque | 65536 | 9.708 / 9.705 | 0.190 / 0.186 | 9.898 / 9.893 | -0.1 % |
| 256x256 premul100 | 65536 | 10.347 / 10.343 | 0.191 / 0.187 | 10.538 / 10.529 | -0.1 % |
| 256x256 premul25 | 16384 | 3.783 / 3.783 | 0.190 / 0.184 | 3.972 / 3.967 | -0.1 % |
| 1920x120 opaque | 129600 | 19.211 / 19.205 | 0.699 / 0.588 | 19.884 / 19.856 | -0.1 % |
| 1920x120 premul100 | 129600 | 20.483 / 20.475 | 0.687 / 0.608 | 21.183 / 21.155 | -0.1 % |
| 1920x120 premul25 | 32400 | 7.478 / 7.476 | 0.638 / 0.551 | 8.121 / 8.042 | -1.0 % |
| 1920x1080 opaque | 1166400 | 173.548 / 173.590 | 4.291 / 4.554 | 178.128 / 178.389 | +0.1 % |
| 1920x1080 premul100 | 1166400 | 185.075 / 184.955 | 4.316 / 4.169 | 189.517 / 189.301 | -0.1 % |
| 1920x1080 premul25 | 291600 | 67.465 / 67.463 | 4.755 / 4.633 | 72.283 / 72.092 | -0.3 % |

- The totals agree within 1.0 % although this session ran under `ondemand`; the clock was 1800000 kHz in both (observed).
- The copy alone differs by up to 16 %; in this session the copy of the 1080x120 and 1080x1080 rectangles varies between
  runs by up to about 34 % (observed; cause not measured).

## Run to run

Per-run medians of one case spread more than 2 % in 86 of 225 cases in set A and 51 of 225 in set B, and more than 5 %
in 30 and 20 (observed). The 64x64 refresh parts of set A spread up to 18 % (run 1 faster), and copy parts in set B up to
34 %. Several 256x256 and 1920x120 mapped-source cases of set A spread about 3 %, run 1 being the fastest. The 1920x1080
blend and total medians of set A spread 0.21 % or less for the mapped source (observed). Causes were not measured.

## Not measured

- The mapping attribute of the dumb buffers; hardware performance counters.
- A displayed 1920x1080 frame, and any displayed composed frame.
- Commit to latch.
- The `performance` governor for these paths, other cores, other sizes, formats and kinds.

A CPU blend is not hardware composition: nothing here was shown on the display. These results are non-milestone and
never count toward M1, M2 or M3.
