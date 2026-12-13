# Expected verdicts on vc4/HVS5 (BCM2711), from source

Written 2026-12-08 for item rpi4-frames of plan 410. **A prediction from kernel source and from the
recorded topology. Nothing was run on a board, no board was used, and no hardware claim is made.**
The Raspberry Pi 4 board run triages its results against this note. This is host work only; every
result is portability evidence outside milestones M1-M3 and is never claimed for a milestone.

The frame set is `tools/liftoff-crosscheck/frames/board/rpi4-bcm2711.xcheck` over
`tools/liftoff-crosscheck/topologies/bcm2711-rpi4.xcheck`: one output (CRTC 100, HDMI-A-1,
1080x1080), 16 recorded planes (primary 89, overlays 125-268, cursor 686), `profile generic`,
`scaling=none` on every plane. The companion note for the BCM2712 / HVS6 frame set is
[`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md); section 2 below
is the BCM2711-versus-BCM2712 difference the two boards turn on.

## 0. Provenance and tags

- **Source pin (HVS5).** `raspberrypi/linux`, branch `rpi-6.18.y`, commit
  `16ae2649dcfadf9d81445b1177a3191efa3cb82e`, `drivers/gpu/drm/vc4/`. The HVS5 driver rules below
  are taken from the two repo notes that read that commit as raw files:
  [`bcm2711-plane-count-source.md`](bcm2711-plane-count-source.md) (BP: plane creation, types,
  zpos, the 16-overlay constant, the per-CRTC plane arithmetic) and
  [`bcm2711-dlist-limits-source.md`](bcm2711-dlist-limits-source.md) (DX: dlist words, words per
  plane, LBM). I did not re-read the kernel for this note; I cite those notes and their `file:line`.
- **Board kernel versus source pin.** The Pi 4 run of 2026-12-03 used `6.12.62+rpt-rpi-v8`
  (observed, `docs/linux-board-scenarios-rpi4-2026-12-03.md`); the reTerminal CM4 recordings of
  2026-11-28 used `6.12.47+rpt-rpi-v8` (DX §1). The source is `6.18.y`. Whether the `6.12` driver
  applies the same rules is open (HVS question Q7 in `hvs-backend-design.md` §7; **inferred**). The
  one rule that is known to differ by build is the horizontal-TPZ overflow check: it is a `6.18`
  addition and is absent at `6.12` (BCM2712 note row S5). None of the frames below scales by more
  than 2x, so that check does not bind any frame here; where it could matter the row says so.
- **Design and profile.** [`hvs-backend-design.md`](hvs-backend-design.md) §3 (engine constraints),
  §5 (the HVS5/HVS6 comparison and the 32-pair format cap). The scaling and `max_source` figures
  are in `crates/composition-drm/src/profile/vc4.rs` (`Vc4Hvs5`, `Vc4Hvs6`), chosen explicitly, not
  detected.
- **Observed BCM2711.** reTerminal CM4 and CM4, 2026-11-27 to 2026-11-30:
  `crates/composition-drm/tests/data/bcm2711/` (scale-probe ladders, downscale ladder, debugfs
  dlist and LBM), `docs/vc4-hvs-session-cm4-scale-2026-11-28.md`,
  `docs/vc4-hvs-session-cm4-downscale-2026-11-30.md`. The recorded topology of 2026-12-03
  (`docs/linux-board-scenarios-rpi4-2026-12-03.md` and its `A1/` raw logs). Observed rows are
  comparison only, not new evidence here.
- **Model.** `tools/liftoff-crosscheck/src/model.rs` and `notes/model-rules.md`. The model rule
  numbers M1 to M21 are those of the BCM2712 note §3; I do not restate them.
- Tags: **read from source** (a repo note or `file:line` at the pin named) · **inferred** (derived,
  or dependent on the build question above) · **observed** (date given; comparison only).

## 1. Where a verdict comes from

Real-device mode (`tools/liftoff-crosscheck/src/real.rs`) runs three planners per frame against the
same device and joins them with the C driver's libliftoff result. Nothing is committed; the only
device request is `TEST_ONLY` (`real.rs:1-23`, `:734-746`).

- **advise** — `composition_core::advise` with the device's `check` as the callback and a
  composition target, so a frame that does not fit on planes splits into plane layers plus composed
  layers, as libliftoff's does (`real.rs:11-14`).
- **engine** — `composition_core::planner::plan` (the static answer, no check) then `Engine::validate`
  (the planner with the device's check) (`real.rs:15-17`).
- **libliftoff** — the C driver (libliftoff at pin `c4226a7`, `real.rs:41-43`) on the same device;
  the kernel's `TEST_ONLY` answer is the final word (`real.rs:180-182`).

Two facts decide most of section 4. First, **the capabilities are the device's, not the file's plane
lines**: the file gives buffers and frames, and `output=` must be a device CRTC id; the device's
probe reports the planes (`real.rs:736-740`). On BCM2711 the probe keeps the first `MAX_PLANES` = 16
planes sorted by kind (`hvs-backend-design.md` §2; observed CM4 2026-11-28: "60 planes in the
kernel's atomic state; the engine's probe reports 16"), which on the Pi 4 is exactly the recorded
view (primary 89, cursor 686, overlays 125-268). Second, **the scaling limits offered to every plane
come from the file's first explicit `scaling=`**, because KMS reports none (`real.rs:179-198`). This
topology is `scaling=none`, so no plane is offered a scaled layer and every scaled frame is refused
by all three planners — a property of the file, not of the HVS5 scaler (section 2.3).

`advise` and `engine` are both `composition-core` and end at the same device `check`; on this frame
set, where no frame needs compositing that the static planner cannot also express, they are expected
to agree on every frame. The table in section 4 therefore gives them in one column pair and notes
any frame where they could part.

A `TEST_ONLY` accept is not a picture: no software bandwidth check applies at commit time on gen 5
or gen 6 (the load tracker is gen 4 only) and HVS5 never applies the computed core-clock rate, so a
commit the memory bus cannot sustain fails by underrun, not in `TEST_ONLY`
(`hvs-backend-design.md` §1, source).

## 2. Where BCM2711 (HVS5) differs from BCM2712 (HVS6)

The two SoCs share the vc4 driver and the driver name `vc4`, so the name does not tell them apart
(`hvs-backend-design.md` §2, inferred). The differences that bear on this frame set:

### 2.1 Plane count

| # | BCM2711 / HVS5 | BCM2712 / HVS6 | Tag |
|---|---|---|---|
| PC1 | `VC4_NUM_OVERLAY_PLANES` = 16 shared overlays; one primary and one cursor per pixelvalve CRTC, so a CRTC driving HDMI reaches 1 + 16 + 1 = 18 planes. The kernel's atomic state held 60 planes on the CM4 (observed 2026-11-28). | 4 primaries, 16 shared overlays, 32 TXP overlays, 4 cursors = 56 planes (observed Pi 5 2026-11-28); an HDMI pixelvalve CRTC reaches 18. | read from source (BP S5, S7, S9, §2); observed |
| PC2 | The probe keeps the first 16 planes sorted by kind, so the cross-check sees 16 on both boards. On the Pi 4 the recorded view (primary 89, overlays 125-268, cursor 686) is exactly that cut. | Same cut to 16. | read from source (`hvs-backend-design.md` §2); observed |
| PC3 | **No plane-count refusal is reachable with this frame set.** The format caps a frame at `MAX_LAYERS` = 16 layers, the device offers 16 planes, and 16 unscaled full-screen XR24 layers cost about 16 x 8 = 128 dlist words out of 4064 (DX §2, §3) with no LBM (unscaled RGB) and **no UPM** (section 2.2). A 17th layer cannot be written (the reader refuses a 17th layer) and would not be refused by the device anyway. | The 17th full-screen XR24 layer is refused `-ENOSPC` by **UPM** exhaustion (16 layers x 15616 bytes of 262144), observed Pi 5 2026-11-28. | inferred (arithmetic on DX, BP); observed (BCM2712) |

The consequence for the frame file: `combo-16-layers-beyond-planes` (16 layers) is **expected to be
accepted** on BCM2711, not refused. It is one layer more than the 15 planes usable for layers once
the cursor is set aside (cross-check v1 exercises no cursor plane, topology comment), but it fits the
device's 16 planes exactly, using the cursor for the last layer — the kernel does not refuse a
cursor-type plane for an ordinary layer (BP S8; BCM2712 note row P6, same driver). The "beyond
planes" name records the file's 15-plane layer view, not a device refusal.

### 2.2 LBM and UPM capacity

| # | BCM2711 / HVS5 | BCM2712 / HVS6 | Tag |
|---|---|---|---|
| L1 | LBM is for a plane that **scales vertically** (and, per the profile, for any YCbCr layer): 64 handles, 60K words. **There is no UPM on HVS5.** | LBM is for a plane that scales **or** is YUV: 1024 lines, 64 handles. UPM exists: 32 handles, one per colour plane, 262144 bytes. | read from source (`hvs-backend-design.md` §5; `profile/vc4.rs`) |
| L2 | Unscaled RGB takes no LBM, so the 16-layer frame and every 1:1 frame take none. A single 1:1 NV12 layer (`combo-nv12`) takes LBM under the profile's YCbCr rule; one layer is far inside 64 handles. | NV12 needs LBM even at 1:1 and two UPM handles; 8 NV12 layers fill the LBM. | read from source (`profile/vc4.rs`; `hvs-backend-design.md` §5) |
| L3 | **Open tension to flag.** DX §3's word table gives an unscaled NV12 plane 22 words because the row includes an LBM slot, while DX §4 and `hvs-backend-design.md` §5 say LBM is for vertical scaling only on HVS5. Whether a 1:1 NV12 layer takes LBM on HVS5 is therefore not settled by the notes. It does not change any verdict here (one NV12 layer fits either way); the board run can settle it. | Not applicable: HVS6 LBM covers YUV by rule. | read from source (the two notes disagree); inferred (verdict unaffected) |

### 2.3 Scaling

| # | BCM2711 / HVS5 | BCM2712 / HVS6 | Tag |
|---|---|---|---|
| SC1 | The HVS5 scaler exists and was measured wide: upscale to 64x accepted on the CM4 on 2026-11-27 (`scale-probe-ladder-2026-11-27.txt`, planes 79 and 127); the reTerminal scale session of 2026-11-28 refused no upscale on primary 91 or on 16 overlays. The profile sets up to 64x up. | Up to 32x up (the BCM2712 mode-size run went no further, observed 2026-11-27). | read from source (`profile/vc4.rs`); observed |
| SC2 | Downscale is 2x per axis on both generations in the profile, although the 2026-11-30 downscale ladders saw no refusal far below 1/2; on BCM2712 the kernel logs a `WARNING` from horizontal ratio 32. | Same 2x floor; the TPZ `WARNING` is a BCM2712 observation. | read from source (`profile/vc4.rs`); observed |
| SC3 | **This topology does not exercise the scaler.** It is `scaling=none` on every plane (the raw record prints `scaling=false`; KMS has no scaling property), and real mode offers the file's limits, so `combo-upscale-2x`, `combo-downscale-2x` and `combo-nv12-upscale-2x` are refused by all three planners as a property of the file. To test the HVS5 scaler, a topology carrying the `Vc4Hvs5` profile limits is needed; this one is not it. | Same structure; the BCM2712 note reaches the same conclusion for its scaling frames. | read from source (`real.rs:179-198`; topology comment); inferred (verdict) |
| SC4 | `max_source` width 8191 (`SCALER5_POS2_WIDTH_MASK`, the driver refuses a wider fetch), height 7680 (the gen-5 mode limit, inferred as a source bound). Mode limit 7680 x 7680. | No source-width check on gen 6 (silent truncation above 8192); mode limit 8192 x 8192. | read from source (`profile/vc4.rs`; `hvs-backend-design.md` §3, §5) |

None of the frames here exceeds `max_source` (the largest source is the 1080x1080 full-screen
buffer), so SC4 does not bind any frame; it is recorded because the topology carries
`max_source=8191x7680`.

## 3. Driver rules that bear on this frame set, as HVS5

Read from BP and DX at the pin; the BCM2712 note's rows are cited where the rule is the same code.

| # | Expectation | Tag | Where |
|---|---|---|---|
| H1 | Every plane carries alpha (0..0xffff, default opaque), blend (none / pre-multiplied / coverage), rotation (ROTATE_0 default; mask ROTATE_0, ROTATE_180, REFLECT_X, REFLECT_Y) and colour properties, whatever its type. | read from source | BP S2; `vc4_plane.c:2891-2913` at the pin |
| H2 | Only a primary gets an immutable zpos 0. The 16 shared overlays are mutable, range 1..17, initial `i + 1`. One cursor per CRTC, created after the overlays (highest id), mutable 1..17, initial 17. | read from source | BP S3, S7, S9 |
| H3 | The rotation property is a bitmask with the H1 mask, so a 90 or 270 request fails the core's bitmask validity check with `-EINVAL` before any driver code; there is no driver-side rotation refusal. | read from source | BCM2712 note §2.9 (core `drm_property.c`, `drm_atomic_uapi.c` at C18); BP S2 |
| H4 | A destination partly or fully outside the CRTC mode is **not** an error: `can_position` is true, the helper clips, and a plane with nothing visible returns success. An invisible plane writes no dlist words and takes no pool. | read from source | BCM2712 note rows O1, O3 (core `drm_atomic_helper.c` at C18; `vc4_plane.c:2481-2483`) |
| H5 | The core checks the framebuffer format and modifier against the plane's list in `drm_atomic_plane_check`; a fourcc the plane does not list fails `-EINVAL`. The 32 recorded pairs are all linear; linear XR24, AR24, AB24, XB24 and NV12 are accepted, and the gen-6 tiling refusals (T_TILED, SAND64) do not arise because no frame uses a tiling modifier. | read from source | BCM2712 note rows F1, F4, F5; topology format list |
| H6 | zpos is writable on overlays; libliftoff never writes it, so a liftoff assignment keeps each plane's current zpos. `normalize_zpos` is true, so a tie is broken by plane id and **is not refused**; an out-of-range zpos is `-EINVAL` at the property set. | read from source | BCM2712 note rows Z1, Z2, Z3; BP S7, S9 |
| H7 | The dlist block of a CRTC is the sum over its planes plus one end word; the allocator spans 4064 words. An unscaled linear RGB plane is 8 words, an unscaled NV12 plane 22 (the LBM-slot tension of L3). At most 16 layers x about 20 words + 1 = about 321 words, under 8% of 4064, so the dlist does not bind any frame here. Exhaustion would be a `drm_mm` error, `-ENOSPC` inferred (the allocator was not read). | read from source (words); inferred (errno; dlist does not bind) | DX §2, §3 |
| H8 | A cursor-type plane used as an ordinary layer is not refused by the driver for the type itself. | read from source (creation); absence of a type check inferred | BP S8; BCM2712 note row P6 |

## 4. Predicted verdicts, per frame

`advise` and `engine` agree on every frame of this set (section 1), so they share a column. All
three are the expected `TEST_ONLY` answer on a BCM2711 with this file; each is a hypothesis for the
board run. "accept" means the frame's layers are placed and pass `TEST_ONLY`; "reject" gives the
reason; "skip" means a buffer cannot be made, so the frame is not offered (`real.rs`:
`skipped=buffer-<id>-not-made`). Basis codes: PC (plane count), L (LBM/UPM), SC (scaling), H (the
section-3 rules). Every row is **inferred** unless the basis names an observed row or a source
`file:line`.

| Frame | advise / engine | libliftoff | Basis |
|---|---|---|---|
| `two-planes` | accept | accept | 2 layers on primary 89 + overlay 125; 1:1 XR24, no LBM, 16 dlist words. PC1, H5, H7. The same rectangles the board's A1 run assigned (observed 2026-12-03, `A1/master.log` lines 21-22). |
| `rotate` | accept | accept | as `two-planes`; buffer rotation, not a transform. PC1, H5. |
| `move-0`, `move-900`, `move-1800`, `move-2700` | accept | accept | primary + one overlay, 270x270 at four x positions; 1:1, in bounds. PC1, H4, H5. |
| `a-over-b`, `b-over-a` | accept | accept | two 540x540 overlays, z 0/1 swapped; overlays are mutable, order by normalised zpos. PC1, H2, H6. |
| `alpha-plane` | accept | accept | overlay alpha 32768; the driver has no alpha refusal. H1. |
| `alpha-pixel` | accept | accept | AR24 premultiplied overlay; blend mode not refused. H1, H5. |
| `combo-1-layer-full` | accept | accept | one full-screen XR24 on the primary; 8 dlist words, no LBM, no UPM. PC3, H7. |
| `combo-2-layers` .. `combo-7-layers` | accept | accept | background + k small 1:1 overlays, k = 1..6; at most 7 planes, 1:1, no LBM. PC1, H5, H7. (On BCM2712 `combo-7-layers` is also accepted; the M1 list stopped at 6 only because the i.MX95 output has 6 planes.) |
| `combo-1-layer-partial` | accept | accept | one 135x135 overlay inside the output. PC1, H5. |
| `combo-plane-alpha-50` | accept | accept | overlay alpha 32768 over the background. H1. |
| `combo-argb-opaque`, `combo-blend-premultiplied`, `combo-blend-coverage` | accept | accept | AR24 overlay with each blend mode; no driver refusal on blend or its combination with the format. H1, H5. |
| `combo-nv12` | accept | accept | one 1:1 NV12 overlay; NV12 linear is listed. Takes LBM under the profile's YCbCr rule (L2), one layer of 64 handles; the L3 tension does not change the verdict. H5, L2, L3. |
| `combo-upscale-2x` | reject SCALING | reject SCALING | 135x135 source to 270x270 destination exceeds the file's `scaling=none`; no plane is offered a scaled layer. SC3. (The HVS5 scaler would accept it — SC1 — but this topology does not offer it.) |
| `combo-downscale-2x` | reject SCALING | reject SCALING | 135x135 source to 67x67 destination, same refusal. SC3. |
| `combo-nv12-upscale-2x` | reject SCALING | reject SCALING | 270x270 NV12 to 540x540, same refusal. SC3. |
| `combo-rotate-90` | reject TRANSFORM | reject TRANSFORM | rot90 is outside the rotation mask; the core refuses it before the driver. H3. |
| `combo-off-screen` | accept | accept | the 135x135 layer at x=1096 is fully outside the mode; the helper clips and returns success, the plane is invisible and takes no pool. H4. **The fake-driver replay refused this on libliftoff (a fake-device artefact); the real kernel is expected to clip and accept.** |
| `combo-partly-off-screen` | accept | accept | the layer at x=1013 is half inside; clipped, the visible part placed. H4. As above, the fake replay refused it on libliftoff. |
| `combo-unsupported-format-HWLX` | skip | skip | buffer 14 (HWLX) cannot be made on the device, so the frame is `skipped=buffer-14-not-made` and not offered. **inferred** (`real.rs` names HWLX as a buffer that cannot be made; the fake replay created it and refused FORMAT, a fake-device difference). |
| `zpos-distinct-3` | accept | accept | three layers at z 1/2/3 on overlays; in range, distinct. H2, H6. |
| `zpos-inverted-3` | accept | accept | z descending in layer order (3/2/1); the bottom layer sits on the primary (fixed 0), overlays writable. H2, H6. |
| `zpos-sparse-3` | accept | accept | z 1/9/17 across the overlay range; in range. H2, H6. |
| `zpos-bg-on-top-2` | accept | accept | full-screen at z 2 over a small layer at z 1; distinct, in range. H2, H6. |
| `combo-16-layers-beyond-planes` | accept | accept | 16 layers on the device's 16 planes (primary + 14 overlays + cursor); exactly full, not over. About 128 dlist words, no LBM, no UPM. The last layer uses the cursor, which the kernel does not refuse for an ordinary layer. **Not a refusal on BCM2711** (PC3); a 17th layer could not be written and would not be refused anyway. PC1, PC3, H7, H8. |

Predicted summary: 30 of the 35 frames accepted (27 plain, plus `combo-nv12`, `combo-off-screen` and (inferred)
`combo-partly-off-screen`, which carry the L3 and H4 notes), 4 refused (`combo-upscale-2x`,
`combo-downscale-2x`, `combo-nv12-upscale-2x` for SCALING; `combo-rotate-90` for TRANSFORM), and 1
skipped (`combo-unsupported-format-HWLX`). No frame is expected to be refused for plane count, dlist
or LBM on BCM2711 — the contrasts with BCM2712 are PC3 (no UPM refusal) and SC3 (the scaler is not
offered).

## 5. How to use this note

- A disagreement between the model and the real `TEST_ONLY` on a frame here is first a question for
  the model rules M8 (off-screen), M11 (equal zpos), M15 (rotation), M16 (scaling) and M19
  (resource groups), and for the missing checks the BCM2712 note §3 lists. A disagreement between
  libliftoff, `advise` or `Engine::plan` and the kernel is a lead for the planner; one that traces
  to the model only is a model artefact.
- The fake-driver replay of 2026-12-08 (`frames/board/README.md`) is host evidence only. It is not a
  BCM2711 verdict and is not compared to this note as one; where the replay and a row here differ
  (`combo-off-screen`, `combo-partly-off-screen`, `combo-unsupported-format-HWLX`) the row predicts
  the real kernel and the replay reflects the fake device.
- Record the kernel's `uname -r` and compare with section 0. The Pi 4 ran `6.12.62+rpt-rpi-v8`; the
  source is `6.18.y`. If a row turns on a `6.18`-only rule, mark it for the build question (HVS Q7).
- Do not read section 3 or the table as a result. It is a baseline for triage.

## 6. Gaps and findings for the planner (not done here, outside the contract)

- **G1 Build question.** All HVS5 rules are cited from notes read at `6.18.y` (16ae2649); the Pi 4
  ran `6.12.62`. Whether the `6.12` driver matches is HVS Q7 and is not settled here (inferred). The
  TPZ overflow check is known to be `6.18`-only, but no frame here scales past 2x, so it does not
  bind.
- **G2 NV12 LBM on HVS5.** L3: DX §3's word table and DX §4 / `hvs-backend-design.md` §5 disagree on
  whether a 1:1 NV12 layer takes LBM on HVS5. No verdict here turns on it; the board run can settle
  it with a single-NV12 `TEST_ONLY` and an LBM debugfs read.
- **G3 Plane-count refusal is unreachable on this board with this format.** PC3: the `MAX_LAYERS` = 16
  cap and the 16-plane probe cut mean no frame in this set can exceed the device's plane count, and
  HVS5 has no UPM. A plane-count stress on BCM2711 would need a frame format that allows more layers
  or a device offering fewer planes; neither is in scope here.
- **G4 Cursor as the 16th layer.** `combo-16-layers-beyond-planes` is predicted accepted using the
  cursor for the last layer (H8, PC3). Cross-check v1 exercises no cursor plane by design (topology
  comment), so the board run should confirm the kernel places an ordinary layer on the cursor plane
  rather than refusing or composing it.
- No board address, host, user, serial path or credential is in this file.