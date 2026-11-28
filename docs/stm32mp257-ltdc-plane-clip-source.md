# STM32MP257 LTDC: plane clipping and off-screen planes, read from source

Date of reading: 2026-11-29. **Nothing here is a board measurement and no hardware claim is made.** Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it, or a fact about code that was not read). Scope: how `ltdc.c` treats a plane that is partly or fully outside the CRTC, and negative positions. Size, position-limit and pitch checks are out of scope; the item `ltdc-plane-limits-source` covers them.

## What was read

| Item | Value | Tag |
| --- | --- | --- |
| Tree | `STMicroelectronics/linux` (ST's public tree, <https://github.com/STMicroelectronics/linux>), branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca`, the commit the other STM32MP257 baselines pin (for example [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md)). Fetched as `https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c` | read from source |
| File | `drivers/gpu/drm/stm/ltdc.c`, 90,367 characters. The text was obtained through a web-fetch relay in two windows (characters 0 to 39,864 and 39,000 to 78,864), not with a local `curl` (refused here), so **no line numbers are available**: rows below cite `file:function`, not `file:line`. The plane code (`ltdc_plane_atomic_check` to `ltdc_plane_create`) lies wholly inside the second window and was read verbatim | read from source |
| Not read verbatim | Characters 78,864 to the end (`ltdc_get_caps`, `ltdc_load`, suspend/resume, clocks) arrived only as a relay summary. So "no call to X anywhere in the file" is stated below only for the 0 to 78,864 range | inferred (for the tail) |
| DRM core | `drm_atomic_helper_check_plane_state`, `drm_atomic_plane_check` and `drm_atomic_helper_commit_planes` were **not** fetched or read. Every statement about the core below is from memory of mainline and is tagged inferred | inferred |
| Board kernel | That the board's `ltdc.c` equals this commit is inferred, as in [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) | inferred |

## 1. Does the driver clip?

| Fact | Where | Tag |
| --- | --- | --- |
| `ltdc_plane_atomic_check` does **not** call `drm_atomic_helper_check_plane_state`. So there are no `can_position`, `can_update_disabled`, `min_scale` or `max_scale` arguments to report: the helper is not used by this check. The function returns 0 immediately when `new_plane_state->fb` is NULL | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| The text of `drm_atomic_helper_check_plane_state`, `clip` and `visible` does not occur anywhere in 0 to 78,864 characters of the file, including the first window (CRTC, bridge and probe code) and all plane functions | `ltdc.c` (whole range read) | read from source |
| The only checks in `ltdc_plane_atomic_check` are on scaling: `src_w`, `src_h` (the 16.16 values shifted right by 16) against `crtc_w`, `crtc_h`. It looks at no `crtc_x`, `crtc_y`, `src_x`, `src_y`, and not at the CRTC mode | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| If `caps.plane_scaling[plane->index]` is set: a YUV format with `src != crtc` size returns `-EINVAL` ("Scaling is not supported with yuv pixel format"); `src_w > crtc_w` or `src_h > crtc_h` returns `-EINVAL` ("Downscaling is not supported"); upscaling of RGB passes | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| If the plane has no scaler: any `src_w != crtc_w` or `src_h != crtc_h` returns `-EINVAL` ("Scaling is not supported on layer %d") | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| The scaling comparison uses the full `crtc_w` and `crtc_h`, not a clipped rectangle. A plane placed partly off-screen with a full-size destination therefore passes the check when its source and destination sizes match | `ltdc.c:ltdc_plane_atomic_check` | inferred |
| The plane funcs use `drm_atomic_helper_update_plane` and `drm_atomic_helper_disable_plane` (legacy `SetPlane` path through the atomic helpers); the helper funcs register `atomic_check`, `atomic_update`, `atomic_disable`, `atomic_enable` | `ltdc.c:ltdc_plane_funcs`, `ltdc_plane_helper_funcs` | read from source |
| `drm_atomic_helper_update_plane` itself runs the core check path; whether that path clips (it does not call `drm_atomic_helper_check_plane_state` for drivers that do not) was not read | DRM core | inferred |

## 2. Planes partly or fully outside the CRTC

| Fact | Where | Tag |
| --- | --- | --- |
| The update path converts the state into two rectangles with `drm_rect_init`: `src` from `src_x >> 16`, `src_y >> 16`, `src_w >> 16`, `src_h >> 16`, and `dst` from `crtc_x`, `crtc_y`, `crtc_w`, `crtc_h`. No `drm_rect_intersect`, `drm_rect_clip_scaled` or comparison with the mode size appears. `dst` and `src` go to the registers unmodified | `ltdc.c:ltdc_plane_update` | read from source |
| Horizontal window: `LTDC_L1WHPCR` gets `((dst.x2 + ahbp) << 16) + (dst.x1 + 1 + ahbp)`; vertical window: `LTDC_L1WVPCR` gets `((dst.y2 + avbp) << 16) + (dst.y1 + 1 + avbp)`, both written with `regmap_write_bits` under the `LXWHPCR_WHSTPOS | LXWHPCR_WHSPPOS` and `LXWVPCR_WVSTPOS | LXWVPCR_WVSPPOS` masks. `ahbp` and `avbp` are the back-porch-derived offsets of `adjusted_mode`. The whole destination rectangle, including any part beyond the active area, is the window | `ltdc.c:ltdc_plane_update` | read from source |
| The framebuffer source is not offset by `src_x`/`src_y`. The base address is `drm_fb_dma_get_gem_addr(fb, newstate, 0)` (whether that helper adds the `src_x`/`src_y` offset is core code, not read: inferred); the line length is `cpp[0] * width(src)` plus the bus-width rounding; the line count is `height(src)`. So a plane is always fetched as a full `src` rectangle | `ltdc.c:ltdc_plane_update` | read from source |
| Nothing in `ltdc_plane_update` compares `dst` with the active area, so the driver neither refuses nor hides a plane that extends beyond the CRTC. What the LTDC hardware does with a window beyond the active area (clips at the display edge, or misbehaves) is a property of the register definitions, which this file does not give | `ltdc.c:ltdc_plane_update` (absence) | inferred |
| Fully off-screen plane (for example `crtc_x >= hdisplay`): the driver code has no branch for it. The same register writes happen with a window whose start lies beyond the active width. Whether the hardware shows nothing is not stated by the source | `ltdc.c:ltdc_plane_update` (absence) | inferred |
| Making a plane invisible is done only by `ltdc_plane_atomic_disable`: it clears `plane_enabled`, clears `LTDC_L1CR` under `LXCR_MASK`, writes `LTDC_L1CACR` `CONSTA` to 0 ("hide any related background color"), and triggers the shadow reload (`LXRCR_VBR`) when `plane_reg_shadow` is set. It is entered only on the core's disabling decision, not on a geometry test in the driver | `ltdc.c:ltdc_plane_atomic_disable` | read from source |
| `ltdc_plane_update` returns early (nothing written) when `newstate->crtc` or `fb` is NULL | `ltdc.c:ltdc_plane_update` | read from source |
| The core calls `atomic_disable` when a plane goes from enabled to a state with no CRTC (disabling), and `atomic_update` otherwise; there is no `visible` test in this driver, so a plane that is not visible is not disabled by it. That the core's disabling decision ignores `visible` for drivers without `check_plane_state` was not read | DRM core | inferred |

## 3. Negative positions

| Fact | Where | Tag |
| --- | --- | --- |
| `crtc_x` and `crtc_y` flow into `drm_rect_init(&dst, newstate->crtc_x, newstate->crtc_y, ...)` without a sign test. There is no `if (crtc_x < 0)` anywhere in the plane functions | `ltdc.c:ltdc_plane_update` | read from source |
| The window values are computed in `u32` (`val`): `dst.x1 + 1 + ahbp` with a negative `dst.x1` larger in magnitude than `1 + ahbp` wraps to a large unsigned number, which is then cut by the field mask. The width of the mask fields (`LXWHPCR_WHSTPOS`, `LXWHPCR_WHSPPOS`, `LXWVPCR_*`) is defined in the first window of the file and was not extracted here, so the resulting register value is not derived | `ltdc.c:ltdc_plane_update` | inferred |
| The core refuses some negative placements by itself: with a negative `crtc_x` and `crtc_x + crtc_w` still positive the core's generic checks pass (they test integer overflow of `crtc_x + crtc_w`, and the source against the framebuffer size, not the CRTC area). Not read | DRM core | inferred |
| `src_x >> 16` and `src_y >> 16` are used by `drm_rect_init`, and the framebuffer address goes through `drm_fb_dma_get_gem_addr`; the driver computes no source offset from clipping, since it clips nothing | `ltdc.c:ltdc_plane_update` | read from source |

## 4. What the engine's placement logic must expect (inferred)

All rows in this section are **inferred**; none rests on a board run or on the core text.

- The driver offers no clipping: a destination rectangle goes to the layer window as given. A placement that must be clipped (a layer dragged past an edge, a negative position) has to be clipped by the caller, with the source rectangle cropped to match, so that `src` and `crtc` sizes stay equal. Otherwise the scaling check in `ltdc_plane_atomic_check` returns `-EINVAL` on a plane without a scaler, or passes only as an upscale on plane 34.
- Do not rely on the kernel to turn a fully off-screen plane into a hidden one. If a layer is wholly outside the output, the safe form is to leave the plane out of the atomic request (so the core disables it: `FB_ID` 0 and `CRTC_ID` 0), not to ask for a window beyond the active area.
- A negative `crtc_x` or `crtc_y` is accepted by the check and is not sign-guarded where it reaches the registers. Treat negative positions as unsupported on this driver until a board run shows otherwise, and clip them in the engine.
- A cropped source (a `src_x`/`src_y` offset) is carried only through the framebuffer base address of `drm_fb_dma_get_gem_addr`; the line length and line count follow the `src` size. Cropping at the left or top edge therefore moves the fetch address, and the engine must keep the cropped width a whole-pixel size that the plane's bus-width rounding accepts. That rounding and the alignment rules belong to `ltdc-plane-limits-source`.
- For comparison, the fake-backend test `crates/composition-fake/tests/stm32mp257_clipping.rs` is being written by another item and is not on this branch; it was not read. Any claim that the fake backend matches the rows above is therefore not made here.
- A board run is needed for every row tagged inferred about hardware behaviour (a window beyond the active area, a negative start). This file is no evidence for them.

## Not reached

- Line numbers of every `ltdc.c` row (the file was not available as a local copy).
- The text of the register field masks (`LXWHPCR_*`, `LXWVPCR_*`), which decide what a negative or beyond-the-edge window becomes in the registers.
- Characters 78,864 to the end of `ltdc.c`, read verbatim.
- The DRM core: `drm_atomic_plane_check`, `drm_atomic_helper_check_plane_state`, `drm_atomic_helper_commit_planes` and `drm_atomic_plane_disabling`, at v6.6 or at the ST commit.
- The same code in mainline Linux, for a difference from the ST tree (another item compares them).
