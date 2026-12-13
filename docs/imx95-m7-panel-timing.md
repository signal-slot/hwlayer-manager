# i.MX95 M7: the 10.1" LVDS panel timings against the Zephyr DPU / LDB path

Source study, 2026-11-29 (SoW §9 M2, WP3; open issue M2-10). No board was
accessed, nothing was built and nothing was measured. Every finding is tagged:

- **read from source**: the cited file says it, at the pin of §1. Where this
  note did not re-read the file itself and takes the value from another note of
  this repository that read it at that pin, the tag says **(via** that note**)**.
- **inferred**: concluded here; no source states it.

Refresh-rate figures are **computed, not measured**. Nothing here is a claim
that the panel was driven from the M7.

## 1. Sources and pins

| Id | Source | Pin | Files |
|---|---|---|---|
| TO | Toradex device-tree overlays, `https://git.toradex.com/device-tree-overlays.git`, branch `toradex_6.6-2.2.x-imx` | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` | `overlays/verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts` (original display revision), `overlays/verdin-imx95_panel-cap-touch-10inch-lvds-v2_overlay.dts` (V2). Read for this note on 2026-11-29 from a shallow clone of the branch, whose HEAD was that commit; the values agree with [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3-§4, which read the same commit. Line numbers: original `panel-timing` lines 45-59, `&ldb` lines 83-106; V2 `panel-timing` lines 39-53, `&ldb` from line 75 |
| ZY | Zephyr, `https://github.com/zephyrproject-rtos/zephyr` | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`) | `drivers/display/display_socionext_dpu.c`, `dts/bindings/display/socionext,dpu.yaml`, `dts/bindings/display/lcd-controller.yaml`, `dts/bindings/display/panel/zephyr,panel-timing.yaml`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts`, `drivers/mipi_dsi/dsi_nxp_dwc.c`, `west.yml`. Read as raw files from `https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/v4.5.0/<path>` on 2026-11-29 |
| ZH | `hal_nxp`, `https://github.com/zephyrproject-rtos/hal_nxp` | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the `hal_nxp` revision in `west.yml` at ZY | `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.h`, `fsl_dpu.c` (driver version 2.5.1). Read 2026-11-29; the timing enum, struct and `DPU_InitDisplayTiming` are identical to commit `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650`, which [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) cites |
| LX | NXP linux-imx, `https://github.com/nxp-imx/linux-imx` | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` | LDB / clock facts, not re-read here: *(via [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §3 and [imx95-display-clocks.md](imx95-display-clocks.md) §2)* |
| SM | NXP imx-sm, `https://github.com/nxp-imx/imx-sm` | tag `rel_imx_sm_2025q3` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` | PLL rate path, not re-read here: *(via [imx95-display-clocks.md](imx95-display-clocks.md) §4)* |

Line numbers in ZY were counted by hand on the fetched raw text; ZH was read
by character offset, so no ZH line numbers are given.

Cross-read, not edited: [imx95-display-clocks.md](imx95-display-clocks.md)
(§5) and [imx95-m7-panel-control.md](imx95-m7-panel-control.md). The latter
covers the backlight PWM, the enable GPIOs and their pads; it holds no timing,
clock or LDB fact, so nothing in §2-§5 depends on it. Its result (the three
control signals belong to the Linux LM in NXP's reference SM configuration)
means correct timings alone do not light the panel from the M7 (read from
source there; relevance inferred).

## 2. Panel timings (TO)

The board's live panel node equals the **original** revision (recorded in
[imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3b, not re-checked
here). V2 is listed because a driver must not hard-code one set.

| Field | Original (`..._lvds_overlay.dts`), min / typ / max | V2 (`..._lvds-v2_overlay.dts`) | Tag |
|---|---|---|---|
| Panel node, compatible | `panel-lvds-native`, `panel-lvds` | `panel-lvds-native`, `optologic,scx1001511ggc49`, `panel-lvds` | read from source (TO) |
| `clock-frequency` (pixel clock) | 68 900 000 / 71 100 000 / 73 400 000 Hz | 64 500 000 Hz | read from source (TO) |
| `hactive` | 1280 | 1280 | read from source (TO) |
| `hfront-porch` | 23 / 60 / 71 | 20 | read from source (TO) |
| `hback-porch` | 23 / 60 / 71 | 20 | read from source (TO) |
| `hsync-len` | 15 / 40 / 47 | 2 | read from source (TO) |
| `vactive` | 800 | 800 | read from source (TO) |
| `vfront-porch` | 5 / 7 / 10 | 5 | read from source (TO) |
| `vback-porch` | 5 / 7 / 10 | 5 | read from source (TO) |
| `vsync-len` | 6 / 9 / 12 | 3 | read from source (TO) |
| `hsync-active` / `vsync-active` | 0 / 0 (active low) | 0 / 0 | read from source (TO) |
| `de-active` | 1 (active high) | 1 | read from source (TO) |
| `pixelclk-active` | 1 | 0 | read from source (TO) |
| LVDS link | single channel: `&ldb` `channel@0` only, `&pixel_interleaver` `channel@0`, `&ldb0_phy` | same | read from source (TO) |
| `data-mapping` | `vesa-24` (no `data-width` property) | `vesa-24` | read from source (TO) |
| Bus format | 24 bpp, 8 bits per colour, VESA/SPWG bit order (Linux `MEDIA_BUS_FMT_RGB888_1X7X4_SPWG` for `panel-lvds` `vesa-24`) | same | inferred from the `data-mapping` string; the binding and media-bus mapping were not re-read |
| LDB PLL | `assigned-clock-rates` 2 986 200 000 (`LDBPLL_VCO`) and 497 700 000 Hz (`LDBPLL`), comment "6*7*pixelclk and 7*pixelclk" | 2 709 000 000 and 451 500 000 Hz, comment "LDBPLL_VCO = 6 * 7 * pixelclk, LDBPLL = 7 * pixelclk" | read from source (TO) |

Totals and refresh, **computed, not measured** (inferred arithmetic):

| Set | H total | V total | Pixel clock | Refresh |
|---|---|---|---|---|
| Original typ | 1280+60+40+60 = 1440 | 800+7+9+7 = 823 | 71.1 MHz | 71 100 000 / 1 185 120 ≈ 59.99 Hz (inferred) |
| V2 | 1280+20+2+20 = 1322 | 800+5+3+5 = 813 | 64.5 MHz | 64 500 000 / 1 074 786 ≈ 60.01 Hz (inferred) |

## 3. What the Zephyr path at v4.5.0 accepts (ZY, ZH)

| Item | Finding | Tag |
|---|---|---|
| DPU node | `nxp_imx95_m7.dtsi` has `dpu` (`compatible = "socionext,dpu"`) with `width = <0>`, `height = <0>`, `reg`, `interrupts`, `status = "disabled"`; no `clocks`, `power-domains`, `pixel-format` or `display-timings` child | read from source (ZY) |
| DPU binding | `socionext,dpu.yaml` (description "socionext DPU display controller for DSI panels") includes `base.yaml` and `lcd-controller.yaml`, requires `reg` and `interrupts`, and declares no child binding | read from source (ZY) |
| `lcd-controller.yaml` | declares `pixel-format` (`int`, required) and includes `display-controller.yaml` (`width`, `height`; that file was not read) | read from source (ZY) |
| Timing binding | `zephyr,panel-timing.yaml`: `clock-frequency` (optional, "Pixel clock for display controller in Hz"), `hsync-len`, `vsync-len`, `hback-porch`, `vback-porch`, `hfront-porch`, `vfront-porch`, `hsync-active`, `vsync-active`, `de-active`, `pixelclk-active` (all required), `syncclk-active` (optional). Polarity enums: 0 = active low, 1 = active high. No `hactive`/`vactive` | read from source (ZY) |
| Child needs a compatible | the driver reads `DT_PROP(DT_INST_CHILD(id, display_timings), ...)`; since `socionext,dpu` declares no child binding, the `display-timings` child must carry `compatible = "zephyr,panel-timing"` for those properties to be generated (the binding's own example does so) | inferred from the binding and Zephyr's DT macro rules |
| Fields the driver reads | `width`, `height`, `pixel-format` from the DPU node; `hsync_len`, `hfront_porch`, `hback_porch`, `vsync_len`, `vfront_porch`, `vback_porch`, `hsync_active`, `vsync_active`, `de_active` from `display-timings` (`display_socionext_dpu.c:357-380`) | read from source (ZY) |
| Fields the driver ignores | `clock-frequency`, `pixelclk-active`, `syncclk-active` are never read | read from source (ZY) |
| Polarity mapping | `:372-380`: `hsync_active ? kDPU_DisplayHsyncActiveLow : kDPU_DisplayHsyncActiveHigh`, and the same pattern for `vsync_active` and `de_active` (DE: `...DataEnableActiveLow` / `...ActiveHigh`). A DT value of 1 selects the HAL's *ActiveLow* | read from source (ZY) |
| HAL flag values | `kDPU_DisplayHsyncActiveHigh` = `PolHs` mask (bit 0), `kDPU_DisplayVsyncActiveHigh` = `PolVs` (bit 1), `kDPU_DisplayDataEnableActiveHigh` = `PolEn` (bit 2), every *ActiveLow* = 0; `kDPU_DisplayPixelActiveHigh` = 0 is the only pixel entry. `DPU_InitDisplayTiming` writes `flags & (PolEn\|PolHs\|PolVs)` to `POLARITYCTRL` | read from source (ZH) |
| Polarity is inverted against the binding | with the binding's meaning (0 = low) the driver yields the opposite level for all three signals: the panel's `hsync-active = <0>`, `vsync-active = <0>`, `de-active = <1>` would program HSYNC and VSYNC **active high** and DE **active low** | inferred from the two rows above |
| HAL timing struct | `dpu_display_timing_config_t`: `flags`, `width`, `hsw`, `hfp`, `hbp`, `height`, `vsw`, `vfp`, `vbp`, all `uint16_t`; no pixel-clock or clock-edge field | read from source (ZH) |
| Driver adjustment | `:316-317` pass `vfp - 1U` and `vbp + 1U`; the other fields unchanged; then `DPU_InitDisplayTiming(base, 0, ...)` (frame generator 0) | read from source (ZY) |
| Register encoding | `HTCFG1` Htotal = width+hfp+hbp+hsw-1, Hact = width; `HTCFG2` Hsync = hsw-1, Hsbp = hbp+hsw-1; `VTCFG1` Vtotal = height+vfp+vbp+vsw-1, Vact = height; `VTCFG2` Vsync = vsw-1, Vsbp = vbp+vsw-1; all fields 14 bits | read from source (ZH) |
| Effect of the adjustment | V total, and so the frame rate, is unchanged; the vertical sync-plus-back-porch window is one line longer and the front porch one line shorter than the DT says | inferred from the two rows above |
| Field ranges | 1440 and 823 (original), 1322 and 813 (V2) fit the 14-bit fields | inferred |
| Clocks | the DPU driver has no `clock_control` call and no clock reference; HAL `DPU_Init` only documents ungating "the DPU clock" | read from source (ZY, ZH) |
| LDB / LVDS | no node in `nxp_imx95_m7.dtsi` has `ldb`, `lvds` or `pixel` in its name or compatible; the full `dts/bindings/display` listing (129 entries, read 2026-11-29 through the GitHub contents API at `ref=v4.5.0`) has no name containing `ldb`, `lvds`, `imx95`, `pixel`, `interleaver` or `bridge`, and `drivers/display` (165 files) none containing `ldb`, `lvds` or `imx`; the DPU driver references no LDB, DSI, `nxp,dc` or bridge | read from source (ZY) |
| Only output path at the pin | `dsi_nxp_dwc.c` borrows width, height and porches from the DPU's `display-timings` via `nxp,dc`, hard-codes `kDSI_DpiVsyncActiveLow \| kDSI_DpiHsyncActiveLow`, and sets only the D-PHY reference clock | read from source (ZY) |
| EVK board | `imx95_evk_mimx9596_m7.dts` only labels `&dpu` and `&mipi_dsi`; no panel, LVDS or timing | read from source (ZY) |

## 4. Field mapping: panel timing to Zephyr

Original typ values. "Expressible" means the v4.5.0 DPU driver programs it.

| Panel field (TO) | Value | Zephyr field | Expressible at v4.5.0? | Tag |
|---|---|---|---|---|
| `hactive` | 1280 | DPU node `width` | yes | read from source (ZY) |
| `vactive` | 800 | DPU node `height` | yes | read from source (ZY) |
| `hfront-porch` | 60 | `display-timings/hfront-porch` → `hfp` | yes | read from source (ZY) |
| `hback-porch` | 60 | `display-timings/hback-porch` → `hbp` | yes | read from source (ZY) |
| `hsync-len` | 40 | `display-timings/hsync-len` → `hsw` | yes | read from source (ZY) |
| `vfront-porch` | 7 | `display-timings/vfront-porch` → `vfp` (driver writes 6) | yes, shifted one line (§3) | read from source (ZY); effect inferred |
| `vback-porch` | 7 | `display-timings/vback-porch` → `vbp` (driver writes 8) | yes, shifted one line | read from source (ZY); effect inferred |
| `vsync-len` | 9 | `display-timings/vsync-len` → `vsw` | yes | read from source (ZY) |
| `hsync-active` | 0 (low) | `display-timings/hsync-active` | **only inverted**: `<1>` is needed to get active low (G1) | inferred (§3) |
| `vsync-active` | 0 (low) | `display-timings/vsync-active` | **only inverted** (G1) | inferred (§3) |
| `de-active` | 1 (high) | `display-timings/de-active` | **only inverted**: `<0>` is needed to get active high (G1) | inferred (§3) |
| `pixelclk-active` | 1 | `display-timings/pixelclk-active` (required by the binding) | accepted, not used; no DPU field. On the LVDS route the edge is internal to the DPU-to-LDB path and the serializer (G4) | read from source (ZY, ZH); LVDS relevance inferred |
| `clock-frequency` | 71 100 000 Hz | `display-timings/clock-frequency` | accepted, **not used**: nothing sets the pixel clock (G2) | read from source (ZY) |
| min / max ranges | 68.9-73.4 MHz etc. | none | no: the binding has single values | read from source (ZY) |
| single link, `channel@0` | — | none | **no**: no LDB driver or binding (G3) | read from source (ZY) |
| `data-mapping` `vesa-24` | — | none | **no** (G3) | read from source (ZY) |
| Framebuffer format | panel is 24 bpp | DPU node `pixel-format` (RGB565, RGB888, ARGB8888 supported per [imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md)) | yes; the DPU blends to the 24-bit output | read from source (via imx95-m7-dpu-formats.md); output depth inferred |

## 5. Pixel clock feasibility

| Item | Finding | Tag |
|---|---|---|
| Clock chain | `LDBPLL_VCO` → `LDBPLL` (SCMI) → fixed ÷7 `ldb_pll_div7` → LDB DI gate (pixel input) and the DPU frame generator when `CLOCK_CTRL` selects `LVDS_PLL_7`; `LDBPLL` → `ldb_phy_div` (÷1 single link, ÷2 split) → LVDS PHY serial clock | read from source (via imx95-display-clocks.md §2.3 and imx95-m7-ldb-driver.md §3.5) |
| Serializer ratio | single link: PHY clock = `LDBPLL` = 7 × pixel clock; a dual / split link would be 3.5 ×. This panel is single link, so **7 ×** | read from source for the dividers (LX, via imx95-m7-ldb-driver.md); ratios inferred |
| Rates required | original: `LDBPLL` = 7 × 71.1 = 497.7 MHz, `LDBPLL_VCO` = 6 × 497.7 = 2986.2 MHz; V2: 451.5 and 2709 MHz | inferred arithmetic; equals TO's `assigned-clock-rates` (read from source, TO) |
| Single-link limit | Linux `imx95_ldb_bridge_mode_valid` rejects above 165 MHz on a single link; 71.1 MHz is within it | read from source (LX, via imx95-m7-ldb-driver.md); comparison inferred |
| Is the rate reachable | the same VCO/output pair is what Toradex's overlay asks the SM for, so the SM's fractional-PLL path is expected to accept it. Whether it does from the **M7's** agent depends on the SM rights for `LDB_PLL`: the Verdin's `configs/verdin-imx95.cfg` at Toradex imx-sm (`https://git.toradex.com/imx-sm-toradex.git`) commit `9e5555333eb27c75dc670945443a13dfc2760f16` has `LDB_PLL ALL` under the Linux agent (AP-NS) and no display, pixel or LDB entry in the M7's LM1, so with the shipped SM image the M7 cannot set it | reachability inferred; rights read from source (via [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4, read 2026-11-29) |
| Who sets it on Zephyr | nobody at v4.5.0: the DPU driver ignores `clock-frequency`; `soc_init()` programs only the DSI clocks (VIDEOPLL1, DISP1PIX); Zephyr's binding has `IMX95_CLK_LDBPLL` / `_VCO` IDs but no code uses them | read from source (via imx95-m7-scmi.md) |
| SCMI rate call | [imx95-m7-scmi.md](imx95-m7-scmi.md) records that Zephyr's SCMI clock driver passes the rate pointer instead of the value; an M7 rate request for `LDBPLL` would hit that | read from source there; impact inferred |
| Frame-generator clock select | the Linux DPU driver writes `CLOCK_CTRL` = `LVDS_PLL_7` for LVDS; no Zephyr or HAL code at the pins writes `CLOCK_CTRL` | read from source (via imx95-display-clocks.md); Zephyr side read from source (ZY, ZH) |
| Sharing with Linux | if Linux keeps the display, `LDBPLL` is already at 497.7 MHz and an M7 write would retune Linux's running stream (last writer wins) | read from source (via imx95-display-clocks.md §4); consequence inferred there |

Conclusion (inferred): the panel needs 71.1 MHz from `LDBPLL` / 7 with
`LDBPLL` at 497.7 MHz; the rate matches Toradex's own Linux setting, so it is (read from source)
not a PLL-range problem. The gap is that no Zephyr code at v4.5.0 requests the
rate, selects `LVDS_PLL_7`, or opens the LDB gates, and that the shipped SM
configuration gives the `LDB_PLL` rights to Linux's agent, not the M7's.

## 6. Gaps

| Id | Gap | Kind | Tag |
|---|---|---|---|
| G1 | `display_socionext_dpu.c` inverts `hsync-active`, `vsync-active` and `de-active` against `zephyr,panel-timing.yaml`. Either write the inverted values (and say so in the overlay) or patch the driver; the patch is the upstreamable fix. The repo's `tests/board/imx95_m7_scene` overlay uses the binding's meaning (0/0/1), so as built it would program HS/VS high and DE low | blocker for a correct DE level; workaround exists | inferred from §3 |
| G2 | `clock-frequency` is not consumed; nothing requests `LDBPLL_VCO`/`LDBPLL` or selects `LVDS_PLL_7` | blocker | read from source (ZY); inferred consequence |
| G3 | no LDB / pixel-interleaver / pixel-link / LVDS-PHY driver or binding at the pin, so single link, channel 0 and `vesa-24` cannot be expressed | blocker (M2-10; an out-of-tree driver is being written under `zephyr-drivers/imx95_ldb/`, not read here) | read from source (ZY) |
| G4 | Linux puts the HS/VS polarity in the LDB (`DI0_HS_POL` / `VS_POL`) and the pixel interleaver `CTRL`, not only the DPU; which stage must invert for the panel when the M7 drives the DPU is not settled | open question | read from source (via imx95-m7-ldb-driver.md); question inferred |
| G5 | the binding holds one value per field, not the panel's min/typ/max; only typ can be used | limitation | read from source (ZY) |
| G6 | `socionext,dpu.yaml` says "for DSI panels" and declares no `display-timings` child; the LVDS use is outside its stated scope | open question for upstreaming | read from source (ZY) |

## 7. Proposed devicetree fragment (proposal, not built)

**Proposal, not built.** Not compiled, not run, not checked by `dtc`. It is
written for the v4.5.0 driver as read in §3, with the polarity inversion (G1)
applied explicitly. It does not solve G2/G3: the `ldb` part is a placeholder
for an LDB binding that does not exist at the pin, so its compatible and
properties are hypothetical.

```dts
/* PROPOSAL, NOT BUILT. Toradex 10.1" LVDS, original revision, typ values. */
#include <zephyr/dt-bindings/display/panel.h>

&dpu {
	status = "okay";
	width = <1280>;                 /* hactive */
	height = <800>;                 /* vactive */
	pixel-format = <PANEL_PIXEL_FORMAT_ARGB_8888>;

	display-timings {
		compatible = "zephyr,panel-timing";
		clock-frequency = <71100000>;   /* not read by the v4.5.0 driver (G2) */
		hfront-porch = <60>;
		hback-porch = <60>;
		hsync-len = <40>;
		vfront-porch = <7>;             /* driver programs 6 */
		vback-porch = <7>;              /* driver programs 8 */
		vsync-len = <9>;
		/*
		 * Panel: HS/VS active low, DE active high. The v4.5.0 driver
		 * inverts these (G1), so the values below are the inverse of the
		 * binding's meaning. Use 0/0/1 once the driver is fixed.
		 */
		hsync-active = <1>;
		vsync-active = <1>;
		de-active = <0>;
		pixelclk-active = <1>;          /* panel value; unused by the driver */
	};
};

/* Hypothetical: no such binding at v4.5.0 (G3). */
/*
&ldb {
	compatible = "nxp,imx95-ldb";           // hypothetical
	status = "okay";
	nxp,channel = <0>;                      // single link
	nxp,data-mapping = "vesa-24";
	clocks = <&scmi_clk IMX95_CLK_LDBPLL_VCO>, <&scmi_clk IMX95_CLK_LDBPLL>;
	assigned-clock-rates = <2986200000>, <497700000>;  // 6*7*pix, 7*pix
};
*/
```

The header path and the `PANEL_PIXEL_FORMAT_ARGB_8888` name follow the repo's
existing M7 overlays; they were not re-checked against ZY (inferred).

## 8. Open questions

1. G1: is the inversion intended for the EVK's DSI panel (whose DSI host
   hard-codes active-low syncs) or an upstream bug? An upstream issue or a
   driver patch should settle it before any board run uses this panel.
2. G4: on the LVDS route, which of DPU `POLARITYCTRL`, pixel interleaver
   `CTRL` and LDB `DI0_*_POL` must carry the active-low syncs, and does the
   panel care about HS/VS at all (it is DE-timed)? Not stated by any source read.
3. Closed 2026-11-29 from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
   §9.4: `LDB_PLL ALL` is granted to Linux's agent in the Verdin SM config and
   the M7's LM has no display clock entry (read from source there), so an M7
   rate request needs another SM image. Still open: whether the SM's PLL code
   yields exactly 2 986 200 000 / 497 700 000 Hz without rounding; no rate was (inferred)
   read back from a board for this note.
4. Must `CLOCK_CTRL` (DPU frame-generator clock source) be written by the M7,
   and does its TRDC rule allow it?
5. Does the board's display ever use V2 (64.5 MHz, `pixelclk-active` 0)? The (read from source)
   live node recorded earlier is the original revision; the overlay choice was
   not read.
6. Closed 2026-11-29: the full listings of `dts/bindings/display` and
   `drivers/display` at v4.5.0 have no LDB/LVDS binding or driver (§3, read
   from source). The `panel/` subdirectory holds only
   `zephyr,panel-color-palette.yaml` and `zephyr,panel-timing.yaml`.
7. Closed 2026-11-29: both overlays were read directly at
   `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` (§1).
