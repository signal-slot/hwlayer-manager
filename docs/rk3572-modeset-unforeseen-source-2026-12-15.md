# RK3572 libliftoff `liftoff-modeset on`: the items the prediction did not foresee, read from source (2026-12-15)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-15 for item rk3572-modeset-unforeseen-source of plan #457. It explains, one by one, the four items that §7 of the board page [`liftoff-board-ok3572-c-2026-12-15.md`](liftoff-board-ok3572-c-2026-12-15.md) ("the page", not edited here) lists as not foreseen by the read-from-source prediction [`liftoff-board-expect-rk3572-modeset-source.md`](liftoff-board-expect-rk3572-modeset-source.md) ("the prediction", not edited here).
**No board was used and nothing was run on a device.** This page reads source and the page's raw files (`liftoff-board-ok3572-c-2026-12-15/`) only. The run it explains is portability evidence only: it is outside milestones M1 to M3, and no M1, M2 or M3 claim is made here.

Sources read:
- libliftoff at `c4226a7` (`c4226a79b7a5`, the driver's pin): `alloc.c`, `plane.c`, and for two helpers `layer.c` and `device.c`.
- Linux `v6.12` (mainline tag, only the files named): `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`, `drivers/gpu/drm/drm_atomic_helper.c`, `drivers/gpu/drm/drm_atomic.c`, `drivers/gpu/drm/drm_atomic_uapi.c`, `drivers/gpu/drm/rockchip/rockchip_drm_fb.c`, `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c`, `include/drm/drm_atomic.h`.
- This repository, read only: `tools/liftoff-crosscheck/c/real/driver_real.c` at **`70a950d76cb6`** (the commit the board binaries were built from, page §1 and §8), with the same lines on the current tip given where they moved. Also `tools/liftoff-crosscheck/src/real.rs`, `src/main.rs` and `src/xcheck.rs` for item 3.

The board runs the Forlinx vendor kernel `6.12.58`, whose source is not public and was not read. Mainline `v6.12` has no RK3572 data (`rockchip_vop2_reg.c` matches only `rk3566-vop`, `rk3568-vop` and `rk3588-vop`, lines 477-483), no `DRM_PLANE_TYPE_CURSOR` window and no "is invisible" message, so every statement about what the **vendor** driver does is tagged **inferred**, and the places where it must differ from mainline are named in §1.

Tags, as in the prediction: **read from source** (file, function and line in the named version), **inferred**, **not measured**, and **observed (ok3572-c, DATE)** for figures quoted from the page or its raw files.

## 0. Method: a host-side model of the search (2026-12-15)

The kernel log has no frame number, so the per-frame attribution below comes from a model, not from the board. I wrote a small Python model (scratch, not committed) of libliftoff's `output_choose_layers` (`alloc.c` 456-592, with `check_layer_plane_compatible` 331-408, `check_alloc_valid` 411-439, `calculate_best_possible_score` 442-453 and the layer order of `layer_is_higher_priority` 747-801). It is driven by the frames of the run's own frame copies (`modeset/ok3572-c-rk3572-modeset.xcheck` and `modeset-comp/ok3572-c-rk3572-modeset-comp.xcheck` in the page's raw directory). It assumes this kernel answer to each `TEST_ONLY` commit:

- planes are checked in plane-index order 59, 77, 149, 167, 184 (Esmart0, Cursor0, Cluster0, Cluster1, Msmart0), and the check stops at the first plane that fails (§1 K2, K3);
- a plane whose layer lies wholly outside 1920x1080 prints one `<window> is invisible(...)` line and passes (K4);
- Cursor0 with a source wider or higher than 256 prints one `Invalid source: WxH. max input: 256x256 at Cursor0` line and fails (K5);
- refusals that print nothing on this board: scaling on Cursor0, NV12 on Cursor0 and the 90 degree rotation (silent, as on 2026-12-13);
- `driver_real` adds one final `TEST_ONLY` commit of the chosen allocation (D3).

Plane order for libliftoff: primary 59, then 77, 184, 167, 149 (plane `zpos` 9, 6, 4, 1, the frame file's `zpos_now`; `plane.c` 129-146). Layer `zpos` is as `driver_real` sets it (D1, D2).

**Result of the model (inferred; compared with observed (ok3572-c, 2026-12-15)):**
- **Placements.** It gives the observed placement and `comp=` of all 34 answered frames in both the modeset and the modeset+comp run.
- **Kernel lines.** It gives exactly 16 kernel lines for the modeset run and 42 for the modeset+comp run, **in the observed order**, line for line against `dmesg-session.txt` (lines 1164-1179 and 1212-1253 of that boot). Every message text and window name matches.

So the explanations below are tagged **inferred** where they rest on the model's attribution, and **read from source** where they cite a code path.

## 1. Source facts used (2026-12-15)

| # | Fact | Tag |
| --- | --- | --- |
| L1 | **Layer order.** At the first `liftoff_output_apply` of a new output every layer has `current_priority` 0. `update_layers_order` (`alloc.c` 804-837, called from `reuse_previous_alloc` 850) sorts by `layer_is_higher_priority` (747-801): the composition layer always first (753-757), then by higher `zpos`. So the search tries the composition layer before any frame layer, and frame layers from the top down. | read from source (`alloc.c`) |
| L2 | **Visibility ignores geometry.** `layer_is_visible` (`layer.c` 297-311) looks only at `alpha == 0` and the FB. A layer at `CRTC_X=1936` on a 1920-wide mode is "visible" to libliftoff and is offered to every plane. `layer_intersects` (`layer.c` 230-242) uses the raw rectangles, so frame 25's off-screen layer intersects nothing. | read from source (`layer.c`) |
| L3 | **Validity is judged only at a leaf.** `check_alloc_valid` (`alloc.c` 411-439) runs only when the last plane has been passed (`output_choose_layers` 469-481). There it refuses (a) a non-composited allocation that leaves a layer without a plane ("Cannot skip composition", 418-424) and (b) a composited allocation that places every layer ("Refusing to use composition", 428-434). The source's own TODO at 416-417 says: "find a way to fail earlier, e.g. when the number of layers exceeds the number of planes". | read from source (`alloc.c`) |
| L4 | **Pruning.** A node gives up only when `best_score >= score + min(remaining layers, remaining compatible planes)` (`alloc.c` 516-523, 442-453). The bound does not know about L3. | read from source (`alloc.c`) |
| L5 | **A trial is one commit with the whole path.** For each candidate, `plane_apply` (`plane.c` 370-) appends the layer to the request that already holds every assignment of the current path. All registered planes were disabled up front (`alloc.c` 1064-1079). Then `device_test_commit` (`device.c` 103-125, called at `alloc.c` 549) sends it `TEST_ONLY` with the caller's flags. A layer that was accepted higher up the path is therefore in **every** deeper trial's request. | read from source (`alloc.c`, `plane.c`, `device.c`) |
| L6 | **Rules that refuse before a commit.** "layer zpos under primary" (`alloc.c` 371-385), "has composited layer on top" (388-395) and "cannot put composition layer on non-primary plane" (397-405) return before `plane_apply`, so they send nothing to the kernel. | read from source (`alloc.c`) |
| L7 | **Timeout.** The default allocation deadline is 1 ms (`alloc.c` 123, 1103-1106). `driver_real` passes 60 s (`driver_real.c` 1063 at `70a950d7`; 1260 on the tip), so the deadline never cut a search in this run. | read from source |
| K1 | **Kernel check order.** mainline rockchip uses `drm_atomic_helper_check` (`rockchip_drm_fb.c` 74). That function runs `drm_atomic_helper_check_modeset` first, then `drm_atomic_helper_check_planes` (`drm_atomic_helper.c` 1065-1089, calls at 1070 and 1080). | read from source (mainline); vendor the same: inferred |
| K2 | **One plane error ends the check.** `drm_atomic_helper_check_planes` (`drm_atomic_helper.c` 986-) calls each plane's `atomic_check` (1009) and returns at the first error. Planes after the failing one are not checked and print nothing. | read from source |
| K3 | **Plane-index order.** The loop runs `for_each_oldnew_plane_in_state` (`drm_atomic.h` 940-948), i.e. in `drm_plane_index` order (`drm_atomic.c` 527-552). On the board, 59 < 77 < 149 < 167 < 184 is taken to be the index order. Mainline initialises the planes in window-table order (`vop2_create_crtcs`, `rockchip_drm_vop2.c` 2735-2768) and has no cursor window, so the vendor order is **inferred**. The model's line-for-line match is consistent with it. | read from source (mainline); vendor order inferred |
| K4 | **"is invisible".** Mainline `vop2_plane_atomic_check` (`rockchip_drm_vop2.c` 1054-1124) clips with `drm_atomic_helper_check_plane_state` (1082-1086; clip to the mode when the CRTC state is enabled, `drm_atomic_helper.c` 909-912). It then returns 0 **silently** when the plane is not visible (1088-1089). The vendor driver prints `<window> is invisible(src: ... dst: ...)` at that point and still passes, since frame 25 was accepted with the off-screen layer on 77. So the vendor message sits on the same not-visible path and returns 0. | read from source (mainline); vendor message and return value inferred from observed (ok3572-c, 2026-12-13 and 2026-12-15) |
| K5 | **Cursor source limit.** Mainline checks one VOP-wide `max_input` (1104-1112) and prints no window name. The vendor driver checks a per-window limit (256x256 on Cursor0, [`rk3572-display-source.md`](rk3572-display-source.md)) and returns an error, after the visibility check (the off-screen 240x135 layer on Cursor0 printed "invisible", not "Invalid source"). | read from source (mainline); vendor per-window check inferred |
| K6 | **What a modeset adds to each commit.** `MODE_ID` is converted from the blob when the property is set (`drm_atomic_uapi.c` 379, `drm_atomic_set_mode_prop_for_crtc` 120-). With the CRTC needing a modeset, `drm_atomic_helper_check_modeset` (`drm_atomic_helper.c` 621-795) routes the connector (`update_connector_routing` 291-), runs the connector's `atomic_check`, adds the affected connectors and planes (732-746), adds the encoder bridges, and runs `mode_valid` (545-, called at 790) and `mode_fixup` (417-, called at 794). Both go through the encoder, bridge and CRTC callbacks. For a plane-only request on an active CRTC, `drm_atomic_crtc_needs_modeset` is false (732) and none of that runs. | read from source (mainline); the vendor HDMI and VOP2 callbacks not read: inferred |
| D1 | `driver_real` registers only CRTC 94's planes 59, 77, 149, 167, 184 (`register_planes`, `liftoff_plane_create` at `driver_real.c` 773 at `70a950d7`; 968 on the tip). | read from source |
| D2 | Frame layers get `zpos = zbase + rank`, with `zbase` 1 when the composition layer is on (917 at `70a950d7`; 1113 on the tip). The composition layer is 1920x1080 XR24 at `zpos` 0 (944, 948; 1140, 1144 on the tip). | read from source |
| D3 | After `liftoff_output_apply` (969; 1165 on the tip), `driver_real` sends **one more** `TEST_ONLY` commit of the same request with the same flags (976; 1172 on the tip). That commit is checked by the kernel like a trial and prints the same kind of lines. | read from source |

## 2. The unforeseen items (2026-12-15)

### Item 1: modeset+comp kernel lines on planes other than 77, observed 2026-12-15

- **Prediction:** §4 "For the comp run the counts are **not predicted**: the extra composited branch of the search tries different layers on 77." §2 "Cursor plane 77 trials": in the modeset run, 13 cursor refusals and 3 `invisible` lines ("one for 59, two for 77").
- **Observed (ok3572-c, 2026-12-15), page §7 item 1:** modeset+comp added 42 lines instead of 16:
  - 27 cursor refusals (`960x540` 12, `480x270` 8, `1920x1080` 7);
  - 15 `invisible` lines for frame 25's off-screen layer on five windows (`Cursor0` 6, `Msmart0-win0` 3, `Cluster1-win0` 3, `Cluster0-win0` 2, `Esmart0-win0` 1).

  Frame 25's answer stayed `2/2 0:59 1:77 comp=-`.

**Explanation.** One kernel line is printed per commit whose request holds the off-screen layer (K4: the not-visible path prints and passes, so later planes are still checked), or holds a too-large source on Cursor0 (K5: prints and ends the check, K2). By L5, a layer accepted higher up the path stays in every deeper trial, so it prints again in each of them. The composited branch multiplies such commits, for three reasons from source:

1. **The composition layer goes first on 59** (L1), so the first subtree of every frame is "composition layer on 59, frame layers on the four non-primary planes". In that subtree:
   - the off-screen layer 1 of frame 25 (`zpos` 2) is offered to 77, 184, 167 and 149 in turn (L2: libliftoff sees it as visible and intersecting nothing, so no rule of L6 stops it);
   - the full-screen layer 0 (`zpos` 1) is offered to them too ("has composited layer on top" does not fire: layer 1 does not intersect it).
2. **Nothing prunes that subtree** (L3, L4). Its allocations with both layers placed are refused only at the leaf ("Refusing to use composition"), and those with one layer placed are valid with score 1. The bound `score + min(remaining layers, planes)` stays 2, so the search goes on until each non-primary plane has held layer 1.
3. **Each of those commits prints for the plane that holds layer 1**, whatever plane is being tried at that step.

The model attributes frame 25's 16 lines like this. Commit by commit, with the plane holding each layer (`c` = composition layer):

| # | Request (plane:layer) | Kernel line(s) | Tag |
| --- | --- | --- | --- |
| 1 | 59:c | none | inferred (model) |
| 2-5 | 59:c 77:L1; then + 184:L0, + 167:L0, + 149:L0 | `Cursor0 is invisible` ×4 (77 is checked first, K3; L0 on a Cluster or Msmart window passes) | inferred (model) |
| 6 | 59:c 77:L0 | `Invalid source: 1920x1080 ... at Cursor0` | inferred (model) |
| 7-9 | 59:c 184:L1; then + 167:L0, + 149:L0 | `Msmart0-win0 is invisible` ×3 | inferred (model) |
| 10-12 | 59:c 184:L0; + 167:L1; + 149:L1 | none; `Cluster1-win0`; `Cluster0-win0` | inferred (model) |
| 13-14 | 59:c 167:L1; + 149:L0 | `Cluster1-win0` ×2 | inferred (model) |
| 15-16 | 59:c 167:L0; + 149:L1 | none; `Cluster0-win0` | inferred (model) |
| 17 | 59:L1 (the plain branch, as in the modeset run) | `Esmart0-win0 is invisible` | inferred (model) |
| 18-19 | 59:L0; 59:L0 77:L1 | none; `Cursor0 is invisible` | inferred (model) |
| final | `driver_real`'s last `TEST_ONLY` (D3): 59:L0 77:L1 | `Cursor0 is invisible` | read from source (D3); line inferred |

That is `Cursor0` 6, `Msmart0-win0` 3, `Cluster1-win0` 3, `Cluster0-win0` 2, `Esmart0-win0` 1, plus one `1920x1080` refusal: the page's counts and order (`dmesg-session.txt`, the block at 1643.78 s). The final allocation is still 59:L0 77:L1 with `comp=-`. The one valid composited allocation (score 1) loses to the plain one (score 2).

**The 27 cursor refusals, by frame** (inferred, model; the log has no frame number). Each refused trial of a too-large layer on 77 is now sent once in the composited subtree and once in the plain one:

| Frames | Source | modeset run | modeset+comp run |
| --- | --- | --- | --- |
| 0, 1, 6, 7, 8, 9 | 960x540 | 6 | 12 |
| 2, 3, 4, 5 | 480x270 | 4 | 8 |
| 10 `combo-1-layer-full` | 1920x1080 | 0 (the one layer goes on 59 first, then the bound stops the search, L4) | 1 (the composited subtree offers it to 77) |
| 25 `combo-off-screen` | 1920x1080 | 0 (layer 0 is refused on 77 by "layer zpos under primary" before any commit, L6) | 1 (row 6 above) |
| 31 `zpos-inverted-3` | 1920x1080 | 2 | 3 |
| 33 `zpos-bg-on-top-2` | 1920x1080 | 1 | 2 |
| total | | 13 | 27 |

The model's sequence matches the observed sequence line for line in both runs (§0).

**One refinement for the modeset run, too (§2 "Cursor plane 77 trials").** Of its three `invisible` lines, two are libliftoff trials: 59:L1, then 59:L0 77:L1. The third (`Cursor0`) is `driver_real`'s own final `TEST_ONLY` commit (D3), not a libliftoff trial. The prediction's count held; this is the source of the third line (read from source for D3; the attribution is inferred).

Where the vendor driver may differ (inferred):
- the "invisible" message and its return value (K4);
- the per-window 256x256 limit (K5);
- the plane-index order (K3).

The model needs all three as stated to reproduce the observed order, which supports them, but none was read.

### Item 2: frame 14 apply time did not rise with the composition layer, observed 2026-12-15

- **Prediction:** §4 "A rise on frames 14 to 16 and 34 is expected, a figure is **not predicted**."
- **Observed (ok3572-c, 2026-12-15), page §7 item 2 and §9:**
  - frame 14 apply: 1.423 ms in modeset-comp, against 1.474-1.574 ms in the three modeset runs;
  - frames 15, 16 and 34: 12.664, 35.221 and 1.517 ms, against about 1.48, 1.48 and 0.84-0.90 ms.

  The page guessed that the comp branch "is refused early" on 14 (inferred, not read).

**Explanation.** The apply time follows the number of `TEST_ONLY` commits libliftoff sends. Search commits per frame, from the model (inferred), and apply time per commit (observed (ok3572-c, 2026-12-15) times over the model's counts):

| Frame | Search commits, modeset / modeset+comp (model) | Apply, modeset-1 / modeset-comp (observed 2026-12-15) | Per commit, modeset-1 / modeset-comp (2026-12-15) |
| --- | --- | --- | --- |
| 14 `combo-5-layers` | 37 / 34 | 1.549 / 1.423 ms | 41.9 / 41.9 µs |
| 15 `combo-6-layers` | 37 / 300 | 1.476 / 12.664 ms | 39.9 / 42.2 µs |
| 16 `combo-7-layers` | 37 / 817 | 1.485 / 35.221 ms | 40.1 / 43.1 µs |
| 34 `combo-8-layers-beyond-planes` | 20 / 35 | 0.841 / 1.517 ms | 42.1 / 43.3 µs |

The per-commit time is flat at about 40-43 µs, so the counts alone explain the times.

- **Frame 14 (5 layers, 5 planes): the composited subtree is not refused early. It is explored, and it makes the rest cheaper.**
  1. The composition layer on 59 is tried first (L1).
  2. The four top layers go on 77, 184, 167 and 149 (5 commits).
  3. That leaf has score 4 with the composition layer placed, which is valid (L3 refuses a composited allocation only when all five frame layers are placed). So `best_score` is 4 before any frame layer has been tried on 59.
  4. In the plain subtrees that follow, the bound of L4 (`best_score >= best possible`) fires earlier. The model counts the commits under "layer 2 on 59" falling from 11 to 5 and under "layer 3 on 59" from 4 to 2.
  5. Net: 34 commits against 37.
- **Frames 15 and 16 (6 and 7 layers, 5 planes): the plain subtrees cannot end in a valid allocation, but nothing stops them early.**
  1. With a composition layer set, a non-composited leaf must place every frame layer (L3 "Cannot skip composition"), which 5 planes cannot do for 6 or 7 layers.
  2. The bound of L4 is `score + min(remaining layers, remaining planes)`. It stays 5 while `best_score` is 4 (from the composited subtree), so it never prunes.
  3. So libliftoff walks every reachable plain allocation and refuses each one at its leaf. That is the case the source's TODO at `alloc.c` 416-417 names.
  4. The model counts 206 commits under "layer 0 on 59" and 65 under "layer 1 on 59" for frame 15, 300 in all; frame 16 has 817.
- **Frame 34 (8 layers):** the model counts 35 commits against 20, with at most 5 under each choice for 59. Why these subtrees stay small, unlike those of 15 and 16, was not traced further (**inferred** counts only).

### Item 3: `Engine::plan+validate` median of frame 14 is about 88 µs in the modeset runs and about 54 µs in plain and comp (Rust side), observed 2026-12-15

- **Prediction:** outside its scope (no Rust timing predicted).
- **Observed (ok3572-c, 2026-12-15), page §7 item 3:** 87.7-88.5 µs in the four modeset runs, 53.6 / 53.8 µs in plain and comp. The page read the joined `liftoff.out` as "the only input that differs".

**What the source rules out (read from source):** the Rust timing cannot depend on the joined file or on the directive.
- **The directive is dropped.** The Rust reader checks the `liftoff-modeset` line and then drops it (`src/xcheck.rs` 749-762).
- **`liftoff.out` is never in the timed loop.**
  - `src/main.rs` parses `liftoff.out` (209), then calls `real::run(backend, &x, iterations)` (217), whose arguments are the DRM device, the frame file and the iteration count only.
  - The engine figure is the wall time of `static_plan` plus `engine.validate` with its kernel `TEST_ONLY` checks (`src/real.rs` `run`, 850-; timed loop 993-997).
  - The libliftoff lines are joined afterwards, in `render` (`src/real.rs` 1217; called at `main.rs` 234).
- **The Rust requests are the same.** The engine answers are identical in all six runs (page §4).

**What the raw files show (observed (ok3572-c, 2026-12-15), `result.txt`):**
- It is not a uniform slowdown, and it goes both ways. In the same modeset runs, the engine figure of frames 6 and 7 is **lower** than in plain and comp: about 34.3 µs against 53.1 µs. `advise` on frames 11 and 14 is lower too: about 33.5 µs against 51.9 µs on frame 11, and 70.1 µs against 82.2 µs on frame 14.
- Every other engine frame is within about 3 µs across the six runs.

This looks like a per-frame bimodal timing that falls into a different mode from one process start to the next. Two candidate causes are not measured: the process state left by the preceding `driver_real` run (which sent several hundred commits in the modeset runs and none in plain), and which cpufreq policy the process ran on under `schedutil` with three policies (page §1).

**Tag:** cause **not measured**. "Not caused by the joined `liftoff.out` or by the directive" is read from source.

### Item 4: libliftoff's per-frame times in the modeset runs are higher than on 2026-12-13, observed 2026-12-15

- **Prediction:** outside its scope.
- **Observed (ok3572-c, 2026-12-15), page §7 item 4 and §9:**
  - median apply 0.28 ms against 0.21 ms on 2026-12-13 (CRTC active, no modeset);
  - median final test 35.0 µs against 21.7 µs.

**Explanation.**
- **The search is the same, so the rise is per commit.** The modeset runs gave the same plane for every layer as 2026-12-13 and the same 13 + 3 refusal lines, so the kernel answered every trial the same way and libliftoff walked the same tree (inferred; the model gives the same commit counts for both).
- **Per commit (inferred, model counts; times observed (ok3572-c, 2026-12-13) and (ok3572-c, 2026-12-15)).** On the frames with 20-37 commits (13 to 16, 34), apply per commit is about 27-30 µs on 2026-12-13 and about 40-43 µs on 2026-12-15. That is about 1.45 times, close to the final-test ratio of 35.0 / 21.7 µs (about 1.6).
- **Where the extra work comes from (read from source, K6).** Every trial request now carries `CRTC_ID` on the connector, a `MODE_ID` blob and `ACTIVE=1`, with `ALLOW_MODESET` (`driver_real.c` 962 and the `add_modeset` call, at `70a950d7`). So each `TEST_ONLY` goes through the modeset half of `drm_atomic_helper_check`:
  - the mode blob conversion when the property is set;
  - connector routing and the connector check;
  - affected connectors, planes and bridges;
  - `mode_valid` and `mode_fixup` through the encoder, bridge and CRTC callbacks.

  On 2026-12-13 the CRTC was active and the requests had no modeset, so `drm_atomic_crtc_needs_modeset` was false and that half was skipped.
- **Vendor side (inferred).** The vendor HDMI-QP bridge and VOP2 CRTC callbacks are on this path and were not read. On the board they may do more than mainline, for example clock or PHY rate checks; no kernel line shows it.

**Tag:** cost split **not measured**.

## 3. Which prediction rows this explanation corrects (2026-12-15)

| Prediction row | Said | Correction from this page | Tag |
| --- | --- | --- | --- |
| §4 "kernel lines, comp run" | not predicted; "the extra composited branch ... tries different layers on 77" | The composited subtree comes first. It offers frame 25's off-screen layer to **every** non-primary plane (77, 184, 167, 149) and its full-screen layer to 77, and each commit that holds the off-screen layer prints one line. It also resends each too-large cursor trial once more. The counts follow from the search: 27 + 15, frame by frame as in item 1 | read from source (paths); counts inferred (model) |
| §4 "timing with composition layer" | a rise on frames 14 to 16 and 34 | **No rise on 14**: the composited subtree lowers the commit count (34 against 37). **A large rise on 15 and 16**: 300 and 817 commits against 37, because non-composited subtrees cannot be valid but are not pruned (`alloc.c` 416-424, 516). **A small rise on 34**: 35 against 20 | read from source (paths); counts inferred (model) |
| §2 "Cursor plane 77 trials" | 3 `invisible` lines recur (59 once, 77 twice) | Held. The second `Cursor0` line is `driver_real`'s final `TEST_ONLY` (D3), not a libliftoff trial | read from source (D3); attribution inferred |
| §3 item 4 (frame 25 with the composition layer) | stays `2/2 0:59 1:77`, `comp=-` | Held. The reason: a composited allocation with both layers placed is refused at the leaf ("Refusing to use composition"), and the composited one with one layer (score 1) loses to the plain score 2 | read from source (`alloc.c` 428-434, 470-479) |
| Page §7 item 2's guess (not a prediction row) | "the comp branch is refused early" on 14 | It is not refused: it is explored (5 commits) and it lowers the rest of the search (item 2) | inferred (model) |

No row of the prediction's §5 per-frame table is affected: every verdict, placement and class held (page §6).

## 4. Leads for the planner (named only; no code was changed)

- **Harness lead (measure what is modeled here).** libliftoff already logs the commit count per apply at debug level: "Found plane allocation ... (score: %d, candidate planes: %zu, tests: %d)", `alloc.c` 1130-1134. `driver_real --verbose` prints libliftoff's debug log to stderr (`driver_real.c` log handler and `--verbose`). Two possible additions:
  - a runner option that passes `--verbose`, or a `tests=` field in `liftoff.out`, would turn the commit counts of item 2 from **inferred** into measured;
  - a per-frame marker in the kernel log written by the driver would give the kernel lines a frame number.

  Both touch plan #454's files (`tools/liftoff-crosscheck/c/real/*`, `scripts/liftoff-board-run*`). They are leads for that plan, not changes here.
- **Harness lead (item 3).** A rerun with the Rust binary pinned to one cpufreq policy, for example with `taskset`, would show whether the 54 / 88 µs split is CPU placement. This is not measured, and the runner script also belongs to plan #454.
- **libliftoff (upstream, not this repository).** The unpruned non-composited subtrees of item 2 are the case of the source's own TODO (`alloc.c` 416-417). This is noted for reference only.
- **Build note for plan #454 (from the board session's handoff, page §8).** The clang-18 `-Werror` cross build in `build-liftoff-aarch64.sh` breaks at `driver_real.c:1237` (at `8b18d5522a2d`): `w`, `h` and `m` may be used uninitialised in the `--composition-layout` branch, because `usage()` is not marked as not returning. On the current tip that branch is at about lines 1263-1270, with `usage()` at 1247. It is not fixed here.

No file other than this page was changed. No address, host name, serial number or UART path is in it.
