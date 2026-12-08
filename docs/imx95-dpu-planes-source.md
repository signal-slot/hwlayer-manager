# i.MX95 display driver planes in NXP linux-imx: source read

Date: 2026-11-29. Source read of the plane code of the i.MX95 display driver (`dpu95`) at NXP `linux-imx` tag `lf-6.6.52-2.2.2`, compared row by row with `DriverProfile::Imx95Dpu`. **Nothing here is observed on a board.** Behaviour on the board image is **not measured**; the board's kernel is a Toradex tree, so applying this read to it is **inferred**.

Tag used for claims: `read from source (2026-11-29, linux-imx lf-6.6.52-2.2.2 5a0a5e71d2bd)`, abbreviated **src** below. `P` = `drivers/gpu/drm/imx/dpu95/`. Line numbers are those of the files at the tag.

The read was partial: the plane, fetch-unit-capability and plane-init code were read. The scaler/blend allocation functions beyond the lines cited, and the silicon-revision effect on the board's SoC, were not read in depth (marked **not read** where they matter). A first attempt on 2026-11-29 had the clone refused; the clone was then allowed and made.

## 1. Pinned tag

| Item | Value | Tag |
| --- | --- | --- |
| Repository | <https://github.com/nxp-imx/linux-imx> | n/a |
| Tag | `lf-6.6.52-2.2.2`, annotated tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943` | observed (`git ls-remote`, 2026-11-29) |
| Commit | `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`; `git clone --depth 1 --branch lf-6.6.52-2.2.2` checked out exactly this commit (git printed it as the detached HEAD) | observed (2026-11-29) |
| Why this tag | The BSP kernel is `6.6-2.2.x` ([toradex-weston-recipe-source.md](toradex-weston-recipe-source.md), [imx95-board.md](imx95-board.md)); this is the newest `lf-6.6.*` tag in `git ls-remote`. The board kernel is a Toradex tree (`linux-toradex` 6.6.157, see [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)), so the match is | inferred |
| Driver path | `drivers/gpu/drm/imx/dpu95/`, built by `CONFIG_DRM_IMX95_DPU` (`drivers/gpu/drm/imx/Makefile:19`, `Kconfig:112`) | src |
| Compatible string | `nxp,imx95-dpu` (`P`dpu95-drv.c:221) | src |

## 2. What the driver registers (src)

| Fact | Where | Tag |
| --- | --- | --- |
| 2 CRTCs, 2 primary planes (one per CRTC), 5 overlay planes, 6 hardware planes: `DPU95_CRTCS 2`, `DPU95_PRIMARYS = DPU95_CRTCS`, `DPU95_OVERLAYS 5`, `DPU95_HW_PLANES 6` | `P`dpu95-drv.h:17-21 | src |
| Overlays are created for both CRTCs (`possible_crtcs = dpu_drm->crtc_mask`); primaries are created with `possible_crtcs = 0` and tied to their CRTC at CRTC init. One CRTC therefore sees its primary plus 5 overlays = 6 planes (the primary tie is **inferred** from DRM core behaviour) | `P`dpu95-kms.c:611-622 (`dpu95_kms_init`, overlay loop); `P`dpu95-crtc.c:679 | src (primary mask inferred) |
| No cursor plane: `DRM_PLANE_TYPE_CURSOR` and "cursor" do not occur in `dpu95-plane.c`, `-kms.c`, `-crtc.c` (grep, empty) | those files | src |
| 13 formats, one list for every plane: ARGB8888, XRGB8888, ABGR8888, XBGR8888, RGBA8888, RGBX8888, BGRA8888, BGRX8888, RGB565, YUYV, UYVY, NV12, NV21 | `P`dpu95-plane.c:29-44; `dpu95_plane_initialize` :602-606 | src |
| Modifiers: linear only (`format_mod_supported` returns `modifier == DRM_FORMAT_MOD_LINEAR`); the modifier list passed to `drm_universal_plane_init` is NULL | `P`dpu95-plane.c:107-112, 121, 602-606 (`dpu95_plane_initialize`) | src |
| zpos: mutable, range `0..DPU95_HW_PLANES-1` = 0..5; defaults primary 0, overlay 1 | `dpu95_plane_initialize` :612-616; `dpu95_plane_get_default_zpos` :46-54 | src |
| Plane alpha property created | `dpu95_plane_initialize` :618 | src |
| Blend modes: None, Pre-multiplied, Coverage | `dpu95_plane_initialize` :622-625 | src |
| Color encoding BT601/BT709 (default BT709), range limited/full (default limited) | `dpu95_plane_initialize` :629-635 | src |
| Scaling filter property: default, nearest-neighbour | `dpu95_plane_initialize` :639-641 | src |
| No rotation property: `rotation` does not occur in the three files (grep, empty) | `dpu95-plane.c`, `-kms.c`, `-crtc.c` | src |
| Hardware resources shared by the plane group: `fl[2]`, `fy[4]`, `lb[6]` | `P`dpu95.h:739-743 (`struct dpu95_plane_res`) | src |
| FetchYUV capabilities: FETCHECO, HSCALER, VSCALER4, VSCALER9, PACKED_YUV422; without VSCALER4 when `use_vs4` is false | `P`dpu95-fetchyuv.c:16-25, 236-237 | src |
| `use_vs4` is false only when `soc_device_match` finds i.MX95 revision 1.0 or 1.1 ("VScaler4 is disabled for i.MX95 rev1.x SoC") | `P`dpu95-core.c:35-37, 1084-1087 | src |
| FetchLayer: `cap_mask` is not assigned in `dpu95-fetchlayer.c` (grep for `cap_mask`, empty), so it stays at its allocation default; that this default is 0 (allocation zeroed) is **inferred**, not read | `P`dpu95-fetchlayer.c | src (zero: inferred) |
| Layer-to-fetch-unit rule: needs FETCHECO if `num_planes > 1`; HSCALER if `src_w != dst_w`; VSCALER4 if `src_h != dst_h`; PACKED_YUV422 for packed 4:2:2. A unit qualifies only if `(cap_mask & unit caps) == cap_mask`; none found gives `-EINVAL` | `P`dpu95-kms.c:178-183, 201-209, 223-224, 248-253 | src |
| Scaling: `min_scale = FRAC_16_16(1, 2048)`, `max_scale = DRM_PLANE_NO_SCALING`, `can_position = true`, `can_update_disabled = false` (so upscale up to 2048x, no downscale, by the meaning of these arguments in DRM core: **inferred**) | `P`dpu95-plane.c:364-367 (`dpu95_plane_atomic_check`) | src (meaning inferred) |
| Source size: if `src_w == dst_w \|\| src_h == dst_h` ("without scaling") each of src width/height must be at most 8192; otherwise at most 2048. Pitch at most `0x10000` | `P`dpu95-plane.c:25-27, 178-204 (`dpu95_plane_check_max_source_resolution`) | src |
| Off-screen destinations refused (`dst.x1 < 0`, `dst.y1 < 0`, `dst.x2 > hdisplay`, `dst.y2 > vdisplay`) | `P`dpu95-plane.c:155-166 (`dpu95_plane_check_no_off_screen`) | src |
| Interlaced framebuffers refused | `P`dpu95-plane.c:168-176 | src |
| CRTC mode limits: `mode_config` max 8192x8192; `MODE_CLOCK_HIGH` returned in `dpu95-crtc.c` | `P`dpu95-kms.c:594-595; `P`dpu95-crtc.c:150 | src (threshold value not read here) |

## 3. Comparison with `DriverProfile::Imx95Dpu`

`profile.rs` values were read on 2026-11-29 from `crates/composition-drm/src/profile.rs` (doc comment of `Imx95Dpu` and the `apply` arm) and are restated in `crates/composition-ffi/tests/advise_profiles.rs` (`imx95()`), which agrees with them. Neither was edited.

| constraint | profile.rs value | driver source value (linux-imx `lf-6.6.52-2.2.2`) | agree / differ / not found |
| --- | --- | --- | --- |
| Planes per output | six (primary + five overlays), all alike | 1 primary + 5 overlays visible to one CRTC; all created by the same `dpu95_plane_initialize` (primary tie to its CRTC inferred) | agree |
| Cursor plane | exempt from scaling and `max_source`; board has none | no cursor plane registered | agree |
| Shared pool of six | group `ANY`, capacity 6 over all planes | `lb[6]`, `fy[4]`, `fl[2]` shared by the group, `DPU95_HW_PLANES 6` (shared by both CRTCs: the group struct is `dpu95_plane_grp`, `P`dpu95.h:745-747 comment) | agree |
| YCbCr or scaled layer needs a FetchYUV unit | group `SCALED ∪ YUV`, capacity 4 | `fy[4]` carry HSCALER/VSCALER/FETCHECO/PACKED_YUV422; FetchLayer `cap_mask` never assigned (zero inferred) | agree (FetchLayer zero inferred) |
| Horizontal scaler | group `SCALED_H`, capacity 1 | HSCALER is a fetch-unit capability and `hs_used` is tracked per group (`P`dpu95-kms.c:194-195). One display-side HScaler: `hs_ids[] = {4, 9}` with types `{DPU95_DISP, DPU95_BLIT}` (`P`dpu95-core.c:217-218`), so id 4 is the only DISP unit. The group holds a single `hs` and a single `hs_used` flag (`P`dpu95.h:753-757`), bound to HScaler id 4 (`P`dpu95-crtc.c:673); a second user gets `-EINVAL` (`P`dpu95-kms.c:78-82, 97) | agree: capacity 1, read from source (2026-11-30); that id 9 is not usable by display planes is inferred from its BLIT type |
| Vertical scaler | group `SCALED_V`, capacity 1, revision 2.0 assumed | VSCALER4 gated by `use_vs4`, false on rev 1.0/1.1 (`dpu95-core.c:35-37, 1084-1087`); `vs_used` per group (`dpu95-kms.c:196-197`). One display-side VScaler: `vs_ids[] = {4, 9}`, types `{DPU95_DISP, DPU95_BLIT}` (`P`dpu95-core.c:255-256`); the rev 1.x table keeps only id 9, BLIT (`P`dpu95-core.c:271-272`), and the group's `vs` is fetched only when `use_vs4` (`P`dpu95-crtc.c:674-675`). A single `vs`/`vs_used` per group (`P`dpu95.h:753-757`); a second user gets `-EINVAL` (`P`dpu95-kms.c:111-115, 130) | agree: capacity 1 and the rev 1.x rule, read from source (2026-11-30) |
| Upscale limit | `2048 << 16` | `min_scale = 1/2048` | agree |
| Downscale limit | `1 << 16` (none) | `max_scale = DRM_PLANE_NO_SCALING` | agree |
| `max_source` | 8192x8192 on every non-cursor plane | 8192 per axis when `src_w == dst_w \|\| src_h == dst_h`; 2048 per axis otherwise | agree for the unscaled case; profile.rs says the 2048 scaled limit is not modelled, and the source confirms it exists |
| Scaling on planes | every non-cursor plane | one `atomic_check` and one limit set for all planes; unit availability, not plane identity, decides | agree |
| Off-screen destinations | not modelled | refused with `-EINVAL` | agree (profile.rs lists it as not modelled) |
| Even source coordinates for subsampled formats | not modelled | `dpu95_plane_check_source_alignment()` (`P`dpu95-plane.c:206-235), called from `atomic_check` at :385-387: if the format's `hsub == 2` the source width (`src_w`, integer part of the 16.16 rect) and the source x offset must both be even (:213-221), else `-EINVAL`; if `vsub == 2` the source height and the source y offset must both be even (:222-231). The test is the format's subsampling factor, not a format list. Of the 13 formats, YUYV/UYVY (4:2:2, `hsub` 2) and NV12/NV21 (4:2:0, `hsub` and `vsub` 2) are subject to it (`hsub`/`vsub` read from source (2026-12-08, linux-imx lf-6.6.52-2.2.2 5a0a5e71d2bd): `P`drivers/gpu/drm/drm_fourcc.c, `drm_format_info` table: YUYV :248 and UYVY :250 are `hsub = 2, vsub = 1`; NV12 :242 and NV21 :243 are `hsub = 2, vsub = 2`; the other nine formats of the plane list are `hsub = 1, vsub = 1` (RGB565 :191, XRGB8888 :199, XBGR8888 :200, RGBX8888 :201, BGRX8888 :202, ARGB8888 :213, ABGR8888 :214, RGBA8888 :215, BGRA8888 :216), so the source-height test never applies to YUYV/UYVY and no RGB format is subject to either test; the fourcc codes are defined in `include/uapi/drm/drm_fourcc.h` (YUYV :238, UYVY :240, NV12 :314 with comment "2x2 subsampled", NV21 :315); the plane list is `dpu95-plane.c:29-44`). Only the integer part is tested (`>> 16`); fractional source coordinates are not examined by this function | read from source (2026-12-03, linux-imx lf-6.6.52-2.2.2 5a0a5e71d2bd): the rule is as stated; profile.rs lists it as not modelled, so a gap in the profile (a frame with an odd source width/x/height/y on a subsampled format passes the planner and is refused by `TEST_ONLY`), not a disagreement |
| Bottom plane forced opaque | not modelled | `dpu95_lb_blendcontrol()`: when `zpos == 0` the primary blend function is ZERO, the secondary is CONST_ALPHA and `alpha` is overwritten with `DRM_BLEND_ALPHA_OPAQUE`, so that plane's alpha and blend mode are ignored (`P`dpu95-layerblend.c:219-227); it is called with `normalized_zpos` (`P`dpu95-plane.c:572-573) | read from source (2026-11-30): the lowest plane is forced opaque; profile.rs lists it as not modelled, so this is a gap in the profile, not a disagreement |
| BT.709 full range on YCbCr | not modelled | `dpu95_plane_check_no_bt709_full_range()` (`P`dpu95-plane.c:238-249`), called at :389: if the framebuffer format `is_yuv` and `color_encoding == DRM_COLOR_YCBCR_BT709` and `color_range == DRM_COLOR_YCBCR_FULL_RANGE`, the plane check returns `-EINVAL` ("no BT709 full range support"). The properties accept both values (:630-635) with defaults BT709 / limited (:73-74, :634-635), so BT.709 full is accepted by the property and refused at check time; BT.601 full and BT.709 limited pass this check. RGB formats are not affected (`is_yuv` false) | read from source (2026-12-03, linux-imx lf-6.6.52-2.2.2 5a0a5e71d2bd): the rule is as stated; profile.rs lists it as not modelled, so a gap in the profile (the planner does not see colour encoding/range), not a disagreement |
| Formats, modifiers, zpos, alpha, blend modes, rotation | not set (left as KMS reports) | 13 formats, linear only, zpos 0..5, alpha, three blend modes, no rotation | agree (profile.rs adds no claim; source states the values above) |

**Differences found: none.** The even-source-coordinate and BT.709-full-range rows were filled on 2026-12-03 from `dpu95-plane.c` (see the rows above); both are gaps that `DriverProfile::Imx95Dpu` (`crates/composition-drm/src/profile.rs:65-67`, listed there as not modelled) leaves to `TEST_ONLY`, not disagreements. Update 2026-11-30: the scaler-count rows and the bottom-plane row were filled from `dpu95-core.c`, `dpu95.h`, `dpu95-crtc.c`, `dpu95-kms.c` and `dpu95-layerblend.c` at the same tag.

## 4. What is not known

- Scaler counts (one horizontal, one vertical) were not read from `dpu95-core.c` or the group setup; bottom-plane opacity (`dpu95-layerblend.c`), were not read at the time. Update 2026-12-03: subsampled-format alignment and the BT.709-full restriction were read (above). Update 2026-12-08: the `hsub`/`vsub` values of the 13 formats were read from `drm_fourcc.c` (above). Still **not read**: the address/pitch alignment rules of `dpu95_plane_check_fb_plane_1/_2` (seen at :251-330 only in passing, not tabulated), and whether these checks differ in the Toradex 6.6.157 tree.
- Whether the NXP tag and the Toradex 6.6.157 tree differ in these files: not diffed. The earlier read of the Toradex tree ([imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md), 2026-11-28) reports the same plane count, formats, linear-only modifiers, zpos 0..5, scaling and source limits as this read; that is a comparison of two reports, not a diff of the trees.
- Behaviour on the board image: **not measured**. That the board's driver matches this tag is **inferred**.
- Clone location: the machine's dependency cache (outside this repository).
