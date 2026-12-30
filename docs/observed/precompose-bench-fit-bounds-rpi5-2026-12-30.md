# precompose-bench on the Raspberry Pi 5: largest tested overlay whose one-frame CPU blend fits 16.667 ms, pinned and default governor, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4),
core 2, sizes 640x360, 800x450, 960x540, 1280x720 and 1600x900, kinds `opaque`, `premul100` and `premul25`. Two sets of
5 runs: **set A** pinned to the `performance` governor with `blend+sync`, `shadow-frame` and `shadow-frame-heapsrc`;
**set B** under the governor as found (`ondemand`) with the two one-frame paths. Plan #504, item `bounds-rpi5`. It
narrows the gaps of [`precompose-bench-rpi5-2026-12-30.md`](precompose-bench-rpi5-2026-12-30.md), which is not modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **inferred** (computed or concluded here),
**read from source**, **not measured**. Board identifiers are not written here.

These figures are CPU time only. Nothing was displayed, and commit and latch are not included.
A CPU blend is not hardware composition: this is non-milestone timing and never counts toward M1, M2 or M3.

## Result

- **Frame period 16.667 ms** (inferred from the active mode on HDMI-A-1, 1920x1080, pixel clock 148500 kHz, totals
  2200x1125, so 60.000 Hz; observed 2026-12-30, [`raw/A-before-drm-state.txt`](precompose-bench-fit-bounds-rpi5-2026-12-30/raw/A-before-drm-state.txt)).
- **Largest tested size whose median one-frame total fits, set A** (inferred), mapped overlay source: `opaque` 640x360,
  `premul100` 640x360, `premul25` 960x540. Heap overlay source: `opaque` 1280x720, `premul100` 1280x720, `premul25`
  1600x900 (the largest size tested here).
- **By median, set B gives the same sizes** (inferred).
- **By `ns_max`**, set A gives the same sizes as by median. Set B differs in one row: `premul100` mapped 640x360 reached
  16.703 ms (observed 2026-12-30), over the period by 0.036 ms (inferred), so no tested size fits there by `ns_max`.
  `opaque` mapped 640x360 reached 16.666 ms in set B (observed 2026-12-30), under the period by less than 0.001 ms
  (inferred). Both rows have almost no margin.
- **In-place `blend+sync`** fits the period only for `premul25` 640x360 (12.542 ms, observed 2026-12-30) among the sizes
  here; at 960x540 it takes 98.113 ms `opaque`, 99.154 ms `premul100` and 28.521 ms `premul25` (observed 2026-12-30).

A size between the largest that fits and the smallest that does not was not run, so the exact limit is not measured.

## Bounds per kind and overlay source

Table 1: largest tested size that fits and smallest that does not, for the `shadow-frame` (mapped) and
`shadow-frame-heapsrc` (heap) totals; times observed 2026-12-30, fits inferred. "Median" is the median over 5 runs of
each run's `ns_median`; `ns_max` is the largest single iteration of all 5 runs.

| set | kind | source | median: largest that fits (ms) | median: smallest that does not (ms) | ns_max: largest that fits (ms) | ns_max: smallest that does not (ms) |
|---|---|---|---|---|---|---|
| A | opaque | mapped | 640x360 (15.117) | 800x450 (23.715) | 640x360 (15.897) | 800x450 (24.925) |
| A | opaque | heap | 1280x720 (10.780) | 1600x900 (16.911) | 1280x720 (13.462) | 1600x900 (18.509) |
| A | premul100 | mapped | 640x360 (15.923) | 800x450 (24.947) | 640x360 (16.637) | 800x450 (27.816) |
| A | premul100 | heap | 1280x720 (11.578) | 1600x900 (17.940) | 1280x720 (12.131) | 1600x900 (18.926) |
| A | premul25 | mapped | 960x540 (13.999) | 1280x720 (25.070) | 960x540 (15.026) | 1280x720 (25.908) |
| A | premul25 | heap | 1600x900 (9.283) | none tested | 1600x900 (10.191) | none tested |
| B | opaque | mapped | 640x360 (15.129) | 800x450 (23.720) | 640x360 (16.666) | 800x450 (26.528) |
| B | opaque | heap | 1280x720 (10.857) | 1600x900 (16.893) | 1280x720 (11.510) | 1600x900 (17.867) |
| B | premul100 | mapped | 640x360 (15.932) | 800x450 (24.991) | none tested | 640x360 (16.703) |
| B | premul100 | heap | 1280x720 (11.597) | 1600x900 (17.759) | 1280x720 (12.359) | 1600x900 (18.412) |
| B | premul25 | mapped | 960x540 (14.012) | 1280x720 (25.090) | 960x540 (14.903) | 1280x720 (26.065) |
| B | premul25 | heap | 1600x900 (9.121) | none tested | 1600x900 (9.880) | none tested |

In every row all tested sizes up to the largest that fits also fit, and all larger ones do not (inferred).

## One-frame total against in-place blend+sync (set A)

`blend+sync` is `DrmBlender::blend` over the dumb buffers exported as DMA-BUFs, sync brackets included, with the mapped
overlay as source; the shadow paths have no sync brackets (read from source:
[`precompose-bench-summary-README.md`](../../scripts/precompose-bench-summary-README.md)). The like-for-like column is
therefore `shadow-frame`; `shadow-frame-heapsrc` also changes where the overlay is read from.

Table 2: `blend+sync` against the one-frame shadow totals, median ms over 5 runs; times observed 2026-12-30, ratios and
fits inferred.

| size | kind | blend+sync ms | fits | shadow-frame ms | shadow-frame : blend+sync | shadow-frame-heapsrc ms | heapsrc : blend+sync |
|---|---|---|---|---|---|---|---|
| 640x360 | opaque | 43.092 | no | 15.117 | 0.351 | 2.609 | 0.061 |
| 640x360 | premul100 | 43.558 | no | 15.923 | 0.366 | 2.766 | 0.063 |
| 640x360 | premul25 | 12.542 | yes | 6.141 | 0.490 | 1.406 | 0.112 |
| 800x450 | opaque | 68.021 | no | 23.715 | 0.349 | 4.138 | 0.061 |
| 800x450 | premul100 | 68.736 | no | 24.947 | 0.363 | 4.427 | 0.064 |
| 800x450 | premul25 | 19.864 | no | 9.661 | 0.486 | 2.277 | 0.115 |
| 960x540 | opaque | 98.113 | no | 34.367 | 0.350 | 6.033 | 0.061 |
| 960x540 | premul100 | 99.154 | no | 36.163 | 0.365 | 6.485 | 0.065 |
| 960x540 | premul25 | 28.521 | no | 13.999 | 0.491 | 3.300 | 0.116 |
| 1280x720 | opaque | 174.380 | no | 61.414 | 0.352 | 10.780 | 0.062 |
| 1280x720 | premul100 | 176.231 | no | 64.670 | 0.367 | 11.578 | 0.066 |
| 1280x720 | premul25 | 50.708 | no | 25.070 | 0.494 | 6.004 | 0.118 |
| 1600x900 | opaque | 272.428 | no | 96.020 | 0.352 | 16.911 | 0.062 |
| 1600x900 | premul100 | 275.319 | no | 101.135 | 0.367 | 17.940 | 0.065 |
| 1600x900 | premul25 | 79.178 | no | 38.963 | 0.492 | 9.283 | 0.117 |

The one-frame total is 0.35 to 0.49 of `blend+sync` with the mapped overlay and 0.061 to 0.118 with the heap overlay
(inferred). `premul25` gains least from the shadow in both (inferred).

## Set B (governor as found) against set A (pinned)

Table 3: `shadow-frame` and `shadow-frame-heapsrc` totals; times observed 2026-12-30, ratios and differences inferred.

| size | kind | source | A median ms | B median ms | B : A | B - A ms | A ns_max ms | B ns_max ms |
|---|---|---|---|---|---|---|---|---|
| 640x360 | opaque | mapped | 15.117 | 15.129 | 1.001 | +0.012 | 15.897 | 16.666 |
| 640x360 | opaque | heap | 2.609 | 2.615 | 1.002 | +0.006 | 3.017 | 2.920 |
| 640x360 | premul100 | mapped | 15.923 | 15.932 | 1.001 | +0.009 | 16.637 | 16.703 |
| 640x360 | premul100 | heap | 2.766 | 2.774 | 1.003 | +0.008 | 3.021 | 3.027 |
| 640x360 | premul25 | mapped | 6.141 | 6.147 | 1.001 | +0.007 | 6.863 | 7.126 |
| 640x360 | premul25 | heap | 1.406 | 1.412 | 1.004 | +0.006 | 1.565 | 1.584 |
| 800x450 | opaque | mapped | 23.715 | 23.720 | 1.000 | +0.006 | 24.925 | 26.528 |
| 800x450 | opaque | heap | 4.138 | 4.141 | 1.001 | +0.003 | 4.769 | 4.367 |
| 800x450 | premul100 | mapped | 24.947 | 24.991 | 1.002 | +0.044 | 27.816 | 25.974 |
| 800x450 | premul100 | heap | 4.427 | 4.430 | 1.001 | +0.003 | 4.787 | 4.756 |
| 800x450 | premul25 | mapped | 9.661 | 9.673 | 1.001 | +0.012 | 10.838 | 10.479 |
| 800x450 | premul25 | heap | 2.277 | 2.263 | 0.994 | -0.014 | 2.721 | 2.867 |
| 960x540 | opaque | mapped | 34.367 | 34.374 | 1.000 | +0.007 | 35.337 | 37.048 |
| 960x540 | opaque | heap | 6.033 | 6.027 | 0.999 | -0.006 | 6.735 | 6.670 |
| 960x540 | premul100 | mapped | 36.163 | 36.224 | 1.002 | +0.061 | 37.077 | 37.358 |
| 960x540 | premul100 | heap | 6.485 | 6.424 | 0.991 | -0.062 | 7.478 | 7.202 |
| 960x540 | premul25 | mapped | 13.999 | 14.012 | 1.001 | +0.013 | 15.026 | 14.903 |
| 960x540 | premul25 | heap | 3.300 | 3.313 | 1.004 | +0.014 | 3.863 | 3.982 |
| 1280x720 | opaque | mapped | 61.414 | 61.533 | 1.002 | +0.119 | 62.368 | 64.064 |
| 1280x720 | opaque | heap | 10.780 | 10.857 | 1.007 | +0.077 | 13.462 | 11.510 |
| 1280x720 | premul100 | mapped | 64.670 | 64.738 | 1.001 | +0.068 | 67.195 | 67.538 |
| 1280x720 | premul100 | heap | 11.578 | 11.597 | 1.002 | +0.019 | 12.131 | 12.359 |
| 1280x720 | premul25 | mapped | 25.070 | 25.090 | 1.001 | +0.020 | 25.908 | 26.065 |
| 1280x720 | premul25 | heap | 6.004 | 6.021 | 1.003 | +0.017 | 6.907 | 6.943 |
| 1600x900 | opaque | mapped | 96.020 | 96.122 | 1.001 | +0.102 | 101.013 | 97.276 |
| 1600x900 | opaque | heap | 16.911 | 16.893 | 0.999 | -0.018 | 18.509 | 17.867 |
| 1600x900 | premul100 | mapped | 101.135 | 101.098 | 1.000 | -0.037 | 104.306 | 104.720 |
| 1600x900 | premul100 | heap | 17.940 | 17.759 | 0.990 | -0.182 | 18.926 | 18.412 |
| 1600x900 | premul25 | mapped | 38.963 | 39.141 | 1.005 | +0.178 | 41.700 | 43.441 |
| 1600x900 | premul25 | heap | 9.283 | 9.121 | 0.983 | -0.162 | 10.191 | 9.880 |

- Median totals: B over A is 1.000 to 1.005 with the mapped overlay and 0.983 to 1.007 with the heap overlay (inferred);
  the difference is at most 0.182 ms either way (inferred).
- `ns_max`: B over A is 0.855 to 1.064, and B's is the larger one in 17 of 30 rows (inferred). No consistent direction.
- The sampled clock was 1500000 kHz before set B's first run and 2400000 kHz in 350 of its 351 one-second samples
  (observed 2026-12-30), so `ondemand` had raised the clock for nearly all of the set (inferred). This says nothing about
  a client that blends one frame now and then and lets the clock fall between frames: that is not measured.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `21e6ea436c45`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; 2596256 bytes; sha256 equal on host and board, as for both scripts and the two helpers ([`binaries.sha256`](precompose-bench-fit-bounds-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-fit-bounds-rpi5-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home; removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; compatible `raspberrypi,5-model-b brcm,bcm2712`; one cpufreq policy (policy0 = cpu0-3), 1500000-2400000 kHz; not rebooted | observed 2026-12-30 |
| DRM device | `/dev/dri/card1` is `vc4-drm` (`card0` is `v3d`); log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans just before and after each set (`raw/*-drm-clients.txt`, all four empty). The CRTC was active with a framebuffer allocated by `fbcon`. Nothing was stopped | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh`, `--cpu 2 --runs 5 --interval 1`, started detached (`nohup setsid`) under `taskset -c 0,1,3`, so the sampler stayed off core 2; the runner gave the bench `taskset -c 2`. It behaved as its README says | observed 2026-12-30 |
| Privilege, set A | the governor file is root-owned, so the runner ran under passwordless sudo with `--pin-governor`; `--harness` was [`raw/as-user.sh`](precompose-bench-fit-bounds-rpi5-2026-12-30/raw/as-user.sh), which drops to the session user before the bench starts | observed 2026-12-30 |
| Privilege, set B | runner and bench as the session user, no `--pin-governor` | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 640x360,800x450,960x540,1280x720,1600x900 --paths ...` (the paths above; full line in each `*-meta.txt`), 100 iterations (default) | observed 2026-12-30 |
| Runs | set A 09:10:44 to 09:25:29 UTC plus restore, about 3.7 min each, 135 `BENCH` lines per log; set B 09:29:21 to 09:35:12 UTC, about 1.2 min each, 120 lines per log; all 10 exit 0, every `.err` empty | observed 2026-12-30 |
| Discarded earlier set A | 5 runs (08:28:22 to 08:46:49 UTC) by an interrupted session of this item. The runner finished and restored the governor, but the records after the set were not taken, the bench had run as root and the binary's build could not be traced, so both sets were run again. Its logs are not committed; its `blend+sync` and one-frame medians were 0.980 to 1.006 of set A's (inferred) | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** in this session | not measured |

### Governor, clock and temperature

Temperatures are `cpu-thermal` in °C. Each set's snapshots and samples are in `pinned/` and `default/`.

| Moment (UTC) | governor | clock kHz | temperature °C | Tag |
| --- | --- | --- | --- | --- |
| Set A before (09:10:44) | ondemand | 1500000 | 46.85 | observed 2026-12-30 |
| Set A during (1103 samples) | performance | 2400000 in all | 46.30-51.25 | observed 2026-12-30 |
| Set A after restore | ondemand | 2400000 | 50.70 | observed 2026-12-30 |
| Set B before (09:29:21) | ondemand | 1500000 | 47.40 | observed 2026-12-30 |
| Set B during (351 samples) | ondemand (not changed) | 2400000 in 350, 1500000 in 1 | 46.85-51.80 | observed 2026-12-30 |
| Set B after (09:35:12) | ondemand | 2400000 | 49.60 | observed 2026-12-30 |

Set A's PIN and RESTORE lines, verbatim (observed 2026-12-30): `PIN performance`, `RESTORE ondemand ok`. Set B has
neither: its meta file says `pin=not requested` and `restore=not-pinned`. `vcgencmd get_throttled` read `0x0` before and
after each set (observed 2026-12-30).

## Evaluation

Each log passes `python3 -I scripts/precompose-bench-summary.py` (`run-N-summary.md`). Each set was evaluated on its own
with `python3 -I scripts/precompose-bench-runs.py` ([set A](precompose-bench-fit-bounds-rpi5-2026-12-30/pinned/runs.md),
[set B](precompose-bench-fit-bounds-rpi5-2026-12-30/default/runs.md)) and
`python3 -I scripts/precompose-frame-fit.py --refresh-hz 60`
([set A](precompose-bench-fit-bounds-rpi5-2026-12-30/pinned/frame-fit.md),
[set B](precompose-bench-fit-bounds-rpi5-2026-12-30/default/frame-fit.md)); all exit 0. The last lines of the two runs
tables are, verbatim (observed 2026-12-30):

```
Verdict: OK, 5 runs, 135 cases
Verdict: OK, 5 runs, 120 cases
```

The frame-fit tables' `separate sum` columns read `n/a`, as expected: the separate paths were not run. The two
`shadow : blend+sync` and `heap : blend+sync` columns of the runs tables read `n/a` for the same reason.

## Not measured

- Display: nothing was committed or shown, and no picture was judged.
- Commit to latch, and any presented composed frame.
- Sizes between those tested, and sizes above 1600x900 or below 640x360.
- Frames paced at the refresh rate with idle time between them, under any governor.
- The other three cores, the dumb-buffer mapping attribute, hardware counters and cache behaviour.

## Left as found

The governor read back `ondemand`; no bench, runner or sampler process was left; the board temporary directories,
including the interrupted session's, were removed; no package installed, no module loaded, no reboot, no boot, udev or
DRM setting changed (observed 2026-12-30).
