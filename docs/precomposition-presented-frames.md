# What a presented composed frame costs on six boards

Written 2027-01-01 for plan #505, item `summary-page`. Host only: no board was run for this page. It summarises the
`presented-compose` pages of 2026-12-31, in which the engine's CPU blend was really presented, and the two bench pages
that closed a gap at the same time. The runs and analyses added afterwards are in
[Follow-up runs and analyses](#follow-up-runs-and-analyses); the sections before it use the first sets only unless they
say otherwise.

**This is a CPU blend, not hardware composition. It is non-milestone portability and timing evidence and never counts
toward M1, M2 or M3.** The page decides nothing about a shadow buffer.

Tags: **observed 2026-12-31** (on the linked page), **inferred** (every ratio, difference, subtraction and conclusion),
**read from source**, **not measured**. A median here is the median of the run medians unless the text says otherwise.

## Result in short

- All six boards compose and present the frame, and no frame was dropped (observed 2026-12-31).
- The usual (median) composed frame takes **7 to 11 refresh periods**, against 1 for the same scene uncomposed on the
  five boards that have a control (inferred). Single frames go from 6 to 14 in the first sets, and from 5 to 16 with the
  follow-up sets. The blend is nearly the whole commit call.
- The blend inside a presented frame is close to the bench's blend for the same pixels and **always the longer one**:
  by 1.1 to 6.6 % (inferred). The cause is not measured.
- These runs give sums and upper bounds for the open terms of the latch budget, and none of the terms alone (inferred).
- New one-frame bench figures at 960x540 `opaque` with a heap overlay: 43.1 ms on the STM32MP257F-DK and 16.5 ms on the
  reTerminal (observed 2026-12-31), against a period of 16.667 ms. Nothing was presented in those runs.

## The runs

`drm-harness --precompose --frame-records --frames 300 rotate`, 5 runs per set, pinned to one core. Each frame blends a
960x540 opaque overlay (518400 covered pixels) in place into the mapped 1920x1080 base buffer, which is scanned out at
60 Hz; the period is 16.667 ms. The SL1680 has two such sets, over DRM master and over a lease; its row takes
both together, as its page does.

**The boards ran under different governors.** Two ran as found, three were pinned to `performance`, and the Pi 5 has
both. Compare rows with that in mind.

## Table over the boards

Steady state: submission 1, the modeset frame, is left out and has its own table. Times in ms.

| Board, core | Governor | Blend | Commit without the blend | Commit to flip | `flip_seq_diff`: frames | Above the row's usual count / dropped | `missed_vblanks`, all runs | Bench `blend`, same pixels | Presented / bench |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Raspberry Pi 5](observed/presented-compose-rpi5-2026-12-31.md), A76 | `ondemand` (as found) | 101.276 | 0.030 | 116.284 | 7: 1495 | 0 / 0 | 8940 | 98.123 | 1.032 |
| [Raspberry Pi 5](observed/presented-compose-rpi5-2026-12-31.md), A76 | `performance` | 99.747 | 0.028 | 116.367 | 7: 1495 | 0 / 0 | 8940 | 98.109 | 1.017 |
| [NanoPC-T6](observed/presented-compose-nanopc-t6-2026-12-31.md), A76 | `performance` | 138.408 | 0.094 | 147.376 | 6: 44, 7: 2, 8: 151, **9: 665**, 10: 323, 11: 310 | 633 / 0 | 12579 | 129.880 | 1.066 |
| [NanoPC-T6](observed/presented-compose-nanopc-t6-2026-12-31.md), A55 | `performance` | 112.591 | 0.156 | 126.793 | 8: 1495 | 0 / 0 | 10430 | 108.942 | 1.033 |
| [OK3572-C](observed/presented-compose-ok3572-c-2026-12-31.md), A73 | `performance` | 141.699 | 0.199 | 145.436 | 9: 1494, 10: 1 | 1 / 0 | 11921 | 138.683 | 1.022 |
| [OK3572-C](observed/presented-compose-ok3572-c-2026-12-31.md), A53 | `performance` | 147.800 | 0.257 | 162.930 | 10: 1495 | 0 / 0 | 13410 | 144.404 | 1.024 |
| [SL1680](observed/presented-compose-sl1680-2026-12-31.md), A73, 10 runs | `schedutil` (as found) | 117.277 | 0.181 | 128.824 | 8: 2990 | 0 / 0 | 20860 | 116.003 | 1.011 |
| [STM32MP257F-DK](observed/presented-compose-stm32mp257f-dk-2026-12-31.md), A35 | `performance` | 167.443 | 0.271 | 177.980 | 11: 1467, 12: 20, 13: 6, 14: 2 | 28 / 0 | 14938 | 161.382 | 1.038 |
| [reTerminal CM4](observed/presented-compose-reterminal-2026-12-31.md), A72 | `ondemand` (as found) | 115.817 | 0.199 | 127.822 | 8: 1494, 9: 1 | 1 / 0 | 10431 | 111.185 | 1.042 |

Tags by column: blend, dropped frames and the bench's run medians are observed 2026-12-31. The commit without the blend,
commit to flip, the frame counts, the sums over runs and the ratio are inferred.

How to read it:

- **The commit without the blend is an upper figure**: it includes printing the `compose` record (read from source).
- **Compare boards by blend time and `flip_seq_diff`, not by commit to flip.** A flip happens only at a refresh, so
  commit to flip is tied to the refresh and to where in the period the commit starts (inferred). The flip time
  also means different things per driver, which alone is worth about 0.7 ms; see
  [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §1 and §3.
- **`flip_seq_diff` is the distance from the previous flip to this one**, in refresh periods. No board has a hardware
  frame counter behind it: on the Pi 5, the reTerminal and the STM32MP257F-DK the kernel works it out from time, on the
  other three it counts handled interrupts (read from source, same page §4).
- **`missed_vblanks` counts repeated refreshes, not dropped frames** (read from source). It leaves out the interval
  after the first frame. The pages give it per run; the table has the sum over the runs, as in Table 7 of the summary
  file in each raw directory.
- Against one frame per refresh, every composed frame is late. "Above the row's usual count" means more periods than
  the count most frames of that row have (inferred).

### First frame (modeset), submission 1

Lowest and highest of the runs of a row, in ms. Blend and commit call are observed 2026-12-31, the rest is inferred.
This frame has no `flip_seq_diff`, so the last column is `ceil(commit to flip / R)` with the pages' R = 16666 us.

| Board, core, governor | Blend | Commit call, blend included | Commit to flip | Periods |
| --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76, `ondemand` | 98.616 to 98.682 | 101.288 to 114.565 | 101.921 to 115.182 | 7 |
| Raspberry Pi 5, A76, `performance` | 98.292 to 100.215 | 104.417 to 114.813 | 105.049 to 115.441 | 7 |
| NanoPC-T6, A76, `performance` | 82.892 to 153.468 | 94.602 to 158.514 | 94.549 to 158.380 | 6, 9 or 10 |
| NanoPC-T6, A55, `performance` | 112.604 to 112.937 | 123.504 to 124.846 | 123.407 to 124.761 | 8 |
| OK3572-C, A73, `performance` | 140.104 to 141.081 | 156.267 to 158.238 | 156.087 to 158.053 | 10 |
| OK3572-C, A53, `performance` | 146.375 to 147.321 | 154.440 to 156.894 | 154.241 to 156.672 | 10 |
| SL1680, A73, `schedutil` | 117.418 to 118.267 | 118.147 to 124.737 | 117.997 to 124.594 | 8 |
| STM32MP257F-DK, A35, `performance` | 163.114 to 167.053 | 168.296 to 179.559 | 168.761 to 180.016 | 11 |
| reTerminal CM4, A72, `ondemand` | 111.613 to 113.460 | 114.352 to 126.799 | 112.915 to 125.335 | 7 or 8 |

### Control: the same scene uncomposed

Two runs per board, steady state, in ms. The commit call is observed 2026-12-31, commit to flip inferred. Each of the
598 steady frames per board has `flip_seq_diff` 1.

| Board, core, governor | Commit call | Commit to flip |
| --- | --- | --- |
| Raspberry Pi 5, A76, `ondemand` | 0.026 | 16.833 |
| NanoPC-T6, A76, `performance` | 0.031 | 15.698 |
| OK3572-C, A73, `performance` | 0.091 | 14.070 |
| STM32MP257F-DK, A35, `performance` | 0.110 | 14.165 |
| reTerminal CM4, A72, `ondemand` | 0.110 | 15.135 |
| SL1680 | not possible: the engine refuses the scene with `NoPlane` (observed 2026-12-31) | not measured |

On the Pi 5 commit to flip is just over one period although the flips are one period apart, because the flip time lies
after the point where the harness sees the flip (inferred).

## Does the presented blend agree with the bench?

Same pixels, core, governor and session; the bench is its `blend` path, 960x540 `opaque`. Run medians are observed
2026-12-31, differences and ratios inferred. "Close" below means within a few per cent; on no board do the two ranges
of run medians overlap.

| Board, core, governor | Presented, run medians ms | Bench, run medians ms | Difference ms | Ratio | Answer |
| --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76, `ondemand` | 101.236 to 101.281 | 98.122 to 98.127 | +3.2 | 1.032 | close, 3.2 % longer |
| Raspberry Pi 5, A76, `performance` | 99.741 to 99.747 | 98.102 to 98.115 | +1.6 | 1.017 | close, 1.7 % longer |
| NanoPC-T6, A76, `performance` | 137.287 to 141.211 | 129.797 to 133.393 | +8.5 | 1.066 | the weakest agreement, 6.6 % longer; see below |
| NanoPC-T6, A55, `performance` | 112.476 to 112.778 | 108.885 to 109.254 | +3.6 | 1.033 | close, 3.3 % longer |
| OK3572-C, A73, `performance` | 141.560 to 141.705 | 138.674 to 139.033 | +3.0 | 1.022 | close, 2.2 % longer |
| OK3572-C, A53, `performance` | 147.610 to 147.900 | 144.302 to 145.154 | +3.4 | 1.024 | close, 2.4 % longer |
| SL1680, A73, `schedutil` | 117.265 to 117.285 | 115.992 to 116.008 | +1.27 | 1.011 | closest, 1.1 % longer |
| STM32MP257F-DK, A35, `performance` | 167.376 to 167.460 | 161.361 to 161.511 | +6.1 | 1.038 | close, 3.8 % longer; see below |
| reTerminal CM4, A72, `ondemand` | 114.158 to 115.839 | 111.178 to 111.188 | +4.6 | 1.042 | close, 4.2 % longer |

- **One known difference in the work:** `blend_us` maps and unmaps the dumb buffers in every frame, the bench maps them
  once, outside its timer (read from source). The measured cost of mapping is large enough for the difference on the
  SL1680 and the NanoPC-T6 A55, too small on the Raspberry Pi 5 under `performance`, the NanoPC-T6 A76 and both
  OK3572-C cores, and not compared on the other rows
  ([`presented-blend-vs-bench-source.md`](presented-blend-vs-bench-source.md), inferred). Whether mapping is the cause
  is **not measured**.
- **NanoPC-T6, A76:** single blends vary widely, from 81.9 to 170.2 ms presented and from 81.7 to 168.0 ms in the bench
  (the bench range is observed 2026-12-31, the presented one a statistic of the records, inferred). The ratio of two
  medians is less certain there. The cause of the spread is not measured.
- **STM32MP257F-DK:** the bench itself differs between two sessions of the same day. Its other page has 165.374 ms for
  `blend+sync` at this size ([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md), one run),
  against 161.350 ms in the presented session. So part of the 6.1 ms may be a difference between sessions (inferred).

## How many refresh periods from commit to flip?

For every steady composed frame in these logs `ceil(commit to flip / R)` equals `flip_seq_diff`, so one number answers
both "from commit to flip" and "from flip to flip" (inferred). The last column is 16.667 ms minus the median
`return_to_flip` of the next section. It says how long after the preceding refresh's flip time the commit call returned,
so a frame must become shorter by **more** than this to flip one period earlier; the latch window comes on top and is
not measured (inferred).

| Board, core, governor | Periods, commit to flip | New frames per second | Commit returned after the preceding flip time by, ms |
| --- | --- | --- | --- |
| Raspberry Pi 5, A76, `ondemand` | 7 | 8.6 | 1.77 |
| Raspberry Pi 5, A76, `performance` | 7 | 8.6 | 0.09 |
| NanoPC-T6, A76, `performance` | 9 by median, 6 to 11 | 6.7 at 9 periods | 5.2 (varies with the frame) |
| NanoPC-T6, A55, `performance` | 8 | 7.5 | 2.6 |
| OK3572-C, A73, `performance` | 9, one frame 10 | 6.7 | 13.2 |
| OK3572-C, A53, `performance` | 10 | 6.0 | 1.8 |
| SL1680, A73, `schedutil` | 8 | 7.5 | 5.3 |
| STM32MP257F-DK, A35, `performance` | 11, 28 frames 12 to 14 | 5.5 | 6.4 |
| reTerminal CM4, A72, `ondemand` | 8, one frame 9 | 7.5 | 4.9 |

(All inferred.) The number of periods follows from three things: the harness waits for the previous flip, then redraws
the buffers, then commits, and the blend runs inside the commit (read from source). Two cores of the OK3572-C show the
step: its A53 blend is 6.1 ms longer than its A73 blend and costs one whole period more (inferred).

On the SL1680 the flip time proves only that the kernel's vertical blank thread ran after the commit, not that the
picture changed there (inferred from source, flip-time page §7).

## Latch-budget terms these figures would fill

The budget is [`precomposition-latch-budget.md`](precomposition-latch-budget.md) §2:
`t_blend <= T - g - max(d, r) - e - m_pre - m_post - c`. The values come from
`python3 -I scripts/presented-frame-terms.py --refresh-us 16666.667 LOG...`, run once per board, core and configuration
([its README](../scripts/presented-frame-terms-README.md)). The outputs are in
[`precomposition-presented-frames/`](precomposition-presented-frames/) and linked per row. No bench log and no failed
control was passed.

Medians of the per-log medians, in us; "smallest" is the smallest `min` of the logs. All values are inferred from
records observed 2026-12-31. The script leaves out submissions 1 and 2 and the board pages only submission 1, so
a median can differ slightly from the first table (17 us for the blend on the T6 A76, at most 3 us elsewhere).

| Composed: board, core, governor (output) | `flip_to_commit` | `blend` | `commit_rest` | `return_to_flip` | `return_to_flip`, smallest | `flip_to_seen` | `flip_to_seen` >= 0 in every frame | Frames with more periods than predicted |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Raspberry Pi 5, A76, `ondemand`](precomposition-presented-frames/terms-rpi5-a76-ondemand.md) | 378 | 101278.5 | 30 | 14901 | 11134 | -656 | no | 7 of 1490 |
| [Raspberry Pi 5, A76, `performance`](precomposition-presented-frames/terms-rpi5-a76-performance.md) | 296 | 99746.5 | 28 | 16575 | 11141 | -657 | no | 167 of 1490 |
| [NanoPC-T6, A76, `performance`](precomposition-presented-frames/terms-nanopc-t6-a76-performance.md) | 2741 | 138425 | 94 | 11470 | 33 | 107 | yes | 215 of 1490 |
| [NanoPC-T6, A55, `performance`](precomposition-presented-frames/terms-nanopc-t6-a55-performance.md) | 6532 | 112591 | 155.5 | 14034.5 | 4038 | 41 | yes | 0 of 1490 |
| [OK3572-C, A73, `performance`](precomposition-presented-frames/terms-ok3572-c-a73-performance.md) | 4563 | 141699.5 | 199 | 3506.5 | 292 | 37 | yes | 0 of 1490 |
| [OK3572-C, A53, `performance`](precomposition-presented-frames/terms-ok3572-c-a53-performance.md) | 3736 | 147801.5 | 256.5 | 14830 | 11092 | 35 | yes | 0 of 1490 |
| [SL1680, A73, `schedutil`, DRM master](precomposition-presented-frames/terms-sl1680-a73-master-schedutil.md) | 4509.5 | 117277.5 | 180 | 11340.5 | 9800 | 33 | yes | 0 of 1490 |
| [SL1680, A73, `schedutil`, lease](precomposition-presented-frames/terms-sl1680-a73-lease-schedutil.md) | 4498 | 117274 | 183 | 11363 | 9723 | 33 | yes | 0 of 1490 |
| [STM32MP257F-DK, A35, `performance`](precomposition-presented-frames/terms-stm32mp257f-dk-a35-performance.md) | 5357 | 167442.5 | 270.5 | 10242.5 | 1111 | -575 | no | 0 of 1490 |
| [reTerminal CM4, A72, `ondemand`](precomposition-presented-frames/terms-reterminal-a72-ondemand.md) | 5507.5 | 115817 | 199.5 | 11798.5 | 2758 | -622 | no | 0 of 1490 |

| Control, uncomposed: board, core, governor (output) | `flip_to_commit` | `blend` | `commit_rest` (whole commit call) | `return_to_flip` | `return_to_flip`, smallest | `flip_to_seen` | `flip_to_seen` >= 0 in every frame | Frames with more periods than predicted |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Raspberry Pi 5, A76, `ondemand`](precomposition-presented-frames/terms-rpi5-a76-control-ondemand.md) | -167 | none | 26 | 16807 | 16005 | -654.5 | no | 0 of 596 |
| [NanoPC-T6, A76, `performance`](precomposition-presented-frames/terms-nanopc-t6-a76-control-performance.md) | 967.2 | none | 31 | 15666.5 | 15152 | 100.2 | yes | 0 of 596 |
| [OK3572-C, A73, `performance`](precomposition-presented-frames/terms-ok3572-c-a73-control-performance.md) | 2595.5 | none | 91 | 13979.2 | 13682 | 38 | yes | 0 of 596 |
| [STM32MP257F-DK, A35, `performance`](precomposition-presented-frames/terms-stm32mp257f-dk-a35-control-performance.md) | 2501.5 | none | 110 | 14048.8 | 2197 | -575 | no | 0 of 596 |
| [reTerminal CM4, A72, `ondemand`](precomposition-presented-frames/terms-reterminal-a72-control-ondemand.md) | 1530.5 | none | 109.5 | 15033 | 12665 | -627 | no | 0 of 596 |

What each value holds, and what it cannot separate (contents read from source in the script's README, bounds inferred):

| Value | Budget terms in it | What it gives | What it cannot separate |
| --- | --- | --- | --- |
| `flip_to_commit` | `d`, `p`, part of `e` | Upper bound per frame for `p` plus that part of `e`, **only where `flip_to_seen` >= 0**: NanoPC-T6, OK3572-C and SL1680 | `d`, `p`, `e` and the harness's printing. `p` is this harness's drawing, which redraws the whole base only when composing; it is no real producer's time |
| `blend` | `m_pre`, `t_blend`, `m_post` | Upper bound for `t_blend` in a presented frame | Mapping from blending |
| `commit_rest` | the rest of `e`, the part of `c` inside the commit call | Upper bound for that sum | `e`, `c` and printing the `compose` record |
| `return_to_flip` | the rest of `c` (kernel work after the return), `g`, waiting | The **smallest** value, not the median, is an upper bound for `g` plus that kernel work, against the flip time and only for the commit times that occurred | `c`, `g`, the wait, and where the driver puts the flip time |
| `flip_to_seen` | `d`, minus how far the flip time lies after the event | `d` from the flip time on the NanoPC-T6, the OK3572-C and the SL1680, understated by the delay before the clock was read | `d` from the position of the time stamp |
| more periods than predicted | none | Shows that something outside `flip_to_commit` and the commit call moved the flip | The cause |

- **`flip_to_seen` is negative by median on the reTerminal (-0.62 ms), the Raspberry Pi 5 (-0.66 ms) and the
  STM32MP257F-DK (-0.58 ms)** (inferred). Their drivers stamp the end of the vertical blank, so the harness sees the flip
  before the time it carries (read from source, flip-time page §1). The bounds that need `flip_to_seen` >= 0 do not
  apply there: none for `d`, and none for `p` plus part of `e`. The Pi 5 and the STM32MP257F-DK have a few positive
  frames; that does not change this.
- **The `return_to_flip` bounds are loose except on two cores.** Only the NanoPC-T6 A76 (33 us) and the OK3572-C A73
  (292 us) had a commit return that close to its flip (inferred).
- **33 us must not be read as the latch window of the NanoPC-T6.** 215 of its 1490 A76 frames took a period more than
  predicted, and the largest `return_to_flip` is 16905 us, more than one period (both in the output). So some frames
  missed a refresh although the commit had returned up to about 0.24 ms before it (inferred). The cause is not
  measured.
- On the Pi 5, 174 frames also took a period more than predicted: 7 under `ondemand`, 167 under `performance`. This fits a
  latch that lies before the stamped time (inferred); the exact cut-off is not measured.
- **Still without a value of their own:** `g`, `d`, `p`, `e`, `c`, `m_pre` and `m_post`.

## New one-frame bench figures

The one-frame path refreshes a heap shadow from the mapped base, blends into it and copies the rectangle back (read
from source). These pages fill the gap for two boards. **They are bench figures: nothing was committed or shown. A
presented frame through a shadow buffer is not measured on any board**, because `DrmBlender` has none, and this page
decides nothing about one.

960x540 overlay, 5 runs per set. "Paced" means `--gap-us 16667`, a sleep before each iteration; it is not locked to a
display. Cells are the median of the run medians / the largest single iteration, in ms (observed 2026-12-31). "Left" is
16.667 ms minus the median, and "fits" is by median / by largest iteration (both inferred). Source `mapped` is
`shadow-frame`, `heap` is `shadow-frame-heapsrc` and `copysrc` is `shadow-frame-copysrc`.

**[STM32MP257F-DK](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)**, A35, `performance`, Weston running, 30
iterations per run:

| Kind | Source | Back to back | Left | Fits | Paced | Left, paced | Fits, paced |
| --- | --- | --- | --- | --- | --- | --- | --- |
| opaque | mapped | 110.895 / 124.800 | -94.2 | no / no | 111.130 / 130.722 | -94.5 | no / no |
| opaque | heap | 43.148 / 47.933 | -26.5 | no / no | 43.388 / 44.669 | -26.7 | no / no |
| opaque | copysrc | 61.795 / 68.608 | -45.1 | no / no | 61.566 / 67.068 | -44.9 | no / no |
| premul100 | mapped | 115.948 / 126.333 | -99.3 | no / no | 116.244 / 127.808 | -99.6 | no / no |
| premul100 | heap | 44.729 / 49.698 | -28.1 | no / no | 44.943 / 49.310 | -28.3 | no / no |
| premul100 | copysrc | 63.275 / 67.990 | -46.6 | no / no | 63.351 / 69.010 | -46.7 | no / no |
| premul25 | mapped | 96.308 / 117.634 | -79.6 | no / no | 96.452 / 121.100 | -79.8 | no / no |
| premul25 | heap | 28.846 / 30.426 | -12.2 | no / no | 28.742 / 32.968 | -12.1 | no / no |
| premul25 | copysrc | 47.152 / 49.238 | -30.5 | no / no | 47.149 / 51.980 | -30.5 | no / no |

**[reTerminal CM4](observed/precompose-bench-reterminal-2026-12-31.md)**, A72, `ondemand`, 70 iterations per run:

| Kind | Source | Back to back | Left | Fits | Paced | Left, paced | Fits, paced |
| --- | --- | --- | --- | --- | --- | --- | --- |
| opaque | mapped | 86.509 / 88.436 | -69.8 | no / no | 86.612 / 103.844 | -69.9 | no / no |
| opaque | heap | 16.494 / 19.081 | +0.2 | yes / no | 16.558 / 18.872 | +0.1 | yes / no |
| opaque | copysrc | 20.684 / 23.184 | -4.0 | no / no | 20.706 / 23.514 | -4.0 | no / no |
| premul100 | mapped | 92.852 / 95.102 | -76.2 | no / no | 93.002 / 94.959 | -76.3 | no / no |
| premul100 | heap | 18.424 / 19.830 | -1.8 | no / no | 18.362 / 20.680 | -1.7 | no / no |
| premul100 | copysrc | 22.927 / 25.591 | -6.3 | no / no | 22.536 / 25.096 | -5.9 | no / no |
| premul25 | mapped | 37.206 / 39.963 | -20.5 | no / no | 37.082 / 39.385 | -20.4 | no / no |
| premul25 | heap | 9.665 / 12.615 | +7.0 | yes / yes | 9.664 / 12.081 | +7.0 | yes / yes |
| premul25 | copysrc | 14.007 / 21.955 | +2.7 | yes / no | 13.919 / 16.342 | +2.7 | yes / yes |

- **STM32MP257F-DK:** no one-frame path fits at 960x540, back to back or paced (inferred).
- **reTerminal:** with a heap overlay `opaque` fits by median with 0.2 ms left back to back and 0.1 ms paced, and misses
  by its largest iteration. `premul25` fits with a heap overlay, and with `copysrc` by median (inferred).
- A full-screen 1920x1080 overlay fits with no one-frame path on either board (inferred, on the linked pages).
- "Left" has to hold every other term of the budget, so a positive value does not say that a frame can be presented in
  time (inferred).

## Follow-up runs and analyses

Added by plan #505, item `summary-extras`. Host only. The figures are those of the linked pages; their steady-state
medians and period counts were recomputed from the committed raw logs with `compose-latch-metrics.py` and
`presented-compose-summary.py` and agree (2027-01-01).

### Follow-up sets beside the first sets

Steady state, submission 1 left out, medians of the run medians (one run: its median), times in ms as precise as the
linked page gives them. Blend is observed on the page's date; the other figures are inferred or, for the sequence
differences, as tagged on the page.

| Board, core | Set | Governor | Runs | Blend | Commit without the blend | Commit to flip | `flip_seq_diff`: frames |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | [first](observed/presented-compose-rpi5-2026-12-31.md) | `ondemand` | 5 | 101.276 | 0.030 | 116.284 | 7: 1495 |
| | [first](observed/presented-compose-rpi5-2026-12-31.md) | `performance` | 5 | 99.747 | 0.028 | 116.367 | 7: 1495 |
| | [follow-up](observed/presented-extra-rpi5-2026-12-31.md) | `performance` | 2 | 99.730 | 0.029 | 116.366 | 7: 598 |
| NanoPC-T6, A76 | [first](observed/presented-compose-nanopc-t6-2026-12-31.md) | `performance` | 5 | 138.408 | 0.094 | 147.376 | 6: 44, 7: 2, 8: 151, 9: 665, 10: 323, 11: 310 |
| | [follow-up](observed/presented-extra-nanopc-t6-2027-01-01.md) | `ondemand` | 3 | 138.3 | 0.100 | 147.2 | 5: 19, 6: 3, 7: 1, 8: 305, 9: 179, 10: 216, 11: 174 |
| OK3572-C, A73 | [first](observed/presented-compose-ok3572-c-2026-12-31.md) | `performance` | 5 | 141.699 | 0.199 | 145.436 | 9: 1494, 10: 1 |
| OK3572-C, A53 | [first](observed/presented-compose-ok3572-c-2026-12-31.md) | `performance` | 5 | 147.800 | 0.257 | 162.930 | 10: 1495 |
| OK3572-C, unpinned (A73 at the one reading of each run) | [follow-up](observed/presented-extra-ok3572-c-2026-12-31.md) | `schedutil` | 3 | 141.742 | 0.198 | 145.423 | 9: 894, 10: 3 |
| SL1680, A73 | [first](observed/presented-compose-sl1680-2026-12-31.md), master and lease | `schedutil` | 10 | 117.277 | 0.181 | 128.824 | 8: 2990 |
| | [follow-up](observed/presented-extra-sl1680-2026-12-31.md), lease | `performance` | 5 | 117.266 | 0.185 | 128.835 | 8: 1495 |
| STM32MP257F-DK, A35 | [first](observed/presented-compose-stm32mp257f-dk-2026-12-31.md) | `performance` | 5 | 167.443 | 0.271 | 177.980 | 11: 1467, 12: 20, 13: 6, 14: 2 |
| | [follow-up](observed/presented-extra-stm32mp257f-dk-2027-01-01.md) | `schedutil` | 5 | 167.669 | 0.273 | 177.970 | 11: 1479, 12: 11, 13: 3, 14: 1, 16: 1 |
| | [follow-up](observed/presented-extra-stm32mp257f-dk-2027-01-01.md), same session | `performance` | 2 | 167.594 | 0.272 | 177.9825 | 11: 591, 12: 5, 13: 2 |
| reTerminal CM4, A72 | [first](observed/presented-compose-reterminal-2026-12-31.md) | `ondemand` | 5 | 115.817 | 0.199 | 127.822 | 8: 1494, 9: 1 |
| | [follow-up](observed/presented-extra-reterminal-2027-01-01.md) | `performance` | 5 | 114.966 | 0.238 | 127.797 | 8: 1495 |
| | [follow-up](observed/presented-extra-reterminal-2027-01-01.md), same session | `ondemand` | 1 | 113.225 | 0.216 | 127.819 | 8: 299 |

The follow-up controls, uncomposed, with the whole commit call:

| Board, core | Governor | Runs | Commit call | Commit to flip | `flip_seq_diff`: frames |
| --- | --- | --- | --- | --- | --- |
| [Raspberry Pi 5, A76](observed/presented-extra-rpi5-2026-12-31.md) | `performance` | 3 | 0.016 | 16.907 | 1: 897 |
| [NanoPC-T6, A55](observed/presented-extra-nanopc-t6-2027-01-01.md) (the first control ran on the A76) | `performance` | 2 | 0.054 | 12.0 | 1: 598 |
| [OK3572-C, core not measured](observed/presented-extra-ok3572-c-2026-12-31.md) | `schedutil` | 1 | 0.121 | 13.103 | 1: 299 |
| [STM32MP257F-DK, A35](observed/presented-extra-stm32mp257f-dk-2027-01-01.md) | `schedutil` | 1 | 0.128 | 13.449 | 1: 299 |
| [reTerminal CM4, A72](observed/presented-extra-reterminal-2027-01-01.md) | `performance` | 2 | 0.1055 | 15.1195 | 1: 598 |

- **No follow-up set changes a board's median number of periods** (inferred). On the NanoPC-T6 A76 under `ondemand` the
  most frequent count of the three runs is 8, against a median of 9. Commit to flip of the controls says where
  in the period the commit fell, so it is not a speed figure.
- **Governor:** no effect on the usual frame is visible on the Pi 5, the NanoPC-T6 A76, the SL1680, the STM32MP257F-DK
  or the reTerminal beyond what the table shows, except the Pi 5's 1.5 ms shorter blend under `performance` than under
  `ondemand` in the first sets (inferred). The sets are different sessions except where marked, and on the STM32MP257F-DK
  and the reTerminal the clock samples read the maximum under the scaling governor too, so this says nothing about a
  lower clock. The OK3572-C set also differs in core pinning.
- The NanoPC-T6 follow-up has two more `ondemand` runs of 1200 frames, not in the table, with median blends of 137.1
  and 138.9 ms (inferred).
- Left out, as their pages say: the OK3572-C `sampled-*` set, which its state sampler disturbed, and the Pi 5
  `card-stdout-*` first pass, which wrote its output straight to the SD card.

### The second NanoPC-T6

**Agreement of the presented frame is not measured.** [This unit](observed/presented-compose-nanopc-t6-2-2026-12-31.md)
had no connected display output, so every harness run was refused before its first commit (observed 2026-12-31). It adds
no row above and does not confirm the first unit's presented figures. Only its bench, which presents nothing, can be
compared: the 960x540 `opaque` `blend` takes 1.04 times (A76) and 1.03 times (A55) the first unit's time (inferred),
with another kernel, a lower temperature and no sink scanning out.

### Pictures

A picture is a KVM still of single frames; it says nothing about the other frames or about timing.

| Board | Composed picture | Page |
| --- | --- | --- |
| Raspberry Pi 5 | yes, the expected scene (observed 2026-12-31) | [follow-up](observed/presented-extra-rpi5-2026-12-31.md) |
| NanoPC-T6, first unit | **not measured**: the capture did not show the scene | [follow-up](observed/presented-extra-nanopc-t6-2027-01-01.md) |
| NanoPC-T6, second unit | not measured: nothing presented | [second unit](observed/presented-compose-nanopc-t6-2-2026-12-31.md) |
| OK3572-C | yes, the expected scene (observed 2026-12-31) | [follow-up](observed/presented-extra-ok3572-c-2026-12-31.md) |
| SL1680 | yes, the expected scene (observed 2026-12-31) | [follow-up](observed/presented-extra-sl1680-2026-12-31.md) |
| STM32MP257F-DK | yes, one still (observed 2026-12-31) | [first](observed/presented-compose-stm32mp257f-dk-2026-12-31.md) |
| reTerminal CM4 | yes, one still (observed 2026-12-31) | [first](observed/presented-compose-reterminal-2026-12-31.md) |

### The blend difference

`blend_us` of a presented frame includes mapping and unmapping both dumb buffers in every frame; the bench's `blend`
maps them once before its timer. Neither covers a sync call, a background clear or record printing (read from source,
[`presented-blend-vs-bench-source.md`](presented-blend-vs-bench-source.md)). The mapping cost measured on the map and
direct bench pages is large enough for the difference only on the SL1680 and the NanoPC-T6 A55, and "large enough" does
not show that it is the cause (inferred, same page). Two follow-up sets ran their own bench under `performance`: on the
SL1680 the presented blend is 1.011 times the bench's, 1.26 ms longer (1.27 ms under `schedutil`), and on the reTerminal
1.034 times, 3.8 ms longer (ratio 1.042 under `ondemand`) (inferred, their follow-up pages). The split of `blend_us`
into mapping and blending is not measured.

### Late frames

In the first sets, where a set has frames with more periods than its usual count, the longer part is mostly the blend:
616 of 633 on the NanoPC-T6 A76 and 27 of 28 on the STM32MP257F-DK, plus one frame each on the OK3572-C A73 and the
reTerminal; why the blend was longer is not measured
([`presented-frame-late-frames.md`](presented-frame-late-frames.md), inferred). Separately, some frames take one period
more than the commit's return time predicts, having returned at most 0.26 ms before the predicted boundary (Pi 5: 56 us;
T6 A76: 257 us); where the cut-off really lies is not measured (same page, inferred). That page counts submission 2, so
its counts (217 such frames on the T6 A76, 7 and 167 on the Pi 5) differ slightly from those of the terms outputs above.
It does not cover the follow-up sets. Of those, the
[STM32MP257F-DK](observed/presented-extra-stm32mp257f-dk-2027-01-01.md) had 16 of 1495 late frames under `schedutil` and
7 of 598 under `performance`, each with a blend above its run's median, with no ssh login during the runs (observed
2027-01-01); the cause is not measured.

## Lines for files that other plans hold

Plans #490, #495 and #504 hold these files, so nothing was edited there. Proposed for later:

**[`precomposition-design.md`](precomposition-design.md) §9.5, list "Not measured, still":**

- "The one-frame path ... on the STM32MP257F-DK and the i.MX 8M Nano EVK": take out the STM32MP257F-DK and link its
  2026-12-31 bench page. The i.MX 8M Nano EVK stays.
- "A shadow path with the overlay in cacheable memory, and refresh of the shadow, on the board not run with them (the
  A35)": now measured there, same page. The second half of that item (governor as found against `performance`) stays.
- "A presented composed frame through the shadow ... on any board" stays. Add: "With today's in-place blend it is
  measured on six boards (observed 2026-12-31): usually 7 to 11 refresh periods per frame,
  [`precomposition-presented-frames.md`](precomposition-presented-frames.md)."
- The reTerminal CM4 gets its first bench figures in §9.1 and Table 9.1e, from its 2026-12-31 bench page.

**[`precomposition-latch-budget.md`](precomposition-latch-budget.md):**

- §3, rows `d`, `p`, `e`, `m` and `c`: link the budget table above as sums and bounds "inside a presented composed
  frame, inferred from records observed 2026-12-31". The terms alone stay not measured.
- §3, row `g`: stays not measured. The smallest `return_to_flip` is a bound against the flip time only.
- §4, first table, STM32MP257F-DK row: the scaled values (186.2, 92.2 and 23.2 ms) can be replaced by values timed at
  960x540 `opaque`: `blend+sync` 165.374 ms, `shadow` 92.786 ms and `heap` 23.593 ms (observed 2026-12-31, its bench
  page; the first and last are from one run).
- §4, one-frame and paced tables: add the two boards from the tables above. Both ran their two sets under one governor
  (`performance` and `ondemand`). The counts "seven boards" and "nine cores" change with them.
- §4, last paragraph, "only the A35 was not run with these paths": no longer true.
- §6 item 2, "the same frame presented, with its commit and latch": still not measured through a shadow; the in-place
  frame is presented, see this page. §6 items 5 to 7: link the budget table.

**[`docs/README.md`](README.md), index lines:**

```text
- [`precomposition-presented-frames.md`](precomposition-presented-frames.md): what a presented composed frame costs on six boards (CPU blend, observed 2026-12-31; not hardware composition).
- [`precomposition-presented-frames/`](precomposition-presented-frames/): outputs of `presented-frame-terms.py` for that page.
- [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md): what `flip_ns` and `flip_sequence` mean on the six presented-frame boards, read from source.
- [`presented-blend-vs-bench-source.md`](presented-blend-vs-bench-source.md): what the blend time of a presented frame and of the bench covers, read from source.
- [`presented-frame-late-frames.md`](presented-frame-late-frames.md): which presented composed frames took extra or fewer refresh periods, from the committed logs.
- [`observed/presented-compose-rpi5-2026-12-31.md`](observed/presented-compose-rpi5-2026-12-31.md), [`nanopc-t6`](observed/presented-compose-nanopc-t6-2026-12-31.md), [`ok3572-c`](observed/presented-compose-ok3572-c-2026-12-31.md), [`sl1680`](observed/presented-compose-sl1680-2026-12-31.md), [`stm32mp257f-dk`](observed/presented-compose-stm32mp257f-dk-2026-12-31.md), [`reterminal`](observed/presented-compose-reterminal-2026-12-31.md): presented composed frames, first sets.
- [`observed/presented-extra-rpi5-2026-12-31.md`](observed/presented-extra-rpi5-2026-12-31.md), [`nanopc-t6`](observed/presented-extra-nanopc-t6-2027-01-01.md), [`ok3572-c`](observed/presented-extra-ok3572-c-2026-12-31.md), [`sl1680`](observed/presented-extra-sl1680-2026-12-31.md), [`stm32mp257f-dk`](observed/presented-extra-stm32mp257f-dk-2027-01-01.md), [`reterminal`](observed/presented-extra-reterminal-2027-01-01.md): follow-up runs (other governors, controls, pictures).
- [`observed/presented-compose-nanopc-t6-2-2026-12-31.md`](observed/presented-compose-nanopc-t6-2-2026-12-31.md): second NanoPC-T6, no display connected, nothing presented; bench only.
```

**[`scripts/README.md`](../scripts/README.md), index lines:**

```text
- [`check-presented-compose-page`](check-presented-compose-page-README.md)
- [`presented-compose-summary`](presented-compose-summary-README.md)
- [`presented-frame-terms`](presented-frame-terms-README.md)
```

## Still not measured

- A presented frame through a shadow buffer, on any board.
- `g`, `d`, `p`, `e`, `c`, `m_pre` and `m_post` on their own; the split of `blend_us` into mapping and blending; the
  commit without printing the record.
- Why the presented blend is longer than the bench's; why the NanoPC-T6 A76 blend varies so much; the cause of most
  late frames.
- When each display really takes the new state. On the SL1680 and the STM32MP257F-DK the source does not say it either.
- Other overlay sizes, pixel formats, blend kinds and outputs in a presented frame.
- The same run on the Armadillo-X2, the Raspberry Pi 4, the Verdin AM62P and the i.MX 8M Nano EVK, and the one-frame
  bench path on the i.MX 8M Nano EVK.
- A presented frame on the second NanoPC-T6, and a picture of the composed frame on either unit.
- A presented frame at a clock below the maximum on the STM32MP257F-DK; composed runs on the NanoPC-T6 A55 under
  `ondemand`; an unpinned run that lands on an OK3572-C A53; the Raspberry Pi 5 under `ondemand` in the follow-up session.
- A presented frame under any other governor than those in the tables above.
