# Luna SL1680: presented composed frames under performance, and the picture, observed 2026-12-31

The two things [`presented-compose-sl1680-2026-12-31.md`](presented-compose-sl1680-2026-12-31.md) (below: the earlier
page) lists as not measured: the composed runs and the bench reference under the `performance` governor, and a picture of
the composed frame. Plan #505, item `extra-sl1680`.

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts
toward M1, M2 or M3.

Tags: **observed 2026-12-31** (seen in this session; times are UTC), **inferred** (computed from tagged values),
**read from source**, **not measured**. Board identifiers are not written here.

## Result in short

- Under `performance`, 5 of 5 composed runs presented 300 of 300 frames: 518400 pixels blended per frame, 0 dropped
  (observed 2026-12-31).
- Without the first frame, the blend takes 117.266 ms, the rest of the commit call 0.185 ms and commit start to flip
  128.835 ms (medians over 5 per-run medians; inferred from observed values).
- All 1495 steady frames flipped 8 refresh periods after the one before (inferred).
- The presented blend is 1.011 times the bench's `blend` under `performance`, 1.26 ms longer (inferred). The earlier
  page, under `schedutil`, had 1.011 and 1.27 ms. No figure of the steady frames moved by more than 0.01 ms from the
  earlier page's lease set (inferred). The clock was at 2100000 kHz in every sample of both sessions (observed
  2026-12-31).
- The KVM stills show the scene the harness draws, as one whole composed frame (observed 2026-12-31).

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | `253a3b30`, no change to harness, engine or scripts | observed 2026-12-31 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static aarch64 musl, 2615088 bytes, sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1`, equal on host and board and equal to the earlier page's binary. The sha256 of the three copied scripts was equal too | observed 2026-12-31 |
| Board | Toradex Luna SL1680, Common Torizon OS, kernel `6.12.11`, up since 2026-12-25 before and after | observed 2026-12-31 |
| Output | `/dev/dri/card0` (`synaptics`), HDMI-A-1, 1920x1080, `refresh_mhz=60000`, so R = 16666 us | observed 2026-12-31 |
| Lease | `--source kernel-lease --planes=`: primary plane 40, no overlay (`lease_check leased_planes=40`) | observed 2026-12-31 |
| Scene | `rotate`: opaque 960x540 red layer at (480, 270) blended into a 1920x1080 blue base, each with a 32-pixel white bar at x = (8 x frame) mod (layer width - 31), frame counted from 0 | read from source |
| Core | `taskset -c 3` for every run | observed 2026-12-31 |
| Display clients | `display-guard.sh detect` listed no unit at any point, so nothing was stopped or restored. It knows a fixed list of units, so this is not exhaustive | observed 2026-12-31 |

On the board, with `H` = `taskset -c 3 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes=`:

| Logs | Command | Governor | Exit |
| --- | --- | --- | --- |
| `lease-run1` to `lease-run5` | `$H --precompose --frame-records --frames 300 rotate` | `performance` | 0 each |
| `bench-ref-run1` to `bench-ref-run3` | `sh precompose-bench-board-run.sh --harness ./drm-harness --out bench --label bench-ref --runs 3 --cpu 3 -- --device /dev/dri/card0 --sizes 960x540 --paths blend,blend+sync,shadow-frame` | `performance` | 0 each |
| `stills-run` (not used for timing) | `$H --precompose --frame-records --frames 900 rotate` | `schedutil` | see its `VERDICT` |

The master source and the uncomposed control of the earlier page were not run again. stderr was empty for every kept
run (observed 2026-12-31).

## Conditions

`scaling_governor` is `-rw-r--r-- root` and the session user is not root. It was written from a throwaway container
(`docker run --rm --pull never --network none`, image `torizon/debian-sl1680:4`, already on the board) with only the
cpufreq directory mounted, and restored the same way (observed 2026-12-31).

| Item | Before the pin | Pinned, before the presented runs | After the presented runs | After the bench | After the restore | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| Governor (policy0, cpu0-3) | `schedutil` | `performance` | `performance` | `performance` | `schedutil` | observed 2026-12-31 |
| Clock | 2100000 kHz | 2100000 kHz | 2100000 kHz | 2100000 kHz | 2100000 kHz | observed 2026-12-31 |
| Temperature (`bsm_thermal`) | 35.0 °C | 35.0 °C | 37.0 °C | 37.0 °C | 37.0 °C | observed 2026-12-31 |

Sampled every second: 199 of 199 samples during the presented runs and 263 of 263 during the bench at 2100000 kHz;
35.0 to 37.0 °C and 37.0 °C (observed 2026-12-31). The timed runs ran from 19:41:53 to 19:49:39, the bench after the
presented runs. The stills run ran from 19:49:50 to 19:51:50, after the governor was restored.

## Metrics of every run

The `STAT` lines of `python3 -I scripts/compose-latch-metrics.py --refresh-us 16666 <log>`, unchanged, first frame
included. `blend_us` is observed 2026-12-31; the other three are subtractions of observed values (inferred).

| log | metric | n | of | median | p95 | max |
| --- | --- | --- | --- | --- | --- | --- |
| lease-run1 | blend_us | 300 | 300 | 117257 | 117790 | 117985 |
| lease-run1 | commit_minus_blend_us | 300 | 300 | 185 | 242 | 4171 |
| lease-run1 | commit_to_flip_us | 300 | 300 | 128836 | 128908 | 128959 |
| lease-run1 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run2 | blend_us | 300 | 300 | 117272.5 | 117739 | 118168 |
| lease-run2 | commit_minus_blend_us | 300 | 300 | 183 | 240 | 4199 |
| lease-run2 | commit_to_flip_us | 300 | 300 | 128835 | 128912 | 128991 |
| lease-run2 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run3 | blend_us | 300 | 300 | 117266 | 117788 | 118519 |
| lease-run3 | commit_minus_blend_us | 300 | 300 | 179.5 | 237 | 15776 |
| lease-run3 | commit_to_flip_us | 300 | 300 | 128815 | 128902 | 134198 |
| lease-run3 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run4 | blend_us | 300 | 300 | 117275 | 117767 | 118007 |
| lease-run4 | commit_minus_blend_us | 300 | 300 | 185 | 244 | 3940 |
| lease-run4 | commit_to_flip_us | 300 | 300 | 128803 | 128894 | 128969 |
| lease-run4 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run5 | blend_us | 300 | 300 | 117263 | 117786 | 125453 |
| lease-run5 | commit_minus_blend_us | 300 | 300 | 187 | 239 | 10011 |
| lease-run5 | commit_to_flip_us | 300 | 300 | 128839.5 | 128926 | 135359 |
| lease-run5 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |

## Steady state, without submission 1

Per-run medians over submissions 2 to 300 (inferred), from
[`summary-lease.md`](presented-extra-sl1680-2026-12-31/summary-lease.md), made by `scripts/presented-compose-summary.py --refresh-us 16666`:

| log | blend_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
| --- | --- | --- | --- | --- |
| lease-run1 | 117257 | 185 | 128836 | 8 |
| lease-run2 | 117272 | 183 | 128835 | 8 |
| lease-run3 | 117266 | 179 | 128815 | 8 |
| lease-run4 | 117275 | 185 | 128803 | 8 |
| lease-run5 | 117263 | 187 | 128839 | 8 |

Against the earlier page's lease set (medians of 5 per-run medians; inferred):

| metric | `schedutil` (earlier page) | `performance` (here) | difference |
| --- | --- | --- | --- |
| blend_us | 117275 | 117266 | -9 |
| commit_minus_blend_us | 183 | 185 | +2 |
| commit_to_flip_us | 128833 | 128835 | +2 |
| flip_seq_diff | 8 | 8 | 0 |

The two sets are separate sessions, so these differences include whatever else differed between them. Medians of the
per-run medians, from one flip to the next commit start: 4.50 ms; from the return of the commit call to the flip:
11.37 ms (inferred from `frame_times`).

## First frame

Submission 1 sets the mode and is in none of the steady-state figures (`blend_us` observed 2026-12-31, the rest
inferred):

| log | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| lease-run1 | 117651 | 4171 | 121822 | 121724 | 8 |
| lease-run2 | 117439 | 4199 | 121638 | 121536 | 8 |
| lease-run3 | 118519 | 15776 | 134295 | 134198 | 9 |
| lease-run4 | 117509 | 3940 | 121449 | 121365 | 8 |
| lease-run5 | 125453 | 10011 | 135464 | 135359 | 9 |

Runs 3 and 5 took 9 periods on the first frame; on the earlier page every first frame took 8. Why is not measured.

## Periods, dropped and late frames

| Item | Value | Tag |
| --- | --- | --- |
| `flip_seq_diff` = 8 | 299 of 299 frames in each of the 5 runs (1495 of 1495) | inferred |
| `ceil(commit_to_flip_us / R)` = 8, steady frames | 1495 of 1495 | inferred |
| Dropped frames, latch timeouts (`rotate_result`) | 0 and 0 in every run | observed 2026-12-31 |
| `missed_vblanks` (`rotate_result`) | 2086 in every run, as on the earlier page | observed 2026-12-31 |
| Late frames | against 60 Hz every frame is late by 7 periods; against the run's own 8-period rhythm no steady frame is | inferred |

## Presented blend against the bench

3 runs of 100 iterations on cpu3 under `performance`, 960x540 opaque, 518400 covered pixels. Per-run medians observed
2026-12-31; the median over the runs, ratios and differences are inferred:

| bench path | run 1 ms | run 2 ms | run 3 ms | median ms | earlier page median ms | presented 117.266 ms : bench | presented - bench ms |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `blend` | 116.004 | 116.008 | 115.994 | 116.004 | 116.003 | 1.011 | 1.262 |
| `blend+sync` | 116.010 | 116.017 | 116.011 | 116.011 | 116.005 | 1.011 | 1.255 |
| `shadow-frame` (refresh, blend, copy) | 75.501 | 75.637 | 75.548 | 75.548 | 75.521 | 1.552 | 41.718 |

The presented blend stays longer than the bench's `blend` by about the same time as on the earlier page: 1.26 ms
against 1.27 ms (inferred). So in these two sessions the difference did not depend on the governor; the clock read
2100000 kHz under both. `shadow-frame` is a bench figure only; a presented frame through a shadow is **not measured**.

## Picture

[`stills-run-still1.jpg`](presented-extra-sl1680-2026-12-31/stills-run-still1.jpg), saved by the KVM at 19:50:36, and
[`stills-run-still2.jpg`](presented-extra-sl1680-2026-12-31/stills-run-still2.jpg), saved at 19:50:52, both 1920x1080 (observed 2026-12-31).

![still 2](presented-extra-sl1680-2026-12-31/stills-run-still2.jpg)

What they show (observed 2026-12-31; pixel positions read from the JPEGs): a dark blue screen with a red rectangle
covering columns 480 to 1439 and rows 270 to 809, that is 960x540 at (480, 270). A 32-pixel light grey bar runs the full
height of the blue base where the rectangle does not cover it, and a second one crosses the rectangle only. No other
object, cursor or console text is visible, and no edge is torn.

| still | base bar first column | bar in the red layer, first column (screen, layer) | frame from 0 that draws both |
| --- | --- | --- | --- |
| 1 | 1584 | 1135, 655 | 198 |
| 2 | 495 | 1006, 526 | 298 |

With the source's formula, frame 198 and frame 298 are the only frames below 900 that give these pairs (inferred), so
each still is the scene the harness draws, with both layers from the same frame. In still 2 the base bar at column 495
runs into the red rectangle's rows from above and below and is hidden inside it, as an opaque top layer should hide it.
The colours are the KVM's JPEG rendering (blue reads (4, 26, 125), red (209, 0, 19)) and are not a measurement of the
output's pixel values.

The KVM's stills were old. The first two requests of the stills run, at about 19:50:01 and 19:50:16, returned a black
picture although the run was drawing; they are not kept. Still 2 was saved about 22 s after frame 298 would have flipped
(inferred from the run's start and 7.5 frames per second). Frames 198 and 298 also occur in the timed runs; that the
stills come from the stills run rests on no still having been requested while a timed run drew, and on the KVM's times
(inferred).

## VERDICT lines

observed 2026-12-31:

```
lease-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
stills-run: VERDICT rotate PASS 900 frames, 3 buffers per plane, 1799 releases in order, 0 dropped, 6286 missed vblanks; composed 900 (layer 1 into layer 0, 466560000 pixels)
```

## Not measured

- The picture of a timed run.
- An uncomposed control of this scene: not possible on this output (see the earlier page), and not tried again.
- Governors other than `performance` here (`schedutil` is on the earlier page), other cores, other sizes, a presented
  blend with alpha, and a presented frame through a shadow buffer.
- The split of `blend_us` into mapping and blending.

## End state

All observed 2026-12-31, after the runs (last block of `conditions.txt`, 19:52:29):

- Governor `schedutil`, as found; clock 2100000 kHz, temperature 36.0 °C; `scaling_governor` still `-rw-r--r-- root`.
- The temporary directory was removed and no `drm-harness` process was left.
- Display units: none listed by `display-guard.sh detect` before or after, so none to start again. HDMI-A-1 connected
  and enabled, DSI-1 disconnected, as before.
- Containers as before: `usbmuxd` and `tailscale` running, four exited; the throwaway containers removed themselves.
  `fanctl.sh` still running.
- Nothing installed and no image pulled; 46 modules with an equal name hash before and after; no reboot, no boot, udev
  or seat setting changed. The KVM's keyboard and mouse were not used.

Raw files: [`presented-extra-sl1680-2026-12-31/`](presented-extra-sl1680-2026-12-31/): the composed logs and their `-metrics.txt`, `summary-lease.md`, `bench-ref-run1.log` to
`bench-ref-run3.log`, `stills-run.log`, the two stills and `conditions.txt`.
