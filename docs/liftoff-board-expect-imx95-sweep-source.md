# Expected board answers for the generated i.MX95 sweep: a read-from-source prediction

Date: 2026-12-18. **Nothing here is run on a board and nothing is observed there.** The verdin-imx95 has been off since 2026-12-10 ([baseline](liftoff-sweep-baseline-am62p-imx95-2026-12-17.md) §6), so the 450 generated frames of `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck` have never met a kernel. This page predicts, frame family by frame family, what the i.MX95 DPU driver and libliftoff c4226a7 should answer when the board comes back, so that the board page can triage against it. No hardware claim is made and no milestone is reached; this is a prediction note, the sibling of [liftoff-board-expect-imx95-source.md](liftoff-board-expect-imx95-source.md) (2026-11-29), which predicted layer sets one by one.

## Tags and sources

- **src**: facts read in the NXP clone `linux-imx` tag `lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, **as quoted by the notes below and not re-read on 2026-12-18**. `P` = `drivers/gpu/drm/imx/dpu95/`, `D` = `drivers/gpu/drm/`. The notes are [imx95-dpu-planes-source.md](imx95-dpu-planes-source.md), [imx95-dpu-scaler.md](imx95-dpu-scaler.md), [imx95-dpu-fetch-formats.md](imx95-dpu-fetch-formats.md), [imx95-dpu-layerblend.md](imx95-dpu-layerblend.md), [imx95-yuv-planes-source.md](imx95-yuv-planes-source.md), and the rules table §2 of [liftoff-board-expect-imx95-source.md](liftoff-board-expect-imx95-source.md) (short form **expect**). The lines are theirs; the pins are in [imx95-source-pins.md](imx95-source-pins.md).
- **obs (board)**: observed on the verdin-imx95 on 2026-12-03, [liftoff-board-imx95-2026-12-03.md](liftoff-board-imx95-2026-12-03.md) (short form **board-1203**); observed on 2026-11-28, the probe [imx95-probe-2026-11-28.txt](imx95-probe-2026-11-28.txt).
- **obs (host)**: observed on a host on 2026-12-17, [baseline](liftoff-sweep-baseline-am62p-imx95-2026-12-17.md) (short form **baseline**), or on 2026-12-18 by the regeneration described in section 1.
- **inferred**: a conclusion the sources and observations do not state themselves.
- The board runs Toradex `6.6.157-7.8.0` (obs (board), board-1203). That its `dpu95` and DRM core match the NXP tag is **inferred** (no diff was made; expect, tags section).
- Harness code at this commit: `tools/liftoff-crosscheck/src/sweep.rs` (**sweep**), `src/real.rs` (**real**), `src/compare.rs` (**compare**), `src/xcheck.rs`, `c/real/driver_real.c` (**driver**), `notes/frame-generator.md` (**gen-notes**); planner code `crates/composition-core/src/advise.rs` (**advise-src**); `docs/libliftoff-crosscheck.md` (**xcheck-doc**). All **read from source** on 2026-12-18 unless tagged otherwise.
- **errno**: every kernel refusal below is expected to answer `-EINVAL` from the atomic ioctl. **inferred** throughout: no board run has ever logged a per-trial errno (board-1203 §7; driver reports skip reasons only, not commit errnos), and expect tags the errno class of every kernel refusal **inferred** the same way (§1, §3 rows R6b and R13).

## 1. What the board will be asked

The set is the i.MX95 column of the baseline: `sweep` on `imx95-observed.xcheck` at the default seed `0x5eed11f70ffc4226`, 200 samples, `edge=off`, `GEN_VERSION 1` (obs (host), baseline §1-§3). Family totals: fill 8, zperm 168, fmt 26, scale 12, tie 12, alpha0 24, rand 200 — 450 frames in 13 chunk files, sha256 in baseline §4.2.

**Regenerated and re-measured on a host on 2026-12-18** (obs (host)): the sweep was regenerated into a scratch directory at this commit with the crate's own generator, and **all 13 chunk files are byte-identical to the sha256 values of baseline §4.2**. Every per-frame statistic below is therefore a measurement of exactly the frames the baseline hashed, not a recollection of them. The statistics quoted per family (layer counts, scaled and YUV layer counts) come from that regeneration.

Topology facts the predictions rest on (read from source: the topology file; obs (board), board-1203 for the state):

- One output is used: CRTC/output 39, 1280x800, LVDS, active under Weston. CRTC 50 is inactive with no connector (board-1203); plane 42 reaches only CRTC 50, so no planner uses it (`outputs=0x0`, topology file). The six planes in play: primary **31** and overlays **51, 59, 67, 75, 83** (obs (board)).
- 6 planes per output, 13 formats on every plane (AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 YUYV UYVY NV12 NV21, linear modifier), blend modes opaque/premul/coverage on every plane, `profile imx95dpu`, transforms list empty (topology file; src: `P`dpu95-plane.c:29-44, 602-641 via expect §2).
- Common format AR24, base blend premultiplied (the sweep's `topo()` rules, sweep:200).
- The file's `zpos_now` values (31 at 5, overlays at 1) are the 2026-11-28 probe state. **On the board libliftoff resends whatever Weston's current state is** — on 2026-12-03 that was 31=0, 59=2, the other overlays 1 (board-1203 §3). The run-time state decides which planes libliftoff picks, not what the kernel accepts: equal and distinct current zpos are both accepted (obs (board), board-1203: duplicate zpos accepted, frames 13-15; src: normalisation `D`drm_blend.c:431-440, 510-540 via expect §1).
- Axes the set does **not** exercise: off-screen destinations (`edge=off`; every layer inside the output), rotation (transforms list empty, always `ROTATE_0`), odd geometry for subsampled formats (`even_for`, sweep:282, rounds YUV source sizes down to even). The off-screen contradiction the 35-frame runs found on other boards ([edge-rule page](liftoff-fake-replay-edge-rule-imx95-2026-12-15.md), frames 25/26) is not in this set.

The harness behaviours that decide every class below (read from source):

- **libliftoff never writes a `zpos` into the request.** `plane_apply` skips a layer's `zpos` — "We don't yet support setting the zpos property. We only use it (read-only) during plane allocation" (xcheck-doc:37, quoting libliftoff c4226a7). driver does set a per-layer `zpos` **layer property** to the rank of a stable sort by the frame's `z` (equal z: later in frame on top; driver:1069-1113), and libliftoff uses that rank only to decide which layer may go on which plane (xcheck-doc:37; gen-notes §10: "Equal layer zpos maps to distinct ranks; tie must pass first"). So the kernel never sees a rank, and never sees a zpos outside the planes' current values. Plane order for the search: primary first, then by current zpos, higher first, equal zpos later-registered first (xcheck-doc:36).
- **The verdict is the last `TEST_ONLY`, and composed layers are left out of the request.** Every libliftoff final verdict on 2026-12-03 was `accept`, including frames where the kernel had refused layers: "The layers libliftoff composed were left out of the request" (obs (board), board-1203). A kernel refusal therefore never turns a board verdict into `reject`; it lowers the placed count. `real` classifies on the verdicts first and the placed counts second (real:1070-1089): two accepts compare placed counts (`same-split` / `advise-more-planes` / `liftoff-more-planes`), one accept and one reject give `verdict-disagree`, two rejects give `both-reject`.
- `real` **drops alpha-0 layers from both sides** before comparing, "as libliftoff drops them" (real:19; libliftoff ignores alpha-0 layers in the search, xcheck-doc:39 and layer.c there). The 24 alpha0 frames are compared on their visible layers.
- **advise composes as few layers as the model allows** (advise-src:15-16) and, when it composes anything, the composition target occupies a plane: in frame 16 of board-1203, 7 layers on 6 planes gave advise `placed=5/7` with the target on 31 while libliftoff placed `6/7` — the observed `liftoff-more-planes` pattern (board-1203 frame 16 triage; that it generalises to every frame where advise composes is **inferred**). advise's static blockers come from the `Imx95Dpu` profile, which matches the kernel source on the scaling limits and the resource-group counts for a single CRTC (expect §3, rows R8 and R13: "same on the counts for a single CRTC"). advise writes consecutive distinct zpos 0..n-1, inside the 0..5 range (obs (board), board-1203 §4; src: `P`dpu95-plane.c:612-614 via expect §1).

A note on the host fake, because the baseline's class counts do **not** map onto board classes: on the host, libliftoff counts as "accepted" only when every visible layer was placed (`compare.rs:613`, `r.placed == visible`), while on the board the verdict is the last `TEST_ONLY`, which accepts even with composed layers. The host fake also refuses duplicate zpos (rule R6c, `model.rs`), which the real kernel accepts (expect §1, §3 row R6c: "**stricter**. This is the main contradiction expected"). Baseline counts are cited below as host facts only.

## 2. Kernel mechanisms, with citations

The rule table of expect §2 carries the citations; the rows this page uses, restated (all **src (note)** unless tagged; line numbers are the NXP tag's):

| # | Mechanism | Where (via expect §2) |
| --- | --- | --- |
| K1 | zpos mutable 0..5 on every plane; equal zpos accepted, normalised by plane id; out-of-range refused at the property check | `P`dpu95-plane.c:612-614; `D`drm_blend.c:431-440, 510-540 (expect §1) |
| K2 | One HScaler and one VScaler per DPU; a second user of either is refused. VScaler4 is present on SoC rev 2.0 — the board is rev 2.0 (obs (board), board-1203 §1) | `P`dpu95-kms.c:69-133; rev: obs (board) |
| K3 | Upscale allowed up to 2048x, **no downscale** (`min_scale = 1/2048`, `max_scale = DRM_PLANE_NO_SCALING`) | `P`dpu95-plane.c:364-367 |
| K4 | Source size: when both axes are scaled, each side at most 2048; when one axis equals its destination, each side at most 8192 | `P`dpu95-plane.c:178-204 |
| K5 | Fetch units: two FetchLayer (capability mask never assigned, zero inferred) plus four FetchYUV; a layer whose capability needs (FETCHECO for multi-plane YUV, HSCALER, VSCALER4, PACKED_YUV422 for packed 4:2:2) is served first-fit, so **YUV-or-scaled layers share the four FetchYUV**: at most 4 per commit; the fifth is refused "failed to find fetchunit" | `P`dpu95-kms.c:178-183, 201-209, 223-224, 248-253; `P`dpu95-fetchyuv.c:16-25 |
| K6 | 13 formats on every plane, linear modifier only; destination fully inside the CRTC (no clipping); even source x/y/w/h for 4:2:0 and 4:2:2; BT.709 full range refused; no rotation property; no bandwidth check | `P`dpu95-plane.c:29-44, 107-112, 155-176, 206-248, 602-641 |
| K7 | Alpha 0..65535 and all three blend modes accepted on every plane; the bottom plane's alpha and blend are ignored, never refused | `P`dpu95-plane.c:618, 622-625; `P`dpu95-layerblend.c:219-227 |
| K8 | Fetch units are freed and reassigned per `atomic_check`; units bound to the *other* stream are not migrated without a modeset; a CRTC not in the commit keeps its units | `P`dpu95-kms.c:190-199, 226-229, 420-488 |

K8 matters because Weston holds CRTC 39: the cross-check commits `TEST_ONLY` on CRTC 39's planes, the other stream (CRTC 50) is inactive and holds nothing, so no migration refusal is expected (**inferred** from K8 plus the inactive CRTC 50, obs (board)). All 34 frames of board-1203 ran this way with every final verdict `accept` (obs (board)).

## 3. Family-by-family predictions

Host counts cited per family are the baseline §5.2 rows for i.MX95 (`structural` and `full` differ only where noted). "Predicted board class" uses the `real` vocabulary (real: Class). All predictions are **inferred** unless tagged; the mechanisms cited are src (note) / obs.

### 3.1 fill — 8 frames (sweep:346)

**Content** (obs (host), regeneration): one frame per n = 1..8; every layer full-screen 1280x800 AR24, 1:1, distinct z ranks 0..n-1. All layers intersect every other.

**Kernel answer**: no refusal expected for any n. 1:1 AR24 needs no scaler and no capability beyond mask 0 (K5, K6); six planes is the hardware maximum (expect §2, planes per CRTC; obs (board), board-1203 §6.2: frame 15's six-plane frame was accepted); duplicates in libliftoff's re-sent current zpos are normalised (K1). The kernel never sees n = 7 or 8 on planes: libliftoff places 6 and composes the rest (xcheck-doc:39; obs (board) frame 16: `placed=6/7`).

**Planners**: advise places all n for n ≤ 6 (no blocker, no composition, no target reservation — board-1203 frames 13-15 placed n/n on both sides). For n = 7, 8 advise composes and reserves the target: `placed=5` with the pattern of frame 16 (**inferred** from frame 16). libliftoff places 6 for n ≥ 7, n for n ≤ 6 (frames 13-15, 16, obs (board)).

**Host counts** (baseline §5.2): `fill a2 r2 c4` in both settings. The decomposition by layer count — a2 = n 1-2, c4 = n 3-6, r2 = n 7-8 — is **inferred** and arithmetically forced; the c-class is the fake R6c refusing libliftoff's requests with two or more overlays at the file's duplicate current zpos (expect §3 row R6c; on the board, libliftoff requests with two to four overlays at duplicate current zpos were accepted — obs (board), board-1203 frames 13-15).

**Predicted board class**:

| frames | class | why |
| --- | --- | --- |
| n = 1..6 (6) | `same-split` | both place n; kernel accepts (K1, K5) |
| n = 7, 8 (2) | `liftoff-more-planes` | libliftoff 6, advise 5 + target (frame 16 pattern) |

**Board must settle**: the n = 7, 8 frames depend on frame 16's target-reservation pattern repeating; and on all-pairs-intersecting frames, libliftoff's search finding a rank-consistent assignment for n = 5, 6 (section 6, item 3).

### 3.2 zperm — 168 frames (sweep:359, z_orders sweep:579)

**Content** (obs (host), regeneration): every z order of n layers — all n! for n ≤ 4, else identity, reversed, n-1 rotations, n-1 adjacent swaps (2n) — in two variants: `overlap` (640x400 staircase slots, **every pair intersects**) and disjoint (vertical strips; adjacent strips touch but share no area, so no pair intersects — **inferred** from the generator's rectangles and libliftoff's area-intersection rule, xcheck-doc:151). Layer counts: n=2: 4, n=3: 12, n=4: 48, n=5: 20, n=6: 24, n=7: 28, n=8: 32. All AR24 1:1.

**Kernel answer**: no refusal expected for any frame. Same reasoning as fill: no scaling, no YUV, six enabled planes maximum, zpos duplicates normalised (K1, K5).

**Planners**: ranks are distinct 0..n-1 (driver:1088-1113), so the z permutation only relabels which layer carries which rank — the assignment problem is the same for every order of a given n. For n ≤ 6 a rank-consistent assignment exists on the Weston zpos state (bottom rank on 31 at zpos 0, middle ranks on the four zpos-1 overlays, top rank on 59 at zpos 2 — **inferred** from K1 and the plane order rule); for the overlap variant libliftoff must find one (relative zpos is preserved between intersecting layers, xcheck-doc:151), for the disjoint variant it faces no order constraint at all. Frames 13-15 of board-1203 are the direct precedent: 4, 5 and 6 layers, two to four overlays at duplicate current zpos, `placed=n/n`, accepted (obs (board)). For n = 7, 8 libliftoff places 6 and composes 1-2 (frame 16 precedent); advise places 5 + target.

**Host counts** (baseline §5.2): `zperm a4 r60 c104`, identical in both settings. Decomposition **inferred**, arithmetically forced: a4 = n=2 (libliftoff places on 31 + one overlay, no duplicate in the request), c104 = n=3..6 (12+48+20+24 = 104: the fake refuses libliftoff's duplicate-zpos requests once two overlays are used; the real kernel accepts — board-1203 frames 13-15), r60 = n=7, 8 (28+32; on the host libliftoff cannot place 7-8 layers at all, so both sides "reject").

**Predicted board class**:

| frames | class | why |
| --- | --- | --- |
| n = 2..6 (108) | `same-split` | both place n; the host's c104 flips because the kernel normalises duplicates (K1, obs (board) frames 13-15) |
| n = 7, 8 (60) | `liftoff-more-planes` | libliftoff 6, advise 5 + target (frame 16 pattern) |

**Board must settle**: whether libliftoff's search finds the rank-consistent assignment for **every** order of the overlap variant at n = 5, 6 (22 frames) — the board observed only a handful of 3-layer orders (frames 13-15, 30-32). Any order where the search fails instead flips that frame to `advise-more-planes` (advise n, libliftoff fewer). The 60-frame n ≥ 7 count assumes the frame-16 pattern repeats for every order.

### 3.3 fmt — 26 frames (sweep:378)

**Content** (obs (host), regeneration): 13 frames, one layer alone in each of the 13 formats (full-screen, 1:1), then 13 frames of the same format over an AR24 full-screen base. The 8 YUV frames are YUYV, UYVY, NV12, NV21 alone and over base. Subsampled sources are even (`even_for`, K6).

**Kernel answer**: no refusal expected. Every format is in every plane's list (K6). One YUV layer needs one FetchYUV: NV12/NV21 the FETCHECO capability, YUYV/UYVY the PACKED_YUV422 capability, both held by the four FetchYUV; the AR24 base 1:1 goes on a FetchLayer or any free unit (K5). Two layers never approach the caps. The generated buffers carry no colour encoding, so the BT.709 full-range refusal (K6) is not reached (**inferred**).

**Board precedent**: NV12 accepted in a two-layer combo and upscaled 2x, and XR24 upscaled (board-1203 frames 27, 28, 22, obs (board)). **YUYV, UYVY, NV21 and the other non-primary formats have no board precedent** — their acceptance rests on the source (K6) alone.

**Planners**: advise's profile lists all 13 formats (expect §3 row R5: same), so advise places every frame; libliftoff checks format against `IN_FORMATS` itself (xcheck-doc:38) and the planes list all 13, so it places every frame too.

**Host counts** (baseline §5.2): `fmt a26`, both settings — the one family where host and board predictions agree without a flip.

**Predicted board class**: `same-split` 26 (both place 1 or 2 on every frame).

**Board must settle**: the 20 frames that use the ten formats without board precedent — the four YUYV/UYVY frames (packed 4:2:2 on FetchYUV has never been exercised on this board), the two NV21 frames, and the 14 frames of the seven RGB formats AB24 XB24 RA24 RX24 BA24 BX24 RG16.

### 3.4 scale — 12 frames (sweep:397)

**Content** (obs (host), regeneration; factors read from sweep:397-447): destination 320x200 AR24; six factors — 2x up (src 160x100), 4x up (80x50), 2x down (640x400), 4x down (1280x800), 16x down (5120x3200), width-only 2x up (160x200) — each alone (n=1) and over an AR24 full-screen base (n=2). The 16x-down source is scaled on both axes above 2048 (5120x3200), so it breaks K4 as well as K3.

**Kernel answer**:

- The 6 upscale frames (2x, 4x, width-only): **accepted**. Ratio ≤ 4 ≤ 2048 (K3); both-axes-scaled sources are far below 2048 (K4); a scaled layer needs at most one HScaler, one VScaler (the width-only factor needs the HScaler alone) and one FetchYUV — no contention (K2, K5). Precedent: 2x upscale of XR24 and of NV12 accepted on 2026-12-03 (board-1203 frames 22, 28, obs (board)).
- The 6 downscale frames (2x, 4x, 16x, alone and over base): the scaled layer is **refused**, expected errno `-EINVAL` (**inferred**, section "Tags"): `max_scale = DRM_PLANE_NO_SCALING` (K3); the 16x pair also violates the 2048 both-axes source limit (K4). Precedent: frame 23 `combo-downscale-2x` — libliftoff asked the kernel and was refused, the layer composed, the refusal itself only **inferred** from the composed result because no errno is logged (obs (board), board-1203 frame 23 triage).

**Planners**: advise's profile has no downscale (SCALING) and allows upscale to 2048 — it matches the kernel here (expect §3 row R8: "same on limits"). advise therefore composes exactly the 6 downscale frames' scaled layers and places the 6 upscale frames' layers. libliftoff has no static scaling rule: it asks the kernel, is refused on the downscale frames, and composes those layers (frame 23 pattern). The over-base frames: both sides place the base, placed 1/2 — the observed frame 23 shape (`same-split`, obs (board)). The alone frames: both sides place nothing, placed 0/1.

**Host counts** (baseline §5.2): structural `scale l12` (the structural core runs `profile generic`, which applies nothing and the topology file carries no `scaling=` lines, so the planes have no scaling capability and the core refuses all 12 while the accept-all fake lets libliftoff place them — mechanism **inferred** from `compare.rs:448-452`, `core_side.rs:147,225` and the l12 count); full `a6 r6` (the imx95dpu profile accepts the 6 upscale frames on both sides and refuses the 6 downscale frames on both sides — on the host "both-reject" because host libliftoff must place every layer to count as accepted, section 1).

**Predicted board class**:

| frames | class | why |
| --- | --- | --- |
| upscale, alone + over base (6) | `same-split` | both place every layer: 1/1 alone, 2/2 over base; kernel accepts (K3, K4) |
| downscale, over base (3) | `same-split` | both place 1/2, the scaled layer composed by both (frame 23 precedent) |
| downscale, alone (3) | `same-split` **predicted with a caveat** | both place 0/1; `same-split` holds only if an all-composed frame verdicts `accept` on both sides — no board precedent exists for placed=0, and one reject would make these `verdict-disagree` (real:1086) |

**Board must settle**: the verdicts of the three alone-downscale frames (placed 0), and confirmation that the kernel refuses all six downscale layers with `-EINVAL` — which the board page can only infer from composed results, as on 2026-12-03, unless the run adds errno logging.

### 3.5 tie — 12 frames (sweep:449)

**Content** (obs (host), regeneration): n = 2, 3, 4; two z orders each (all layers equal z; first two equal, rest above); overlap and disjoint slot variants. Equal layer z maps to **distinct ranks** in driver (stable sort, later-in-frame on top; driver:1088-1113; gen-notes §10), so on the wire these are ordinary distinct-rank frames — the tie is a harness mapping, and gen-notes §10 calls the tie family the sanity test of that mapping.

**Kernel answer**: no refusal expected (AR24 1:1, n ≤ 4, K1 K5 K6). advise writes consecutive distinct zpos (obs (board)); libliftoff re-sends the current values, duplicates included, and the kernel normalises them (K1; obs (board) frames 13-15 accepted two to five overlays at zpos 1).

**Planners**: both place all n for n ≤ 6 (rank-consistent assignment exists, as in zperm; libliftoff faces no order constraint in the disjoint variant).

**Host counts** (baseline §5.2): `tie a4 c8`, both settings. Decomposition **inferred**: a4 = n=2 (one overlay used, no duplicate), c8 = n=3, 4 (the fake R6c refuses libliftoff's duplicate-zpos requests; the real kernel accepts).

**Predicted board class**: `same-split` 12.

**Board must settle**: the rank mapping's first real test (gen-notes §10) — if driver's stable sort ever disagreed with core's tie handling, tie frames would show it as a class mismatch; none is predicted. The n=3, 4 overlap orders depend on the same search behaviour as zperm (section 6, item 3).

### 3.6 alpha0 — 24 frames (sweep:471)

**Content** (obs (host), regeneration): n = 2..8; per n, the frames with one layer at alpha 0 — every position for n ≤ 4, first and last for n ≥ 5 — plus one frame with **all** layers at alpha 0. Layer counts: n=2: 3, n=3: 4, n=4: 5, n=5..8: 3 each. All AR24, full-screen, distinct z ranks; visible layers after the drop: n-1 (one-zero frames) or 0 (all-zero frames).

**Kernel answer**: the alpha-0 layers never reach the kernel — `real` drops them from both sides (real:19) and libliftoff ignores them in the search (xcheck-doc:39). The visible layers are 1:1 AR24 full-screen: no refusal expected (K1, K5, K6). Alpha itself would be accepted at any value anyway (K7).

**Planners**: both see only the visible layers. Visible 1..6 (the 15 one-zero frames of n ≤ 7): both place all visible (frames 13-15 pattern). All-zero (7 frames): both place 0. Visible 7 (the two n=8 one-zero frames): the frame-16 pattern — advise 5 + target, libliftoff 6.

**Host counts** (baseline §5.2): `alpha0 a12 r2 c10`, both settings; baseline §5.1 notes the 24 frames were compared without their alpha-0 layers. The decomposition is **not** forced arithmetically (the drop changes effective layer counts in ways the fake's R6c and all-placed rule interact); the r2 are plausibly the two n=8 one-zero frames (visible 7 > 6 planes, both sides fail to place all — **inferred**). The page cites the totals only.

**Predicted board class**:

| frames | class | why |
| --- | --- | --- |
| all-zero (7) | `same-split` **predicted with a caveat** | both place 0 of 0 visible; holds only if the empty request verdicts `accept` on both sides — no board precedent for an all-invisible frame |
| one-zero, visible ≤ 6 (15) | `same-split` | both place all visible |
| one-zero, visible 7 (2) | `liftoff-more-planes` | frame-16 pattern |

**Board must settle**: the verdicts of the seven empty frames, and that the alpha-0 drop happens identically on both sides at run time (real:19 is the harness's own rule, read from source).

### 3.7 rand — 200 frames (sweep:499)

**Content** (obs (host), regeneration — measured over the 200 frames): layer counts 1..8 with n ≥ 7 in **69** frames; 80% of layers 1:1, else a factor applied to **both** axes from (1,2), (2,1), (1,4), (4,1); alpha 0xFFFF 80% else 0x8000/0x0001 — **no alpha-0 layer occurs**; blend from the topology's list 20% of the time (all three accepted, K7); transform always `ROTATE_0`; 70% of layers AR24, else a random format of the 13; destinations inside the output, arbitrary position; subsampled sources even. Frames containing at least one: downscale layer — **79**; layer scaled on both axes above the 2048 source limit — **26** (all of these also downscale); two or more H-scaled layers — **71**; two or more V-scaled layers — **71**; five or more scaled-or-YUV layers — **2**; a YUV layer — **92**. Cross-categories by layer count: n ≥ 7 only — **24**; n ≤ 6 with a blocked layer — **54**; n ≥ 7 with a blocked layer — **45**; n ≤ 6 without — **77**.

**Kernel answer** (errno `-EINVAL` where refused, **inferred**, section "Tags"):

- Downscale layers (79 frames): refused, K3. advise composes them statically (SCALING); libliftoff is refused and composes — the counts agree because the profile matches the source (expect §3 R8).
- Two or more H-scaled or two or more V-scaled layers (71 frames each category): the second user of a scaler is refused (K2); advise composes the excess (profile group SCALED_H / SCALED_V cap 1, expect §3 R13 "same on the counts for a single CRTC").
- Five or more scaled-or-YUV layers (2 frames): the fifth FetchYUV assignment fails, "failed to find fetchunit" (K5, `P`dpu95-kms.c:248-253); advise composes the excess (group SCALED∪YUV cap 4).
- Both-axes-scaled sources above 2048 (26 frames): refused by K4 as well as K3; the profile's max_source is 8192 (expect §3 R11 "looser") but those frames are downscale regardless, so advise composes them too — no count divergence.
- No refusal expected for: alignment (even sources, K6), placement (inside the output), colour (no encoding set), rotation (none), zpos (K1), plane count (libliftoff places at most 6).
- Every final request is expected to verdict `accept`: refused layers are composed out and the remainder re-submitted (obs (board), board-1203: all 34 final verdicts accept, including frame 23's refused downscale).

**Planners**: for n ≤ 6 both sides place n minus the blocked layers, and the blocked sets have equal size (profile = source on the limits and counts) — the identity of the blocked layer may differ between the two, but the placed counts do not. For n ≥ 7, advise composes and reserves the target (placed 5, or fewer when many layers are blocked: `min(n - blocked, 5)` — **inferred** from frame 16 and advise-src:15-16), while libliftoff places 6 minus however many of those 6 the kernel refused.

**Host counts** (baseline §5.2): structural `rand a22 r143 c30 l5`; full `a26 r123 c51`. These do not decompose cleanly (the host's all-placed acceptance rule and R6c interact with the blocked layers in ways this page does not re-derive); they are cited as the host baseline the board page counts against (baseline §5.2: "These classes predict nothing about a kernel").

**Predicted board class**:

| frames | class | why |
| --- | --- | --- |
| n ≤ 6, no blocked layer (77) | `same-split` | both place n |
| n ≤ 6, blocked layer(s) (54) | `same-split` | both place n - blocked; kernel refusal and profile blocker agree on the count (expect §3 R8, R13) |
| n ≥ 7, no blocked layer (24) | `liftoff-more-planes` | libliftoff 6, advise 5 + target (frame 16 pattern) |
| n ≥ 7, blocked layer(s) (45) | split between the three classes — **board-settled** | if every blocked layer is among libliftoff's 6 placed: 1 blocked → `same-split` (5 = 5), 2 or more → `advise-more-planes` (e.g. 4 vs 5); if a blocked layer is the one libliftoff composes for overflow instead: `liftoff-more-planes` or `same-split`. Which layers libliftoff's search composes for overflow is not predictable from source |

**Board must settle**: the exact split of the 45 mixed frames; whether advise's target reservation caps placed at 5 exactly as frame 16 showed when the composition comes from static blockers rather than overflow (frame 16 is the only observed instance, and there the overflow and the blockers coincide); and per-trial errno, if the run logs any.

## 4. Predicted totals (plain run, `TEST_ONLY` only, no opt-ins)

Certain predictions plus the 45 mixed rand frames distributed by section 3.7's rule (sum 450):

| class | predicted | certain part | range from the 45 mixed rand frames |
| --- | --- | --- | --- |
| `same-split` | 317..362 | fill 6, zperm 108, fmt 26, scale 12, tie 12, alpha0 22, rand 131 | 0..45 |
| `liftoff-more-planes` | 88..133 | fill 2, zperm 60, alpha0 2, rand 24 | 0..45 |
| `advise-more-planes` | 0..45 | — | 0..45 |
| `both-reject` | 0 | — | — |
| `verdict-disagree` | 0 expected | — | the 10 placed-0 frames (scale 3, alpha0 7) are the only risk (sections 3.4, 3.6) |
| `not-compared` | 0 expected | no skip reason is expected: the set uses only the 13 topologised formats, unlike board-1203 frame 29 (HWLX, unknown fourcc, outside the list) | — |

Timing (obs (board), board-1203 §4): apply took 6.38 ms at 6 layers and 6.30 ms at 7 layers; the 50 ms per-frame bound the BCM sweep pages used leaves room for the heavy-rejection rand frames, but those frames cost several trial commits (frame 23: "several trial commits", board-1203). The board page should record whichever `--timeout-ns` it runs with and count `liftoff-timeout` apart, as the rpi5 sweep page did ([liftoff-board-sweep-rpi5-2026-12-16.md](liftoff-board-sweep-rpi5-2026-12-16.md)).

The composition-layer opt-in (the `liftoff-composition-layer on` header line gen-notes §11 describes, the driver's `--comp` path, composition layer at zpos 0 with the frame layers based at 1; driver:1071-1073, 1140) changes the n ≥ 7 picture — frame 16's triage says a like-for-like run needs `liftoff_output_set_composition_layer` (board-1203 frame 16, Handoff H2) — and is **not** predicted here. A modeset opt-in is not needed: CRTC 39 is active and board-1203 ran without one (obs (board)).

## 5. What the board must settle, in one list

1. The verdicts of the ten placed-0 frames (scale alone-downscale 3, alpha0 all-zero 7): `same-split` if both sides verdict an all-composed/empty request `accept`, `verdict-disagree` otherwise (real:1086). No board precedent exists for placed=0.
2. The class split of the 45 mixed rand frames (section 3.7), above all whether advise's target reservation behaves as in frame 16 when composition comes from static blockers.
3. libliftoff's search success on all-pairs-intersecting frames with duplicate current zpos at n = 5, 6 visible layers: the 22 zperm overlap frames of n = 5, 6, the 2 fill and 4 alpha0 one-zero frames (visible 5 and 6) at those counts, and the 4 tie overlap frames of n = 3, 4 assume it places every layer, as frames 13-15 and 30-32 did for the orders they saw. A search failure flips a frame to `advise-more-planes`.
4. The kernel refusals themselves — downscale (K3, K4), scaler contention (K2), fetch exhaustion (K5) — which the board can only infer from composed results unless the run logs errnos (board-1203 §7). Expected errno `-EINVAL`, **inferred**.
5. The 20 fmt frames of the ten formats without board precedent, above all YUYV/UYVY (packed 4:2:2 on FetchYUV) and NV21.
6. Weston's zpos state at run time (it differed from the file's `zpos_now` on 2026-12-03, obs (board)): it changes which planes libliftoff picks and whether a request carries duplicates, not the verdicts (K1). Record it, as board-1203 did.
7. Whether any large rand frame exceeds the run's timeout bound (section 4).

## 6. Not known

- The Toradex 6.6.157 tree's differences from the NXP tag in the cited files (**inferred** match; expect, tags).
- The errno of every refusal above (**inferred**, section "Tags"); no board run has logged one.
- libliftoff's search behaviour on the unobserved z orders and all-pairs-intersecting frames (item 3); its source is pinned at c4226a7 but the search's backtracking depth was not read for this page.
- The exact composition of the host fake's rand counts (baseline §5.2); this page cites them without decomposing them.
- Whether the board's `dpu95` on rev 2.0 assigns fetch units in the first-fit order the NXP tag shows (K5) — the board page's refused-layer triage will say.
- The SoC-rev dependence of K2 is settled for this board (rev 2.0, obs (board)); a rev 1.x board would refuse any vertical scaling — not this board.

Sources: the pages and files named in "Tags and sources"; `docs/liftoff-board-expect-imx95-source.md` §1-§3; `docs/liftoff-board-imx95-2026-12-03.md`; `docs/liftoff-sweep-baseline-am62p-imx95-2026-12-17.md` §1-§6; `docs/liftoff-fake-replay-edge-rule-imx95-2026-12-15.md`; `docs/libliftoff-crosscheck.md`; `tools/liftoff-crosscheck/src/{sweep,real,compare,xcheck}.rs`, `src/main.rs`, `c/real/driver_real.c`, `notes/frame-generator.md`, `topologies/imx95-observed.xcheck`; `crates/composition-core/src/advise.rs`.