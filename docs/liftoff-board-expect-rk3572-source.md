# Expected verdicts on RK3572 VOP2 (Forlinx OK3572-C), from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-13 for item expect-rk3572 of the RK3572 libliftoff board cross-check (WP5-04 / WP5-06).
**No board was used for this page, nothing was run, and no hardware claim is made.** It is a prediction read from
repository pages and from the recorded observations they carry. The board run (tools/liftoff-crosscheck, real-device
`TEST_ONLY` mode) triages its results against this page. The result of that run is portability evidence only: it is
outside milestones M1 to M3 and is never claimed for one.

The frame set is the RK3572 counterpart of `tools/liftoff-crosscheck/frames/board/rpi4-bcm2711.xcheck`,
`rpi5-bcm2712.xcheck` and `nanopc-t6-rk3588.xcheck`. It is being written in parallel
(`frames/board/ok3572-c-*`), so every row predicts **by frame name and shape** at 1920x1080 with the fractions
of `frames/board/README.md` (small = w/8 x h/8, top = w/4 x h/4, half = w/2 x h/2). Where the exact shape or the
plane count matters, the row says so and is conditional. The frame list is the 35 names of the existing board files.
Companion pages, same structure:
[`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md) (the model of this page),
[`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md),
[`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md),
[`liftoff-board-expect-imx95-source.md`](liftoff-board-expect-imx95-source.md).

## 0. Provenance and tags

- **Kernel.** The board ran the Forlinx vendor kernel `6.12.58` (observed 2026-12-12,
  `board-regression-ok3572-c-2026-12-12.md`: driver `rockchip`,
  connector `HDMI-A-1`, CRTC 94, 1920x1080, 20 modes). Its sources are not public
  ([`rk3572-display-source.md`](rk3572-display-source.md) Q2, read from source); the display tables below come from the
  Rockchip `develop-6.12` tree (6.12.69, commit `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`) as that page cites them.
  That the board's own 6.12.58 build equals those tables is **inferred**.
- **This is not the mainline driver.** Mainline `v6.18` has no RK3572 table (`rk3572-display-source.md` Q1, read from
  source), so the RK3588 page's per-CRTC plane cap, which it read in mainline `rockchip_drm_vop2.c`, is **not** known
  for this kernel. Every transfer from the RK3588 page to this board is marked **inferred** below.
- **Source pages used.** `RD` = [`rk3572-display-source.md`](rk3572-display-source.md) (windows, formats, modifiers,
  zpos, scaling, video ports, Forlinx kernel), `RG` = `board-regression-ok3572-c-2026-12-12.md`
  with its raw directory `board-regression/ok3572-c-2026-12-12/` (what was observed on 2026-12-12), `RK` = the RK3588
  page above, which in turn cites its own source pages (ZP, WC, SC, ST, WA, WL, FM live there;
  I did not re-read any kernel or those pages). `tools/liftoff-crosscheck/src/real.rs` facts are the ones `RK` cites,
  read from source there and inferred to be unchanged.
- **Observed on this board, comparison only (2026-12-12, RG).** Two-planes (planes 59 primary and 149 overlay) accepted and
  scanned out; the A1 lease held plane 59 and overlays 149, 167, 184 (`objects=6`); `rotate`, `revoke`, modeset runs
  used the same two planes; a mode switch 1920x1080@60 to @50 and back; HDMI on the VOP2 port `vp0` in dmesg
  (`1920x1080p60`), DSI `1024x600p56` on `vp1`. **No** run of RG used libliftoff, `TEST_ONLY` over a layer set, more
  than two planes in one commit, scaling, rotation, NV12 or alpha. The A6 refusal came at the commit
  (`error:commit:Backend(Rejected)`), not at validate, observed 2026-12-12.
- **Host results**: [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md) (XR) as cited by `RK`; fake-driver
  evidence, not a kernel verdict.
- Tags: **read from source** (page and, where given, `file:line` as that page cites it) / **inferred** (derived, or
  dependent on the build question above) / **observed** (date given; comparison only) / **not measured**. Every cell of
  the prediction table (section 5) is **inferred** and **not measured**.

## 1. Where a verdict comes from, and what this board changes

Real-device mode runs three planners on the same device and joins them with the C driver's libliftoff answer; only
`TEST_ONLY` is sent. **advise** is `composition_core::advise` with a composition target, so a frame that does not fit
becomes plane layers plus composed layers; **engine** is `planner::plan` then `Engine::validate`; **libliftoff** is the C
driver, and a partial placement counts as a reject (`RK` section 1, read from source there; inferred unchanged for this
board).

Facts that decide most rows. They are specific to this board; none was measured by a libliftoff run.

| # | Fact | Tag |
|---|---|---|
| K1 | **Seven windows reach VP0** (the HDMI port): Esmart0 (primary), Cluster0 win0 and win1, Cluster1 win0 and win1, Msmart0, Cursor0. VP1 reaches seven others, with Esmart1, Msmart1, Cursor1 in place of the VP0 ones. Without the cursor, **six** planes can carry a layer on VP0. How many the kernel registers on this board depends on the board device tree and is not known. | read from source (`RD` Q1, windows table; `possible_vp_mask`); the plane count on the board is **not measured** (the lease of 4 planes, observed 2026-12-12, is not a count) |
| K2 | **Cluster planes list LINEAR** among their modifiers (AFBC 32x8, RFBC, tiled and linear); Esmart and Msmart are linear. So the RK3588 format-list gap (Cluster AFBC-only) **does not exist** here: a linear XR24 or AR24 buffer is listed on every non-cursor plane, and core is not limited to the Esmart class. | read from source (`RD` Q1, "Modifiers" and the Formats bullets); the effect on core is inferred |
| K3 | **Cluster has no ROTATE_90 or ROTATE_270**: Cluster rotation set is reflect X and reflect Y, Esmart and Msmart reflect Y only. No window of this SoC lists a 90 degree rotation. (RK3588 Cluster accepts rotate 90/270.) | read from source (`RD` Q1, windows table); that a layer rotated 90 then cannot sit on any plane is inferred |
| K4 | **zpos is mutable on every plane**, range `0 .. registered_num_wins - 1` (up to 0..9), a plane range, not per CRTC. Esmart0 is the VP0 primary but its zpos is not fixed. Whether the kernel normalises ties (as mainline does) is not read. | read from source (`RD` Q1, zpos bullet); tie handling inferred from `RK` R7, not measured |
| K5 | **Scale factors per window**: up 8 on all, down 8 on Esmart and Msmart, **down 4 on Cluster**. Whether the vendor `atomic_check` enforces these as 1/8..8 or 1/4..8, or at all, is not read. | read from source (table); enforcement inferred |
| K6 | **Per-CRTC plane cap unknown.** `rk3572_vop` has `nr_mixers = 5` and `nr_layers = 5` (ten windows, two ports). The RK3588 mainline cap (`nlayers = 8 / nvps`, observed ceiling 4, see `RK` B2) rests on a different table and a different driver. The ceiling C on this board could be 4, 5, or 6 or more; it is the main unknown of the table. | read from source (the two numbers); the cap itself **not known**, **not measured** |
| K7 | **Formats**: Esmart 30, Cluster 27, Msmart 25 entries; XR24 and AR24 on all three, NV12 on all three (Cluster lists NV12, unlike RK3588). Msmart needs an actual width of at least 17 for NV12 and 16 for the rest. No frame here is narrower than 120. | read from source (`RD` Q1) |
| K8 | **Output limits**: VP0 up to 4096x4096, VP1 2048x2048. HDMI is on VP0 (dmesg `vp0`, observed 2026-12-12); that CRTC 94 is VP0 is inferred. Cluster win1 takes at most 2048 wide, Esmart1 outputs at most 2048, neither binds a 1920x1080 frame. | observed 2026-12-12 (RG dmesg lines); read from source (`RD`); mapping inferred |
| K9 | **The primary is Esmart0 and a layer can sit on it linearly**, so a core plan with a full-screen layer can use the primary. The no-primary risk (`RK` NP) is therefore smaller than on RK3588; it is not removed because core may still choose another plane. | inferred (K2, `RD` Q1) |

Consequences, all **inferred**: (a) the **layer budget is the same for the three planners** except for the kernel's
unknown ceiling C and for rotate-90, so the three planners should agree on more frames than on the RK3588 page; (b) the one
reliable disagreement is a frame with more layers than planes, where advise composes and the other two cannot; (c) a
rotate-90 layer has no plane for any planner.

A `TEST_ONLY` accept is not a picture: whether the vendor VOP2 has a bandwidth or line-buffer check at all is not read
(`RD` records only `esmart_lb_mode` = `VOP3_ESMART_4K_4K_2K_2K_MODE`), and nothing here says a frame can be shown.

## 2. Driver rules that bear on this frame set

| # | Expectation | Tag | Where |
|---|---|---|---|
| R1 | Per-CRTC plane count: unknown on this kernel, see K6. If it follows the RK3588 form the errno is `EINVAL`, not `ENOSPC`. | **not measured**; errno inferred from `RK` R1 | `RK` R1; K6 |
| R2 | Scale: each window has up and down factors (K5). A 2x up or 2x down is inside every limit. The errno beyond a limit is not read here. | read from source (limits); inferred for the check | `RD` Q1; `RK` R2 |
| R3 | Source, destination and size bounds: input up to 4096x4096 per window (K1 table), no frame of this set is near it. A destination under the minimum width is refused on Msmart only (K7). | read from source | `RD` Q1 |
| R4 | YUV with an odd source x was `EINVAL` on mainline; the NV12 frames have source x 0 so it is not exercised. | inferred from `RK` R4 | `RK` R4 |
| R5 | Rotation is a per-plane property range (K3). A value outside the range is refused by the core's bitmask check, not by the driver. A layer rotated 90 cannot be placed on any plane. | read from source (K3); core refusal inferred | `RD` Q1; `RK` R5 |
| R6 | Format: XR24, AR24 and NV12 are listed on Esmart, Cluster and Msmart (K7); HWLX is on none. | read from source | `RD` Q1 |
| R7 | zpos: mutable, range up to 0..9 (K4); a z above the range fails in the property setter (mainline form); equal values are broken by plane id, not refused (mainline form, inferred for the vendor driver). | read from source (range); inferred (ties, setter) | `RD` Q1; `RK` R7 |
| R8 | alpha and blend (blend mode is created per plane) exist on every plane; no alpha or blend refusal is read. | read from source (`RD`: blend mode created at the same place as zpos); refusal absence inferred | `RD` Q1 |
| R9 | A destination outside the mode is clipped and the plane is invisible, not an error (mainline behaviour). | inferred from `RK` R9 | `RK` R9 |
| R10 | Cluster0 and Cluster1 share one AFBC decoder, and Cluster1 with an AFBC buffer is refused before Cluster0 has been enabled once. All frames here are linear, so this is not exercised. | read from source (`RD` Q1); non-exercise inferred | `RD` Q1 |

## 3. The two questions a real `TEST_ONLY` settles

### 3.1 S7-3: core restacks planes; is zpos writable on this VOP2

The host fact is that core plans by writing planes' zpos and libliftoff never writes it (`RK` section 3.1, XR S7-3).
On RK3572 zpos is mutable on every plane (K4, read from source), so the premise is plausible, but **not measured** for a
core-produced stack. A `TEST_ONLY` on a frame where core writes zpos settles:

1. **Accept**: the kernel takes core's restacking; the S7-3 wins are real for core over libliftoff on this kernel.
2. **Refuse**: either a value above the plane range was written (a core defect: layer z mapped raw into a range that
   ends at `registered_num_wins - 1`, which could be as low as 4 or 5 if fewer windows register), or the kernel does not
   normalise ties. A lead for core, not for libliftoff.
3. It **does not settle** which stack the picture shows.

Frames to watch: `a-over-b` / `b-over-a`, `zpos-inverted-3`, `zpos-bg-on-top-2`, `zpos-sparse-3`. The reset zpos of each
plane is the window index (mainline form, `RK` R7; **inferred**, not measured here); the real probe fixes the numbers.

### 3.2 Scaling, rotate-90 and NV12

| Question | Source says | A TEST_ONLY on the frame settles |
|---|---|---|
| Scale 2x (up or down) | Inside every window's limits (K5, read from source). libliftoff has no scaling check of its own (`RK` section 3.2). | Whether the vendor kernel accepts the 2x on the plane each planner picks; nothing about 4x down on Cluster or 8x. |
| Odd destination (`120x67`) | A 240x135 source to 120x67 is a ratio just above 2x in height, inside both Cluster (4) and Esmart (8) down. | Accepted unless the vendor driver refuses odd sizes; no refusal is read. **Not measured**. |
| Rotate-90 | No plane lists ROTATE_90 (K3). | Whether libliftoff finds no plane, and whether the kernel agrees. A bare refusal is the prediction. |
| NV12 | Listed on all three classes (K7); Msmart minimum width 17, 480x270 passes. | Whether NV12 1:1 and at 2x are accepted on an Esmart, Cluster or Msmart plane. Unlike RK3588, Cluster is a legal NV12 plane here (read from source). |

## 4. The conditional on plane count

Two numbers matter: P, the planes that reach the HDMI CRTC and carry a layer (6 from the table, cursor set aside, if all
register), and C, the kernel's ceiling of planes in one CRTC state (K6, unknown). The libliftoff column places
`min(P, C)` layers; the engine places `min(P, C)` as well, since core can use every class (K2); advise composes the rest
with the composition target taking one plane.

| Case | Prediction for the combos with n layers, and for the beyond-planes combo (P + 1 layers) | Tag |
|---|---|---|
| **C >= P, P = 6** (no cap below the plane count) | n up to 6 accept in all three; n = 7 (`combo-7-layers`) and the beyond-planes frame (7 layers) reject for libliftoff (partial, 6 of 7) and engine (`NoPlane`), accept for advise by composition. | inferred (K1, K2, K6) |
| **C = 5** | n up to 5 accept; `combo-6-layers` and `combo-7-layers` and the beyond-planes frame reject for libliftoff and engine, accept for advise. | inferred (K6) |
| **C = 4** (as on the RK3588 page) | n up to 4 accept; `combo-5-layers` to `combo-7-layers` and beyond-planes reject for libliftoff and engine, accept for advise (3 on planes + target). | inferred (`RK` B2 carried over, K6) |
| **P = 7** (the cursor plane is offered, or an extra plane registers) | the beyond-planes frame has 8 layers; `combo-7-layers` is accepted when C >= 7. | inferred |
| **P < 6** (a window is not registered) | the counts above shrink with P; the beyond-planes frame is named with the P of the run. | inferred |

The frame names follow the other board files: `combo-7-layers` exists as a case on boards with 13 and 16 planes, while the
i.MX95 file names `combo-7-layers-beyond-planes`. For this board the parallel item decides; with P = 6 the two are the same
7-layer shape and one of them may be absent, so the tally in section 5 is by the 35 listed names and can shift by one row.
The kernel's own errno for a plane count above the ceiling is not read; **not measured** for any case.

## 5. Predicted verdicts, per frame

Each is a hypothesis for the board run. "accept" = placed and passes `TEST_ONLY` (advise: some layers may be composed);
"reject" gives the reason; "skip" = a buffer cannot be made. A partial libliftoff placement is a reject. Columns are
the base case of section 4 (C >= P, P = 6) unless a cell says otherwise. Basis codes: K1-K9 (section 1), R1-R10 (section
2), SC-A / SC-B (below the table). Every cell is **inferred** and **not measured**; nothing here is observed on the
planner path.

| Frame (shape at 1920x1080) | libliftoff | advise | engine | Basis |
|---|---|---|---|---|
| `two-planes` (full-screen + 960x540) | accept: 2 planes, linear on any class | accept | accept | K2, K9. Two planes (59 primary, 149 overlay) were accepted and committed in the A1 run (observed 2026-12-12, RG). |
| `rotate` (as `two-planes`, buffer rotation, no transform) | accept | accept | accept | as above; the frame has `transform=normal`. The A-row rotate scenario used the same two planes (observed 2026-12-12). |
| `move-0`, `move-900`, `move-1800`, `move-2700` (full-screen + top overlay at four x) | accept | accept | accept | 2 planes, 1:1, in bounds (R3). |
| `a-over-b`, `b-over-a` (two 960x540 overlays, z swapped) | accept (planes chosen to satisfy the order; libliftoff never writes zpos) | accept; core may write zpos | accept; S7-3 case | R7, section 3.1. |
| `alpha-plane` (overlay alpha 32768) | accept | accept | accept | R8. |
| `alpha-pixel` (AR24 premultiplied overlay) | accept | accept | accept | R6, R8. |
| `combo-1-layer-full` (one full-screen XR24) | accept (the primary, or any plane) | accept | accept | K9. |
| `combo-2-layers`, `combo-3-layers`, `combo-4-layers` | accept | accept | accept | R1. 4 planes in the CRTC state is assumed fine (the A1 lease held 4 planes, observed 2026-12-12, which is not a commit of 4). |
| `combo-5-layers`, `combo-6-layers` | accept if C >= 5 and 6 respectively; else **reject** (partial) | accept (composition if over C) | accept if C allows, else **reject** `NoPlane` | K6, section 4. The key unknown. |
| `combo-7-layers` | **reject** if P = 6 (placed 6 of 7); accept if P >= 7 and C >= 7 | accept (composition) if P = 6 | **reject** `NoPlane` if P = 6 | K1, section 4. |
| `combo-1-layer-partial` (one 240x135 overlay inside the output) | accept | accept | accept | R3. |
| `combo-plane-alpha-50` | accept | accept | accept | R8. |
| `combo-argb-opaque`, `combo-blend-premultiplied`, `combo-blend-coverage` | accept | accept | accept | R6, R8. Coverage as a blend value is assumed in the property range on every plane (not read). |
| `combo-upscale-2x` (240x135 to 480x270) | accept: no scaling check in libliftoff, 2x is inside K5 | accept; on a plane if SC-A, composed if SC-B | accept if SC-A; reject `SCALING` if SC-B | K5, R2, SC-A / SC-B. |
| `combo-downscale-2x` (240x135 to 120x67) | accept | as above | as above | K5, R2. The odd 67 is not read as a refusal (section 3.2). |
| `combo-rotate-90` (240x135 to 135x240, `rot90`) | **reject**: no plane lists ROTATE_90 (K3), so the layer has no plane (partial or none) | accept with the layer composed | **reject** `TRANSFORM` | K3, R5. **Different from RK3588**, where libliftoff accepted on a Cluster plane. If libliftoff accepts here, the vendor driver exposes more rotation than the table says: a lead for the table, not for libliftoff. |
| `combo-off-screen` (240x135 at x = 1936, fully outside) | accept; the plane is invisible | accept | accept; core clips or drops the layer (XR S7-12, host) | R9. |
| `combo-partly-off-screen` (240x135 at x = 1800, y = 540) | accept | accept | accept | R9. |
| `combo-nv12` (480x270 NV12 at 960,540, 1:1) | accept: NV12 is listed on Esmart, Cluster and Msmart | accept | accept | R6, K7. |
| `combo-nv12-upscale-2x` (480x270 to 960x540) | accept | accept on a plane if SC-A, composed if SC-B | accept if SC-A; reject `SCALING` if SC-B | R2, R6, K5. |
| `combo-unsupported-format-HWLX` | skip: the buffer cannot be made | skip | skip | as on the other board pages. |
| `zpos-distinct-3` (three layers z 1/2/3) | accept | accept | accept | R7. |
| `zpos-inverted-3` (z 3/2/1: the full-screen layer on top) | accept if libliftoff finds planes whose current zpos matches the order; else reject by libliftoff's own rule | accept; core writes zpos | accept, **the S7-3 case** | R7, section 3.1. |
| `zpos-sparse-3` (z 1/9/17) | as `zpos-distinct-3` if layer z is read as an ordinal | accept | accept | R7: the plane range is at most 0..9, so z 17 written raw is refused by the property setter; the row depends on core ranking z. |
| `zpos-bg-on-top-2` (full-screen z 2 above a small z 1) | accept if a high-zpos plane takes the full-screen layer | accept | accept, S7-3 case | R7. |
| `combo-<P+1>-layers-beyond-planes` | **reject** (partial) | accept (composition) | **reject** `NoPlane` | K1, section 4. Name follows the plane count of the run (7 layers if P = 6). |

**SC-A / SC-B.** SC-A: the frame file's first explicit `scaling=` line gives limits of at least 2x in both directions;
SC-B: no `scaling=` line, so no plane is offered a scaled layer. Which holds is a property of the file the parallel item
writes; **not known when this page was written**. The RK3588 page's G3 applies (the real mode knows only the generic and
`imx95dpu` profiles; inferred unchanged). Cluster's down limit of 4 does not bind at 2x.

### Predicted tally (base case, P = 6, C >= 6)

- **libliftoff**: 31 of 35 accept; reject (partial or no plane): `combo-7-layers`, the beyond-planes frame,
  `combo-rotate-90`; `combo-unsupported-format-HWLX` is skipped. With C = 4, also `combo-5-layers` and `combo-6-layers`
  reject (29 accept); with C = 5, `combo-6-layers` (30).
- **advise**: 34 accept (the layer-count frames and `combo-rotate-90` by composition), 1 skip.
- **engine**: with SC-A, 31 accept and 3 reject (`combo-7-layers`, beyond-planes, `combo-rotate-90`), 1 skip; with SC-B, 28
  accept (the three scaled frames reject on `SCALING`).
- **Disagreements to expect**: the layer-count frames (engine reject, advise accept, libliftoff partial) and
  `combo-rotate-90` (libliftoff reject, engine reject, advise accept). Unlike RK3588, no libliftoff accept against
  engine reject is predicted from a format-list gap (K2).

## 6. How to use this page

- A disagreement is compared first with K6 (the ceiling and the plane count), then K3 (rotation), then K2 (the format
  list). The layer-count frames and `combo-rotate-90` are predicted here and are not findings; a disagreement outside
  them is.
- Record the kernel string and compare with section 0 (6.12.58 expected, observed 2026-12-12).
- HDMI must have a sink at the start: the same board showed `HDMI-A-1` disconnected in the first session of 2026-12-12 and
  connected later the same day (observed 2026-12-12, RG), so the run's first step is the connector status.
- Do not read the table as a result. It is a baseline for triage; "accept" says nothing about a picture.

## 7. Gaps and findings for the planner (not done here, outside the contract)

- **G1 Ceiling C.** The most valuable single measurement: a `combo-5-layers` / `combo-6-layers` `TEST_ONLY` fixes it.
- **G2 Plane count P** on this board's device tree (6, 7, or fewer), not in any page.
- **G3 Rotation.** If libliftoff accepts `combo-rotate-90`, the rotation table is wrong or incomplete.
- **G4 Layer z above the plane range.** `zpos-sparse-3` uses z up to 17; whether core ranks or writes it is open.
- **G5 Frame file.** This page predicts by name and shape; the file's `output=` id, sizes, `scaling=` line and plane
  list may change a row, and the report that triages the run must say so.
- **G6 Registration.** I did not find that `scripts/check-all.sh` needs this page registered; no shared index was edited.
- No address, host name, serial number or credential is in this file.
