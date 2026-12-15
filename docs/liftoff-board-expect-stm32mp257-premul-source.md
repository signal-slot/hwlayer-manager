# Expected libliftoff placement on ST LTDC with every layer `premul` and `liftoff-modeset on`, from source (STM32MP257F-DK), 2026-12-15

Written 2026-12-15 for item `expect-dk-premul` of plan #454, before the run of item `dk-premul-run`.
**This page predicts from source. No board was used, nothing was run on a board, and it makes no hardware claim.** The run page triages its results against this page.
The result is portability evidence only. It is outside milestones M1 to M3 and is never claimed for one. This page makes no M1, M2 or M3 claim.
It does not replace [`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) (2026-12-13, the plane rules) or [`liftoff-board-expect-stm32mp257-modeset-source.md`](liftoff-board-expect-stm32mp257-modeset-source.md) (2026-12-15, the modeset). Both stay as written. Their plane rules (D1 to D7) and their modeset reading (M-LT to M-CORE) are used here without being read again, and they are cited by name.

## 0. Why this variant, what the run asks, and what was read

**Background.** [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) §5 observed that with the committed frame file libliftoff placed no `opaque` and no `coverage` layer on any LTDC plane (34 `accept` frames, 32 of them `placed=0/n`). Only the AR24 `premul` layers of frames 9 and 20 were placed, one layer each, on plane 34. The cause is the skip rule of `plane_apply` (C2 below): LTDC has no `pixel blend mode` property, so only the value 0 (`premul`) passes. That masked the planner comparison. This run lifts the mask.

**The run** (item `dk-premul-run`, not done): the 35 frames of `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck`, as a copy in which **every layer has `blend=premul`** (option `--blend premul` of `scripts/liftoff-frame-variant.sh`, being added by item `frame-variant-premul`; **I have not read that code**, so "every layer" means the 88 `layer` lines of the file: 85 `opaque`, 1 `coverage` and 2 `premul` today, as the task states), plus `liftoff-modeset on`, and a second copy that adds `liftoff-composition-layer on` (the `--comp` run). Weston is stopped by `scripts/display-guard.sh`. Every request is `TEST_ONLY`; nothing is committed.

**Sources read for this page** (all fetched 2026-12-15 into `$TMPDIR`, read in the cited lines):

| Source | Pin | Short name |
| --- | --- | --- |
| libliftoff `alloc.c`, `plane.c`, `layer.c` | commit `c4226a79b7a5`, the pin of `build-liftoff.sh`, cloned from the upstream repository as that script does | LL |
| ST `drivers/gpu/drm/stm/ltdc.c` | `STMicroelectronics/linux` at `548f960c059b` (the 6.6.129 tree named by the 2026-12-15 page and by the two earlier expectation pages), fetched as a raw file | LT |
| `tools/liftoff-crosscheck/c/real/driver_real.c` | the repository tip of this task | DR |
| ADV7535, DSI host, `drv.c` | **not read again**: the modeset page's M-rows stand | |

The DRM core (`drm_atomic_helper.c`, `drm_atomic.c`) and libdrm were **not** read. Every statement about them is tagged **inferred**.
That the board runs exactly `548f960c` is inferred (earlier pages). Earlier board results are cited only as comparison and say so.

**A host replay was also made** (2026-12-15, host only, no board): the real libliftoff `c4226a7` search, built by `tools/liftoff-crosscheck/build-liftoff.sh`, was run on a premul copy of the frame file against the repository's fake kernel model (`liftoff-crosscheck run`, `profile generic edge=accept`; the copy was made with `sed` in `$TMPDIR` and is not part of this change). It shows what the **search** does with this frame set. The fake kernel is not the LTDC driver. Where the two differ the table below says so and follows the driver source (§3). The replay's output is cited as "host replay"; everything it shows is **inferred** for the board, because the board's answers come from the LTDC driver, not from the model. The Rust `run` reader drops `liftoff-composition-layer`, so the `--comp` rows were derived by hand from LL and checked only for placement with the driver's `--accept-all` mode (no kernel model).

Tags: **read from source** (file and lines above) / **inferred**. Every timing is **not measured**: this page gives none.

## 1. What the premul copy changes, and what it does not

| # | Statement | Tag |
| --- | --- | --- |
| P1 | **`premul` is value 0 of the kernel enum, and libliftoff skips a missing `pixel blend mode` property only for value 0** (`plane.c:416-418`: "Layer uses pre-multiplied alpha"). The C driver takes the kernel numbering when no plane has the property (`driver_real.c`, the 2026-12-15 page `driver.err` line: `opaque=2 premul=0 coverage=1`, observed there, comparison). LTDC creates no blend-mode property (LT has only `drm_plane_create_alpha_property` at `2228`, zpos at `2259-2261`, `2305-2308`, rotation at `2263-2276`, `2311-2314`). So with every layer `premul`, **`plane_apply` no longer fails on any plane because of blend**. The 86 layers (85 `opaque`, 1 `coverage`) that failed on every plane in the 2026-12-15 run now reach the format, scaling, rotation and zpos tests. | read from source (LL, LT, DR) |
| P2 | **Every other property of a layer is one that every LTDC plane has**: `FB_ID`, `SRC_*`, `CRTC_*`, `zpos` (not written by libliftoff, only read, `plane.c:395-400`), `alpha` (range 0..65535, so 32768 passes `check_range_prop`), `rotation` (value `ROTATE_0` is in every plane's bitmask). A layer's `rotation` of `ROTATE_90` passes the check on plane 34 only (D6 of the 2026-12-13 page: 34 offers 0/90/180/270, the overlays 0 and the reflections). | read from source (LL, LT) |
| P3 | **The final `TEST_ONLY` is as accepted as its last search step.** libliftoff's test commits are cumulative (`alloc.c:456-`, the request keeps what each successful test added) and carry the same `ALLOW_MODESET` flags and the same CRTC properties as the final test of `driver_real` (`driver_real.c`, the `flags` of `liftoff_output_apply` and of the final `drmModeAtomicCommit`). So a frame is expected to read `accept` whenever libliftoff finds any allocation, and a kernel refusal shows up as a **refused candidate during the search**, not as `reject`. The 2026-12-15 run is the comparison: 34 `accept`, 0 `reject` (observed there). | read from source (LL, DR); the result for this variant is inferred |
| P4 | **Frame 29 stays `skipped:unsupported-format`.** Buffer 14 is `HWLX`; `driver_real` skips a frame whose buffer it cannot make before it looks at the CRTC (`driver_real.c`, `run_frame`, buffer check before the `crtc-inactive` branch). The blend does not enter. | read from source (DR) |
| P5 | **The Rust planners see the premul copy too**, and their columns can change. In real mode every plane is `Premultiplied` only (D2 of the 2026-12-13 page). So `advise` and the engine accept a `premul` layer on any plane the format allows, where an `opaque` AR24 layer (frame 19) and a `coverage` layer (frame 21) were refused with `BLEND`. Those two `advise` cells are expected to go from 1/2 to 2/2. Every other `advise` cell is carried from the 2026-12-15 `modeset/result.txt` (observed there; carried, not claimed again). | inferred (the planner was not re-read; the carried cells are comparison) |

## 2. How libliftoff searches on this device (read from source)

| # | Fact | Tag |
| --- | --- | --- |
| S1 | **Plane order.** The list is the primary first, then the overlays in descending `zpos`; an equal `zpos` puts the later-registered plane first (`plane.c:130-146`). `register_planes` takes the planes of CRTC 41 in the order the kernel lists them (`driver_real.c:758-780`). With the probe's zpos (34: 0, 42: 1, 49: 2, observed 2026-12-13 in the frame file) the order is **34, 49, 42**. An equal zpos on 42 and 49 gives the same order. The 2026-12-15 `comp` run put the layer on 49 and not on 42 (observed there; comparison), which fits; the page said that "why 49 over 42 was not looked at". This is why. | read from source (order rule); inferred (the zpos values at run time) |
| S2 | **Layer order.** libliftoff sorts the layers before the search by `layer_is_higher_priority` (`alloc.c:747-834`): visible before invisible, and with equal `current_priority` (all 0 on a fresh device, which `driver_real` makes per frame) the **higher zpos first**. The layer's zpos is the rank of its `z` (`driver_real.c:892-917`; `zbase` 1 with the composition layer). So the search offers the **topmost layer first**. | read from source (LL, DR) |
| S3 | **Zpos rules between layers and planes** (`alloc.c:331-408`): a layer under the layer on the primary may not go on an overlay above it ("layer zpos under primary"); a layer may not go on a non-primary plane while an unallocated, intersecting layer with higher zpos is left composited ("has composited layer on top"); the composition layer only goes on the primary. | read from source (LL) |
| S4 | **Depth-first, one plane at a time, the primary first, with an early exit** when the best score equals `score + min(remaining layers, remaining planes)` (`alloc.c:456-`, `calculate_best_possible_score` `442`). The first path found is therefore the one that tries the topmost layer on the primary, which blocks every other layer by S3; the search then tries the next layer on the primary, and so on, until a leaf with the maximum score is reached. Result for frames with three or more layers: **the bottom layers stay unplaced (composed), the top layers take the planes in z order**. | read from source (LL); the outcome per frame is from the host replay, inferred |
| S5 | **A refused candidate is skipped** for `-EINVAL`, `-ERANGE` and `-ENOSPC` (`alloc.c:456-`, the `test-only commit failed` branch); any other errno ends `liftoff_output_apply` with that error and the frame reads `skipped:apply-<errno>`. | read from source (LL, DR) |
| S6 | **The deadline cannot cut the search here.** libliftoff's default is 1 ms (`alloc.c:123`), but `driver_real` passes `--timeout-ns`, whose default is 60 s (`driver_real.c:1063`). The 2026-12-15 `liftoff.out` had `apply_ns` of about 1.2 to 1.3 ms for a frame with 1 placed layer (observed there; comparison), so with 1 ms the search would have been cut; with 60 s it is not, unless the run passes a small value. | read from source (LL, DR) |
| S7 | **The composition layer** (`--comp`): placed first, on the primary only; its `alpha`, blend mode and rotation stay unset. An allocation that uses it is **invalid when every non-composition layer got a plane** ("Refusing to use composition"), and an allocation without it is **invalid when a layer is missing a plane** ("Cannot skip composition") (`alloc.c:411-440`). | read from source (LL, DR `:927-950`) |
| S8 | **No format filter before the kernel** unless the framebuffer has the modifiers flag and the plane has `IN_FORMATS` (`plane.c:319-`). `driver_real` makes buffers with `drmModeAddFB2` and no modifiers (`driver_real.c:620`), so the kernel is asked, and it refuses a format the plane lacks. The host replay's fake model filters earlier, so its test counts differ. | read from source (LL, DR); the kernel side is inferred (DRM core not read) |

## 3. What the LTDC driver refuses, applied to libliftoff's candidates

From `ltdc_plane_atomic_check` (LT `1566-1605`; the lines the 2026-12-13 page read as D4), and the plane tables D1 to D7 of that page:

| # | Rule | Effect on this frame set | Tag |
| --- | --- | --- | --- |
| K1 | A plane with the scaler (34 and 42): any `src > crtc` in either axis is `-EINVAL`; YUV with any size change is `-EINVAL`. A plane without it (49): any size change is `-EINVAL`. The comparison is `src_w >> 16` against `crtc_w` **as given, with no rotation swap**. | frame 22 (upscale 2x): fine on 34 and 42, refused on 49. Frame 23 (downscale): refused on all three. **Frame 24 (`rot90`, src 240x135, dst 135x240): refused on all three, because 240 is above 135** (the host replay's model swaps the sides for a 90 degree turn and accepts it, so it differs here). Frame 28 (NV12 upscale): refused by the YUV rule on 42. | read from source (LT) |
| K2 | Plane formats: NV12 on 42 only; AR24, XR24 and the other RGB formats on all three (D5). | NV12 candidates on 34 and 49 are refused by the kernel (S8). | read from source (D5) |
| K3 | No clipping and no position check: `ltdc_plane_atomic_check` reads no `crtc_x` or `crtc_y` (D7). | Frames 25 and 26 (off-screen, partly off-screen) are not refused by the driver. The host replay needs `edge=accept` to say the same. That the DRM core adds no bounds check for this case is inferred (L8 of the 2026-12-13 page). | read from source (driver); inferred (core) |
| K4 | No pairing, bandwidth or primary-plane rule (L9, L10, M-CRTC, M-PL). | Requests with 2 or 3 planes, with an overlay and no primary layer, or with a small window on the primary, are not refused by the driver. 2026-12-15 comparison: a 960x540 window and a 240x135 window on plane 34 were accepted (observed there). | read from source (driver); the rest is comparison |
| K5 | No rotation test and no alpha test in `atomic_check`. | A `rot90` candidate that passes the scaling rule would be accepted, and a committed one would reach the null dereference of `stm32mp257-plane34-rotation-defect.md`. Nothing is committed. Here the scaling rule refuses it first (K1). | read from source (LT) |

## 4. Predicted per frame, plain run (`modeset` copy with `blend=premul`)

`placed=m/n` as `liftoff.out`. "Layers" is `layer index -> plane`, `c` = left composed. **Layer 0 is the first `layer` line of the frame.** All rows are **inferred** (the search is read from source and replayed on the host; the board's answers are predicted from the driver source), unless the basis says "read from source". `advise` is carried from the 2026-12-15 run (P5). The class follows `classify` (`src/real.rs:1070-1089`, read from source): the numerators `advise placed` and `libliftoff placed` are compared, so equal is `same-split`.

| # | Frame | libliftoff | Layers | `advise` | Class | Basis |
| --- | --- | --- | --- | --- | --- | --- |
| 0-5 | `two-planes`, `rotate`, `move-0/900/1800/2700` | accept 2/2 | 0->34, 1->49 | 2/2 | `same-split` | S2, S4 (a full-screen base and a small top layer) |
| 6 | `a-over-b` | accept 2/2 | 0->49, 1->34 | 2/2 | `same-split` | layer 0 has the higher z, so it takes the higher plane (S3) |
| 7 | `b-over-a` | accept 2/2 | 0->34, 1->49 | 2/2 | `same-split` | |
| 8 | `alpha-plane` | accept 2/2 | 0->49, 1->34 | 2/2 | `same-split` | alpha 32768 passes the range (P2); the 2026-12-15 run never asked it (the layer was `opaque`) |
| 9 | `alpha-pixel` | accept 2/2 | 0->49, 1->34 | 2/2 | `same-split` | the 2026-12-15 run placed 1 of 2 here (comparison); the second layer was `opaque` |
| 10 | `combo-1-layer-full` | accept 1/1 | 0->34 | 1/1 | `same-split` | |
| 11 | `combo-2-layers` | accept 2/2 | 0->34, 1->49 | 2/2 | `same-split` | |
| 12 | `combo-3-layers` | accept 3/3 | 0->34, 1->42, 2->49 | 3/3 | `same-split` | the first 3-plane request libliftoff asks of this board |
| 13 | `combo-4-layers` | accept 3/4 | 0 c, 1->34, 2->42, 3->49 | 2/4 | `liftoff-more-planes` | S4: the bottom layer stays composed |
| 14 | `combo-5-layers` | accept 3/5 | 0-1 c, 2->34, 3->42, 4->49 | 2/5 | `liftoff-more-planes` | |
| 15 | `combo-6-layers` | accept 3/6 | 0-2 c, 3->34, 4->42, 5->49 | 2/6 | `liftoff-more-planes` | |
| 16 | `combo-7-layers` | accept 3/7 | 0-3 c, 4->34, 5->42, 6->49 | 2/7 | `liftoff-more-planes` | |
| 17 | `combo-1-layer-partial` | accept 1/1 | 0->34 | 1/1 | `same-split` | K4 |
| 18 | `combo-plane-alpha-50` | accept 2/2 | 0->34, 1->49 | 2/2 | `same-split` | alpha 32768 (P2) |
| 19 | `combo-argb-opaque` | accept 2/2 | 0->34, 1->49 | 2/2 (changes from 1/2, P5) | `same-split` | AR24 is on every plane; blend is now `premul` |
| 20 | `combo-blend-premultiplied` | accept 2/2 | 0->34, 1->49 | 2/2 | `same-split` | the 2026-12-15 run placed 1 of 2 (comparison) |
| 21 | `combo-blend-coverage` | accept 2/2 | 0->34, 1->49 | 2/2 (changes from 1/2, P5) | `same-split` | the blend is now `premul` |
| 22 | `combo-upscale-2x` | accept 2/2 | 0->34, 1->42 | 2/2 | `same-split` | K1: the scaled layer cannot go on 49, so it takes 42 (a refused test on 49) |
| 23 | `combo-downscale-2x` | accept 1/2 | 0->34, 1 c | 1/2 | `same-split` | K1: every candidate for layer 1 is refused (`EINVAL`) |
| 24 | `combo-rotate-90` | accept 1/2 | 0->34, 1 c | 1/2 | `same-split` | K1, K5: layer 1 on 34 is refused by the scaling rule; the overlays fail `plane_apply` (rotation bitmask, P2), so no test is made there. The host replay puts layer 1 on 34 and layer 0 composed (its model swaps the sides); the count is the same, the layer differs |
| 25 | `combo-off-screen` | accept 2/2 | 0->34, 1->49 | 1/1 (the invisible layer dropped by `advise`) | `liftoff-more-planes` | K3. libliftoff sees both layers |
| 26 | `combo-partly-off-screen` | accept 2/2 | 0->34, 1->49 | 2/2 | `same-split` | K3 |
| 27 | `combo-nv12` | accept 2/2 | 0->34, 1->42 | 2/2 | `same-split` | K2: NV12 on 34 and 49 is refused by the kernel; 42 accepts |
| 28 | `combo-nv12-upscale-2x` | accept 1/2 | 0->34, 1 c | 1/2 | `same-split` | K1, K2: refused on 34 and 49 (format) and on 42 (YUV scaling). The host replay's model has no YUV scaling rule and places it on 42 (2/2); the source rule refuses |
| 29 | `combo-unsupported-format-HWLX` | `skipped:unsupported-format` | | skipped | `not-compared(liftoff-skipped)` | P4 (read from source) |
| 30 | `zpos-distinct-3` | accept 3/3 | 0->34, 1->42, 2->49 | 3/3 | `same-split` | |
| 31 | `zpos-inverted-3` | accept 3/3 | 0->49, 1->42, 2->34 | 3/3 | `same-split` | the full-screen layer 0 (z=2) goes on overlay 49 (K4: no coverage rule) |
| 32 | `zpos-sparse-3` | accept 3/3 | 0->34, 1->42, 2->49 | 3/3 | `same-split` | |
| 33 | `zpos-bg-on-top-2` | accept 2/2 | 0->49, 1->34 | 2/2 | `same-split` | |
| 34 | `combo-4-layers-beyond-planes` | accept 3/4 | 0 c, 1->34, 2->42, 3->49 | 2/4 | `liftoff-more-planes` | as frame 13 |

### Predicted tally, plain run (inferred)

- **libliftoff**: 34 `accept` and 1 `skipped:unsupported-format`. No `reject`, no `skipped:crtc-inactive`, no other skip.
- **Placed counts**: 3 layers on 9 frames (12 to 16, 30 to 32, 34); 2 layers on 20 frames (0-9, 11, 18-22, 25-27, 33); 1 layer on 5 frames (10, 17, 23, 24, 28). **Every asked frame places at least 1 layer, none places 0** (2026-12-15: 32 frames placed 0, comparison).
- **Multi-plane requests arise on 29 of 34 asked frames** (2 planes on 20, 3 planes on 9). That is the question the 2026-12-15 run could not answer ("Not settled": libliftoff placed at most 1 layer). The kernel is predicted to accept all of them (K4); the Rust planners' own 3-plane requests were accepted on 2026-12-13 (comparison, observed there).
- **Classes**: `same-split` 28, `liftoff-more-planes` 6 (frames 13, 14, 15, 16, 25, 34), `not-compared(liftoff-skipped)` 1. **`advise-more-planes` is 0** (it was 34 on 2026-12-15). No `verdict-disagree` and no `both-reject`.
- **Frames where the kernel is predicted to refuse some candidate** (each is skipped by libliftoff, S5): 22 (49), 23 (34, 42, 49), 24 (34), 27 (34, 49), 28 (34, 42, 49). Five frames. Total refused tests per frame are not predicted: the board's count depends on S8 (the replay's counts do not apply).
- **Kernel refusals by cause**: scaling 22, 23, 24, 28; format 27, 28; YUV scaling 28; zpos none (libliftoff does not write zpos, and the planes' zpos is not tested); none by blend (P1).

## 5. Predicted per frame, `--comp` run (`modeset+comp` copy with `blend=premul`)

Rule (S7, derived by hand from LL and checked only for placement with the host driver's `--accept-all` mode, which has no kernel model): the composition layer takes plane 34 first, and an allocation that uses it is valid only while some layer has no plane. So a frame whose layers can **all** be placed does not use it (`comp=-`) and reads as in §4. A frame with a layer that cannot be placed, or with more layers than overlays can take, uses it (`comp=34`), and a layer on an overlay needs no unallocated layer above it (S3).

| Frames | libliftoff | Layers | `advise` | Class | Basis |
| --- | --- | --- | --- | --- | --- |
| 0-12, 17-22, 25-27, 30-33 | as §4, `comp=-` | as §4 | as §4 | as §4 | all layers placeable: the allocation with comp is "Refusing to use composition", and the one without it scores more (S7) |
| 13, 14, 15, 16, 34 | accept 2/n, `comp=34` | the top two layers on 49 and 42 (layer n-1 -> 49, layer n-2 -> 42), the rest composed | 2/n | `same-split` | S7: without comp only 3 of n are placed (invalid); the overlays take two layers. The host `--accept-all` run agrees (2 placed, `comp=34`, layers 2 and 3 on 42 and 49 for n=4) |
| 23, 24, 28 | accept 0/2, `comp=34` | both composed | 1/2 | `advise-more-planes` | layer 1 is unplaceable (K1, K2); layer 0 cannot go on an overlay while layer 1 is composed above it (S3), and without comp the allocation is invalid. The host `--accept-all` run agrees for frame 24 (0 placed, `comp=34`) |
| 29 | `skipped:unsupported-format` | | skipped | `not-compared(liftoff-skipped)` | P4 |

- **Tally (inferred)**: 34 `accept`, 1 skip. `comp=34` on 8 frames (13-16, 34, 23, 24, 28), `comp=-` on 26. Frame layers placed: 3 on 4 frames (12, 30, 31, 32), 2 on 25 frames, 1 on 2 frames (10, 17), 0 on 3 frames (23, 24, 28). Planes enabled in the request: 3 on 9 frames (the four 3-layer frames, and 13-16 and 34 with the composition layer on 34), 2 on 20 frames, 1 on 5 frames.
- **Classes (inferred)**: `same-split` 30, `advise-more-planes` 3 (23, 24, 28), `liftoff-more-planes` 1 (25), `not-compared(liftoff-skipped)` 1.
- **Against the plain run**: only frames 13 to 16 and 34 (`liftoff-more-planes` to `same-split`) and 23, 24, 28 (`same-split` to `advise-more-planes`) change class, and the placed count changes on the same eight frames. The kernel's answers for the comp layer itself (a full-screen XR24 layer on plane 34) were accepted on 2026-12-15 (observed there; comparison).

## 6. If it does not hold

| Observation | Meaning | Tag |
| --- | --- | --- |
| Frames 0 to 12 place fewer than predicted (for example 1/2) with no refused candidate in `driver.err` | The plane order or the zpos arrangement differs from S1 (for example plane 42 above 49), or a multi-plane request is refused by the kernel (K4 wrong). Read the plane ids in `planes=`; a placement on 42 where 49 was predicted is an S1 difference, not a refusal. | inferred |
| `reject:EINVAL` on any `accept` frame of §4 | Contradicts P3. The final test differs from the last search test (the modeset blob or the plane set); look at the frame's `driver.err` lines and `test_ns`. | inferred |
| A frame reads `skipped:apply-<errno>` | A test commit returned an errno that S5 does not skip (not `EINVAL`, `ERANGE`, `ENOSPC`), for example a busy or permission errno. Not a placement result. | read from source (LL); inferred (cause) |
| Frame 24 places layer 1 on 34 | The kernel accepted a 240x135 to 135x240 window, so K1 is wrong about the rotation swap. The count stays 1/2, only the layer differs. **Still `TEST_ONLY`**, but a later commit of that request is the unsafe path (K5). | inferred |
| Frame 28 places layer 1 on 42 (2/2) | The kernel accepts YUV scaling, contradicting `ltdc.c:1585-1602`. Class becomes `liftoff-more-planes`. A finding for the run page. | inferred |
| Frames 25 or 26 place 1 of 2 | The DRM core refuses a window beyond the mode (K3 inferred part). Frame 25 becomes `same-split`, frame 26 `advise-more-planes`. | inferred |
| Frames 8 or 18 place 1 of 2 | `alpha` is refused somewhere in the path (P2 wrong). | inferred |
| Frames 13 to 16, 34 place 2/n (not 3/n) in the plain run | The kernel refuses a 3-plane request that the Rust planners' were accepted on 2026-12-13 (comparison), or the search stopped early (S6: a small `--timeout-ns`). The header of `result.txt` shows the options. | inferred |
| `placed=0/n` on a frame of §4 | A `blend` is still not 0 in the copy (`driver.err`, `pixel blend mode values`, and the copy's `blend=` lines say which), or the property check of S1 failed. | read from source (LL, P1); inferred (cause) |
| Any `skipped:crtc-inactive`, `no-mode` or `modeset-*` | The copy lacks `liftoff-modeset on` or the driver is an older build. Not a kernel result. | inferred |
| `comp=-` on frames 13 to 16 or 34 in the comp run, or `comp=34` on a frame of §5 with `comp=-` | S7 or S3 read wrongly. | inferred |

## 7. What the run settles (if it holds)

1. **libliftoff's multi-plane `TEST_ONLY` on LTDC**: 29 of 34 frames ask the kernel for 2 or 3 planes at once, which the 2026-12-15 run never did for libliftoff.
2. **The planner comparison with the mask lifted**: the first run where `advise` and libliftoff are compared on placement, not on the blend encoding. The predicted difference is two-sided: libliftoff places more on the frames with 4 to 7 layers and on the off-screen frame, and the same elsewhere; `advise` places no more than libliftoff on any frame (plain run).
3. **Which layer libliftoff leaves composed**: the bottom layers (S4), the opposite of `advise`'s choice (a target on 34 and the top layers on the overlays). The run page should say this is an encoding and search-order property, not evidence about the hardware.
4. **Whether the kernel's scaling, YUV and format refusals reach libliftoff as `EINVAL`** (frames 22, 23, 24, 27, 28), which is the first time libliftoff meets those rules on a board.

## 8. Caveats

- A `TEST_ONLY` accept is not a picture. This page says nothing about colour, tearing or timing. Placing a layer on a plane whose hardware blends straight is not a statement about the picture (D2 of the 2026-12-13 page).
- The tests per frame (host replay: 3 to 6 for 2 layers, 6 for 3 layers, 21 and more for 4 or more layers with comp) are a property of the host's fake model, not of the board; none is predicted for the board and **no timing is predicted (not measured)**. With 4 to 7 layers in the comp run the search is the largest, and S6 says 60 s is far from it.
- The option `--blend premul` is not read (item `frame-variant-premul` is still changing it). If it leaves some layer `opaque`, the affected frames fall back to the 2026-12-15 placement for that layer.
- The DRM core and libdrm are not read. K3, S8 and P3 depend on them.
- The zpos arrangement of the planes at run time is taken from the 2026-12-13 probe. A board that comes up with another arrangement changes S1 and with it the plane ids in §4 and §5, not the placed counts.
- One device, one kernel (6.6.129), synthetic frames. This is portability evidence only; no M1, M2 or M3 claim is made.
- No board address, host name, serial number, credential or UART path is in this file. Kernel object ids such as `plane 34` and `CRTC 41` are not addresses.
