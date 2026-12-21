# Expected `liftoff-composition-layer on` result on the reTerminal (BCM2711 / vc4 HVS5), from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-15 for item `expect-bcm2711-comp` of plan #454, before the item `board-reterminal-fixed` runs the board.
**A prediction from source. Nothing was run on a board, no board was used, and no hardware claim is made.**
It is **portability evidence only, outside milestones M1-M3. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.**
The board run triages its comp result against this page. This page edits no other page.

Tags: **read from source** (a file and line at a pin named below) · **inferred** (derived from those reads, or from the pre-fix run) · **observed (reterminal, 2026-12-14)** or **observed (nanopc-t6, 2026-12-14)** (copied from a page, comparison only) · **not measured**.

## 0. Inputs and pins

| Input | Pin |
| --- | --- |
| Pre-fix plain run | `liftoff-board-reterminal-2026-12-14.md` and its `liftoff.out`: kernel `6.12.47+rpt-rpi-v8` (package `1:6.12.47-1+rpt1`), CRTC 102 active (1920x1080), libliftoff pin `c4226a7`, harness before the 2026-12-14 fixes |
| Pi 4 run and prediction | [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md), [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md) |
| Frame file, topology | `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck` (35 frames, `output=102`, `profile generic`), `tools/liftoff-crosscheck/topologies/bcm2711-reterminal.xcheck` |
| Driver and protocol | `tools/liftoff-crosscheck/c/real/driver_real.c` and `PROTOCOL-real.md` at the tip of this item |
| libliftoff | `c4226a7` (v0.5.0), `alloc.c`, `plane.c`, read from a checkout at that commit in the dependency cache |
| vc4 source | public `raspberrypi/linux`, tag `stable_20250916`, `drivers/gpu/drm/vc4/vc4_plane.c` (the tag of the board's kernel package `1:6.12.47-1+rpt1`, 2025-09-16; read as a raw file, **inferred** that this tag is the package's source) |
| RK3588 comp result | [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) §5.2 |

The reTerminal page says the board kernel is `6.12.47`; the HVS5 notes of the Pi 4 prediction were read at `rpi-6.18.y`. For this question only plane formats, modifiers, rotation and zpos matter, and they were read at the `6.12`-era tag above (§2), so the `6.18`-only checks (the TPZ overflow rule) do not enter.

## 1. What the opt-in does to libliftoff's request (read from source)

**read from source**, `driver_real.c` with the opt-in on (`PROTOCOL-real.md` "composition layer"):
- one more dumb buffer and framebuffer: XR24, linear, added with `drmModeAddFB2` and no modifier flag, the size of the CRTC's mode (1920x1080 here, CRTC 102 was active before the run);
- one more libliftoff layer with `SRC_*` and `CRTC_*` covering the whole mode and `zpos` 0, set with `liftoff_output_set_composition_layer`; `alpha`, `pixel blend mode` and `rotation` are unset;
- the frame's layers get `zpos` rank + 1;
- every output line ends with ` comp=<plane|->`. The `comp=` value is **not** carried into `result.txt` (`liftoff-crosscheck real --liftoff` drops it), so only `liftoff.out` shows which plane the composition layer got.

The Rust side (`advise`, `plan`, `Engine::validate`) does not see the directive (the xcheck reader accepts and drops it). So `advise_*` and `engine_*` columns are **unchanged** from the plain run by construction; only the libliftoff column and the class can move.

## 2. libliftoff rules that decide the comp run (read from source, `alloc.c` at `c4226a7`)

- **A.** The composition layer can only go on a primary plane: `check_layer_plane_compatible` refuses it on any other plane type (`alloc.c:397-405`, "cannot put composition layer on non-primary plane").
- **B.** With a composition layer set, a finished allocation is valid only if either every frame layer has a plane, or the composition layer is placed (`check_alloc_valid`, `alloc.c:418-423`, "Cannot skip composition"). Conversely an allocation that places the composition layer **and** all frame layers is refused (`alloc.c:428-433`, "Refusing to use composition"). Without a composition layer, partial allocations are valid (the plain run).
- **C.** An overlay or cursor plane refuses a layer if a still-unallocated layer that intersects it has a higher `zpos` ("has composited layer on top", `has_composited_layer_over`, `alloc.c:388-395`, helper at `alloc.c:218-250`). Only the primary plane is exempt.
- **D.** A new allocation replaces the best one only with a strictly higher score (`alloc.c:470`, `step->score > result->best_score`); the search stops early once the best score equals the best possible one. The score counts frame layers on planes, not the composition layer (`alloc.c:173-176`).
- **E.** `plane_apply` skips the layers' `zpos` property (`plane.c:395-399`, "We only use it (read-only)"), so the `rank + 1` shift of `zpos` is never written to a plane. This matters because the vc4 primary has an immutable `zpos` 0 (`vc4_plane.c:2765`).
- **F.** The default allocation timeout is 1 ms (`alloc.c:123`); `driver_real` passes `--timeout-ns`, default 60 s (`driver_real.c:932`). On a timeout `liftoff_output_apply` keeps the best valid allocation found so far.
- **G.** `plane_check_layer_fb` rejects a plane only when the framebuffer has the modifier flag **and** the plane's `IN_FORMATS` blob lacks the format/modifier pair; otherwise it returns true (`plane.c:319-367`). The composition framebuffer has no modifier flag, so the check passes on every plane regardless of the blob.

## 3. vc4 plane facts that decide it (read from source, `vc4_plane.c` at `stable_20250916`)

- **Format and modifier.** Every vc4 plane, primary, overlay and cursor, is created with the same format list (`vc4_plane_init`, `vc4_plane.c:2700-2722`: all `hvs_formats` except the HVS6-only ones on HVS5) and the same modifier list (T-tiled, SAND, `LINEAR`, `vc4_plane.c:2705-2711`). XR24 (`DRM_FORMAT_XRGB8888`) is the first `hvs_formats` entry (`vc4_plane.c:41-45`), and `vc4_format_mod_supported` returns true for XR24 with `DRM_FORMAT_MOD_LINEAR` (`vc4_plane.c:2616-2637`). So a linear XR24 buffer is acceptable on the primary plane. **Inferred** from this: the `IN_FORMATS` blob of every plane lists XR24 with linear, so rule G would pass even for an fb with the modifier flag.
- **Rotation.** The property offers `ROTATE_0 | ROTATE_180 | REFLECT_X | REFLECT_Y` on every plane (`vc4_plane.c:2743-2747`). `ROTATE_90` is offered by none, as the 2026-12-14 page (H3) and prediction row H3 say. Frame 24's layer 1 (`rot90`) therefore has no plane in any run.
- **Primary.** The primary plane has `zpos` immutable 0 (`vc4_plane.c:2765`); the primary is the last plane in libliftoff's list, because the list is sorted by `zpos` descending and the plain run used it last (`liftoff.out`: cursor 688 first, then overlays 292 down, then 91).

## 4. The difference from the RK3588 comp result (RK3588 comp page §5.2)

On the RK3588 (NanoPC-T6) the only primary on CRTC 81 is Cluster 33, which offers XR24 only with AFBC modifiers. So `plane_check_layer_fb` rejected the linear composition buffer there (the page infers this, from the framebuffer's modifier flag as `drmModeGetFB2` reports it, which differs from what `PROTOCOL-real.md` says about the add call), no allocation with the composition layer was valid, and libliftoff ended with no layer on a plane on frames 14, 15, 16, 34, `comp=-` (observed (nanopc-t6, 2026-12-14)). That is the page's own **inferred** reading; this page does not re-check it.

On vc4 the corresponding facts are the opposite: the primary 91 accepts linear XR24 (§3) and rule G passes either way. So:
- the composition layer **can** be placed here (rule A is met by 91);
- but on this frame set the plain run **never needed it** except on frame 24: libliftoff already placed every layer on planes on 33 of the 34 compared frames (even the 16-layer frame 34, which uses 91, overlays 149-292 and cursor 688), and rule B refuses the composition layer when every layer is placed.

So the RK3588 failure mode, "the composition layer cannot be placed, everything is composed", has no counterpart here. What the reTerminal can show, and the RK3588 could not, is a composition layer that **is** placed (frame 24).

**Why the other frames equal the plain run (inferred from rules A-E).** In the depth-first search, the composition layer has the highest priority (`alloc.c:752-757`, read from source), so at the primary-plane step it is tried first. Any allocation that holds it and all frame layers is refused (B), and any that holds it with some missing layer scores below n. A full allocation has score n and replaces a lower best (D). The first full allocation in search order is therefore the same one the plain run found: same planes, `composed=-`, `comp=-`. Pruning by the best possible score removes only subtrees that cannot beat the best. The `zpos` shift changes no comparison between frame layers and is never written (E). (This is an argument from the code, not a check by running it. Its weak points are §5 and §6.)

## 5. Prediction per frame

Columns: the libliftoff verdict and placement of the pre-fix plain run (observed (reterminal, 2026-12-14), from `liftoff.out`), the predicted comp run (**inferred** from §2-§4), and whether they differ. `advise` and the engine columns do not change (§1) and are not listed. A prediction of "same" covers plane choice as well as counts.

| Frame | Name | Plain (observed 2026-12-14) | Comp (predicted, inferred) | Plain vs comp |
| --- | --- | --- | --- | --- |
| 0 | `two-planes` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 1 | `rotate` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 2 | `move-0` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 3 | `move-900` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 4 | `move-1800` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 5 | `move-2700` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 6 | `a-over-b` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 7 | `b-over-a` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 8 | `alpha-plane` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 9 | `alpha-pixel` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 10 | `combo-1-layer-full` | accept, 1/1 | accept, 1/1, `comp=-` | same |
| 11 | `combo-2-layers` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 12 | `combo-3-layers` | accept, 3/3 | accept, 3/3, `comp=-` | same |
| 13 | `combo-4-layers` | accept, 4/4 | accept, 4/4, `comp=-` | same |
| 14 | `combo-5-layers` | accept, 5/5 | accept, 5/5, `comp=-` | same |
| 15 | `combo-6-layers` | accept, 6/6 | accept, 6/6, `comp=-` | same |
| 16 | `combo-7-layers` | accept, 7/7 | accept, 7/7, `comp=-` (timeout risk, §4) | same (at risk) |
| 17 | `combo-1-layer-partial` | accept, 1/1 | accept, 1/1, `comp=-` | same |
| 18 | `combo-plane-alpha-50` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 19 | `combo-argb-opaque` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 20 | `combo-blend-premultiplied` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 21 | `combo-blend-coverage` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 22 | `combo-upscale-2x` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 23 | `combo-downscale-2x` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 24 | `combo-rotate-90` | accept, 1/2 | accept, **0/2**, `comp=91` | **differs** |
| 25 | `combo-off-screen` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 26 | `combo-partly-off-screen` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 27 | `combo-nv12` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 28 | `combo-nv12-upscale-2x` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 29 | `combo-unsupported-format-HWLX` | skipped:unsupported-format | skipped:unsupported-format (as plain) | same |
| 30 | `zpos-distinct-3` | accept, 3/3 | accept, 3/3, `comp=-` | same |
| 31 | `zpos-inverted-3` | accept, 3/3 | accept, 3/3, `comp=-` | same |
| 32 | `zpos-sparse-3` | accept, 3/3 | accept, 3/3, `comp=-` | same |
| 33 | `zpos-bg-on-top-2` | accept, 2/2 | accept, 2/2, `comp=-` | same |
| 34 | `combo-16-layers-beyond-planes` | accept, 16/16 | accept, 16/16, `comp=-` | same |
Counts: 33 frames the same, 1 frame (24) different, frame 29 skipped in both. Frame 16 is the same only if the search finishes in time (§6).

### 5.1 Frame 24 `combo-rotate-90`, the one predicted difference (inferred)

- Plain (observed (reterminal, 2026-12-14)): `placed=1/2 planes=0:91,1:- composed=1`, `class=same-split` (layer 0, full screen, on primary 91; layer 1 rotated 90, on no plane).
- Comp, step by step:
  1. Layer 1 has no plane in any case (no plane offers rotate-90, §3). So an allocation is valid only if the composition layer is placed (B), and the composition layer is only allowed on a primary plane (A): on 91.
  2. With the composition layer on 91, layer 0 cannot go on 91, so it would need an overlay or the cursor. But layer 0 (`zpos` 1) is full screen and intersects layer 1 (`zpos` 2, dst 480,270,135,240), which stays unallocated. Rule C refuses layer 0 on every non-primary plane ("has composited layer on top").
  3. The only valid allocation is the composition layer alone on 91, score 0 (valid, best score starts at -1).
- Predicted line: `verdict=accept placed=0/2 planes=0:-,1:- composed=0,1 ... comp=91`. The final `TEST_ONLY` holds the composition framebuffer alone on 91, an XR24 1920x1080 buffer that the plain run's layer 0 already showed the plane accepts. So the kernel accepts it. The reason this is **inferred**: neither rule C's intersection test (`layer_intersects`) nor the kernel check was run.
- Class in `result.txt`: `advise_placed=1/2` against `liftoff_placed=0/2`, so **`advise-more-planes`** instead of `same-split` (`classify` in `real.rs`, greater count on `advise`). The class summary line of the comp run would read `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28`, if the other 33 frames behave as predicted. The five `liftoff-more-planes` frames (22, 23, 25, 28, 34) keep libliftoff's placement and so stay the same.
- This is the first frame on this board where libliftoff would give the composition layer a plane (`comp=91`). The RK3588 had `placed=0/2` on this frame in both runs with `comp=-` (RK3588 page §5.2, last paragraph).
- If the board instead shows `placed=1/2` with `comp=91`, rule C's premise is wrong (for example the intersection test treats the rotated layer's rectangle as not touching layer 0, which the frame's rectangles contradict). Then libliftoff put layer 0 on an overlay or the cursor under the composition layer.

### 5.2 Frames that need the same reading as the plain run

- **22, 23, 28** (scaled layer on cursor 688): libliftoff has no scaling rule and the kernel accepted 2x scaling on cursor 688 in the plain run. The comp run asks the same question in the same order; same result, `comp=-`, `liftoff-more-planes`. **Inferred.**
- **25** (wholly off-screen layer): libliftoff gives it 688 in the plain run, since `layer_is_visible` looks only at alpha and the framebuffer, not at the output's size (`layer.c:297-311`, read from source). Rule C does not trigger (the two layers do not intersect). Same.
- **27** (NV12 on cursor 688): NV12 linear is accepted on every vc4 plane (`vc4_format_mod_supported`, NV12 case, `vc4_plane.c:2637-2646`). Same.
- **34** (16 layers on 91, 149-292, 688): all placed, so the composition layer is refused by B. Same, `comp=-`.
- **29** (`HWLX`): the unknown fourcc stops the run before the composition buffer is made; the driver prints `skipped:unsupported-format ... comp=-` as the protocol says. Same.

## 6. Risks and what would falsify this page

- **Frame 16 `combo-7-layers` and the 60 s timeout (inferred, the largest risk).** The plain run needed 55.60 s of `apply` on this frame (observed (reterminal, 2026-12-14)) and the driver's timeout is 60 s (rule F). The comp run adds one more attempt of the composition layer at the last (primary) step of every branch that reaches it, so the search does at least as much work, and a clock that is slower by about 8 percent crosses the 60 s deadline. After a timeout libliftoff applies the best **valid** allocation so far, which with a composition layer can only be an allocation that places it on 91 and leaves layers on no plane. Then the line would read `placed=k/7` with `k<7` and `comp=91`, and frame 16 would join frame 24 as a difference. The prediction in §5 (same as plain) holds if the search finishes in time. Frame 15 (4.05 s in plain) and the others are well away from the limit. The reason the 7-layer frame is slow was **not checked**; the plain pages call it **inferred**.
- **Frame 34 (11.71 s in plain)** has room, but the same direction of risk, with a lower probability.
- **Timings** in general: the comp run's `apply_ns` is expected to be equal to or slightly above the plain run's on every frame; no figure is predicted. `ondemand` governor noise is larger than the extra attempt on small frames (**not measured**).
- **Falsified if** any frame other than 24 (and possibly 16, 34) shows `comp=` with a plane, or a different `planes=` list than the plain run on a fully placed frame. That would mean rule D's argument is wrong (for example the search order is not the one assumed), and the likely place to look is `output_choose_layers` and the plane order.
- **Falsified if** frame 24 shows `comp=-` with `placed=0/2` as on the RK3588: then the composition buffer was refused on 91 (a size or a pitch rule of the plane check, or the framebuffer check, G) and the vc4 side differs from §3.
- The kernel under test is `6.12.47`; the plane source was read at the matching tag, and the pre-fix run at `6.12.47` did not show a plane format refusal on XR24. A later `6.12.62` Pi 4 kernel gave the same verdicts on the plain frames (reTerminal page §5.2).
- The Rust columns were not predicted again: they come out of the unchanged plain path, but their plane lists depend on the same `MAX_PLANES` cut as before (two active CRTCs, 14 planes on CRTC 102, reTerminal page §5.1 frame 34). So the engine's refusal of frame 34 should recur.

## 7. Notes for the board run (for the planner, not done here)

- Read `liftoff.out`, not only `result.txt`, for `comp=`: frame 24 is the one line expected to carry a plane id.
- A plain run in the same session is the baseline; the pre-fix page's `liftoff.out` already exists (`placed` counts for all frames), so a rerun gives only the frame 16 timing as a new baseline.
- `driver_real`'s composition buffer is linear; nothing here needs the AFBC composition buffer item (that is an RK3588 question).
- Everything above is portability evidence only; no M1, M2 or M3 claim is made.
