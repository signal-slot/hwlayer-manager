# Expected verdicts for the generated sweep frames on TI DSS / tidss (Verdin AM62P, A53 Linux path), from source

Written 2026-12-17 as the prediction page for the board leg of WP5-04 "generated frames on a board" on the Verdin AM62P. It extends [`liftoff-board-expect-am62p-source.md`](liftoff-board-expect-am62p-source.md), which predicts the 35-frame hand-made set, to the seven families of the generator: `fill`, `zperm`, `fmt`, `scale`, `tie`, `alpha0`, `rand` (`tools/liftoff-crosscheck/src/sweep.rs`, `tools/liftoff-crosscheck/notes/frame-generator.md`), swept on `tools/liftoff-crosscheck/topologies/am62p-verdin.xcheck`.

**This page is a prediction from source. It is not a measurement. No board and no device was used, nothing was run against a kernel, and no milestone (M1, M2, M3) is claimed.** It is A53 Linux portability evidence at most; the AM62P M3 path is the R5F and is not touched. The board run triages its classes against this page and must correct it where it is wrong.

Tags: **read from source** (a repository page or file that itself cites the kernel or libliftoff file; the citation is given) / **inferred** (derived by this page from those readings, or DRM-core / libliftoff behaviour not re-read) / **observed host (2026-12-17)** (regenerated on the host into `$TMPDIR`, counted from the files, nothing committed) / **observed board (2026-12-14, 2026-12-15)** (cited from the named board pages, not repeated). Nothing on this page is *observed board* for the sweep itself.

## 0. What the prediction rests on

### 0.1 Sources

| Short name | File | What it gives here |
|---|---|---|
| EXP | [`liftoff-board-expect-am62p-source.md`](liftoff-board-expect-am62p-source.md) | tidss facts T1-T12, the three planners, the opaque-blend case |
| B35 | [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) | what the board did with the 35 frames (observed board 2026-12-14) |
| LIM | [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) | plane order, scaling limits, formats, blend, zpos (TDX `9764efd3fe8e`) |
| REG | [`am62p-dss-register-source-2026-12-16.md`](am62p-dss-register-source-2026-12-16.md) | `dispc_vid_calc_scaling` step by step, which values are refused (TDX `81fb03d37`, the 6.6.138 merge) |
| POF | [`am62p-tidss-primary-off-source.md`](am62p-tidss-primary-off-source.md) | no primary-plane rule in DRM core or tidss |
| XS | [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md) | 16x up, 40x and 64x down on overlay 41 accepted and shown (observed board 2026-12-15) |
| OO | [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md) | overlay 41 alone with primary 31 off accepted (observed board 2026-12-15) |
| EDGE | [`liftoff-fake-replay-edge-rule-verdin-am62p-2026-12-15.md`](liftoff-fake-replay-edge-rule-verdin-am62p-2026-12-15.md) | fake-model replay of the 35 frames; the edge rule is not what decides them (observed host 2026-12-15) |
| BASE | [`liftoff-sweep-baseline-am62p-imx95-2026-12-17.md`](liftoff-sweep-baseline-am62p-imx95-2026-12-17.md) | frame counts per family, sha256 per chunk, fake-model classes (observed host 2026-12-17); its counts are cited, not recomputed |
| LL | `tools/liftoff-crosscheck/notes/libliftoff-c4226a7.md` | libliftoff c4226a7: plane order, zpos rules, search, invisible layers |
| PROTO | `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`, `driver_real.c`, `src/real.rs` | what a board verdict and a class are (`classify`, `real.rs:1070-1089`) |

The kernel is the Toradex vendor kernel `6.6.138-7.6.1` of the Torizon image (observed board 2026-12-14, 2026-12-15); the source readings are at TDX `9764efd3fe8e` (v6.6.163, LIM) and `81fb03d37` (v6.6.138 merge, POF and REG); POF's drift check found no change in the cited tidss and DRM code between the two (read from source). That the installed kernel equals the read tree is **inferred**.

### 0.2 What a class is on the board

`real` mode joins three planners on the same device and the libliftoff C driver (EXP section 1). The class of a frame is `classify` (`src/real.rs:1070-1089`, read from source): `not-compared(...)` if libliftoff or advise skipped the frame; both accept and equal `placed` is `same-split`; advise placed more is `advise-more-planes`; libliftoff placed more is `liftoff-more-planes`; one side accepts and the other rejects is `verdict-disagree`; both reject is `both-reject`. `placed` counts layers directly on a plane; a layer libliftoff cannot place is reported composed and the frame still reads `accept` (PROTO). **These classes are not the fake-model classes of BASE section 5.** The fake driver answers `accept` only when libliftoff places every layer, so its `both-reject` rows (60 of 64 `zperm` frames) are frames that board mode reports as `accept` with fewer layers placed. Do not read BASE's counts as predictions for the board.

### 0.3 The facts that decide the families

| # | Fact | Tag |
|---|---|---|
| S1 | **Two planes reach the output**, 31 primary (`vidl1`, lite) and 41 overlay (`vid`, full); 2 is the whole plane budget, `n_max = min(P+2, 16) = 4` | read from source (topology file; LIM section 1; BASE section 2) |
| S2 | **The generator never emits an opaque layer on this topology.** Both planes offer `premul,coverage` only, so `base_blend` is premultiplied (`topo()`, `src/sweep.rs`): 911 `premul` and 47 `coverage` layers in the files (BASE section 3). This **removes the cause of B35's result** (libliftoff placing 0 layers on 31 of 34 frames because the harness's value 2 for `opaque` is not in tidss's enum `Pre-multiplied=0, Coverage=1`, B35 section 5.2, observed board 2026-12-14). libliftoff can place every sweep layer. | read from source (sweep.rs; BASE) plus observed board 2026-12-14 for the enum; the consequence is **inferred** |
| S3 | The common format of the generator is the first format in dump order that every plane lists: **`AR12` (ARGB4444)**, 16 bits per pixel, with an alpha channel. `fill`, `zperm`, `tie`, `alpha0` and `scale` all use it; the layers are `premul`, alpha 0xFFFF. | read from source (`topo()`; the topology's first `format` line); the frame files carry `buffer ... AR12 0x0` (observed host 2026-12-17) |
| S4 | **libliftoff does not read sizes, scaling or formats beyond `IN_FORMATS`**; every hardware rule comes from the kernel `TEST_ONLY` it sends (LL section 8, last bullet). It never writes plane `zpos` (it only reads the current value: plane 31 is 0, plane 41 is 1, `props` of 2026-12-15, observed board). The plane list is primary first, then 41. | read from source (LL sections 2.3, 8); plane zpos values observed board 2026-12-15 |
| S5 | **libliftoff zpos rules** (`check_layer_plane_compatible`, LL section 8): a layer whose z is below the layer on the primary may not go on a non-primary plane whose zpos is above the primary's (no underlay); a non-primary plane is refused if another **unplaced, intersecting** layer with higher z exists; layers are tried highest z first. With plane zpos fixed at 0 (31) and 1 (41) and never rewritten, the higher-z layer of two **intersecting** layers must be on 41 and the lower on 31. | read from source (LL); whether rule (4) also binds non-intersecting layers is not settled by the note, so it is not used below |
| S6 | **Harness z.** `driver_real.c:1088-1113` sets each layer's libliftoff `zpos` to its rank in a stable sort of the frame's `z`, equal `z` later-on-top; the Rust planner also sorts stably. So the `tie` family reaches libliftoff as distinct ranks. | read from source (`driver_real.c:1088-1113`; LL section 9; `notes/frame-generator.md` section 10) |
| S7 | **composition-drm reads zpos 0..1 as fixed 0 and 1**, because the `drm` crate types a 0..1 range as Boolean; the Rust planners therefore never write a plane zpos. libliftoff sees the same current values and never writes them either. | observed board 2026-12-14 (B35 section 5.3; `probe-raw.txt`) |
| S8 | **Rust side budget.** `advise` takes a composition target on one plane, so a frame with 3 or more layers puts **at most 1 layer directly on a plane** (observed board 2026-12-14: `advise_placed=1/n` on every frame of 3 or more layers, B35 section 4). `Engine::validate` rejects those frames with `NoPlane{IN_USE}` and has no composition (`plan=reject`); the class uses `advise`. | observed board 2026-12-14 (B35 section 4); the generalisation to every 3+ layer frame is **inferred** |
| S9 | **libliftoff has no composition layer in this sweep.** The generator writes no `liftoff-composition-layer on` and no `liftoff-modeset on` header (BASE section 1; `notes/frame-generator.md` section 11 step 3). With 2 planes and more than 2 visible layers, libliftoff therefore places up to 2 layers and leaves the rest unplaced (LL section 8: the composition-layer validity rule applies only when a composition layer exists). | read from source (LL section 8; frame-generator notes section 11); the 2-of-n result is **inferred** from S1, S5 and the search description |
| S10 | **tidss accepts what the generator can ask in the plane check, except a size change on the lite plane.** `dispc_plane_check` returns `-EINVAL` on plane 31 when `src_w != crtc_w` or `src_h != crtc_h` (`tidss_dispc.c:2192-2199`; LIM section 2). On plane 41 the scaler limit is `fir_xinc >= 0x20000` (16x up) and horizontal `xinc <= 32` with `downscale_limit` 4 (source up to 1280 wide) or 2 (wider): 128x or 64x down; vertical has no such check (REG section 3.2). | read from source (LIM, REG) |
| S11 | The DRM-level plane check passes `can_position = true` and `min_scale = 0`, `max_scale = INT_MAX`; a plane partly outside the CRTC is clipped. Every generated layer lies inside the output (`edge=off`), so no clipping case arises. No primary-plane rule exists, so the primary may be off with only 41 on (POF section 1-2, read from source; accepted on the board, OO, observed board 2026-12-15). | read from source (POF, LIM); observed board 2026-12-15 |
| S12 | **Framebuffer size.** DRM `mode_config` min is 8x8 and max 8096x8096 for tidss (`tidss_kms.c:255-258`, read from source, LIM section 4). A buffer with a side below 8 is refused when the framebuffer is made (`drmModeAddFB2`, DRM core, **inferred**: the core check was not re-read here). The driver reports that as `skipped:addfb-EINVAL` (PROTO table), which is `not-compared(liftoff-skipped)` (`classify`). Frame 29 of B35 was skipped in the same way for an unmakeable format (observed board 2026-12-14). | min size read from source; the AddFB2 refusal inferred |
| S13 | The CRTC must be active when the sweep starts, or the frames are `skipped:crtc-inactive`, not compared (frame-generator notes section 11 step 3). B35 observed the CRTC lit after the container stopped (observed board 2026-12-14). | read from source (notes); observed board 2026-12-14 |

### 0.4 Frame counts

From BASE section 3 and 4 (observed host 2026-12-17, `GEN_VERSION=1`, seed `0x5eed11f70ffc4226`, 200 samples, no family thinned): `fill` 4, `zperm` 64, `fmt` 58, `scale` 12, `tie` 12, `alpha0` 12, `rand` 200, total 362 in 10 chunk files. The sweep was regenerated on the host for this page into `$TMPDIR` (never the repository); the chunk files for `scale` and `zperm` had the sha256 values of BASE section 4.1 (`11267988...`, `8e70a685...`), and the counts below were taken from those files (observed host 2026-12-17). No frame file is committed (`scripts/check-no-sweep-frames.sh`: `NO-SWEEP-FRAMES OK`).

## 1. Summary

Predicted class counts for the 362 frames (all **inferred** from the rows of section 2, not measured; the `rand` split is approximate, section 2.7):

| family | frames | same-split | liftoff-more-planes | advise-more-planes | not-compared | kernel errno in a final verdict |
|---|---|---|---|---|---|---|
| fill | 4 | 2 | 2 | 0 | 0 | none |
| zperm | 64 | 4 | 60 | 0 | 0 | none |
| fmt | 58 | 58 | 0 | 0 | 0 | none |
| scale | 12 | 10 | 2 | 0 | 0 | none (`EINVAL` expected only inside searches, 2.4) |
| tie | 12 | 4 | 8 | 0 | 0 | none |
| alpha0 | 12 | 8 (up to 11 only if the 3 all-zero frames are kept, 2.6) | 4 | 0 | 0 (up to 3, 2.6) | none |
| rand | 200 | about 97 | about 97 | 0 expected | 6 | none expected |
| total | 362 | about 183 | about 173 | 0 | 6 (to 9) | none |

The shape of the prediction (inferred):

- **Frames with 2 or fewer layers agree**: both sides place every layer, so the class is `same-split`.
- **Frames with 3 or 4 layers split the other way from B35**: libliftoff places 2 layers, `advise` places 1 plus its composition target, so the class is `liftoff-more-planes`. On B35 the harness's opaque value made libliftoff place 0 and every frame was `advise-more-planes` (34 of 34); with premultiplied layers that sign flips for the frames that do not fit (S2, S8, S9).
- **No kernel refusal is expected to reach a final verdict.** The kernel's `EINVAL` for a size change on the lite plane is expected inside the search of a planner (2.4), not in a frame's `accept` / `reject`.
- **`advise-more-planes` is expected for no frame.** If the board shows some, the cause is a libliftoff rule that is stricter than core's (S5), a kernel refusal, or a wrong reading here; each is a finding.

## 2. Per family

### 2.1 `fill`: 4 frames, identical full-screen 1:1 layers, n = 1..4

Generator: `n_max` frames, layer `i` full output size (1024x600), AR12, z = i, premul, alpha 0xFFFF (read from source, `Topo::fill`, `src/sweep.rs`).

| frame | libliftoff | advise | class | kernel |
|---|---|---|---|---|
| n=1 | 1/1 on plane 31 | 1/1 | same-split | accept |
| n=2 | 2/2: lower layer on 31, higher on 41 (S5) | 2/2 | same-split | accept |
| n=3 | 2/3: second-highest on 31, top on 41; the lowest is unplaced | 1/3 plus target | liftoff-more-planes | accept |
| n=4 | 2/4, the same shape | 1/4 plus target | liftoff-more-planes | accept |

Mechanism (inferred from S5, S8, S9): the search walks plane 31 then 41 with layers highest z first; the first branch (top layer on 31) leaves 41 without a compatible layer because of the no-underlay rule, so it scores 1; the next branch (second layer on 31, top layer on 41) scores 2 and ends the search by the pruning rule (LL section 8). Every test commit of the search is two full-screen 1:1 planes, which tidss accepts (S10: no size change, no scaling; observed board 2026-12-14 for the same two-plane shape on `combo-2-layers`). **Kernel errno: none expected.** Plane-count rows of EXP section 5 (`combo-3-layers` ... `combo-7-layers`) read the same except that libliftoff there placed 0 (S2).

### 2.2 `zperm`: 64 frames, z permutations of n = 2..4 layers, disjoint and overlapping

Generator: for n = 2, 3, 4 every permutation of z (2, 6, 24), each as a disjoint-columns frame and an overlapping frame (the overlapping slot is half the output, shifted so neighbours overlap); counts 2x(2+6+24) = 64 (BASE section 3). Every layer is 1:1 AR12 premul inside the output (read from source, `Topo::zperm`, `slot`).

- **n = 2: 4 frames, `same-split` 2/2 vs 2/2.** The higher-z layer goes to 41 in libliftoff (S5) and in core (fixed zpos 0 and 1, S7); for the reversed-z frames core's plane order is the swap of the forward one. This is the same shape as B35 `a-over-b`, `b-over-a`, `zpos-bg-on-top-2`, where core placed 2/2 with the layer of higher `z` on 41 (observed board 2026-12-14). Kernel: no restack is asked of the kernel, because neither planner writes plane zpos (S7); the S7-3 kernel check stays unmade (as B35 section 5.0 recorded).
- **n = 3: 12 frames, `liftoff-more-planes` 2/3 vs 1/3.** n = 4: 48 frames, 2/4 vs 1/4. For overlapping frames the mechanism is 2.1; for disjoint frames no unplaced layer intersects a placed one, so rule (5) is not in play and libliftoff finds 2 even more easily. Either way the placed count is 2 (inferred: any two layers can be on 31 and 41 at 1:1; the only order-dependent rule, S5, can be satisfied by the higher-z of the pair on 41).

Total: 4 `same-split`, 60 `liftoff-more-planes`. **Kernel errno: none expected**: no plane is scaled, no position is outside the CRTC (S10, S11), and two planes at once are accepted (observed board 2026-12-14). This family is the largest in the sweep and the one where the sign of the class difference is wholly decided by S2 and S9.

### 2.3 `fmt`: 58 frames, each of the 29 formats alone, then each over a common layer

Generator: 29 frames of one layer (`F` alone, 256x150 at 0,0, z 0), then 29 frames of two layers (AR12 full-screen at z 0, `F` 256x150 at 0,0 at z 1); `2F` with `F` = 29 (BASE section 3). Formats are the 29 of the topology: ARGB4444 ... NV12 (LIM section 3; read from source).

- **Alone (29 frames): `same-split` 1/1.** libliftoff tries plane 31 first. Whether the lite pipe renders YUV is not shown by the driver (LIM section 3 inferred row), and the driver does not refuse it: YUV needs a CSC entry for the plane's encoding and range, which the defaults (BT601, full range) provide (`tidss_dispc.c:2180-2189`; LIM section 3, read from source). So plane 31 is expected to accept `YUYV`, `UYVY` and `NV12` at 1:1; if the kernel refused one, libliftoff would go on to 41 and the final verdict, and the class, would not change (only the refusal list would).
- **Over the common layer (29 frames): `same-split` 2/2.** The base layer (z 0) goes to 31 and the small layer (z 1, intersecting the base at 0,0) to 41 (S5), so the **YUV layer meets the full pipe**. On plane 41 a YUV format forces the scaler path on (`scale_x` always, `scale_y` for NV12; REG section 3.2 step 1) even at 1:1; the 1:1 factor passes the checks of REG step 3 (read from source), and NV12 on 41 was accepted on the board (B35 `combo-nv12`, observed board 2026-12-14; `combo-nv12-upscale-2x`).
- Sizes and alignment: the small layer is 256x150 (even), the chroma rule (`src` x, y, width multiples of the subsampling) is met by the generator (`even_for`) and by origin 0 (T12 of EXP).
- Blend: every `fmt` layer is premultiplied (S2); a format without alpha (`XR24`, `RG16`) under premultiplied blend is accepted by the plane check (it does not look at the format's alpha; read from source, LIM section 5). Whether such a layer is displayed as opaque is a hardware matter that `TEST_ONLY` does not show (LIM section 5, inferred).

**Kernel errno: none expected.** The risk to the family is not the kernel's plane check but the harness: any of the 29 formats for which the C driver cannot make a dumb buffer or a framebuffer would be `skipped:dumb-<ERRNO>` or `skipped:addfb-<ERRNO>`, `not-compared(liftoff-skipped)`. Only XR24, AR24 and NV12 have been made on this board so far (observed board 2026-12-14); the other 26 are **not measured**. No skip is predicted, but the claim is only as strong as that.

### 2.4 `scale`: 12 frames, six factors, each alone and over a full-screen base

Generator (read from source, `Topo::scale`): a 256x150 destination at 0,0 (output/4), AR12, with source sizes: 2x up (128x75), 4x up (64x37), 2x down (512x300), 4x down (1024x600), 16x down (4096x2400), and width-only 2x up (128x150); once alone at z 0, once over a full-screen 1:1 base at z 1 (`scale.0000`-`0005` alone, `0006`-`0011` over the base, observed host 2026-12-17). The scaling limits that the Rust side uses are the file's first `scaling=` line: `up:0x100000/down:0x40000` (16x up, 4x down), taken from plane 41 and offered to **both** planes (`real.rs:179-198`; `options: ... scaling=up:0x100000/down:0x40000` observed board 2026-12-14). Plane 31 is `scaling=none` in the file but `real` does not read that.

| factor | kernel on 41 | kernel on 31 | advise (limit 4x down, 16x up) | libliftoff | class |
|---|---|---|---|---|---|
| 2x up, 4x up, width-only 2x up | accept (`fir_xinc` far above `0x20000`; 5 taps, 1x decimation) | `EINVAL` (src != dst) | places | places on 41 | same-split |
| 2x down (512x300) | accept (5 taps, input <= 1280) | `EINVAL` | places | places on 41 | same-split |
| 4x down (1024x600) | accept: exactly the 5-tap limit, no decimation needed (REG 3.2 step 3) | `EINVAL` | places (exactly at the 4x limit, inclusive by the test of `0x40000`, inferred) | places on 41 | same-split |
| **16x down (4096x2400)** | **accept**: source > 1280 so 3 taps and `downscale_limit` 2; `xinc = ceil(16/2) = 8` <= 32, decimated width 512 <= 2560 (REG 3.2 steps 2-3); vertical has no `xinc` check | `EINVAL` | **refuses by `SCALING`**: 16x > the file's 4x limit; composed | **places on 41** | **liftoff-more-planes** |

So: 10 `same-split` and 2 `liftoff-more-planes` (`scale.0004` alone and `scale.0010` over the base): alone, advise 0/1 vs libliftoff 1/1; over the base, advise 1/2 (the base direct, the target taking the other plane) vs libliftoff 2/2.

Basis for the 16x row: the kernel accepted 40x and 64x downscale on overlay 41, with `TEST_ONLY` and as shown commits, from AR24 sources 8000x4800 and 6400x3840 (observed board 2026-12-15, XS); REG section 4.1 cases D and E read the same arithmetic from source and put the 40x case at `xinc 20` and the 64x case at the `xinc = 32` limit. 16x is inside both. That the AR12 format changes nothing (16 bits per pixel against 32) is **inferred**: the scaling arithmetic reads sizes only. A 4096x2400 AR12 dumb buffer is about 19.7 MB (inferred arithmetic), well under the 147 MB buffer XS made.

**Where the fake model differs from this prediction.** BASE section 5.2 shows the fake model's `scale` as `both-reject 2` under `full`: the fake driver enforces the file's down limit on libliftoff as well, so the 16x frames reject there. The real kernel enforces its own, larger limit, and libliftoff has no scale check of its own (S4), so this page predicts the opposite for those two frames. This is the only family whose prediction is a deliberate contradiction of the host baseline.

**Where a kernel `EINVAL` is expected.** libliftoff sends a test commit for each (plane, layer) pair it tries; the scaled layer is tried on plane 31 first (primary first, highest z first), and the kernel answers `EINVAL` from `dispc_plane_check` (S10; `tidss_dispc.c:2192-2199`, read from source). The same happens in `advise` for any frame where it tries 31 for a scaled layer. These refusals are inside the search; the frame's final verdict is the `TEST_ONLY` of the winning allocation, which has the scaled layer on 41. **Prediction: no `reject:EINVAL` verdict in this family**; the `EINVAL` would show in `advise_refusals` / `engine_refusals` on the frames where core tried plane 31 for a scaled layer (alone-scaled frames, `scale.0000`-`0003` and `0005`; inferred, because on B35 core never tried 31 for a scaled layer: the scaled layer was always the higher `z`, B35 section 4). The lite pipe's size check was never exercised on the board before (B35, lead L-c); this family is the first to ask it.

### 2.5 `tie`: 12 frames, equal z

Generator (read from source, `Topo::tie`): n = 2, 3, 4; two z lists (all equal; first two equal, the rest above), each disjoint and overlapping: 3 x 2 x 2 = 12. For n = 2 the two lists are the same list `[0, 0]`.

The harness turns equal z into distinct ranks, later layer on top, in both the C driver and the Rust planner (S6). A tie frame therefore reaches the planners as an ordinary ordered frame, and the prediction is that of `zperm` with identity order: **n = 2 (4 frames): `same-split` 2/2; n = 3 (4 frames) and n = 4 (4 frames): `liftoff-more-planes`** 2 vs 1. That is 4 `same-split` and 8 `liftoff-more-planes`. **Kernel errno: none.**

What `tie` does not test on this board: the planes' own equal zpos. tidss's two planes have distinct zpos values (0 and 1) and `normalize_zpos` is true, which would order equal values by plane id; the generator's equal values are layer `z`, which the harness has already made distinct (inferred from S6; LIM section 5 for `normalize_zpos`). The family therefore checks the harness's tie rule, not a kernel tie rule.

### 2.6 `alpha0`: 12 frames, alpha 0 on one layer or on all

Generator (read from source, `Topo::alpha0`): for n = 2, 3, 4, a stack of n full-screen layers (z = i, AR12) with each single layer at alpha 0 (n frames), then all layers at alpha 0 (1 frame): 3 + 4 + 5 = 12.

Both sides leave an alpha-0 layer out: libliftoff treats a layer with `alpha` 0 as invisible (it is skipped by the search, not counted, and needs no composition; LL section 8) and `real` mode drops the layer on the Rust side (`real.rs` module docs, line 19). The kernel is therefore **never asked about an alpha-0 layer**. (tidss would in any case accept alpha 0: no alpha refusal, `DISPC_VID_GLOBAL_ALPHA = 0xFF & (alpha >> 8)`, LIM section 5, read from source.) The class follows the number of visible layers, with the same placement rules as `fill`:

| visible layers | frames | libliftoff | advise | class |
|---|---|---|---|---|
| 1 (n = 2, one layer at alpha 0) | 2 | 1/1 | 1/1 | same-split |
| 2 (n = 3, one at alpha 0) | 3 | 2 | 2 | same-split |
| 3 (n = 4, one at alpha 0) | 4 | 2 | 1 plus target | liftoff-more-planes |
| 0 (all at alpha 0, n = 2, 3, 4) | 3 | no visible layer, 0 placed | 0 | same-split, or not-compared |

For the 3 all-zero frames the final request has every plane disabled on an active CRTC. No refusal is expected: DRM core and tidss have no rule against it (POF sections 1 and 2: no primary rule, the CRTC check never reads `plane_mask`; read from source; with both planes off the plane check returns early, `tidss_plane.c:46-54`). That the **runner** keeps such a frame is not read: `selftest.sh` lists "an empty frame" among the dry-run cases (PROTO, self-test section), but what the real-mode comparison does with a frame whose layers all drop out was not read here. So those 3 frames are `same-split` 0/0 (assumed) or `not-compared`; the table of section 1 counts them as `same-split` and notes the alternative. **Kernel errno: none.**

### 2.7 `rand`: 200 frames, sampled from all axes

Generator (read from source, `Topo::sample`): per frame n = 1..4 (a third biased to n >= P = 2), each layer with a format (70% the common AR12, else any of the 29), a destination size from {16x16, 64x64, 320x240, 17x15, 33x33, 641x361, half output, output} at a random position inside the output, a source equal to the destination 80% of the time (else 1/2, 2, 1/4 or 4 of it), alpha 0xFFFF (80%) or 0x8000 or 0x0001, blend premul or, 20%, a pick from the listed modes (`premul`, `coverage`), z a random permutation, no transform (none on this topology). Counted from the four chunk files (observed host 2026-12-17):

| feature | frames |
|---|---|
| n = 1 / 2 / 3 / 4 | 38 / 61 / 51 / 50 |
| with at least one scaled layer (src != dst) | 87 |
| with two or more scaled layers | 12 |
| with a YUV layer (`NV12`, `YUYV`, `UYVY`) | 15 |
| with a `coverage` layer / alpha 0x8000 / alpha 0x0001 | 42 / 42 / 46 |
| with a source wider than 1280 | 17 |
| with a buffer whose width or height is below 8 | 6 (`rand.0016`, `0055`, `0081`, `0170`, `0180`, `0181`) |
| with an alpha 0 layer | 0 (the generator's alpha choices are 0xFFFF, 0x8000, 0x0001) |

Predictions, each inferred from the rows above:

- **n = 1 (38 frames) and n = 2 (61 frames): `same-split`** apart from the exceptions below, 1/1 and 2/2. A scaled layer goes on 41 in both planners; an unscaled one on whichever plane its z needs.
- **n = 3 (51) and n = 4 (50): `liftoff-more-planes`**, 2 vs 1, apart from the exceptions below.
- **6 frames: `not-compared(liftoff-skipped)`**, the ones with a buffer side below 8 (S12): in the files they are a 4x4 or 4x3 buffer made by a 4x up sample of a 16x16 or 17x15 destination, or a 4x4 `BX24` buffer. Sizes of those frames: 4, 3, 1, 3, 3 and 2 layers. They are removed from the two counts above: n = 1: 37, n = 2: 60, n = 3: 48, n = 4: 49. That gives about 97 `same-split` and about 97 `liftoff-more-planes`, with 6 `not-compared`.
- **Layers sourced above 1280 wide (17 frames)** are inside the kernel's limits: a wider RGB source uses 3 taps with horizontal decimation, `xinc` at most 2 for the 4x down the generator makes (REG 3.2), width 4096 at most, below the 2560 loop limit after decimation (inferred arithmetic). No refusal expected.
- **Frames with two scaled layers (12)** cannot place both: only plane 41 scales (S10). With n = 2, libliftoff and `advise` each place 1 (the scaled layer on 41, the other on 31 if it is unscaled, else composed); the placed counts agree, so these stay `same-split` (inferred), but this is where the two planners' different layer orders (S5, S7) could make them differ. Any `advise-more-planes` or `verdict-disagree` in `rand` is most likely to be among the frames with several scaled layers or with intersecting layers whose z order is against the plane zpos order (a lower-z scaled layer needing 41 over an unscaled higher-z layer on 31): libliftoff's no-underlay rule (S5) would refuse that where the fixed zpos 0 and 1 of core also cannot reorder; both then place 1 (inferred).
- **Alpha 0x0001 and 0x8000, `coverage` blend, YUV**: accepted by the plane check (alpha is a property without refusal; both blend values are in the enum, the numeric values being those the probe printed, `Pre-multiplied=0`, `Coverage=1`, observed board 2026-12-14; YUV as in 2.3).
- **No kernel errno in a final verdict is expected.** The expected `EINVAL` of the lite plane (2.4) appears inside searches only.

The size of the two big classes is the least certain number on this page: it assumes libliftoff reaches 2 placed layers on every 3- and 4-layer frame, which holds when at least two of the layers can be placed on 31 and 41 in an order the zpos rules allow. Frames where the only unscaled layer is the lowest z, or where both candidates for 41 are scaled, would be 1 placed. The sign (libliftoff at least as many as advise) is the prediction; the split 97 / 97 is not.

## 3. What a board run should check first

1. **S2 and S9 at once**: the `liftoff.out` of one `zperm` frame with n = 3. Prediction: `placed=2/3` with `planes=0:31,1:41` (or the reverse), `verdict=accept`. If it reads `placed=0/3`, the premultiplied value was refused (the enum numbering changed, the harness's value 2 collided, or the property was read wrongly) and this whole page's `liftoff-more-planes` rows become `advise-more-planes`, as on B35.
2. **The 16x down frames** `scale.0004` and `scale.0010`: prediction `placed=1/1` and `2/2` in libliftoff. A libliftoff `reject` there means the kernel's vertical or horizontal arithmetic is tighter for AR12 or for 4096 wide than for the AR24 cases of XS.
3. **The lite pipe's size check**: `advise_refusals` / `engine_refusals` of the alone-scaled `scale` frames; prediction: `EINVAL` on plane 31 on at least one of them (not required: core may go straight to 41, as on B35).
4. **The 6 small-buffer `rand` frames**: prediction `skipped:addfb-EINVAL`. If the kernel takes them, that is a finding on the S12 inference, and each frame becomes an ordinary one.
5. **The 3 all-zero `alpha0` frames**: prediction accept with nothing placed, or skipped by the runner; a kernel refusal would contradict POF.
6. **Opt-ins**: the prediction is for plain chunk files. With `liftoff-composition-layer on` libliftoff gets a composition layer that occupies the primary plane when anything does not fit, and then places 1 directly like `advise` (LL section 8, composition rule; inferred). The `liftoff-more-planes` rows would then move to `same-split`. With `liftoff-modeset on` the CRTC state is unchanged on this board (S13).

## 4. Limits of this page

- It is a reading of source and of earlier board pages. The kernel at runtime, the libliftoff search order in unusual frames and the harness's handling of empty or unmakeable frames were not run. Every row above is inferred except where a source is named.
- The board's kernel is `6.6.138-7.6.1`; the tidss code read at v6.6.163 and at the v6.6.138 merge was the same in the files cited (POF drift check).
- The hardware's own limits beyond what the driver programs (underflow, memory bandwidth, VIDL YUV rendering, the order of equal plane zpos) are not covered; a `TEST_ONLY` accept is not a picture (EXP section 1 last paragraph).
- Timings are not predicted.
- No device was used for this page, no frame file was committed, and no milestone is claimed.
