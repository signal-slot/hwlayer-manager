# What the blender modes should show on each board, written before the runs

Written 2027-01-01 for plan #506, item `modes-expectation`, before any frame was presented through a new mode. Host only:
no board was run. The `presented-modes-<board>` pages can be compared with the fixed figures here.

**A CPU blend is not hardware composition.** This is non-milestone evidence and never counts toward M1, M2 or M3. The
page recommends no default mode.

Tags: **observed DATE** (on the linked page, or the median of the run medians of its logs), **inferred** (every sum,
ratio, scaled value and prediction), **read from source**, **not measured**. Times are in ms.

## Result in short

All inferred.

- **Direct, opaque overlay: 1 period on every board**, against 5 to 11 in place. It is close on three cores, where the
  pessimistic end of the range gives 2: NanoPC-T6 A55, OK3572-C A73 and STM32MP257F-DK.
- **S3, premultiplied overlay: 1 period on the Raspberry Pi 5 and the NanoPC-T6 A76 only.** 2 on the OK3572-C A73, the
  SL1680, the reTerminal and the Raspberry Pi 4 (smaller overlay); 3 to 5 on the other four cores.
- **S1, premultiplied overlay: 3 to 8 periods**, 1 to 6 fewer than in place on the same core. It reaches 1 nowhere.
- **The least certain in-place row is the Armadillo-X2 with the premultiplied overlay**: 0.06 ms below the step from 8 to
  9 periods, so a mix of both is expected.

## What is drawn and timed

Read from source, [`scenarios.rs`](../tools/drm-harness/src/scenarios.rs), function `rotate`:

- Layer 0 covers the output, blue with a white bar 32 pixels wide. Layer 1 has half the width and half the height,
  centred, red with the same kind of bar. Both are XRGB8888, so **in this tree `rotate` draws an opaque overlay only**.
- For each frame it waits for the previous flip, redraws the whole base (with `--precompose`) and the bars, validates,
  then commits. The blend runs inside the commit call.
- The premultiplied overlay is work under review (item `harness-overlay`), not in this tree. Its branch draws ARGB8888 at
  half alpha with an opaque white bar. The bench kind `premul100` has alpha 0x80 on every pixel
  ([`precompose.rs`](../tools/drm-harness/src/precompose.rs)), so it is the closest one; the bar is not in it.
- The direct and shadow modes of `DrmBlender` are not in this tree either. The predictions assume that they do the work
  of the bench paths named below. If the merged code differs, for example in where the coverage map is read, compare with
  that in mind.

## Method

`periods = ceil((outside + blend) / R)`, at least 1.

- `R`: refresh period, 1000000 / `refresh_mhz`.
- `outside`: previous flip to commit start, plus the commit call without the blend. Per frame from the `frame_times` and
  `compose` records of the in-place runs, submission 1 left out; median per run, then median of the runs. It
  includes the redraw of the base and printing the record.
- `blend`, from bench medians at the same size:

| Set | Predicted blend | Other end of the range |
| --- | --- | --- |
| in place, opaque | the presented blend itself, `q` x `blend` | `blend` + `M` |
| in place, premultiplied | `q` x `blend` of `premul100` | `blend` + `M` |
| direct, opaque | `direct` + `M` | `q` x `direct` + `map` |
| S1, premultiplied | `shadow-frame` of `premul100` + `M` | `q` x `shadow-frame` + `map` |
| S3, premultiplied | `shadow-frame-copysrc` of `premul100` + `M` | `q` x `shadow-frame-copysrc` + `map` |

- `M` is the bench's `map-unmap`, `map` the same with a touch of every page. `DrmBlender` maps both buffers in each
  blend, the bench maps them outside its timer
  ([`presented-blend-vs-bench-source.md`](presented-blend-vs-bench-source.md), read from source).
- `q` is the presented in-place blend over the bench `blend` of the same session. Its cause is not measured. So it is
  used as the prediction only for the in-place path it was measured on, and as the pessimistic end elsewhere. That end
  counts mapping partly twice, on purpose.
- `blend` and not `blend+sync` is used for in place, because the harness binds dumb buffers, which get no sync call
  (same page). In the same-session logs the two differ by up to 3.2 % on the NanoPC-T6 A76 and 2.1 % on the OK3572-C, and
  by 0.1 % or less on the other boards (inferred).
- A flip needs the commit somewhat before the flip time. That cut-off is not measured. On vc4 and LTDC (Raspberry Pi 4
  and 5, reTerminal, STM32MP257F-DK) the time stamp is the end of the blank, so the cut-off is probably about 0.67 ms
  earlier ([`presented-frame-late-frames.md`](presented-frame-late-frames.md), inferred). It is **not** in the formula:
  take it off "until one more" on those boards. That page does not cover the Armadillo-X2.

## Inputs

### Where they come from

"Presented" gives `outside` and `q`. The same-session logs give `blend`, and for the Raspberry Pi 4 also S1; their
`premul100` lines are in the logs, not in the page's tables. "Direct and map" gives `direct`, `M` and `map`. "Shadow"
gives S1 and S3. For all but the STM32MP257F-DK and the reTerminal, the bench medians from "Direct and map" and "Shadow"
are also in [`drm-blender-shadow-options.md`](drm-blender-shadow-options.md) §11.7 to §11.10.

| Board, core | Presented | Same-session bench logs | Direct and map | Shadow |
| --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | [2026-12-31](observed/presented-compose-rpi5-2026-12-31.md) | [`bench-perf1.log`](observed/presented-compose-rpi5-2026-12-31/bench-perf1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-rpi5-2026-12-30.md) | [2026-12-30](observed/precompose-bench-copysrc-rpi5-2026-12-30.md) |
| NanoPC-T6, A76 | [2026-12-31](observed/presented-compose-nanopc-t6-2026-12-31.md) | [`bench-a76-run1.log`](observed/presented-compose-nanopc-t6-2026-12-31/bench-a76-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| NanoPC-T6, A55 | [2026-12-31](observed/presented-compose-nanopc-t6-2026-12-31.md) | [`bench-a55-run1.log`](observed/presented-compose-nanopc-t6-2026-12-31/bench-a55-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| OK3572-C, A73 | [2026-12-31](observed/presented-compose-ok3572-c-2026-12-31.md) | [`bench-a73-run1.log`](observed/presented-compose-ok3572-c-2026-12-31/bench-a73-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md) | [2026-12-30](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | [2026-12-31](observed/presented-compose-ok3572-c-2026-12-31.md) | [`bench-a53-run1.log`](observed/presented-compose-ok3572-c-2026-12-31/bench-a53-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md) | [2026-12-30](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| SL1680, A73 | [2026-12-31](observed/presented-compose-sl1680-2026-12-31.md) | [`bench-ref-run1.log`](observed/presented-compose-sl1680-2026-12-31/bench-ref-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-sl1680-2026-12-30.md) | [2026-12-31](observed/precompose-bench-copysrc-sl1680-2026-12-31.md) |
| STM32MP257F-DK, A35 | [2026-12-31](observed/presented-compose-stm32mp257f-dk-2026-12-31.md) | [`bench-run1.log`](observed/presented-compose-stm32mp257f-dk-2026-12-31/bench-run1.log) and the other two | [2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) | [2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) |
| reTerminal CM4, A72 | [2026-12-31](observed/presented-compose-reterminal-2026-12-31.md) | [`bench-ref-run1.log`](observed/presented-compose-reterminal-2026-12-31/bench-ref-run1.log) and the other two | [2026-12-31](observed/precompose-bench-reterminal-2026-12-31.md) | [2026-12-31](observed/precompose-bench-reterminal-2026-12-31.md) |
| Armadillo-X2, A53 | [2027-01-01](observed/presented-compose-armadillo-x2-2027-01-01.md) | [`bench-run1.log`](observed/presented-compose-armadillo-x2-2027-01-01/bench-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-armadillo-x2-2026-12-30.md) | [2026-12-31](observed/precompose-bench-copysrc-armadillo-x2-2026-12-31.md) |
| Raspberry Pi 4, A72 | [2027-01-01](observed/presented-compose-rpi4-2027-01-01.md) | [`bench-run1.log`](observed/presented-compose-rpi4-2027-01-01/bench-run1.log) and the other two | [2026-12-30](observed/precompose-bench-map-direct-rpi4-2026-12-30.md) | [2026-12-31](observed/precompose-bench-copysrc-rpi4-2026-12-31.md) |

The STM32MP257F-DK and the reTerminal have no separate map-direct or copied-source page; the one-frame page of each has
all the paths (its `g0` set, back to back).

Governor: `performance`, except the reTerminal (`ondemand`) and the SL1680 (`schedutil`), and the Raspberry Pi 4's two
bench pages (`ondemand`, clock at its maximum). The Armadillo-X2 ran unpinned. The planned runs pin `performance`. The
follow-up sets under `performance` of the [reTerminal](observed/presented-extra-reterminal-2027-01-01.md) and the
[SL1680](observed/presented-extra-sl1680-2026-12-31.md) have an `outside` of 5.77 and 4.68 ms, which changes no predicted
period (inferred).

### Blend figures

Observed on the dates in the table above, except `q` and the cells marked "scaled" (inferred). 960x540, or 540x540 on the
Raspberry Pi 4.

| Board, core | `blend`, opaque | `blend`, premul100 | `q` | `direct` | `M` | `map` | `shadow-frame`, premul100 | `shadow-frame-copysrc`, premul100 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 98.109 | 99.161 | 1.017 | 1.476 | 0.096 | 0.121 | 36.169 | 7.732 |
| NanoPC-T6, A76 | 129.880 | 137.019 | 1.066 | 1.890 | 0.645 | 0.673 | 44.870 | 10.397 |
| NanoPC-T6, A55 | 108.942 | 113.327 | 1.033 | 6.165 | 2.473 | 3.720 | 74.422 | 37.899 |
| OK3572-C, A73 | 138.683 | 145.265 | 1.022 | 10.066 | 0.637 | 1.664 | 83.517 | 20.680 |
| OK3572-C, A53 | 144.404 | 148.919 | 1.024 | 8.367 | 1.055 | 1.715 | 95.583 | 47.288 |
| SL1680, A73 | 116.003 | 121.924 | 1.011 | 9.893 | 0.095 | 1.299 | 82.098 | 21.318 |
| STM32MP257F-DK, A35 | 161.382 | 166.387 | 1.038 | 9.231 | 0.257 | 1.932 | 115.948 | 63.275 |
| reTerminal CM4, A72 | 111.185 | 116.667 | 1.042 | 2.867 | 0.146 | 1.157 | 92.852 | 22.927 |
| Armadillo-X2, A53 | 122.815 | 127.448 | 1.011 | 7.337 | 0.202 | 1.294 | 89.520 | 47.587 |
| Raspberry Pi 4, A72 | 60.357 | 62.966 | 1.026 | 1.515 (scaled) | 0.069 (scaled) | 0.546 (scaled) | 49.821 | 11.429 (scaled) |

**Raspberry Pi 4.** It presents 540x540 on 1080x1080. In place and S1 have same-size bench figures. `direct`, `M`, `map`
and S3 have none; they are the 960x540 on 1920x1080 figures times 0.5625, the ratio of both the overlay and the base
pixels. Where both sizes were timed, that scaling is 0.0 % (`blend`) and 0.9 % (`shadow-frame`, opaque) too low
(inferred).

### Time outside the blend, and the largest blend that still fits

Flip to commit start, commit rest and `outside` are inferred from records observed on the presented page's date; the
brackets hold the 5th and 95th percentile over the steady frames. The last two columns are `R - outside` and
`2R - outside` (inferred), without the cut-off.

| Board, core | R | Flip to commit start | Commit without the blend | `outside` | Largest blend for 1 period | Largest blend for 2 periods |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 16.667 | 0.297 | 0.028 | 0.34 (0.25 to 0.44) | 16.33 | 32.99 |
| NanoPC-T6, A76 | 16.667 | 2.741 | 0.094 | 2.84 (2.66 to 3.91) | 13.83 | 30.50 |
| NanoPC-T6, A55 | 16.667 | 6.533 | 0.156 | 6.68 (6.44 to 7.22) | 9.99 | 26.66 |
| OK3572-C, A73 | 16.667 | 4.564 | 0.199 | 4.77 (4.69 to 4.95) | 11.89 | 28.56 |
| OK3572-C, A53 | 16.667 | 3.737 | 0.257 | 4.01 (3.90 to 4.25) | 12.66 | 29.33 |
| SL1680, A73 | 16.667 | 4.507 | 0.181 | 4.69 (4.60 to 4.84) | 11.98 | 28.65 |
| STM32MP257F-DK, A35 | 16.667 | 5.357 | 0.271 | 5.65 (5.46 to 6.03) | 11.02 | 27.68 |
| reTerminal CM4, A72 | 16.667 | 5.508 | 0.199 | 5.71 (5.56 to 5.93) | 10.96 | 27.63 |
| Armadillo-X2, A53 | 16.667 | 4.265 | 0.188 | 4.46 (4.35 to 4.78) | 12.20 | 28.87 |
| Raspberry Pi 4, A72 | 16.648 | 7.139 | 0.197 | 7.34 (7.18 to 7.55) | 9.31 | 25.95 |

### Does the formula give the known frames?

Yes, for all ten cores (inferred). The observed count is the median, taken from flip timestamps.

| Board, core | Presented blend, opaque, in place | `outside` + blend | Periods by the formula | Periods between flips |
| --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 99.75 | 100.09 | 7 | 7 |
| NanoPC-T6, A76 | 138.41 | 141.24 | 9 | 9 |
| NanoPC-T6, A55 | 112.59 | 119.27 | 8 | 8 |
| OK3572-C, A73 | 141.70 | 146.47 | 9 | 9 |
| OK3572-C, A53 | 147.80 | 151.81 | 10 | 10 |
| SL1680, A73 | 117.28 | 121.96 | 8 | 8 |
| STM32MP257F-DK, A35 | 167.44 | 173.09 | 11 | 11 |
| reTerminal CM4, A72 | 115.82 | 121.52 | 8 | 8 |
| Armadillo-X2, A53 | 124.13 | 128.59 | 8 | 8 |
| Raspberry Pi 4, A72 | 61.94 | 69.28 | 5 | 5 |

This tests the formula with long blends only. That `outside` stays the same when the blend is short is an assumption.

## Predictions

Every figure in this table is **inferred**. "Periods" is the prediction for the median steady frame; "could be" lists what
the ends of the blend range give. "To one fewer" is how much shorter the frame must be to gain a period, "until one
more" how much longer it may get before it costs one. "Blend refuted outside" is the range widened by 3 %, and for the
NanoPC-T6 A76 by 10 % (30 % for direct), because its bench medians vary that much between runs.

| Board, core | Set | Predicted blend | Blend range | `outside` + blend | Periods | Could be | To one fewer | Until one more | Blend refuted outside |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | in place, opaque | 99.75 | 98.20 to 99.75 | 100.09 | **7** | 6 or 7 | 0.09 | 16.58 | 95.3 to 102.7 |
| Raspberry Pi 5, A76 | direct, opaque | 1.57 | 1.57 to 1.62 | 1.91 | **1** | 1 | - | 14.76 | 1.5 to 1.7 |
| Raspberry Pi 5, A76 | in place, premultiplied | 100.82 | 99.26 to 100.82 | 101.16 | **7** | 6 or 7 | 1.16 | 15.51 | 96.3 to 103.8 |
| Raspberry Pi 5, A76 | S1, premultiplied | 36.26 | 36.26 to 36.89 | 36.60 | **3** | 3 | 3.27 | 13.40 | 35.2 to 38.0 |
| Raspberry Pi 5, A76 | S3, premultiplied | 7.83 | 7.83 to 7.98 | 8.17 | **1** | 1 | - | 8.50 | 7.6 to 8.2 |
| NanoPC-T6, A76 | in place, opaque | 138.41 | 130.53 to 138.41 | 141.24 | **9** | 9 | 7.91 | 8.76 | 117.5 to 152.2 |
| NanoPC-T6, A76 | direct, opaque | 2.54 | 2.54 to 2.69 | 5.37 | **1** | 1 | - | 11.29 | 1.8 to 3.5 |
| NanoPC-T6, A76 | in place, premultiplied | 146.02 | 137.66 to 146.02 | 148.85 | **9** | 9 | 15.52 | 1.15 | 123.9 to 160.6 |
| NanoPC-T6, A76 | S1, premultiplied | 45.52 | 45.52 to 48.49 | 48.35 | **3** | 3 or 4 | 15.02 | 1.65 | 41.0 to 53.3 |
| NanoPC-T6, A76 | S3, premultiplied | 11.04 | 11.04 to 11.75 | 13.88 | **1** | 1 | - | 2.79 | 9.9 to 12.9 |
| NanoPC-T6, A55 | in place, opaque | 112.59 | 111.41 to 112.59 | 119.27 | **8** | 8 | 2.60 | 14.07 | 108.1 to 116.0 |
| NanoPC-T6, A55 | direct, opaque | 8.64 | 8.64 to 10.09 | 15.31 | **1** | 1 or 2 | - | 1.35 | 8.4 to 10.4 |
| NanoPC-T6, A55 | in place, premultiplied | 117.12 | 115.80 to 117.12 | 123.80 | **8** | 8 | 7.13 | 9.53 | 112.3 to 120.6 |
| NanoPC-T6, A55 | S1, premultiplied | 76.89 | 76.89 to 80.63 | 83.57 | **6** | 6 | 0.24 | 16.43 | 74.6 to 83.1 |
| NanoPC-T6, A55 | S3, premultiplied | 40.37 | 40.37 to 42.89 | 47.05 | **3** | 3 | 13.71 | 2.95 | 39.2 to 44.2 |
| OK3572-C, A73 | in place, opaque | 141.70 | 139.32 to 141.70 | 146.47 | **9** | 9 | 13.14 | 3.53 | 135.1 to 145.9 |
| OK3572-C, A73 | direct, opaque | 10.70 | 10.70 to 11.95 | 15.48 | **1** | 1 or 2 | - | 1.19 | 10.4 to 12.3 |
| OK3572-C, A73 | in place, premultiplied | 148.42 | 145.90 to 148.42 | 153.20 | **10** | 10 | 3.20 | 13.47 | 141.5 to 152.9 |
| OK3572-C, A73 | S1, premultiplied | 84.15 | 84.15 to 87.00 | 88.93 | **6** | 6 | 5.59 | 11.07 | 81.6 to 89.6 |
| OK3572-C, A73 | S3, premultiplied | 21.32 | 21.32 to 22.79 | 26.09 | **2** | 2 | 9.42 | 7.24 | 20.7 to 23.5 |
| OK3572-C, A53 | in place, opaque | 147.80 | 145.46 to 147.80 | 151.81 | **10** | 9 or 10 | 1.81 | 14.86 | 141.1 to 152.2 |
| OK3572-C, A53 | direct, opaque | 9.42 | 9.42 to 10.28 | 13.43 | **1** | 1 | - | 3.24 | 9.1 to 10.6 |
| OK3572-C, A53 | in place, premultiplied | 152.42 | 149.97 to 152.42 | 156.43 | **10** | 10 | 6.43 | 10.24 | 145.5 to 157.0 |
| OK3572-C, A53 | S1, premultiplied | 96.64 | 96.64 to 99.55 | 100.64 | **7** | 7 | 0.64 | 16.02 | 93.7 to 102.5 |
| OK3572-C, A53 | S3, premultiplied | 48.34 | 48.34 to 50.12 | 52.35 | **4** | 4 | 2.35 | 14.32 | 46.9 to 51.6 |
| SL1680, A73 | in place, opaque | 117.28 | 116.10 to 117.28 | 121.96 | **8** | 8 | 5.30 | 11.37 | 112.6 to 120.8 |
| SL1680, A73 | direct, opaque | 9.99 | 9.99 to 11.30 | 14.67 | **1** | 1 | - | 1.99 | 9.7 to 11.6 |
| SL1680, A73 | in place, premultiplied | 123.26 | 122.02 to 123.26 | 127.95 | **8** | 8 | 11.28 | 5.38 | 118.4 to 127.0 |
| SL1680, A73 | S1, premultiplied | 82.19 | 82.19 to 84.30 | 86.88 | **6** | 6 | 3.55 | 13.12 | 79.7 to 86.8 |
| SL1680, A73 | S3, premultiplied | 21.41 | 21.41 to 22.85 | 26.10 | **2** | 2 | 9.43 | 7.23 | 20.8 to 23.5 |
| STM32MP257F-DK, A35 | in place, opaque | 167.44 | 161.64 to 167.44 | 173.09 | **11** | 11 | 6.43 | 10.24 | 156.8 to 172.5 |
| STM32MP257F-DK, A35 | direct, opaque | 9.49 | 9.49 to 11.51 | 15.14 | **1** | 1 or 2 | - | 1.53 | 9.2 to 11.9 |
| STM32MP257F-DK, A35 | in place, premultiplied | 172.64 | 166.64 to 172.64 | 178.29 | **11** | 11 | 11.62 | 5.05 | 161.6 to 177.8 |
| STM32MP257F-DK, A35 | S1, premultiplied | 116.20 | 116.20 to 122.23 | 121.86 | **8** | 8 | 5.19 | 11.48 | 112.7 to 125.9 |
| STM32MP257F-DK, A35 | S3, premultiplied | 63.53 | 63.53 to 67.58 | 69.18 | **5** | 5 | 2.52 | 14.15 | 61.6 to 69.6 |
| reTerminal CM4, A72 | in place, opaque | 115.82 | 111.33 to 115.82 | 121.52 | **8** | 8 | 4.86 | 11.81 | 108.0 to 119.3 |
| reTerminal CM4, A72 | direct, opaque | 3.01 | 3.01 to 4.14 | 8.72 | **1** | 1 | - | 7.95 | 2.9 to 4.3 |
| reTerminal CM4, A72 | in place, premultiplied | 121.53 | 116.81 to 121.53 | 127.24 | **8** | 8 | 10.57 | 6.10 | 113.3 to 125.2 |
| reTerminal CM4, A72 | S1, premultiplied | 93.00 | 93.00 to 97.88 | 98.71 | **6** | 6 or 7 | 15.37 | 1.29 | 90.2 to 100.8 |
| reTerminal CM4, A72 | S3, premultiplied | 23.07 | 23.07 to 25.04 | 28.78 | **2** | 2 | 12.11 | 4.55 | 22.4 to 25.8 |
| Armadillo-X2, A53 | in place, opaque | 124.13 | 123.02 to 124.13 | 128.59 | **8** | 8 | 11.93 | 4.74 | 119.3 to 127.9 |
| Armadillo-X2, A53 | direct, opaque | 7.54 | 7.54 to 8.71 | 12.00 | **1** | 1 | - | 4.66 | 7.3 to 9.0 |
| Armadillo-X2, A53 | in place, premultiplied | 128.81 | 127.65 to 128.81 | 133.28 | **8** | 8 or 9 | 16.61 | 0.06 | 123.8 to 132.7 |
| Armadillo-X2, A53 | S1, premultiplied | 89.72 | 89.72 to 91.77 | 94.19 | **6** | 6 | 10.85 | 5.81 | 87.0 to 94.5 |
| Armadillo-X2, A53 | S3, premultiplied | 47.79 | 47.79 to 49.39 | 52.25 | **4** | 4 | 2.25 | 14.41 | 46.4 to 50.9 |
| Raspberry Pi 4, A72 | in place, opaque | 61.94 | 60.43 to 61.94 | 69.28 | **5** | 5 | 2.69 | 13.95 | 58.6 to 63.8 |
| Raspberry Pi 4, A72 | direct, opaque | 1.58 (scaled) | 1.58 to 2.10 | 8.93 | **1** | 1 | - | 7.72 | 1.5 to 2.2 |
| Raspberry Pi 4, A72 | in place, premultiplied | 64.62 | 63.04 to 64.62 | 71.96 | **5** | 5 | 5.37 | 11.28 | 61.1 to 66.6 |
| Raspberry Pi 4, A72 | S1, premultiplied | 49.89 | 49.89 to 51.68 | 57.23 | **4** | 4 | 7.29 | 9.36 | 48.4 to 53.2 |
| Raspberry Pi 4, A72 | S3, premultiplied | 11.50 (scaled) | 11.50 to 12.28 | 18.84 | **2** | 2 | 2.19 | 14.45 | 11.2 to 12.6 |

## The close ones

All inferred.

- **Direct on the NanoPC-T6 A55, the OK3572-C A73 and the STM32MP257F-DK:** 1.35, 1.19 and 1.53 ms left, and the
  pessimistic end exceeds the period by 0.10, 0.06 and 0.49 ms. On the STM32MP257F-DK the probable cut-off takes another
  0.67 ms. A share of frames at 2 periods would be no surprise on these three.
- **Direct on the SL1680:** 1.99 ms left, and 0.68 ms at the pessimistic end.
- **In place, premultiplied, Armadillo-X2:** 133.28 of 133.33 ms. Either count may be the median.
- **In place, opaque, Raspberry Pi 5:** only 0.09 ms above the step to 6 periods by the time stamp. All 1495 frames took 7
  on [its page](observed/presented-compose-rpi5-2026-12-31.md), so 7 is expected again.
- **S1 on the NanoPC-T6 A55 and the OK3572-C A53:** 0.24 and 0.64 ms above a step, so a slightly shorter frame would
  give 5 and 6.
- **S1 on the NanoPC-T6 A76 and the reTerminal:** 1.65 and 1.29 ms left; the pessimistic end gives 4 and 7.
- **In place on the NanoPC-T6 A76:** single frames took 6 to 11 periods on
  [its page](observed/presented-compose-nanopc-t6-2026-12-31.md). Expect a spread again; the prediction is for the median.

## Reading the runs

- **Take periods from flip timestamps on the Armadillo-X2.** There `flip_seq_diff` read 9 for 8 periods
  ([observed 2027-01-01](observed/presented-compose-armadillo-x2-2027-01-01.md)). If the extra count stays one per flip, it
  will read 2 for direct, 9 or 10 in place, 7 for S1 and 5 for S3 (inferred). Whether it stays so at one flip per refresh
  is not measured.
- On the SL1680 a flip time shows only that the kernel's vertical blank thread ran, not that the picture changed
  ([`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md), inferred from source).
- Leave the first frame (modeset) out. No prediction is made for it.
- More than one period does not by itself blame the blend: `outside` alone is 0.3 to 7.3 ms.

## What would refute a prediction

For each row, over the steady frames of at least 5 runs:

1. **The period count is refuted** if the median number of periods, by flip timestamps, is not in "could be".
2. **The blend is refuted** if the median of the run medians of `blend_us` lies outside the last column. Then the bench
   does not carry over to a presented frame in that mode, even if the periods match.
3. **The constant `outside` is refuted** if its median in a mode leaves the 5th to 95th percentile range given above. That
   can move the periods while the blend is right.
4. **The formula is refuted** if the run's own `outside` + blend gives another count than its flip timestamps, by more than
   about 0.7 ms from a step. Nearer than that, the unmeasured cut-off can explain it.

Three statements over all boards would fall with a single counter-example: direct is shorter than in place on every core; S3
is shorter than S1 on every core; S1 reaches 1 period on no core.

## Not predicted

- The control runs, late frames, and the share of frames at each count.
- The second NanoPC-T6 (no display connected), the Verdin AM62P and the i.MX 8M Nano EVK, which are not in these runs.
- An overlay of another size or coverage, and DMA-BUF bindings, whose sync calls are not in these figures.
