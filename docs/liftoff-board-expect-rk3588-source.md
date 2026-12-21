# Expected verdicts on RK3588 VOP2 (NanoPC-T6), from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-13 for item expect-rk3588 of the RK3588 libliftoff board cross-check (WP5-04 / WP5-06).
**A prediction read from repository pages and from the recorded observations they carry. No board was used for
this page, nothing was run, and no hardware claim is made.** The board run triages its results against
this page. The result of that run is portability evidence only: it is outside milestones M1 to M3 and is
never claimed for one.

The frame set is the RK3588 counterpart of `tools/liftoff-crosscheck/frames/board/rpi4-bcm2711.xcheck` and
`rpi5-bcm2712.xcheck`. It is being written in parallel
(`frames/board/nanopc-t6-rk3588.xcheck`), so every row predicts **by frame name and shape** at 1920x1080 with
the fractions of `frames/board/README.md` (small = w/8 x h/8, top = w/4 x h/4, half = w/2 x h/2). Where
the exact shape or the plane count matters, the row says so and is conditional. Companion pages, same
structure: [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md),
[`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md),
[`liftoff-board-expect-imx95-source.md`](liftoff-board-expect-imx95-source.md).

## 0. Provenance and tags

- **Kernel.** The board ran `6.18.55-current-rockchip64` (observed 2026-12-12,
  `board-regression-nanopc-t6-2026-12-12.md`: driver `rockchip`,
  connector `HDMI-A-1`, CRTC 81, 1920x1080). The source pages read mainline `v6.18`
  (`7d0a66e4bb9081d75c82ec4957c50034cb0ea449`); the stable `v6.18.55` differs in the layer-select and
  mixer ordering, not in the plane checks cited here, and the Armbian patch directory has no VOP2 patch
  (`rk3588-vop2-session-summary-2026-12-08.md` Q2; `rk3588-kernel-compare.md`; `rk3588-armbian-vop2-patches.md`).
  That the board's own build equals them is **inferred**.
- **Source pages used.** `V2C` = `rockchip_drm_vop2.c`, `REG` = `rockchip_vop2_reg.c`, both at `v6.18`, as
  line-cited by: [`rk3588-vop2-zpos-source.md`](rk3588-vop2-zpos-source.md) (ZP),
  [`rk3588-window-class-source.md`](rk3588-window-class-source.md) (WC),
  [`rk3588-vop2-scale-source.md`](rk3588-vop2-scale-source.md) (SC),
  [`rk3588-vop2-scale-transform-source.md`](rk3588-vop2-scale-transform-source.md) (ST),
  [`rk3588-vop2-window-assign-source.md`](rk3588-vop2-window-assign-source.md) (WA),
  [`rk3588-vop2-window-limits-source.md`](rk3588-vop2-window-limits-source.md) (WL),
  [`rk3588-vop2-formats-source.md`](rk3588-vop2-formats-source.md) (FM). I did not re-read the kernel; I cite
  those pages and their `file:line`.
- **Observed sessions, comparison only** (each dated in its row): the sweep of 2026-11-28
  ([`rk3588-vop2-session-sweep-2026-11-28.md`](rk3588-vop2-session-sweep-2026-11-28.md), SW), the rotation set of
  2026-11-28 (RO), the downscale ladder of 2026-12-07 (DS), the zpos probe of 2026-11-28 and the commit session of
  2026-11-30 (summarised in [`rk3588-vop2-session-summary-2026-12-08.md`](rk3588-vop2-session-summary-2026-12-08.md), SU),
  and the TEST_ONLY order of work in `rk3588-commit-session-predictions.md` (CP, which
  predicts overlay-flip behaviour and is not about layer sets, so no frame row rests on it).
- **Host results**: [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md) (XR), on the probe
  fixture `rk3588-probe` and the hand-written `topologies/rk3588.xcheck`: rows S7-3, S7-10, S7-12, S7-14 and S7-1.
  They are host (fake-driver) evidence and are not a kernel verdict.
- Tags: **read from source** (page and `file:line`) / **inferred** (derived, or dependent on the build
  question above) / **observed** (date given; comparison only) / **not measured**.

## 1. Where a verdict comes from, and what this board changes

Real-device mode (`tools/liftoff-crosscheck/src/real.rs`) runs three planners on the same device and joins
them with the C driver's libliftoff answer. Only `TEST_ONLY` is sent (`real.rs:1-23`; read from source).

- **advise**: `composition_core::advise` with the device's check as callback and a composition target
  (`COMPOSE_TARGET`, `real.rs:539`), so a frame that does not fit becomes plane layers plus composed layers
  (`real.rs:11-14`; read from source).
- **engine**: `planner::plan` (static, no device check) then `Engine::validate` (`real.rs:15-17`; read from source).
- **libliftoff**: the C driver on the same device; the kernel's answer is the final word (`real.rs:180-182`).
  A partial placement (some layers on planes, the rest left) counts as a reject, as designed (XR S7-1).

Five facts decide most rows below. They are specific to this board.

| # | Fact | Tag |
|---|---|---|
| B1 | **Seven planes reach CRTC 81**: Cluster 33 (primary), Clusters 45 and 51 (overlay type), Esmarts 57, 63, 69, 75. Plane 39 is a primary of the other video port and cannot reach it. Four Cluster, four Esmart, one KMS plane each. | observed 2026-11-28 (SW, SU Q4); source WA A1, A5, A9; WC Q8 |
| B2 | **At most four planes may be in one CRTC's state.** `vop2_crtc_atomic_check` returns `-EINVAL` when the planes in the CRTC state exceed `vp->nlayers = 8 / nvps`; the primary counts. With two ports that have a DT endpoint this is 4. The board accepted 1 to 4 windows and refused every sampled set of 5, 6 and 7. | read from source (WA R1, A11; WL B1, A8: `V2C:1816-1836`, `V2C:2483`); observed 2026-11-28 (SW, SU Q4); that two ports are counted is inferred |
| B3 | **Cluster planes list AFBC modifiers only, no LINEAR; Esmart planes list LINEAR only.** The kernel nevertheless accepted linear buffers on a Cluster plane in `TEST_ONLY` for ten formats (XR24, AR24, XB24, AB24, RG24, BG24, RG16, BG16, YUYV, Y210), and refused XR30/XB30 linear. Esmart enforces its list. | read from source (FM; WC Q3 `REG:58-73`, `203-238`, `V2C:380-422`); observed 2026-11-28 (SU Q1) |
| B4 | **Every frame buffer here is linear** (`buffer N w h FMT 0x0`). The composition planner matches a layer's format **and** modifier exactly against the plane's list (`crates/composition-core/src/planner.rs:610`), so with the probe's list (Cluster = AFBC only) core can place a linear layer **only on the four Esmart planes**. libliftoff reads the same `IN_FORMATS` blob. (a) **Refuted** (predicted 2026-12-13, read from source: libliftoff skips the check when the framebuffer was not made with the modifiers flag, `notes/libliftoff-c4226a7.md` section 3.2; dumb buffers are added with empty flags, `crates/composition-drm/src/lib.rs:770`, so it "may use Cluster planes for the RGB frames"). Observed 2026-12-14 ([run page](liftoff-board-nanopc-t6-2026-12-14.md) section 3): libliftoff took no Cluster plane for the linear XR24 frame `combo-1-layer-full`, placed it on Esmart 75, and made no `TEST_ONLY` request for plane 33 (`tests: 1`). The cause is inferred there from source: libliftoff reads the framebuffer back with `drmModeGetFB2`, which sets the modifiers flag whenever the driver supports modifiers, whatever flags the buffer was added with, so `plane_check_layer_fb` does check the list and finds no linear pair on Cluster. Corrected consequence: libliftoff, like core, can place a linear layer only on the Esmart planes here. It does check NV12 for DMA-BUF buffers (unchanged). A DMA-BUF NV12 buffer is added with the modifiers flag when the device has it (`lib.rs:723-728`), so libliftoff does check NV12. | read from source (planner.rs, notes, lib.rs lines as cited); that the probe lists no linear pair on Cluster is observed 2026-11-28 (SU Q1); the flags effect on libliftoff is inferred |
| B5 | **Two classes, one scale rule.** The kernel's `atomic_check` passes the same 1/8..8 bound for Cluster and Esmart; the per-window 4x and 8x table factors are read by no code. Rotation differs: Cluster accepts ROTATE_90/270 and reflect X/Y, Esmart only reflect Y (rotate-180 refused on Cluster, observed). | read from source (SC section 1-2, ST section 1, 3; `V2C:1004-1005`, `REG:1131-1132`, `1207`); observed 2026-11-28 (RO), 2026-12-07 (DS) |

Consequences, all **inferred** from B1 to B5: (a) the **effective layer budget differs per planner**: the
kernel allows 4 planes, core can reach only the 4 Esmart planes for linear buffers, libliftoff can use any of the
7 within the 4-plane kernel cap (**refuted** for linear buffers: observed 2026-12-14, [run page](liftoff-board-nanopc-t6-2026-12-14.md) section 3, libliftoff took no Cluster plane, B4; the budget is the 4 Esmart planes for libliftoff too); (b) any core plan for a frame with a full-screen layer puts it on an Esmart,
so **the CRTC state has no primary plane**; whether VOP2 accepts a CRTC with planes but no primary is not
established by the pages (WA section 3 "Primary constraint": inferred accept, core check not read;
**not measured**); this is the highest-risk assumption of the engine and advise columns (named NP below);
(c) an Esmart cannot rotate, so a rotated linear layer has no plane for core.

Capabilities offered to the planners are the device's: the file gives buffers and frames; `output=` must be
a device CRTC id; the probe reports the planes (`real.rs:736-740`; read from source). **Scaling limits come
from the file's first explicit `scaling=` line** (`real.rs:179-198`; read from source), because KMS has no
scaling property (SC section 6), and `real.rs` knows only profiles `generic` and `imx95dpu`, not the RK3588
profile of `crates/composition-drm/src/profile/rk3588.rs`. So the scaled frames depend on the frame
file's topology (section 5, rows SC-A and SC-B).

A `TEST_ONLY` accept is not a picture: VOP2 has no bandwidth, line-buffer or summed-scaling check in either
`atomic_check` (WL B9, WA R11, R12; read from source). A commit the memory bus cannot sustain would fail by
underflow, not in `TEST_ONLY`.

## 2. Driver rules that bear on this frame set

| # | Expectation | Tag | Where |
|---|---|---|---|
| R1 | Per-CRTC plane count: more than `nlayers` planes in the CRTC state returns `-EINVAL`; with two used ports `nlayers` = 4. Errno is `EINVAL`, not `ENOSPC`. | read from source; observed 2026-11-28 (ceiling 4) | WA R1, A11; WL B1, B10; SW |
| R2 | Scale: `min_scale` 1/8 and `max_scale` 8 on both axes for every window (`drm_atomic_helper_check_plane_state`, `can_position` true). The errno beyond is `ERANGE` (helper not read; inferred), observed ERANGE at 8.0039 up and above 8.0 down. | read from source (call); inferred (errno); observed 2026-11-27 (up), 2026-12-07 (down) | SC section 1; ST section 1; DS |
| R3 | Source over 4096x4320 is `-EINVAL`; destination or source under 4x4 is made invisible and returns 0. No frame of this set is near either bound (largest source 1920x1080, smallest 240x135 before scaling). | read from source | WA R3, R4; `V2C:1033-1050` |
| R4 | YUV with an odd source x is `-EINVAL`. The NV12 frames have source x 0. | read from source | WA R5; `V2C:1052-1059` |
| R5 | Rotation is a per-plane property range: Cluster `ROTATE_0/90/270` + `REFLECT_X/Y`, Esmart `ROTATE_0` + `REFLECT_Y`. A value outside is refused by the core's bitmask check, not by the driver; `atomic_check` has no rotation/scale/format combination check. | read from source; core refusal inferred; observed 2026-11-28 | ST section 3; WA R9; RO |
| R6 | Format: an unsupported fourcc returns the negative `vop2_convert_format` result. Esmart lists 21 formats incl. NV12 and AR24/XR24; Cluster lists 14 incl. XR24, AR24 and YUV420_8BIT, but **not NV12**. NV12 on a Cluster plane is therefore an `EINVAL` format refusal by the core's plane check (inferred; the observed accept of linear on Cluster covered the ten formats named in B3, not NV12). | read from source (lists); observed 2026-11-28 (SU Q1); NV12-on-Cluster refusal inferred | WA R6; FM; WC Q3 |
| R7 | zpos: mutable on every plane, range 0..7, initial value = window index; `normalize_zpos` is on, so equal values are broken by plane id (lowest at the bottom) and **not refused**; the ordering is per CRTC; layer slot = `normalized_zpos + ofs`. A zpos above 7 fails in the property setter. | read from source (ZP sections 1-4; `V2C:2301-2302`); observed 2026-11-28 (equal zpos 0,0 accepted; range 0..7 on all planes) | ZP; SU Q6 |
| R8 | alpha (0..65535) and blend (none / pre-multiplied / coverage) exist on every plane; no alpha or blend refusal appears in `vop2_plane_atomic_check`. Esmart0 and Esmart1 report default blend `none`, the others `premultiplied`; the source of that difference is not read. | read from source (`V2C:2295-2302`; WL B3-B8 list no blend check); observed 2026-11-27 (defaults) | WC "Still open"; WA R2 |
| R9 | A destination outside the mode is not an error: `can_position` is true, the helper clips, and a plane with nothing visible returns success; the driver floors the clipped size at 4 and rescales the source by the same ratio. | read from source (`V2C:1211-1233`, `1033-1040`); the helper's clip inferred (not read) | SC section 4; WA R3 |
| R10 | No window-pairing, AFBC-count, line-buffer or summed-scaling check exists; each refusal is per plane (R2 to R6) or the plane count (R1). | read from source | WL B8, B9, C6 |
| R11 | Cluster rotate 90/270 changes the line-buffer mode and swaps the active width and height; AFBC source width is rounded down to a multiple of 4. Neither refuses. | read from source | ST section 3; SC section 4 |

## 3. The two questions a real `TEST_ONLY` settles

### 3.1 S7-3: core restacks planes; zpos is writable on VOP2

**Host fact (XR S7-3, expected).** On a topology where planes have a zpos range, core plans
by **writing planes' zpos** (restacking) and libliftoff, which never writes zpos, can only
use the planes' current order. Pinning every plane to `zpos=fixed:N` made all 21 swept core-only RK3588 frames
(rk3588-probe 1, hand-written 8, plus the generic zpos files) both-reject while libliftoff's placement was
unchanged. The one probe frame also became both-accept once the layer order matched the planes' current zpos
order (observed host results of 2026-11-28, XR rows S7-3; fake driver; not a kernel fact). A
related refutation: `swapped-disjoint` and `restack-disjoint` showed libliftoff refusing even disjoint layers when the
lower layer would need an overlay below the primary's layer (libliftoff rule 4 of `check_layer_plane_compatible`;
XR "Predictions refuted"; **inferred** for the board).

**What the kernel's `TEST_ONLY` answer settles.** The model's premise is that a restacking is *accepted*. On VOP2
that premise is plausible from source (R7: zpos is mutable on all eight planes, normalised per CRTC, ties
resolved not refused, the only zpos-related refusal is out of range or the plane count) but **not measured** for a
core-produced stack. A TEST_ONLY on a frame where core writes zpos settles:

1. **Accept** → the kernel accepts core's restacking; the model's writable-zpos rule holds on
   VOP2; the core-only frames of XR S7-3 are **real** wins for core over libliftoff, not model artefacts. Settled for
   one CRTC and for plane counts up to 4.
2. **Refuse (EINVAL/ERANGE)** → either a value outside 0..7 was written (core mapped a layer z to a plane zpos
   above 7: a core defect to triage) or the board's `drm_blend.c` does not normalise (ZP section 6 item 8). Either is a
   lead for core, not for libliftoff.
3. It **does not settle** which stack the picture shows: the order of overlapping equal-zpos planes, and the
   cross-CRTC case (HDMI-A-2 disconnected, observed 2026-11-28 and 2026-11-30), are not decidable by a
   `TEST_ONLY` (ZP section 7; SU Q6).

Where core's restack could only exist if the kernel took the write, the frames to watch are `a-over-b` /
`b-over-a` (order opposite to the plane ids), `zpos-inverted-3`, `zpos-bg-on-top-2`, and any frame whose layer
order is not the planes' reset order (33:0, 45:2, 51:3, 57:4, 63:5, 69:6, 75:7 on this CRTC; ids by window
index, inferred from SU Q6 and `topologies/rk3588.xcheck`; the fresh probe fixes the numbers).

### 3.2 Scaling frames (S7-10): Cluster vs Esmart, downscale, rotate-90, NV12

**Host fact (XR S7-10, expected).** Under `structural` libliftoff places scaled layers where core
refuses with `SCALING` (a model with no scaler); under `full` (scaling given) the difference vanishes.
`SOURCE_SIZE` appears only where `max_source` is a file limit. libliftoff itself has no size or scaling check
(`notes/libliftoff-c4226a7.md` section 3.2, bottom). Host results only.

**What the kernel's `TEST_ONLY` answer settles**, per sub-question (each **not measured** on the planner path; the
kernel-side figures come from earlier probes):

| Question | Source / earlier probe says | A TEST_ONLY on the frame settles |
|---|---|---|
| Cluster vs Esmart scale limits | Same kernel bound, 1/8..8, both classes; table 4x and 8x unused (SC 1-2, ST 4; read from source). Probes: both classes accept 8.0 up and 8.0 down, refuse beyond (observed 2026-11-27, 2026-12-07). | Nothing new about the bound at 2x. It settles whether **the frame's planner** (file's scaling line) matches: if all three accept at 2x, the file's limit (4x or 8x) is not binding; the difference between 4x and 8x only shows at ratios this set does not use (2x). The 5x to 8x Cluster range is **not** exercised here. |
| Downscale | `src_h >= 2*dst_h` sets GT2 on vertical; `120x67` from `240x135` is a ratio just above 2x in height; no refusal expected inside 8x (SC section 3, DS). | Whether the odd `dst_h` 67 (and, on Esmart, the odd-`dst_w` bump `V2C:598-606`) is accepted. Source says an adjustment, not a refusal (read from source). |
| Rotate-90 | Cluster only (R5); no scale/format combination check; with rotation the source width and height swap (R11). | **Refuted** (predicted 2026-12-13, inferred: libliftoff can put a linear layer on a Cluster plane and gets accept while core gets refuse/compose). Observed 2026-12-14 ([run page](liftoff-board-nanopc-t6-2026-12-14.md) section 3, raw `runs/run-NN/liftoff.out`, 21 of 21 runs): libliftoff placed neither layer (`placed=0/2`, both composed), `advise` placed 1 of 2 and composed the rotated layer (blocker `Static(TRANSFORM)`), the engine rejected `NoPlane` with `OUTPUT\|FORMAT\|TRANSFORM`; no planner put the linear rotated layer on a Cluster plane. The format-list gap of B3/B4 applies to libliftoff as well, so this frame does not show a libliftoff-against-core gap. Still **not measured**: the kernel's `TEST_ONLY` answer for linear XR24 on rot90 on a Cluster plane (no planner sent that request; G5 stays open). |
| NV12 | Esmart lists linear NV12; Cluster does not list it (R6); chroma scale registers exist for Esmart only (SC section 5). | Whether NV12 1:1 and NV12 at 2x both land on an Esmart and are accepted; nothing about NV12 on Cluster (the layer is never offered there by core; libliftoff checks the list for DMA-BUF buffers, B4). |

Nothing about picture quality (Cluster beyond 4x, rotated planes) can be settled by `TEST_ONLY` (ST section 6;
SC section 2).

## 4. The conditional on plane count

The plane count that matters is the number of planes that **reach CRTC 81**, as the probe of the run reports it.

| Count reaching CRTC 81 | Expectation for the beyond-planes combo (one background plus one small layer per plane, so P + 1 layers) | Tag |
|---|---|---|
| **7** (as observed 2026-11-28, B1) | 8 layers. Kernel cap is 4 (B2), so libliftoff places 4 at most and leaves 4: partial, counted reject. Core: engine reject (only 4 Esmart can take linear, and the kernel would refuse 8 anyway); advise accepts with at most 3 layers on planes plus the composition target (the target is itself a plane in the 4-plane budget) and the rest composed. | inferred (B1, B2, B4; XR S7-1, S7-14) |
| **8** (if plane 39 became reachable, with one used video port) | 9 layers; then `nlayers` is 8 (WA A11) and 8 layers can sit on planes, but core still reaches only 4 Esmart; libliftoff places up to 8 and leaves 1 (partial); engine reject; advise accept with composition. | inferred from WA A11 and B4 |
| **fewer than 7** (a plane cannot reach, or fewer are enabled) | P + 1 layers; the same tally with a smaller budget: libliftoff places `min(P, 4)`, engine rejects when the Esmart count is below the layer count, advise composes the rest. | inferred |

Whatever the count, the frame **is not a device-count refusal of the whole frame for advise** (it composes) and the
kernel's own errno at 5 or more planes is `EINVAL`. Not measured for any of these.

## 5. Predicted verdicts, per frame

Each is a hypothesis for the board run. "accept" = placed and passes `TEST_ONLY` (advise: some layers may be
composed; the placement is in the `composed` list); "reject" gives the reason; "skip" = a buffer cannot be made.
libliftoff's column states the final allocation outcome (a partial placement is a reject, XR S7-1). The three
planners are **not** forced to agree on this board (B4); columns are separate. Basis codes: B1-B5 (section 1),
R1-R11 (section 2), NP (the no-primary assumption, section 1 (b)), SC-A / SC-B (below the table).
Every cell is **inferred** from the basis cited and **not measured**; nothing here is observed on the planner path.

| Frame (shape at 1920x1080) | libliftoff | advise | engine | Basis |
|---|---|---|---|---|
| `two-planes` (full-screen + 960x540) | accept: 2 planes, linear on any class | accept: both layers on Esmart | accept, subject to NP | B2, B3, B4, R1, NP. The kernel accepted two-plane sets (SW, observed 2026-11-28). |
| `rotate` (as `two-planes`, buffer rotation, no transform) | accept | accept | accept (NP) | as above; the frame has `transform=normal`. |
| `move-0`, `move-900`, `move-1800`, `move-2700` (full-screen + top overlay at four x) | accept | accept | accept (NP) | 2 planes, 1:1, in bounds (R3). |
| `a-over-b`, `b-over-a` (two 960x540 overlays, z swapped) | accept (zpos relation satisfiable by choice of planes; libliftoff never writes zpos) | accept; core may write zpos to restack | accept (NP); the S7-3 case if the layer order is opposite to the Esmart planes' zpos order | R7, section 3.1. No primary layer in the frame, so NP does not add a risk here. |
| `alpha-plane` (overlay alpha 32768) | accept | accept | accept | R8; no alpha refusal. |
| `alpha-pixel` (AR24 premultiplied overlay) | accept | accept | accept | R6 (AR24 listed on both classes), R8. |
| `combo-1-layer-full` (one full-screen XR24) | accept (primary 33 or any plane) | accept (Esmart) | accept (NP) | B2, B4, R1. Observed: the console fb scans out of Cluster0 with modifier 0x0 (FM, observed 2026-11-28). |
| `combo-2-layers`, `combo-3-layers`, `combo-4-layers` | accept | accept | accept (NP): 2, 3, 4 layers; `combo-4-layers` takes all four Esmart planes | R1: 4 planes is the observed ceiling; accepted sets of 4 (SW). |
| `combo-5-layers`, `combo-6-layers`, `combo-7-layers` | placed 4 of n (counted reject); the stated cause, a fifth plane `EINVAL` (R1), is **refuted as the cause** (observed 2026-12-14, [run page](liftoff-board-nanopc-t6-2026-12-14.md) sections 3.3 and 4.2: 4 placed on Esmart 57, 63, 69, 75 in 21 of 21 runs; libliftoff skips the Cluster planes on the format list, B4, and no request with 5 planes was sent, so R1 stays not measured here) | **accept** with 3 direct + composed rest (the target takes the 4th plane); observed 2026-12-14 `advise_placed=3/n` on 63, 69, 75, target 57 (held) | **reject** `NoPlane` (only 4 Esmart can take linear; kernel cap 4); observed 2026-12-14 `reject:NoPlane` with `OUTPUT\|FORMAT\|IN_USE` (held; the cause is the format list, not the cap) | B2, B4, R1; the placement counts held (observed 2026-12-14); the 4-plane kernel cap is observed (SW, 2026-11-28) but not by these frames. |
| `combo-1-layer-partial` (one 240x135 overlay inside the output) | accept | accept | accept | R3. |
| `combo-plane-alpha-50` | accept | accept | accept (NP) | R8. |
| `combo-argb-opaque`, `combo-blend-premultiplied`, `combo-blend-coverage` | accept | accept | accept (NP) | R6, R8: coverage is in the property's range on every plane. |
| `combo-upscale-2x` (240x135 to 480x270) | accept: libliftoff has no scaling check and 2x is inside 1/8..8 (R2) | accept; on a plane if SC-A, composed if SC-B | accept if SC-A; reject `SCALING` if SC-B | R2, B5, SC-A / SC-B. |
| `combo-downscale-2x` (240x135 to 120x67) | accept (R2, DS: 8x accepted both classes) | as above | as above | R2; the odd 67 is an adjustment, not a refusal (section 3.2). |
| `combo-rotate-90` (240x135 to 135x240, `rot90`) | **Refuted** (predicted 2026-12-13, inferred): the prediction was accept on a Cluster plane (rotate-90 accepted on 33, 45, 51 in `TEST_ONLY`, observed 2026-11-28 with a buffer not named by RO) because libliftoff skips the format list. Observed 2026-12-14 ([run page](liftoff-board-nanopc-t6-2026-12-14.md) section 3.3): `placed=0/2`, both layers composed, no Cluster plane used | accept with the layer composed (no Esmart rotates, no linear-listed Cluster for core); observed 2026-12-14 `advise_placed=1/2`, rotated layer composed, blocker `Static(TRANSFORM)` (held) | **reject** `TRANSFORM` (or `FORMAT` first); observed 2026-12-14 `NoPlane` with `OUTPUT\|FORMAT\|TRANSFORM` (held) | R5, B3, B4. Not a libliftoff-against-core disagreement on placement: both leave the rotated linear layer off every plane, rooted in the format-list gap (observed 2026-12-14), not the kernel's rotation set. |
| `combo-off-screen` (240x135 at x = 1936, fully outside) | accept; the helper clips and the plane is invisible | accept | accept; core clips or drops the layer and returns a plan with the full-screen layer only (XR S7-12, host) | R9. XR S7-12 recorded this as core-only on the host with the model's restriction; real KMS accepts. |
| `combo-partly-off-screen` (240x135 at x = 1800, y = 540: crosses the right edge) | accept | accept | accept | R9, as above. |
| `combo-nv12` (480x270 NV12 at 960,540, 1:1) | accept: NV12 only on an Esmart; libliftoff checks the list for DMA-BUF buffers | accept | accept (NP) | R6, B4. The background XR24 and the NV12 layer sit on two Esmarts. |
| `combo-nv12-upscale-2x` (480x270 to 960x540) | accept | accept on a plane if SC-A, composed if SC-B | accept if SC-A; reject `SCALING` if SC-B | R2, R6, SC section 5 (chroma scale on Esmart only). |
| `combo-unsupported-format-HWLX` | skip: buffer 14 cannot be made | skip | skip | `real.rs` reports the buffer as not made; as on the BCM2711 page. |
| `zpos-distinct-3` (three layers z 1/2/3) | accept | accept | accept (NP) | R7. |
| `zpos-inverted-3` (z 3/2/1: the full-screen layer is on top) | accept if libliftoff finds planes whose current zpos matches (the full-screen layer on a high-zpos plane, the primary not first); else reject by libliftoff's own rule | accept; core writes zpos | accept (NP), **the S7-3 case** | R7, section 3.1. zpos is writable on every plane here, unlike the fixed primary of the BCM boards. |
| `zpos-sparse-3` (z 1/9/17) | as `zpos-distinct-3`, on the condition that layer z is ordinal | accept | accept (NP) | R7: plane zpos range is 0..7; layer z values 9 and 17 are above the range, so the row **depends on core mapping layer z to a rank**, not writing it as the plane zpos. If core writes z raw, the kernel property setter refuses `zpos` above 7 (read from source, ZP section 5). |
| `zpos-bg-on-top-2` (full-screen z 2 above a small z 1) | accept if a high-zpos plane takes the full-screen layer | accept | accept (NP), S7-3 case | R7. |
| `combo-<P+1>-layers-beyond-planes` | see section 4: **reject** (partial) | accept (composition) | **reject** | B1, B2, section 4. The frame name follows the rpi4 and rpi5 files (`combo-16-` and `combo-14-`); its number follows the plane count that reaches CRTC 81. |

**SC-A / SC-B.** SC-A: the frame file's first explicit `scaling=` line gives limits of at least 2x in both
directions (the hand-written `topologies/rk3588.xcheck` gives Cluster 4x). SC-B: no `scaling=` line, so no plane
is offered a scaled layer. Which one holds is a property of the frame file the parallel item writes; **not known when
this page was written**. The kernel bound is the same on both classes (B5), so SC-A at 4x or at 8x gives the same
row at 2x. advise differs from the BCM2711 page here: it has a composition target (`real.rs:539`), so a layer it
cannot place on a plane is **composed and accepted**, where the BCM2711 page predicts a reject; if the board shows
reject instead, that is a lead for `advise`, not for the kernel.

### Predicted tally

- **libliftoff** (as predicted 2026-12-13; the `combo-rotate-90` accept is refuted, observed 2026-12-14: placed 0 of 2): 30 of 35 accept, counting `combo-rotate-90` and the three scaled frames; the four layer-count
  frames (`combo-5`, `combo-6`, `combo-7-layers`, the beyond-planes frame) are reject (partial); `combo-unsupported-format-HWLX` is skipped.
- **advise**: 34 accept (the four layer-count frames and `combo-rotate-90` by composition), 1 skip.
- **engine**: with SC-A, 29 accept (5 reject: the four layer-count frames and `combo-rotate-90`) and 1 skip; with SC-B,
  26 accept (the three scaled frames reject on `SCALING`).
- The disagreements to expect: the three layer-count frames and the beyond-planes frame (engine reject, advise
  accept, libliftoff partial), and `combo-rotate-90` (libliftoff accept, engine reject; **refuted**, observed 2026-12-14: libliftoff placed neither layer, so this is not a disagreement on placement).

## 6. How to use this page

- A disagreement between a planner and the kernel is first compared with B2 (plane count), B3/B4 (format
  list), then NP. The three planners disagreeing with each other on `combo-5-layers` to `combo-7-layers` and the
  beyond-planes frame is predicted here and is not a finding (the `combo-rotate-90` disagreement was predicted but not observed 2026-12-14, see its row); a disagreement outside those is.
- The biggest single risk: NP. If the kernel refuses a CRTC state with planes and no primary, **every** engine and
  advise accept above that rests on all-Esmart placement becomes a reject, and the cause is a core planner
  that cannot reach the Cluster primary with linear buffers, not libliftoff.
- Record `uname -r` and compare with section 0. A row that turns on a `6.18.55`-only rule is marked
  with the build question; the layer-select wait is the one hunk that differs and is not a refusal rule.
- Do not read the table as a result. It is a baseline for triage; "accept" here says nothing about a picture.

## 7. Gaps and findings for the planner (not done here, outside the contract)

- **G1 No-primary CRTC state.** Not read in any page; a one-frame `TEST_ONLY` with only Esmart planes settles
  NP before the whole run is judged.
- **G2 Core cannot use Cluster planes for linear buffers.** B4 follows from the probe's cut format list and the
  exact match at `planner.rs:610`; the Cluster planes accept linear in `TEST_ONLY` (observed 2026-11-28). That is
  a planner capability gap on this board (4 usable planes against 7). **Updated, observed 2026-12-14** ([run page](liftoff-board-nanopc-t6-2026-12-14.md) section 3): the gap is not core's alone; libliftoff took no Cluster plane for a linear buffer either (the rows' libliftoff-uses-Cluster half is refuted), so both planners follow the advertised `IN_FORMATS`, while the kernel accepts linear on Cluster (observed 2026-11-28). Whether using the Cluster planes for linear would be valid in a real commit is not measured on the planner path (lead L-d, AFBC, is outside this page).
- **G3 `real.rs` has no RK3588 profile.** The scaled frames and the rotate-90 frame are offered what the file (read from source)
  carries (SC-A / SC-B) and the probe's rotation set; the profile's per-class limits are not applied in real mode.
- **G4 Layer z above 7.** `zpos-sparse-3` uses z up to 17; whether core ranks or writes it is open (row above).
- **G5 Rotation buffer.** The 2026-11-28 rotation session does not state whether its accepted rotate-90 buffer was
  linear. The libliftoff half of the `combo-rotate-90` row that rested on it is refuted, observed 2026-12-14 (no Cluster plane was tried); whether the kernel accepts linear XR24 on rot90 stays not measured.
- **G6 Frame file.** This page predicts by name and shape; the file's `output=` id, buffer sizes and `scaling=`
  line may change a row, and the report that triages the run must say so.
- No address, host name, serial number or credential is in this file.

## Change note, 2026-12-14

Row B4 consequence (a) was wrong and is corrected above. It said libliftoff skips the format list for dumb buffers and so may use the Cluster planes. The NanoPC-T6 run of 2026-12-14 (observed 2026-12-14, [run page](liftoff-board-nanopc-t6-2026-12-14.md) section 3, raw files `la-verbose/driver.err` and `la-verbose/liftoff.out`) shows no Cluster plane taken and no test for plane 33. The prediction's tag stays "read from source"; the refutation is observed 2026-12-14 and its cause is inferred. The same observation also refutes the rows that depend on (a), which are left unedited here: the `combo-rotate-90` row (libliftoff accept on a Cluster plane) and the `combo-5-layers` to `combo-7-layers` row (a fifth libliftoff placement). See run page section 3.3 for their corrected reading. G2 and the "likely disagreement" wording follow the same correction.

Second pass, 2026-12-14: the rows named above as left unedited are now brought in line with the same observation (observed 2026-12-14, [run page](liftoff-board-nanopc-t6-2026-12-14.md) sections 3 and 4.2, raw files `la-verbose/` and `runs/run-NN/liftoff.out`, `result.txt`, 21 runs). What changed:

- Section 1, consequences (a): the claim that libliftoff can use any of the 7 planes is marked refuted for linear buffers.
- Section 3.2, rotate-90 row: marked refuted (libliftoff `placed=0/2`, no Cluster plane); `advise` and engine results recorded as held; the kernel's answer for linear XR24 on rot90 stays not measured.
- Section 5, `combo-5-layers` to `combo-7-layers`: placement counts held (libliftoff 4 of n, `advise` 3 of n, engine `NoPlane`); the stated cause (a fifth plane `EINVAL`) is marked refuted as the cause, and R1 stays not measured because no 5-plane request was sent.
- Section 5, `combo-rotate-90`: libliftoff accept on a Cluster plane marked refuted; the "likely disagreement" wording replaced; the predicted tally and section 6 note it.
- G2 updated (libliftoff is subject to the same format-list gap); G5 updated.

Not touched: the beyond-planes row and section 4 (their placement counts held in the run, the cause wording there still names the cap and is not corrected here), and the tags of the original predictions, which stay "read from source" or "inferred". No address, host name or serial number is added.
