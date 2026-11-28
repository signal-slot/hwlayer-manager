# STM32MP257 LTDC: framebuffer modifiers and IN_FORMATS, one pinned file (short)

Date: 2026-11-29. **Result: not answered. The pinned file could not be fetched, so no row below is read from source.** Nothing here is a board measurement.

## Pinned source

| Item | Value | Tag |
| --- | --- | --- |
| File | `drivers/gpu/drm/stm/ltdc.c` | inferred |
| Pin | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca`, the commit already cited by [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md), [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) and [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md) (2943 lines there). Chosen by reuse, as the item asks. | inferred |
| Fetch | The raw file URL for that commit was requested with `curl` into the task's scratch directory. The sandbox refused the request ("requires approval", no approval given, unattended run). No copy of that file at a named tag exists in the dependency cache: `st-linux-v6.18` is empty, `linux-v6.18` and `linux-v6.6-src` hold no `ltdc.c`. The one `ltdc.c` in the cache (`ltdc-src/ml-ltdc.c`, 2113 lines) has no recorded tag and no other doc cites it, so it was **not** used: citing line numbers from an unpinned file would break the header's promise. | inferred |

## The four questions

| # | Question | Answer | Tag |
| --- | --- | --- | --- |
| 1 | Modifiers each plane type passes to `drm_universal_plane_init` | to re-read: the `drm_universal_plane_init` call in `ltdc_plane_create` (modifier array argument, and whether it differs for primary and overlay planes) | to re-read |
| 2 | Is `format_mod_supported` implemented, and what does it accept | to re-read: the `drm_plane_funcs` tables of `ltdc.c` (is there a `.format_mod_supported` member and its body) | to re-read |
| 3 | Does the IN_FORMATS blob follow from (1) | to re-read: depends on (1); the DRM core builds the blob from the formats and modifier list passed at init | to re-read |
| 4 | GEM and fb helpers for framebuffer creation and import, and what that implies for dma-buf import | to re-read: `drm_mode_config_funcs` (`fb_create`), the GEM/fb helper includes, and the driver's `drm_driver` in `drv.c` is **not** in this file and is out of scope | to re-read |

## What to do next

A run that is allowed to download one file fetches the pinned `ltdc.c` and answers the four rows with `ltdc.c:N` citations; `grep -n "modifier\|format_mod\|drm_universal_plane_init\|fb_create\|gem"` finds all four places. The time box is small once the file is in hand.

## Implications for Stm32Ltdc

Inferred, and with no reading behind it: until the rows above are answered, the `Stm32Ltdc` profile in `crates/composition-drm/src/profile.rs` should keep whatever modifier claim it already has, and no change is proposed. Session evidence of the board's IN_FORMATS blobs, if any, is in the observed topology docs, not here.
