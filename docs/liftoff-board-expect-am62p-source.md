# Expected verdicts on TI DSS / tidss (Verdin AM62P, A53 Linux path), from source

Written 2026-12-14 for item am62p-expect of plan 443, the first real-kernel libliftoff cross-check (WP5-04 / WP5-06)
on the Toradex Verdin AM62P: TI DSS display controller, Linux driver `tidss`, 2 planes (VID and VIDL1), the
Toradex vendor kernel 6.6 under Torizon OS, `/dev/dri/card0`.
**This page predicts from repository pages and from the source readings they record. No board was used for it,
nothing was run, nothing is observed, and no figure is measured.** The board run triages its results against this
page. The result of that run is **A53 portability evidence only**: it is outside milestones M1 to M3 and is never
claimed for M3. Nothing on this page says anything about the M3 display path (the R5F / yakogl side).

There is no AM62P board frame file, topology or probe fixture yet. The frame set for this board is the standard
35-frame set named in `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck` and
`nanopc-t6-rk3588.xcheck` (the RPi5 names and shapes, scaled to the output). So every row predicts **by frame name
and shape**, at an **assumed** 1920x1080 output (small = w/8 x h/8, top = w/4 x h/4, half = w/2 x h/2, as in
`frames/board/README.md`). The output resolution, the CRTC id and every plane id are **unknown until a probe**
(section 0). Where the plane count, a zpos range, a format, a modifier, a scaling limit or the plane-to-CRTC reach
matters, the row says so and is conditional. Companion pages, same structure:
[`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md),
[`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md),
[`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md),
[`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md),
[`liftoff-board-expect-imx95-source.md`](liftoff-board-expect-imx95-source.md).

## 0. Provenance and tags

- **Tags.** **read from source** (a repository page or file, which itself cites the kernel file and lines) /
  **inferred** (derived, or DRM-core / libliftoff behaviour not read here) / **observed** / **not measured**. Every
  statement below carries its tag; the tag date is 2026-12-14 for this page's own reading. **Nothing on this page is
  observed.** No timing appears: every timing of the run is **not measured** here.
- **Kernel.** The source pages read the Toradex tree `toradex_ti-linux-6.6.y` at commit `9764efd3fe8e` (Makefile
  6.6.163, "TDX"), the one the Toradex recipe pins, and mainline `v6.12` ("ML") for comparison
  ([`am62p-dss-source.md`](am62p-dss-source.md), "Which kernels were read"; read from source, 2026-11-28). That the
  board's installed kernel equals TDX is **inferred**: `uname -r` of the board is not used here and must be
  compared with `6.6.163` first. ML v6.12 has no AM62P tidss tables, so mainline rows do not apply.
- **Source pages used** (short names used below): SRC = [`am62p-dss-source.md`](am62p-dss-source.md), LIM =
  [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md), FNC = [`fences/am62p-tidss-source.md`](fences/am62p-tidss-source.md)
  (read only; it reads mainline `v6.12`, not TDX, so it is used for the commit and fence path only),
  RM = [`liftoff-board-model-rule-map.md`](liftoff-board-model-rule-map.md), API =
  [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md), CMP =
  [`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md). Code read for how the three
  planners reach a verdict: `crates/composition-core/src/planner.rs` (the per-plane reject reasons around line 625),
  `crates/composition-drm/src/lib.rs` (capabilities from KMS properties, `:555-595`; the property writes, `:1300-1312`),
  `tools/liftoff-crosscheck/src/real.rs` and `tools/liftoff-crosscheck/c/real/driver_real.c` with
  `PROTOCOL-real.md`. I did not re-read the kernel.
- **What the board is expected to give, none of it known** (all **not measured**; each is settled by the run's
  probe): the output (CRTC id and mode), the plane ids, which plane is primary, each plane's zpos range and initial
  value, each plane's `IN_FORMATS` formats and modifiers, whether any scaling property or limit is visible, the
  `pixel blend mode` enum values, and which CRTC each plane reaches. Sections 1 and 4 say what each answer changes.
- **Display wiring is not established.** The Verdin device trees read contain no enabled DSS or display-port node
  (SRC row "Verdin device trees", read from source TDX); the board's DRM device exists on the Torizon image through
  something outside the files read (an overlay or the image's own DT; **inferred**). Which video port, which bus
  (OLDI, DPI, DSI) and which mode the board drives are therefore **unknown** until the probe.
- **Host results** (fake-driver, no kernel verdict): RM and CMP only; no AM62P topology exists in
  `tools/liftoff-crosscheck/topologies`.

## 1. Where a verdict comes from, and what this board changes

Real-device mode (`tools/liftoff-crosscheck/src/real.rs`) runs three planners on the same device and joins them
with the C driver's libliftoff answer. It sends only `TEST_ONLY` requests (`real.rs:1-23`; read from source).

- **advise**: `composition_core::advise` with the device's check as callback and a composition target (XRGB8888,
  linear, opaque, output size; `real.rs:539-543`). A frame that does not fit becomes plane layers plus composed
  layers (read from source, as the companion pages read it).
- **engine**: `planner::plan` (static, no device check), then `Engine::validate`; a kernel refusal inside the search
  moves it to the next candidate (`real.rs:15-17`, `545-554`; read from source).
- **libliftoff**: the C driver on the same device. Its frame verdict is the final `TEST_ONLY` of libliftoff's chosen
  request, with `placed=m/n` and the composed layer indices; a layer libliftoff cannot place is reported composed and
  the frame still reads `accept` when the rest passes (`PROTOCOL-real.md`, "Per frame"; read from source). The rows
  give the verdict **and** the placed count; the class follows from both (`classify`, `real.rs:964-985`: same
  accept with equal / unequal `placed` is `same-split` / `advise-more-planes` / `liftoff-more-planes`).

Two harness properties, the same on every board (read from source):

- **Scaling limits come from the file's first explicit `scaling=` line**, applied to every plane
  (`real.rs:179-198`). `scaling=none` is not explicit, so then no plane is offered a scaled layer. tidss exposes no
  scaling property, so a probe conversion cannot know the limits either (**inferred**).
- **Rotation is not reported** by the DRM backend (`crates/composition-drm/src/lib.rs:14`): every rotated layer gets
  `TRANSFORM` in core. On tidss this agrees with the kernel anyway: no plane has a rotation property (T6).

The facts below are specific to this board. They decide most rows.

| # | Fact | Tag |
|---|---|---|
| T1 | **Two planes per DSS instance**: `vid` (full VID pipe, creation id 0) and `vidl1` (VIDL, lite pipe), `.num_planes = 2`, `vid_lite = { false, true }`. `.vid_order = { 1, 0 }`: the first plane created is `vidl1`, the second `vid`. **With one CRTC the lite plane is the primary and the full plane an overlay**; with two CRTCs both are primaries and no overlay exists. DRM plane ids: **unknown until a probe**. | read from source (SRC rows "Planes per instance", "Plane creation order"; LIM section 1; `tidss_dispc.c:433-437`, `tidss_kms.c:189-203`, `225-239`); that one CRTC is wired on this board is **inferred** |
| T2 | **Every plane can reach every CRTC of the instance** (`possible_crtcs = (1 << num_pipes) - 1`, primary included). With one CRTC, 2 planes reach it; with two CRTCs, 2 planes reach each. The plane-to-CRTC reach on the board is **unknown until a probe**. | read from source (SRC row "Which planes on which CRTC"; `tidss_kms.c:184-185`); board reach inferred |
| T3 | **Only the full `vid` plane scales; the lite plane refuses any size change** (`-EINVAL` when `src_w != crtc_w` or `src_h != crtc_h`, `dispc_plane_check`). `vid` limits: up 16x, down 4x (5-tap) or 2x (3-tap), `xinc_max` 32, input width 1280 (RGB) / 2560 (YUV) for 5-tap and 2560 / 4096 for 3-tap, with decimation above. The DRM-level check passes `min_scale = 0`, `max_scale = INT_MAX`, so the kernel imposes no scale limit before the driver's. **Whether VIDL1 scales on the board is exactly this refusal; the probe cannot show it (no property), only a scaled `TEST_ONLY` can.** | read from source (SRC rows "Scaling: which plane", "Scaling limits (`vid`)", "Plane check (DRM level)"; LIM section 2: `tidss_dispc.c:2169-2206`, `2192-2199`, `1866-2028`; same in TDX and ML for this code). The AM62P TRM was not read (LIM): silicon limits beyond the driver are not recorded |
| T4 | **Formats: one list for both planes, 29 formats**, linear only, no modifiers (`drm_universal_plane_init(..., NULL)`): ARGB8888, XRGB8888, ABGR8888, XBGR8888, RGB565, RGB888 and others, plus YUYV, UYVY and **NV12**. The list is **not reduced for the lite plane**. Whether the VIDL pipe renders YUV is not shown by the driver. What `IN_FORMATS` and the modifier list show on the board: **unknown until a probe**. | read from source (SRC row "Formats per plane", "Modifiers"; LIM section 3, count 29 rechecked 2026-11-30 at TDX `9764efd3fe8e`); IN_FORMATS content for no modifiers and VIDL YUV: inferred |
| T5 | **`pixel blend mode` offers Pre-multiplied and Coverage only; `None` is not offered.** Pre-multiplied sets `DISPC_VID_ATTRIBUTES` bit 28, any other mode clears it. **This differs from the LTDC board (no property at all) and from RK3588 / RPi (all three modes).** Consequences in 3.1. The numeric enum values are **unknown until the probe**; the run's `driver.err` prints them (`driver_real.c:911`, "pixel blend mode values ..."). | read from source (SRC row "Pixel blend modes": `tidss_plane.c:201-202`, `239`; LIM section 5) |
| T6 | **No rotation property on any plane** (no rotation or reflect code in any tidss file). So no transformed layer has a plane, in the kernel or in either planner. | read from source (SRC row "Rotation"; LIM section 5; TDX `git grep`) |
| T7 | **zpos: mutable, range 0..1** (`drm_plane_create_zpos_property(plane, num_planes, 0, num_planes - 1)`), initial value = creation index (the lite plane 0, the full plane 1 with `vid_order = {1, 0}`); `normalize_zpos = true`. The CRTC code walks layers `0..1` and finds the visible plane whose `normalized_zpos` equals the layer. The board's actual range is **unknown until a probe**. | read from source (SRC row "Layer order, zpos"; `tidss_plane.c:224-225`, `tidss_kms.c:259`, `tidss_crtc.c:128-169`); initial-value rule: inferred from DRM core |
| T8 | **Alpha property on every plane**, `DISPC_VID_GLOBAL_ALPHA = 0xFF & (alpha >> 8)`; no alpha refusal. **No cursor plane.** Default background black. | read from source (SRC rows "Global alpha", "Default background"; LIM section 5) |
| T9 | **Clipping and position**: the plane check uses `can_position = true`, so a plane partly outside the CRTC is clipped, and a plane with nothing visible returns 0 without `dispc_plane_check`. Position is written to the overlay manager, not the plane. | read from source (SRC rows "Plane check (DRM level)", "Invisible planes", "Plane position": `tidss_plane.c:46-54`, `61-101`, `103-104`); the clip itself is DRM core, inferred |
| T10 | **No primary-plane rule in tidss**: the driver does not refuse a CRTC with no primary-type plane visible. Whether DRM core refuses is not read. | read from source (SRC row "Primary plane mandatory?"); core part inferred; confirm by TEST_ONLY |
| T11 | **No pairing, resource-group or per-CRTC plane-count rule** in the driver; refusals are per plane (T3, T4, format-CSC) or per mode. A **position or zpos change pulls all planes of the CRTC into the state** (`tidss_atomic_check`), which does not refuse. Memory-bandwidth check exists only if the DT node sets `max-memory-bandwidth` and applies to the mode, not to planes; whether the board's DT sets it is not read. | read from source (SRC rows "Position or zpos change needs all planes", "Memory bandwidth check"); DT presence: not read |
| T12 | **YUV needs a CSC entry for the plane's encoding and range, and source x, y and width must be multiples of the format's subsampling** (matters for NV12 only; the NV12 frames have source origin 0). | read from source (SRC rows "CSC check", "Plane check (DRM level)"; `tidss_dispc.c:2180-2189`) |

Consequences, all **inferred** from T1-T12 and the harness rules above:

- **(a) Plane budget.** At most 2 layers on planes for every planner. advise's composition target takes one of the 2,
  so a frame of 3 or more layers puts at most 1 layer directly on a plane.
- **(b) Blend, the first fact of this run (3.1).** core places `opaque` layers with a format that has no alpha channel
  (XR24, NV12) on any plane, and `premul` and `coverage` layers of any format. It cannot place an `opaque` AR24
  layer. libliftoff's result for `opaque` layers depends on what value the harness writes for `None` on a device that
  does not offer it.
- **(c) Scaled layers.** Only a scaled layer on the full `vid` plane can pass the kernel. The plane order matters:
  the primary is the lite plane with one CRTC, so a scaled layer must go on the overlay, and the other layer on
  the primary.
- **(d) Transformed layers.** No planner places a rotated layer on a plane on this board (T6).
- **(e) 2 planes make the beyond-planes frame 3 layers** (3.5, section 4).

A `TEST_ONLY` accept is not a picture. tidss has no plane-level bandwidth check in `atomic_check`; underflow is
reported by an IRQ after a commit (SRC row "Vblank"; TDX only), so a `TEST_ONLY` accept does not mean the memory
bus can sustain the set (**inferred**; **not measured**). The page says nothing about the shared-mode (R5F) split:
the A53 path here is plain Linux (T1 to T12 assume Linux owns the whole DSS port, 4.).

## 2. Driver rules that bear on this frame set

| # | Expectation | Tag | Where |
|---|---|---|---|
| L1 | Size rule on the lite plane: any `src != dst` on either axis is `EINVAL`. On `vid`: scaled layers pass within T3's limits (2x up and 2x down are inside them). | read from source | SRC; LIM section 2; `tidss_dispc.c:2192-2199` |
| L2 | Formats: a fourcc the plane does not list is refused by the core's plane check (`EINVAL`). All 29 are on both planes; the frame set uses XR24, AR24, NV12 and the unmakeable HWLX. | read from source (list); core refusal inferred | SRC; LIM section 3 |
| L3 | zpos: values 0..1 on both planes. Equal values are ordered by plane id, not refused; a value above 1 fails the property set. | read from source (property creation); core normalization inferred | SRC; `tidss_plane.c:224-225` |
| L4 | Alpha: any value accepted; `alpha >> 8` reaches the register, so 32768 becomes `0x80`. | read from source | SRC; `tidss_dispc.c:2312-2313` |
| L5 | Blend: a layer's `pixel blend mode` value must be one of the property's enum values (the DRM core checks an enum property's value, inferred; libliftoff also checks an enum value itself and rejects an invalid one without a test commit, `notes/libliftoff-c4226a7.md`, read from source). With `None` absent, the value the harness writes for `opaque` is outside the enum unless numbering makes it equal another mode (3.1). | read from source (T5; libliftoff note); the core check inferred | T5; 3.1 |
| L6 | Rotation: no property, so a layer with `rotation` other than ROTATE_0 fails the plane in libliftoff (only value `ROTATE_0` is skipped on a plane without the property, `libliftoff-c4226a7.md`), and in core by `TRANSFORM`. | read from source (T6; skip rule) | T6; API |
| L7 | Off-screen (T9): a window wholly outside the mode makes the plane invisible and is accepted; a window partly outside is clipped and accepted. | read from source (driver); core clip inferred | SRC; `tidss_plane.c:46-54`, `61-101` |
| L8 | A CRTC state with one plane, or none, has no driver-side refusal (T10); the CRTC check only validates the mode and bus. Whether DRM core adds a rule for a request that enables no plane on an active CRTC is not read. | read from source (driver); core inferred | SRC rows "Primary plane mandatory?", "CRTC atomic check" |
| L9 | No per-CRTC plane count, no pairing, no group capacity: each refusal is per plane (L1-L2, L5-L6). | read from source | T11; SRC |
| L10 | zpos or position change pulls every plane of the CRTC into the state; this is a state enlargement, not a refusal. | read from source | SRC row "Position or zpos change needs all planes"; `tidss_kms.c:47-95` |

## 3. The questions a real `TEST_ONLY` settles

### 3.1 `opaque` layers on a plane with a blend property that lacks `None` (new on this board)

**Host fact.** `findings/L1-opaque-blend-without-blend-property.xcheck` asked what libliftoff does with an `opaque`
layer on a plane that has **no** `pixel blend mode` property; it stayed not settled on RPi5, i.MX95 and RPi4 (all
planes had the property) and is reachable on the LTDC board (no property), see
[`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) 3.1. tidss is a third case:
**the property exists, with two of the three modes** (T5).

**What the C driver does** (read from source, `driver_real.c:469-500`, `PROTOCOL-real.md`): it starts from the kernel
defaults (pre-multiplied 0, coverage 1, none 2, taken from the driver's own comment). It then reads the property of
the first plane that has it and overwrites the values by enum **name** (`None`, `Pre-multiplied`, `Coverage`). On
tidss the name `None` is absent, so the `opaque` value stays at the default **2** while `Pre-multiplied` and
`Coverage` take the device's numbers. It then sets `pixel blend mode` on every layer (`driver_real.c:764-765`).

**What libliftoff does with it** (read from source: it checks an enum property's value against the plane's
`enums[]` and rejects an invalid value without a test commit; `notes/libliftoff-c4226a7.md`): the outcome turns on
the device's numbering, which is **unknown until the probe**:

- **Case X (predicted).** If the device's enum is the kernel numbering the driver's comment states (pre-multiplied 0,
  coverage 1, none 2), tidss lists values 0 and 1, so the value 2 for `opaque` is **not in the enum** and every
  `opaque` layer fails on every plane. libliftoff leaves those layers unplaced and reports them composed. The effect
  is the same as the LTDC board's (`placed=0/n` on frames built from `opaque` layers), for a different reason: a
  value outside the enum, not a missing property. Layers with `blend=premul` or `blend=coverage` use the device's
  own values and pass. (inferred from the lines cited; the kernel's real numbering is the open input.)
- **Case Y.** If the device's numbering makes the default 2 equal another listed mode (the repository's own notes
  disagree on the kernel numbering: `libliftoff-c4226a7.md` recalls None 0, pre-multiplied 1, coverage 2, while
  the driver comment says pre-multiplied 0, coverage 1, none 2), `opaque` layers would be sent with that other
  mode's value, and libliftoff would place them like any layer, subject to T3-T6. Then the rows in section 5's
  "if `opaque` is placeable" notes apply. (inferred)

**What core does here** (read from source, `planner.rs:643-645`, `composition-drm/src/lib.rs:559-595`): the plane
blend mask is built from the enum names present, so both planes report **Premultiplied and Coverage, no Opaque**.
An `opaque` layer with a known-opaque format (XR24, XB24, RGB565, NV12) needs no blend support and is placed; an
`opaque` AR24 layer is refused with `BLEND`, as are no `premul` or `coverage` layers. When core places an `opaque`
layer it writes no blend value at all (`lib.rs:1306-1311`: no matching value, property left alone), so core never
sends the invalid value. So **core can place every board frame layer except the `opaque` AR24 layer of
`combo-argb-opaque`**.

**What the run settles.** (1) The `driver.err` "pixel blend mode values" line shows which case holds; the report must
quote it. (2) Whether libliftoff then leaves every `opaque` layer composed (Case X) or places them (Case Y).
(3) Whether the kernel accepts a request that enables no plane on an active CRTC (L8): if not, the Case X rows read
`reject:EINVAL placed=0/n` instead. (4) Nothing about the picture.

**How to read it.** In Case X, `placed=0/n` is an encoding property of the harness meeting a driver without
`None`; it is not evidence that libliftoff cannot use tidss planes. The triage must not count it as a planner
weakness. The same frames with `blend=premul` would show libliftoff's real placement (section 7, G1).

### 3.2 S7-3: core restacks planes; zpos is writable but only 0..1

**Host fact (CMP).** On a topology with zpos ranges, core plans by writing zpos and libliftoff uses the planes' current
order. On tidss zpos is mutable on both planes (T7), so the S7-3 premise is read, not observed. Core chooses a plane's
zpos as the lowest value above the layer below inside the plane's range (`planner.rs:783-797`; read from source), so on
2 planes it writes 0 and 1, never a raw layer `z` (inferred). Only the 2-layer frames `a-over-b`, `b-over-a` and
`zpos-bg-on-top-2` exercise a restack; the 3-layer `zpos-*` frames exceed 2 planes (section 4), so on this board S7-3 is
visible only in those three, and in Case X it is masked on the libliftoff side by 3.1 (inferred). The kernel side
(core's 0/1 write accepted) is still checked.

### 3.3 Scaling (S7-10): scaler on `vid` only, and the primary is the lite plane

On tidss the scaled layer must be on the full plane (T3). With one CRTC that is the **overlay**, so the frames
`combo-upscale-2x`, `combo-downscale-2x` and `combo-nv12-upscale-2x` (background plus the scaled layer) fit exactly: background
on the lite primary, the scaled layer on the overlay. Real mode offers the file's first `scaling=` to **both** planes
(section 1): if core tries the lite plane for a scaled layer it gets `EINVAL` and goes on to the other plane; the accept's
refusal list then shows `EINVAL`. That is expected and is not a finding (inferred). Under `scaling=none` (SC-B) core is
offered no scaled layer on any plane, so the scaled frames are `SCALING` rejects in engine and composed in advise.
Whether the lite plane also refuses a zero-change layer that is positioned but not scaled: no (T9; `dispc_plane_check` rejects only `src != dst` on a lite plane).

### 3.4 Transforms

No plane has a rotation property (T6); no planner places `combo-rotate-90` on a plane; libliftoff composes it. This is the
cleanest agreement of the run (3.1 does not matter for it).

### 3.5 Count frames (P = 2)

With 2 planes the layer-count boundary is at 3. The plane-count frame is `combo-3-layers` (background + 2 small): it is
the first **beyond-planes** shape on this board. See section 4.

## 4. The conditional on plane count

The count that matters is the number of planes that **reach the output's CRTC**, as the run's probe reports it.

| Count reaching the CRTC | Expectation | Tag |
|---|---|---|
| **2** (the expected case: one CRTC on one DSS instance, `vid` + `vidl1`) | The plane-count frame is `combo-3-layers` and the file's `combo-<P+1>-layers-beyond-planes` is 3 layers (so its name is `combo-3-layers-beyond-planes`, the name the AM62P frame file uses, rectangles equal to `combo-3-layers`; the rk3588 / stm32mp257 name `combo-4-layers-beyond-planes` is the 4-layer shape and does not exist in the AM62P file). `combo-1-layer-full` and `combo-2-layers` are accepted-shape frames. Engine: reject `NoPlane` for 3 or more layers. advise: accept, 1 layer direct plus the composition target on the second plane, the rest composed. libliftoff: places at most 2. Zpos range 0..1 | inferred (T1, T2, T7; consequence (a)) |
| **2 per CRTC, two CRTCs** (both video ports of the instance wired) | Both planes become primaries and no overlay exists (T1); both reach either CRTC (T2). A frame on one CRTC still has 2 planes, so the plane-count rows hold. Two CRTCs means two `output=` ids; the frame file's `output=` is a device CRTC id (the probe). The primary-is-lite rule changes: the second CRTC's plane is also a primary | read from source (SRC "Plane creation order": `tidss_kms.c:189-203`, `225-239`); the run's use of one CRTC inferred |
| **1** (shared mode: the remote core owns one plane, Linux sees only the other) | One plane left to Linux (the SK shared-mode overlay of SRC gives the `vid` plane to the remote side; this is a TI evaluation-board overlay, **not** the Verdin tree). The count frame is `combo-2-layers`, `combo-1-layer-full` the only accepted-shape frame, and the beyond-planes frame is 2 layers. Not expected: that shared mode is enabled on the Torizon A53 path is **not read** | read from source (SRC row "Shared mode"; SHARE); whether it applies: inferred, **not measured** |
| **more than 2** | Not expected: the feature tables list 2 planes per instance. If the probe shows more, section 3 and T1 do not hold as written | read from source (T1) |

Whatever the count, advise composes the extra layers (it does not refuse the frame), and core never writes a zpos above
`count - 1`. Not measured for any of these.

## 5. Predicted verdicts, per frame

Each cell is a hypothesis for the board run. Notation: "accept n/m" = placed on n of m layers and the final `TEST_ONLY`
passes (for advise the composition target is extra); "reject X" gives the reason; "skip" = a buffer cannot be made.
The kernel column says what the kernel would answer if a plane were asked to take the layer. Basis codes: T1-T12
(section 1), L1-L10 (section 2), 3.1-3.5, SC-A / SC-B (below). Libliftoff cells assume **Case X** of 3.1 and **P = 2**;
"if `opaque` placeable" means Case Y. **Every cell is inferred** from the basis cited and **not measured**; nothing here is
observed on the planner path. Shapes are those of `stm32mp257f-dk.xcheck` / `nanopc-t6-rk3588.xcheck` at an assumed
1920x1080: XR24 `opaque` unless stated. Plane ids are unknown; "primary" below is the lite plane, "overlay" the full plane
(T1, one CRTC).

| Frame (shape) | libliftoff | advise | engine | kernel if asked | Basis |
|---|---|---|---|---|---|
| `two-planes` (full-screen + 960x540) | accept 0/2 (both `opaque`). If placeable: 2/2 | accept 2/2 | accept | accepts: 1:1 on both planes, no scale | 3.1, T1, T4, L8; class `advise-more-planes` in Case X |
| `rotate` (as `two-planes`; buffer rotation, `transform=normal`) | accept 0/2 | accept 2/2 | accept | as above | as above |
| `move-0`, `move-900`, `move-1800`, `move-2700` (full-screen + 480x270 at four x) | accept 0/2 | accept 2/2 | accept | accepts; 1:1 inside the mode | 3.1, T9 |
| `a-over-b`, `b-over-a` (two 960x540, z swapped, no background) | accept 0/2 | accept 2/2; core writes zpos 0/1 on the planes it picks | accept; the S7-3 case on the kernel side | accepts any stack in 0..1; the lite plane as the upper one is not a driver refusal (T7, T10) | 3.1, 3.2, T7, L3, L8 |
| `alpha-plane` (one 960x540 at alpha 32768) | accept 0/2 | accept 2/2 | accept | accepts; register gets `0x80` | 3.1, T8, L4 |
| `alpha-pixel` (AR24 `premul` 960x540 over XR24 960x540) | accept 1/2: the AR24 layer placed on a plane, the XR24 layer composed (Case X) | accept 2/2 | accept | accepts | 3.1: the `premul` value is in the enum on both planes |
| `combo-1-layer-full` (one full-screen) | accept 0/1 | accept 1/1 | accept | accepts | 3.1 |
| `combo-2-layers` (background + 1 small) | accept 0/2 | accept 2/2 | accept | accepts | 3.1, T1 |
| `combo-3-layers` (background + 2 small) | accept 0/3 | accept: 1 direct + target, 2 composed | **reject `NoPlane`** (3 layers, 2 planes) | a third plane does not exist | 4, T1; consequence (a) |
| `combo-4-layers` … `combo-7-layers` | accept 0/n | accept: 1 direct + target, rest composed | **reject `NoPlane`** | no third plane | 4, T1 |
| `combo-1-layer-partial` (one 240x135 inside, no background) | accept 0/1 | accept 1/1 | accept | accepts; uncovered pixels black (T8) | 3.1, L8, T10 |
| `combo-plane-alpha-50` | accept 0/2 | accept 2/2 | accept | accepts | 3.1, T8, L4 |
| `combo-argb-opaque` (AR24 240x135, `opaque`) | accept 0/2 | accept: the AR24 layer composed (`BLEND`), 1/2 | **reject `NoPlane` `BLEND`** | accepts AR24 with whatever blend value the plane holds; `None` cannot be requested (T5), so a literal "opaque AR24" has no kernel encoding | 3.1, T5. Core is stricter than the kernel: a model difference |
| `combo-blend-premultiplied` (AR24 `premul` over XR24) | accept 1/2 (AR24 placed, background composed) | accept 2/2 | accept | accepts | 3.1, T5 |
| `combo-blend-coverage` (AR24 `coverage` over XR24) | accept 1/2 (the AR24 layer placed with the device's Coverage value) | accept 2/2 | accept (**unlike LTDC**: Coverage is in the plane mask) | accepts; Coverage is offered on both planes | 3.1, T5. Whether an XRGB background under Coverage is opaque is hardware behaviour, not read (inferred) |
| `combo-upscale-2x` (240x135 to 480x270) | accept 0/2. If placeable: the scaled layer placed on the overlay, the primary refused by the kernel | SC-A: accept 2/2 (a refused `EINVAL` try on the lite plane may show). SC-B: accept 1/2, scaled layer composed (`SCALING`) | SC-A: accept. SC-B: **reject `SCALING`** | accepts on `vid`; `EINVAL` on `vidl1` (T3) | 3.3, T3, L1 |
| `combo-downscale-2x` (240x135 to 120x67) | accept 0/2 | SC-A: accept 2/2 on the overlay (2x is inside 2x for 3-tap, 4x for 5-tap; odd 67 is not a limit). SC-B: accept 1/2, composed | SC-A: accept. SC-B: **reject `SCALING`**. If the file's `scaling=` down limit is below 2x: **reject `SCALING`** | accepts on `vid` (down limit 2x to 4x depending on filter width, which depends on source width 240); `EINVAL` on `vidl1` | 3.3, T3. Whether the file gives a down limit: not known |
| `combo-rotate-90` (240x135 to 135x240, `rot90`) | accept 0/2 (also composed in Case Y: no rotation property, L6) | accept 1/2, layer composed (`TRANSFORM`) | **reject `TRANSFORM`** | refused by the core's rotation check on a plane without the property (inferred); not an `atomic_check` result | T6, L6, 3.4. TEST_ONLY only |
| `combo-off-screen` (240x135 at x = 1936) | accept 0/2 | accept 1/1: the invisible layer is dropped (R4 frame 25, observed 2026-12-08 on another board) | accept, background only | accepts: the plane is invisible and returns success (T9) | T9, L7 |
| `combo-partly-off-screen` (240x135 at x = 1800, y = 540) | accept 0/2 | accept 2/2 with the layer clipped to 120x135 by core | accept | accepts: clipped (T9) | T9, L7 |
| `combo-nv12` (480x270 NV12, 1:1, over XR24) | accept 0/2 (`opaque`). If placeable: NV12 1:1 allowed on both planes, so a 2/2 | accept 2/2 | accept | accepts NV12 1:1 on `vid`; on `vidl1` the driver passes it (T4, T12), whether the lite pipe renders YUV is **unknown** | T4, T12. NV12 is known opaque, so `opaque` is free for core |
| `combo-nv12-upscale-2x` (480x270 to 960x540 NV12) | accept 0/2 | SC-A: accept 2/2, NV12 on the overlay (input width 480 is inside the YUV 5-tap limit). SC-B: accept 1/2, NV12 composed (`SCALING`) | SC-A: accept. SC-B: **reject `SCALING`** | accepts on `vid` (16x up limit, YUV width 2560); `EINVAL` on `vidl1`. **Unlike LTDC, where this frame is refused everywhere** | T3, T4, 3.3 |
| `combo-unsupported-format-HWLX` | skip (`unsupported-format`) | skip (`buffer-14-not-made`) | skip | not asked | `PROTOCOL-real.md`; `real.rs:833-840` |
| `zpos-distinct-3` (background + 2 small, z ascending) | accept 0/3 | accept: 1 direct + target, 2 composed | **reject `NoPlane`** | no third plane | 4, T1 |
| `zpos-inverted-3` (full-screen on top, z 2/1/0) | accept 0/3 | accept: 1 direct + target; the full-screen layer's plane at the higher zpos | **reject `NoPlane`** | no third plane | 4, 3.2. The S7-3 shape does not reach the kernel here, because core cannot hold 3 layers |
| `zpos-sparse-3` (three layers, z spread) | accept 0/3 | accept: 1 direct + target | **reject `NoPlane`** | no third plane | 4: layer z is not written raw (3.2) |
| `zpos-bg-on-top-2` (full-screen z above a small one) | accept 0/2 | accept 2/2 | accept (S7-3 case) | accepts | 3.2, T7 |
| `combo-<P+1>-layers-beyond-planes` (P = planes reaching the CRTC; at P = 2, 3 layers; named `combo-3-layers-beyond-planes` in the AM62P frame file; `combo-4-layers-beyond-planes` is the rk3588 / stm32mp257 name) | accept 0/n | accept: 1 direct + target, rest composed | **reject `NoPlane`** | a plane P+1 does not exist | 4 |

**SC-A / SC-B.** SC-A: the frame file's first explicit `scaling=` allows at least 2x up and 2x down. SC-B: no explicit
`scaling=` (a probe conversion cannot read tidss limits, section 1), so no plane is offered a scaled layer. Which holds
is a property of the file the board run writes; **not known when this page was written**. Neither changes a libliftoff
row in Case X (3.1).

### Predicted tally (35 frames, P = 2, Case X) (inferred)

- **libliftoff**: 34 accept, 1 skip (`HWLX`). In Case X 31 of the 34 place nothing (`placed=0/n`); `alpha-pixel`,
  `combo-blend-premultiplied` and `combo-blend-coverage` place 1 of 2. If the kernel refuses a request that enables no
  plane on an active CRTC (L8), the 31 read `reject:EINVAL`; that is then the only way to a libliftoff reject. In Case Y
  the counts follow the kernel columns instead (placed up to 2 per frame; the scaled frames only with the scaled
  layer on `vid`).
- **advise**: 34 accept, 1 skip. Composed layers in `combo-3-layers` to `combo-7-layers`, the three 3-layer `zpos-*`
  frames, the beyond-planes frame, `combo-argb-opaque`, `combo-rotate-90`, and (SC-B) the three scaled frames.
- **engine**: SC-A: 23 accept, 11 reject, 1 skip (9 `NoPlane` for the 3-or-more-layer frames, `combo-argb-opaque`
  `BLEND`, `combo-rotate-90` `TRANSFORM`). SC-B: 20 accept, 14 reject, 1 skip (adds `combo-upscale-2x`,
  `combo-downscale-2x`, `combo-nv12-upscale-2x` `SCALING`).
- **Classes**: `advise-more-planes` on almost every frame (Case X). In Case X that is the encoding effect of 3.1, not a
  planner difference.

## 6. How to use this page

- A disagreement is first compared with 3.1 (the `opaque` encoding, and which case the `driver.err` values line shows),
  then T1 and T3 (plane count; lite plane cannot scale), then the harness rules of section 1 (no rotation caps, file
  scaling). Disagreements predicted here (`advise-more-planes` from 3.1, the `NoPlane` rejects for 3 or more layers,
  `combo-argb-opaque` `BLEND`, `combo-rotate-90` `TRANSFORM`, the SC-B scaled frames) are expected and are not findings.
  Anything else is.
- Record `uname -r` (against 6.6.163), the probe's plane lines (ids, zpos range, formats and modifiers, `pixel blend mode`
  enum, rotation and scaling properties), the output mode, the frame file's first `scaling=` line, and pick the case of 3.1,
  SC-A or SC-B, and the plane-count row of section 4 before reading the table. Where RM's rules show a model refusal,
  use RM section 3 to name the rule.
- Every timing in the run's report needs its date. This page gives none: **not measured**.
- Do not read the table as a result. It is a baseline for triage; "accept" says nothing about a picture. The run is
  **A53 portability evidence only**; no row, observed or not, is a statement about M3.

## 7. Gaps and findings

- **G1 3.1 masks the planner comparison** in Case X. A second frame file with `blend=premul` on every layer, or a C-driver
  option that maps `opaque` to an enum value the device offers when `None` is absent, would compare the planners on tidss.
  This is a change to the frame set or to `driver_real.c`: outside this item.
- **G2 The enum numbering question.** The repository holds two readings of the kernel's `pixel blend mode` numbers
  (`driver_real.c` comment against `libliftoff-c4226a7.md`). The board's own enum, printed by the run, settles it for this
  device; the page's Case X rests on the driver comment.
- **G3 The scaled-layer placement depends on plane order.** With one CRTC the primary is the lite plane; the full plane is
  the overlay. A frame where the scaled layer is at the bottom (a background-less scaled layer) would need the scaled
  layer on the overlay under the other layer's zpos: not in the 35 frames.
- **G4 `real.rs` has no tidss profile.** Scaling limits come from the file only (section 1); the full plane's 16x / 2x to
  4x limits (T3) reach the planners only if the file carries them. A probe conversion has no source for them.
- **G5 No rotation caps in real mode** (`composition-drm/src/lib.rs:14`): immaterial on tidss, which has no rotation.
- **G6 Frame file.** This page predicts by name and shape at an assumed output; the file's `output=`, plane count,
  beyond-planes name, zpos values and `scaling=` line may change a row, and the report that triages the run must say so.
- **G7 The AM62P TRM was not read** (LIM): silicon limits beyond the driver's checks, VIDL YUV rendering, and any per-plane
  maximum size or alignment are open. The kernel here is the vendor tree read at one commit; the board's may differ.
- **G8 Shared mode.** Whether the Torizon A53 path runs with the DSS shared with the R5F is not read; if it does, section 4's
  count 1 row applies and several rows change. This page is not about the R5F path.

## 8. Proposals (not applied)

These are **proposals** for the planner. Nothing below is applied to `docs/platform-capabilities.md` or
`docs/open-issues.md` by this page, and no row below is observed. Apply only after the run's page lands, and change
tags from **inferred** to **observed** only on a dated board result.

- **`docs/platform-capabilities.md`, AM62P / tidss row** (proposed, read from source, 2026-12-14): "2 planes per DSS instance
  (VID full, VIDL1 lite); only VID scales (up 16x, down 2x or 4x); VIDL1 refuses any size change; 29 formats, linear only,
  same list on both; blend modes Pre-multiplied and Coverage, no None; no rotation; zpos 0..1 mutable; no cursor plane. Source
  `am62p-dss-source.md`, `am62p-dss-limits-source.md`. Not observed."
- **`docs/open-issues.md`** (proposed): add an open question "On tidss, does libliftoff place `opaque` layers when `None` is
  absent from `pixel blend mode`?" with the answer to come from the `driver.err` values line and the run's libliftoff rows
  (3.1, G1, G2). Add a second open question "Does the kernel accept a `TEST_ONLY` of an active CRTC with no plane enabled on
  tidss?" (L8).
- **`docs/open-issues.md`** (proposed): add "libliftoff cross-check: AM62P triage pending" until the run page cites this one.

- No board address, host name, serial number or credential is in this file.

## Change note

2026-12-14 (inferred from the frame file, no board figure added): frame names aligned with the frames the run used
(`tools/liftoff-crosscheck/frames/board/verdin-am62p.xcheck`, 35 frames). Mapping of predicted name to run name:
`combo-4-layers-beyond-planes` (rk3588 / stm32mp257 shape, 4 layers) maps to `combo-3-layers-beyond-planes`
(3 layers, the plane-count refusal frame at P = 2; read from source of the frame file). Every other frame name on
this page is a frame of that file unchanged. The generic `combo-<P+1>-layers-beyond-planes` pattern stays as the
rule behind the name.
