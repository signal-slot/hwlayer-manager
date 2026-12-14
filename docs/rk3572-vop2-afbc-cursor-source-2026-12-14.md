# RK3572 VOP2: cursor window and Cluster AFBC path, read from source (2026-12-14), with predictions for the OK3572-C session

Read-from-source page written before the coming AFBC and cursor session on the Forlinx OK3572-C
(SoC RK3572, Forlinx vendor kernel 6.12.58). It covers what
[`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md) §2 and §8 list as *not
measured*: a cursor plane (Cursor0 refused by `plane_commit`), real AFBC scanout, the Cluster AFBC
quirk (a commit-time `DRM_WARN`, invisible to TEST_ONLY) and a five-plane request. Nothing in
this page was measured on a board; the board facts in §1 are quoted from the session page.

**Portability evidence only.** These findings are non-milestone and say nothing about M1, M2 or
M3; nothing here counts toward any of them.

Tags: **read from source** = read in the named file of the pinned revision (line numbers of that
copy); **observed 2026-12-14** = quoted from the session page, seen on the board that day;
**inferred** = reasoned from the source, not seen; **not measured** = no evidence.

## 0. Source pin

| Item | Value |
| --- | --- |
| Tree | Rockchip vendor kernel `rockchip-linux/kernel`, branch `develop-6.12` (Makefile 6.12.69) |
| Commit | `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (the pin of [`rk3572-display-source.md`](rk3572-display-source.md), "Pins"; that page defines "VV2" and "VREG") |
| Files read | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` ("VV2", 20194 lines), `rockchip_vop2_reg.c` ("VREG", 7591 lines), `rockchip_drm_drv.c`, `include/uapi/drm/drm_fourcc.h` ("FOURCC"), `arch/arm64/boot/dts/rockchip/rk3572.dtsi` ("DTSI") |
| How fetched | `https://raw.githubusercontent.com/rockchip-linux/kernel/470f9dccbdc42e7b8a824d0a5c5640a10e9457d2/drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` and the same path prefix for the other files, into the project dependency cache, 2026-12-14 |

The same file and commit as the session page's VV2 citations were fetched; the line numbers
below match its citations (VV2 1080-1088, 8757-8771, 7627-7628). It is a **stand-in** for the
Forlinx 6.12.58 tree, which is not public (read from source, `rk3572-display-source.md` Q2): the
board kernel may differ in details. One difference is already visible (§1.6). Mainline v6.12
was not needed: the vendor source was obtained, and mainline has no RK3572 support at all
(read from source, `rk3572-display-source.md` Pins).

Board facts used (observed 2026-12-14, quoted from the session page): Cursor0 is plane 77 and
Cursor1 plane 124, `SCALE_RATE` 1..=1, 14 linear formats; Cluster planes 149 and 167 list 16
AFBC 32x8 variants plus the Rockchip modifiers `0x0b10000000000001`, `0x0b00000000000002`,
`0x0b00000000000003` and linear; AFBC 16x16 is refused at ADDFB2; `Cluster0-win1` and
`Cluster1-win1` fail to register at boot.

## 1. The cursor window

### 1.1 Definition

- Windows `Cursor0` (phys id `ROCKCHIP_VOP2_CURSOR0`, register base 0x0) and `Cursor1` (base
  0x100) are entries of `rk3572_vop_win_data` (read from source, VREG 5380-5402 and 5403-5425).
  Both: type `DRM_PLANE_TYPE_CURSOR`, feature `WIN_FEATURE_HW_CURSOR`, `max_input` and
  `max_output` 256x256, `max_upscale_factor` and `max_downscale_factor` both 1,
  `supported_rotations = DRM_MODE_REFLECT_Y` (so rotation 0 or reflect-Y only), no scaler
  registers: `rk3572_cursor_win_data` (VREG 4189-4210) has no `.scl` member (read from source).
- Binding: Cursor0 `possible_vp_mask = BIT(VP0)`, Cursor1 `BIT(VP1)` (VREG 5397 and 5420,
  read from source). The cursor plane of a VP is picked in `vop2_create_crtc`: a `cursor-win-id`
  property of the VP port node, or else the first free cursor window that can attach to the VP
  (VV2 18766 and 18839-18866, read from source). `rk3572.dtsi` has no `cursor-win-id`
  (read from source, DTSI, grep), so the automatic pick applies: Cursor0 on VP0, Cursor1 on VP1
  (inferred; matches the plane ids of the session).
- Formats `formats_for_cursor` (VREG 225-240, read from source): XRGB2101010, ARGB2101010,
  XBGR2101010, ABGR2101010, XRGB8888, ARGB8888, XBGR8888, ABGR8888, RGB565, BGR565, ARGB1555,
  ABGR1555, XRGB1555, XBGR1555 = 14 formats, equal to the 14 the board lists (observed 2026-12-14).
  No YUV, no NV12.

### 1.2 Size limits

All in `vop2_plane_atomic_check` (VV2 7610 onward), applied after the core clip (read from
source):

- **Maximum**: `max_input_w/h` are taken from the immutable `INPUT_WIDTH` / `INPUT_HEIGHT`
  properties (VV2 7652-7653), which hold `max_input` = 256 (VV2 18250-18253). A source rectangle
  wider or taller than 256 after clipping: `DRM_ERROR("Invalid source: %dx%d. max input: %dx%d at
  %s")` and `-EINVAL` (VV2 7726-7735). Refused in the check, so TEST_ONLY shows it.
- **Minimum**: source or destination narrower or lower than 4 pixels:
  `DRM_ERROR("Invalid size: %dx%d->%dx%d, min size is 4x4 at %s")`, the plane state is set
  invisible and the function returns **0** (VV2 7716-7725). Not a refusal: the plane is accepted
  and then disabled at commit (VV2 8752-8755, `vop2_plane_atomic_disable`).
- **Alignment**: no alignment test of width, height or x/y position in the check for a cursor
  (a linear window; the AFBC and tiled offset code at VV2 7807-7822 only applies to AFBC/tiled
  buffers and is not reached by a linear cursor). Pitch alignment is not tested either
  (read from source; inferred that any width of 4..256 is accepted).

### 1.3 Negative and off-screen positions

- The check calls `drm_atomic_helper_check_plane_state(pstate, cstate, min_scale, max_scale,
  true, true)` (VV2 7679-7681): `can_position = true`, `can_update_disabled = true` (read from
  source). With `can_position` the core clips the destination to the CRTC rectangle and shrinks
  the source in proportion, so a **partly** off-screen or negative `CRTC_X/Y` is accepted
  (inferred from the core helper, whose source was not fetched; mainline behaviour).
- A cursor **wholly** outside the CRTC gets `visible = false`. The driver then prints
  `DRM_ERROR("%s is invisible(src: pos[%d, %d] rect[%d x %d] dst: pos[%d, %d] rect[%d x %d]")`
  and returns 0 (VV2 7685-7692, read from source): accepted, plane disabled at commit.
- A cursor clipped to less than 4 pixels in either direction takes the 4x4 path of §1.2:
  accepted, invisible, one `DRM_ERROR` line (read from source, VV2 7716-7725).
- The commit-time test `dst->x1 + dsp_w > crtc_hdisplay` (`DRM_ERROR("... dest->x1[%d] + dsp_w[%d]
  exceed mode hdisplay[%d]")`, then clamps, VV2 8378-8393) only logs and clamps; after the core
  clip it should never fire (inferred).
- Cursor updates arrive with `legacy_cursor_update` when done through the legacy cursor ioctl or
  `plane == crtc->cursor` (VV2 8898-8899); the commit tail then waits for the scanline to be
  before 15/16 of the frame (VV2 15429-15437, read from source). With a plain atomic commit as in
  `plane_commit`, only the second path matters if the flag is set by the driver (inferred).

### 1.4 Scaling

- `min_scale` and `max_scale` are `DRM_PLANE_NO_SCALING` whenever `win->regs->scl` is NULL
  (VV2 7627-7628, read from source). The cursor has no `scl` (§1.1), so any scale other than 1:1
  makes `drm_atomic_helper_check_plane_state` fail with `-ERANGE`. **The driver prints no
  message for it**; the core logs at `drm_dbg_kms` level only (inferred from the mainline core,
  not fetched). The refusal is in the atomic check, so TEST_ONLY shows it as `ERANGE`.
- The property `SCALE_RATE` 1..=1 on the board follows from `max_downscale_factor` =
  `max_upscale_factor` = 1 (VV2 18260-18262, read from source; observed 2026-12-14 on the board).

### 1.5 zpos

- `drm_plane_create_zpos_property(&win->base, win->win_id, 0, registered_num_wins - 1)`
  (VV2 18237, read from source): a mutable property with range 0..=`registered_num_wins - 1`,
  default `win_id`. `vop2_cursor_plane_init` sets `win->zpos = registered_num_wins - 1`
  (VV2 18348-18349), so a cursor starts as the top plane. With the 8 planes the board registers
  (observed 2026-12-14), the range is 0..=7 and the cursor starts at 7 (inferred).
- Rule at commit: `rk3572_cursor_alpha` walks the sorted layer list and, if a cursor window is
  **not** the last layer, prints `DRM_ERROR("Cursor must at the top layer\n")` and returns,
  leaving the cursor mix unprogrammed (VV2 14049-14056, read from source). It is a `void`
  function: nothing is refused. Cursor with a zpos below another plane is accepted by TEST_ONLY
  and commits with one error line and a wrong or missing cursor blend (inferred).
- The generic layer mixing also treats the cursor as an extra stage: the cursor layer does not
  count in the mixer chain, "the cursor mix is applied last" (VV2 14192-14205, 14314). For the
  RK3572 extra layer (Esmart1, Msmart1 on VP1), only the cursor may sit above it (VV2
  13930-13940).

### 1.6 Modifiers (divergence to check)

`Cursor0` and `Cursor1` use `format_modifiers` (VREG 5382-5385 and 5405-5408), the table that
lists Arm AFBC **16x16** variants, three Rockchip tiled modes and linear (see VREG 253-377,
read from source). The board refuses AFBC 16x16 at ADDFB2 on **every** plane (observed 2026-12-14),
which a plane that lists a 16x16 modifier in `IN_FORMATS` would normally accept.
So either the Forlinx tree builds the cursor modifier list differently, or the session's
"every plane" meant the Cluster and Esmart planes. Inferred: the board's cursor modifier set is
not the stand-in's; the session should read the cursor `IN_FORMATS` blob before relying on any
non-linear cursor buffer. An AFBC cursor buffer is not part of the plan.

## 2. The Cluster AFBC path on RK3572

### 2.1 Which windows exist

- Four cluster windows are defined: `Cluster0-win0`, `Cluster0-win1`, `Cluster1-win0`,
  `Cluster1-win1` (VREG 5255-5375, read from source). All use `formats_for_rk3576_cluster`
  (VREG 78) and `format_modifiers_afbc_tiled_for_rk3572` (VREG 378-452). Rotation: X and Y
  reflect. `max_input` 4096x4096 for win0 (Cluster0-win0 `{4096, 4096}`), 2048x4096 for win1.
  Scaling 1/8..8 in the check (VV2 7627-7628), `max_downscale_factor` 4 and `max_upscale_factor`
  8 on the property.
- **Why win1 is missing** (read from source): `vop2_plane_init` returns `-EACCES` for a
  `WIN_FEATURE_CLUSTER_SUB` window unless `vop2->support_multi_area` is true (VV2 18183-18187),
  and that flag is the device-tree boolean `support-multi-area` of the VOP node (VV2 19842).
  `rk3572.dtsi` does not contain it (read from source, DTSI, grep). So the boot log line
  `failed to init overlay plane Cluster0-win1` (observed 2026-12-14, session §2) is explained
  by the missing property (inferred; the Forlinx dts is not public). Consequence for the
  session: **two-window Cluster mode never occurs**, so the checks that apply to
  `WIN_FEATURE_CLUSTER_SUB` (`vop2_cluster_two_win_mode_check`, VV2 6889-6942, called at VV2
  7802-7806) are never reached, and "two Clusters" means Cluster0-win0 plus Cluster1-win0
  (planes 149 and 167) only (inferred).

### 2.2 32x8 handling

- The 16 AFBC variants are 8 split and 8 non-split: block size `AFBC_FORMAT_MOD_BLOCK_SIZE_32x8`
  (FOURCC 1161) combined with every subset of YTR (bit 4), CBR (bit 7), SPARSE (bit 6), the first
  group with SPLIT (bit 5) (VREG 379-441, read from source; FOURCC 1171-1201). Matches the 16
  variants on the board (observed 2026-12-14). No 16x16 AFBC and no `DRM_FORMAT_MOD_ARM_AFBC`
  without a block size are in the Cluster list, which explains the ADDFB2 refusal of
  `0x0800000000000001` on those planes (inferred).
- In the check, a buffer is AFBC when the modifier is an Arm AFBC modifier **listed** by this
  plane (`rockchip_drm_is_afbc`, `rockchip_drm_drv.c` 643-658) or an RFBC one (VV2 7745-7748).
  Tiled and AFBC at the same time is refused with `DRM_ERROR("%s afbc and tiled format can't be
  enabled at same time")` and `-EINVAL` (VV2 7752-7756), which the modifier values cannot
  trigger (inferred).
- Block width in the update: `block_w = IS_ROCKCHIP_RFBC_MOD ? 64 : (modifier &
  AFBC_FORMAT_MOD_BLOCK_SIZE_32x8) ? 32 : 16` (VV2 8501). With block_w 32 the register
  `compress_mode` is `BIT(AFBC_32X8)`, otherwise `BIT(RFBC_64X4)` (VV2 8559-8560). A 16x16
  buffer would therefore be programmed as RFBC 64x4 (read from source), another reason the
  RK3572 does not list 16x16.
- Header layout programmed (VV2 8500-8560, read from source): `hdr_ptr` = the buffer base (the
  check forces the AFBC offset to 0 so the header pointer is the zero offset of the framebuffer,
  VV2 7817-7820); `pic_vir_width` = `ALIGN(stride_pixels, block_w) / block_w * 16`, i.e. one
  16-byte header per superblock; `tile_num` = `ALIGN(actual_w + x_off % block_w, block_w) /
  block_w`; payload pointer and range are relative (`pld_offset_en`, `pld_range_en` set;
  `pld_ptr_range` = the framebuffer size, so a payload offset outside the dumb buffer is not
  reachable). `block_split_en` is set from the SPLIT modifier bit; `YTR` sets bit 4 of the AFBC
  format. A framebuffer height that is not a multiple of the block height (8 for 32x8) only gives
  `DRM_WARN("FBC fb vir height[%d] should aligned as block height[%d]")` (VV2 3284).
- YUV with AFBC in two-window mode is refused (VV2 6928-6932) and `rk3572_afbc_full_mode` selects
  full-block mode only for the YUV420/YUYV/Y210 formats (VV2 3206-3220); both are irrelevant for
  an RGB buffer (read from source). `vop2_afbc_half_block_enable` returns 1 (half block, 8 lines
  per tile line for 32x8) for RGB buffers without rotation (VV2 3233-3243, comment 3224-3232).
- Cluster AFBC and rotation: reflect-X, 90 and 270 on a Cluster window without AFBC are refused
  (`Unsupported linear rotation(%d) format`, VV2 7786-7792); a stride that is not a multiple of
  the block width only logs `DRM_ERROR("... stride[%d] must align as 64 pixel when enable
  xmirror/rotate_90/rotate_270")` at commit (VV2 8518-8520). Not part of the plan's runs.

### 2.3 `cluster_once_enabled` and the warning

- State: `bool cluster_once_enabled` in `struct vop2`, comment "RK3572 Cluster0 and Cluster1
  share one AFBC decoder. Cluster1 with AFBC must not be enabled before Cluster0's first enable
  ... Reset on VOP disable" (VV2 1078-1088, read from source).
- **Set**: in `vop2_plane_atomic_update`, `if (win->phys_id == ROCKCHIP_VOP2_CLUSTER0 &&
  vpstate->afbc_en) vop2->cluster_once_enabled = true;` (VV2 8769-8770), under
  `vop2->version == VOP_VERSION_RK3572 && !vop2->disable_afbc_mask` (VV2 8761). It is set at the
  first commit that updates a visible Cluster0 plane with an AFBC (or RFBC) buffer, before
  the window registers are written (`vop2_win_atomic_update`, VV2 8321, called at VV2 8827, where
  `enable` is set), so even the very commit that enables Cluster0 sets it. A plane that is not visible returns earlier (VV2 8752-8755) and does
  not set it.
- **Reset**: `vop2->cluster_once_enabled = false` in the VOP disable path, in the branch for
  `VOP_VERSION_RK3572` (VV2 6209-6211), at the moment the whole VOP is switched off (last CRTC
  disabled, suspend). It is not reset by a mode set that keeps the VOP powered (inferred).
- The `rockchip,disable-afbc-mask` device-tree u32 (VV2 19886-19891) turns the whole rule off
  and removes AFBC from the masked planes (VV2 18193-18195). Not set on this board as far as the
  session saw (inferred; the session page records the same inference).
- **Exact text** (VV2 8764-8767): `DRM_WARN("Cluster1 should not be enabled before Cluster0\n")`;
  with the `[drm]` prefix in the log, i.e. `[drm] Cluster1 should not be enabled before
  Cluster0` (the prefix is inferred from `DRM_WARN`). Printed when **all** hold:
  1. `vop2->version == VOP_VERSION_RK3572` and `disable_afbc_mask == 0`;
  2. the plane being updated is `Cluster1` and its new buffer is AFBC/RFBC (`vpstate->afbc_en`);
  3. Cluster0's window has its `enable` bit clear in the hardware register at that moment
     (`!VOP_WIN_GET(vop2, cluster0_win, enable)`);
  4. `vp->win_mask` of the CRTC being committed has no Cluster0 bit;
  5. `cluster_once_enabled == false`.
- It is a warning only: no return, no error. `vop2_plane_atomic_check` has no such test (the
  same reading as the session page, §2). **TEST_ONLY cannot show it**, as atomic update does not
  run for TEST_ONLY (inferred from the core: the update hooks run only in a real commit).
- What decides condition 4. `vp->win_mask` is set from the hardware `win_vp_id` registers once
  at VOP init (`vop3_layer_map_initial`, VV2 5172-5189) and then rewritten in
  `vop2_crtc_atomic_begin`, which runs **before** the plane updates of a commit: for every
  plane in the CRTC's new state it clears the old VP's bit and sets this VP's bit
  (VV2 15477-15478, read from source). Hence:
  - **Both Clusters in one request** (on the same VP): Cluster0 is in the CRTC's plane list, so
    its bit is set in `win_mask` before either plane update runs and condition 4 is false for
    Cluster1 in whatever order the planes are updated. **No warning** (inferred), even though
    Cluster0's enable bit is still clear when Cluster1 is processed.
  - **Cluster1 alone** while Cluster0 was never enabled since VOP power-on: conditions 1, 2, 3 and
    5 hold. Condition 4 holds, i.e. the warning prints, **unless Cluster0 is still recorded in
    this VP's `win_mask` from the init map** (which depends on the `win_vp_id` reset value,
    not on anything in the source: unknown). So on a freshly powered VOP the warning is likely on
    the VP whose `win_mask` does not contain Cluster0, and may be absent on the VP that does
    (inferred; the session must record which VP and read the log on both).
  - **Cluster1 alone after a Cluster0 AFBC commit** since the last VOP disable:
    `cluster_once_enabled` is true, no warning (inferred).
  - **Cluster0 plane disabled again, Cluster1 alone afterwards**: the flag stays true until the
    VOP is disabled, so no warning (inferred).
- What the warning means in hardware (comment, VV2 8757-8760, 1080-1086): both Clusters share
  one AFBC decoder; the order matters only for the first enable. What happens on the screen when
  it is violated is **not stated in the source**; not measured.

## 3. The Rockchip `0x0b` modifiers

Vendor id 0x0b is `DRM_FORMAT_MOD_VENDOR_ROCKCHIP` (FOURCC 424). Bits 55..52 hold the type
(`TYPE_SHIFT` 52, mask 0xf; 0 = tiled, 1 = RFBC), bits 3..0 the block size (FOURCC 1618-1647,
read from source). Decoded:

| Modifier | Type | Meaning | Source |
| --- | --- | --- | --- |
| `0x0b10000000000001` | RFBC (type 1), block size 1 | `DRM_FORMAT_MOD_ROCKCHIP_RFBC(ROCKCHIP_RFBC_BLOCK_SIZE_64x4)`: Rockchip's **RFBC**, a framebuffer-compressed layout with 64x4 blocks, comment "rfbc non split mode" | VREG 445-446; FOURCC 1621, 1629, 1643-1647 |
| `0x0b00000000000002` | tiled (type 0), block size 2 | `ROCKCHIP_TILED(ROCKCHIP_TILED_BLOCK_SIZE_4x4_MODE0)`: **tiled**, 4x4 tiles, mode 0 (for YUV the Y and UV planes are packed in one buffer, VV2 7861-7862) | VREG 448-449; FOURCC 1626, 1636-1640 |
| `0x0b00000000000003` | tiled (type 0), block size 3 | `ROCKCHIP_TILED(ROCKCHIP_TILED_BLOCK_SIZE_4x4_MODE1)`: **tiled**, 4x4 tiles, mode 1 | VREG 449-450; FOURCC 1627 |

All read from source. The tiled modifier `...01` (8x8) is not in the RK3572 Cluster list (the
list has only the two 4x4 modes), consistent with the three Rockchip values on the board
(observed 2026-12-14). RFBC counts as a compressed ("afbc_en") buffer in the driver (VV2 7745)
and takes the same AFBC register block with `compress_mode = RFBC_64X4` (VV2 8559-8560); the
Cluster1-before-Cluster0 warning therefore applies to an RFBC buffer too (read from source).
Tiled buffers are not AFBC: `afbc_en` false, no warning, and a Cluster rejects reflect and
rotation with tiled buffers (VV2 7794-7799). The layout of RFBC and the tiled modes is not
documented in these sources; the plan's CPU encoder covers the Arm AFBC modifiers only
(inferred: RFBC is out of scope for it).

## 4. The plane-count limit per VP

- Data: `rk3572_vop` has `nr_vps = 2`, `nr_mixers = 5`, `nr_layers = 5` (VREG 7460-7480, read
  from source). The eight registered planes are Esmart0, Esmart1, Cluster0-win0, Cluster1-win0,
  Msmart0, Msmart1, Cursor0, Cursor1.
- Attachment (read from source, VREG 5183-5475): Esmart0 and Msmart0 on VP0, Esmart1 and Msmart1
  on VP1 (the Msmart1 entry says `possible_vp_mask = BIT(VP1)`; the others as in the session
  page's plane table), Cluster0 and Cluster1 on both, Cursor0 on VP0 and Cursor1 on VP1. So VP0
  can carry at most Esmart0, Msmart0, Cluster0, Cluster1 and Cursor0 = **5 planes**; VP1 the
  same count with Esmart1, Msmart1 and Cursor1 (inferred from the possible-VP masks).
- **No explicit plane-count refusal exists in this tree**: neither `vop2_plane_atomic_check`
  nor `vop2_crtc_atomic_check` (VV2 12938 onward) counts planes against `nr_layers` (grep of VV2
  for `nplanes` and for layer-count errors finds none; the RK3588 `nplanes > nlayers` refusal
  seen on 2026-12-14 is another tree's check; where it lives was not read here). A fifth plane is bounded structurally: `vop2_crtc_atomic_begin` assigns every plane of
  the CRTC to a layer slot, `vp->nr_layers = nr_layers` (VV2 15510-15528), and the `vop2_zpos`
  array has `win_size` (8) slots (VV2 15409). A VP cannot get more than 5 planes anyway because
  only 5 planes can attach (inferred).
- Both Clusters use the **same** Cluster windows on both VPs: a request that puts Cluster0 on
  VP0 and Cluster1 on VP1 moves windows between VPs at commit time (VV2 15477-15478) and is a
  different case from the one in this plan (not measured).

## 5. Predictions for the session runs

Every answer is **inferred** (from the read-from-source facts above); none is measured. "TEST"
means DRM_ATOMIC_TEST_ONLY, "commit" a real atomic commit. The kernel log is read before and
after each run for `Cluster1 should not be enabled before Cluster0` and for the cursor `DRM_ERROR`
lines named above. Buffers are valid AFBC 32x8 RGB (e.g. XRGB8888 or ARGB8888, `format list`
VREG 78), a modifier the plane lists.

| # | Run | TEST | commit | Kernel log | Basis |
| --- | --- | --- | --- | --- | --- |
| 1 | Cluster0 AFBC alone (plane 149), fresh VOP power-on | accepted | accepted, picture shows the AFBC content if the encoder is valid (a bad header shows as garbage or black, not as an error) | no `Cluster1 should ...` line; `cluster_once_enabled` becomes true | §2.3 (VV2 8769-8770); inferred |
| 2 | Cluster1 AFBC alone (plane 167) first after VOP power-on, Cluster0 never enabled | accepted (no check for it) | accepted (a `DRM_WARN` is not an error) | warning **expected** on the VP whose `win_mask` has no Cluster0 bit; **possibly absent** on the VP that still has Cluster0 from the init map | §2.3 conditions 1-5; inferred |
| 3 | Cluster1 AFBC alone after run 1 (no VOP disable between) | accepted | accepted | no warning (flag true) | §2.3; inferred |
| 4 | Two Clusters AFBC in one request, both on the same VP | accepted | accepted | **no warning**, whichever plane is added first; both show if the buffers are valid | §2.3 (win_mask set in `atomic_begin`, VV2 15477-15478); inferred |
| 5 | Two Clusters AFBC, first commit with only Cluster1, then Cluster0 added | accepted both | accepted both | warning on the first commit as in run 2, none on the second | §2.3; inferred |
| 6 | Five planes on one VP incl. the cursor (Esmart0, Msmart0, Cluster0, Cluster1 AFBC, Cursor0 at top zpos) | accepted (no count limit; 5 = `nr_layers`) | accepted | no cursor error, no quirk warning (Cluster0 present in the request) | §4, §1.5; inferred |
| 7 | Five planes with the cursor below another plane in zpos | accepted | accepted | `Cursor must at the top layer`; cursor blend not programmed | VV2 14049-14056; inferred |
| 8 | Cursor 64x64 linear ARGB8888 at (0,0), a middle position and the bottom-right corner fully inside | accepted | accepted, cursor visible | none | §1.2-1.3; inferred |
| 9 | Cursor partly off the right or bottom edge (e.g. x = hdisplay - 32) | accepted (core clips) | accepted, 32 px wide stripe visible | none expected; the `exceed mode hdisplay` line should not appear | §1.3; inferred |
| 10 | Cursor at negative x or y, partly visible (e.g. x = -32, 64 wide) | accepted (core clips with `can_position`) | accepted, right half visible | none | §1.3; inferred |
| 11 | Cursor wholly off-screen, or with fewer than 4 visible pixels | accepted | accepted, nothing visible, plane disabled | `... is invisible(src: ...)` or `Invalid size: ... min size is 4x4 at Cursor0` (one `DRM_ERROR`) | VV2 7685-7692 and 7711-7719; inferred |
| 12 | Cursor 256x256 linear, and 257x257 | 256: accepted; 257: refused `EINVAL` | 256: accepted | 257: `Invalid source: 257x257. max input: 256x256 at Cursor0` | §1.2; inferred |
| 13 | Cursor scaled 2x up (e.g. 64x64 to 128x128) | **refused `ERANGE`** (no scaler) | not attempted | no driver message (core debug only) | §1.4; inferred |
| 14 | Cursor scaled 2x down (e.g. 128x128 to 64x64) | **refused `ERANGE`** | not attempted | no driver message | §1.4; inferred |
| 15 | Cursor on Cursor1 (plane 124) on VP1 | accepted on VP1; refused (`EINVAL`, possible-CRTC test of the core) on VP0 | accepted on VP1 | none | §1.1; inferred |
| 16 | Cursor with a non-linear modifier | unknown: the board's cursor `IN_FORMATS` may differ from the stand-in's (§1.6) | not planned | | §1.6; inferred |

Notes for the session driver (inferred):

- Tool-side refusals are not driver refusals: `plane_commit` refuses plane 77 before it asks
  the kernel (session page §3, observed 2026-12-14). The second run set needs the cursor option
  of the new `plane_commit`; until then rows 8-15 stay **not measured**.
- Row 1 to 5 need a power-cycled or VOP-disabled state to be repeatable: the flag survives until
  the VOP is switched off (VV2 6209-6211). Record how the VOP was brought to that state; do not
  change the display, seat or udev configuration for it. Weston on the board is stopped and
  started only through its init script, as the plan says.
- The 5-plane runs: which VP carries the planes decides the layer budget (§4); report the VP.
- A warning is only visible in the kernel log (`dmesg`), not on the screen; a log line without a
  picture, or a picture without the log, is not a result.

## 6. What this page does not settle

- Whether the Forlinx 6.12.58 kernel matches this commit for the AFBC and cursor paths (it is
  not public; §0, §1.6). The cursor modifier divergence is the one visible mismatch.
- Which VP holds Cluster0 in its `win_mask` after boot (it comes from a hardware register
  reset value, not from the source). Decides the outcome of prediction row 2.
- What a violated Cluster order does to the picture (the source states only the warning).
- Any behaviour of RFBC and the tiled modes: no layout is documented in these files.
- Whether the plane-count answer differs from the RK3588 refusal for AFBC buffers: this tree has
  no count check at all, so a five-plane AFBC request is predicted to pass here (row 6).
