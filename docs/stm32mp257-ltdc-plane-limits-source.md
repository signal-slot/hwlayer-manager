# STM32MP257 LTDC plane atomic_check: size, position and pitch limits, read from source

Date of reading: 2026-11-29 (host time). **Nothing here is a board measurement. No board was used and no hardware claim is made.** Every row in the tables is tagged **read from source**: it says what the code read says, and nothing more. Clipping and off-screen planes are left out on purpose. They belong to the separate note [`stm32mp257-ltdc-plane-clip-source.md`](stm32mp257-ltdc-plane-clip-source.md) (item ltdc-plane-clip-source).

## Pinned source

| Item | Value | Tag |
| --- | --- | --- |
| Tree | `STMicroelectronics/linux`, tag `v6.6-stm32mp-r3.1` (annotated tag object `29611595b9dc4cdd0ac0bc34338bbec53478225d`), commit `548f960c059bc4b9165cb69895fd67551f6061ca`. Both values come from `git ls-remote --tags https://github.com/STMicroelectronics/linux.git` on 2026-11-29. The other LTDC baselines pin the same commit, for example [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) | read from source |
| Public URL | https://github.com/STMicroelectronics/linux/blob/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c | read from source |
| File read | `drivers/gpu/drm/stm/ltdc.c`, the whole file, read as plain text through a web fetch (HTTP 200, 90,367 characters) of `https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c`. The fetch gave no line numbers, so the references below use `file:function` only. A local `curl` or `git clone` was not allowed on this worker | read from source |
| Not read | `drivers/gpu/drm/stm/drv.c` and `drivers/gpu/drm/stm/ltdc.h` at the same commit. Both raw fetches returned HTTP 429. See "Not reached" | read from source |

## 1. What the plane atomic_check path checks

| Row | Rule in the code | Error | Where | Tag |
| --- | --- | --- | --- | --- |
| 1.1 | The same helper struct is used for every plane, primary and overlay: `ltdc_plane_helper_funcs` sets `.atomic_check = ltdc_plane_atomic_check`, and `ltdc_plane_create` attaches it with `drm_plane_helper_add` | n/a | `ltdc.c:ltdc_plane_helper_funcs`, `ltdc.c:ltdc_plane_create` | read from source |
| 1.2 | With no framebuffer (`!fb`, a plane being disabled), the check returns 0 and nothing else is checked | 0 | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 1.3 | The sizes compared are `src_w >> 16` and `src_h >> 16` (16.16 fixed point, so the fraction is dropped) against `crtc_w` and `crtc_h`. Nothing else in the plane state is read | n/a | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 1.4 | On a layer with a scaler (`ldev->caps.plane_scaling[plane->index]`) and a YUV format (`fb->format->is_yuv`), the source size must equal the destination size (`src_w != crtc_w \|\| src_h != crtc_h` is refused, "Scaling is not supported with yuv pixel format") | `-EINVAL` | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 1.5 | On a layer with a scaler, the source may not be larger than the destination in either direction (`src_w > crtc_w \|\| src_h > crtc_h` is refused, "Downscaling is not supported"). Upscaling passes | `-EINVAL` | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 1.6 | On a layer without a scaler, any difference between source and destination size is refused ("Scaling is not supported on layer %d") | `-EINVAL` | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 1.7 | `plane_scaling[i]` is set in `ltdc_get_caps`, for hardware versions `HWVER_40100` and `HWVER_40101` only. It is true when `LTDC_L1C1R` of layer `i` has `LXCR_C1R_SCA` (`BIT(31)`, "SCaling Ability"). Which layers have the bit is a register value at run time and is not in the source | n/a | `ltdc.c:ltdc_get_caps` | read from source |
| 1.8 | The check calls no other driver helper apart from `plane_to_ltdc`, which returns `plane->dev->dev_private`. It does not call `drm_atomic_helper_check_plane_state` | n/a | `ltdc.c:ltdc_plane_atomic_check`, `ltdc.c:plane_to_ltdc` | read from source |

## 2. Size limits (minimum and maximum, source and destination)

| Row | Limit | Error | Where | Tag |
| --- | --- | --- | --- | --- |
| 2.1 | Minimum source or destination width or height: `ltdc_plane_atomic_check` has no minimum. The only size rules are 1.4 to 1.6 | none in this function | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 2.2 | Maximum source or destination width or height: `ltdc_plane_atomic_check` has no maximum | none in this function | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 2.3 | Maximum upscale factor: no cap in the check. Upscaling passes on a scaler layer whatever the ratio (rule 1.5) | none | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 2.4 | `mode_config.min_width`, `max_width`, `min_height` and `max_height` are not set anywhere in `ltdc.c`. None of those names appears in the file, and `ltdc_load` does not touch `mode_config`. Whether `drv.c` sets them was not read (see "Not reached") | n/a | `ltdc.c` (whole file), `ltdc.c:ltdc_load` | read from source |
| 2.5 | The width of the source line is written into `LXCFBLR_CFBLL` (`GENMASK(12, 0)`, 13 bits) as `line_length = cpp[0] * width(src) + (bus_width >> 3) - 1`, through `regmap_write_bits` with that mask. A larger value is cut off by the mask and no error is returned, because `ltdc_plane_update` returns `void` | none (silent truncation) | `ltdc.c:ltdc_plane_update`; mask `LXCFBLR_CFBLL` | read from source |
| 2.6 | The source height is written into `LXCFBLNR_CFBLN` (`GENMASK(10, 0)`, 11 bits) as `line_number = height(src)`, through `regmap_write_bits` with that mask. A larger value is cut off and no error is returned | none (silent truncation) | `ltdc.c:ltdc_plane_update`; mask `LXCFBLNR_CFBLN` | read from source |
| 2.7 | `bus_width` in rule 2.5 is `8 << ((GC2R & GC2R_BW) >> 4)`, with `GC2R_BW = GENMASK(6, 4)` ("log2 of nb of bytes"), read from the hardware at run time | n/a | `ltdc.c:ltdc_get_caps` | read from source |
| 2.8 | When scaling is enabled, the scaler input size `(height(src) << 16) \| width(src)` goes to `LTDC_L1SISR` and the output size `(height(dst) << 16) \| width(dst)` goes to `LTDC_L1SOSR`, with `regmap_write` (no field mask in the call). No range check is made | none | `ltdc.c:ltdc_plane_update` | read from source |
| 2.9 | 90 and 270 degree rotation only: if `rot_mem->size < hdisplay * vdisplay * 2 * 3` the update stops with `DRM_WARN("Rotation buffer too small")`, and if `vdisplay > 1366` ("The width of the framebuffer must not exceed 1366 pixels") the update stops with no message. Both are in the update and not in atomic_check, so the commit has already been accepted and nothing is returned to userspace | none (update returns early) | `ltdc.c:ltdc_plane_update` | read from source |

## 3. Position limits

| Row | Limit | Error | Where | Tag |
| --- | --- | --- | --- | --- |
| 3.1 | `ltdc_plane_atomic_check` does not read `crtc_x` or `crtc_y` and has no position rule | none in this function | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 3.2 | The horizontal window is written as `((dst.x2 + ahbp) << 16) + (dst.x1 + 1 + ahbp)` into `LXWHPCR_WHSTPOS` (`GENMASK(11, 0)`, 12 bits) and `LXWHPCR_WHSPPOS` (`GENMASK(27, 16)`, 12 bits), through `regmap_write_bits` with those masks. `dst` is `drm_rect_init(crtc_x, crtc_y, crtc_w, crtc_h)`, and `ahbp = htotal - hsync_start - 1` (swapped with `avbp` in the ROTATE_90 branch). A larger value is cut off by the masks and no error is returned | none (silent truncation) | `ltdc.c:ltdc_plane_update`; masks `LXWHPCR_*` | read from source |
| 3.3 | The vertical window is written as `((dst.y2 + avbp) << 16) + (dst.y1 + 1 + avbp)` into `LXWVPCR_WVSTPOS` (`GENMASK(10, 0)`, 11 bits) and `LXWVPCR_WVSPPOS` (`GENMASK(26, 16)`, 11 bits), with `avbp = vtotal - vsync_start - 1`. A larger value is cut off and no error is returned | none (silent truncation) | `ltdc.c:ltdc_plane_update`; masks `LXWVPCR_*` | read from source |
| 3.4 | `src_x` and `src_y` reach the hardware only through the framebuffer address, `drm_fb_dma_get_gem_addr(fb, newstate, 0)`. There is no alignment or range check on them in the driver | none | `ltdc.c:ltdc_plane_update` | read from source |

## 4. Pitch and alignment rules

| Row | Rule | Error | Where | Tag |
| --- | --- | --- | --- | --- |
| 4.1 | `ltdc_plane_atomic_check` does not read `fb->pitches` and has no pitch or alignment rule | none in this function | `ltdc.c:ltdc_plane_atomic_check` | read from source |
| 4.2 | The pitch `fb->pitches[0]` is written into `LXCFBLR_CFBP` (`GENMASK(31, 16)`, 16 bits, "Pitch in bytes") through `regmap_write_bits`. A pitch of 65536 bytes or more is cut off by the mask and no error is returned | none (silent truncation) | `ltdc.c:ltdc_plane_update`; mask `LXCFBLR_CFBP` | read from source |
| 4.3 | With `DRM_MODE_REFLECT_Y` the pitch written is `0x10000 - fb->pitches[0]` ("negative value (signed on 16 bits)"), and the start address moves forward by `pitches[0] * (height(src) - 1)` | none | `ltdc.c:ltdc_plane_update` | read from source |
| 4.4 | With `DRM_MODE_REFLECT_X` the start address moves forward by `cpp[0] * width(src) - 1`. That address is not a multiple of `cpp[0]`, and the driver does not check its alignment | none | `ltdc.c:ltdc_plane_update` | read from source |
| 4.5 | The framebuffer address is `(u32)drm_fb_dma_get_gem_addr(...)`, written with `regmap_write` to `LTDC_L1CFBAR`. Apart from the `u32` cast, the driver applies no alignment rule | none | `ltdc.c:ltdc_plane_update` | read from source |
| 4.6 | YUV with more than one plane (`num_planes > 1`): the chroma pitch `fb->pitches[1]` (or `0x10000 - pitches[1]` with REFLECT_Y) and the line length `((cpp[1] * width(src)) >> 1) + (bus_width >> 3) - 1` are combined as `(pitch << 16) \| line_length` and written with `regmap_write` to `LTDC_L1AFBLR`. The line count `line_number >> 1` goes to `LTDC_L1AFBLNR`. No check is made, and the halving drops the low bit of an odd width or height | none | `ltdc.c:ltdc_plane_update` | read from source |
| 4.7 | 90 and 270 degree rotation: the rotation-buffer pitch is a computed value, `((vdisplay + 9) / 10) * 64`, written to `LTDC_RBPR` (`0x0088`). It is not taken from the framebuffer | none | `ltdc.c:ltdc_plane_update` | read from source |
| 4.8 | Modifiers: `ltdc_plane_create` passes `ltdc_format_modifiers` = `{ DRM_FORMAT_MOD_LINEAR, DRM_FORMAT_MOD_INVALID }` to `drmm_universal_plane_alloc`, so linear is the only layout offered | n/a | `ltdc.c:ltdc_plane_create`, `ltdc.c:ltdc_format_modifiers` | read from source |

## 5. Mode limits seen on the way (not plane checks)

| Row | Rule | Error | Where | Tag |
| --- | --- | --- | --- | --- |
| 5.1 | `ltdc_encoder_mode_valid` checks only the pixel clock: `MODE_CLOCK_HIGH` above `caps.pad_max_freq_hz`, then, for a mode that is not preferred, `MODE_CLOCK_LOW` or `MODE_CLOCK_HIGH` outside the `clock_tolerance` window. It does not check `hdisplay` or `vdisplay`. `ltdc_crtc_helper_funcs` has no `.mode_valid` | `MODE_CLOCK_*` (mode status, not an errno) | `ltdc.c:ltdc_encoder_mode_valid` | read from source |
| 5.2 | Timing fields on the 4.x tables (`ltdc_conf_regs_a1`, used by 10300, 20101, 40100 and 40101): heights and vertical sums are `GENMASK(11, 0)` and widths and horizontal sums are `GENMASK(27, 16)`, both 12 bits | n/a | `ltdc.c:ltdc_conf_regs_a1` | read from source |

## Not reached

The 50-minute time box ran out on these. The search was not widened to cover them.

- `drivers/gpu/drm/stm/drv.c` at `548f960c`: whether `drv_load` sets `mode_config.min_width`, `max_width`, `min_height` and `max_height`, and to what. That is the core's framebuffer size limit (`drm_framebuffer_init` checks and its error codes). The fetch returned HTTP 429.
- `drv.c`: the dumb-buffer allocation (`stm_gem_dma_dumb_create` or similar) and any pitch alignment it applies to buffers userspace allocates there. The fetch returned HTTP 429.
- `ltdc.h` at `548f960c`: `LTDC_MAX_LAYER` and the other constants. The fetch returned HTTP 429. The value read from another tree is in [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md).
- DRM core paths that run before the driver's check (`drm_atomic_plane_check`, `drm_framebuffer_init`, `drm_mode_addfb2` format and pitch checks) were not read for this note.
- Exact line numbers in `ltdc.c`. The fetch gave none, and they were not counted.
