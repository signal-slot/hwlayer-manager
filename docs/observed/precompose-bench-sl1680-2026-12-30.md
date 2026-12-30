# precompose-bench on the Toradex Luna SL1680 (4x Cortex-A73): one-frame path, observed 2026-12-30

`drm-harness precompose-bench` with the opt-in one-frame paths `shadow-frame` and `shadow-frame-heapsrc` (refresh the
shadow from a mapped base, blend into it, copy back, in one timed iteration) on the Luna SL1680 (resource `luna`):
5 runs on one Cortex-A73 core (cpu3), governor as found (`schedutil`). Together with `shadow`, `shadow-heapsrc` and
`shadow-refresh`, so the one-frame total can be set against its separately measured parts. Earlier figures of this board:
[2026-12-29](precompose-bench-sl1680-2026-12-29.md). Plan #504, item `bench-luna`.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

A CPU blend is not hardware composition. This is non-milestone timing evidence of a CPU blend into dumb buffers: nothing
was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `91ac074c` (no change to harness or scripts) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `988ea7f69dd184c748354a51864033c47a9838c6a91099544352bfb6b21ddd88`, equal on host and board | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh` with `precompose-board-conditions.sh` (sha256 equal on both sides), `--runs 5 --cpu 3 --pin-governor --interval 0.5`, in a `mktemp -d` directory in the session user's home | observed 2026-12-30 |
| Board / kernel | Toradex Luna SL1680, Common Torizon OS, `Linux 6.12.11`; up 5 days, not rebooted | observed 2026-12-30 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc`; kinds opaque, premul100, premul25; 100 iterations; 225 `BENCH` lines per log | observed 2026-12-30 |
| Runs | 5 of 5 exit 0, stderr empty, back to back, 07:22:50 to 07:50:04 UTC, about 5.5 min each | observed 2026-12-30 |
| Aborted first attempt | started with `nohup setsid` at 07:22:03 UTC; it received TERM at 07:22:24, when the ssh session that started it ended (status `signal-TERM`, 0 runs, `restore=ok`; `raw/aborted-*`). logind has `KillUserProcesses=yes` and the user has `Linger=no` (observed); that this is what stopped it is inferred. The set above was run inside an ssh session held open with keepalives; no system setting was changed | observed 2026-12-30 |
| Output / connector | 1920x1080 XR24 (log header); HDMI-A-1 connected; the active mode of its CRTC reads `1920x1080@60` (`composition-drm` example `props`, read-only, no DRM master). The 2026-12-29 metrics page recorded 60.000 Hz | observed 2026-12-30 |
| Display client | no compositor or other display client seen in `ps`, and `docker ps` listed only the `usbmuxd` and `tailscale` containers; the file descriptors of other users' processes were not readable, so this is not exhaustive. The primary plane held a framebuffer on the CRTC before and after (owner not measured). Nothing was stopped | observed 2026-12-30 |
| cpufreq governor | before, during (no write) and after: `schedutil` (policy0, cpu0-3). `scaling_governor` is `-rw-r--r-- root root`, so the pin was refused: `PIN skipped scaling_governor not writable`; at the end `RESTORE schedutil ok`. `performance` is **not measured** | observed 2026-12-30 |
| Clock | before and after 2100000 kHz (min 800000, max 2100000). During: 3220 samples every 0.5 s, 3218 at 2100000 kHz and 2 at 1400000 kHz (the sampler's first sample and one at the start of run 2) | observed 2026-12-30 |
| Temperature (`bsm_thermal`) | before 38.0 °C, after 40.0 °C, during 38.0 to 40.0 °C | observed 2026-12-30 |
| Mapping attribute | dumb-buffer mapping attribute: not measured (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)) | not measured |
| Left behind | governor as found; the temporary directory removed; no `drm-harness` or runner process left; no package or module installed; no reboot | observed 2026-12-30 |

Logs `bench-run1.log` to `bench-run5.log` with `-summary.txt` files, the runs table `bench-runs.txt`, the fit output
`frame-fit.txt` and `raw/` (snapshots, samples, PIN and RESTORE lines, run stamps, stderr) are in
[`precompose-bench-sl1680-2026-12-30/`](precompose-bench-sl1680-2026-12-30/).

## Frame fit

The frame period is 16.667 ms (60 Hz; inferred from the mode above). Times are medians over 5 runs of the per-run median
of 100 iterations (observed 2026-12-30); sums, percentages and fits are computed (inferred). Output of
`python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 bench-run?.log`:

Table 1: blend inside the one-frame path (refresh, blend, copy), 5 runs on cpu3, observed 2026-12-30.

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.032 | 0.558 | 0.004 | 0.594 | 0.08 | 1.101 | 16.667 | yes | yes | 0.591 | +0.46 |
| 64x64 | 64x64 | opaque | heap | 0.032 | 0.089 | 0.005 | 0.126 | 0.09 | 0.161 | 16.667 | yes | yes | 0.123 | +2.44 |
| 64x64 | 64x64 | premul100 | mapped | 0.032 | 0.611 | 0.004 | 0.647 | 0.08 | 0.771 | 16.667 | yes | yes | 0.644 | +0.47 |
| 64x64 | 64x64 | premul100 | heap | 0.032 | 0.098 | 0.005 | 0.135 | 0.18 | 0.179 | 16.667 | yes | yes | 0.132 | +2.09 |
| 64x64 | 64x64 | premul25 | mapped | 0.032 | 0.529 | 0.004 | 0.565 | 0.11 | 0.753 | 16.667 | yes | yes | 0.563 | +0.43 |
| 64x64 | 64x64 | premul25 | heap | 0.032 | 0.032 | 0.004 | 0.068 | 0.18 | 0.125 | 16.667 | yes | yes | 0.066 | +3.83 |
| 256x256 | 256x256 | opaque | mapped | 0.453 | 8.914 | 0.057 | 9.424 | 0.15 | 10.363 | 16.667 | yes | yes | 9.418 | +0.06 |
| 256x256 | 256x256 | opaque | heap | 0.453 | 1.389 | 0.054 | 1.897 | 0.24 | 2.204 | 16.667 | yes | yes | 1.889 | +0.44 |
| 256x256 | 256x256 | premul100 | mapped | 0.453 | 9.765 | 0.058 | 10.276 | 0.09 | 11.219 | 16.667 | yes | yes | 10.251 | +0.24 |
| 256x256 | 256x256 | premul100 | heap | 0.452 | 1.525 | 0.055 | 2.035 | 0.58 | 2.421 | 16.667 | yes | yes | 2.018 | +0.86 |
| 256x256 | 256x256 | premul25 | mapped | 0.453 | 8.443 | 0.065 | 8.961 | 0.15 | 9.876 | 16.667 | yes | yes | 8.962 | -0.00 |
| 256x256 | 256x256 | premul25 | heap | 0.454 | 0.474 | 0.058 | 0.986 | 0.88 | 1.302 | 16.667 | yes | yes | 0.982 | +0.40 |
| 1920x120 | 1920x120 | opaque | mapped | 1.638 | 31.478 | 0.232 | 33.371 | 0.10 | 36.088 | 16.667 | no | no | 33.367 | +0.01 |
| 1920x120 | 1920x120 | opaque | heap | 1.639 | 4.891 | 0.210 | 6.750 | 0.69 | 7.445 | 16.667 | yes | yes | 6.834 | -1.23 |
| 1920x120 | 1920x120 | premul100 | mapped | 1.631 | 34.319 | 0.228 | 36.195 | 0.06 | 37.419 | 16.667 | no | no | 36.224 | -0.08 |
| 1920x120 | 1920x120 | premul100 | heap | 1.648 | 5.406 | 0.209 | 7.276 | 1.19 | 7.795 | 16.667 | yes | yes | 7.207 | +0.95 |
| 1920x120 | 1920x120 | premul25 | mapped | 1.634 | 29.743 | 0.222 | 31.600 | 0.23 | 32.663 | 16.667 | no | no | 31.579 | +0.07 |
| 1920x120 | 1920x120 | premul25 | heap | 1.629 | 1.756 | 0.183 | 3.576 | 1.06 | 4.017 | 16.667 | yes | yes | 3.558 | +0.51 |
| 960x540 | 960x540 | opaque | mapped | 3.716 | 70.916 | 0.938 | 75.581 | 0.08 | 76.754 | 16.667 | no | no | 75.816 | -0.31 |
| 960x540 | 960x540 | opaque | heap | 3.713 | 11.075 | 0.916 | 15.713 | 0.85 | 16.631 | 16.667 | yes | yes | 16.144 | -2.67 |
| 960x540 | 960x540 | premul100 | mapped | 3.841 | 77.347 | 0.972 | 82.158 | 0.21 | 85.389 | 16.667 | no | no | 82.026 | +0.16 |
| 960x540 | 960x540 | premul100 | heap | 3.842 | 12.142 | 0.935 | 16.923 | 0.80 | 17.738 | 16.667 | no | no | 16.549 | +2.26 |
| 960x540 | 960x540 | premul25 | mapped | 3.834 | 66.877 | 0.899 | 71.640 | 0.10 | 73.135 | 16.667 | no | no | 71.445 | +0.27 |
| 960x540 | 960x540 | premul25 | heap | 3.826 | 3.942 | 0.856 | 8.628 | 0.82 | 9.453 | 16.667 | yes | yes | 8.445 | +2.17 |
| 1920x1080 | 1920x1080 | opaque | mapped | 17.440 | 283.562 | 1.787 | 302.654 | 0.09 | 307.235 | 16.667 | no | no | 303.476 | -0.27 |
| 1920x1080 | 1920x1080 | opaque | heap | 17.436 | 43.933 | 1.699 | 63.149 | 1.56 | 64.688 | 16.667 | no | no | 63.965 | -1.28 |
| 1920x1080 | 1920x1080 | premul100 | mapped | 17.526 | 309.192 | 1.780 | 328.438 | 0.06 | 331.190 | 16.667 | no | no | 329.253 | -0.25 |
| 1920x1080 | 1920x1080 | premul100 | heap | 17.894 | 46.751 | 1.721 | 66.383 | 1.47 | 67.777 | 16.667 | no | no | 66.440 | -0.09 |
| 1920x1080 | 1920x1080 | premul25 | mapped | 17.352 | 267.577 | 1.774 | 286.585 | 0.05 | 288.392 | 16.667 | no | no | 287.216 | -0.22 |
| 1920x1080 | 1920x1080 | premul25 | heap | 17.411 | 14.916 | 1.710 | 34.148 | 1.41 | 35.510 | 16.667 | no | no | 34.447 | -0.87 |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

In words, for the one-frame total (mapped = overlay read from a mapped dumb buffer; heap = overlay in cacheable heap),
of the sizes measured (inferred from observed medians):

| overlay kind | mapped source fits 16.667 ms at | heap source fits 16.667 ms at |
| --- | --- | --- |
| opaque | 64x64, 256x256 | 64x64, 256x256, 1920x120, 960x540 |
| premul100 | 64x64, 256x256 | 64x64, 256x256, 1920x120 |
| premul25 | 64x64, 256x256 | 64x64, 256x256, 1920x120, 960x540 |

- No 1920x1080 case fits: heap shadow-frame total 34.1 to 66.4 ms, mapped 286.6 to 328.4 ms.
- The margin of 960x540 opaque, heap, is small: median 15.713 ms, largest iteration 16.631 ms. 960x540 premul100, heap,
  misses by 0.26 ms (16.923 ms).
- The period is the whole frame. A real client also needs time for everything else, and the commit path is not measured.
- On the mapped source the blend is the large part (for example 283.6 of 302.7 ms at 1920x1080 opaque). That this is the
  cost of reading the mapping is inferred; the mapping attribute is not measured.

## One-frame total against the separate parts

The sum is `shadow-refresh` + the matching blend + copy medians from the same logs (column "separate sum ms"; inferred).

- Mapped source: they agree, within -0.31 % to +0.47 %.
- Heap source: they agree within -2.67 % to +2.44 % for all cases but one, 64x64 premul25 (+3.83 %, 0.002 ms of 0.066 ms).

## Against 2026-12-29 (same board, same core)

Only the separate paths exist on both days, and 960x540 is new. Over the 12 common cases per path (ratios inferred, from
the two `bench-runs.txt`): `shadow` -0.40 % to +0.18 %, `shadow-refresh` -0.11 % to +1.33 %, `shadow-heapsrc` -4.89 % to
+0.63 % (largest: 1920x120 premul100, 5.470 against 5.751 ms; 1920x1080 premul100 is 48.089 against 50.004 ms). The cause
of the lower `shadow-heapsrc` figures is not measured; the binary, the path list and the size list differ between the two
days. The copy part lines are small times and vary more (up to -17 %). The 2026-12-29 page inferred about 64 ms for
refresh plus heapsrc blend and copy at 1920x1080 opaque; the measured `shadow-frame-heapsrc` total is 63.149 ms.

## Runs table

Output of `python3 -I scripts/precompose-bench-runs.py bench-run?.log` (observed 2026-12-30; the ratio columns are `n/a`
because no `blend+sync` or `blend` path was selected):

```
Table: precompose-bench over 5 runs, observed 2026-12-30T07:22:50Z to 2026-12-30T07:44:37Z

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque-shadow-blend | shadow-blend | 4096 | 5 | 0.558 | 0.558-0.558 | 0.07 | 136.20 | n/a | n/a |
| 64x64-opaque-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 0.03 | 0.91 | n/a | n/a |
| 64x64-opaque-shadow | shadow | 4096 | 5 | 0.562 | 0.561-0.562 | 0.09 | 137.10 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.089 | 0.089-0.089 | 0.14 | 21.62 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 0.00 | 1.08 | n/a | n/a |
| 64x64-opaque-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.093 | 0.093-0.093 | 0.01 | 22.70 | n/a | n/a |
| 64x64-opaque-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.030-0.030 | 0.40 | 7.29 | n/a | n/a |
| 64x64-opaque-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.032 | 0.032-0.032 | 0.37 | 7.88 | n/a | n/a |
| 64x64-opaque-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.558 | 0.558-0.558 | 0.04 | 136.22 | n/a | n/a |
| 64x64-opaque-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 3.12 | 0.94 | n/a | n/a |
| 64x64-opaque-shadow-frame | shadow-frame | 4096 | 5 | 0.594 | 0.594-0.594 | 0.08 | 145.07 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.032 | 0.032-0.032 | 0.01 | 7.91 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.089 | 0.089-0.089 | 0.01 | 21.65 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 0.02 | 1.20 | n/a | n/a |
| 64x64-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.126 | 0.126-0.126 | 0.09 | 30.73 | n/a | n/a |
| 64x64-premul100-shadow-blend | shadow-blend | 4096 | 5 | 0.611 | 0.611-0.611 | 0.02 | 149.14 | n/a | n/a |
| 64x64-premul100-shadow-copy | shadow-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 3.23 | 0.91 | n/a | n/a |
| 64x64-premul100-shadow | shadow | 4096 | 5 | 0.615 | 0.614-0.615 | 0.04 | 150.05 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 4096 | 5 | 0.098 | 0.097-0.098 | 0.13 | 23.82 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 0.02 | 1.08 | n/a | n/a |
| 64x64-premul100-shadow-heapsrc | shadow-heapsrc | 4096 | 5 | 0.102 | 0.102-0.102 | 0.01 | 24.90 | n/a | n/a |
| 64x64-premul100-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.030-0.030 | 0.81 | 7.29 | n/a | n/a |
| 64x64-premul100-shadow-frame-refresh | shadow-frame-refresh | 4096 | 5 | 0.032 | 0.032-0.032 | 0.37 | 7.88 | n/a | n/a |
| 64x64-premul100-shadow-frame-blend | shadow-frame-blend | 4096 | 5 | 0.611 | 0.611-0.611 | 0.06 | 149.14 | n/a | n/a |
| 64x64-premul100-shadow-frame-copy | shadow-frame-copy | 4096 | 5 | 0.004 | 0.004-0.004 | 2.88 | 1.03 | n/a | n/a |
| 64x64-premul100-shadow-frame | shadow-frame | 4096 | 5 | 0.647 | 0.647-0.648 | 0.08 | 158.07 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 4096 | 5 | 0.032 | 0.032-0.032 | 0.37 | 7.88 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 4096 | 5 | 0.098 | 0.097-0.098 | 0.13 | 23.82 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 4096 | 5 | 0.005 | 0.005-0.005 | 2.50 | 1.17 | n/a | n/a |
| 64x64-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 4096 | 5 | 0.135 | 0.135-0.135 | 0.18 | 32.87 | n/a | n/a |
| 64x64-premul25-shadow-blend | shadow-blend | 1024 | 5 | 0.529 | 0.529-0.529 | 0.05 | 516.64 | n/a | n/a |
| 64x64-premul25-shadow-copy | shadow-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 3.20 | 3.63 | n/a | n/a |
| 64x64-premul25-shadow | shadow | 1024 | 5 | 0.533 | 0.533-0.533 | 0.05 | 520.29 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 1024 | 5 | 0.032 | 0.032-0.032 | 0.38 | 30.94 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 1024 | 5 | 0.004 | 0.004-0.005 | 2.68 | 4.34 | n/a | n/a |
| 64x64-premul25-shadow-heapsrc | shadow-heapsrc | 1024 | 5 | 0.036 | 0.036-0.036 | 0.34 | 35.27 | n/a | n/a |
| 64x64-premul25-shadow-refresh | shadow-refresh | 4096 | 5 | 0.030 | 0.030-0.030 | 0.80 | 7.27 | n/a | n/a |
| 64x64-premul25-shadow-frame-refresh | shadow-frame-refresh | 1024 | 5 | 0.032 | 0.032-0.032 | 0.38 | 31.52 | n/a | n/a |
| 64x64-premul25-shadow-frame-blend | shadow-frame-blend | 1024 | 5 | 0.529 | 0.529-0.530 | 0.12 | 516.66 | n/a | n/a |
| 64x64-premul25-shadow-frame-copy | shadow-frame-copy | 1024 | 5 | 0.004 | 0.004-0.004 | 3.31 | 3.52 | n/a | n/a |
| 64x64-premul25-shadow-frame | shadow-frame | 1024 | 5 | 0.565 | 0.565-0.565 | 0.11 | 551.70 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 1024 | 5 | 0.032 | 0.032-0.032 | 0.38 | 31.64 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 1024 | 5 | 0.032 | 0.032-0.032 | 0.01 | 30.94 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 1024 | 5 | 0.004 | 0.004-0.005 | 2.68 | 4.34 | n/a | n/a |
| 64x64-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 1024 | 5 | 0.068 | 0.068-0.069 | 0.18 | 66.80 | n/a | n/a |
| 256x256-opaque-shadow-blend | shadow-blend | 65536 | 5 | 8.915 | 8.914-8.916 | 0.02 | 136.03 | n/a | n/a |
| 256x256-opaque-shadow-copy | shadow-copy | 65536 | 5 | 0.061 | 0.056-0.063 | 10.60 | 0.93 | n/a | n/a |
| 256x256-opaque-shadow | shadow | 65536 | 5 | 8.973 | 8.970-8.976 | 0.07 | 136.91 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.392 | 1.390-1.399 | 0.62 | 21.24 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.055 | 0.054-0.059 | 9.67 | 0.83 | n/a | n/a |
| 256x256-opaque-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.448 | 1.444-1.460 | 1.08 | 22.10 | n/a | n/a |
| 256x256-opaque-shadow-refresh | shadow-refresh | 65536 | 5 | 0.442 | 0.442-0.442 | 0.11 | 6.75 | n/a | n/a |
| 256x256-opaque-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.453 | 0.453-0.453 | 0.13 | 6.91 | n/a | n/a |
| 256x256-opaque-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 8.914 | 8.913-8.917 | 0.05 | 136.02 | n/a | n/a |
| 256x256-opaque-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.057 | 0.054-0.062 | 14.97 | 0.87 | n/a | n/a |
| 256x256-opaque-shadow-frame | shadow-frame | 65536 | 5 | 9.424 | 9.418-9.432 | 0.15 | 143.79 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.453 | 0.452-0.453 | 0.26 | 6.90 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.389 | 1.389-1.391 | 0.11 | 21.20 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.054 | 0.051-0.054 | 6.47 | 0.82 | n/a | n/a |
| 256x256-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 1.897 | 1.893-1.897 | 0.24 | 28.95 | n/a | n/a |
| 256x256-premul100-shadow-blend | shadow-blend | 65536 | 5 | 9.760 | 9.758-9.766 | 0.08 | 148.92 | n/a | n/a |
| 256x256-premul100-shadow-copy | shadow-copy | 65536 | 5 | 0.049 | 0.045-0.053 | 17.73 | 0.74 | n/a | n/a |
| 256x256-premul100-shadow | shadow | 65536 | 5 | 9.809 | 9.802-9.820 | 0.18 | 149.68 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 65536 | 5 | 1.526 | 1.524-1.529 | 0.31 | 23.29 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 65536 | 5 | 0.049 | 0.048-0.054 | 11.03 | 0.75 | n/a | n/a |
| 256x256-premul100-shadow-heapsrc | shadow-heapsrc | 65536 | 5 | 1.579 | 1.572-1.582 | 0.62 | 24.09 | n/a | n/a |
| 256x256-premul100-shadow-refresh | shadow-refresh | 65536 | 5 | 0.442 | 0.442-0.443 | 0.21 | 6.75 | n/a | n/a |
| 256x256-premul100-shadow-frame-refresh | shadow-frame-refresh | 65536 | 5 | 0.453 | 0.452-0.454 | 0.45 | 6.92 | n/a | n/a |
| 256x256-premul100-shadow-frame-blend | shadow-frame-blend | 65536 | 5 | 9.765 | 9.764-9.767 | 0.03 | 149.00 | n/a | n/a |
| 256x256-premul100-shadow-frame-copy | shadow-frame-copy | 65536 | 5 | 0.058 | 0.056-0.061 | 9.86 | 0.89 | n/a | n/a |
| 256x256-premul100-shadow-frame | shadow-frame | 65536 | 5 | 10.276 | 10.274-10.283 | 0.09 | 156.79 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 65536 | 5 | 0.452 | 0.452-0.453 | 0.24 | 6.90 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 65536 | 5 | 1.525 | 1.524-1.528 | 0.30 | 23.27 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 65536 | 5 | 0.055 | 0.054-0.059 | 10.05 | 0.84 | n/a | n/a |
| 256x256-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 65536 | 5 | 2.035 | 2.032-2.043 | 0.58 | 31.05 | n/a | n/a |
| 256x256-premul25-shadow-blend | shadow-blend | 16384 | 5 | 8.438 | 8.436-8.441 | 0.06 | 515.04 | n/a | n/a |
| 256x256-premul25-shadow-copy | shadow-copy | 16384 | 5 | 0.081 | 0.068-0.084 | 19.28 | 4.94 | n/a | n/a |
| 256x256-premul25-shadow | shadow | 16384 | 5 | 8.517 | 8.505-8.525 | 0.23 | 519.84 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 16384 | 5 | 0.474 | 0.474-0.474 | 0.13 | 28.92 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 16384 | 5 | 0.066 | 0.062-0.075 | 19.30 | 4.02 | n/a | n/a |
| 256x256-premul25-shadow-heapsrc | shadow-heapsrc | 16384 | 5 | 0.539 | 0.536-0.548 | 2.33 | 32.93 | n/a | n/a |
| 256x256-premul25-shadow-refresh | shadow-refresh | 65536 | 5 | 0.442 | 0.442-0.443 | 0.14 | 6.75 | n/a | n/a |
| 256x256-premul25-shadow-frame-refresh | shadow-frame-refresh | 16384 | 5 | 0.453 | 0.452-0.454 | 0.40 | 27.62 | n/a | n/a |
| 256x256-premul25-shadow-frame-blend | shadow-frame-blend | 16384 | 5 | 8.443 | 8.440-8.444 | 0.04 | 515.29 | n/a | n/a |
| 256x256-premul25-shadow-frame-copy | shadow-frame-copy | 16384 | 5 | 0.065 | 0.060-0.068 | 11.89 | 3.94 | n/a | n/a |
| 256x256-premul25-shadow-frame | shadow-frame | 16384 | 5 | 8.961 | 8.950-8.964 | 0.15 | 546.95 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 16384 | 5 | 0.454 | 0.453-0.454 | 0.29 | 27.70 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 16384 | 5 | 0.474 | 0.474-0.474 | 0.10 | 28.95 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 16384 | 5 | 0.058 | 0.054-0.063 | 15.39 | 3.52 | n/a | n/a |
| 256x256-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 16384 | 5 | 0.986 | 0.982-0.991 | 0.88 | 60.17 | n/a | n/a |
| 1920x120-opaque-shadow-blend | shadow-blend | 230400 | 5 | 31.390 | 31.381-31.401 | 0.07 | 136.24 | n/a | n/a |
| 1920x120-opaque-shadow-copy | shadow-copy | 230400 | 5 | 0.224 | 0.221-0.237 | 7.19 | 0.97 | n/a | n/a |
| 1920x120-opaque-shadow | shadow | 230400 | 5 | 31.629 | 31.613-31.629 | 0.05 | 137.28 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 4.876 | 4.872-4.963 | 1.88 | 21.16 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.206 | 0.198-0.211 | 6.53 | 0.89 | n/a | n/a |
| 1920x120-opaque-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 5.101 | 5.087-5.169 | 1.61 | 22.14 | n/a | n/a |
| 1920x120-opaque-shadow-refresh | shadow-refresh | 230400 | 5 | 1.753 | 1.728-1.774 | 2.62 | 7.61 | n/a | n/a |
| 1920x120-opaque-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 1.638 | 1.611-1.663 | 3.15 | 7.11 | n/a | n/a |
| 1920x120-opaque-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 31.478 | 31.449-31.493 | 0.14 | 136.62 | n/a | n/a |
| 1920x120-opaque-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.232 | 0.226-0.235 | 3.99 | 1.01 | n/a | n/a |
| 1920x120-opaque-shadow-frame | shadow-frame | 230400 | 5 | 33.371 | 33.348-33.380 | 0.10 | 144.84 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 1.639 | 1.630-1.650 | 1.24 | 7.11 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 4.891 | 4.873-4.958 | 1.74 | 21.23 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.210 | 0.201-0.213 | 5.67 | 0.91 | n/a | n/a |
| 1920x120-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 6.750 | 6.748-6.795 | 0.69 | 29.30 | n/a | n/a |
| 1920x120-premul100-shadow-blend | shadow-blend | 230400 | 5 | 34.250 | 34.245-34.261 | 0.05 | 148.65 | n/a | n/a |
| 1920x120-premul100-shadow-copy | shadow-copy | 230400 | 5 | 0.232 | 0.222-0.234 | 5.11 | 1.01 | n/a | n/a |
| 1920x120-premul100-shadow | shadow | 230400 | 5 | 34.483 | 34.478-34.490 | 0.03 | 149.66 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 230400 | 5 | 5.257 | 5.241-5.343 | 1.94 | 22.82 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 230400 | 5 | 0.208 | 0.204-0.214 | 4.68 | 0.90 | n/a | n/a |
| 1920x120-premul100-shadow-heapsrc | shadow-heapsrc | 230400 | 5 | 5.470 | 5.452-5.543 | 1.67 | 23.74 | n/a | n/a |
| 1920x120-premul100-shadow-refresh | shadow-refresh | 230400 | 5 | 1.742 | 1.705-1.768 | 3.64 | 7.56 | n/a | n/a |
| 1920x120-premul100-shadow-frame-refresh | shadow-frame-refresh | 230400 | 5 | 1.631 | 1.618-1.650 | 1.92 | 7.08 | n/a | n/a |
| 1920x120-premul100-shadow-frame-blend | shadow-frame-blend | 230400 | 5 | 34.319 | 34.310-34.325 | 0.05 | 148.95 | n/a | n/a |
| 1920x120-premul100-shadow-frame-copy | shadow-frame-copy | 230400 | 5 | 0.228 | 0.224-0.236 | 5.37 | 0.99 | n/a | n/a |
| 1920x120-premul100-shadow-frame | shadow-frame | 230400 | 5 | 36.195 | 36.187-36.210 | 0.06 | 157.10 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 230400 | 5 | 1.648 | 1.628-1.659 | 1.91 | 7.15 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 230400 | 5 | 5.406 | 5.401-5.513 | 2.07 | 23.46 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 230400 | 5 | 0.209 | 0.204-0.213 | 4.20 | 0.91 | n/a | n/a |
| 1920x120-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 230400 | 5 | 7.276 | 7.262-7.349 | 1.19 | 31.58 | n/a | n/a |
| 1920x120-premul25-shadow-blend | shadow-blend | 57600 | 5 | 29.645 | 29.636-29.655 | 0.07 | 514.67 | n/a | n/a |
| 1920x120-premul25-shadow-copy | shadow-copy | 57600 | 5 | 0.181 | 0.172-0.186 | 7.44 | 3.14 | n/a | n/a |
| 1920x120-premul25-shadow | shadow | 57600 | 5 | 29.826 | 29.814-29.839 | 0.08 | 517.81 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 57600 | 5 | 1.634 | 1.624-1.655 | 1.93 | 28.36 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 57600 | 5 | 0.171 | 0.168-0.174 | 3.71 | 2.98 | n/a | n/a |
| 1920x120-premul25-shadow-heapsrc | shadow-heapsrc | 57600 | 5 | 1.811 | 1.792-1.828 | 1.94 | 31.45 | n/a | n/a |
| 1920x120-premul25-shadow-refresh | shadow-refresh | 230400 | 5 | 1.753 | 1.722-1.778 | 3.19 | 7.61 | n/a | n/a |
| 1920x120-premul25-shadow-frame-refresh | shadow-frame-refresh | 57600 | 5 | 1.634 | 1.623-1.657 | 2.11 | 28.37 | n/a | n/a |
| 1920x120-premul25-shadow-frame-blend | shadow-frame-blend | 57600 | 5 | 29.743 | 29.727-29.771 | 0.15 | 516.36 | n/a | n/a |
| 1920x120-premul25-shadow-frame-copy | shadow-frame-copy | 57600 | 5 | 0.222 | 0.218-0.226 | 3.55 | 3.86 | n/a | n/a |
| 1920x120-premul25-shadow-frame | shadow-frame | 57600 | 5 | 31.600 | 31.595-31.668 | 0.23 | 548.61 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 57600 | 5 | 1.629 | 1.610-1.652 | 2.60 | 28.28 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 57600 | 5 | 1.756 | 1.747-1.764 | 0.95 | 30.48 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 57600 | 5 | 0.183 | 0.182-0.189 | 4.01 | 3.17 | n/a | n/a |
| 1920x120-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 57600 | 5 | 3.576 | 3.564-3.601 | 1.06 | 62.09 | n/a | n/a |
| 960x540-opaque-shadow-blend | shadow-blend | 518400 | 5 | 70.753 | 70.723-70.777 | 0.08 | 136.48 | n/a | n/a |
| 960x540-opaque-shadow-copy | shadow-copy | 518400 | 5 | 0.933 | 0.923-0.935 | 1.33 | 1.80 | n/a | n/a |
| 960x540-opaque-shadow | shadow | 518400 | 5 | 71.675 | 71.668-71.711 | 0.06 | 138.26 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 11.075 | 11.073-11.215 | 1.29 | 21.36 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 0.940 | 0.924-0.945 | 2.28 | 1.81 | n/a | n/a |
| 960x540-opaque-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 12.021 | 12.011-12.156 | 1.21 | 23.19 | n/a | n/a |
| 960x540-opaque-shadow-refresh | shadow-refresh | 518400 | 5 | 4.130 | 4.108-4.153 | 1.09 | 7.97 | n/a | n/a |
| 960x540-opaque-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 3.716 | 3.708-3.718 | 0.28 | 7.17 | n/a | n/a |
| 960x540-opaque-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 70.916 | 70.904-70.942 | 0.05 | 136.80 | n/a | n/a |
| 960x540-opaque-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.938 | 0.912-0.945 | 3.51 | 1.81 | n/a | n/a |
| 960x540-opaque-shadow-frame | shadow-frame | 518400 | 5 | 75.581 | 75.552-75.616 | 0.08 | 145.80 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 3.713 | 3.701-3.714 | 0.37 | 7.16 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 11.075 | 11.073-11.190 | 1.05 | 21.36 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.916 | 0.888-0.919 | 3.45 | 1.77 | n/a | n/a |
| 960x540-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 15.713 | 15.687-15.820 | 0.85 | 30.31 | n/a | n/a |
| 960x540-premul100-shadow-blend | shadow-blend | 518400 | 5 | 77.163 | 77.159-77.185 | 0.03 | 148.85 | n/a | n/a |
| 960x540-premul100-shadow-copy | shadow-copy | 518400 | 5 | 0.955 | 0.945-0.959 | 1.50 | 1.84 | n/a | n/a |
| 960x540-premul100-shadow | shadow | 518400 | 5 | 78.114 | 78.108-78.146 | 0.05 | 150.68 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 11.700 | 11.663-11.797 | 1.14 | 22.57 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 0.940 | 0.935-0.945 | 1.12 | 1.81 | n/a | n/a |
| 960x540-premul100-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 12.663 | 12.604-12.754 | 1.18 | 24.43 | n/a | n/a |
| 960x540-premul100-shadow-refresh | shadow-refresh | 518400 | 5 | 3.909 | 3.892-3.925 | 0.86 | 7.54 | n/a | n/a |
| 960x540-premul100-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 3.841 | 3.828-3.850 | 0.59 | 7.41 | n/a | n/a |
| 960x540-premul100-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 77.347 | 77.321-77.505 | 0.24 | 149.20 | n/a | n/a |
| 960x540-premul100-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 0.972 | 0.965-0.980 | 1.53 | 1.88 | n/a | n/a |
| 960x540-premul100-shadow-frame | shadow-frame | 518400 | 5 | 82.158 | 82.136-82.310 | 0.21 | 158.48 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 3.842 | 3.819-3.864 | 1.16 | 7.41 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 12.142 | 12.124-12.297 | 1.43 | 23.42 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 0.935 | 0.926-0.937 | 1.25 | 1.80 | n/a | n/a |
| 960x540-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 16.923 | 16.913-17.048 | 0.80 | 32.64 | n/a | n/a |
| 960x540-premul25-shadow-blend | shadow-blend | 129600 | 5 | 66.654 | 66.649-66.668 | 0.03 | 514.31 | n/a | n/a |
| 960x540-premul25-shadow-copy | shadow-copy | 129600 | 5 | 0.880 | 0.870-0.887 | 1.92 | 6.79 | n/a | n/a |
| 960x540-premul25-shadow | shadow | 129600 | 5 | 67.533 | 67.528-67.549 | 0.03 | 521.09 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 129600 | 5 | 3.669 | 3.647-3.726 | 2.17 | 28.31 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 129600 | 5 | 0.865 | 0.858-0.868 | 1.09 | 6.67 | n/a | n/a |
| 960x540-premul25-shadow-heapsrc | shadow-heapsrc | 129600 | 5 | 4.544 | 4.516-4.600 | 1.86 | 35.06 | n/a | n/a |
| 960x540-premul25-shadow-refresh | shadow-refresh | 518400 | 5 | 3.911 | 3.906-3.933 | 0.69 | 7.54 | n/a | n/a |
| 960x540-premul25-shadow-frame-refresh | shadow-frame-refresh | 129600 | 5 | 3.834 | 3.832-3.854 | 0.58 | 29.59 | n/a | n/a |
| 960x540-premul25-shadow-frame-blend | shadow-frame-blend | 129600 | 5 | 66.877 | 66.863-66.949 | 0.13 | 516.03 | n/a | n/a |
| 960x540-premul25-shadow-frame-copy | shadow-frame-copy | 129600 | 5 | 0.899 | 0.891-0.907 | 1.82 | 6.93 | n/a | n/a |
| 960x540-premul25-shadow-frame | shadow-frame | 129600 | 5 | 71.640 | 71.614-71.687 | 0.10 | 552.78 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 129600 | 5 | 3.826 | 3.815-3.842 | 0.71 | 29.52 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 129600 | 5 | 3.942 | 3.926-3.986 | 1.51 | 30.41 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 129600 | 5 | 0.856 | 0.848-0.873 | 2.94 | 6.61 | n/a | n/a |
| 960x540-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 129600 | 5 | 8.628 | 8.614-8.685 | 0.82 | 66.58 | n/a | n/a |
| 1920x1080-opaque-shadow-blend | shadow-blend | 2073600 | 5 | 283.382 | 283.290-283.424 | 0.05 | 136.66 | n/a | n/a |
| 1920x1080-opaque-shadow-copy | shadow-copy | 2073600 | 5 | 1.774 | 1.771-1.782 | 0.58 | 0.86 | n/a | n/a |
| 1920x1080-opaque-shadow | shadow | 2073600 | 5 | 285.136 | 285.112-285.200 | 0.03 | 137.51 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 43.934 | 43.922-44.042 | 0.27 | 21.19 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 1.712 | 1.683-1.714 | 1.76 | 0.83 | n/a | n/a |
| 1920x1080-opaque-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 45.652 | 45.626-45.776 | 0.33 | 22.02 | n/a | n/a |
| 1920x1080-opaque-shadow-refresh | shadow-refresh | 2073600 | 5 | 18.319 | 18.189-18.551 | 1.97 | 8.83 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 17.440 | 17.343-17.535 | 1.10 | 8.41 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 283.562 | 283.521-283.644 | 0.04 | 136.75 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.787 | 1.781-1.789 | 0.46 | 0.86 | n/a | n/a |
| 1920x1080-opaque-shadow-frame | shadow-frame | 2073600 | 5 | 302.654 | 302.615-302.885 | 0.09 | 145.96 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 17.436 | 17.016-18.001 | 5.65 | 8.41 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 43.933 | 43.930-44.051 | 0.28 | 21.19 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.699 | 1.698-1.721 | 1.35 | 0.82 | n/a | n/a |
| 1920x1080-opaque-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 63.149 | 62.664-63.648 | 1.56 | 30.45 | n/a | n/a |
| 1920x1080-premul100-shadow-blend | shadow-blend | 2073600 | 5 | 309.116 | 309.059-309.177 | 0.04 | 149.07 | n/a | n/a |
| 1920x1080-premul100-shadow-copy | shadow-copy | 2073600 | 5 | 1.771 | 1.759-1.773 | 0.78 | 0.85 | n/a | n/a |
| 1920x1080-premul100-shadow | shadow | 2073600 | 5 | 310.880 | 310.834-310.946 | 0.04 | 149.92 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-blend | shadow-heapsrc-blend | 2073600 | 5 | 46.370 | 46.309-46.555 | 0.53 | 22.36 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc-copy | shadow-heapsrc-copy | 2073600 | 5 | 1.703 | 1.697-1.716 | 1.13 | 0.82 | n/a | n/a |
| 1920x1080-premul100-shadow-heapsrc | shadow-heapsrc | 2073600 | 5 | 48.089 | 48.027-48.255 | 0.47 | 23.19 | n/a | n/a |
| 1920x1080-premul100-shadow-refresh | shadow-refresh | 2073600 | 5 | 18.366 | 18.288-18.460 | 0.94 | 8.86 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-refresh | shadow-frame-refresh | 2073600 | 5 | 17.526 | 17.444-17.587 | 0.82 | 8.45 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-blend | shadow-frame-blend | 2073600 | 5 | 309.192 | 309.152-309.280 | 0.04 | 149.11 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-copy | shadow-frame-copy | 2073600 | 5 | 1.780 | 1.778-1.784 | 0.36 | 0.86 | n/a | n/a |
| 1920x1080-premul100-shadow-frame | shadow-frame | 2073600 | 5 | 328.438 | 328.298-328.501 | 0.06 | 158.39 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 2073600 | 5 | 17.894 | 17.197-17.968 | 4.31 | 8.63 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 2073600 | 5 | 46.751 | 46.741-46.953 | 0.45 | 22.55 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 2073600 | 5 | 1.721 | 1.719-1.730 | 0.67 | 0.83 | n/a | n/a |
| 1920x1080-premul100-shadow-frame-heapsrc | shadow-frame-heapsrc | 2073600 | 5 | 66.383 | 65.641-66.616 | 1.47 | 32.01 | n/a | n/a |
| 1920x1080-premul25-shadow-blend | shadow-blend | 518400 | 5 | 267.225 | 267.208-267.258 | 0.02 | 515.48 | n/a | n/a |
| 1920x1080-premul25-shadow-copy | shadow-copy | 518400 | 5 | 1.770 | 1.758-1.777 | 1.08 | 3.41 | n/a | n/a |
| 1920x1080-premul25-shadow | shadow | 518400 | 5 | 269.014 | 269.002-269.060 | 0.02 | 518.93 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-blend | shadow-heapsrc-blend | 518400 | 5 | 14.522 | 14.485-14.661 | 1.22 | 28.01 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc-copy | shadow-heapsrc-copy | 518400 | 5 | 1.705 | 1.682-1.711 | 1.68 | 3.29 | n/a | n/a |
| 1920x1080-premul25-shadow-heapsrc | shadow-heapsrc | 518400 | 5 | 16.257 | 16.175-16.357 | 1.12 | 31.36 | n/a | n/a |
| 1920x1080-premul25-shadow-refresh | shadow-refresh | 2073600 | 5 | 18.221 | 18.130-18.380 | 1.38 | 8.79 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-refresh | shadow-frame-refresh | 518400 | 5 | 17.352 | 17.288-17.492 | 1.18 | 33.47 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-blend | shadow-frame-blend | 518400 | 5 | 267.577 | 267.534-267.582 | 0.02 | 516.16 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-copy | shadow-frame-copy | 518400 | 5 | 1.774 | 1.766-1.784 | 1.02 | 3.42 | n/a | n/a |
| 1920x1080-premul25-shadow-frame | shadow-frame | 518400 | 5 | 286.585 | 286.522-286.675 | 0.05 | 552.83 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | shadow-frame-heapsrc-refresh | 518400 | 5 | 17.411 | 17.083-17.558 | 2.73 | 33.59 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | shadow-frame-heapsrc-blend | 518400 | 5 | 14.916 | 14.907-14.976 | 0.46 | 28.77 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | shadow-frame-heapsrc-copy | 518400 | 5 | 1.710 | 1.696-1.714 | 1.06 | 3.30 | n/a | n/a |
| 1920x1080-premul25-shadow-frame-heapsrc | shadow-frame-heapsrc | 518400 | 5 | 34.148 | 33.713-34.194 | 1.41 | 65.87 | n/a | n/a |

Verdict: OK, 5 runs, 225 cases
```

## Not measured

- The `performance` governor (the file is not writable by the session user).
- The dumb-buffer mapping attribute; hardware performance counters.
- Display of a composed frame, scanout, commit to latch, missed frames.
- The other three A73 cores, other sizes, kinds or output modes, and load from a running display client.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
