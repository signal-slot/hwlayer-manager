# Presented composed frames on the OK3572-C (RK3572), CPU blend inside a real commit, observed 2026-12-31

What a frame costs when the engine's CPU blend is really presented: `drm-harness --precompose --frame-records rotate`
through a kernel lease of the primary plane only, on one Cortex-A73 core and on one Cortex-A53 core of the Forlinx
OK3572-C. Plan #505, item `present-ok3572`.

**A CPU blend is not hardware composition.** This page is non-milestone timing evidence and never counts toward M1, M2
or M3.

Tags: **observed 2026-12-31** (seen in this session), **inferred** (computed or concluded from tagged figures),
**read from source**, **not measured**. Board identifiers are left out.

## Result in short

| | A73 (cpu6) | A53 (cpu0) | Tag |
| --- | --- | --- | --- |
| Composed runs | 5 of 5 PASS, 300 of 300 frames composed in each | 5 of 5 PASS, 300 of 300 frames composed in each | observed 2026-12-31 |
| Blend in a presented frame | 141.699 ms | 147.800 ms | inferred, median of run medians |
| Commit call without the blend | 0.199 ms | 0.257 ms | inferred, a subtraction |
| Commit start to flip | 145.436 ms | 162.930 ms | inferred, a subtraction of two observed times |
| Refresh periods from flip to flip | 9 (1494 of 1495 frames), 10 (1 frame) | 10 (all 1495 frames) | inferred, differences of observed sequence numbers |
| Dropped frames | 0 | 0 | observed 2026-12-31 |
| Presented blend / bench `blend`, 960x540 opaque | 1.022 | 1.024 | inferred |

- The blend is nearly the whole commit call. A composed frame of this scene is shown every 150.0 ms (A73) or 166.7 ms
  (A53), against every 16.7 ms for the same scene on two planes (inferred from the sequence differences).
- The A53 blend is only 6.1 ms longer than the A73 one, but it costs a whole extra refresh period. The commit starts
  3.7 ms after the previous flip on the A53 and 4.6 ms on the A73, so its call returns about 151.8 ms and 146.5 ms after
  that flip. The ninth period ends at 150.0 ms (inferred).
- Today's `DrmBlender` blends in place in the mapped buffer. This is the baseline a shadow buffer would have to beat; a
  presented frame through a shadow is not measured, because `DrmBlender` has none.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `2a5b52387041` (tip of `main`) | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1`, equal on host and board | observed 2026-12-31 |
| Scripts on the board | `display-guard.sh`, `precompose-board-conditions.sh`, `precompose-bench-board-run.sh`, sha256 equal on host and board; the driver is printed in `conditions.txt` | observed 2026-12-31 |
| Board | factory Buildroot image, Linux 6.12.58; cpu0 to cpu5 are Cortex-A53 (CPU part 0xd03), cpu6 and cpu7 Cortex-A73 (0xd09) | observed 2026-12-31 |
| Output | `HDMI-A-1`, CRTC 94, 1920x1080, `refresh_mhz=60000`, `selected=yes` in every run. `DSI-1` (1024x600) is listed over `--source master` with `selected=no` | observed 2026-12-31 |
| Refresh period R | 16666 us, `floor(1000000000 / refresh_mhz)` | inferred |
| Lease | connector 230, CRTC 94, primary plane 59, no overlay (`lease_check leased_planes=59`) | observed 2026-12-31 |
| Scene | 1920x1080 base, 960x540 opaque overlay, 518400 covered pixels per frame | observed 2026-12-31 |
| Flip clock | `flip_clock=monotonic`, a flip time for every frame; the driver counts vertical blanks | observed 2026-12-31 |
| Picture | not measured, no KVM was leased | not measured |

Commands, all under `taskset -c 6` (`a73`, `control`) or `taskset -c 0` (`a53`), one at a time:

```sh
# composed, 5 runs per core
drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
# control, 2 runs on cpu6
drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
# bench reference, 3 runs per core, through precompose-bench-board-run.sh
drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

Order: `a73` composed, control, `a73` bench, `a53` composed, `a53` bench (observed 2026-12-31). Every run exited 0 with
an empty stderr (observed 2026-12-31). Before the session, a smoke test of 5 frames per source and 5 bench iterations
ran with Weston stopped; it is in no figure here.

## Composed runs, all frames

The `STAT` lines of `scripts/compose-latch-metrics.py --refresh-us 16666`, unchanged, in us (`flip_seq_diff` in refresh
periods). They include submission 1, which sets the mode and is the `max` of `commit_minus_blend_us` in every run.
`blend_us` and the flip sequence numbers are observed 2026-12-31; the differences are inferred.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| a73-run1 | blend_us | 300 | 300 | 141704 | 142236 | 143242 |
| a73-run1 | commit_minus_blend_us | 300 | 300 | 198 | 272 | 18134 |
| a73-run1 | commit_to_flip_us | 300 | 300 | 145441.5 | 145517 | 158053 |
| a73-run1 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| a73-run2 | blend_us | 300 | 300 | 141683 | 142466 | 145173 |
| a73-run2 | commit_minus_blend_us | 300 | 300 | 201 | 270 | 15647 |
| a73-run2 | commit_to_flip_us | 300 | 300 | 145430 | 145513 | 161994 |
| a73-run2 | flip_seq_diff | 299 | 300 | 9 | 9 | 10 |
| a73-run3 | blend_us | 300 | 300 | 141560 | 142210 | 144624 |
| a73-run3 | commit_minus_blend_us | 300 | 300 | 199 | 270 | 15891 |
| a73-run3 | commit_to_flip_us | 300 | 300 | 145441 | 145517 | 156218 |
| a73-run3 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| a73-run4 | blend_us | 300 | 300 | 141699 | 142271 | 144514 |
| a73-run4 | commit_minus_blend_us | 300 | 300 | 199 | 265 | 16209 |
| a73-run4 | commit_to_flip_us | 300 | 300 | 145426 | 145513 | 156170 |
| a73-run4 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| a73-run5 | blend_us | 300 | 300 | 141703.5 | 142340 | 144935 |
| a73-run5 | commit_minus_blend_us | 300 | 300 | 196 | 266 | 15358 |
| a73-run5 | commit_to_flip_us | 300 | 300 | 145436 | 145510 | 156281 |
| a73-run5 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| a53-run1 | blend_us | 300 | 300 | 147828 | 148451 | 151051 |
| a53-run1 | commit_minus_blend_us | 300 | 300 | 256 | 332 | 7555 |
| a53-run1 | commit_to_flip_us | 300 | 300 | 162940 | 163038 | 163099 |
| a53-run1 | flip_seq_diff | 299 | 300 | 10 | 10 | 10 |
| a53-run2 | blend_us | 300 | 300 | 147789 | 148398 | 151078 |
| a53-run2 | commit_minus_blend_us | 300 | 300 | 256 | 337 | 8723 |
| a53-run2 | commit_to_flip_us | 300 | 300 | 162935.5 | 163010 | 163058 |
| a53-run2 | flip_seq_diff | 299 | 300 | 10 | 10 | 10 |
| a53-run3 | blend_us | 300 | 300 | 147900 | 148528 | 151305 |
| a53-run3 | commit_minus_blend_us | 300 | 300 | 257 | 333 | 9050 |
| a53-run3 | commit_to_flip_us | 300 | 300 | 162930 | 163025 | 163057 |
| a53-run3 | flip_seq_diff | 299 | 300 | 10 | 10 | 10 |
| a53-run4 | blend_us | 300 | 300 | 147606.5 | 148236 | 150828 |
| a53-run4 | commit_minus_blend_us | 300 | 300 | 260 | 343 | 10519 |
| a53-run4 | commit_to_flip_us | 300 | 300 | 162921.5 | 163014 | 163057 |
| a53-run4 | flip_seq_diff | 299 | 300 | 10 | 10 | 10 |
| a53-run5 | blend_us | 300 | 300 | 147799.5 | 148486 | 151512 |
| a53-run5 | commit_minus_blend_us | 300 | 300 | 260 | 334 | 9548 |
| a53-run5 | commit_to_flip_us | 300 | 300 | 162926.5 | 163017 | 163050 |
| a53-run5 | flip_seq_diff | 299 | 300 | 10 | 10 | 10 |

`commit_minus_blend_us` includes printing the `compose` record (read from source).

## Steady state, without submission 1

Per-run medians over submissions 2 to 300, then the median, minimum and maximum of these medians, in us
(`flip_seq_diff` in periods). The values of each frame in the logs are observed 2026-12-31; the medians, minima, maxima
and subtractions here are inferred. `after_us` is
`commit_to_flip_us - commit_us`, the wait from the return of the commit call to the flip. `draw_us` is the time from the
previous flip to the start of this commit call: the wake-up and drawing of the client.

| set | figure | per-run medians | median | min | max |
|---|---|---|---|---|---|
| a73 | blend_us | 141705, 141683, 141560, 141699, 141704 | 141699 | 141560 | 141705 |
| a73 | commit_us | 141926, 141912, 141793, 141920, 141905 | 141912 | 141793 | 141926 |
| a73 | commit_minus_blend_us | 198, 201, 199, 199, 196 | 199 | 196 | 201 |
| a73 | commit_to_flip_us | 145441, 145430, 145441, 145426, 145436 | 145436 | 145426 | 145441 |
| a73 | after_us | 3507, 3503, 3637, 3503, 3505 | 3505 | 3503 | 3637 |
| a73 | draw_us | 4558, 4572, 4560, 4577, 4563 | 4563 | 4558 | 4577 |
| a73 | flip_seq_diff | 9, 9, 9, 9, 9 | 9 | 9 | 9 |
| a53 | blend_us | 147829, 147789, 147900, 147610, 147800 | 147800 | 147610 | 147900 |
| a53 | commit_us | 148087, 148042, 148165, 147886, 148070 | 148070 | 147886 | 148165 |
| a53 | commit_minus_blend_us | 256, 256, 257, 260, 260 | 257 | 256 | 260 |
| a53 | commit_to_flip_us | 162940, 162936, 162930, 162922, 162927 | 162930 | 162922 | 162940 |
| a53 | after_us | 14838, 14781, 14755, 15045, 14830 | 14830 | 14755 | 15045 |
| a53 | draw_us | 3727, 3729, 3736, 3745, 3739 | 3736 | 3727 | 3745 |
| a53 | flip_seq_diff | 10, 10, 10, 10, 10 | 10 | 10 | 10 |
| control | commit_us | 91, 91 | 91 | 91 | 91 |
| control | commit_to_flip_us | 14059, 14081 | 14070 | 14059 | 14081 |
| control | after_us | 13967, 13992 | 13979.5 | 13967 | 13992 |
| control | draw_us | 2607, 2584 | 2595.5 | 2584 | 2607 |
| control | flip_seq_diff | 1, 1 | 1 | 1 | 1 |

- One frame differs from its run: `a73-run2`, submission 22. Its blend took 145.173 ms (observed 2026-12-31) and its
  commit began 4.665 ms after the previous flip, so the call returned about 0.04 ms after the ninth period had ended. The
  frame flipped one period later than the others, with `commit_to_flip_us` 161994 (inferred). Nothing was dropped.
- `commit_to_flip_us` is quantised by the refresh: `draw_us` plus `commit_to_flip_us` is 9 or 10 whole periods, so it is
  not the blend time plus a constant (inferred).

## First frame (modeset)

Submission 1 of each run, in us. The commit call includes the modeset. Its flip time is 0.07 to 0.22 ms before the
return of the call (inferred). `blend_us` and `commit_us` are observed 2026-12-31, the rest is inferred.

| log | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us | ceil(commit_to_flip_us / R) |
|---|---|---|---|---|---|
| a73-run1 | 140104 | 158238 | 18134 | 158053 | 10 |
| a73-run2 | 140620 | 156267 | 15647 | 156087 | 10 |
| a73-run3 | 140504 | 156395 | 15891 | 156218 | 10 |
| a73-run4 | 140147 | 156356 | 16209 | 156170 | 10 |
| a73-run5 | 141081 | 156439 | 15358 | 156281 | 10 |
| a53-run1 | 146885 | 154440 | 7555 | 154241 | 10 |
| a53-run2 | 146751 | 155474 | 8723 | 155258 | 10 |
| a53-run3 | 147006 | 156056 | 9050 | 155848 | 10 |
| a53-run4 | 146375 | 156894 | 10519 | 156672 | 10 |
| a53-run5 | 147321 | 156869 | 9548 | 156661 | 10 |
| control-run1 | - | 4794 | - | 4723 | 1 |
| control-run2 | - | 5104 | - | 5037 | 1 |

## Refresh periods and late frames

Submissions 2 to 300. `presented`, `dropped`, `latch_timeouts` and `missed_vblanks` are from `rotate_result`, over the
whole run. These four counts are observed 2026-12-31; the sequence differences and the `ceil` column are inferred.

| log | flip_seq_diff: frames | ceil(commit_to_flip_us / R): frames | presented | dropped | latch_timeouts | missed_vblanks |
|---|---|---|---|---|---|---|
| a73-run1 | 9: 299 | 9: 299 | 300 | 0 | 0 | 2384 |
| a73-run2 | 9: 298, 10: 1 | 9: 298, 10: 1 | 300 | 0 | 0 | 2385 |
| a73-run3 | 9: 299 | 9: 299 | 300 | 0 | 0 | 2384 |
| a73-run4 | 9: 299 | 9: 299 | 300 | 0 | 0 | 2384 |
| a73-run5 | 9: 299 | 9: 299 | 300 | 0 | 0 | 2384 |
| a53-run1 | 10: 299 | 10: 299 | 300 | 0 | 0 | 2682 |
| a53-run2 | 10: 299 | 10: 299 | 300 | 0 | 0 | 2682 |
| a53-run3 | 10: 299 | 10: 299 | 300 | 0 | 0 | 2682 |
| a53-run4 | 10: 299 | 10: 299 | 300 | 0 | 0 | 2682 |
| a53-run5 | 10: 299 | 10: 299 | 300 | 0 | 0 | 2682 |
| control-run1 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| control-run2 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |

`missed_vblanks` counts refresh periods without a new frame, not dropped frames, and leaves out the interval after the
first frame (read from source): 298 intervals with 8 or 9 repeats give 2384 or 2682, and one 10-period interval gives
2385 (inferred). Every composed frame is late against one period per frame; none was dropped.

## Control: the same scene on two planes

Over `--source master`, without `--precompose`, the planner put both layers on planes 59 and 149 (observed 2026-12-31).
Nothing was blended; the figures are in the tables above. The median commit call was 91 us, and all 598 frames after the
first of their run followed the previous one by one refresh period (inferred).

## Presented blend against the bench

`960x540-opaque` lines of the bench in the same session, same core, Weston stopped, 100 iterations per run
(`performance` governor, as in the presented runs; observed 2026-12-31, the medians over runs are inferred):

| set | path | ns_median per run | median ms | ns_min over runs | ns_max over runs |
|---|---|---|---|---|---|
| a73 | blend | 138674366, 139032785, 138682750 | 138.683 | 138530573 | 142324182 |
| a73 | blend+sync | 140503961, 140817171, 140519597 | 140.520 | 140357929 | 144499863 |
| a73 | shadow-frame-refresh | 4485738, 4305820, 4326906 | 4.327 | 4289611 | 4998119 |
| a73 | shadow-frame-blend | 72070514, 72090514, 72135938 | 72.091 | 71969721 | 74780282 |
| a73 | shadow-frame-copy | 711129, 692463, 702213 | 0.702 | 678338 | 853089 |
| a73 | shadow-frame | 77266130, 77100505, 77176307 | 77.176 | 77009796 | 80064399 |
| a53 | blend | 144301749, 145154005, 144403600 | 144.404 | 144170707 | 148073694 |
| a53 | blend+sync | 145162298, 145972262, 145272772 | 145.273 | 144993880 | 149087910 |
| a53 | shadow-frame-refresh | 16357827, 16224576, 16031187 | 16.225 | 15985603 | 17441209 |
| a53 | shadow-frame-blend | 72932818, 72974652, 72946638 | 72.947 | 72817929 | 75900465 |
| a53 | shadow-frame-copy | 1218509, 1207009, 1240341 | 1.219 | 1173134 | 1388594 |
| a53 | shadow-frame | 90518695, 90410944, 90225875 | 90.411 | 90080332 | 93459757 |

| set | presented blend ms | bench path | bench ms | ratio | difference ms | tag |
|---|---|---|---|---|---|---|
| a73 | 141.699 | blend | 138.683 | 1.0217 | +3.016 | inferred |
| a73 | 141.699 | blend+sync | 140.520 | 1.0084 | +1.179 | inferred |
| a73 | 141.699 | shadow-frame | 77.176 | 1.8360 | +64.523 | inferred |
| a53 | 147.800 | blend | 144.404 | 1.0235 | +3.396 | inferred |
| a53 | 147.800 | blend+sync | 145.273 | 1.0174 | +2.527 | inferred |
| a53 | 147.800 | shadow-frame | 90.411 | 1.6348 | +57.389 | inferred |

- The presented blend agrees with the bench's in-place blend for the same 518400 pixels within 2.4 %, and with
  `blend+sync` within 1.8 % (inferred). The presented figure is always the longer one. It includes mapping and unmapping
  the buffers (read from source); how much of the difference that explains is not measured.
- The `shadow-frame` rows compare a presented in-place blend with a bench of refresh, blend and copy that was never
  presented. They do not say what a presented shadow frame would cost.

## Conditions

| Condition | `a73` set and control | `a73` bench | `a53` set | `a53` bench | Tag |
| --- | --- | --- | --- | --- | --- |
| Start to end, UTC | 02:41:14 to 02:45:10 | 02:45:11 to 02:50:10 | 02:50:10 to 02:54:20 | 02:54:21 to 02:59:36 | observed 2026-12-31 |
| Governor before | `schedutil` | `schedutil` | `schedutil` | `schedutil` | observed 2026-12-31 |
| Governor during, pinned core's policy only | `performance` | `performance` | `performance` | `performance` | observed 2026-12-31 |
| Clock before, kHz (`scaling_cur_freq`) | 1200000 | 1200000 | 2016000 | 1800000 | observed 2026-12-31 |
| Clock during, kHz, one sample per second | 2208000 in all 234 | 2208000 in all 297 | 2112000 in all 249 | 2112000 in all 313 | observed 2026-12-31 |
| Clock after, kHz, before (sets) or after (benches) the governor restore | 2208000 | 2208000 | 2112000 | 1800000 | observed 2026-12-31 |
| Temperature before, five zones | 37.9 to 39.8 °C | 39.8 to 42.5 °C | 40.7 to 43.5 °C | 39.8 to 41.6 °C | observed 2026-12-31 |
| Temperature during, five zones | 37.9 to 44.4 °C | 39.8 to 44.4 °C | 39.8 to 44.4 °C | 39.8 to 43.5 °C | observed 2026-12-31 |
| Temperature after, five zones | 39.8 to 42.5 °C | 40.7 to 43.5 °C | 39.8 to 43.5 °C | 39.8 to 43.5 °C | observed 2026-12-31 |
| Governor restore | `RESTORE schedutil ok` | `RESTORE schedutil ok` | `RESTORE schedutil ok` | `RESTORE schedutil ok` | observed 2026-12-31 |

Everything is in [`conditions.txt`](presented-compose-ok3572-c-2026-12-31/conditions.txt).

## End state

- Display clients before: `weston`, `weston-keyboard` and `weston-desktop-shell`, started by `/etc/init.d/S49weston`.
  `display-guard.sh` stopped Weston through that script for the smoke test and again for the session, and started it
  again after each: `DISPLAY-GUARD restored init.d/S49weston active` (observed 2026-12-31).
- At 03:00:13 UTC all three processes ran again, and `HDMI-A-1` and `DSI-1` were enabled as before (observed 2026-12-31).
- All three governors read back `schedutil` (observed 2026-12-31).
- The temporary directory is removed, and no harness, driver or sampler process was left (observed 2026-12-31).
- Nothing was installed, no module was loaded, and there was no reboot and no boot, udev or seat setting changed.
  `/tmp` and the module list read as before (observed 2026-12-31).

## VERDICT lines, observed 2026-12-31

```text
a73-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a73-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2385 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a73-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a73-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a73-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a53-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a53-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a53-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a53-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## Not measured

- The picture on the screen.
- A presented frame through a shadow buffer, or with a heap source.
- The split of the blend into mapping and blending, and of `commit_minus_blend_us` into printing and the backend commit.
- Cores other than cpu0 and cpu6, an unpinned run, and the `schedutil` governor.
- Other sizes and pixel formats, and the DSI output.

## Raw files

In [`presented-compose-ok3572-c-2026-12-31/`](presented-compose-ok3572-c-2026-12-31/): `<set>-run<N>.log` and `<set>-run<N>-metrics.txt` (composed), `control-run<N>.log`,
`bench-<set>-run<N>.log`,
`summary-<set>.md` and `summary-control.md` (output of `presented-compose-summary.py --refresh-us 16666`, with `--control`
for the control) and `conditions.txt`.
