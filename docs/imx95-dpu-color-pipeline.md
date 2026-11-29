# i.MX95 DPU colour pipeline: Linux vs Zephyr, stage by stage

Date of this reading: 2026-11-29.

This is a **source reading**. It is not a hardware result and not a pixel
measurement: nothing here was run on a board, and no register was read back.
Its purpose is to tell the WP3 Linux vs Zephyr comparison of the same scene
where
the pixels **could** differ before any timing is compared. Every row is tagged
**read from source** (a line of a pinned file) or **inferred** (a conclusion the
source does not state).

## 1. Pins

All are from [imx95-source-pins.md](imx95-source-pins.md); the files were read
from local checkouts at exactly those revisions on 2026-11-29.

| Short | Source | Pin |
|---|---|---|
| `L` | NXP linux-imx, https://github.com/nxp-imx/linux-imx | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`; files `drivers/gpu/drm/imx/dpu95/*` and `drivers/gpu/drm/bridge/imx/{imx95-ldb.c,imx-ldb-helper.c,imx-ldb-helper.h}` |
| `Z` | Upstream Zephyr, https://github.com/zephyrproject-rtos/zephyr | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`; file `drivers/display/display_socionext_dpu.c` |
| `H` | Zephyr module hal_nxp, https://github.com/zephyrproject-rtos/hal_nxp | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (`west.yml:215-216` of `v4.5.0`); file `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.c` |

Caveats on the pins:

- The board runs the Toradex kernel `6.6.157-7.8.0`
  (`64f85d65c112`), not NXP's `lf-6.6.52-2.2.2`.
  [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) read the Toradex tree for
  the plane rules; this file reads the NXP tag the pin index names. That the
  colour-stage code is the same in the Toradex tree is **inferred** (same
  `dpu95` driver family, not diffed).
- Zephyr's driver delegates all register writes to `H`. `H` at the `v4.5.0`
  pin is the one read here (the "module code not read" note in the pin index
  for this commit is superseded by this file for the DPU files named above).
- No i.MX95 reference-manual text was read. Register reset values and the
  meaning of fields beyond their names in the sources are **inferred**.

## 2. Stage chain

The path of one RGB pixel, fetch to panel, as the two drivers wire it
(**read from source**, `L` `dpu95-kms.c` and `dpu95-plane.c`; `Z` lines
260-327):

```
fetch unit (FetchLayer / FetchYUV)     <- format unpack, CSC, gamma-remove bit
  -> LayerBlend (alpha, covered by imx95-dpu-layerblend, not here)
  -> ExtDst (content stream)           <- gamma-apply bit
  -> DomainBlend / FrameGen            <- display mode, constant colour, alpha enables
  -> Dither unit (polarity control)    <- the "dither" block carries only polarity regs in both drivers
  -> pixel link -> LDB (LVDS)          <- width (18/24), SPWG/JEIDA map
```

## 3. Per-stage table

Tags: **src** = read from source; **inf** = inferred.

| # | Stage | Linux (`L`) programs | Zephyr v4.5.0 (`Z` via `H`) programs | Could pixels differ? |
|---|---|---|---|---|
| 1 | Fetch format unpack (bits/shifts) | `COLORCOMPONENTBITS` and `COLORCOMPONENTSHIFT` from a per-DRM-format table; ARGB8888 = R8 G8 B8 A8, shifts 16/8/0/24; XRGB8888 has A bits 0. `ITUFORMAT` (bit 31) is defined and never written (src: `dpu95-fetchunit.c:23-30`, `dpu95-fetchunit.h:59`; grep of `dpu95*.c`) | Same registers from `s_dpuColorComponentFormats`: ARGB8888 = bits `(0,8,8,8,8)`, shifts `(16,8,0,24)`; RGB888 `(0,8,8,8,0)`, RGB565 `(0,5,6,5,0)` shifts `(11,5,0,0)`. ITU bit passed as 0 (src: `H` `fsl_dpu.c:832-871`; `Z` `display_socionext_dpu.c:171-181, 289-291`) | No for ARGB8888/RGB888 (identical values). Zephyr offers only RGB565, RGB888, ARGB8888 (src: `Z` :23-24); Linux has 13 formats incl. XRGB8888 and 4:2:0/4:2:2. **The scene must use ARGB8888 on both sides** (inf: XRGB8888 has no Zephyr value). |
| 2 | RGB565 expansion | RGB565 is in Linux's format list (src: [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) formats row, Toradex tree) and the table programs 5/6/5 bits like Zephyr | Programs 5/6/5 bits as above | **Possible**: how the 5- and 6-bit channels widen to 8 or 10 bits (replication vs zero fill) is a hardware property, not set by either driver (inf). Avoid RGB565 in the comparison scene. |
| 3 | Fetch-unit CSC (`YUVCONVERSIONMODE`) | FetchLayer: forced `OFF` for every layer (src: `dpu95-fetchlayer.c:34-45`). FetchYUV: for a YUV format `ITU709` if encoding is BT.709, `ITU601_FR` if BT.601 and full range, else `ITU601`; for an RGB format `OFF` (src: `dpu95-fetchyuv.c:124-135`). Plane default BT.709 limited range (src: `dpu95-plane.c:73-74, 629-635`) | **Never written.** `LAYERPROPERTY0` is only read-modify-written for the source-buffer-enable bit (src: `H` `DPU_EnableFetchUnitSrcBuffer`, `fsl_dpu.c:2073-2084`); a grep of `fsl_dpu.c` finds no `YUVCONVERSION` write. The scanout layer is FetchYUV0 fed RGB (src: `Z` :267, 286, 295). The unit therefore keeps its power-on mode (inf: reset value 0 = `OFF` by analogy with `L`'s enum where `OFF` is 0, `dpu95-fetchunit.h:126`; the reference manual was not read) | **Only if the reset value is not "off"** for Zephyr's RGB layers. The Linux side writes `OFF` explicitly; Zephyr relies on the reset value (inf). Check by reading `LAYERPROPERTY` of FetchYUV0 from the M7 (not done). For YUV input the two differ by design: Zephyr has no YUV format. |
| 4 | Gamma remove (fetch, `GAMMAREMOVE`, `LAYERPROPERTY` bit 20) | Bit defined as `GAMMAREMOVEENABLE`; never written (src: `dpu95-fetchunit.h:134`; no use in `dpu95*.c`) | Mask `DPU_LAYERPROPERTY_GAMMAREMOVE_MASK` defined; never used (src: `H` `fsl_dpu.c:523`; only the definition matches) | No, if the reset value is the same for both (inf: both leave it untouched; if a bootloader or earlier owner set it, the two would still be equal only when the same owner state precedes both). |
| 5 | ExtDst gamma apply (`CONTROL.GAMMAAPPLYENABLE`) | Explicitly cleared in `dpu95_ed_hw_init` for every ExtDst (src: `dpu95-extdst.c:44, 174-177, 210-223`) | Not written: `DPU_InitExtDst` writes only `STATICCONTROL` (kick mode external, shadow enable) (src: `H` `fsl_dpu.c:2163-2175`; `GAMMAAPPLYENABLE` mask defined :526, unused) | **Possible** if reset value is enabled; Linux clears it, Zephyr relies on reset (inf). No gamma table is programmed by either driver (no table write found in `L` `dpu95-*.c` nor in `H` `fsl_dpu.c`; grep for `gamma`). Same shape of risk as row 3. |
| 6 | DRM colour management (CTM, GAMMA_LUT, DEGAMMA_LUT) | **None.** `drm_color_mgmt.h` is included but no `drm_crtc_enable_color_mgmt` or LUT/CTM code exists in `dpu95*.c` (src: grep for `gamma`, `ctm`, `color_mgmt` in `L` `dpu95*.c`: only the include and the ExtDst bit) | No colour-management API; the Zephyr display API has none at this pin (inf: the driver implements `set_pixel_format`, `write`, `get_capabilities`, `get_framebuffer` only, `Z` :332-337) | No: neither side applies a correction curve (src for "no LUT code"; whether the silicon's gamma unit would be bypassed with the apply bit clear is inf). |
| 7 | Constant-frame colour (background under the bottom layer) | Black: `dpu95_cf_constantcolor_black` (src: `dpu95-crtc.c:202`, `dpu95-constframe.c:66-68`) | `DPU_MAKE_CONST_COLOR(0,0,0,0)` on ConstFrame0 and on the layer's `constColor` (src: `Z` :278, 290) | No (both black). Matters only where a layer does not cover the screen. |
| 8 | FrameGen constant colour (panic / test) | `FGCCR` = green `0x3ff` (10-bit), used in panic mode; panic display mode `CONSTCOL`, panic alpha enables cleared (src: `dpu95-framegen.c:205-219`, `dpu95-crtc.c:196-197`) | `DPU_DisplayGetDefaultConfig` sets const R/G/B `0x3FF`, alpha 1; `DPU_SetDisplayConfig` writes `FGCCR` with all-ones R, G, B (src: `H` `fsl_dpu.c:2384-2402, 2450-2453`). `displayModeInPanic` stays `kDPU_DisplayTest` | Not in normal scanout. In an underrun/panic frame Linux shows green, Zephyr white (all-ones R,G,B) (src for the values; the effect on screen is inf). Matters if the comparison counts panic frames. |
| 9 | FrameGen content selection and alpha | `FG_DM_PRIM`; `ENPRIMALPHA` and `ENSECALPHA` cleared (src: `dpu95-crtc.c:196`, `dpu95-framegen.c:215-216`) | `kDPU_DisplayOnlyPrim`; `enablePrimAlpha` and `enableSecAlpha` false (src: `Z` :322; `H` default :2386-2391) | No: primary stream only, no alpha into the display. |
| 10 | Primary area start | `PACFG` start X/Y = 0, 0 (src: `dpu95-framegen.c:212`) | Start X/Y = 1, 1 (src: `Z` :323-324; `H` :2427-2429) | **Timing/position, not colour**: the 0 vs 1 start offset differs between the two drivers; whether it shifts the image by a pixel depends on the timing (vfp/vbp are adjusted by -1/+1 in Zephyr, `Z` :316-317) (inf). Compare timing and a corner pixel before comparing colours. |
| 11 | Dither | The "Dither" unit (`DITHER0/1`) is only used for **polarity** (`POLARITYCTRL`: HS, VS, EN). `dpu95_dt_hw_init` is empty. No `DITHERCONTROL*` register is written (src: `dpu95-dither.c:49-77, 96-98`; `dpu95-crtc.c:206-219`) | `DPU_InitDisplayTiming` writes only `DITHER.POLARITYCTRL` from the timing flags. The `DITHERCONTROL10BITS/12BITS` registers appear only in a struct definition (src: `H` `fsl_dpu.c:481-483, 2310-2317`) | **Possible, equal driver behaviour**: neither side programs dithering, so any dither stays at reset state on both (inf). With 8-bit sources to an 8-bit (24 bpp) LVDS path no dither is expected to matter; for 18 bpp (row 13) it could. Not tested. |
| 12 | Pixel width between DPU and LDB | Input bus format chosen by the LDB bridge: `RGB888_1X36_CPADLO` for 24-bit outputs, `RGB666_1X36_CPADLO` for 18-bit; with `MEDIA_BUS_FMT_FIXED` it follows the panel's first bus format (18-bit if depth is 18) and defaults to 24 (src: `imx95-ldb.c:251-296`). The DPU CRTC code does not program a bit depth from it in the files read (src: no bus-format use in `dpu95-crtc.c` or `dpu95-framegen.c`) | No LDB at `v4.5.0`: no LDB or LVDS driver under `drivers/`, none in `nxp_imx95_m7.dtsi` (src: file listing and grep of the checkout, 2026-11-29) | Not comparable: Zephyr has **no LVDS output path at this pin**; see [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) for the planned driver. The MCUX side of that driver is not part of this reading. |
| 13 | LDB data mapping and width | `ldb_ctrl` bits: 24-bit SPWG sets `DATA_WIDTH_CHn_24`; 24-bit JEIDA also sets `BIT_MAP_CHn_JEIDA`; 18-bit sets neither. Output formats offered: `RGB666_1X7X3_SPWG`, `RGB888_1X7X4_SPWG`, `RGB888_1X7X4_JEIDA`, `FIXED` (src: `imx-ldb-helper.c:47-77`, `imx-ldb-helper.h:28-31`, `imx95-ldb.c:232-237`) | Nothing (no LDB driver, row 12) | The Toradex 10.1" panel node says `data-mapping = "vesa-24"` (observed 2026-11-27 per [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §4; not re-observed here), i.e. 24-bit, 8 bits per colour; that this selects SPWG (no JEIDA bit) rather than JEIDA in the driver is **inferred** (the panel-to-bus-format mapping in the DRM panel code was not read). An M7 LDB driver must copy that mapping; a swapped JEIDA/SPWG map exchanges the colour bit order on the lanes and would corrupt colours, not just shift them (inf). |

## 4. What this says for the WP3 comparison

1. **Use ARGB8888 and an opaque or known-alpha scene on both sides.** Only that
   format has the same register values in both drivers (rows 1, 2). Do not use
   RGB565, XRGB8888 or a YUV format in the comparison (inf from rows 1-3).
2. **Two writes Linux makes and Zephyr does not** are the main places pixels could
   differ even with identical framebuffer bytes: the fetch-unit YUV conversion
   mode (row 3) and the ExtDst gamma-apply bit (row 5). Both rest on the
   reset value being the "off" state; that is **not read from the reference
   manual**. The cheapest check is a read of `LAYERPROPERTY` (FetchYUV0) and
   ExtDst `CONTROL` from the M7 before the first frame, which the DPU probe
   app is positioned to do (not done, no board run in this item).
3. **The LVDS stage cannot be compared yet**: Zephyr has no LDB at `v4.5.0`
   (row 12). Until an M7 LDB driver exists, an M7 pixel comparison is limited
   to the DPU output (a signature/CRC unit, if one is used), not the panel.
4. **Neither driver programs dithering or a gamma curve** (rows 5, 6, 11), so
   the expected result with matching formats is bit-identical DPU output; that is
   an expectation from source, not a measurement (inf).
5. **FrameGen differences that are not colour** (row 10, panic colour in row 8)
   should be ruled out first so they are not mistaken for colour differences.

## 5. Not read

- The i.MX95 reference manual (reset values of `LAYERPROPERTY`, ExtDst
  `CONTROL`, dither control; gamma unit behaviour with the apply bit clear).
- The Toradex kernel tree's copy of these files (the pin used here is NXP's tag).
- A Zephyr development commit (`e53873cb`): only `v4.5.0` was read for this file.
- Any board register. No observation is made in this file.
