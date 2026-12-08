# SL1680 (Synaptics Astra) display stack: desk source evaluation

Written 2026-11-30. Source reading only: no board was touched, and nothing
here is a hardware claim (anything about board behaviour is **not measured**).

**Scope.** SL1680 is a candidate that SoW §5.4 does **not** list. This page
counts toward **none of M1-M3**. It makes no backend decision.

## 1. Source pins and how they were read

Tags: `read from source` (RFS, with URL and commit) or `inferred` (with
reasoning). Reads dated 2026-11-29 and 2026-11-30.

| Tree | URL | Commit |
|---|---|---|
| Vendor drivers, branch `scarthgap_6.12_v2.7.0` | https://github.com/synaptics-astra/linux_6_12-drivers-synaptics | `09447a3b7a84489e7d3b92aee5017d7b9edecd67` ("09447a3") |
| Vendor kernel + dts, same branch name | https://github.com/synaptics-astra/linux_6_12-main | `8745be9bc8b8efe8979dfe04c3a792e7f4c96657` |
| Yocto layer, branch `scarthgap_6.12_v2.7.0` | https://github.com/synaptics-astra/meta-synaptics | `a642d731b1a497bdb1bed392ee19eba51c07d892` ("Generate Astra versions") |
| Docs repo `synaptics-astra/doc`, branch `main` | https://github.com/synaptics-astra/doc | file read from `main`; commit not captured (see below) |
| Mainline | https://github.com/torvalds/linux | `4f069ab1ec243e6b60dc438772905855c60774e8` (master as seen) |

`main` of the drivers, kernel and meta repos is a README-only commit
(`6dfcc47a…`, "Added README.rst"); the content is on the version branches.

**Method and its limits (read this before relying on a line number).**
The files were read as raw text through a web-fetch helper, not from a git
clone: git clone, curl and `gh` were refused in the work environment. The
helper returns text without line numbers. Locations are therefore the
function or symbol name plus an approximate line (`~L`, about ±3 unless a
range is given); quotes were not byte-compared with a clone. Re-check any
single line against a pinned checkout before building on it. The docs
`linux/index.rst` came back verbatim only for its first ~40k of 121k
characters; the rest was a model summary and is marked as such. The docs
site `synaptics-astra.github.io` itself was not readable (access denied);
the `.rst` sources in the doc repo were read instead.

In this page `DRM/` abbreviates
`https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/`
and `MOD/` the same URL ending at `modules/`. Every RFS row below is at
commit `09447a3` unless it names another repo.

## 2. SoC mapping and upstream status

| Fact | Tag |
|---|---|
| SL1680 is the Dolphin SoC: `conf/machine/sl1680.conf` sets `MACHINEOVERRIDES =. "dolphin:"`, `UBOOT_MACHINE ?= "dolphin_suboot_defconfig"`, `SYNA_KERNEL_CONFIG_FILE ?= "dolphin_defconfig"`, `SYNA_KERNEL_DTS_FILE ?= "synaptics/dolphin-rdk.dtb"`, `PREFERRED_VERSION_linux-syna:sl1680 = "6.12.113"`. No `sl1680*` dts exists in the kernel tree. | RFS: https://github.com/synaptics-astra/meta-synaptics/blob/a642d731b1a497bdb1bed392ee19eba51c07d892/conf/machine/sl1680.conf (read from branch tip; line numbers not counted) |
| The machine config lists panel overlays `dolphin-haier-panel-overlay`, `dolphin-ws-panel-overlay`, `dolphin-ws-1080p-panel-overlay`, `dolphin-ws-10p1in-v2-panel-overlay` and CSI overlays. | RFS: same file |
| `sl1680spi.conf` and `sl1680usb.conf` exist in `conf/machine/`; their contents were not opened. | RFS (names) / not read |
| The display DRM driver is **vendor-tree only**: `MOD/drm/`, selected by `CONFIG_SYNA_DRM` (`obj-$(CONFIG_SYNA_DRM) += syna_drm.o` in `drm/Makefile`), `MODULE_LICENSE("Dual MIT/GPL")` in `drm_syna_drv.c`. Source is public. | RFS: `MOD/drm/Makefile`, `MOD/drm/drm_syna_drv.c` |
| Mainline `drivers/gpu/drm` has no `synaptics` or `berlin` directory. | RFS: https://github.com/torvalds/linux/tree/master/drivers/gpu/drm @ `4f069ab1ec243e6b60dc438772905855c60774e8` |
| Mainline `arch/arm64/boot/dts/synaptics` holds only `Makefile`, `berlin4ct-dmp.dts`, `berlin4ct-stb.dts`, `berlin4ct.dtsi`: no dolphin dts. | RFS: https://github.com/torvalds/linux/tree/master/arch/arm64/boot/dts/synaptics @ `4f069ab1ec243e6b60dc438772905855c60774e8` |
| Neither the display driver nor the SoC dts for SL1680 is upstream. | inferred from the three rows above |
| Binary-only / unread parts: the GPU kernel side (`MOD/rogue`, `MOD/rogue_ws`) and the VPP firmware interface (`MOD/avio/fw_inc/dolphin`, `MOD/avio/vpp/…`, `MOD/vpp_mem`, `MOD/msgQ`, `MOD/shm`) were **not read**. The blending, scaling and scanout are done below `MV_VPP_*` calls whose bodies were not read. Whether any of it is a prebuilt blob is **not determined**. | not read |
| `vpp_defines.h` (home of `MAX_NUM_PLANES`, `MAX_NUM_CPCBS`, `MAX_NUM_CPCB_ZORDERS`) was searched for in `MOD/vpp/include`, `MOD/avio/include`, `MOD/drm` and not found; it is likely under `MOD/avio/…` which was not browsed. The numeric values are **not read**. | RFS: `MOD/drm/syna_vpp.c` ~L22-26 comment "MAX_NUM_PLANES is defined in vpp_defines.h"; file itself not read |

## 3. Display topology

| Fact | Tag |
|---|---|
| Display block is the vendor AVIO/VPP ("video post-processing"); `dolphin.dtsi`: `avio` node `"syna,berlin-avio"` at `reg = <0xf7400000 0x200000>` with `dhub`, `aio`, `vpp` (`"syna,berlin-vpp"`) children; `vpp` node `"syna,vpp-drv"`; `drm` node `"syna,berlin-drm"` with children `"syna,drm-dsi"` and `"syna,drm-hdmi"`; `hdmi_out` `"syna,dolphin-hdmi"`; legacy fb node `"marvell,berlin-fb"`; GPU `"img,powervr"`. | RFS: https://github.com/synaptics-astra/linux_6_12-main/blob/8745be9bc8b8efe8979dfe04c3a792e7f4c96657/arch/arm64/boot/dts/synaptics/dolphin.dtsi |
| `dolphin-rdk.dts`: `model = "Synaptics Dolphin RDK"`; `&drm` sets `disp-mode = <2>`, `disp1-res-id = <61>`, `disp1-type = <0>` (HDMI), `disp2-res-id = <102>`, `disp2-type = <3>` (MIPI-DSI); DSI panel child 800x480. What `disp-mode = <2>` means in the `VPP_VOUT_*` enum was **not read**. | RFS: https://github.com/synaptics-astra/linux_6_12-main/blob/8745be9bc8b8efe8979dfe04c3a792e7f4c96657/arch/arm64/boot/dts/synaptics/dolphin-rdk.dts |
| Outputs are configured by vendor properties, not OF-graph ports. | RFS: same two files (no `ports`/`remote-endpoint` on the drm nodes) |
| Docs: "SL1680 supports an HDMI display plus a MIPI DSI. By default, the Waveshare panel is enabled as the secondary display." "Both displays can be configured to run Weston." "Mirroring of display output is not supported." Weston/Wayland is the default; Scarthgap releases do not support X11. | RFS: https://raw.githubusercontent.com/synaptics-astra/doc/main/linux/index.rst (verbatim part, `main` as of 2026-11-30) |
| Config parsing: `syna_vpp_config.c` reads DT `disp-mode`, `disp1-res-id`, `disp1-type` (valid: `VOUT_HDMI`, `VOUT_DSI`), `disp2-*`, `disp1-bitdepth`, `disp1-colorformat`, a `hdmi_tx` child, and DSI timing/commands; `display_mode` is range-checked between `VPP_VOUT_SINGLE_MODE_PRI` and `VPP_VOUT_MODE_MAX`. | RFS: `MOD/drm/syna_vpp_config.c` (function-level read) |
| **CRTC count.** `syna_modeset_createEntries` creates one CRTC per CPCB (`syna_crtc_create(dev, cpcb_id, dev_priv->plane[syna_primary_plane_id[cpcb_id]])`) but skips CPCBs above the first unless the mode is `VPP_VOUT_DUAL_MODE_PIP`. So one CRTC normally, two only in the dual-PIP mode. Which mode the shipped dts selects is not decoded (`disp-mode = <2>`), so the count on the board is **unknown**. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L225-300 (`syna_modeset_createEntries`); mode decode not read |
| `syna_primary_plane_id[MAX_NUM_CPCBS] = { PLANE_GFX1, #ifdef USE_DOLPHIN PLANE_PIP #endif }`: CRTC0 primary is GFX1; on Dolphin CRTC1 primary is PIP. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L56-61 |
| Connectors: per `vout_id`; HDMI via `syna_hdmi_connector_create` only if `hdmitx_enable`; otherwise a bridge or panel connector, with fallback `syna_dsi_connector_create`. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` (`syna_modeset_createEntries`) |
| `SYNA_CRTC_MAX_HDISPLAY 3840`, `SYNA_CRTC_MAX_PIXEL_CLOCK_KHZ 300000` (vsxxx variant); `mode_valid` rejects `hdisplay > SYNA_CRTC_MAX_HDISPLAY` and bad pixel clocks. `SYNA_WIDTH_MAX 3840`, `SYNA_HEIGHT_MAX 2160`, `SYNA_WIDTH_MIN 50`, `SYNA_HEIGHT_MIN 50` (framebuffer limits). | RFS: `MOD/drm/vsxxx/syna_drm_priv.h` ~L16-17; `MOD/drm/syna_vpp.h` ~L30-34; `MOD/drm/drm_syna_crtc.c` `syna_crtc_helper_mode_valid` ~L166-177; `MOD/drm/drm_syna_modeset.c` ~L131-161 |
| Variants: Platypus and Dolphin build `SYNA_DRM_TYPE = vsxxx`; Myna2, Myna, Klamath build `asxxx` (2033-pixel max hdisplay, GFX-only planes). Only the vsxxx variant applies to Dolphin. | RFS: `MOD/drm/Makefile`; `MOD/drm/asxxx/syna_drm_priv.h` ~L18 |
| A legacy `fb.c` platform driver (`marvell,berlin-fb`, `SYNA_FBDEV`, depends on `FB && BERLIN_VPP`) also exists. Whether it coexists with DRM at run time is **not determined**. | RFS: `video/syna/source/fb.c`, `video/syna/Kconfig` @ `09447a3` (names and Kconfig only) |
| An unrelated DesignWare DSI tree (`gpu/dsi/dw_drm_dsi.c`) and a Lontium LT9611 bridge (`drm/bridge/lontium-lt9611.c`) are in the tree; whether either is used on SL1680 is **not read**. | RFS (file names) |

## 4. DRM driver identity

All in `MOD/drm/drm_syna_drv.c` unless noted.

| Item | Value | Tag |
|---|---|---|
| `drm_driver.name` | `"synaptics"` (`#define DRIVER_NAME "synaptics"`, desc "Synaptics DRM Display Driver") | RFS: `drm_syna_drv.c` |
| `driver_features` | `DRIVER_GEM \| DRIVER_MODESET \| DRIVER_ATOMIC`; no `DRIVER_RENDER`, no `DRIVER_SYNCOBJ`, no CAP overrides | RFS: `drm_syna_drv.c` |
| Platform match | `{.compatible = "syna,berlin-drm"}`, `late_initcall(syna_init)` | RFS |
| Vendor ioctls | `SYNA_GEM_CREATE`, `SYNA_GEM_MMAP` (`DRM_AUTH \| DRM_RENDER_ALLOW`); `SYNA_GEM_CPU_PREP`, `SYNA_GEM_CPU_FINI` (`DRM_AUTH`), table ~L225-235. No fence ioctl. | RFS: `drm_syna_drv.c`, `syna_drm.h` |
| `SYNA_GEM_CPU_PREP` | Not a fence wait: `syna_gem_object_cpu_prep_ioctl` only sets a `cpu_prep` flag under `struct_mutex` and returns `-EBUSY` if already set. | RFS: `MOD/drm/drm_syna_gem.c` |
| Port variant | `MOD/drm/port/` has `dmabuf/` and `ion/` variants of `drm_syna_port.h`. Which one the 6.12 build selects was **not confirmed**; the `dmabuf` variant is the likely one because the `ion` variant uses legacy `gem_free_object`/`gem_prime_*` fields. | RFS (both variants) / inferred (selection) |
| Naming caveat | `synaptics` is generic; a profile keyed on the driver name must be confirmed at run time. | inferred |

## 5. Planes

All plane facts are for the vsxxx variant (Dolphin builds with `USE_DOLPHIN`).

| Item | Value | Tag |
|---|---|---|
| Plane factory | `syna_plane_create(dev, crtc_index, plane_id, type)` calls `drm_universal_plane_init(..., plane_supported_formats, plane_supported_formats_size[plane_id], NULL, type, plane_name[plane_id])`, ~L239-263; `drm_plane_helper_add` ~L267. | RFS: `DRM/drm_syna_plane.c` |
| Planes on Dolphin | The per-plane tables in `syna_drm_plane_priv.h` have four entries: `PLANE_MAIN`, `PLANE_PIP`, `PLANE_GFX1`, and `PLANE_GFX2` (Dolphin) or `PLANE_OVL_EL` (non-Dolphin). `syna_modeset_createEntries` loops `FIRST_PLANE`..`MAX_NUM_PLANES` creating one plane each, skipping PIP on Platypus. Numeric `MAX_NUM_PLANES` not read, so **four planes** is the count the tables imply, not a confirmed one. The vendor enum also lists `PLANE_AUX`, `PLANE_OVP_EL`, `PLANE_MAIN_EL`, `PLANE_VMX`; these are not exposed by the DRM tables read. | RFS: `MOD/drm/vsxxx/syna_drm_plane_priv.h` ~L56-97; `MOD/drm/vsxxx/syna_drm_priv.c` ~L249-260; `MOD/vpp/source/vsxxx/vpp_api_priv.c` ~L14-48 / inferred for the count |
| Plane types | `syna_modeset_getPlaneType`: `DRM_PLANE_TYPE_PRIMARY` if the plane equals `syna_primary_plane_id[cpcb_id]`, else `DRM_PLANE_TYPE_OVERLAY`. Only CPCB 0 is considered unless the mode is dual-PIP. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L205-222 |
| Cursor plane | None created: `drm_crtc_init_with_planes(..., primary_plane, NULL, ...)` passes a NULL cursor. | RFS: `DRM/drm_syna_crtc.c` ~L375-376 |
| Possible CRTCs | Common mask `1<<0`; PIP uses `(display_mode == VPP_VOUT_DUAL_MODE_PIP) ? (1<<CPCB_2) : (1<<CPCB_1)` under `USE_DOLPHIN`. The source writes `CPCB_2` for dual-PIP where CRTC index 0 is elsewhere treated as `CPCB_1`; enum values were not resolved, so the exact mask is **unresolved**. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L237-247 |
| Plane to vendor id | The DRM `plane_id` is passed straight through as the vendor plane: `MV_VPP_DisplayFrame(plane, VPP_video_format, ...)`. | RFS: `DRM/syna_vpp.c` (`syna_vpp_set_surface`) |

## 6. Pixel formats and modifiers

| Plane (Dolphin) | Formats advertised | Tag |
|---|---|---|
| `PLANE_MAIN` (type VIDEO) | NV12, NV21, UYVY, VYUY, YUYV, YVYU | RFS: `MOD/drm/vsxxx/syna_drm_plane_priv.h` ~L23-30 |
| `PLANE_PIP` (type PIP) | RGB565, BGR565, RGB888, BGR888, XRGB8888, ARGB8888, XBGR8888, ABGR8888, NV12, NV21 | RFS: same, ~L32-43 |
| `PLANE_GFX1`, `PLANE_GFX2` (type GFX) | RGB565, BGR565, RGB888, BGR888, XRGB8888, ARGB8888, XBGR8888, ABGR8888 | RFS: same, ~L45-54 |
| Selection by `SYNA_GET_PLANE_SUPPORTED_FORMAT(plane_id)` from `plane_supported_formats_type[]` | | RFS: same, ~L17-20, ~L72-86 |

| Item | Value | Tag |
|---|---|---|
| Format mapping to VPP | ARGB8888→`SRCFMT_ARGB32`/`ORDER_BGRA`; ABGR8888→`SRCFMT_ARGB32`/`ORDER_RGBA`; XRGB8888→`SRCFMT_XRGB32`/`ORDER_BGRA`; XBGR8888→`SRCFMT_XRGB32`/`ORDER_RGBA`; RGB888/BGR888→`SRCFMT_RGB888`; RGB565/BGR565→`SRCFMT_RGB565`; NV12/NV21→`SRCFMT_YUV420SP`; UYVY/VYUY/YUYV/YVYU→`SRCFMT_YUV422`. An unknown format hits `BUG_ON(1)`. | RFS: `DRM/syna_vpp.c` (`syna_vpp_set_surface`) |
| Format modifiers | **None advertised**: the `format_modifiers` argument is `NULL`; `syna_fb_create` rejects any `modifier[0] != DRM_FORMAT_MOD_NONE` with `-EINVAL` ("format modifier 0x%llx is not supported"). | RFS: `DRM/drm_syna_plane.c` ~L263; `DRM/drm_syna_modeset.c` ~L91-95 |
| Out-of-band compression/MMU | If `bm_fetch_pt(dma_buf, …)` succeeds the code uses `pt_param.phy_addr`, sets `VPP_mmu_enabled = 1`, copies `bm_meta->mtrr.mtrcfg`, and takes `m_is_compressed` from `mtrr.mtr_flags` ("bit 0 - MTR on/off, bit 1 - MMU on/off"). This is driven by Berlin dma-buf metadata, not a DRM modifier. | RFS: `DRM/syna_vpp.c` (`syna_vpp_set_surface`, `convert_mtr_info`); function-level, not line-counted |
| `fb_create` format whitelist | 14 formats at ~L63-76 (the union above); `-EINVAL` otherwise; interlaced framebuffers rejected ~L85-89. | RFS: `DRM/drm_syna_modeset.c` |
| Rotation | No DRM rotation property. Rotation is software (`rotate_display_buffer`, only when `device_rotate != 0`, loops written for 4 bytes per pixel, compiled out by `CONFIG_SYNA_DRM_DISABLE_ROTATION`). | RFS: `DRM/syna_vpp.c`; `CONFIG_` name from the helper report |
| Colour encoding/range properties | None created by the plane code. | RFS: `DRM/drm_syna_plane.c` (no `drm_plane_create_color_properties` call found) |

## 7. Scaling

| Item | Value | Tag |
|---|---|---|
| DRM-level limit | `drm_atomic_helper_check_plane_state(plane_state, crtc_new_state, 0, INT_MAX, true, true)`: min scale 0, max `INT_MAX`, `can_position` true, `can_update_disabled` true. DRM core enforces no ratio. No other src/dst size checks. | RFS: `DRM/drm_syna_plane.c` `syna_plane_helper_atomic_check` ~L64-80 |
| Where scaling is applied | `atomic_update` calls `syna_is_scaling_allowed(priv, plane_id, crtc->number)`; when it returns nonzero it fills `vpp_plane_info` (`ref_win` from `src_*`, `disp_win` from `crtc_*`) and calls `MV_VPP_UpdatePlaneInfo`. `ref_win.x`/`.y` take `src_x`/`src_y` unshifted (still 16.16) while width/height use `>> 16`. | RFS: `DRM/drm_syna_plane.c` ~L82-144 |
| Gate | `syna_is_scaling_allowed` returns 0 for a CRTC's primary plane while `modeset_enabled` is false, and 0 for PIP in `VPP_VOUT_DUAL_MODE_PIP` on Dolphin; otherwise 1. It is an on/off gate, not a ratio. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L114-129 |
| Window limits | `VPP_WIN_MIN_INPUT_WIDTH/HEIGHT 24`, `VPP_WIN_MIN_OUTPUT_WIDTH/HEIGHT 24`, `VPP_WIN_MAX_OUTPUT_X 3840`, `VPP_WIN_MAX_OUTPUT_Y 2160`; validation uses strict `>`, so the effective minimum is 25 pixels; invalid windows are silently skipped, no error returned. | RFS: `MOD/vpp/include/vpp_api.h` ~L38-43; `MOD/vpp/source/vpp_api.c` ~L62-78 (`IS_VPP_SRCWIN_VALID`, `IS_VPP_DSTWIN_VALID`) |
| `VPP_SUPPORT_SCALAR` | `1` in the vsxxx variant, `0` in asxxx; its uses were not seen. | RFS: `MOD/drm/vsxxx/syna_drm_priv.h` ~L28; `MOD/drm/asxxx/syna_drm_priv.h` ~L31 |
| Hardware ratio / line-buffer limits | **Not found** in the files read. They may be in firmware headers or `MOD/vpp/source/*` files not read. Per-plane scaler capability (which planes scale) is **not established**. | not read |

## 8. Alpha, blending and zpos

| Item | Value | Tag |
|---|---|---|
| Standard `alpha` / `pixel blend mode` / `rotation` properties | **Absent.** None of `drm_plane_create_alpha_property`, `drm_plane_create_blend_mode_property`, `drm_plane_create_zpos_property` is called in `drm_syna_plane.c`. | RFS: `DRM/drm_syna_plane.c` (no such calls); `MOD/drm/vsxxx/syna_drm_priv.c` (creates custom ones, below) |
| Custom `alpha` property | `drm_property_create_range(dev, 0, "alpha", 0, 0x1FFF)`; bit 12 is a global-alpha flag, low 12 bits the value (0xFFF opaque): `globalAlphaFlag = alpha_state & 0xF000 ? 1 : 0; alpha = alpha_state & 0xFFF`. This is **not** the core 16-bit 0..0xFFFF `alpha` semantic, so a generic planner would misdrive it. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L305-318; `DRM/drm_syna_plane.c` set handler ~L146-193 (alpha branch ~L176-183) |
| Initial alpha | `fb_attr.alpha = 0xFFF`; `globalAlphaFlag = (planeID != PLANE_GFX1 ? 0 : 1)` at init, so global alpha is on for GFX1 only. | RFS: `MOD/vpp/source/vsxxx/vpp_api_priv.c` ~L330-340 |
| Custom `mute` property | range 0..1; PIP in dual-PIP mode gets neither `alpha` nor `mute`. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L267-285 |
| Per-pixel alpha | ARGB8888/ABGR8888 map to `SRCFMT_ARGB32`; X-formats to `SRCFMT_XRGB32`. That the blender uses the alpha channel is **inferred** from the name. | RFS (mapping) / inferred |
| Premultiplied vs coverage | **Not stated** in any file read; "premult" and "blend" do not appear in `drm/*.c`, `vpp_api.c`, `vpp_api_priv.c`, `vpp_api.h`. Blending is below the `MV_VPP_*` calls (not read). | RFS (absence in listed files) / not read |
| zpos | Custom property per plane: `drm_property_create_range(dev, 0, "zpos", 0, MAX_NUM_CPCB_ZORDERS-1)`, initial `pinfo.zpos`, **mutable** (set handler ~L165-175 writes it; for PIP in dual-PIP mode under `USE_DOLPHIN` the write is ignored). Numeric upper bound not read. The vendor lists `CPCB_ZORDER_1,_2,_3,_INVALID`, which suggests three z levels on a CPCB (**inferred**). It is a driver-private property named `zpos`, not the core `zpos` created by `drm_plane_create_zpos_property`, though `normalize_zpos = true` is also set on the mode config (`drm_syna_modeset.c` ~L176). Whether the core normalisation interacts with this private property was **not determined**. | RFS: `MOD/drm/vsxxx/syna_drm_priv.c` ~L267-295; `DRM/drm_syna_plane.c`; `DRM/drm_syna_modeset.c` ~L176; `MOD/vpp/source/vsxxx/vpp_api_priv.c` ~L14-48 / inferred |
| Gamma / colour management | CRTC: `drm_mode_crtc_set_gamma_size(…, SYNA_GAMMA_LUT_SIZE)`, `drm_crtc_enable_color_mgmt(…, 0, false, SYNA_GAMMA_LUT_SIZE)`, plus a custom brightness property. | RFS: `DRM/drm_syna_crtc.c` ~L386-392 |

## 9. Atomic, fences and vblank

| Item | Value | Tag |
|---|---|---|
| Atomic | `DRIVER_ATOMIC`; `mode_config.funcs`: `.fb_create = syna_fb_create`, `.atomic_check = drm_atomic_helper_check`, `.atomic_commit = drm_atomic_helper_commit` (nonblocking-capable generic helper, no custom workqueue). CRTC funcs use `drm_atomic_helper_set_config` / `page_flip`. | RFS: `DRM/drm_syna_modeset.c` ~L108-112; `DRM/drm_syna_crtc.c` ~L347-357 |
| Commit tail | Custom `.atomic_commit_tail` = `syna_atomic_commit_tail`: `drm_atomic_helper_commit_modeset_disables`, `…_enables`, `drm_atomic_helper_commit_planes(DRM_PLANE_COMMIT_ACTIVE_ONLY)`, `…_hw_done`, `drm_atomic_helper_wait_for_vblanks`, `…_cleanup_planes`. **No** `drm_atomic_helper_wait_for_fences`. | RFS: `DRM/drm_syna_modeset.c` ~L114-129 |
| IN_FENCE_FD | The core attaches the property on atomic drivers; the driver never waits on it in the tail, and `prepare_fb` is not set in the (likely) `dmabuf` port (`SYNA_DRM_DRIVER_GEM_PLANE_INTERFACES()` expands to nothing there; the `ion` variant sets `.prepare_fb = drm_gem_fb_prepare_fb`). With the generic helpers the implicit/explicit fence is normally attached by `prepare_fb`, so **on the code read the fence is not honoured**. Which port variant builds is not confirmed, hence tagged inferred. | RFS: `MOD/drm/port/dmabuf/drm_syna_port.h` ~L22, `MOD/drm/port/ion/drm_syna_port.h` ~L20-21, `DRM/drm_syna_plane.c` ~L219-221 / inferred (consequence, variant) |
| OUT_FENCE_PTR | No `OUT_FENCE` use anywhere under `drm/`; `sync_file` and `dma_resv` do not occur in the files listed in §1's helper report. The DRM core exposes the property on atomic drivers; completion is signalled by the flip event path below (`drm_crtc_send_vblank_event`). | RFS (absence) / inferred |
| Dead fence code | `struct syna_flip_data { dma_fence_cb; crtc; wait_fence }` and a `dma_fence_put` block exist but only in the `#if !defined(SYNA_USE_ATOMIC)` legacy path. | RFS: `DRM/drm_syna_crtc.c` ~L29-33, ~L322-328 |
| Vblank source | `syna_early_load` calls `drm_vblank_init` and starts a `Vblank_Thread%d` kthread per CRTC looping `syna_vpp_wait_vsync(…)` then `syna_irq_handler(…)`, which reaches `syna_crtc_irq_handler` → `drm_handle_vblank`. It is a software thread, not a hardware IRQ handler: `syna_vpp_set_vblank_enabled` only logs and `syna_vpp_check_and_clear_vblank` is `return true;`. | RFS: `MOD/drm/drm_syna_drv.c` (`syna_early_load`); `DRM/syna_vpp.c`; `DRM/drm_syna_crtc.c` ~L406-442 |
| Vblank on/off | `drm_crtc_vblank_on` in `syna_crtc_set_enabled` ~L98, `drm_crtc_vblank_off` ~L100. `enable_vblank`/`disable_vblank` come from `SYNA_DRM_CRTC_VBLANK_INTERFACES()` (`syna_enable_vblank`, `syna_crtc_disable_vblank` in the `dmabuf` port). | RFS: `DRM/drm_syna_crtc.c`; `MOD/drm/port/dmabuf/drm_syna_port.h` ~L17-19 |
| Page-flip event | `atomic_flush` parks `crtc->state->event` in `flip_event`, sets `flip_status = DONE`; `syna_crtc_irq_handler` calls `syna_crtc_flip_complete`, which sends `drm_crtc_send_vblank_event(crtc, flip_event)` under `event_lock` (~L331). `arm_vblank_event` is never used. So the event is sent from the first vblank thread tick after the flush. Whether that tick is aligned with real scanout vblank is **not measured**. | RFS: `DRM/drm_syna_crtc.c` ~L193-244, ~L307-336, ~L418-442 |
| Disable path | `atomic_disable` sends the event immediately (`drm_crtc_send_vblank_event` ~L282). | RFS: `DRM/drm_syna_crtc.c` ~L272-286 |
| Async page flip | `mode_config.async_page_flip = async_flip_enable` (module parameter, default true, described "'faked' async flipping"), but `atomic_flush` hard-codes `flip_async = 0` (the `DRM_MODE_PAGE_FLIP_ASYNC` test is commented out). So async is advertised, not specially handled. | RFS: `DRM/drm_syna_modeset.c` ~L23-28, ~L163; `DRM/drm_syna_crtc.c` ~L229 |
| Plane update | `atomic_update` returns early if no fb, then applies windows, then `syna_plane_set_surface` → `syna_vpp_set_surface(…, src_x, src_y)` with raw 16.16 `src_x`/`src_y`. Every vendor call happens in `atomic_update`, i.e. the hardware state is set at commit time, with no vendor double-buffer sync visible here. | RFS: `DRM/drm_syna_plane.c` ~L82-144, ~L56-61 |

## 10. Framebuffer memory path

| Fact | Tag |
|---|---|
| GEM buffers come from the vendor allocator `VPP_MEM_AllocateMemory(dev_priv->mem_list, VPP_MEM_TYPE_DMA, …)` in `drm_syna_gem.c`, not the DRM CMA or shmem helpers. | RFS: `DRM/drm_syna_gem.c` (function-level) |
| `syna_gem_dumb_create`: `pitch = args->width * (ALIGN(args->bpp, 8) >> 3)`, `size = PAGE_ALIGN(pitch * args->height)`; no extra pitch alignment. | RFS: `DRM/drm_syna_gem.c` |
| PRIME import `syna_gem_prime_import_sg_table` takes `phyaddr = sg_phys(sg)` and records it only when `pageCount == 1`. A multi-page sg table gets no physical address recorded in the code read. | RFS: `DRM/drm_syna_gem.c` |
| Consequence: scanout import appears to need physically contiguous buffers. Not verified. | inferred |
| The scanout path also accepts Berlin-metadata dma-bufs with a page table (`bm_fetch_pt`) and an MMU flag; this is a second path to non-contiguous memory (**inferred** from the flag naming). | RFS: `DRM/syna_vpp.c` / inferred |
| mmap via `remap_pfn_range`; GEM funcs `.free .get_sg_table .mmap .vmap .vunmap`. | RFS: `DRM/drm_syna_gem.c` |
| CPU access: `SYNA_GEM_CPU_PREP/FINI` flags only (see §4). | RFS: `DRM/drm_syna_gem.c` |
| IOMMU: no DRM-level IOMMU use seen. The VPP MMU flag above is a vendor feature; its page-table setup was **not read**. | not read |
| Weston note in the docs summary (unverified model summary of the unread part): `export WESTON_DISABLE_GBM_MODIFIERS=true`; and removing `/etc/modprobe.d/syna_drm.conf` stops it forcing the UI resolution. | RFS (summary only, not verbatim): https://raw.githubusercontent.com/synaptics-astra/doc/main/linux/index.rst (not pinned: `main`, no `refs/tags/` ref, commit not captured; read 2026-11-30) |

## 11. Not read

`vpp_defines.h` and its constants; `MOD/avio`, `MOD/vpp_mem`, `MOD/msgQ`,
`MOD/shm`, `MOD/rogue*`; the VPP source bodies under `MOD/vpp/source/*`
beyond `vpp_api.c` and `vpp_api_priv.c` (so hardware scaler limits and the
blender are unread); `drm_syna_debugfs.c`; `bridge/`, `panel/`, encoder/HDMI
/DSI/TMDS files; the `dolphin` `VPP_VOUT_*` mode enum; `sl1680spi.conf`,
`sl1680usb.conf`; the docs `subject/` and `appnotes/` pages; the commit of
the docs repo; the unverbatim 80k characters of `linux/index.rst`.

## 12. Differences to remember (inferred)

- Vendor-only: a backend would track the vendor 6.12 kernel, not mainline.
- Private `alpha` and `zpos` properties with non-standard encodings, no
  `pixel blend mode`, no modifiers, no cursor plane, no rotation, fences
  not honoured on the code read: a generic plane planner cannot assume
  mainline property semantics, and the scenarios in
  `docs/board-scenarios.md` involving in/out fences would need a board
  check before any claim.

## 13. Questions only a board session can answer (all **not measured**)

1. Which driver name, CRTC/plane/connector counts and `disp-mode` does
   `modetest` report on the board's image; is the CRTC count 1 or 2?
2. Plane types, formats, `zpos` and `alpha` property ranges as exposed;
   are there really four planes and which can scale?
3. Hardware scaling ratios and line-buffer limits per plane.
4. Is alpha premultiplied or coverage; does the global-alpha flag combine
   with per-pixel alpha?
5. Does an atomic commit with IN_FENCE_FD wait, and does OUT_FENCE signal at
   real scanout? Is the page-flip event aligned with real vblank, given the
   software vblank thread?
6. Do non-contiguous dma-bufs scan out, fail, or go through the MMU path?
7. Does the legacy fb driver coexist with DRM, and which owns HDMI?
8. Which port variant (`dmabuf` or `ion`) builds, and which kernel branch
   the board image runs.
