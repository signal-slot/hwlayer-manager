# STM32MP257 LTDC: plane types and the cursor plane, read from source

Date of reading: 2026-11-29. **Nothing here is a board measurement and no board was touched.** Rows are tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it). This is a baseline only; it never counts toward M1, M2 or M3.

## What was read

| Item | Value | Tag |
| --- | --- | --- |
| Source | `drivers/gpu/drm/stm/ltdc.c` of `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (no git tag was used; the commit is the pin, the same one the other STM32MP257 baselines use). One source only. | read from source |
| How it was read | Fetched through a web-fetch helper on 2026-11-29 (a direct `curl` was refused). The helper returned about 79.7 kB of the 90.4 kB file verbatim, without line numbers. The unread tail (end of `ltdc_get_caps()`, suspend/resume, `ltdc_load`, `ltdc_unload`, device-tree helpers) came back only as a summary. Rows below therefore cite functions, not line numbers, and a "no cursor anywhere" statement covers the verbatim part with certainty and the tail only by that summary. | read from source (verbatim part); inferred (tail) |
| Not read | The DRM core (`drm_mode_config` cursor size defaults, `drm_plane` type rules) and the DT of the board. | not read |

## Plane types and the cursor plane

| Fact | Where (function) | Tag |
| --- | --- | --- |
| Planes are created in `ltdc_crtc_init()`. Layer 0 is created with `ltdc_plane_create(ddev, DRM_PLANE_TYPE_PRIMARY, 0)`; layers `1 .. nb_layers - 1` are created in a loop with `DRM_PLANE_TYPE_OVERLAY`. | `ltdc_crtc_init` | read from source |
| `DRM_PLANE_TYPE_CURSOR` is not used, and no line of the verbatim text contains "cursor". The only plane types are Primary and Overlay. | whole file (verbatim part) | read from source |
| The CRTC is initialised with `drmm_crtc_init_with_planes(ddev, crtc, primary, NULL, ...)`: the cursor argument is `NULL`, so the CRTC has no cursor plane. | `ltdc_crtc_init` | read from source |
| `ltdc_plane_create()` allocates every plane with `drmm_universal_plane_alloc(..., possible_crtcs, &ltdc_plane_funcs, formats, nb_fmt, modifiers, type, NULL)`. `possible_crtcs` is `CRTC_MASK` (`NB_CRTC` is 1, so bit 0 only). Modifiers are `ltdc_format_modifiers` (`LINEAR`, then `INVALID`). | `ltdc_plane_create` | read from source |
| Because there is no cursor plane there are no cursor sizes, cursor-only formats, cursor scaling rules or cursor position limits in the driver. Every layer has the same generic `atomic_check`, position handling and format list code as below. | `ltdc_plane_atomic_check`, `ltdc_plane_create` | inferred |
| Cursor size reported to user space (`DRM_CAP_CURSOR_WIDTH/HEIGHT`) comes from the DRM core defaults, not from this driver (the driver sets no cursor size). The value was not read. | not read | inferred |
| `zpos`: mutable, range 0 to `nb_layers - 1`, for every layer, when `caps.dynamic_zorder` (defaults: primary 0, overlay `i`); otherwise immutable (primary 0, overlay `i`). | `ltdc_crtc_init` | read from source |
| Rotation: the primary gets `ROTATE_0/90/180/270` plus `REFLECT_X/Y` only when `caps.plane_rotation` and `caps.crtc_rotation`; with `plane_rotation` only, `ROTATE_0` plus `REFLECT_X/Y`. Overlays get `ROTATE_0` plus `REFLECT_X/Y` when `caps.plane_rotation`. | `ltdc_crtc_init` | read from source |
| Alpha: `drm_plane_create_alpha_property()` for every layer. No `pixel blend mode` property is created. | `ltdc_plane_create` | read from source |
| Colour encoding and range properties: created when `caps.ycbcr_input` and the layer's `LTDC_L1C1R` has `LXCR_C1R_YIA`, `YSPA` or `YFPA`; BT.601 and BT.709, limited and full range, defaults BT.601 and limited. | `ltdc_plane_create` | read from source |
| Which YUV formats a layer gets: the packed set (`ltdc_drm_fmt_ycbcr_cp`) when `YIA` is set; the semi-planar and planar sets (`..._sp`, `..._fp`) only when `YSPA`/`YFPA` is set **and** the device is `st,stm32mp25-ltdc` with `index != 0` (or `st,stm32-ltdc`). So on the MP25 layer 0 never gets NV12/NV21/YU12/YV12. Whether layers 1 and 2 have the register bits is a hardware value, not stated by the source. | `ltdc_plane_create` | read from source |
| `caps.non_alpha_only_l1` (set for 1.02.00 and 1.03.00 hardware only, per the helper's summary) would drop XRGB-like formats from non-primary planes; it does not apply to the 4.x block of the MP25. | `ltdc_plane_create`, `ltdc_get_caps` | read from source (the effect); inferred (the version split, tail was a summary) |
| `atomic_check` (all layers): returns 0 without a framebuffer. With `caps.plane_scaling[plane->index]`: a YUV framebuffer must have `src == crtc` size; and `src_w > crtc_w` or `src_h > crtc_h` is `-EINVAL` ("Downscaling is not supported"). Without it: `src` size must equal `crtc` size. No format check and no position or clipping check here. | `ltdc_plane_atomic_check` | read from source |
| `plane_scaling[]` per layer comes from the hardware register at probe, not from the layer type. | `ltdc_get_caps` | read from source (earlier baselines; the tail was a summary here) |
| Plane object ids (34, 42, 49) are assigned by the DRM core in creation order; the source gives no ids. | `ltdc_crtc_init` | inferred |

## Comparison with the recorded topology and the profile

| Item | Source says | Recorded / profile says | Match |
| --- | --- | --- | --- |
| Plane types | Layer 0 Primary, other layers Overlay, no Cursor | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc): 34 Primary (layer 0), 42 Overlay (layer 1), 49 Overlay (layer 2) | yes |
| Cursor plane | none | the topology lists no cursor plane; `profile.rs` doc comment on `Stm32Ltdc` says "The board has no cursor plane (observed)" (quoted from `profile.rs`; the topology of three planes 34, 42, 49 was observed 2026-11-27, see [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) row 1; that doc tags the no-cursor fact itself as inferred / read from source, row 6) | yes |
| zpos | mutable 0 to `nb_layers - 1`, defaults 0, 1, 2 | 0..2 on all three, defaults 0, 1, 2 | yes |
| Rotation | 90/270 on the primary only (needs `crtc_rotation`); overlays 0 and reflections | 34: rotate-0/90/180/270, reflect-x/y; 42 and 49: rotate-0, reflect-x/y | yes |
| YUV 4:2:0 only on a layer with `index != 0` | layer 0 has no NV12 | 34 has packed YUV only; 42 has NV12/NV21/YU12/YV12; 49 has no YUV | yes (49 follows from a register bit the source does not state) |
| Modifiers | `LINEAR` only | `LINEAR(0x0)` only on every format | yes |
| Colour encoding/range | BT.601/709, limited/full on YUV-capable layers | 34 and 42 have `COLOR_ENCODING`/`COLOR_RANGE`; 49 has none | yes |
| Scaling rules | no downscaling anywhere; no YUV scaling; no scaling at all on layers without a scaler | profile: primary and the first overlay get `max_upscale 1080<<16`, `max_downscale 1<<16`; later overlays none; YUV-scaling ban not modelled (documented) | consistent; which layers scale is hardware-defined (earlier note: 42 scales, 49 does not) |
| Profile cursor handling | no cursor plane | `Stm32Ltdc` skips cursor planes (blend, scaling) in code that never runs on this board | consistent |

## Mismatches

None found between this source, the recorded topology and the `Stm32Ltdc` profile.

Proposed follow-ups (not done here; no code or observed doc was changed):

1. The `Stm32Ltdc` profile's cursor branches are dead code for this driver. Harmless; keep them for other boards, or add a host test that a topology without a cursor plane leaves nothing for them to do.
2. The profile cannot tell a cursor-sized request from a plane request. Since the driver exposes no cursor plane, a compositor asking for a hardware cursor must fall back to an overlay (planes 42 or 49). The overlay carries the full scaling and format rules above. A fake-backend test could pin that (the plan has such an item, `fake-stm32-cursor`).
3. The cursor size capabilities (`DRM_CAP_CURSOR_WIDTH/HEIGHT`) were not read; a later item can read the DRM core, or `drm_mode_config` values on the board, if a cursor path ever matters.
4. Re-read the unread tail of `ltdc.c` with line numbers (a local clone) to turn the "inferred (tail)" rows above into plain read-from-source rows.
