# Expected libliftoff verdicts on RK3572 VOP2 (Forlinx OK3572-C) with `liftoff-modeset on`, from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-15 for item expect-rk3572-modeset of plan #454 (lead L-e of [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md)).
**No board was used, nothing was run, and no hardware claim is made.** It is a prediction read from repository pages, from libliftoff `c4226a7` `alloc.c` and `plane.c`, and from the Linux `v6.12` VOP2 driver and DRM atomic helper. The board run it is written for (the OK3572-C libliftoff leg with the new frame-file directive `liftoff-modeset on`, once the board is free) triages against it. The result of that run is portability evidence only: it is outside milestones M1 to M3 and is never claimed for one.

Companion pages: [`liftoff-board-expect-rk3572-source.md`](liftoff-board-expect-rk3572-source.md) (2026-12-13, plane-by-frame prediction; not edited here), the board runs `liftoff-board-ok3572-c-2026-12-13.md` (CRTCs active, libliftoff answered; "the 2026-12-13 page") and [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) (CRTCs off, libliftoff skipped on 35 of 35 frames; "the 2026-12-14 page"), and the RK3588 composition-layer reasoning in [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) §5.2 ("T6-c §5.2").

Tags: **read from source** (file named), **inferred**, **observed (ok3572-c, DATE)** (quoted from a page above, comparison only), **not measured**. Every predicted cell of §5 is **inferred** and **not measured**.

## 0. What is predicted, and for which board state

The three runs, all `TEST_ONLY`, 100 iterations, frame file `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck` (35 frames, all `output=94`, the HDMI-A-1 CRTC):

| Run | Frame file | Meaning |
| --- | --- | --- |
| plain | unchanged | the 2026-12-14 situation: `driver_real` skips a frame whose CRTC is off |
| modeset | copy with `liftoff-modeset on` | on a frame whose CRTC is off, the driver adds the connector `CRTC_ID`, a `MODE_ID` blob of the connector's preferred mode and `ACTIVE=1` to libliftoff's request and passes `DRM_MODE_ATOMIC_ALLOW_MODESET` (the item's description; the option's code is in another item and was **not read**) |
| modeset+comp | copy with `liftoff-modeset on` and `liftoff-composition-layer on` | the same, plus the composition layer of L-a |

Two board states matter, and the prediction is given for the one the option exists for:
- **S-B** (the 2026-12-14 state, **observed (ok3572-c, 2026-12-14)**): weston had to be stopped to get DRM master, which switched both CRTCs off. Plain is then **skipped:crtc-inactive on 34 frames and skipped:unsupported-format on frame 29** (the 2026-12-14 page §4). The modeset runs are what this page predicts.
- **S-A** (the 2026-12-13 state): no compositor, both CRTCs active. Plain is then the 2026-12-13 answer (**observed (ok3572-c, 2026-12-13)**). I read the option as acting only on an inactive CRTC (the item's wording "instead of skipping"), so modeset in S-A equals plain in S-A (**inferred**; the option's code was not read).

## 1. Sources and what they say

| # | Fact | Tag |
| --- | --- | --- |
| S1 | `liftoff_output_apply` registers no modeset itself. It disables every registered plane in the request, searches plane by plane (plane list: primary first, then the others by descending plane zpos, `plane.c` insertion), and for each candidate layer builds the request and calls `device_test_commit` with the caller's flags. A trial that returns `-EINVAL`, `-ERANGE` or `-ENOSPC` is a refused candidate; any other errno aborts the apply. So the CRTC, mode and connector properties are the caller's, and `ALLOW_MODESET` must be in the flags passed to `liftoff_output_apply` for the trials to be accepted on an off CRTC. | read from source (`alloc.c` `output_choose_layers`, `liftoff_output_apply`, `device_test_commit`; `plane.c`) |
| S2 | The DRM helper clips a plane against the CRTC state's mode **only if the CRTC state is enabled**: `clip` stays empty otherwise, and with `can_update_disabled = true` (what the VOP2 driver passes) the plane then comes out **not visible**, and the VOP2 `atomic_check` returns 0 before its source-size and format checks. So on an off CRTC a request without a `MODE_ID` is answered "invisible, fine" for every plane, and the 256x256 cursor limit never fires. With the `MODE_ID` blob and `ACTIVE=1` in the same request the clip is the mode, as on an active CRTC. | read from source (Linux `v6.12` `drm_atomic_helper_check_plane_state`, `rockchip_drm_vop2.c` `vop2_plane_atomic_check`: mainline, which has no RK3572 table; the board's Forlinx 6.12.58 source is not public, so the transfer is **inferred**) |
| S3 | `vop2_plane_atomic_check` messages seen on 2026-12-13 (`Invalid source: WxH. max input: 256x256 at Cursor0`, `... is invisible(...`) are the vendor form of the mainline checks; the mainline message has no window name. That the vendor check is the same function in the same place is **inferred**. | read from source (mainline); observed (ok3572-c, 2026-12-13) (vendor lines) |
| S4 | **Composition layer rules.** A composition layer is refused on any non-primary plane ("cannot put composition layer on non-primary plane"); with a composition layer set, an allocation that leaves a frame layer without a plane is invalid unless the composition layer is placed ("Cannot skip composition"), and an allocation that places every layer must not use it ("Refusing to use composition"). The composition layer has the highest priority. A layer may go on a **non-primary** plane only when every not-yet-allocated layer that intersects it and has a higher zpos is already allocated ("has composited layer on top"); the primary plane is exempt. | read from source (`alloc.c` `check_layer_plane_compatible`, `check_alloc_valid`, `has_composited_layer_over`, `layer_is_higher_priority`) |
| S5 | `plane_check_layer_fb` refuses a plane only if the framebuffer has a modifier flag (`DRM_MODE_FB_MODIFIERS` in the `getfb2` read-back; mainline sets it for any driver that supports modifiers, as the RK3588 page recorded) and the plane's `IN_FORMATS` lacks that format and modifier pair. | read from source (`plane.c`; T6-c page for the core read-back) |
| S6 | **Plane 59 (Esmart0, primary on CRTC 94) lists XR24, AR24 and NV12 with the linear modifier**; so do 184 (Msmart) and the two Cluster planes 149 and 167 (besides their AFBC pairs). Cursor 77 lists XR24 and AR24 linear only. | observed (ok3572-c, 2026-12-13) (the probe lists, as copied into the frame file's plane lines) |
| S7 | `driver_real` default plane registration is `--register crtc`: only the planes whose `possible_crtcs` include the frame's CRTC, i.e. **59, 149, 167, 184, 77** for CRTC 94. Planes 106, 203, 124 (VP1 only) are never in the request. | read from source (`driver_real.c` `register_planes`; the 2026-12-13 page §1 for the plane sets) |
| S8 | In the current `driver_real`, the mode size used for the composition layer comes from the CRTC (`active ? crtc->mode.hdisplay : 0`), and after `liftoff_output_apply` it sends one more `DRM_MODE_ATOMIC_TEST_ONLY` commit of the same request with no `ALLOW_MODESET`. These two places are outside the option as described. See R2 and R3. | read from source (`driver_real.c`, tip at the time of writing) |

## 2. Where a modeset could change the 2026-12-13 answers

The 2026-12-13 answers are libliftoff's on an **active** CRTC 94 with the HDMI mode current. A modeset `TEST_ONLY` on the same CRTC 94, with the same mode in the blob, gives the kernel the same plane geometry to check, so the expected change from the 2026-12-13 libliftoff column is **none** (**inferred**). The cases where a modeset could change something, one by one:

| Question | Prediction | Why | Tag |
| --- | --- | --- | --- |
| **HDMI-A-1, 1920x1080 preferred mode** | No change. Every frame rectangle is within 1920x1080 and the mode is the one that was active on 2026-12-13 and again after weston's restart on 2026-12-14 (1920x1080p60 on HDMI, **observed (ok3572-c, 2026-12-14)**). The sysfs mode list of the connector starts with 1920x1080, so the preferred mode is most likely that one. | If the preferred mode were smaller (say 1280x720), S2 clips frames to it: the fully and partly off-screen frames 25 and 26 would change (partly more of the screen off), and layers beyond it would be invisible, not refused. The first sysfs mode is not the EDID "preferred" flag; the list order is the connector's mode order, which puts the preferred mode first on mainline probing. | first mode observed (ok3572-c, 2026-12-13); "preferred = first" inferred; the sink's EDID **not read** |
| **Same-request modeset acceptance** | The kernel accepts a `TEST_ONLY` modeset of CRTC 94 with HDMI-A-1 and 1920x1080p60 while the CRTC is off. | The Rust planners already sent exactly such checks on 2026-12-14 (their checks carry a modeset: the 2026-12-14 page §2) with the CRTC off, got every 2026-12-13 answer on all 35 frames and added no kernel line. Which mode they put in the blob was not read. | observed (ok3572-c, 2026-12-14); mode choice **not read** |
| **DSI-1, CRTC 141 left off** | Stays off and unrequested. No verdict changes and no kernel line comes from it. | No frame has `output=141`; with S7 the request touches only CRTC 94, its connector and planes 59, 149, 167, 184, 77 (149 and 167 also reach VP1 but carry CRTC 94 when used, and a disabling `CRTC_ID 0` otherwise). A `TEST_ONLY` never changes CRTC 141's state, and ALLOW_MODESET only permits a modeset on CRTCs in the request. The only way DSI-1 enters is if the option picks the **wrong connector** (R1). | inferred (S1, S7) |
| **Cursor plane 77 trials** | The 13 cursor refusals of 2026-12-13 (sources 960x540 (6), 480x270 (4), 1920x1080 (3) on `Cursor0`, max input 256x256) **recur**, and the 3 `invisible` lines of frame 25 (one for 59, two for 77) recur. libliftoff then falls back to 184 exactly as before. Absence of those lines would mean the request had no usable `MODE_ID` (S2): a defect of the option, not a result. | libliftoff's search order is unchanged by the modeset, and with the CRTC enabled in the request S2 gives the same visibility as an active CRTC. In the plain run of S-B none of these lines can occur, because libliftoff is skipped. | inferred (S1, S2, S3); lines observed (ok3572-c, 2026-12-13) |
| **Plane order and plane ids** | The verdicts and counts are the same; the plane **ids** could differ from 2026-12-13 if the current plane zpos values differ. | libliftoff orders non-primary planes by the zpos it reads when it registers them. 2026-12-13 had 77:9, 184:6, 167:4, 149:1, 59:0, observed with no compositor. After weston ran and was stopped the values are **not known** (the 2026-12-14 page has no probe); weston may have written them. Placement counts do not depend on the order, plane ids do. | inferred; 2026-12-14 values **not measured** |
| **Composition layer on primary 59** | Possible, unlike RK3588. See §3. | S4, S6. | read from source; inferred |

### 2.1 The two failure modes the option can have, as predictions (R1 to R3)

These are not verdicts; they are things the option's implementation could do that would show on the board as a pattern, so that the triage can tell a defect from a kernel answer. The option's code was not read.

- **R1, connector choice.** The sysfs list has three connectors, HDMI-A-1 and DSI-1 and a writeback connector that also lists a 1920x1080 mode. A choice by "possible CRTC" alone could pick the writeback connector (or DSI-1) for CRTC 94. Expected sign: every frame `reject:` with an errno on the final commit, or a kernel line from a bridge or the writeback path. The right connector is HDMI-A-1 (connector 230 on the 2026-12-13 page, the video port 0 output, **observed (ok3572-c, 2026-12-12 and 2026-12-13)**).
- **R2, composition buffer size.** S8: the buffer size comes from the CRTC's current mode, which is 0x0 on an off CRTC. If the option does not substitute the preferred mode's size, the modeset+comp run shows `skipped:` on **every** frame (a 0x0 dumb buffer cannot be created), not a libliftoff answer. The prediction in §5 assumes the size is the preferred mode's.
- **R3, final test commit.** S8: the driver sends one more `TEST_ONLY` commit after the apply. Without `ALLOW_MODESET` and with the CRTC off, the kernel's core refuses it (a modeset is needed, so `-EINVAL`), which would print `reject:EINVAL` for every frame whose apply succeeded. The prediction assumes the final commit carries the flag.

## 3. The composition layer on primary 59 (the T6-c §5.2 reasoning, redone for this board)

T6-c §5.2 (RK3588): libliftoff may place the composition layer only on a primary plane (S4), the only primary on that CRTC was a Cluster window listing XR24 only with AFBC modifiers, and the composition framebuffer of `driver_real` is linear XR24. `plane_check_layer_fb` therefore passed over the primary, no allocation with the composition layer was valid, and libliftoff composed **everything** (`placed=0/n`) on every frame that did not fit. That was **observed (nanopc-t6, 2026-12-14)**.

On RK3572 the premise does not hold (S6, **observed (ok3572-c, 2026-12-13)**): the primary on CRTC 94 is 59, an Esmart window, and it lists XR24 and AR24 linear. So the composition layer (linear XR24, the size of the mode, zpos 0) is **a legal candidate for 59**, `plane_check_layer_fb` passes it, and the earlier accepted 1920x1080 XR24 layer on 59 in frame 10 and the Rust planners' composition target on 59 in frames 15, 16 and 34 (accepted by the kernel on 2026-12-13, **observed**) say the kernel takes that request. This is **inferred**; no libliftoff request with a composition layer was ever sent on this board.

What S4 then gives, by frame class (**inferred**):

1. **Frames whose layers all fit on the 5 planes (n up to 5)**: an allocation that places every layer is valid and an allocation that composes with all layers placed is refused, so libliftoff keeps the plain allocation: same planes, `comp=-`. The composition layer never lands. (T6-c saw the same on RK3588: unchanged placements, `comp=-`, **observed (nanopc-t6, 2026-12-14)**.)
2. **Frames 15, 16, 34 (6, 7, 8 layers on 5 planes)**: placing a layer on 59 and the rest on overlays is now invalid ("Cannot skip composition"), so 59 goes to the composition layer. Then the four non-primary planes can take only layers whose higher intersecting layers are already allocated (S4), so the **four topmost layers** take 77, 184, 167, 149 in libliftoff's plane order, and the layers under them are composed into the layer on 59. That is `placed=4/n`, `comp=59`, and the same assignment, plane for plane, as the Rust `advise` answer of 2026-12-13 (4/6, 4/7, 4/8 with the target on 59). So the class changes from `liftoff-more-planes` (5 against 4, the L-a gap) to `same-split`. This is the result L-a was written for, and RK3588 could not give it.
3. **Frame 24 `combo-rotate-90`**: the top layer has no plane (no window lists a 90 degree rotation, read from source in [`rk3572-display-source.md`](rk3572-display-source.md); libliftoff's refusal observed on 2026-12-13). Layer 0 (full-screen) then has an unallocated intersecting layer above it, so S4 keeps it off every non-primary plane; on 59 it cannot sit without the composition layer being placed. The valid allocation is the composition layer alone: `placed=0/2`, `composed=0,1`, `comp=59`, as on RK3588 frame 24 (**observed (nanopc-t6, 2026-12-14)**). `advise` keeps layer 0 on 59 and composes layer 1 (1/2), so the class is `advise-more-planes`.
4. **Frame 25 `combo-off-screen`**: libliftoff's layer visibility does not look at the geometry (**inferred**: it placed the off-screen layer on 77 on 2026-12-13), so it stays `2/2`, `0:59 1:77`, and stays `liftoff-more-planes` against `advise`'s 1/1.

The only thing the comp run can add to the kernel side is the first `TEST_ONLY` of a linear XR24 1920x1080 composition buffer on 59 together with four overlay layers from libliftoff (the `advise` request with target on 59 is the closest accepted case, 2026-12-13, but is a different request).

## 4. Expected counts

Classes, `advise` (2026-12-13 answers, unchanged on 2026-12-14) against libliftoff:

| Run | same-split | liftoff-more-planes | advise-more-planes | not-compared | Notes |
| --- | --- | --- | --- | --- | --- |
| plain, S-B | 0 | 0 | 0 | 35 | 34 `crtc-inactive`, frame 29 `unsupported-format` (**observed (ok3572-c, 2026-12-14)**, repeated, not predicted) |
| plain, S-A | 30 | 4 | 0 | 1 | the 2026-12-13 counts (**observed (ok3572-c, 2026-12-13)**) |
| modeset, S-B | 30 | 4 | 0 | 1 | **inferred**: the S-A counts; `liftoff-more-planes` on frames 15, 16, 25, 34 |
| modeset+comp, S-B | 32 | 1 | 1 | 1 | **inferred**: frames 15, 16, 34 become `same-split`, frame 24 becomes `advise-more-planes`, frame 25 stays `liftoff-more-planes` |

Expected refusal lines in the kernel log (modeset run): 13 `Invalid source ... max input: 256x256 at Cursor0` and 3 `is invisible` lines, **inferred**, the counts of 2026-12-13. For the comp run the counts are **not predicted**: the extra composited branch of the search tries different layers on 77.

Timing: libliftoff's search with a composition layer visits a larger tree (the composited branch is explored first, since the composition layer has the highest priority). On 5 planes it stays small; the 2026-12-13 times were 0.07 to 1.05 ms per apply. A rise on frames 14 to 16 and 34 is expected, a figure is **not predicted**.

## 5. Predicted verdicts, per frame (35 frames)

Columns: plain (S-B, CRTC off) | modeset (libliftoff verdict, placed, planes) with its class | modeset+comp with its class. The modeset column is the 2026-12-13 libliftoff answer (§2, **inferred** unchanged); plane ids carry the plane-order caveat of §2. The class names are those of `liftoff-crosscheck real`. Every cell is **inferred** and **not measured**; plain is **observed (ok3572-c, 2026-12-14)**.

| # | Frame | Plain (S-B) | Modeset | Class | Modeset+comp | Class |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | `two-planes` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 1 | `rotate` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 2 | `move-0` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 3 | `move-900` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 4 | `move-1800` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 5 | `move-2700` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 6 | `a-over-b` | skipped:crtc-inactive | accept 2/2 `0:184 1:59` | `same-split` | accept 2/2 `0:184 1:59` comp=- | `same-split` |
| 7 | `b-over-a` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 8 | `alpha-plane` | skipped:crtc-inactive | accept 2/2 `0:184 1:59` | `same-split` | accept 2/2 `0:184 1:59` comp=- | `same-split` |
| 9 | `alpha-pixel` | skipped:crtc-inactive | accept 2/2 `0:184 1:59` | `same-split` | accept 2/2 `0:184 1:59` comp=- | `same-split` |
| 10 | `combo-1-layer-full` | skipped:crtc-inactive | accept 1/1 `0:59` | `same-split` | accept 1/1 `0:59` comp=- | `same-split` |
| 11 | `combo-2-layers` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `same-split` | accept 2/2 `0:59 1:77` comp=- | `same-split` |
| 12 | `combo-3-layers` | skipped:crtc-inactive | accept 3/3 `0:59 1:184 2:77` | `same-split` | accept 3/3 `0:59 1:184 2:77` comp=- | `same-split` |
| 13 | `combo-4-layers` | skipped:crtc-inactive | accept 4/4 `0:59 1:167 2:184 3:77` | `same-split` | accept 4/4 `0:59 1:167 2:184 3:77` comp=- | `same-split` |
| 14 | `combo-5-layers` | skipped:crtc-inactive | accept 5/5 `0:59 1:149 2:167 3:184 4:77` | `same-split` | accept 5/5 `0:59 1:149 2:167 3:184 4:77` comp=- | `same-split` |
| 15 | `combo-6-layers` | skipped:crtc-inactive | accept 5/6 `0:- 1:59 2:149 3:167 4:184 5:77` composed 0 | `liftoff-more-planes` | accept 4/6 `0:- 1:- 2:149 3:167 4:184 5:77` composed 0,1 comp=59 | `same-split` |
| 16 | `combo-7-layers` | skipped:crtc-inactive | accept 5/7 `0:- 1:- 2:59 3:149 4:167 5:184 6:77` composed 0,1 | `liftoff-more-planes` | accept 4/7 `0:- 1:- 2:- 3:149 4:167 5:184 6:77` composed 0,1,2 comp=59 | `same-split` |
| 17 | `combo-1-layer-partial` | skipped:crtc-inactive | accept 1/1 `0:59` | `same-split` | accept 1/1 `0:59` comp=- | `same-split` |
| 18 | `combo-plane-alpha-50` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `same-split` | accept 2/2 `0:59 1:77` comp=- | `same-split` |
| 19 | `combo-argb-opaque` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `same-split` | accept 2/2 `0:59 1:77` comp=- | `same-split` |
| 20 | `combo-blend-premultiplied` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `same-split` | accept 2/2 `0:59 1:77` comp=- | `same-split` |
| 21 | `combo-blend-coverage` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `same-split` | accept 2/2 `0:59 1:77` comp=- | `same-split` |
| 22 | `combo-upscale-2x` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 23 | `combo-downscale-2x` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 24 | `combo-rotate-90` | skipped:crtc-inactive | accept 1/2 `0:59 1:-` composed 1 | `same-split` | accept 0/2 `0:- 1:-` composed 0,1 comp=59 | `advise-more-planes` |
| 25 | `combo-off-screen` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `liftoff-more-planes` | accept 2/2 `0:59 1:77` comp=- | `liftoff-more-planes` |
| 26 | `combo-partly-off-screen` | skipped:crtc-inactive | accept 2/2 `0:59 1:77` | `same-split` | accept 2/2 `0:59 1:77` comp=- | `same-split` |
| 27 | `combo-nv12` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 28 | `combo-nv12-upscale-2x` | skipped:crtc-inactive | accept 2/2 `0:59 1:184` | `same-split` | accept 2/2 `0:59 1:184` comp=- | `same-split` |
| 29 | `combo-unsupported-format-HWLX` | skipped:unsupported-format | skipped:unsupported-format | `not-compared(liftoff-skipped)` | skipped:unsupported-format | `not-compared(liftoff-skipped)` |
| 30 | `zpos-distinct-3` | skipped:crtc-inactive | accept 3/3 `0:59 1:184 2:77` | `same-split` | accept 3/3 `0:59 1:184 2:77` comp=- | `same-split` |
| 31 | `zpos-inverted-3` | skipped:crtc-inactive | accept 3/3 `0:184 1:167 2:59` | `same-split` | accept 3/3 `0:184 1:167 2:59` comp=- | `same-split` |
| 32 | `zpos-sparse-3` | skipped:crtc-inactive | accept 3/3 `0:59 1:184 2:77` | `same-split` | accept 3/3 `0:59 1:184 2:77` comp=- | `same-split` |
| 33 | `zpos-bg-on-top-2` | skipped:crtc-inactive | accept 2/2 `0:184 1:59` | `same-split` | accept 2/2 `0:184 1:59` comp=- | `same-split` |
| 34 | `combo-8-layers-beyond-planes` | skipped:crtc-inactive | accept 5/8 `0:- 1:- 2:- 3:59 4:149 5:167 6:184 7:77` composed 0,1,2 | `liftoff-more-planes` | accept 4/8 `0:- 1:- 2:- 3:- 4:149 5:167 6:184 7:77` composed 0,1,2,3 comp=59 | `same-split` |

Reading the table:
- Frames 15, 16, 25, 34 are the `liftoff-more-planes` frames of 2026-12-13 in the modeset column. In the comp column 15, 16, 34 are the L-a effect (§3 item 2) and 24 is the §3 item 3 effect.
- Frame 29 is skipped before any CRTC check, in every run.
- Accepted means "placed and the final `TEST_ONLY` accepted". No kernel refusal of a final request is predicted in any run.

## 6. What the run should show against this page

- **The question the run answers (L-e):** whether the libliftoff side is now comparable on a board whose compositor had to be stopped. Prediction: yes, with the modeset column equal to the 2026-12-13 libliftoff column on all 34 frames (30 same-split, 4 liftoff-more-planes). A frame outside that is a finding; first check R1 to R3, then the preferred mode (§2 first row), then the plane-order caveat.
- **L-a on this board:** the comp run is predicted to give the first libliftoff composition-layer placement on hardware: `comp=59` and `placed=4/n` on frames 15, 16, 34, and `placed=0/2` on 24. If instead 59 shows `comp=-` and `placed=0/n` on those frames, the composition buffer was refused on 59 by libliftoff (S5 with a modifier read-back that differs from the plane's list) or by the kernel, and §3 is wrong for this board.
- **DSI-1:** after the run CRTC 141 is as before (off in S-B). Nothing is committed by either option; the board's display state is then the compositor's to restore, as on 2026-12-14.
- Use `scripts/display-guard.sh` around any DRM master session and keep the run `TEST_ONLY`.

## 7. Limits and findings for the planner (not done here)

- The option's code is in a parallel item; this page reads only its description. R1 to R3 are the places to read when that code is on the tip.
- The preferred mode of the sink was never recorded (only the first sysfs mode). A `--modeset` run's header or the connector probe should print it.
- Plane zpos after a weston stop was not recorded on 2026-12-14; a read-only probe before the run fixes the §2 caveat.
- No file other than this page was changed. No address, host name, serial number or credential is in it.
