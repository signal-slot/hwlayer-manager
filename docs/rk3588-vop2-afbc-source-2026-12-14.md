# RK3588 VOP2 AFBC: read-from-source predictions for the NanoPC-T6 session (2026-12-14)

Read 2026-12-14 on the host. No board was used, no code was run, no device was
touched. The page prepares the coming NanoPC-T6 AFBC session
(`docs/rk3588-vop2-session-2026-12-14.md` §2 and the "not measured" AFBC and
5-plane rows of `docs/platform-capabilities.md`, RK3588 section). It makes no
claim for any project milestone: it is portability evidence only.

Tags: **read from source** (a statement of a file at the pinned ref, with a
line number counted on that copy), **inferred** (reasoning from more than one
row or from a source statement plus a board fact), **observed** (a dated
board fact, quoted from an existing page with its date; this page adds none),
**not measured**.

## 1. Source pin and board facts

- Tree: `gregkh/linux` (stable mirror), tag `v6.18.55`, tag object
  `5c70e682251f50354711645fd494be38495f46ec`, peeled commit
  `725bd2f3c81d54edccb66fead01d4c0c222e2231` (read from source: the remote tag
  listing, 2026-12-14). Files were fetched per file at the tag into the
  project's dependency cache and line numbers below are counted on those
  copies: `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (2796 lines, `V2C`),
  `rockchip_vop2_reg.c` (2622 lines, `REG`), `rockchip_drm_fb.c` (`FB`),
  `drivers/gpu/drm/drm_gem_framebuffer_helper.c` (621 lines, `GFB`),
  `drm_framebuffer.c` (`DFB`), `drm_plane.c` (`DPL`), `drm_atomic.c` (`DAT`).
- Board kernel: `6.18.55-current-rockchip64` (Armbian), observed 2026-11-28
  (`docs/platform-capabilities.md`, RK3588 section). Whether Armbian's build
  equals the stable tag byte for byte for these files is inferred from the
  Armbian patch read in §7.
- Board facts used, all quoted: Cluster planes 33, 39, 45, 51 list 14 formats
  under 9 Arm AFBC 16x16 modifiers and no linear (observed 2026-11-28 and
  2026-12-14, `docs/rk3588-vop2-session-2026-11-28.md` Q1 and the 2026-12-14
  session §1); Esmart planes 57, 63, 69, 75 list linear only (same sources);
  a fifth plane on CRTC 81 is refused with `[CRTC:81:video_port0] atomic
  driver check failed`, `-22`, with linear buffers (observed 2026-12-14,
  session §2); the board exposes two CRTCs, 81 and 82, one connector connected
  (observed 2026-12-14).

## 2. What the board lists, and where that comes from

| Statement | Source | Tag |
|---|---|---|
| `formats_cluster` has 14 entries: XR30 XB30 XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16, `YUV420_8BIT`, `YUV420_10BIT`, YUYV, Y210 | `REG:58-73` | read from source |
| `format_modifiers_afbc` has nine Arm AFBC entries, every one `BLOCK_SIZE_16x16`: plain; SPARSE; YTR; CBR; YTR+SPARSE; CBR+SPARSE; YTR+CBR; YTR+CBR+SPARSE; YTR+SPARSE+SPLIT; then `DRM_FORMAT_MOD_INVALID`. No `DRM_FORMAT_MOD_LINEAR`, no 32x8 | `REG:203-238` | read from source |
| The comment on the last entry reads "SPLIT mandates SPARSE, RGB modes mandates YTR" | `REG:232` | read from source |
| The 32x8 table (`format_modifiers_rk3576_afbc`) exists but is wired only to the two RK3576 Cluster windows, not to any RK3588 window | `REG:240-277`, used at `REG:861` and `REG:878` | read from source |
| `rk3588_vop_win_data` has eight windows: Cluster0-3 with `format_modifiers_afbc`, `WIN_FEATURE_AFBDC | WIN_FEATURE_CLUSTER`, `supported_rotations` = ROTATE_90, ROTATE_270, REFLECT_X, REFLECT_Y; Esmart0-3 with `format_modifiers` (linear only) | `REG:1121-1260`; Cluster0 at `REG:1123-1141`; Esmart `REG:1204-1260` | read from source |
| The two lists agree with the board: nine modifiers, no linear on Cluster; linear only on Esmart | the rows above against the board facts of §1 | inferred |

## 3. ADDFB2 path: what is checked when the AFBC framebuffer is created

Order of checks for a `DRM_IOCTL_MODE_ADDFB2` with `DRM_MODE_FB_MODIFIERS`
and an Arm AFBC modifier:

1. `drm_internal_framebuffer_create` rejects flags other than interlaced and
   modifiers, then width and height outside `mode_config.min/max` (`DFB:269-283`),
   then an unknown fourcc (`DFB:293-296`), then calls `framebuffer_check`
   (`DFB:301-303`) (read from source).
2. `framebuffer_check` rejects width or height 0 (`DFB:160-168`) and then, per
   plane: a missing handle, and a pitch below `drm_format_info_min_pitch`
   (width times bytes per pixel for packed RGB) (`DFB:170-196`). It also
   rejects a non-zero modifier without the modifier flag, and modifiers that
   differ between planes (`DFB:198-209`) (read from source). The pitch check is
   the linear minimum; an AFBC buffer has no real pitch, so the client must
   still pass at least width times 4 for XR24 (inferred).
3. `rockchip_fb_create` (`FB:31-59`) calls `drm_gem_fb_init_with_funcs`, then
   `drm_gem_fb_afbc_init` only if `drm_is_afbc(modifier[0])` (`FB:51-57`)
   (read from source).
4. `drm_gem_fb_init_with_funcs` first requires that **some plane of the
   device** has the format and modifier: `drm_any_plane_has_format`
   (`GFB:166-172`, `DPL:996-1008`), which calls `drm_plane_has_format`
   (`DPL:916-942`), which calls the driver's `rockchip_vop2_mod_supported`
   (`V2C:386-425`, hooked at `V2C:1420`) (read from source). An unlisted
   modifier, such as AFBC 32x8, fails here with `EINVAL`
   ("Unsupported pixel format ... / modifier") (read from source); on this
   board only the nine listed 16x16 variants pass (inferred from `REG:203-238`).
5. The same helper then checks the **linear** minimum size per plane:
   `(height-1)*pitch + min_pitch + offset` must not exceed the GEM object size
   (`GFB:174-195`) (read from source).
6. `drm_gem_fb_afbc_init` -> `drm_gem_afbc_min_size` (`GFB:522-576`, caller
   `GFB:599-621`):

   | Step | Rule | Lines |
   |---|---|---|
   | Block size | 16x16 gives 16x16 blocks; 32x8 gives 32x8; 64x4 and 32x8_64x4 and anything else fail with `EINVAL` ("Invalid AFBC_FORMAT_MOD_BLOCK_SIZE") | `GFB:531-547` |
   | Alignment | width aligned to the block width, height to the block height; with the TILED flag both are multiplied by 8 and the header alignment becomes 4096 (otherwise 64). TILED is on no RK3588 plane list, so it fails at step 4 | `GFB:550-562` |
   | bpp | `drm_gem_afbc_get_bpp`: 12 for `YUV420_8BIT`, 15 for `YUV420_10BIT`, 30 for `VUY101010`, else `drm_format_info_bpp(info,0)`; 0 fails | `GFB:506-519`, `GFB:564-568` |
   | Size | `n_blocks = aligned_w * aligned_h / 256`; `afbc_size = ALIGN(n_blocks*16, hdr_alignment) + n_blocks * ALIGN(bpp*256/8, 128)` | `GFB:570-574` |
   | Check | GEM object size must be at least `afbc_size`, else `EINVAL` ("GEM object size smaller than minimum afbc size"). The size is counted from the start of the object; `offsets[0]` is stored (`GFB:562`) but not added to the compared size | `GFB:613-618` |

   All lines above: read from source.

Worked sizes, arithmetic on the rule above for the 16x16 block (inferred):

| Buffer | n_blocks | Header bytes | Body bytes | `afbc_size` | Plain linear dumb buffer of the same size |
|---|---|---|---|---|---|
| XR24 256x256 | 256 | 4096 | 262144 | 266240 | 262144 (**too small**) |
| XR24 64x64 | 16 | 256 | 16384 | 16640 | 16384 (**too small**) |
| XR24 1920x1080 (aligned 1920x1088) | 8160 | 130560 | 8355840 | 8486400 | 8294400 (**too small**) |
| RG16 256x256 | 256 | 4096 | 131072 | 135168 | 131072 (**too small**) |

Consequence for the tool (inferred): a dumb buffer sized exactly to the
picture fails ADDFB2 for AFBC. The probe must allocate extra rows, for
example 1920x1105 at pitch 7680 gives 8486400 bytes exactly, and pass the
picture's own width and height to ADDFB2. A buffer that is too small fails with
`EINVAL` before any plane is involved, and the cause shows only in
`drm.debug` KMS lines (read from source: `drm_dbg_kms`, `GFB:614`).

## 4. Atomic check: what the plane and CRTC checks do with AFBC

### 4.1 Core checks before the driver

- `drm_atomic_plane_check` calls `drm_plane_has_format(plane, format,
  modifier)` for the framebuffer on **this** plane and returns `-EINVAL` with
  "invalid pixel format ..., modifier ..." when it fails (`DAT:633-640`) (read
  from source). So the per-plane list is enforced by the core in the atomic
  path: an AFBC buffer on an Esmart plane fails here (inferred from
  `V2C:386-425` returning false for a modifier not in the plane's list, and
  the observed Esmart enforcement of 2026-11-28 in `docs/platform-capabilities.md`).
- `rockchip_vop2_mod_supported` (`V2C:386-425`):
  - RK3568 only: linear is refused on Cluster windows (`V2C:396-403`); not
    RK3588.
  - RK3588 only: XRGB2101010 and XBGR2101010 need a listed AFBC modifier;
    otherwise it returns false and logs "Only support 32 bpp format with
    afbc" (`V2C:405-412`) (read from source; `drm_dbg_kms`, not a warning).
    This is a **format/modifier** rule, not a bpp-width rule: it covers the two
    10-bit RGB formats only, and the board result (XR30/XB30 with linear:
    ADDFB `EINVAL`, observed 2026-11-28) matches it.
  - Linear on any window returns true (`V2C:414-415`), which is why the board
    accepts linear on Cluster although it does not list it (observed
    2026-11-28 in `docs/platform-capabilities.md`).
  - Any other modifier must be in the plane's list (`rockchip_afbc`,
    `V2C:372-384`, `V2C:417-422`), and the format must map to an AFBC format
    code (`vop2_convert_afbc_format`, `V2C:220-254`, `V2C:424`). All 14 Cluster
    formats map, so every listed pair is accepted (inferred; observed:
    108 buildable listed pairs passed TEST_ONLY on 2026-11-28).

### 4.2 `vop2_plane_atomic_check` (`V2C:995-1068`)

All read from source:

| Check | What it does | Lines |
|---|---|---|
| Scale limits | `drm_atomic_helper_check_plane_state` with min scale 1/8 and max 8 | `V2C:1000-1001`, `V2C:1023-1026` |
| Invisible plane | returns 0 when not visible | `V2C:1028-1030` |
| Format code | `vop2_convert_format` (the non-AFBC code) must be non-negative | `V2C:1032-1034` |
| Minimum size | source or destination under 4x4 prints an error and marks the plane not visible, returns 0 | `V2C:1036-1043` |
| Maximum input | source over 4096x4320 returns `-EINVAL` | `V2C:1045-1055` |
| YUV start | YUV with an odd `src.x1` returns `-EINVAL` | `V2C:1056-1063` |

There is **no** AFBC-specific test in the plane check: no source or offset
alignment test, no rotation-versus-AFBC test, no header or payload size test,
no YTR, SPARSE or SPLIT test (read from source: the function body has no
reference to `rockchip_afbc`, `modifier` or any `AFBC` token). Hence a
misaligned or inconsistent AFBC request is not refused by the driver;
`TEST_ONLY` says only that the core format/modifier list and the generic
rectangle checks passed (inferred).

### 4.3 `vop2_plane_atomic_update`: AFBC programming (commit only)

`vop2_plane_atomic_update` is the commit path (`V2C:1135-1405`); `TEST_ONLY`
never reaches it (inferred: the atomic helpers skip the commit phase for
`TEST_ONLY`; a warning inside the update could therefore not be seen with
`TEST_ONLY`). Read from source:

| Topic | What the code does | Lines |
|---|---|---|
| AFBC decision | `afbc_en = rockchip_afbc(plane, fb->modifier)`: true only for a modifier in the plane's list; linear is false | `V2C:1179` |
| Header pointer | `offset = 0` when AFBC ("HDR_PTR must set to the zero offset of the framebuffer"); `yrgb_mst = dma_addr + offset + fb->offsets[0]`. No alignment check on `offsets[0]` | `V2C:1184-1195` |
| Register | `AFBC_HDR_PTR = yrgb_mst`; on RK3576 and later also `PLD_OFFSET_EN` and `PLD_OFFSET = yrgb_mst`, **not** on RK3588 | `V2C:1345`, `V2C:1339-1342` |
| Programmed size | `act_info = (actual_h-1)<<16 | (actual_w-1)` from the **source rectangle** (not the framebuffer or the aligned size), written to `AFBC_PIC_SIZE` | `V2C:1254`, `V2C:1346` |
| 4-pixel rule | if AFBC and `actual_w % 4`, `actual_w` is rounded **down** to a multiple of 4 (a `drm_dbg_kms` line, no warning, no refusal) | `V2C:1248-1252` |
| Position | `AFBC_PIC_OFFSET = (src->x1>>16) | src->y1` (the `y1` is not shifted: with an integer-aligned source this is `y<<16 | x`; a fractional source y would corrupt it) and `AFBC_DSP_OFFSET = dst.x1 | dst.y1<<16`; `TRANSFORM_OFFSET` from `vop2_afbc_transform_offset` | `V2C:1344-1349`, `V2C:439-511` |
| Block width | `block_w = 32` if the 32x8 bit is set, else 16 (RK3588 lists only 16) | `V2C:1282` |
| Header stride | `stride = pitch*8/bpp` pixels, then `ALIGN(stride, block_w)/block_w*16` bytes written to `AFBC_PIC_VIR_WIDTH`; `AFBC_TILE_NUM = ALIGN(actual_w, block_w)/block_w` | `V2C:1290-1302`, `V2C:1350-1351` |
| Stride debug | a `drm_dbg_kms` line when the stride is not 64-pixel aligned and the plane mirrors X or rotates 90/270 | `V2C:1296-1299` |
| YTR | `afbc_format |= 1<<4` when the modifier has YTR | `V2C:1287-1288` |
| SPARSE | the modifier's SPARSE bit is **not read** anywhere in the update (a grep of `V2C` for `SPARSE` finds nothing) | no match in `V2C` |
| SPLIT | `AFBC_BLOCK_SPLIT_EN = 1` when the SPLIT bit is set, else 0 | `V2C:1334-1337` |
| CBR | the CBR bit is not read in the update (no match for `CBR` in `V2C`) | no match in `V2C` |
| Gating | RK3568: `AUTO_GATING_EN = 0`; later chips including RK3588: 1 (gating disabled) | `V2C:1322-1332` |
| YUV 10 bit | with AFBC and a 10-bit YUV format the window format is forced to `VOP2_CLUSTER_YUV444_10` | `V2C:1314-1315` |
| Cluster enable | `AFBC_ENABLE = 1` on Cluster windows, `AFBC_FORMAT`, `AFBC_UV_SWAP` written | `V2C:1317-1320` |
| Non-AFBC branch | Cluster window: `AFBC_ENABLE = 0`, `TRANSFORM_OFFSET = 0`; `YRGB_VIR` from the pitch | `V2C:1355-1361` |
| Half block | `AFBC_HALF_BLOCK_EN` on every Cluster window: 1 unless the rotation includes 90 or 270 | `V2C:1275-1276`, `V2C:430-437` |
| Cluster line buffer | `CLUSTER_LB_MODE` = 2 for rotate 90/270, else 0; `CLUSTER_ENABLE = 1` | `V2C:517-529`, `V2C:1399-1403` |
| Destination clip | a destination past the mode edge is clipped in the update (debug line, no refusal) | `V2C:1214-1233` |
| Warnings | the only `WARN_ON` sites in `V2C` are `V2C:1020` (no CRTC state in the plane check), `V2C:1171` (no CRTC in the update), `V2C:1868` (vblank get), `V2C:2111`; none concerns AFBC or Cluster order | `grep WARN` on `V2C` |

So the "Cluster AFBC quirk" named on the RK3572 page (a commit-time
`DRM_WARN`, `Cluster1 should not be enabled before Cluster0`) **does not
exist in this RK3588 file**: no such string and no `DRM_WARN` appears in
`V2C` or `REG` at the tag (read from source: grep for `DRM_WARN`,
`should not be enabled`, `Cluster1` over the two files). The RK3572 quirk
belongs to the vendor kernel that board runs and is not evidence for RK3588
(inferred).

### 4.4 Rotation with AFBC

- Rotation properties are created only for windows with `supported_rotations`
  (`V2C:2298-2301`); RK3588 Cluster windows list ROTATE_90, ROTATE_270,
  REFLECT_X, REFLECT_Y (`REG:1131` and the same shape for Clusters 1-3) (read
  from source).
- Neither `vop2_plane_atomic_check` nor the update refuses a rotation with an
  AFBC buffer. The AFBC branch writes `XMIRROR`, `AFBC_ROTATE_270`,
  `AFBC_ROTATE_90` (`V2C:1352-1354`) and computes `TRANSFORM_OFFSET` per
  rotation case (`V2C:468-503`) (read from source).
- Without AFBC (linear on a Cluster) the same file simply skips those writes
  (`V2C:1355-1361`), so the source enforces no "rotation needs AFBC" rule
  either; the design page's rule is a hardware expectation, not a source check
  (read from source; consistent with `docs/rk3588-vop2-formats-source.md`).
  The 2026-11-28 board rotation results are in
  `docs/rk3588-vop2-session-rotation-2026-11-28.md` and are not repeated here.
- Rotation is not part of the first AFBC session (inferred scope: the three
  rows of §6 use rotate-0).

## 5. How many planes one CRTC may hold, and whether AFBC changes it

- `vop2_crtc_atomic_check` (`V2C:1819-1840`): runs the gamma check, counts
  every plane in the new CRTC state (`drm_atomic_crtc_state_for_each_plane`,
  `V2C:1832-1833`) and returns `-EINVAL` when `nplanes > vp->nlayers`
  (`V2C:1835-1836`). It prints no message of its own (read from source).
- `vp->nlayers = vop2_data->win_size / nvps` for each VP that has an output
  port (`V2C:2481-2487`; comment "distribute the layers equally over the used
  VPs" at `V2C:2481-2484`). `nvps` counts the VPs whose remote output node
  exists in the device tree (`V2C:2345-2377`). RK3588 has `win_size` 8
  (`REG:2574`, from `rk3588_vop_win_data`, `REG:1121`) and `nr_vps` 4
  (`REG:2569`) (read from source). With two VPs exposed on this board
  (observed 2026-12-14) `nlayers = 8/2 = 4` (inferred; the device tree was not
  read here).
- `nlayers` is set once at probe from window count and VP count. Nothing in
  the AFBC path (`rockchip_afbc`, `vop2_convert_afbc_format`,
  `vop2_plane_atomic_update`, `rockchip_fb_create`) reads or writes
  `nlayers`, and the CRTC check counts planes, not their formats or
  modifiers (read from source: `nlayers` appears only at `V2C:1835` and
  `V2C:2486` in `V2C`). So AFBC does **not** change the 4-plane limit
  (inferred from those two uses).
- Order: the helper runs every plane check first and every CRTC check after
  (read from source in `docs/rk3588-vop2-session-2026-12-14.md` §2.3, `drm_atomic_helper.c`
  at the same tag; not re-read here). A refusal at the plane stage therefore
  shows as `[PLANE:..] atomic driver check failed` and one at the CRTC stage
  as `[CRTC:81:video_port0] atomic driver check failed`; that difference is
  the log evidence for which test fired (inferred).
- Only Cluster planes can take AFBC: there are four of them, and Esmart lists
  linear only (`REG:1204-1260`) (read from source). So "five planes with AFBC"
  cannot be built with five AFBC buffers: the fifth plane is an Esmart plane
  with a linear buffer, or an Esmart plane with an AFBC buffer that the core
  refuses first (§4.1) (inferred).

## 6. Prediction table for the session

All answers are **inferred** from the rows named in the "Why" column. None is
not yet seen on the board; every cell stays *not measured* until the session. Buffers are
assumed valid per §3 (right size, header stride, offsets 0). "Accepted" means
the ioctl returns 0.

| # | Request | Predicted `TEST_ONLY` | Predicted commit | Why (source rows) | Tag |
|---|---|---|---|---|---|
| P1 | One Cluster (for example plane 33), XR24, a listed 16x16 modifier (for example YTR+SPARSE), 256x256, valid AFBC buffer | accepted | accepted by the ioctl; no kernel warning. Whether the picture is right depends on the encoded header and payload, not on the driver: wrong layout shows as a wrong picture and a log line, not an error. `drm.debug` shows `update Cluster0-win0[...] fmt[XR24_AFBC]` and, in the plane debugfs summary, `[AFBC]` | §3 steps 3-6 pass with a buffer of at least 266240 bytes; §4.1 and §4.2 have no AFBC test; §4.3 programs `HDR_PTR` at the buffer start and size from the source rectangle; no `DRM_WARN` (§4.3) | inferred |
| P1b | Same, but the buffer is a plain 256x256 dumb buffer (262144 bytes) | not reached: `ADDFB2` returns `EINVAL` | not reached | `GFB:613-618` against 266240 (§3) | inferred |
| P1c | Same, unlisted modifier (AFBC 32x8) | not reached: `ADDFB2` returns `EINVAL` | not reached | `V2C:417-422`, `DPL:928-931` (§3 step 4); the RK3572 refuses the reverse (16x16), observed there on 2026-12-14 | inferred |
| P1d | Source x or width not a multiple of 4 (for example width 250) | accepted | accepted; the programmed width is rounded down to 250-2=248; only a `drm.debug` line | `V2C:1248-1252` | inferred |
| P2 | Two Clusters (33 and 39), each with its own valid AFBC buffer, same CRTC, distinct non-overlapping destinations | accepted | accepted; no quirk warning in `dmesg` (the string of the RK3572 vendor kernel is absent from this source). Both pictures decode if both buffers are valid | §4.2 has no per-window or cross-window test; §4.3 has no Cluster ordering or shared decoder check; two planes are within `nlayers = 4` (§5) | inferred |
| P2b | Two Clusters, 45 then 51 only, or 39 without 33 | accepted | accepted | the same: no ordering rule in this source | inferred |
| P3 | Five planes on CRTC 81: Clusters 33, 39, 45, 51 with valid AFBC buffers plus Esmart 57 with a linear buffer | refused `-22`; log `[CRTC:81:video_port0] atomic driver check failed`, no `[PLANE:..]` line | refused `-22` in the check phase (nothing is applied) | all five plane checks pass, then `nplanes 5 > nlayers 4` (`V2C:1835`); AFBC is not read by that count (§5) | inferred |
| P3b | Five planes where the fifth (Esmart) carries an AFBC buffer | refused `-22`; log `[PLANE:57:Esmart0-win0] atomic driver check failed` (and a `drm_dbg_atomic` "invalid pixel format ..., modifier" line when atomic debug is on) | refused `-22` | `DAT:633-640` fails first, plane stage before CRTC stage (§4.1, §5) | inferred |
| P3c | Four planes on CRTC 81: Clusters 33, 39, 45, 51, all AFBC, valid buffers | accepted | accepted; no warning. Whether all four Clusters scan out together was not measured on linear either: the 2026-12-14 session shows only equal-zpos pairs | `nplanes 4 <= nlayers 4`; no AFBC or Cluster-count test (§4, §5) | inferred |

What would change the answers:

- If P3 is **accepted**, the board's probe-time share is not 4, so the
  device-tree or Armbian differences of §7 matter (inferred).
- If P2 prints a warning on the board, it is a different driver message than
  this source contains (the pin or an unlisted patch differs): report the exact
  line (inferred).
- If P1 is accepted but the picture is garbage, the encoder or the header
  stride is the cause first (§4.3 stride row), not the driver (inferred).
- A picture needs the log beside it: the page of the session must keep the
  `drm.debug` window and the `dmesg` before and after each commit.

## 7. Armbian patch set

`docs/rk3588-armbian-vop2-patches.md` (read 2026-11-30 at an older `main`
commit) found no patch changing `rockchip_drm_vop2.c`, `rockchip_vop2_reg.c`
or `rockchip_drm_vop2.h`. Re-checked 2026-12-14 (host UTC): `armbian/build`
`main` at `a78217a5ecaabed7948901ea28e5727c30ca7224` (committed 2026-12-14),
sparse clone of `patch/kernel/archive/rockchip64-6.18` (223 entries) (read
from source):

- `grep -i afbc` over `patch/kernel` matches one file,
  `general-hdmi-clock-fixes.patch`, only as unchanged context of the RK3399
  `rockchip_vop_reg.c` (VOP1) hunk; it is not VOP2 and does not touch AFBC
  (read from source).
- `grep` for `rockchip_drm_vop2` and `rockchip_vop2_reg` over `patch/kernel`
  matches no file (read from source).
- Patches with a `drivers/gpu/drm/rockchip` hunk in the directory:
  `rk3308-vop-output.patch`, `general-drm-rockchip-Set-dma-mask-to-64-bit.patch`,
  `rk3588-Revert-drm-rockchip-dw_hdmi_qp-remove-attach-encoder-call.patch`,
  `general-hdmi-clock-fixes.patch` (VOP1 `rockchip_vop_reg.c` and a clock file).
  None edits the VOP2 AFBC or plane-count code (read from source: file names in
  the patch headers only; the HDMI-QP revert was not read line by line).

So the stable-tag source above stands for the Armbian kernel (inferred). Not
covered: patches Armbian applies from outside this directory, the exact commit
the board image was built from, and the device tree of this board (which sets
`nvps`).

## 8. What the session must record to settle each row

(inferred; recommendations, not facts)

- Before and after every commit: `dmesg` window (the probe reads it), plus the
  `drm.debug` KMS and driver bits for `update ...AFBC` and
  `actual_w ... not 4 pixel aligned` lines; the plane debugfs summary
  showing `[AFBC]` and the buffer address and pitch.
- For refusals: the `[PLANE:..]` or `[CRTC:81:..]` line that names the stage.
- Buffer sizes printed with the ADDFB2 result so a `GFB:613-618` refusal is
  recognised without `drm.debug`.
- A KVM still next to the log for every commit; a still alone is not evidence.

## 9. Not measured and not covered

- Every row of §6: not measured (the session has not run).
- Hardware behaviour of the AFBC decoder (header alignment limits, the SPARSE
  and CBR bits it ignores in software, whether `offsets[0]` other than 0 works):
  not read; the source only passes values through (`V2C:1195`).
- The overlay and layer-select code that orders the windows on a CRTC was not
  read for this page; `docs/rk3588-vop2-window-assign-source.md` covers it.
- The device tree and the count of exposed video ports: not read here.
- Anything on the second CRTC (82): the connector is disconnected, observed 2026-12-14.
- RK3572: a different driver; its quirk and 32x8 lists are out of scope here.
