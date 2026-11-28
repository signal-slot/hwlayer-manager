# STM32MP257 LTDC: framebuffer modifiers and IN_FORMATS, one pinned file (short)

Date: 2026-11-29. Source only; nothing here is a board measurement.

**Pinned file:** `drivers/gpu/drm/stm/ltdc.c` (2943 lines) of `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca`, the commit already cited by [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md), [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) and [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md). Fetched with `curl` on 2026-11-29 (line count matches). All `ltdc.c:N` below are lines of that file. No other file was read; that the board's 6.6.129 kernel has the same `ltdc.c` is inferred, as in the diff doc.

## The four questions

| # | Question | Answer | Where | Tag |
| --- | --- | --- | --- | --- |
| 1a | Modifier list | One static array holds `DRM_FORMAT_MOD_LINEAR` and the `DRM_FORMAT_MOD_INVALID` terminator: LINEAR only | `ltdc.c:517-520` | read from source |
| 1b | Which plane types pass it | `ltdc_plane_create` (all planes) sets `modifiers = ltdc_format_modifiers` once, with no branch on `type`, and passes it to `drmm_universal_plane_alloc` (the managed wrapper of `drm_universal_plane_init`). Primary, overlay and any other type get the same list | `ltdc.c:2156`, `2209-2211` | read from source |
| 1c | Wrapper rather than the literal `drm_universal_plane_init` | The driver calls `drmm_universal_plane_alloc`, not `drm_universal_plane_init` | `ltdc.c:2209` | read from source |
| 2 | `format_mod_supported` | Not implemented. `ltdc_plane_funcs` has `update_plane`, `disable_plane`, `reset`, `atomic_duplicate_state`, `atomic_destroy_state`, `atomic_print_state` and no `.format_mod_supported`; the string `format_mod` occurs nowhere in the file | `ltdc.c:2129-2136` | read from source |
| 2b | What the core then accepts | With no hook, the DRM core accepts a modifier only if it is in the plane's list from 1a, so LINEAR only. That is core behaviour, not in this file | n/a | inferred |
| 3a | IN_FORMATS blob | The file never creates a property or blob itself (no `IN_FORMATS` in it). The formats array and the modifier array are both passed at plane alloc | `ltdc.c:2209-2211` | read from source |
| 3b | Does it follow from (1) | Yes: the core builds IN_FORMATS from the formats and modifiers handed to the alloc call, so each plane's blob lists LINEAR only, with the formats built per plane at `2161-2207` (per-layer: `non_alpha_only_l1` drops XRGB-like formats on non-primary planes, YCbCr formats are added depending on `LXCR_C1R_YIA`/`YSPA`/`YFPA` and on the MP25 layer index) | `ltdc.c:2161-2207` | read from source (formats); inferred (blob contents from core behaviour) |
| 4a | Helpers for fb address | `drm_fb_dma_get_gem_addr(fb, state, plane)` for the scan-out address of plane 0, 1 and 2 (planar and semi-planar YUV swap planes 1 and 2 for some formats) | `ltdc.c:1845`, `1878`, `1890-1891`, `1908-1909` | read from source |
| 4b | Headers | `drm_fb_dma_helper.h`, `drm_gem_atomic_helper.h`, `drm_gem_dma_helper.h` are included | `ltdc.c:33`, `36-37` | read from source |
| 4c | Plane helper hooks | `ltdc_plane_helper_funcs` sets `atomic_check`, `atomic_update`, `atomic_disable`, `atomic_enable`; there is no `prepare_fb`, so no implicit-fence helper is hooked in this file | `ltdc.c:2138-2143` | read from source |
| 4d | Framebuffer creation (`fb_create`) and the GEM driver | Not in this file (no `fb_create`, no `drm_driver`). They live elsewhere (the driver's `drv.c`), which was not read | n/a | to re-read: `drv.c` `mode_config_funcs` and `DEFINE_DRM_GEM_DMA_FOPS`/`drm_driver` |
| 4e | Implication for dma-buf import | The scan-out address is taken with the DMA-GEM helper as one 32-bit physical address per plane (`(u32)` casts), so the buffer must be one contiguous region the LTDC can address. An imported dma-buf therefore has to be contiguous (CMA-like) and below 4 GiB; a scattered buffer cannot be scanned out | `ltdc.c:1845` | inferred |

## Implications for Stm32Ltdc

Inferred. A LINEAR-only modifier claim for all three LTDC planes is consistent with this file: every plane gets the same LINEAR list and there is no modifier-specific hook, so a profile that says "linear only" on every plane, and a GPU-side producer that must hand LTDC linear, contiguous buffers, match the source. Tiled or compressed GPU output cannot be scanned out directly and needs a copy or a linear export. The IN_FORMATS blobs of planes 34, 42 and 49 should differ only in their format lists, not in modifiers. Which formats and modifiers the GPU can export is out of this file (see `gpu-export-source`), and `drv.c` is still to re-read for the `fb_create` path. No change to `crates/composition-drm/src/profile.rs` is proposed here.
