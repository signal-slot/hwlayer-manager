# STM32MP257 LTDC: output bus format, dithering, polarity and background colour, read from source

Status: **read from source, one pinned tree, written 2026-11-29.** Nothing here is measured on hardware. No board was accessed. No hardware claim is made.

## Pinned source

| Item | Value |
|---|---|
| Tree | STMicroelectronics/linux, branch `v6.18-stm32mp` (the ST linux-stm32mp line for STM32MP25) |
| Commit | `3056405e0479330b0889c2a971452bfd10014b70` (the same commit as `docs/stm32mp257-ltdc-sync-source.md`) |
| File | `drivers/gpu/drm/stm/ltdc.c`, read through `https://raw.githubusercontent.com/STMicroelectronics/linux/3056405e0479330b0889c2a971452bfd10014b70/drivers/gpu/drm/stm/ltdc.c` |
| Also | `ltdc.h` at the same commit: it has only the capability and device structs and the load/unload/suspend/resume prototypes. Every register and bit define is in `ltdc.c`. |
| Method | The file was fetched in chunks with a web fetch tool (not a clone) and read verbatim, except two spans of about 14 characters at chunk boundaries. Rows are referenced as `file:function`. After that read, the file was downloaded once (2026-11-29) and searched with `grep -n` to confirm the claims. The uses of `BCCR_BCBLACK`, `GCR_DEN`, `GCR_DEPOL`, `GCR_PCPOL`, `MEDIA_BUS_FMT_*`, `input_bus_cfg`, `EDCR`, `DCCR_DCBLACK`, `LXCACR_CONSTA`, the dithering attach and the `DRM_MODE_ENCODER_*` tests all sit where the rows say. `GC1R_WBCH`, `GC1R_WGCH`, `GC1R_WRCH`, `GC1R_BCP`, `GC1R_BBEN`, `GC1R_SPP`, `GC1R_DT` and `GC1R_DWP` appear only as `#define` lines. The only `DRM_MODE_ENCODER_DPI` use is the one in `ltdc_encoder_init`. |

Tag used: `read from source` on every row. Only the last section is `inferred`.

## Rows

All functions are in `drivers/gpu/drm/stm/ltdc.c`.

### Bus format negotiation with the next bridge

| Row | Finding | Tag | Where |
|---|---|---|---|
| Source of the format | `bus_formats` starts as `MEDIA_BUS_FMT_RGB888_1X24` and `bus_flags` as 0. The driver walks `encoder->bridge_chain` to the bridge whose `br_iter->encoder == encoder`, takes `drm_atomic_get_new_bridge_state()`, and if a state exists replaces both with `input_bus_cfg.format` and `input_bus_cfg.flags`. Only the bridge state is used; `connector->display_info.bus_formats` and `bus_flags` are not read. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Where the format is used | The only use of `bus_formats` is a `switch` inside the `ldev->caps.ycbcr_output` block: `MEDIA_BUS_FMT_YUYV8_1X16` writes `LTDC_EDCR = EDCR_OCYEN \| val`; `MEDIA_BUS_FMT_YVYU8_1X16` writes `EDCR_OCYEN \| EDCR_OCYCO \| val`; `default` writes `LTDC_EDCR = 0`. `val` is 0 (BT.601) for CEA VICs 2, 3, 6, 7, 17, 18, 21, 22 and `EDCR_OCYSEL` (BT.709) otherwise, from `drm_match_cea_mode(mode)`. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| RGB888 / RGB666 / RGB565 | All RGB bus formats fall into `default` and write `LTDC_EDCR = 0`. No code that I read writes `GC1R_WBCH`, `GC1R_WGCH` or `GC1R_WRCH` (the defines for the per-channel output width exist). The driver therefore does not program the RGB output width from the negotiated format. It does not reject a narrower format either. | read from source | `ltdc.c:ltdc_crtc_atomic_enable`; defines at the top of `ltdc.c` |
| Capability gate | `ycbcr_output` is true for HW versions 0x040100 and 0x040101 (the 4.x case that MP25 uses). Other versions skip the whole `EDCR` block. | read from source | `ltdc.c:ltdc_get_caps` (`case HWVER_40100: case HWVER_40101:`) |
| Negotiation hooks in the driver | There is no encoder `atomic_check`. The encoder helper table has only `.mode_valid`. `ltdc_crtc_atomic_check` only forces `mode_changed` when `active_changed`. So the driver does not select or validate a bus format at check time; it consumes what the bridge chain put in the bridge state. | read from source | `ltdc.c:ltdc_encoder_helper_funcs`, `ltdc_crtc_atomic_check` |
| Encoder and bridge attach | `ltdc_load` loops over the OF graph endpoints with `drm_of_find_panel_or_bridge()`, wraps a panel with `drmm_panel_bridge_add()`, then `ltdc_encoder_init()` allocates a `DRM_MODE_ENCODER_DPI` encoder and calls `drm_bridge_attach(encoder, bridge, NULL, 0)` (flags 0, so no `DRM_BRIDGE_ATTACH_NO_CONNECTOR`). The encoder type is DPI even if the bridge is DSI or LVDS. | read from source | `ltdc.c:ltdc_load`, `ltdc_encoder_init` |
| Encoder-type branches | `ltdc_crtc_atomic_enable` and `ltdc_encoder_mode_valid` test `encoder_type == DRM_MODE_ENCODER_LVDS`, and `atomic_enable` selects pinctrl default state only for `DRM_MODE_ENCODER_DPI`. With `ltdc_encoder_init` as read, I saw no path that creates an LVDS-typed encoder, so the LVDS branches look unreachable from this file. | read from source | `ltdc.c:ltdc_crtc_atomic_enable`, `ltdc_encoder_mode_valid`, `ltdc_encoder_init` |

### Dithering

| Row | Finding | Tag | Where |
|---|---|---|---|
| Property | `ltdc_crtc_init` iterates the connectors that exist at that time and calls `drm_connector_attach_dithering_property()` with `BIT(DRM_MODE_DITHERING_OFF) \| BIT(DRM_MODE_DITHERING_ON)`. The property is on the connector, not the CRTC. A connector created after this loop would not get it; the creation order is outside this file and not read. | read from source | `ltdc.c:ltdc_crtc_init` |
| Enable | `GCR_DEN` (`BIT(16)`, "Dither ENable") is set only if `connector && connector->state->dithering == DRM_MODE_DITHERING_ON`. `GCR_DEN` is in the update mask of the `LTDC_GCR` write, so it is cleared otherwise. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Default | The default of the DRM dithering property is not set by this driver. Whether it starts OFF is a DRM core fact not read here. | read from source (absence in `ltdc.c`) | `ltdc.c:ltdc_crtc_init` |
| Other dither bits | `GC1R_DT` (technique) and `GC1R_DWP` (programmable width) are defined; no code that I read writes them. | read from source | defines in `ltdc.c` |

### Sync and data polarity

| Row | Finding | Tag | Where |
|---|---|---|---|
| HS, VS | `GCR_HSPOL` (`BIT(31)`) is set if `mode->flags & DRM_MODE_FLAG_PHSYNC`; `GCR_VSPOL` (`BIT(30)`) if `DRM_MODE_FLAG_PVSYNC`. The comment says "Default Active Low", so negative-sync modes leave the bits clear. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| DE | `GCR_DEPOL` (`BIT(29)`) is set if `bus_flags & DRM_BUS_FLAG_DE_LOW`. `DRM_BUS_FLAG_DE_HIGH` is not tested. The header comment on the define says "Data Enable POLarity-High", which does not match the way the code uses it; this document does not decide which is right. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Pixel clock edge | `GCR_PCPOL` (`BIT(28)`) is set if `bus_flags & DRM_BUS_FLAG_PIXDATA_DRIVE_NEGEDGE`. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Source of the flags | The polarity bits come from `mode->flags` (HS, VS) and from the bridge state's `input_bus_cfg.flags` (DE, clock edge). With no bridge state, `bus_flags` is 0. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Write | One `regmap_update_bits(LTDC_GCR, GCR_HSPOL \| GCR_VSPOL \| GCR_DEPOL \| GCR_PCPOL \| GCR_DEN, val)`. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Unused flag | `GC1R_SPP` ("Sync Polarity Programmable") is defined; no code that I read uses it. Data polarity inversion beyond DE and clock edge is not handled. | read from source | define in `ltdc.c` |
| Timing registers | `LTDC_SSCR`, `LTDC_BPCR`, `LTDC_AWCR`, `LTDC_TWCR` are written from the mode (for example `hsync = hsync_end - hsync_start - 1`, `accum_hbp = htotal - hsync_start - 1`); `LTDC_LIPCR` is set to `accum_act_h + 1`; the pixel clock is `clk_set_rate(pixel_clk, mode->clock * 1000)`. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| MP25 differences | I saw no MP25-specific difference in the polarity or dither code. These paths are common to all HW versions. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |

### Background and default colour

| Row | Finding | Tag | Where |
|---|---|---|---|
| CRTC background | `regmap_write(LTDC_BCCR, BCCR_BCBLACK)` ("Sets the background color value"), with `BCCR_BCBLACK = 0x00`. It is written on every CRTC enable, right after the `ycbcr_output` block. No other write to `LTDC_BCCR` was found. | read from source | `ltdc.c:ltdc_crtc_atomic_enable` |
| Property | No CRTC background-colour property is created in `ltdc.c`; the colour cannot be changed from user space through this driver. | read from source | whole of `ltdc.c` (absence) |
| Layer default colour | `ltdc_plane_update` writes `LTDC_L1DCCR` (per layer) with `DCCR_DCBLACK` ("Sets the default color to black"). | read from source | `ltdc.c:ltdc_plane_update` |
| Layer hiding | `ltdc_plane_atomic_disable` clears the layer constant alpha (`LXCACR_CONSTA` to 0), commented "Reset the layer transparency to hide any related background color". | read from source | `ltdc.c:ltdc_plane_atomic_disable` |
| Defines | `BCCR_BCBLUE`, `BCCR_BCGREEN`, `BCCR_BCRED`, `BCCR_BCWHITE` exist; `GC1R_BCP`, `GC1R_BBEN` ("Background Colour Programmable") are defined and no use was found. | read from source | defines in `ltdc.c` |

### Related, from the same read

| Row | Finding | Tag | Where |
|---|---|---|---|
| Already-running controller | `ltdc_load` resets the controller only if `GCR_LTDCEN` is clear. If the bootloader already enabled LTDC, it skips the reset and keeps runtime PM active. | read from source | `ltdc.c:ltdc_load` |
| Pixel clock parent | On `st,stm32mp255-ltdc`, `ltdc_get_clk` takes `ref` as `pixel_clk`, `lcd` as `ltdc_clk`, and an optional `lvds` clock only if a `st,stm32mp25-lvds` node is available. `ltdc_encoder_mode_valid` rounds against `lvds_clk` for an LVDS-typed encoder and `ltdc_clk` otherwise, then applies `pad_max_freq_hz` (from OF match data on 4.x) and a clock tolerance (default 5 per mille; the preferred mode is exempt from the tolerance check). | read from source | `ltdc.c:ltdc_get_clk`, `ltdc_encoder_mode_valid` |

## Not reached

- The bridge side: which `input_bus_cfg.format` and `flags` the DSI host, the ADV7535 and the LVDS bridge actually put into their bridge state. That is in the bridge drivers, not in `ltdc.c` (items `dsi-modeset-source`, `adv7535-bridge-source`, `lvds-source` of the plan).
- The default of the DRM dithering property and how a connector created by a bridge ends up after the attach loop in `ltdc_crtc_init`.
- Line numbers. The file was read in chunks, not counted.
- Any use of `GC1R_WBCH/WGCH/WRCH`, `GC1R_BCP`, `GC1R_BBEN`, `GC1R_SPP`, `GC1R_DT`, `GC1R_DWP` outside the spans read; absence is "none found in what I read", with two 14-character gaps at chunk boundaries.
- The device tree for the DK (which bridge the LTDC output actually feeds): `dk-dt-display-source`.
- Mainline v6.18 comparison: `docs/stm32mp257-ltdc-sync-source.md` pins mainline v6.18 for other rows; this file does not.

## What this means for colour accuracy claims

Tag for this whole section: **inferred**. It reasons from the rows above; none of it is checked on hardware.

- The LTDC driver does not itself pick an output width. It writes no per-channel output-width field and takes the format only to switch the YCbCr output converter. Whether a 24-bit RGB source reaches a panel as 18- or 16-bit (and so loses low bits) depends on the bridge and its wiring, not on LTDC code. An engine claim of full 8-bit-per-channel output accuracy would need the bridge side (see Not reached) and a pixel check.
- Dithering is a per-connector property that is on only when user space sets it. It is attached to connectors that exist at `ltdc_crtc_init` time. If the engine needs dithering to hide truncation, it would have to find and set that property; if the property is absent on a connector, the engine should treat dithering as unavailable. By default the driver does not enable it on its own.
- The background is fixed black on every enable and cannot be set. The engine can rely on black behind uncovered areas, and cannot offer a background colour on this driver.
- Hiding a layer relies on the driver clearing its constant alpha. A layer disabled by the engine should show black, not the previous contents.
- The polarity flags come from the bridge state, so a wrong sync or DE polarity is a bridge or device tree matter. The engine has no polarity control here.
- For the YCbCr output converter, the driver chooses BT.601 for a short list of SD CEA modes and BT.709 otherwise. This affects only a YUV bus format; a DSI/ADV7535 route that stays RGB is untouched by it (inferred from the `default` case).
- Consequence for the profile: any `Stm32Ltdc` claim about exact colour reproduction at the display stays unsupported by this source alone. The reading supports only "LTDC adds no output conversion on an RGB bus, no dithering by default, black background".
