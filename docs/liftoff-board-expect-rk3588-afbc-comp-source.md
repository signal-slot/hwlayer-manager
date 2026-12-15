# Prediction: the composition-layer run with an AFBC composition buffer on the NanoPC-T6 (RK3588 / VOP2), 2026-12-15

Read-from-source prediction, written **before** the plan item `t6-afbc-comp` runs.
It says what libliftoff `c4226a7` in `driver_real` should answer on the NanoPC-T6 for every one of the 35 frames of `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` when the frame file carries `liftoff-composition-layer on` and `liftoff-composition-modifier 0x0800000000000041`, so the board run can confirm or contradict it.
**Portability evidence only. No M1, M2 or M3 claim.** No board was touched for this page, nothing was run, and no speed claim is made (`apply_ns` and `test_ns` are not predicted).

Companion pages in the same style: [`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md) (plain run), [`liftoff-board-expect-bcm2712-comp-source.md`](liftoff-board-expect-bcm2712-comp-source.md) (comp run on another SoC), [`liftoff-afbc-composition-buffer-design.md`](liftoff-afbc-composition-buffer-design.md) §5 and §8 (the design this page extends from 5 frames to 35).

Tags: **read from source** (file and lines), **observed** (a dated board page; comparison only), **inferred** (reasoning, to be checked by the run).

Sources read:
- libliftoff `c4226a7` (`c4226a79b7a52f59bb51789b1eda112658609125`, the pin of `tools/liftoff-crosscheck/build-liftoff.sh`), cloned on 2026-12-15 into `$CONNECTED_DEPS_DIR/liftoff-src/src`: `alloc.c`, `plane.c`, `layer.c`. Line numbers below are of those files.
- `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (35 frames, topology and buffers), `tools/liftoff-crosscheck/fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt` (the 2026-12-13 probe, lines 9-10 for plane 33).
- `tools/liftoff-crosscheck/c/real/driver_real.c` at this tip (the opt-in has landed: lines 1056-1145 make the composition buffer and layer; 936-946 print a skipped frame; 1165-1215 apply, final commit and print `comp=`).
- `tools/liftoff-crosscheck/src/real.rs:1070-1100` (`classify`).
- Board pages: [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) (plain and linear-comp runs, observed 2026-12-14) with its `run-plain/` and `run-comp/` files.
- The kernel side (ADDFB2 and `TEST_ONLY` checks of AFBC on rockchip, `v6.18.55`) is **not re-read**: it is taken from design §3, with the design's own tags.

## 1. Result in one paragraph

- **Frames 14, 15, 16 and 34 should change** against the linear-comp run of 2026-12-14: libliftoff should place the 4 top layers on Esmart 57, 63, 69, 75 and give the composition layer primary 33 (`placed=4/n`, `comp=33`), where the linear buffer gave `placed=0/n`, `comp=-` (inferred; §3).
- **Frame 24 should change**: `placed=0/2`, `comp=33`, both layers composed (inferred; §3).
- **The other 30 frames should not change** (frame 29 stays skipped): same planes as the 2026-12-14 runs, `comp=-` (inferred from `alloc.c`, §3, and from the observed assignments).
- **Classes against `advise`:** the class counts of the plain run return: 14, 15, 16 and 34 turn from `advise-more-planes` (comp, linear) back to `liftoff-more-planes` (advise 3 placed against libliftoff 4). The comp plane is not counted in `placed` (`real.rs:1087-1093` compares the two `placed` counts only). Frame 24 stays `advise-more-planes` (advise 1 placed, libliftoff 0). Predicted counts: `same-split` 28, `liftoff-more-planes` 5 (14, 15, 16, 25, 34), `advise-more-planes` 1 (24), `not-compared(liftoff-skipped)` 1 (29). (inferred)
- All of it depends on one kernel answer: that `TEST_ONLY` accepts the AFBC XR24 composition buffer alone on 33, and then together with 4 linear Esmart layers. §5 lists what each other answer would look like.

## 2. What the prediction rests on

### 2.1 libliftoff `c4226a7` (read from source)

| # | Statement | Where |
|---|---|---|
| S1 | Planes are listed primary first, then the others from the highest `zpos` to the lowest. On this board: 33 (primary), then 75, 69, 63, 57, 51, 45 (plane `zpos` 7, 6, 5, 4, 3, 2). Plane 39 has `outputs=0x0`: it is either not registered for CRTC 81 (`driver_real` registers by `possible_crtcs` unless `REG_ALL`) or skipped by `check_plane_output_compatible` (`alloc.c:484-486`), so it never takes a layer. | `plane.c:133-148`; frame file header and plane lines; `driver_real.c:953-970` |
| S2 | The composition layer is the highest priority layer, so it is the first layer tried on the first plane (33). | `alloc.c:747-757` |
| S3 | The composition layer is refused on any plane that is not primary. | `alloc.c:397-405` |
| S4 | `plane_check_layer_fb`: with a FB that has `DRM_MODE_FB_MODIFIERS` in its `GETFB2` flags and a plane with an `IN_FORMATS` blob, the (format, modifier) pair must be in the blob, else the plane is passed over after `layer_add_candidate_plane` and before any `TEST_ONLY`. The linear XR24 buffer fails this on 33, 45 and 51; XR24 with `0x0800000000000041` passes on 33, 39, 45, 51. | `plane.c:319-367`; `alloc.c:544-548`; probe fixture lines 9-14 |
| S5 | `check_alloc_valid`: with a composition layer, an allocation that does not use it must place every visible layer; one that uses it must leave at least one layer unplaced. A leaf is kept only if its score beats `best_score`, which starts at -1. The composition layer does not score. | `alloc.c:166-179`, `:410-438`, `:470-479`, `:1113` |
| S6 | A layer cannot go on a non-primary plane while another, unallocated layer that intersects it has a higher `zpos` (`has_composited_layer_over`). Intersection is strict: touching edges do not intersect. | `alloc.c:217-245`, `:389-395`; `layer.c:223-242` |
| S7 | The search is depth first, plane by plane, and the first leaf with the best score is kept (a later leaf must be strictly better). It stops early when `best_score >= score + min(remaining layers, remaining planes)`. | `alloc.c:470-523`, `:442-460` |
| S8 | `driver_real` gives frame layers `zpos` = rank + 1 and the composition layer `zpos` 0 when the opt-in is on (`zpos` = rank without it). libliftoff writes no `zpos`; the values order the search only. | `driver_real.c:1071-1073`, `:1113`, `:1140` |

### 2.2 The RK3588 side (read from the frame file, the probe fixture, the design)

| # | Statement | Tag |
|---|---|---|
| R1 | The only primary plane on CRTC 81 is 33 (Cluster0-win0). Its `IN_FORMATS` list has XR24 with `0x…001`, `0x…041` and `0x…011` and no linear pair; the Cluster planes 45 and 51 have the same lists; the Esmart planes 57-75 list linear (`0x0`) only. The fixture cuts each Cluster list at 32 pairs; the kernel's full list is 9 AFBC entries, all 16x16 (design §4). | read from the repo (fixture lines 9-24; frame file `format` lines); read from source (design §4, VOP2REG 203-238) |
| R2 | So linear frame layers can use only 57, 63, 69, 75 (4 planes). The plain run already placed at most 4 layers on this board. | read from source (S4, R1); observed (nanopc-t6, 2026-12-14, `run-plain/liftoff.out`) |
| R3 | The AFBC composition buffer: XR24, 1920x1080, one dumb buffer of 1920 x 1105 pixels (8486400 bytes, pitch 7680), added with `DRM_MODE_FB_MODIFIERS` and the modifier. `GETFB2` reports the modifier with the flag. | read from source (design §6.2, §5); the landed code (`driver_real.c:736-790`) |
| R4 | A `TEST_ONLY` commit reaches only `atomic_check`; the atomic check has no AFBC-specific rule and `rockchip_vop2_mod_supported` accepts XR24 with a modifier in the plane's own list. | read from source, as relayed by design §3.2 (kernel `v6.18.55`, not re-read here); the board kernel is a distribution build whose patches were not read (inferred equal) |
| R5 | Plain and linear-comp observed assignments (frame by frame): `run-comp/liftoff.out` of 2026-12-14. On the 31 frames other than 14, 15, 16 and 34 plain and comp are identical (`compare-plain-comp.md`). | observed (nanopc-t6, 2026-12-14) |

## 3. The argument, in three cases (inferred from S1-S8, R1-R5)

**Case A: every layer fits on 57-75 in the plain run (frames 0-13, 17-23, 25-28, 30-33).**
The first branch of the search puts the composition layer on 33 (S2). If the kernel accepts it, the subtree below holds only leaves that use the composition layer, and S5 refuses the ones that place all `n` layers; the best one places at most `n-1`, so `best_score` is at most `n-1` after that subtree. The next branch skips 33 and runs the plain search; its first leaf with `n` placed has score `n > n-1`, is valid (S5, composition not used) and replaces whatever the subtree found. The search order inside that branch is the plain run's, since the composition layer cannot go on a non-primary plane (S3) and does not change `has_composited_layer_over` (its `zpos` 0 is below every frame layer, S6, S8). The early exit (S7) cannot cut the path to the `n`-leaf, because on that path `best_possible_score >= n > n-1`. So the final allocation is the plain one and `comp=-`. If the kernel refuses the composition layer on 33, the subtree is empty and the result is the same. Either way the answer equals the linear-comp run of 2026-12-14 (observed, R5), which is what the table gives.

**Case B: more layers than usable planes (frames 14, 15, 16, 34).**
A plain allocation with fewer than `n` layers is invalid when a composition layer is set and unused (S5). The only valid leaves are those that use the composition layer, so with a linear buffer (refused on 33 by S4) there are none and libliftoff gave `0/n`, `comp=-` (observed 2026-12-14). With the AFBC buffer, S4 lets the composition layer onto 33, and the subtree below it can place layers on 75, 69, 63, 57 only (R2): at most 4, valid because 4 < n. The first leaf with 4 is kept (S7). Its layers are those the plain run placed (observed, R5): the search order in the subtree is the plain order, with the composition layer fixed on 33. These are the layers the composed ones lie under (see §4, "layers composed under a placed layer").

**Case C: frame 24, `combo-rotate-90` (a layer no plane takes).**
Layer 1 is rotated; on this board no plane takes it (observed: `placed=0/2` in the plain run, and the plain run's best was 0, not 1: layer 0 lies under the unplaced layer 1, which has a higher `zpos` and intersects it, so S6 refuses layer 0 on every non-primary plane; the only primary plane takes no linear buffer, S4). With the AFBC composition layer on 33, the leaf "composition layer alone" has score 0, uses the composition layer and leaves 2 layers unplaced: valid (S5), and better than -1. Layer 0 still cannot go on 57-75 for the same S6 reason. So `placed=0/2`, `comp=33`.

## 4. Frame-by-frame prediction (all 35 frames; every row inferred)

Columns: **planes** is libliftoff's `planes=` field (layer:plane); **composed** the layers libliftoff leaves to composition; **comp** the composition layer's plane; **verdict** the driver's final `TEST_ONLY`; **class** the class against `advise` (`real.rs:1070-1100`), with `advise` placed taken from `run-comp/result.txt` of 2026-12-14 (observed; `advise` is not changed by the opt-in). **Basis** names the cases of §3. **§8?** says whether design §8 gives the row: `listed` (named in §8's table), `group` (in a group row of §8's table), `no` (not in §8). "Changed" rows are in **bold**.

Every row is **inferred**. Rows that repeat an observed answer (the "same" rows) say so in the basis: the tag is still inferred, because the AFBC run itself has not happened.

| Frame | Name | n | placed= | planes | composed | comp= | verdict | class | Basis | §8? | Tag |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A; same as comp 2026-12-14 | group | inferred |
| 1 | `rotate` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 2 | `move-0` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 3 | `move-900` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 4 | `move-1800` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 5 | `move-2700` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 6 | `a-over-b` | 2 | 2/2 | 0:75,1:69 | - | `-` | accept | `same-split` | A | group | inferred |
| 7 | `b-over-a` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 8 | `alpha-plane` | 2 | 2/2 | 0:75,1:69 | - | `-` | accept | `same-split` | A | group | inferred |
| 9 | `alpha-pixel` | 2 | 2/2 | 0:75,1:69 | - | `-` | accept | `same-split` | A | group | inferred |
| 10 | `combo-1-layer-full` | 1 | 1/1 | 0:75 | - | `-` | accept | `same-split` | A (n = 1: the composition subtree has one leaf, score 0, replaced by score 1) | group | inferred |
| 11 | `combo-2-layers` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 12 | `combo-3-layers` | 3 | 3/3 | 0:63,1:69,2:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 13 | `combo-4-layers` | 4 | 4/4 | 0:57,1:63,2:69,3:75 | - | `-` | accept | `same-split` | A; all 4 usable planes used, so the composition subtree can place at most 3 | group | inferred |
| **14** | `combo-5-layers` | 5 | **4/5** | **0:-,1:57,2:63,3:69,4:75** | **0** | **`33`** | accept | **`liftoff-more-planes`** (advise 3, libliftoff 4) | B; layers 1-4 are 4 tiles that do not intersect each other, layer 0 (full screen) lies under all of them | listed | inferred |
| **15** | `combo-6-layers` | 6 | **4/6** | **0:-,1:-,2:57,3:63,4:69,5:75** | **0,1** | **`33`** | accept | **`liftoff-more-planes`** (advise 3, libliftoff 4) | B; 5 tiles that do not intersect each other, 4 planes: which tile is left out is not forced (§6, U2) | listed | inferred |
| **16** | `combo-7-layers` | 7 | **4/7** | **0:-,1:-,2:-,3:57,4:63,5:69,6:75** | **0,1,2** | **`33`** | accept | **`liftoff-more-planes`** (advise 3, libliftoff 4) | B; 6 tiles, edges touch but do not intersect (strict test, S6); which 4 is not forced (§6, U2) | listed | inferred |
| 17 | `combo-1-layer-partial` | 1 | 1/1 | 0:75 | - | `-` | accept | `same-split` | A (n = 1) | group | inferred |
| 18 | `combo-plane-alpha-50` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 19 | `combo-argb-opaque` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 20 | `combo-blend-premultiplied` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 21 | `combo-blend-coverage` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 22 | `combo-upscale-2x` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 23 | `combo-downscale-2x` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| **24** | `combo-rotate-90` | 2 | **0/2** | 0:-,1:- | **0,1** | **`33`** | accept | `advise-more-planes` (advise 1, libliftoff 0; unchanged) | C | listed | inferred |
| 25 | `combo-off-screen` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `liftoff-more-planes` (advise placed fewer; unchanged) | A | group | inferred |
| 26 | `combo-partly-off-screen` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 27 | `combo-nv12` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 28 | `combo-nv12-upscale-2x` | 2 | 2/2 | 0:69,1:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 29 | `combo-unsupported-format-HWLX` | 2 | 0/2 | 0:-,1:- | - | `-` | `skipped:unsupported-format` | `not-compared(liftoff-skipped)` | skipped by `buffer_unsupported` before any buffer is made (`driver_real.c:989-993`, `:936-946`); neither the comp buffer nor libliftoff runs | listed | inferred |
| 30 | `zpos-distinct-3` | 3 | 3/3 | 0:63,1:69,2:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 31 | `zpos-inverted-3` | 3 | 3/3 | 0:75,1:69,2:63 | - | `-` | accept | `same-split` | A | group | inferred |
| 32 | `zpos-sparse-3` | 3 | 3/3 | 0:63,1:69,2:75 | - | `-` | accept | `same-split` | A | group | inferred |
| 33 | `zpos-bg-on-top-2` | 2 | 2/2 | 0:75,1:69 | - | `-` | accept | `same-split` | A | group | inferred |
| **34** | `combo-8-layers-beyond-planes` | 8 | **4/8** | **0:-,1:-,2:-,3:-,4:57,5:63,6:69,7:75** | **0,1,2,3** | **`33`** | accept | **`liftoff-more-planes`** (advise 3, libliftoff 4) | B; neighbouring tiles overlap (x step 213 < 240, y step 120 < 135), so by S6 a tile goes on a plane only after the next one is on a plane: the only 4-set is layers 4-7 | listed | inferred |

Planes and classes on the "same" rows are the observed 2026-12-14 values: planes from `run-comp/liftoff.out`, classes from the comp column of page `-b` §5 (observed (nanopc-t6, 2026-12-14)). The assignments on frames 14, 15, 16 and 34 copy the plain run's `liftoff.out` (observed (nanopc-t6, 2026-12-14)); that the AFBC run repeats them is the inference of case B.

Predicted counts of the whole file: `placed=` unchanged on 31 of 35 frames against the 2026-12-14 comp run; `comp=33` on 5 frames (14, 15, 16, 24, 34); `comp=-` on 30. Class counts: see §1.

**Layers composed under a placed layer (frames 14, 15, 16, 34).** The composed layers (the full-screen layer 0, and on 15, 16, 34 the lowest tiles) are blended into the composition layer on 33. 33 has `zpos` 0, below every Esmart plane, so every composed layer ends up under every placed one. This is the order libliftoff wants: S6 forbids the opposite (a composed layer above a placed one it intersects). It holds for 14, 15 and 16 because the full-screen layer 0 has the lowest `zpos` and no composed tile intersects a placed one; it holds for 34 because the placed layers are exactly the top 4. This is read from the frame file and S6; it is not something design §8 states.

## 5. Other outcomes the run can give (inferred), and what each would mean

| Run shows | On which frames | Meaning |
|---|---|---|
| `skipped:addfb-EINVAL` (or `skipped:dumb-*`, `skipped:comp-layout`) and a `composition-fb:` stderr line | every frame except 29 | the kernel or the layout refuses the dumb-backed AFBC buffer at ADDFB2 (design §8 (a)); nothing about libliftoff is learned; class `not-compared(liftoff-skipped)` on all 35 |
| `placed=0/n`, `comp=-` on 14, 15, 16, 24, 34, as on 2026-12-14 | those 5 | the `TEST_ONLY` with the composition layer alone on 33 was refused (libliftoff's `--verbose` log names it, design §8 (b)); all other frames unchanged |
| `placed=k/n` with `k` from 0 to 3, `comp=33` on 14, 15, 16, 34 | those 4 | the composition layer alone is accepted on 33 but the kernel refuses some combinations of 33 and Esmart layers (a VOP2 limit that the design did not read); `k` shows how many layers it takes |
| `comp=33` on a frame other than 14, 15, 16, 24, 34 | any | contradicts case A: S5 or the search model is wrong |
| `comp=-` and `placed=4/n` on 14, 15, 16, 34 | those 4 | contradicts S5 (libliftoff would then have kept an invalid partial allocation) |

## 6. Which frames design §8's argument does not settle

Design §8 names frames 14, 15, 16, 24 and 34 and puts the other frames in one group row ("unchanged, `comp=-`"). The group row follows from S5 (case A) but §8 does not show that the search order inside the plain branch is untouched, which §3 does. What §8 leaves open, and what stays open here:

- **U1, all frames: the kernel's answer.** Everything that changes (14, 15, 16, 24, 34) rests on `TEST_ONLY` accepting an AFBC XR24 1920x1080 plane on Cluster0 (alone, and with up to 4 linear Esmart layers). Source for this is design §3.2 only (R4); no `TEST_ONLY` of that request was ever sent on this board. The 30 unchanged frames do not depend on it (case A holds with or without it).
- **U2, frames 15 and 16: which tiles are placed.** The tiles do not intersect each other, so S6 does not force the choice among them: layer 0 is forced out (it needs all tiles allocated, which takes 6 or 7 planes), but 4 of the 5 (frame 15) or 4 of the 6 (frame 16) tiles are equally valid and tie on score. The page copies the plain run's choice (the 4 highest layers) because the search order inside the subtree is the plain order (S7); that is an inference from the order of the search, not a rule. Frame 14 has exactly 4 tiles and frame 34 has a forced set (overlap chain), so those two are not affected.
- **U3, frame 34: the overlap chain.** The unique 4-set {4, 5, 6, 7} follows from S6 and the frame file's rectangles. The frame reuses buffers (6 at layers 1 and 7) with different rectangles; that does not matter to S6. Not settled by §8, which says "the top 4 layers by zpos".
- **U4, frame 24: the cause of "layer 1 has no plane".** The page uses the observed fact (plain `placed=0/2`), not a reason. If a kernel change made the board take a rotated layer on some plane, 24 would no longer be the "composition layer alone" case.
- **U5, frames 25 and 26 (layers partly or wholly outside the screen).** Case A gives the plain answer for them, and the plain run placed both layers (observed). Only the number of `TEST_ONLY` commits libliftoff spends in the composition subtree depends on how the kernel answers there; this page does not predict it.
- **U6, the verdict field on the changed frames.** `verdict=accept` assumes the driver's last `TEST_ONLY` (the whole request after `liftoff_output_apply`) is accepted like the best leaf's request; `driver_real` sends one more commit after `liftoff_output_apply` (`driver_real.c:1165-1172`) with the whole request, including the disabled planes. The plain run's frames 14-16 and 34 show that for linear layers; for AFBC plane 33 it is untested.
- **U7, the early exit.** S7's early exit uses `remaining_compatible_planes`, which counts 45 and 51 although they take no linear layers (S4). This makes the search longer than necessary and is the reason timings are not predicted; it does not change the result.
- **Not covered:** the order of libliftoff's `TEST_ONLY` commits, their count, and `apply_ns` / `test_ns` (no speed claim); the contents of the buffer (zero-filled, never committed, no `TEST_ONLY` reads it, design §3.2); other modifiers than `0x0800000000000041`; the `--verbose` log (would show `test-only commit failed (...)` for a refused branch).

## 7. Checklist for the board run

1. stderr of `driver.err` starts with `composition-modifier: 0x0800000000000041` and has no `composition-fb:` line (a `composition-fb:` line means the §5 first row).
2. `comp=33` on exactly frames 14, 15, 16, 24, 34 and `comp=-` elsewhere (29 is `skipped:unsupported-format` with `comp=-`).
3. `placed=` 4/5, 4/6, 4/7, 4/8 on 14, 15, 16, 34, with `planes=` as in the table, and `0/2` on 24 with `comp=33`.
4. The 30 unchanged frames equal `run-comp/` of 2026-12-14 in every non-timing field (`scripts/liftoff-real-compare.py` against it).
5. Class counts as in §1 (`liftoff-more-planes` 5, `advise-more-planes` 1). The `advise` and engine fields do not change (the opt-in is for the C driver only).
6. If 1-3 fail, §5 says which kernel step to look at first, and a `--verbose` plain run of the failing frame tells the plane and errno.

All statements about the board's answer on this page are inferred. The board run, not this page, is the evidence. Portability evidence only; no claim for M1, M2 or M3.
