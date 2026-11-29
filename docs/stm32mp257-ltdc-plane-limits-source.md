# STM32MP257 LTDC: plane size, position and pitch limits, read from source

Date of reading: 2026-11-29. **Nothing here is a board measurement and no hardware claim is made.** Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it, or a fact about code that was not read). Scope: the size, position and pitch limits that `ltdc.c` enforces or leaves to register field widths. Clipping and off-screen planes are in [`stm32mp257-ltdc-plane-clip-source.md`](stm32mp257-ltdc-plane-clip-source.md); the wider source read is [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md). Scale-factor bounds and pixel formats are covered by the scale-check and formats notes and are not repeated.

## What was read

| Item | Value | Tag |
| --- | --- | --- |
| Tree | `STMicroelectronics/linux` (<https://github.com/STMicroelectronics/linux>), branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca`, the pin of the other STM32MP257 docs | read from source |
| Fetch route | Route 1 (an existing sparse clone `linux-stm-sparse-st` in the dependency cache) held only an empty `.git`, with no checked-out files, and git commands in it were refused here. Route 2 (web-fetch) worked: `https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c`, 90,367 characters. Route 3 was not needed | read from source |
| Coverage | The whole of `ltdc.c` arrived verbatim in overlapping windows (0 to 39,864; 39,864 to 79,728; 79,000 to the end). The relay gives no line numbers, so rows cite `ltdc.c:function`, not line numbers | read from source |
| Not read | `ltdc.h`, `drv.c` (where `mode_config` limits would be set), and DRM core helpers (`drm_fb_dma_get_gem_addr`, `drm_atomic_plane_check`). Statements about them are from memory | inferred |
| Board kernel | That the board's `ltdc.c` equals this commit is inferred | inferred |

## 1. Checks in `ltdc_plane_atomic_check`

| Fact | Where | Tag |
| --- | --- | --- |
| The function has **no** minimum or maximum size check, no position check, no pitch check and no alignment check. Its only tests are on scaling (see the clip note and the scale-check note). It returns 0 at once when `fb` is NULL | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| So an over-large or mis-aligned plane is not rejected at check time by the driver; a plane too large for a register field is truncated by the masked register write at update time (section 2) | `ltdc.c:ltdc_plane_atomic_check`, `ltdc_plane_update` | inferred |

## 2. Limits at update time (`ltdc_plane_update`)

`ltdc_plane_atomic_update` itself only logs, returns early if `pm_runtime_active()` is false, and calls `ltdc_plane_update`. The registers are written there.

| Register / quantity | Limit or formula | Where | Tag |
| --- | --- | --- | --- |
| Window horizontal position (`LXWHPCR`) | Start `dst.x1 + 1 + ahbp`, stop `dst.x2 + ahbp`; field masks `LXWHPCR_WHSTPOS` = bits 11:0 and `LXWHPCR_WHSPPOS` = bits 27:16, so each is 12 bits (0 to 4095) | `ltdc.c:ltdc_plane_update`, mask `#define`s | read from source |
| Window vertical position (`LXWVPCR`) | Start `dst.y1 + 1 + avbp`, stop `dst.y2 + avbp`; masks `LXWVPCR_WVSTPOS` = bits 10:0, `LXWVPCR_WVSPPOS` = bits 26:16, so 11 bits (0 to 2047) in the generic masks. The per-version tables `ltdc_conf_regs_a0` (vertical `GENMASK(10, 0)`) and `ltdc_conf_regs_a1` (vertical `GENMASK(11, 0)`) are also present | `ltdc.c` mask `#define`s, `ltdc_conf_regs_a0/a1` | read from source |
| Which mask set an STM32MP257 LTDC uses (11 or 12 vertical bits) | Not determined: the selection by hardware version was not traced | `ltdc.c:ltdc_get_caps` | inferred |
| Back porches | `ahbp = htotal - hsync_start - 1`, `avbp = vtotal - vsync_start - 1`; swapped (`ahbp` from the vertical timing and `avbp` from the horizontal) when the plane has `DRM_MODE_ROTATE_90` | `ltdc.c:ltdc_plane_update` | read from source |
| Window start and stop are CRTC coordinates plus back porch, with no clamp to the active area in this function. A negative or beyond-mode `dst` is not clamped here | `ltdc.c:ltdc_plane_update` | inferred |
| Source and destination rectangles | Built with `drm_rect_init` from `src_x/y/w/h >> 16` and `crtc_x/y/w/h`; the source is whole pixels (fractional part dropped) | `ltdc.c:ltdc_plane_update` | read from source |
| Frame buffer address (`LXCFBAR`) | `paddr = (u32)drm_fb_dma_get_gem_addr(fb, state, 0)`; 32-bit truncation. `DRM_MODE_REFLECT_X` adds `cpp[0] * src_w - 1`; `DRM_MODE_REFLECT_Y` adds `pitches[0] * (src_h - 1)`. No alignment check on the address | `ltdc.c:ltdc_plane_update` | read from source |
| The crop offset (`src_x`, `src_y`) is added to the address inside `drm_fb_dma_get_gem_addr`, not in `ltdc.c` | DRM core helper, not read | inferred |
| Line length (`LXCFBLR_CFBLL`) | `line_length = cpp[0] * src_w + (caps.bus_width >> 3) - 1`; mask `LXCFBLR_CFBLL` = bits 12:0, so at most 8191 bytes. A line longer than that is truncated by the masked write, not rejected | `ltdc.c:ltdc_plane_update`, mask `#define` | read from source |
| Pitch (`LXCFBLR_CFBP`) | `pitch_in_bytes = fb->pitches[0]`; mask `LXCFBLR_CFBP` = bits 31:16, so at most 65535 bytes. With `DRM_MODE_REFLECT_Y` the value is `0x10000 - pitches[0]` (16-bit two's complement), so the pitch must be below 65536 and non-zero to stay meaningful | `ltdc.c:ltdc_plane_update`, mask `#define` | read from source |
| No alignment of the pitch is enforced in `ltdc.c`; the bus-width term only rounds the line length | `ltdc.c:ltdc_plane_update` | inferred |
| Line count (`LXCFBLNR_CFBLN`) | `line_number = src_h`; mask bits 10:0, so at most 2047 lines | `ltdc.c:ltdc_plane_update`, mask `#define` | read from source |
| Only the first plane of the framebuffer (`pitches[0]`, `cpp[0]`, address of plane 0) is programmed; there is no second-plane address in this function. NV12 chroma handling was not part of this read | `ltdc.c:ltdc_plane_update` | inferred |

## 3. The only hard size checks in the file

| Check | Effect | Where | Tag |
| --- | --- | --- | --- |
| With `DRM_MODE_ROTATE_90`: the rotation memory must hold at least `hdisplay * vdisplay * 2 * 3` bytes, else `DRM_WARN("Rotation buffer too small")` and return | The plane update is silently skipped (no error to user space), after the atomic check has passed | `ltdc.c:ltdc_plane_update` | read from source |
| With `DRM_MODE_ROTATE_90`: `mode->vdisplay > 1366` returns early (the comment says the framebuffer width must not exceed 1366 pixels) | Same: update skipped without an error | `ltdc.c:ltdc_plane_update` | read from source |
| Both rotation checks run in `atomic_update`, not `atomic_check`, so a commit that the driver cannot honour is accepted and the plane simply is not programmed | The engine cannot see this refusal as a commit error | `ltdc.c:ltdc_plane_atomic_check`, `ltdc_plane_update` | inferred |

## 4. Maximum framebuffer and plane size at the KMS level

| Fact | Where | Tag |
| --- | --- | --- |
| No assignment to `mode_config.min_width`, `max_width`, `min_height` or `max_height` occurs anywhere in `ltdc.c`; `ltdc_load` does not set them. Nor is there an `ltdc_drv_data` or a `max_width` constant in the file | whole of `ltdc.c` | read from source |
| The KMS framebuffer limits are probably set in `drivers/gpu/drm/stm/drv.c`; that file was not fetched, so the values are unknown | `drv.c` (not read) | inferred |
| Practical ceiling for one layer from the register fields alone: width limited by the 12-bit window position (4095) and the 13-bit line length (8191 bytes, so 2047 pixels at 4 bytes per pixel, 4095 at 2 bytes); height limited by the 11-bit line count (2047). At XRGB8888 the line-length field is the tighter limit (about 2047 pixels) | `ltdc.c` masks | inferred |

## What this means for the engine

| Point | Tag |
| --- | --- |
| The driver's atomic check is not a source of rejections for size, position or pitch. A profile that wants to avoid truncation must keep layers within the register ceilings above itself; the Stm32Ltdc profile claims in `crates/composition-drm/src/profile.rs` were not compared with these numbers in this item | inferred |
| Test on hardware (not done): a layer wider than 2047 pixels in XRGB8888, to see whether the commit is accepted and what is displayed | inferred |
