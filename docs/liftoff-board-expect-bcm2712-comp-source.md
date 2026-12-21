# Prediction: the composition-layer (comp) run on the Raspberry Pi 5 (BCM2712 / HVS6), 2026-12-15

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read-from-source prediction, written **before** the plan item `board-rpi5-fixed` runs.
It says what `liftoff-composition-layer on` should change against the plain run on the Pi 5, frame by frame, so the board run can confirm or contradict it.
**Portability evidence only. No M1, M2 or M3 claim.** No board was touched for this page.

Tags: **read from source**, **observed** (a dated earlier page), **inferred** (reasoning or a host model, to be checked by the run).

Sources read:
- libliftoff `c4226a7` (v0.5.0) `alloc.c`, `plane.c`, `layer.c`, fetched by `build-liftoff*.sh` into the dependency cache.
- raspberrypi/linux branch `rpi-6.18.y`, `drivers/gpu/drm/vc4/vc4_plane.c` (the series of `6.18.50+rpt-rpi-2712` that the earlier pages name). The exact build was not checked: the tag of the board kernel was not read, only the branch head.
- `tools/liftoff-crosscheck/c/real/driver_real.c` and `PROTOCOL-real.md` ("Composition-layer opt-in"), `frames/board/rpi5-bcm2712.xcheck`.
- Earlier pages: `liftoff-board-rpi5-2026-11-29.md`, `liftoff-board-rpi5-rerun-2026-12-03.md` (plain runs, observed), `liftoff-board-expect-bcm2712-source.md`, `liftoff-board-nanopc-t6-2026-12-14-b.md` §5.2 (RK3588 comp result).

## 1. Result in one paragraph

- **The composition layer can be placed here.** The primary plane takes linear XR24 (§3), so unlike the RK3588 Cluster primary the check `plane_check_layer_fb` does not turn it away. This is the opposite of the RK3588 case, where `comp=-` and 0 of n placed on every frame with too many layers (inferred from source, to be confirmed).
- **Frames where all layers fit (all but, perhaps, frames 15, 16 and 24): the placement is unchanged and `comp=-`.** The Pi 5 has 18 planes on the output, so no frame of the file has more layers than planes. `check_alloc_valid` refuses the composition layer when every layer has a plane (read from source), so the final allocation is the plain one. What changes is the search, not the answer: libliftoff tries the composition layer on the primary first and explores that whole subtree before the plain allocation. `apply_ns` grows by 1 to 3 orders of magnitude from 4 layers up (§5).
- **Frames with "more layers than planes" do not exist on this board** (frame 34 has 14 layers and 17 usable planes besides the primary, observed 14/14 on 2026-11-29). The frames that behave like "more layers than planes" on the RK3588 are, here, those where the search runs out of time (§5): 7 layers certainly, 6 layers on the edge.
- **Frame 24 (`combo-rotate-90`) changes**: plain placed 1 of 2 (layer 0 on 83, the rotated layer composed); comp should place 0 of 2 and give the composition layer plane 83, `comp=83` (§4).

## 2. How libliftoff treats the composition layer (read from source, `alloc.c` c4226a7)

| # | Rule | Where |
|---|---|---|
| A1 | `check_layer_plane_compatible` refuses the composition layer on any plane that is not `DRM_PLANE_TYPE_PRIMARY` ("cannot put composition layer on non-primary plane"). | `alloc.c:397-405` |
| A2 | `check_alloc_valid`: with a composition layer set, an allocation that does not use it must place every visible layer ("Cannot skip composition"); one that uses it must leave at least one layer unplaced ("Refusing to use composition: all layers have been put in a plane"). | `alloc.c:414-433` |
| A3 | The composition layer sorts first (`layer_is_higher_priority` returns true for it). The planes are visited primary first, then overlays by descending `zpos`. So the first branch of the search is "composition layer on the primary". | `alloc.c:752-757`; `plane.c:128-150` |
| A4 | The composition layer is not scored (`score` and `remaining_scoring_layers` skip it). | `alloc.c:166-179`, `:1005-1008` |
| A5 | The search is depth first, with an early exit only when `best_score >= score + min(remaining layers, remaining planes)`. A refused leaf (A2) does not set `best_score`, so the exploration of the comp-on-primary subtree is not cut by a result that A2 refuses. | `alloc.c:484-520`, `:431-` |
| A6 | `DEFAULT_ALLOC_TIMEOUT_NSEC` is 1 ms, but `driver_real` sets `timeout_ns` to 60 s by default (`--timeout-ns`). On a deadline the layer loop `break`s: the search ends with the best allocation found so far. | `alloc.c:100-103`, `:513-518`; `driver_real.c:838`, `:932` |
| A7 | libliftoff never writes `zpos` (`plane.c` "We don't yet support setting the zpos property"). The composition layer's `zpos` 0 and the frame layers' `rank + 1` only steer the search order and the ordering checks. | `plane.c:396-399` |

## 3. The primary plane takes the composition buffer (read from source, vc4)

| # | Statement | Tag |
|---|---|---|
| V1 | `vc4_plane_init` builds one format list for every plane type (`hvs_formats`, minus HVS5-only entries below gen 5) and one modifier list; primary and overlays are not different. XRGB8888 is in the table. | read from source (`vc4_plane.c`, `vc4_plane_init`, `hvs_formats[]` first entry `DRM_FORMAT_XRGB8888`) |
| V2 | `vc4_format_mod_supported` accepts `DRM_FORMAT_MOD_LINEAR` for XRGB8888 (and ARGB8888, ABGR8888, XBGR8888, RGB565, BGR565, ARGB1555, XRGB1555), plus T_TILED on gen 5 and earlier. On gen 6 it refuses T_TILED and SAND64 only. | read from source (`vc4_plane.c`, `vc4_format_mod_supported`) |
| V3 | The composition buffer of `driver_real` is a dumb buffer, XR24, linear, no modifier flag, size of the mode (1920x1080) (`PROTOCOL-real.md`). So `plane_check_layer_fb` passes on the primary, and the `TEST_ONLY` for "composition layer alone on 83" should be accepted: it is one unscaled full-screen XR24 plane, the same kind of request as the plain run's layer 0 on 83 (observed accepted on 2026-11-29 and 2026-12-03, frame 10). | read from source (driver); inferred (the accept) |
| V4 | The primary has `zpos` fixed at 0, the same value the composition layer carries; libliftoff writes no `zpos` (A7), so there is no immutable-property write. | read from source (A7; `vc4_plane.c` `drm_plane_create_zpos_immutable_property` for the primary) |
| V5 | Resources: a comp layer on 83 plus up to 14 unscaled tiles uses 15 enabled planes with small pitches; unscaled RGB takes no LBM; UPM is per enabled plane and the 2026-11-28 ladder accepted 16 full-screen planes. No resource refusal is expected inside the comp subtree. | inferred (`liftoff-board-expect-bcm2712-source.md` L2, L4, P5) |

Comparison with the RK3588: there the primary (Cluster) lists XR24 only with AFBC modifiers, so a linear XR24 buffer is turned away before any `TEST_ONLY` and no allocation with the layer is valid (T6-b §5.2). Nothing of the kind exists in the vc4 list (V1, V2), so this difference is the first thing the Pi 5 run answers: **`comp=83` appears on at least one frame (24), and on 15 and 16 if the deadline is reached.**

## 4. Frame-by-frame prediction (all inferred; basis A1-A7, V1-V5 and the host model of §5)

Plain column: observed 2026-11-29 and 2026-12-03 (the two runs agree on every plane assignment). Comp column: predicted. `z` of the frame layers become rank+1 (PROTOCOL-real.md); the order is unchanged, so the assignments below keep the plain ones.

| Frames | Layers | Plain (observed) | Comp (predicted) | Why |
|---|---|---|---|---|
| 0-9 (`two-planes` to `alpha-pixel`) | 2 | placed 2/2, same planes as 2026-11-29 | **same**, `comp=-` | A2: all placed, comp refused. Search only grows from 3 to 156 commits. |
| 10 `combo-1-layer-full`, 17 `combo-1-layer-partial` | 1 | 1/1 on 83 | **same**, `comp=-` | as above |
| 11 `combo-2-layers`, 18-23, 25-28, 33 | 2 | 2/2 | **same**, `comp=-` | as above. 22, 23, 28 (scaled layer on 657) and 25, 26 (off-screen) keep their plain outcome; the comp layer does not touch them. |
| 12 `combo-3-layers`, 30, 31, 32 | 3 | 3/3 | **same**, `comp=-` | 21 commits become about 1650 |
| 13 `combo-4-layers` | 4 | 4/4 on 83, 261, 272, 657 | **same**, `comp=-` | about 290 commits become about 18600 |
| 14 `combo-5-layers` | 5 | 5/5 | **same**, `comp=-` | about 4300 commits become about 208000; completes well inside 60 s |
| 15 `combo-6-layers` | 6 | 6/6 on 83, 239, 250, 261, 272, 657 | **borderline.** Either the same with `comp=-` (search finishes), or 5/6 with `comp=83`, layer 0 (the full-screen one) composed | the model counts about 2.26 M commits for the full search against a 60 s deadline: at 25-30 µs per commit that is 56-68 s. A 5/6 result would be libliftoff's best at the deadline (A5, A6). |
| 16 `combo-7-layers` | 7 | 7/7 | **placed 6/7 with `comp=83`, layer 0 composed, `apply_ns` close to the 60 s timeout** | the full search is more than 25 times longer than for 6 layers (plain alone is 0.77 M commits, 19.4 s); the deadline ends it, with the best found: the composition layer on 83 and layers 1-6 on 657, 272, 261, 250, 239, 228. Layer 0 is composed. |
| 24 `combo-rotate-90` | 2 | 1/2 (layer 0 on 83, layer 1 composed) | **placed 0/2, `comp=83`, composed=0,1** | no plane takes the rotated layer (observed refusal); the plain result of 1 placed is now invalid by A2 (not all placed and no composition layer); the composition layer alone on 83 scores 0 and is valid (A2, V3). A change, and the one frame where the option is used. |
| 29 `combo-unsupported-format-HWLX` | 2 | skipped:unsupported-format | **same skip, `comp=-`** | skipped before libliftoff runs (PROTOCOL-real.md) |
| 34 `combo-14-layers-beyond-planes` | 14 | 14/14 on 83, 151-272, 657 | **same**, `comp=-` | the name says beyond planes but 18 planes reach the output; the model counts about 22 k commits for comp against 128 k for plain, the comp subtree is cut early by the zpos checks. |

The last paragraph of §1 is the answer to "frames with more layers than planes": there are none on this kernel. If a frame did exceed 17 overlays, the composition layer on 83 would be accepted and a partial allocation would become valid, which is the RK3588 situation reversed (inferred, not testable with this file).

## 5. Host model of the search (inferred; not a measurement)

To get the commit counts above, the allocation loop of `alloc.c` (A1-A5, with the zpos and composited-layer-over checks) was re-implemented in a throwaway script in scratch space, and not committed. It assumes every `TEST_ONLY` is accepted except the rotated layer of frame 24, the plane list of the 2026-12-03 run (83, then 657 at `zpos` 17, then 272 down to 107), the frame file's rectangles and `z`.

Check against observed plain runs (2026-12-03): the model's plain plane assignment equals the observed one on every frame tested, and commits times 25-32 µs matches the observed `apply_ns` within about 30 % on the long ones:

| Frame | Model commits (plain) | Observed `apply_ns` (2026-12-03) | ns per model commit |
|---|---|---|---|
| 13 (4 layers) | 293 | 8.67 ms | 29.6 k |
| 14 (5 layers) | 4327 | 107.6 ms | 24.9 k |
| 15 (6 layers) | 60073 | 1.39 s | 23.2 k |
| 16 (7 layers) | 771495 | 19.43 s | 25.2 k |
| 34 (14 layers) | 127872 | 4.10 s | 32.1 k |

Predicted comp commits and times (same 25-32 µs per commit, inferred):

| Frame | Plain commits | Comp commits | Comp `apply_ns`, predicted |
|---|---|---|---|
| 0-9, 11, 18-23, 25-28, 33 (2 layers) | 3 | 156 (308 on frame 25) | 4-6 ms |
| 10, 17 (1 layer) | 1 | 19 | well below 1 ms |
| 12, 30-32 (3 layers) | 21 | about 1650 | 40-50 ms |
| 13 (4 layers) | 293 | 18605 | 0.5-0.6 s |
| 14 (5 layers) | 4327 | 208550 | 5-7 s |
| 15 (6 layers) | 60073 | 2255832 | 56-68 s, deadline 60 s |
| 16 (7 layers) | 771495 | far above the deadline | about 60 s (the timeout) |
| 24 (rotate) | 1 | 2 | well below 1 ms |
| 34 (14 layers) | 127872 | 21638 | about 0.7 s |

Limits: the model has no kernel refusal beyond the rotated layer; a refused commit would add to the count and reshape the search. The per-commit cost rises with the number of enabled planes in a request (27.6 to 45 µs for the last `TEST_ONLY` in the plain runs), so the comp subtree, with its extra full-screen plane, may cost somewhat more per commit than the plain one; that moves the 60 s edge of frame 15 and cannot be settled here. Timing numbers are single runs on a board of unknown load.

## 6. What the board run should show (checklist for `board-rpi5-fixed`)

1. `comp=` is `-` on frames 0-14, 17-23, 25-34 (29 skipped), and `comp=83` on frame 24 and on frame 16 (and perhaps 15). If `comp=-` stays on 24, the primary refused the composition buffer and §3 is wrong.
2. `placed=` equals the plain run on all frames except 24 (`0/2`), 16 (`6/7`) and perhaps 15 (`5/6`).
3. `apply_ns` grows with the layer count as in §5; frame 16 near the 60 s `--timeout-ns` is the signature of the deadline. A frame 16 that finishes in under 30 s would contradict A5 or the model.
4. The two runs together separate "the composition layer works on vc4" (frame 24) from "it was never needed" (the other frames).
5. The `advise` and engine columns do not change between plain and comp (PROTOCOL-real.md: the opt-in is for the C driver only); the class counts of the plain run can move only on frames 15, 16 and 24, where libliftoff places fewer layers (`advise-more-planes` or `same-split` becomes `advise-more-planes`; `liftoff-more-planes` on 16 does not apply because `advise` places 7/7).
   (inferred)

## 7. Open points

- The kernel build on the board was not pinned to a commit here; V1-V3 rest on the branch head of `rpi-6.18.y`. The 2026-11-29 page names `6.18.50+rpt-rpi-2712`.
- The recorded `IN_FORMATS` list of the board is not read on this page (no board access); the topology file lists XR24 with modifier 0 on the primary (frame file header), which agrees with V1, V2.
- The model's `TEST_ONLY` all-accept assumption and the 25-32 µs per commit are inferred (§5).
