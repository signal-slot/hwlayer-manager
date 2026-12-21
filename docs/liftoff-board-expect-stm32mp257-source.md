# Expected verdicts on ST LTDC (STM32MP257F-DK), from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-13 for item expect-stm32mp257 of plan 436, the first real-kernel libliftoff cross-check
(WP5-04 / WP5-06) on the STM32MP257F-DK: LTDC display controller, DSI to an ADV7535 HDMI bridge.
**This page predicts from repository pages and from the observations they record. No board was used for it,
nothing was run, and it makes no hardware claim.** The board run triages its results against this page. Its
result is portability evidence only: it is outside milestones M1 to M3 and is never claimed for one.

The frame set for this board (`tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck`) is being written
in parallel from a fresh probe, so every row predicts **by frame name and shape**. The names are those of
`frames/board/README.md` and `nanopc-t6-rk3588.xcheck`. The shapes are taken at the DK's HDMI mode,
1920x1080 on CRTC 41 (observed 2026-12-12, below), with the README's fractions (small = w/8 x h/8,
top = w/4 x h/4, half = w/2 x h/2). At 1920x1080 these are the rectangles of the RK3588 and RPi5 files.
Where the plane count, the zpos range, the file's `scaling=` line or the exact shape matters, the row says
so and is conditional. The companion pages use the same structure:
[`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md),
[`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md),
[`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md) and
[`liftoff-board-expect-imx95-source.md`](liftoff-board-expect-imx95-source.md).

## 0. Provenance and tags

- **Kernel.** The board reports `6.6.129` (`uname -r`, observed 2026-12-08, 2026-12-11 and 2026-12-12:
  [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md),
  `board-regression-stm32mp257f-dk-2026-12-11.md`). The LTDC
  source pages read ST's `v6.6-stm32mp` at `548f960c059bc4b9165cb69895fd67551f6061ca` (tag `v6.6-stm32mp-r3.1`,
  the OpenSTLinux 6.6.129 recipe's `SRCREV`, [`stm32mp257-kernel-config-source.md`](stm32mp257-kernel-config-source.md)).
  Some pages read ST `v6.18-stm32mp` (`3056405e`) or mainline `v6.18`; they found the plane path the same
  as 6.6 apart from line numbers ([`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), "ST 6.6
  note"). That the board's `ltdc.c` equals `548f960c` is **inferred**.
- **Display path and mode.** `driver stm`, connector `HDMI-A-1`, CRTC 41, current `1920x1080@60`, 10 modes
  (observed 2026-12-12, `board-regression-stm32mp257f-dk-2026-12-12.md`).
  LTDC to DSI to the ADV7535 to `hdmi-connector`
  ([`stm32mp257-dk-dt-display-source.md`](stm32mp257-dk-dt-display-source.md),
  [`stm32mp257-adv7535-bridge-source.md`](stm32mp257-adv7535-bridge-source.md),
  [`stm32mp257-dsi-host-source.md`](stm32mp257-dsi-host-source.md); read from source). No frame here changes
  the mode, so the DSI host's and the ADV7535's `mode_valid` (`glue:1126-1150`, `drv:916-926` of those pages)
  are never asked (inferred).
- **LTDC source pages used** (short names used below): PL =
  [`stm32mp257-ltdc-plane-limits-source.md`](stm32mp257-ltdc-plane-limits-source.md), PP =
  [`…-plane-properties-source.md`](stm32mp257-ltdc-plane-properties-source.md), FM =
  [`…-formats-source.md`](stm32mp257-ltdc-formats-source.md), BL =
  [`…-blend-source.md`](stm32mp257-ltdc-blend-source.md), CL =
  [`…-plane-clip-source.md`](stm32mp257-ltdc-plane-clip-source.md), SC =
  [`…-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md), TR =
  [`…-transform-source.md`](stm32mp257-ltdc-transform-source.md), MD =
  [`…-modifier-source.md`](stm32mp257-ltdc-modifier-source.md), YU =
  [`…-yuv-source.md`](stm32mp257-ltdc-yuv-source.md), CP =
  [`…-crtc-props-source.md`](stm32mp257-ltdc-crtc-props-source.md), SF =
  [`…-source-full.md`](stm32mp257-ltdc-source-full.md), H7 =
  [`stm32-ltdc-h7-mp257-compare.md`](stm32-ltdc-h7-mp257-compare.md). I did not re-read the kernel; I cite
  those pages and their `ltdc.c:N` (lines of `548f960c` unless the page says otherwise; PL and CL give
  function names only).
- **Observed sessions, used for comparison only** (each dated where it is used): the TEST_ONLY scale ladders
  of 2026-11-27 ([`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md), "Scaling bounds", LB). The NV12,
  zpos (Q5) and rotation/reflection (Q6) runs of 2026-11-27, recorded on the session page dated 2026-11-28
  ([`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md), SE). The plane
  ids in the regression runs (2026-12-11, 2026-12-12).
- **Host results**: the recorded probe `tools/liftoff-crosscheck/fixtures/stm32mp257.probe.txt` (observed
  2026-11-28), the hand-written `topologies/stm32mp257.xcheck`, the six `findings/stm32mp257*.xcheck`, and
  [`liftoff-crosscheck-rerun-2026-11-29.md`](liftoff-crosscheck-rerun-2026-11-29.md) with the report it
  re-runs, [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md) (XR). These are fake-driver results,
  not a kernel verdict.
- **The earlier board runs as a model**: [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)
  (R4). How `real` reports a split and an invisible layer is taken from there (observed 2026-12-08).
- Tags: **read from source** (page, or repository file and line) / **inferred** (derived, or dependent on
  the build question above) / **observed** (date given; comparison only) / **not measured**. No timing appears
  on this page: every timing of the run is **not measured** here.

## 1. Where a verdict comes from, and what this board changes

Real-device mode (`tools/liftoff-crosscheck/src/real.rs`) runs three planners on the same device and joins
them with the C driver's libliftoff answer. It sends only `TEST_ONLY` requests (`real.rs:1-23`; read from
source).

- **advise**: `composition_core::advise` with the device's check as callback and a composition target
  (XRGB8888, linear, opaque, output size; `COMPOSE_TARGET`, `real.rs:539-543`). A frame that does not fit
  becomes plane layers plus composed layers (`real.rs:11-14`; read from source).
- **engine**: `planner::plan` (static, no device check), then `Engine::validate` (`real.rs:15-17`). A kernel
  refusal inside the search moves it to the next candidate (`core_verdict`, `real.rs:545-554`; read from source).
- **libliftoff**: the C driver `c/real/driver_real.c` on the same device. Its frame verdict is the final
  `TEST_ONLY` of libliftoff's chosen request, with `placed=m/n` and the composed layers
  (`c/real/PROTOCOL-real.md:84-140`; read from source). A layer libliftoff cannot place is reported composed,
  and the frame still reads `accept` when the rest passes. That is how R4 recorded `combo-rotate-90`
  (`placed=1/2`, observed 2026-12-08). The rows below give the verdict **and** the placed count, and the
  agreement class follows from both (`classify`, `real.rs:964-985`).

Capabilities are the device's: the file gives buffers and frames, `output=` must be a device CRTC id, and the
probe reports the planes. Two things in real mode are fixed by the harness, not by the device (read from
source):

- **Scaling limits come from the file's first explicit `scaling=` line** and are applied to every plane
  (`real.rs:179-198`, `crates/composition-drm/src/lib.rs:548`). `scaling=none` is not explicit
  (`src/xcheck.rs:462-480` returns `None`), so then no plane is offered a scaled layer.
- **Rotation is not reported** by the DRM backend (`crates/composition-drm/src/lib.rs:14`). So in real mode
  core sees no transform other than `normal` on any plane, and every rotated or reflected layer gets
  `TRANSFORM` in core (`crates/composition-core/src/planner.rs:647`). That is a harness property, the same on
  every board (R4 frame 24: `Static(TRANSFORM)`, observed 2026-12-08).

The facts below are specific to this board. They decide most rows.

| # | Fact | Tag |
|---|---|---|
| D1 | **Three planes reach CRTC 41**: primary 34 (layer 0), overlays 42 and 49 (layers 1 and 2). No cursor plane. The count is `LTDC_LCR` clamped to 1..`LTDC_MAX_LAYER` = 4, minus one if the `l3` firewall is denied; the DT has firewalls `l1l2` and `l3` only. | read from source (SF "Settled items": `ltdc.h:14`, `ltdc.c:2423`, `2425-2470`; PP); observed 2026-11-28 (probe), 2026-12-11 (lease `objects=5`: primary 34, overlays 42, 49) |
| D2 | **No `pixel blend mode` property on any plane.** The blend is fixed per update: `PAxCA` factors for a format with alpha, `CA` without. The hardware blends straight, not premultiplied. composition-drm therefore reports every plane as **Premultiplied only** (`crates/composition-drm/src/lib.rs:579-594`, "Without the property KMS blends as premultiplied"). The `Stm32Ltdc` profile's `Coverage` claim is not used in real mode, which knows only `generic` and `imx95dpu` (`real.rs:190-193`). | read from source (BL section 3: `ltdc.c:1825-1828`, `260-263`; PP); straight blend inferred, consistent with the CRC fit (H7, observed 2026-11-27) |
| D3 | **zpos is mutable on all three planes, range 0..2, initial value = layer index.** `normalize_zpos` is true. The driver writes `normalized_zpos` into `LTDC_L1BFCR.BOR` and has no zpos refusal of its own. | read from source (BL section 1, 4: `ltdc.c:2258-2261`, `2305-2308`, `1836-1842`; SF `drv.c:94-98`); observed 2026-11-27 (SE Q5: crossed zpos accepted by TEST_ONLY and commit) |
| D4 | **Scaling: upscale only, never downscale, never a YUV size change, and only on layers whose `LXCR_C1R_SCA` bit is set.** On a layer without the bit any size change is refused. All refusals are `-EINVAL` from `ltdc_plane_atomic_check`. The size comparison is `src_w >> 16` against `crtc_w` as given: there is no rotation swap and no clipped rectangle. | read from source (SC; PL rows 1.3-1.7; `ltdc.c:1585-1602`); observed 2026-11-27 (LB: 34 and 42 accepted every upscale tried, 49 refused any factor above 1.0, every downscale refused on all three planes, all errno 22) |
| D5 | **Formats.** Every plane lists the 17 RGB formats of `ltdc_drm_fmt_a2` (XR24, AR24, XB24, AB24 among them) with LINEAR only. Packed YUV is on 34 and 42. NV12 (and NV21, YU12, YV12) is **on 42 only**: semi-planar never goes on layer 0 on MP25, and layer 2 reports no YUV bits. | read from source (FM section 2: `ltdc.c:2169-2206`; MD: `ltdc.c:517-520`, `2210-2211`); observed 2026-11-28 (probe: 21 / 25 / 17 formats); NV12 on 49 refused EINVAL, observed 2026-11-27 (SE) |
| D6 | **Rotation property.** The primary offers ROTATE_0/90/180/270 + REFLECT_X/Y, because the property is created before `crtc_rotation` is cleared for the missing `rotation-memory`. The overlays offer ROTATE_0 + REFLECT_X/Y. No rotation test is in `atomic_check`. | read from source (TR section 3: `ltdc.c:2263-2276`, `2311-2314`, `2774`, `2825-2826`); observed 2026-11-27 (SE Q6: reflect-x / reflect-y ok on 34 and 42; overlay 90/270/180 EINVAL; primary alone at 90 TEST_ONLY ok) |
| D7 | **No clipping and no position check.** `ltdc_plane_atomic_check` does not call `drm_atomic_helper_check_plane_state` and reads no `crtc_x`/`crtc_y`. A window partly or wholly beyond the active area is written to the registers as given. | read from source (CL section 1-2; PL row 3.1); that `TEST_ONLY` accepts such a plane is inferred (DRM core not read) |
| D8 | **Alpha property on every plane** (0..0xffff, truncated to 8 bits in `LTDC_L1CACR`); no alpha refusal. **No CRTC background, CTM or degamma**: uncovered pixels are black. | read from source (BL section 2: `ltdc.c:2228`, `1818-1820`; CP Q1-Q3) |
| D9 | **Framebuffer cap 2048x2048** (`STM_MAX_FB_WIDTH/HEIGHT`, `drv.c:35-36`). It binds no buffer of the board frame set (largest 1920x1080). | read from source (SF) |

Consequences, all **inferred** from D1-D9 and the harness rules above:

- **(a) Plane budget.** At most 3 layers on planes for every planner. advise's composition target takes one
  of the 3.
- **(b) Blend, the dominant fact of this run (section 3.1).** libliftoff can place only layers whose
  blend is `premul` on this device. Core can place `premul` layers and `opaque` layers whose format has
  no alpha (XR24, NV12). It cannot place an `opaque` AR24 or a `coverage` layer.
- **(c) Scaled layers.** Only an upscaled RGB layer on 34 or 42 passes the kernel. Whether core even offers a
  scaled layer depends on the file's first `scaling=` line (SC-A / SC-B, section 5).
- **(d) Transformed layers.** Core places no rotated or reflected layer in real mode. libliftoff may place
  reflections on any plane and 180 on the primary, but only for `premul` layers (b).

A `TEST_ONLY` accept is not a picture. LTDC has no bandwidth or FIFO check at check time (no check in
`ltdc_crtc_atomic_check`, `ltdc.c:1372`; read from source,
[`stm32mp257-ltdc-bandwidth-source.md`](stm32mp257-ltdc-bandwidth-source.md)). The hardware's straight
blend also differs from the premultiplied law that core assumes (D2), and `TEST_ONLY` cannot show that.

## 2. Driver rules that bear on this frame set

| # | Expectation | Tag | Where |
|---|---|---|---|
| L1 | Size rule (D4): on 34 and 42, `src > dst` on either axis is `EINVAL`, and so is any YUV size change; on 49, any `src != dst` is `EINVAL`. Upscale has no numeric cap in the code. | read from source; observed 2026-11-27 | SC; PL 1.4-1.6; `ltdc.c:1585-1602`; LB |
| L2 | The check compares `src_w` with `crtc_w` without the rotation swap, so a rot90 layer whose destination is the turned source size (240x135 to 135x240) fails L1 as a downscale on its width, on every plane. | inferred from L1 and D6 (no rotation test in `atomic_check`) | TR section 1 "Atomic check"; SC |
| L3 | rot90/rot270 outside the overlays' mask are refused by the DRM core's bitmask check (`EINVAL`), not by the driver. On the primary the mask allows them. **A committed 90/270 would reach a null `rot_mem` dereference** (`ltdc.c:1740-1753`); a `TEST_ONLY` stops at the check and is safe. | read from source (mask); core refusal inferred; null dereference inferred from the lines cited | TR section 3 |
| L4 | Formats: a fourcc the plane does not list is refused by the core's plane check (`EINVAL`). NV12 is listed on 42 only (D5). | read from source (lists); core refusal inferred; observed 2026-11-27 (NV12 on 49 EINVAL) | FM; SE |
| L5 | zpos: values 0..2 on all three planes; equal values are ordered by plane id, not refused; a value above 2 fails the property set. | read from source (property creation); core `drm_atomic_normalize_zpos` not read (inferred) | BL section 1; SF "Settled items" |
| L6 | Alpha: any value is accepted; `alpha >> 8` reaches the register, so 32768 becomes `0x80`. | read from source | BL section 2; `ltdc.c:1818-1820` |
| L7 | Blend: there is no property, so nothing is set or refused. A layer's blend mode reaches the kernel only as the property value the planner tries to set (section 3.1). | read from source | BL section 3 |
| L8 | Off-screen (D7): `TEST_ONLY` of a plane wholly or partly outside the mode is not refused by the driver. | read from source (driver); inferred (core) | CL sections 1-3 |
| L9 | A CRTC state with overlays only, or with no plane at all, has no driver-side refusal: `ltdc_crtc_atomic_check` only forces `mode_changed` when `active_changed`. | read from source (the CRTC check, `ltdc.c:1372-1384`, via [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md)); that the DRM core adds no primary-plane requirement for this driver is inferred | `stm32mp257-ltdc-mode-valid-source.md` row on `ltdc_crtc_atomic_check` |
| L10 | No pairing, shared-scaler, fetch-unit or bandwidth rule: each refusal is per plane (L1-L4) or a property range (L5). | read from source | SC; SF "Memory-bandwidth property"; `topologies/stm32mp257.xcheck` "group: none" |

## 3. The questions a real `TEST_ONLY` settles

### 3.1 Lead L-1 on a real device: `opaque` layers and a plane with no blend property

**Host fact.** `findings/L1-opaque-blend-without-blend-property.xcheck` (lead L-1 of XR, observed host
2026-11-28) stayed **not settled** on RPi5, i.MX95 and RPi4. Every plane of those boards has a `pixel blend
mode` property (`liftoff-board-rpi5-2026-11-29.md`,
[`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md), observed). The LTDC has none on any
plane (D2). This is the first board where L-1 is reachable.

**What the C driver and libliftoff do here** (read from source):

- `driver_real.c` takes the blend values from the first plane that has the property. When no plane has one,
  it uses the kernel values pre-multiplied 0, coverage 1, none 2 (`c/real/driver_real.c:469-500`,
  `PROTOCOL-real.md:76-85`). It sets `pixel blend mode` on every layer (`driver_real.c:764-765`).
- libliftoff lets a layer onto a plane that lacks a property only on a skip rule. For `pixel blend mode`
  the rule passes value 0 only (`notes/libliftoff-c4226a7.md` section 6). With the kernel numbering, 0 is
  **pre-multiplied**.
- So on this device a `blend=premul` layer passes the skip rule on every plane. A `blend=opaque` layer (value
  2) and a `blend=coverage` layer (value 1) fail `plane_apply` on **every** plane. libliftoff then leaves them
  unplaced and reports them composed (inferred from the lines cited).
  The same lines (`PROTOCOL-real.md:80-85`) note that the fake path differs here: the fake numbering lets **opaque**
  through.

**What core does here** (read from source): every plane is Premultiplied only (D2). A `blend=opaque` layer
needs no blend support when its format is known opaque. XR24, XB24, RGB565 and every YUV format are known
opaque (`planner.rs:643-645`, `crates/composition-core/src/types.rs:133-138`). So core places `opaque` XR24
and NV12 layers and `premul` layers. It refuses `opaque` AR24 and every `coverage` layer with `BLEND`.

**Consequence for this frame set** (inferred). Almost every board frame uses `blend=opaque` on XR24 layers
(the RK3588 and RPi files: every layer except `alpha-pixel`'s and `combo-blend-premultiplied`'s AR24 layer,
and `combo-blend-coverage`'s). So **libliftoff is expected to place nothing** on most frames. Its frame
verdict is then the `TEST_ONLY` of a request that only disables planes, which L9 lets through. Core places the
same layers on planes. The expected class of most frames is therefore `advise-more-planes`, with libliftoff
`accept placed=0/n`.

**What the run settles.** (1) Whether libliftoff really refuses `None` on a plane with no blend property
(the skip rule as read). This settles L-1 for the real path. (2) Whether the kernel takes a request with no
plane enabled on an active CRTC (L9). If it does not, libliftoff's verdict on those frames is
`reject:EINVAL placed=0/n` instead; the placement is the same. (3) Nothing about the picture: core's
`premul` accept and libliftoff's `premul` placement are both blended straight by the hardware (D2).

**How to read it.** A libliftoff `placed=0/n` here is an encoding property of the harness (the C driver's
`opaque` value) meeting libliftoff's skip rule on a driver without the property. It is not evidence that
libliftoff "cannot" use LTDC planes. The triage should say so and not count it as a planner weakness.
The same frames with `blend=premul` would show libliftoff's placement (section 7, G1).

### 3.2 S7-3: core restacks planes; zpos is writable on LTDC

**Host fact (XR S7-3, expected).** On a topology with zpos ranges, core plans by writing zpos and libliftoff
uses the planes' current order. On the recorded probe, `rand.0028` was core-only, pinning zpos made it
both-reject, and reordering the layers made it both-accept (host results 2026-11-28, re-run 2026-11-29 with
the same classes; fake driver).

**On LTDC the premise is observed, not only read.** zpos 0..2 is mutable on all three planes (D3), and crossed
zpos (primary at 2 over an overlay at 0) was accepted by `TEST_ONLY` and by the commit, and the hardware
followed it (SE Q5, observed 2026-11-27). Core chooses each plane's zpos as the lowest value above the
layer below, inside the plane's range (`planner.rs:783-797`; read from source). On three planes it therefore
writes 0, 1, 2 and never a raw layer `z`. So a core plan never writes a value outside 0..2, whatever the
frame's `z` values (inferred).

**What the board run can and cannot settle.** In the board frames, a core restack is visible in `a-over-b`
/ `b-over-a`, `zpos-inverted-3` and `zpos-bg-on-top-2`. libliftoff places nothing on most of them (3.1),
so the **S7-3 comparison itself is masked by L-1** in this run. The kernel side of S7-3 (a core-written
stack accepted) is still checked. The host findings that carry S7-3 cannot be run as they are (section 6).

### 3.3 Scaling (S7-10): scaler on 34 and 42, none on 49

**Host fact (XR S7-10, expected).** Under `structural`, libliftoff places scaled layers where core refuses
`SCALING`. Under `full`, the difference goes away. On the probe conversion the model's "no scaler" came from
the probe's `scaling not claimed`, not from the kernel.

**On LTDC** (D4, L1): 2x upscale of RGB passes on 34 and 42 and fails on 49. 2x downscale fails everywhere.
NV12 upscale fails everywhere (observed 2026-11-27, LB and SE). Real mode offers the file's first `scaling=`
to **all three** planes. If the file gives an upscale limit, core may try 49 first, get `EINVAL` and go on to
another plane: an accept whose refusal list shows `EINVAL`. That is expected and is not a finding (inferred).

### 3.4 Transforms

Core places no transformed layer in real mode (section 1). The kernel takes reflections on every plane and
180 on the primary (D6, observed 2026-11-27). It refuses rot90 on overlays by mask and on every plane for the
frame's turned size (L2). The only rotated board frame is `combo-rotate-90`, and it is composed by every planner.

## 4. The conditional on plane count

The count that matters is the number of planes that **reach CRTC 41**, as the run's probe reports it.

| Count reaching CRTC 41 | Expectation | Tag |
|---|---|---|
| **3** (34, 42, 49; observed 2026-11-28 and 2026-12-11) | The plane-count frame is `combo-4-layers-beyond-planes` (one background plus three small layers). `combo-1-layer-full` to `combo-3-layers` are accepted-shape frames; `combo-4-layers` and above, if the file carries them, are beyond the planes. Engine: reject `NoPlane` for 4 or more layers. advise: accept, with at most 2 layers on planes plus the composition target on the third plane and the rest composed. libliftoff: `placed=0/n` because the layers are `opaque` (3.1). It would place at most 3 even with `premul` layers. | inferred (D1, consequence (a)); the 3 planes observed |
| **2** (the `l3` firewall denied, so `nb_layers` decremented; plane 49 gone) | `combo-3-layers-beyond-planes` becomes the count frame and `combo-3-layers` is beyond the planes. zpos range 0..1. Everything that used 49 moves to 34 or 42; the scaler planes are unchanged. | read from source (`ltdc.c:2425-2470`, the decrement); inferred (row) |
| **4** (`LTDC_LCR` = 4, `l3` allowed) | Not expected: the DT has no `l4` firewall, and the probe of 2026-11-28 shows three planes. If it happens, the fourth plane's scaler and YUV bits are unknown, and the count frame is `combo-5-layers-beyond-planes`. | inferred (SF "Settled items") |

Whatever the count, advise composes the extra layers (it does not refuse the frame), and core never writes
a zpos above `count - 1`. Not measured for any of these.

## 5. Predicted verdicts, per frame

Each cell is a hypothesis for the board run. Notation:

- "accept n/m" = placed on n of m layers and the final `TEST_ONLY` passes. For advise the composition target
  is extra.
- "reject X" gives the reason.
- "skip" = a buffer cannot be made.

The **kernel** column says what the kernel would answer if a plane were asked to take the layer. It helps to
tell a planner difference from a kernel rule. Basis codes: D1-D9 (section 1), L1-L10 (section 2), 3.1-3.4,
SC-A / SC-B (below). **Every cell is inferred** from the basis cited and **not measured**; nothing here is
observed on the planner path. Shapes are those of `nanopc-t6-rk3588.xcheck` at 1920x1080: XR24 `opaque`
unless stated.

| Frame (shape) | libliftoff | advise | engine | kernel if asked | Basis |
|---|---|---|---|---|---|
| `two-planes` (full-screen + 960x540) | accept 0/2 (both `opaque`) | accept 2/2 | accept | accepts both on any plane | 3.1, D1, D5, L9; class `advise-more-planes`. Same two-plane shape as A1, which ran on 34 and 42 (observed 2026-12-11) |
| `rotate` (as `two-planes`; buffer rotation, `transform=normal`) | accept 0/2 | accept 2/2 | accept | as above | as above |
| `move-0`, `move-900`, `move-1800`, `move-2700` (full-screen + 480x270 at four x) | accept 0/2 | accept 2/2 | accept | accepts; 1:1, in the mode | 3.1, D7 |
| `a-over-b`, `b-over-a` (two 960x540, overlapping, z swapped, no background) | accept 0/2 | accept 2/2; core writes zpos 0/1 on the planes it picks | accept | accepts any stack in 0..2 (observed crossed zpos 2026-11-27) | 3.1, 3.2, D3, L9 (no primary needed) |
| `alpha-plane` (one 960x540 at alpha 32768) | accept 0/2 | accept 2/2 | accept | accepts; register gets `0x80` | 3.1, D8, L6 |
| `alpha-pixel` (AR24 `premul` 960x540 over XR24 960x540) | **accept 1/2**: the AR24 layer on a plane (34 is first in libliftoff's plane order; inferred), the XR24 layer composed | accept 2/2 | accept | accepts | 3.1: the `premul` layer passes the skip rule. Class `advise-more-planes` |
| `combo-1-layer-full` (one full-screen) | accept 0/1 | accept 1/1 | accept | accepts | 3.1 |
| `combo-2-layers`, `combo-3-layers` (background + 1 or 2 small) | accept 0/n | accept n/n; `combo-3-layers` uses all three planes | accept | accepts | 3.1, D1, D3 |
| `combo-4-layers` … `combo-7-layers` (if the file carries them) | accept 0/n | accept, 2 direct + target, rest composed (cf. R4 split rules) | **reject `NoPlane`** (more layers than 3 planes) | a fourth plane does not exist | D1, section 4 |
| `combo-1-layer-partial` (one 240x135 inside, no background) | accept 0/1 | accept 1/1 | accept | accepts; uncovered pixels black (D8) | 3.1, L9 |
| `combo-plane-alpha-50` | accept 0/2 | accept 2/2 | accept | accepts | 3.1, L6 |
| `combo-argb-opaque` (AR24 240x135, `opaque`) | accept 0/2 | accept, AR24 layer composed (`BLEND`); expect 1/2 by analogy with R4 frames 22-24 | **reject `NoPlane` `BLEND`** | accepts AR24 on any plane (no property to set) | 3.1, D2, `planner.rs:643-645`. Core is stricter than the kernel here: a model difference, not a kernel rule |
| `combo-blend-premultiplied` (AR24 `premul` over XR24) | **accept 1/2** (the AR24 layer placed, the background composed) | accept 2/2 | accept | accepts | 3.1 |
| `combo-blend-coverage` (AR24 `coverage` over XR24) | accept 0/2 | accept, AR24 composed (`BLEND`), 1/2 | **reject `NoPlane` `BLEND`** | accepts (no property) | 3.1, D2 |
| `combo-upscale-2x` (240x135 to 480x270) | accept 0/2 (`opaque`; libliftoff would otherwise ask the kernel) | SC-A: accept 2/2 (on 34 or 42; a refused try on 49 may show as `EINVAL`). SC-B: accept 1/2, layer composed (`SCALING`) | SC-A: accept; SC-B: **reject `SCALING`** | accepts on 34 and 42, `EINVAL` on 49 (observed 2026-11-27) | D4, L1, 3.3 |
| `combo-downscale-2x` (240x135 to 120x67) | accept 0/2 | accept 1/2, layer composed (`SCALING` in SC-A and SC-B; a down limit below 1.0 in the file would bring kernel `EINVAL` refusals instead) | **reject `SCALING`** | `EINVAL` on every plane (observed 2026-11-27) | D4, L1 |
| `combo-rotate-90` (240x135 to 135x240, `rot90`) | accept 0/2 (`opaque`) | accept 1/2, layer composed (`TRANSFORM`) | **reject `TRANSFORM`** | `EINVAL` on 42 and 49 (mask) and on 34 (width 240 > 135, L2) | 3.4, L2, L3. TEST_ONLY only; never commit (L3) |
| `combo-off-screen` (240x135 at x = 1936) | accept 0/2 | accept 1/1: the invisible layer is dropped (R4 frame 25, observed 2026-12-08) | accept, background only | would accept the window (no clip check, D7) | D7, L8. Class `advise-more-planes` here because libliftoff places nothing |
| `combo-partly-off-screen` (240x135 at x = 1800, y = 540) | accept 0/2 | accept 2/2 with the layer clipped to 120x135 by core | accept | accepts core's clipped 1:1 rectangle; would also accept the unclipped one (D7) | D7, L8 |
| `combo-nv12` (480x270 NV12, 1:1, over XR24) | accept 0/2 | accept 2/2: NV12 on 42, background on 34 or 49 | accept | accepts NV12 1:1 on 42 (observed 2026-11-27), `EINVAL` on 34 and 49 | D5, L4. NV12 is known opaque, so `opaque` blend is free for core |
| `combo-nv12-upscale-2x` (480x270 to 960x540 NV12) | accept 0/2 | accept 1/2, NV12 composed (SC-B: `SCALING`; SC-A: after a kernel `EINVAL` on 42) | **reject** (SC-B: `SCALING`; SC-A: no plane after kernel `EINVAL`) | `EINVAL` on 42 (YUV size change, observed 2026-11-27) and on 34/49 (format) | D4, D5, L1, L4 |
| `combo-unsupported-format-HWLX` | skip (`unsupported-format`) | skip (`buffer-14-not-made`) | skip | not asked | `PROTOCOL-real.md:63-69`; `real.rs:833-840`; as on the RPi4 run |
| `zpos-distinct-3` (background + 2 small, z ascending) | accept 0/3 | accept 3/3 | accept | accepts | 3.1, D3 |
| `zpos-inverted-3` (full-screen on top, z 2/1/0) | accept 0/3 | accept 3/3; core writes the full-screen layer's plane to zpos 2 | accept: **the S7-3 case on the kernel side** | accepts (crossed zpos observed 2026-11-27) | 3.2, D3 |
| `zpos-sparse-3` (three layers, z spread) | accept 0/3 | accept 3/3 | accept | accepts | 3.2: core writes 0, 1, 2 whatever the layer `z` (also for RPi-style 1/9/17) |
| `zpos-bg-on-top-2` (full-screen z above a small one) | accept 0/2 | accept 2/2 | accept (S7-3 case) | accepts | 3.2 |
| `combo-<P+1>-layers-beyond-planes` (P = planes reaching CRTC 41; `combo-4-…` at P = 3) | accept 0/(P+1) | accept, P-1 direct + target, rest composed | **reject `NoPlane`** | a plane P+1 does not exist | section 4 |

**SC-A / SC-B.** SC-A: the frame file's first explicit `scaling=` allows at least 2x upscale. The
hand-written `topologies/stm32mp257.xcheck` gives `up:0xffffffff/down:0x10000` on plane 34. SC-B: the file
has no explicit `scaling=` (a probe conversion writes `scaling=none` everywhere), so no plane is offered a
scaled layer. Which one holds is a property of the file the parallel item writes; **not known when this page
was written**. Neither changes a libliftoff row: those layers are `opaque` (3.1).

### Predicted tally (35 frames at P = 3, with the RK3588 frame list and `combo-4-layers-beyond-planes`) (inferred)

The RK3588 list has `combo-4-layers` to `combo-7-layers`. A DK file may drop some of them; then subtract
those rows.

- **libliftoff**: 34 accept, 1 skip (`HWLX`). 32 of the 34 place nothing (`placed=0/n`). `alpha-pixel` and
  `combo-blend-premultiplied` place 1 of 2. If the kernel refuses a request with no plane enabled (L9), the
  32 read `reject:EINVAL` instead; that is the only way to get a libliftoff reject here.
- **advise**: 34 accept, 1 skip. Composed layers in `combo-argb-opaque`, `combo-blend-coverage`,
  `combo-downscale-2x`, `combo-rotate-90`, `combo-nv12-upscale-2x`, `combo-4` to `combo-7-layers`, the
  beyond-planes frame, and `combo-upscale-2x` under SC-B.
- **engine**: SC-A: 24 accept, 10 reject (`combo-4` to `combo-7-layers` and the beyond-planes frame
  `NoPlane`; `combo-argb-opaque` and `combo-blend-coverage` `BLEND`; `combo-downscale-2x` `SCALING`;
  `combo-rotate-90` `TRANSFORM`; `combo-nv12-upscale-2x`), 1 skip. SC-B: 23 accept, 11 reject (adds
  `combo-upscale-2x` `SCALING`).
- **Classes**: `advise-more-planes` on almost every compared frame. That is the encoding effect of 3.1, not a
  planner difference.

## 6. The host findings under a real `TEST_ONLY` on this kernel

Real mode takes buffers and frames from a file and the planes from the device. A finding's `plane` lines
therefore do not apply: the device's zpos ranges, formats and properties are used. Only the first explicit
`scaling=` is carried (section 1). The Rust side can make dumb buffers only in RG16, XR24, AR24, XB24 and
AB24 (`crates/composition-drm/src/lib.rs:744-753`), and NV12/NV21/NV16/NV61 through a DMA-BUF import
(`real.rs:104-113`). The C driver makes the formats listed in `PROTOCOL-real.md:63-69`. All rows are
**inferred** from those lines and D1-D9.

| Finding file | Host class (2026-11-28, re-run 2026-11-29) | Expected under real TEST_ONLY | Form | Why |
|---|---|---|---|---|
| `stm32mp257-probe.observed.rand.0028.s1dcb3aacd9131757.full.xcheck` | core-only (S7-3) | Not compared: the Rust side skips the frame (`buffer-37-not-made`: YV12, and BX24 buffer 38 is not a dumb format either). The C driver skips it (`skipped:unsupported-format`, YV12 not in its list) | **changes form** (not runnable as written) | YV12 is listed on plane 42 only (D5), but neither side of the harness can make it. A variant with NV12 (also only on 42, D5) and XR24/AR24 in place of BX24 keeps the shape. On it, core restacks (the primary takes the top layer at zpos 2) and the kernel accepts (D3, observed 2026-11-27). libliftoff refuses by its rule 4 (no underlay below the primary's layer; `notes/libliftoff-c4226a7.md` section 8) and leaves a layer composed. That variant would **reproduce** core-only. The layers are `premul`, so 3.1 does not mask it |
| `stm32mp257-probe.observed.rand.0028.fixed-zpos.xcheck` | both-reject (control) | Not compared (same buffers) | **disappears** as a control | `zpos=fixed:N` is a topology line, and real mode ignores the file's planes. On the device every zpos is mutable (D3), so the pinned case cannot be expressed through `real` at all |
| `stm32mp257-probe.observed.rand.0028.reordered.xcheck` | both-accept (control) | Not compared (same buffers) | **changes form** | With the NV12/XR24 substitution: both accept, because the layer order matches the current zpos order (YUV layer on 42 at zpos 1, the others on 34 and 49). Core may still write the same values. Expected same-split |
| `stm32mp257-probe.observed.scale.0000.s5173e21bf4dcdf3f.structural.xcheck` | liftoff-only under `structural`, both-reject under `full` | Engine **reject `SCALING`**; advise accept 0/1 + target (the layer composed). libliftoff **accept 1/1**: the layer is `premul` (passes 3.1) and 2x upscale on 34, first in its plane order, passes the kernel (observed 2026-11-27) | **reproduces** the `structural` form; the `full` both-reject **disappears** | The file's planes are all `scaling=none`, so no explicit `scaling=` is passed and core offers no plane a scaled layer (section 1). The kernel has a scaler on 34 and 42 (D4). The `full` model's "no scaler" came from the probe's `scaling not claimed`, not from the kernel |
| `stm32mp257.observed.rand.0015.s8570e2b48eb42e2d.full.xcheck` | core-only (S7-3) | Engine **reject `NoPlane` `TRANSFORM`** (the `rot180` layer). advise accept 1/2: the upscaled AR24 on 34 or 42, the `rot180` layer composed. libliftoff **accept 1/2**: the `rot180` layer on primary 34 (the only plane with ROTATE_180, D6), the upscaled layer refused by rule 4 (an overlay above the primary under the primary's layer) and composed | **changes form**: from core-only to same-split (different layers placed) with an engine reject | Core sees no rotation in real mode (section 1). The file's first `scaling=` (`up:0xffffffff/down:0x10000`) goes to all planes. A try on 49 for the upscaled layer may show a kernel `EINVAL` before 34 or 42 is used (D4). The S7-3 restack is not exercised, because core never puts the rotated layer on a plane |
| `stm32mp257.observed.rand.0018.lone-reflection.xcheck` | both-accept under both settings (artefact fixed) | Engine **reject `NoPlane` `TRANSFORM`** (the `flip_h` AR24 layer). advise accept 2/3: NV12 on 42, XR24 on another plane, target at the bottom for the composed `flip_h` layer. libliftoff **accept 3/3**: `flip_h` is sent as `0x11` (ROTATE_0 + REFLECT_X), which is in every plane's mask and was accepted on 34 and 42 (observed 2026-11-27); NV12 on 42; all layers `premul` | **changes form**: from both-accept to `liftoff-more-planes` | Core's missing rotation caps (section 1), not a kernel rule. The artefact fix (0x11 rather than 0x10) is confirmed on the libliftoff side only; core never sends a reflection in real mode. The file's other buffers (7680x4320 and 3840x2160 over the 2048 cap, D9, and the formats the Rust side cannot make) are reported as not made but are not used by the frame |

`findings/L1-opaque-blend-without-blend-property.xcheck` is not a `stm32mp257*` file. Its question is the one
3.1 answers on this board: every board frame with an `opaque` layer tests it.

## 7. What would count as a surprise

Each of these is a finding for the board report, not a triage note:

- **libliftoff places an `opaque` XR24 layer** on any plane. That would contradict the skip-rule reading of
  3.1 (`notes/libliftoff-c4226a7.md` section 6) or the C driver's value table (`driver_real.c:469-500`).
  Check `driver.err` for the `pixel blend mode values` line (`driver_real.c:911`), which should say the
  values were not taken from the device.
- **libliftoff rejects** (`reject:EINVAL`) a frame where it placed nothing. That would mean L9 does not hold:
  the kernel refuses an active CRTC with no plane. It does not change placements, but it changes the class.
- **Core accepts an upscale on plane 49**, or any downscale or NV12 upscale on any plane. That would contradict
  D4 and the observations of 2026-11-27, and would point at a different layer capability (`LXCR_C1R_SCA`) at
  this boot.
- **Any refusal of a core zpos write** (0..2) on a two- or three-plane frame. That contradicts D3 and SE Q5
  (observed 2026-11-27).
- **Core is refused** on `combo-1-layer-partial`, `a-over-b`, `b-over-a` or any frame where it leaves the
  primary unused. That would mean a primary-plane requirement exists after all (L9).
- **The probe shows a plane count other than 3**, a `pixel blend mode` property, or NV12 on 34 or 49. Then
  re-read sections 3.1 and 4 before triage; the rows above do not hold as written.
- **A `TEST_ONLY` that changes anything on screen.** None is expected. A commit must never be made with a
  rot90/270 primary (L3).
- **A kernel other than `6.6.129`.** Rows that turn on the ST scaler path (D4) do not hold on a mainline
  kernel, which refuses every scaling (SF, "ST v6.18 vs mainline").

## 8. How to use this page

- A disagreement is first compared with 3.1 (blend encoding), then D4 (scaler per plane), then the harness
  rules of section 1 (no rotation caps, file scaling). Disagreements predicted here (the `advise-more-planes`
  classes from 3.1, `combo-argb-opaque` and `combo-blend-coverage` engine `BLEND`, the transform and
  scaling composes) are expected and are not findings. Anything else is.
- Record `uname -r`, the probe's plane lines and the frame file's first `scaling=` line, and pick SC-A or
  SC-B and the plane-count row of section 4 before reading the table.
- Every timing in the run's report needs its date. This page gives none: **not measured**.
- Do not read the table as a result. It is a baseline for triage; "accept" here says nothing about a picture.

## 9. Gaps and work for the planner (not done here, outside the contract)

- **G1 L-1 masks the planner comparison.** With the harness's `opaque` value on a driver without the blend
  property, libliftoff places nothing. A second frame file, the same shapes with `blend=premul` on every layer
  (or a C-driver option that maps `opaque` to the skip value when no plane has the property), would compare the
  planners on LTDC. That is a change to the frame set or to `driver_real.c`, outside this item.
- **G2 Core's blend view of LTDC.** Real mode reports Premultiplied only (D2), while the hardware blends
  straight and the `Stm32Ltdc` profile claims Coverage. `real.rs` cannot select that profile. That is why
  `combo-argb-opaque` and `combo-blend-coverage` are refused by core and accepted by the kernel.
- **G3 No rotation caps in real mode** (`crates/composition-drm/src/lib.rs:14`). Every transformed layer is
  composed by core on every board. The `rand.0015` and `rand.0018` findings change form for that reason alone.
- **G4 Findings with formats the harness cannot make.** The `rand.0028` family (YV12, BX24) cannot run on a
  device. An NV12/XR24 variant would carry S7-3 to the kernel (section 6).
- **G5 Frame file.** This page predicts by name and shape. The parallel file's `output=`, plane count,
  beyond-planes name, `zpos-*` values and `scaling=` line may change a row, and the report that triages the
  run must say which.
- No board address, host name, serial number or credential is in this file.
