# OK3572-C: picture of the composed frame, and unpinned runs under schedutil, observed 2026-12-31

Follow-up to [`presented-compose-ok3572-c-2026-12-31.md`](presented-compose-ok3572-c-2026-12-31.md), which lists the
picture, an unpinned run and the `schedutil` governor as not measured. Plan #505, item `extra-ok3572`.

**A CPU blend is not hardware composition.** This page is non-milestone timing evidence and never counts toward M1, M2
or M3.

Tags: **observed 2026-12-31** (seen in this session), **inferred** (computed or concluded from tagged figures),
**read from source**, **not measured**. Board identifiers are left out.

## Result in short

| Figure | Unpinned, `schedutil` (this page) | Pinned, `performance`, A73 (earlier page) | Pinned, `performance`, A53 (earlier page) | Tag |
| --- | --- | --- | --- | --- |
| Composed runs | 3 of 3 PASS, 300 of 300 frames composed | 5 of 5 PASS | 5 of 5 PASS | observed 2026-12-31 |
| Blend in a presented frame | 141.742 ms | 141.699 ms | 147.800 ms | observed 2026-12-31, median of run medians |
| Commit call without the blend | 0.198 ms | 0.199 ms | 0.257 ms | inferred |
| Commit start to flip | 145.423 ms | 145.436 ms | 162.930 ms | inferred |
| Periods from flip to flip, steady frames | 9: 894, 10: 3 | 9: 1494, 10: 1 | 10: 1495 | observed 2026-12-31 |
| Dropped frames | 0 | 0 | 0 | observed 2026-12-31 |

- Unpinned under `schedutil`, the composed run is at the pinned A73 figures: blend ratio 1.0003 to the A73 set and
  0.959 to the A53 set (inferred). The harness was on cpu6, an A73, at the one reading of each run, with that cluster at
  2208000 kHz (observed 2026-12-31). Where it ran for the rest of these runs is not measured.
- A once-per-second state sampler disturbed the first set of runs: 37 or 38 of 299 frames in each took 10 periods. That
  set is kept and reported [below](#the-sampled-set), and the figures above are from the repeat without the sampler.
- The KVM shows the composed frame as the harness draws it, see [Picture](#picture).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `253a3b308a20` | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1`, equal on host and board, and equal to the binary of the earlier page | observed 2026-12-31 |
| Scripts on the board | `display-guard.sh`, `precompose-board-conditions.sh` (snapshot only, nothing pinned); drivers are printed in `conditions.txt` | observed 2026-12-31 |
| Output, lease, scene | as on the earlier page: `HDMI-A-1` 1920x1080, `refresh_mhz=60000`, `selected=yes`; primary plane 59 only; 960x540 opaque overlay on a 1920x1080 base | observed 2026-12-31 |
| Refresh period R | 16666 us, `floor(1000000000 / refresh_mhz)` | inferred |
| Affinity | no `taskset`; `Cpus_allowed_list` 0-7 in every reading of the harness | observed 2026-12-31 |
| Governor | `schedutil` on all three policies before, after, and left unchanged; `schedutil` is offered | observed 2026-12-31 |

Commands, one at a time, Weston stopped by `display-guard.sh`:

```sh
# composed, 3 runs
drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
# control, 1 run
drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
# still run, not used for timing
drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 600 rotate
```

Order: sampled set (3 composed, control), still run, quiet set (3 composed, control) (observed 2026-12-31). Every run
exited 0 with an empty stderr (observed 2026-12-31).

## Composed runs, quiet set

[`unpinned-summary.txt`](presented-extra-ok3572-c-2026-12-31/unpinned-summary.txt), from
`scripts/presented-compose-summary.py --refresh-us 16666`. Submission 1 is left out. Times are in us, `flip_seq_diff` in
periods. `blend_us`, `commit_us` and the sequence numbers are observed 2026-12-31, the differences are inferred.

| run | metric | n | median | p95 | min | max |
|---|---|---|---|---|---|---|
| 1 | blend_us | 299 | 141705 | 141892 | 141532 | 146062 |
| 1 | commit_us | 299 | 141914 | 142121 | 141707 | 146262 |
| 1 | commit_minus_blend_us | 299 | 197 | 268 | 172 | 292 |
| 1 | commit_to_flip_us | 299 | 145424 | 145506 | 145140 | 161772 |
| 1 | flip_seq_diff | 299 | 9 | 9 | 9 | 10 |
| 2 | blend_us | 299 | 141757 | 142023 | 141593 | 146608 |
| 2 | commit_us | 299 | 141966 | 142233 | 141773 | 146803 |
| 2 | commit_minus_blend_us | 299 | 198 | 275 | 173 | 295 |
| 2 | commit_to_flip_us | 299 | 145423 | 145500 | 145209 | 161987 |
| 2 | flip_seq_diff | 299 | 9 | 9 | 9 | 10 |
| 3 | blend_us | 299 | 141742 | 141929 | 141584 | 146474 |
| 3 | commit_us | 299 | 141955 | 142158 | 141771 | 146662 |
| 3 | commit_minus_blend_us | 299 | 198 | 269 | 172 | 290 |
| 3 | commit_to_flip_us | 299 | 145415 | 145488 | 145112 | 161993 |
| 3 | flip_seq_diff | 299 | 9 | 9 | 9 | 10 |

| metric | median of medians | min | max | spread % |
|---|---|---|---|---|
| blend_us | 141742 | 141705 | 141757 | 0.0 |
| commit_us | 141955 | 141914 | 141966 | 0.0 |
| commit_minus_blend_us | 198 | 197 | 198 | 0.5 |
| commit_to_flip_us | 145423 | 145415 | 145424 | 0.0 |
| flip_seq_diff | 9 | 9 | 9 | 0.0 |

- The only 10-period frame of each run is submission 134 (observed 2026-12-31). It falls about 20 s into the run, where
  the driver took its one reading, so the reading is the likely cause (inferred).
- `dropped=0`, `latch_timeouts=0` and `missed_vblanks=2385` in every run (observed 2026-12-31). `missed_vblanks` counts
  periods without a new frame, not dropped frames (read from source).
- From the `frame_times` records, per-run medians over submissions 2 to 300, then their median (inferred): the wait from
  the return of the commit call to the flip is 3508, 3457, 3455, median 3457 us (A73 set: 3505). The time from the
  previous flip to the start of the commit call is 4578, 4578, 4585, median 4578 us (A73 set: 4563).

## First frame (modeset), quiet set

`blend_us` and `commit_us` are observed 2026-12-31, the rest is inferred.

| run | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | ceil(commit_to_flip_us / R) |
|---|---|---|---|---|---|
| 1 | 142434 | 160605 | 18171 | 160410 | 10 |
| 2 | 142114 | 148523 | 6409 | 148351 | 9 |
| 3 | 141476 | 150579 | 9103 | 150395 | 10 |
| control | - | 16353 | - | 16228 | 1 |

## Control: the same scene on two planes

One run over `--source master`, without `--precompose`, both layers on planes (59 and 149), nothing blended
(observed 2026-12-31). [`control-summary.txt`](presented-extra-ok3572-c-2026-12-31/control-summary.txt), from the
summary tool with `--control`; steady frames:

| metric | n | median | p95 | min | max |
|---|---|---|---|---|---|
| commit_us | 299 | 121 | 154 | 102 | 178 |
| commit_to_flip_us | 299 | 13103 | 13241 | 12822 | 13955 |
| flip_seq_diff | 299 | 1 | 1 | 1 | 1 |

`dropped=0` and `missed_vblanks=0` (observed 2026-12-31). Against the two pinned A73 control runs (commit 91 us, commit
start to flip 14070 us): the commit call is 30 us longer and commit start to flip is 967 us shorter (inferred). The
time from the previous flip to the commit start is 3563 us here and 2595.5 us there (inferred). One unpinned run does
not separate the core's effect from run-to-run variation. The core of this run is not measured.

## The sampled set

The first set had a shell loop reading clocks, temperatures and the harness's CPU about once a second (132 samples in
143 s). [`sampled-summary.txt`](presented-extra-ok3572-c-2026-12-31/sampled-summary.txt):

| metric | median of medians | min | max |
|---|---|---|---|
| blend_us | 141743 | 141721 | 141749 |
| commit_minus_blend_us | 200 | 198 | 201 |
| commit_to_flip_us | 145452 | 145450 | 145455 |

- Steady frames: 784 took 9 periods and 113 took 10; `missed_vblanks` was 2422, 2421 and 2421; none was dropped
  (observed 2026-12-31).
- The 10-period frames had `blend_us` from 145062 to 147117, and in run 1 they recur every 7 frames for long stretches
  (observed 2026-12-31). Seven frames last about as long as one sampler cycle, and the frames are gone without the
  sampler, so the sampler caused them (inferred). How it slows the blend is not measured.
- During the composed runs the harness was on cpu6 in every sample; in the control run the four samples show cpu3,
  cpu1, cpu0 and cpu1, all A53 (observed 2026-12-31). The sampled control
  ([`sampled-control-summary.txt`](presented-extra-ok3572-c-2026-12-31/sampled-control-summary.txt)) had a median
  commit of 137 us and commit start to flip of 12900 us, all at 1 period (observed 2026-12-31).

## Picture

The NanoKVM on the HDMI output, during the 600-frame run. No keyboard or mouse input was sent. The first two captures of
the run (about 14 s and 35 s in) still showed the Weston desktop that had been on screen before, so they are not kept.
The next three show the harness's scene (observed 2026-12-31):

| File | Captured, UTC | Base bar, left edge x | Bar in the rectangle, left edge x (screen) | Frame index n |
| --- | --- | --- | --- | --- |
| [`still-call3.jpg`](presented-extra-ok3572-c-2026-12-31/still-call3.jpg) | 19:44:12 | 720 | 1200 | 90 |
| [`still-call4.jpg`](presented-extra-ok3572-c-2026-12-31/still-call4.jpg) | 19:44:19 | 1816 | 1367 | 227 |
| [`still-call5.jpg`](presented-extra-ok3572-c-2026-12-31/still-call5.jpg) | 19:44:19 | 1023 | 605 | 364 |

![The composed frame: blue screen, centred red rectangle, one white bar in each](presented-extra-ok3572-c-2026-12-31/still-call5.jpg)

- What is drawn (read from source): a blue 1920x1080 base, an opaque red 960x540 rectangle at (480, 270), and in each
  of the two layers a 32 px white bar at `n * 8 mod (width - 31)`, `n` counted from 0.
- What the stills show: exactly that. A dark blue screen, a red rectangle from x 480 to 1440 and y 270 to 810, a
  full-height white bar on the blue, hidden where the rectangle covers it, and a second bar inside the rectangle only.
  No tearing, seam or leftover bar is visible. The white reads as a light grey and the colours look a little duller than
  the source values; why is not measured.
- In each still both bar positions give the same `n` (inferred), so the rectangle and the base belong to one frame.
- Those frames flipped 13.50 s, 34.05 s and 54.60 s after submission 1 of
  [`still-run.log`](presented-extra-ok3572-c-2026-12-31/still-run.log) (inferred), each within 2 s of the
  first, second and third capture calls (19:43:31, 19:43:52, 19:44:12; observed 2026-12-31). So a capture returned the screen as of two calls earlier (inferred).
- The stills are three frames. They do not show that every frame was correct.

## Conditions

| Condition | Sampled set | Quiet set | Tag |
| --- | --- | --- | --- |
| Start to end, UTC | 19:40:46 to 19:43:09 | 19:45:50 to 19:48:10 | observed 2026-12-31 |
| Governor, all policies | `schedutil` | `schedutil` | observed 2026-12-31 |
| Clock before, kHz (policy0 / 4 / 6) | 2112000 / 1608000 / 1200000 | 1800000 / 1608000 / 1200000 | observed 2026-12-31 |
| Clock during | policy6 at 2208000 in 127 of 132 samples, else 1200000 | policy6 at 2208000 in all 3 readings | observed 2026-12-31 |
| Clock after, kHz (policy0 / 4 / 6) | 1800000 / 1608000 / 1200000 | 2112000 / 1608000 / 1200000 | observed 2026-12-31 |
| Temperature before, five zones | 37.9 to 39.8 °C | 38.8 to 41.6 °C | observed 2026-12-31 |
| Temperature during | 37.9 to 43.5 °C | 40.7 to 44.4 °C (readings) | observed 2026-12-31 |
| Temperature after, five zones | 39.8 to 42.5 °C | 39.8 to 42.5 °C | observed 2026-12-31 |

Everything is in [`conditions.txt`](presented-extra-ok3572-c-2026-12-31/conditions.txt). The clock and temperature
during the still run are not measured.

## End state

- Before: `weston`, `weston-keyboard` and `weston-desktop-shell` ran; `HDMI-A-1` and `DSI-1` enabled; all three
  governors `schedutil` (observed 2026-12-31).
- `display-guard.sh` stopped and restored Weston three times, each with `DISPLAY-GUARD restored init.d/S49weston active`
  (observed 2026-12-31).
- At 19:48:30 UTC all three Weston processes ran again, both connectors were enabled, the governors read `schedutil` and
  the module list read as before (observed 2026-12-31).
- The temporary directories are removed, `/tmp` lists what it listed before the session, and no harness or driver
  process was left (observed 2026-12-31).
- Nothing was installed, no module was loaded, and there was no reboot and no boot, udev or seat setting changed.

## VERDICT lines, observed 2026-12-31

```text
sampled-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2422 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sampled-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2421 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sampled-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2421 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sampled-control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
still-run: VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4784 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels)
unpinned-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2385 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
unpinned-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2385 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
unpinned-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2385 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## Not measured

- An unpinned composed run that the scheduler places on an A53; here every reading found it on cpu6.
- The core of the harness between the readings of the quiet set, and in the quiet control.
- The DSI output, and the picture over the whole run.

## Raw files

In [`presented-extra-ok3572-c-2026-12-31/`](presented-extra-ok3572-c-2026-12-31/): the quiet set
(`unpinned-run<N>.log`, `-metrics.txt`, `unpinned-summary.txt`, `control-run1.log`, `control-summary.txt`), the sampled
set (`sampled-*`), `still-run.log` with the three stills, and `conditions.txt`.
