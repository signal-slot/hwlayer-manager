# STM32MP257 LTDC: output routes (DSI, LVDS, parallel) and two outputs at once, read from source (WP5-07)

Date of reading: 2026-11-29. This is **portability evidence only**. It counts toward neither M1, M2 nor M3.
**Nothing here is a board measurement and nothing is tagged observed.** Board facts appear only as pointers to
[topology doc](platform-capabilities.md#stm32mp257-ltdc) (session C, Q8 rows), which is not edited and whose
rows are not re-checked here. This note is a SoC-and-driver view of the routes. The board device tree is a separate
question (the dk-dt-display-source item).

## Tags and pins

- **read from source**: stated by a file of ST's public kernel tree. Branch `v6.18-stm32mp` of
  `STMicroelectronics/linux`, commit `3056405e0479330b0889c2a971452bfd10014b70` (the same pin as
  [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md)). Files pinned at
  <https://github.com/STMicroelectronics/linux/tree/3056405e0479330b0889c2a971452bfd10014b70/drivers/gpu/drm/stm> and
  `.../arch/arm64/boot/dts/st` and `.../Documentation/devicetree/bindings/display` of the same commit.
- **inferred**: a conclusion drawn from rows, or a DRM core rule not read here.

How it was read, and what is weaker than usual:

- A local `git clone` of the ST tree and a direct `curl` were refused by the permission layer in this task. The files were
  read through a web-fetch agent. That tool returns text but **no line numbers**.
- **`ltdc.c` line numbers** below are copied from earlier docs of this repository that counted them on a real checkout of
  the same commit ([`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md),
  [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md),
  [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md)). A row that has no line number there gives
  the function name only.
- **`lvds.c`, `dw_mipi_dsi-stm.c`, the `.dtsi` files and the bindings: function or node name only, no line.** Not
  re-counted. The fetch of `stm32mp251.dtsi` was cut after about 40 KB of 93 KB, so what it says about the `ltdc` node
  there is from a model summary of the rest and is marked.
- Not read: `stm32mp253.dtsi`, the board `.dts` (ports and endpoints are defined there), the DSI binding, the DRM core
  (`drm_atomic_helper_check_modeset`, `drm_of_lvds_get_dual_link_pixel_order`, `drm_of_find_panel_or_bridge`), the
  reference manual, the RCC clock tree.
- The board runs kernel 6.6.129 (per the topology doc). All of this is ST **v6.18**. The 6.6 comparison in
  [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) says the LVDS clock branch is selected by
  `st,stm32mp255-ltdc` in 6.18 and `st,stm32mp25-ltdc` in 6.6. Whether 6.6.129 behaves like 6.18 here is **inferred**.

## Answers in short

1. **One LTDC instance, one CRTC, 1 to 4 layers.** `NB_CRTC` is 1. MP251 has the LTDC node only; MP255 and up add the DSI
   and LVDS nodes. Read from source.
2. **Routes the driver can drive:** the LTDC creates one encoder per working endpoint of its single DT port, each with a
   bridge or panel behind it. Behind an endpoint can be the DSI host (then an external bridge such as the ADV7535), the
   LVDS block (panel or bridge), or, by the generic code, any DPI panel or bridge. Read from source (generic code); a
   parallel RGB output has no driver of its own, only the LTDC's `pinctrl` pad states.
3. **Two outputs at once:** not with this driver. One CRTC, `possible_clones = 0` on every encoder, one pixel clock with one
   parent at a time. The binding states the two endpoints "cannot be activated simultaneously". Read from source, with
   the core-rule step inferred.
4. **Mux:** the only selector found in the three drivers is the **pixel-clock parent** (`clk_set_parent`, LVDS clock or
   LTDC kernel clock). There is no syscfg or syscon register write that picks DSI or LVDS in `ltdc.c`, `lvds.c` or
   `dw_mipi_dsi-stm.c`. Read from source.

## How many LTDC instances and CRTCs

| # | Claim | Tag | Where (ST `3056405e`) |
|---|---|---|---|
| 1 | The DT has one LTDC node, `display-controller@48010000`, `st,stm32mp251-ltdc` in `stm32mp251.dtsi`, `status = "disabled"` there. MP255 only overrides it (`compatible = "st,stm32mp255-ltdc"`, four clocks). I found no second LTDC node and no `ltdc2`. | read from source (the `ltdc` text of `stm32mp251.dtsi` is from a summary of a cut fetch; the `stm32mp255.dtsi` override is verbatim) | `stm32mp251.dtsi` `ltdc` node; `stm32mp255.dtsi` `&ltdc` |
| 2 | The driver has `NB_CRTC 1` and `CRTC_MASK GENMASK(NB_CRTC - 1, 0)`. `ltdc_load` calls `drm_vblank_init(ddev, NB_CRTC)`. Every plane gets `possible_crtcs = CRTC_MASK` (0x1). | read from source | `ltdc.c:47-48`; `ltdc_load` (`drm_vblank_init` at `ltdc.c:2785` in v6.18); `ltdc_plane_create` |
| 3 | Layers (planes): 1 to 4, read from `LTDC_LCR` at run time and clamped by `LTDC_MAX_LAYER` 4. The DT firewall children `l1l2`, `l3`, `rot` suggest 3 on MP25. This note does not go further; plane counts are in the other LTDC notes. | read from source (clamp); inferred (3 on MP25) | `ltdc.h:14`; `ltdc.c:2423`; see [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) |
| 4 | The topology doc records one CRTC, one encoder, one connector on the DK image. That matches rows 2 and 5 for a tree with one live endpoint. | inferred (consistency check only; the board rows are in the topology doc, not re-checked here) | [topology doc](platform-capabilities.md#stm32mp257-ltdc), Q8 |

## Encoders and bridges the driver can drive

| # | Claim | Tag | Where |
|---|---|---|---|
| 5 | `ltdc_load` reads the endpoints of **port 0 of the LTDC node only**: `of_graph_get_endpoint_count`, then for each endpoint index `drm_of_find_panel_or_bridge(np, 0, i, &panel, &bridge)`. `-ENODEV` skips the endpoint, other errors (such as `-EPROBE_DEFER`) stop the probe. A panel is wrapped with `drmm_panel_bridge_add`. Each endpoint that yields a bridge gets its own encoder. | read from source | `ltdc_load` (line not re-counted in this task) |
| 6 | `ltdc_encoder_init` creates the encoder as `DRM_MODE_ENCODER_DPI` with `possible_crtcs = CRTC_MASK`, `possible_clones = 0` ("No cloning support") and `drm_bridge_attach(encoder, bridge, NULL, 0)`. So N working endpoints give N encoders and still one CRTC. | read from source | `ltdc.c:2388` (the `DRM_MODE_ENCODER_DPI` use); `ltdc_encoder_init` |
| 7 | **Parallel RGB (DPI):** an endpoint whose remote is a plain panel or a bridge such as an RGB-to-HDMI chip works through the same code. The driver has no DPI-specific part except pad pinctrl: `ltdc_crtc_atomic_enable` selects the `default` pinctrl state for an `DRM_MODE_ENCODER_DPI` encoder and the sleep state for any other type. | read from source | `ltdc_crtc_atomic_enable` (`ltdc.c:1063` onward); pinctrl call not re-counted |
| 8 | **DSI:** `dw_mipi_dsi-stm.c` is a platform driver of the Synopsys DW MIPI DSI host. Compatibles: `st,stm32-dsi` (2 lanes, older PHY ops) and `st,stm32mp255-dsi` (4 lanes, `dw_mipi_dsi_stm_phy_141_ops`); only the second is used by the MP255 dtsi. Probe accepts hardware versions 1.30, 1.31 and 1.41 read from `DSI_VERSION`. It hands over to `dw_mipi_dsi_probe`, so the bridge, its DT port handling and its connector handling are in the DRM library, not read. | read from source (compatibles, versions); the library part not read | `dw_mipi_dsi-stm.c`, `dw_mipi_dsi_stm_dt_ids[]`, probe; `Makefile`, `Kconfig` (`CONFIG_DRM_STM_DSI` selects `DRM_DW_MIPI_DSI`) |
| 9 | **LVDS:** `lvds.c` is a bridge driver for compatible `st,stm32mp25-lvds` (the MP255 node lists `"st,stm32mp255-lvds", "st,stm32mp25-lvds"`). It reads `drm_of_find_panel_or_bridge(dev->of_node, 1, 0, ...)`, so its output is **port 1, endpoint 0** (a panel or a bridge). In `lvds_attach` it sets `encoder_type = DRM_MODE_ENCODER_LVDS` and, with a panel, creates a `DRM_MODE_CONNECTOR_LVDS` connector. Config symbol `CONFIG_DRM_STM_LVDS`. | read from source | `lvds.c`, `lvds_probe`, `lvds_attach`, `lvds_dt_ids[]`; `Makefile`, `Kconfig` |
| 10 | The LVDS block has **two PHY instances** in its own register space (`lvds_phy_16ff_primary` base `0x1000`, `lvds_phy_16ff_secondary` base `0x1100`), no `devm_phy_get`. `link_type` comes only from the graph: ports 1 and 2 both present with a dual-link pixel order gives `LVDS_DUAL_LINK_ODD_EVEN_PIXELS` or `LVDS_DUAL_LINK_EVEN_ODD_PIXELS`; port 1 alone gives `LVDS_SINGLE_LINK_PRIMARY`; port 2 alone gives `LVDS_SINGLE_LINK_SECONDARY`. No `st,` property selects it. | read from source (the pixel-order helper `drm_of_lvds_get_dual_link_pixel_order` is a DRM function that was not read) | `lvds.c`, `lvds_probe`, `lvds_config_mode`, `enum lvds_link_type` |
| 11 | So the LVDS block can drive **one panel over one or two links**. Port 2 is "sink for odd or even pixels" of a **dual-link** panel, as the binding puts it. I saw no code that drives two independent panels from the one LVDS input. The binding line "Single-Display or Double-Display (with the same content duplicated on both)" is a binding text only. | read from source (binding text; code seen); inferred (that no independent two-panel mode exists, since only the parts read were searched) | `st,stm32mp25-lvds.yaml`, `port@2`; `lvds.c` `lvds_config_mode` |
| 12 | The LVDS connector is checked by `lvds_connector_atomic_check`: it needs the CRTC mode to have the panel's `hdisplay` and `vdisplay` and copies the panel mode into `adjusted_mode`. LVDS runs only the panel mode. | read from source (carried from [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md), row 23; not re-read) | `lvds.c`, `lvds_connector_atomic_check` |
| 13 | **Other encoders:** nothing else in `drivers/gpu/drm/stm` besides `ltdc.c`, `lvds.c`, `dw_mipi_dsi-stm.c` and `drv.c` was read for an output; a plain DPI output goes through the endpoint code of row 7. There is no HDMI or DisplayPort block in the STM32MP25 LTDC driver. HDMI on the DK is an external ADV7535 behind the DSI host. | read from source (the directory files read); inferred (no other output file exists, since the directory listing was not taken in this task) | `Makefile` (two objects named for outputs) |

## Muxing: how a route is selected

| # | Claim | Tag | Where |
|---|---|---|---|
| 14 | `ltdc_crtc_atomic_enable` takes **one** encoder (the first in `drm_for_each_encoder` whose `crtc` is this CRTC, then `break`). If it has type `DRM_MODE_ENCODER_LVDS` the driver calls `clk_set_parent(ldev->pixel_clk, ldev->lvds_clk)`, else `clk_set_parent(ldev->pixel_clk, ldev->ltdc_clk)`, then `clk_set_rate(pixel_clk, mode->clock * 1000)`. `ltdc_crtc_atomic_disable` sets the parent back to `ltdc_clk`. | read from source | `ltdc.c:1114-1121` (the parent switch); `ltdc_crtc_atomic_enable` from `ltdc.c:1063`; `ltdc_crtc_atomic_disable` from `ltdc.c:1282` |
| 15 | `pixel_clk` is the clock named `"ref"` (the `<&syscfg>` entry in the clock list, a clock provider and not a register write by this driver), `ltdc_clk` is `"lcd"` (`CK_KER_LTDC`), `lvds_clk` is `"lvds"` (`<&lvds>`). The LVDS clock is requested only on `st,stm32mp255-ltdc` and only if an `st,stm32mp25-lvds` node is available. | read from source | `ltdc_get_clk`; `stm32mp255.dtsi` `&ltdc` clocks `lcd`, `bus`, `ref`, `lvds` |
| 16 | The LVDS driver registers a clock `clk_pix_lvds` with parent `ck_ker_lvdsphy` and offers it as a provider (`#clock-cells = <0>`). Its PHY PLL runs from the LVDS reference clock (`"ref"`, `CK_KER_LVDSPHY`). The only wrapper register written outside the PHY set-up in `lvds_pll_enable` is `LVDS_WCLKCR` (`WCLKCR_SECND_CLKPIX_SEL`), which is about the secondary link's pixel clock, not an input select. | read from source | `lvds.c`, `lvds_pixel_clk_register`, `lvds_pll_enable` |
| 17 | The DSI node has clocks `pclk` (`CK_BUS_DSI`), `ref` (`CK_KER_DSIPHY`) and `px_clk` (`CK_KER_LTDC`). `px_clk` is the **same** clock the LTDC calls `lcd`. The DSI wrapper register `DSI_WCFGR` is written with `WCFGR_DSIM` (video mode) and `WCFGR_COLMUX` (colour coding) in `dw_mipi_dsi_get_lane_mbps` and `dw_mipi_dsi_phy_141_init`: format, not input selection. | read from source | `stm32mp255.dtsi` `dsi` node; `dw_mipi_dsi-stm.c` |
| 18 | No `regmap`, `syscon`, `of_parse_phandle` or `st,` property is read in `lvds.c` or `dw_mipi_dsi-stm.c`. `ltdc.c` has no syscon or syscfg write either (carried from [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md), row 16, whose `ltdc.c` part was a full read). The topology doc records an `st,syscon` property on the board's LTDC node; **no file read here consumes it** (the `ltdc`, `dsi` and `lvds` nodes of the two dtsi files have no `st,syscon` as far as read). | read from source (the three drivers); inferred (that the property is unused by the display path: other drivers or the 6.6 tree were not searched) | `lvds.c`; `dw_mipi_dsi-stm.c`; [topology doc](platform-capabilities.md#stm32mp257-ltdc) |
| 19 | So the SoC-level mux is a **clock-parent choice plus the DT graph**: which endpoint of the LTDC port has an enabled remote decides which encoders exist; the single encoder bound to the CRTC decides the clock parent. Whether the silicon also has a hard mux in the LTDC output, DSI or LVDS block that firmware could set was not read (reference manual). | inferred | rows 5, 14, 17, 18 |

## Two outputs at once

| # | Claim | Tag | Where |
|---|---|---|---|
| 20 | **Independent outputs (two CRTCs): no.** One LTDC, `NB_CRTC 1`, one timing generator in the driver (row 2). | read from source | `ltdc.c:47-48` |
| 21 | **Clone (one CRTC to two encoders): not supported.** `ltdc_encoder_init` and `lvds_attach` both set `possible_clones = 0` ("No cloning support"), and `ltdc_crtc_atomic_enable` serves only the first encoder found on the CRTC (row 14). The DRM core rule that two encoders on one CRTC need to be in each other's `possible_clones` was not read. | read from source (both drivers); inferred (the core rule and the resulting refusal) | `ltdc_encoder_init`; `lvds.c` `lvds_attach`; `ltdc_crtc_atomic_enable` |
| 22 | **Clock:** `pixel_clk` has one parent at a time (row 14). With LVDS selected, the LTDC pixels follow the LVDS PHY clock. With DSI selected, it follows `CK_KER_LTDC`, which the DSI also takes as `px_clk` (row 17). Both clock paths are set by the one `clk_set_rate(pixel_clk, ...)`. | read from source | `ltdc.c:1114-1121`; `stm32mp255.dtsi` |
| 23 | **Binding:** the LTDC binding has one `port` with up to two endpoints (external DPI RGB or the internal DSI input) and the note "These 2 endpoints cannot be activated simultaneously". The LVDS binding example connects `lvds_in` to `ltdc_ep1_out`, the LTDC's second endpoint. | read from source (quoted from the earlier note, row 18, [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md); the LVDS example verbatim in this task) | `st,stm32-ltdc.yaml`; `st,stm32mp25-lvds.yaml` example |
| 24 | **Mode:** LVDS accepts only the panel's mode (row 12). A clone would also need the ADV7535 side to accept that mode. | inferred | rows 12, 21 |
| 25 | **Net:** at most one of the routes DSI, LVDS and parallel RGB is active at a time. With several endpoints enabled in DT, several encoders and connectors exist, but only one can be assigned to the single CRTC, and a switch is a modeset that also changes the clock parent. | inferred (from rows 2, 14, 21, 22) | |
| 26 | The hardware may be able to drive more than the driver does (for example the same pixel stream into DSI and LVDS). That is not decided by any file read. | inferred (open; reference manual not read) | |

## Cross-reference with the topology doc (not edited)

[topology doc](platform-capabilities.md#stm32mp257-ltdc), Q8 rows, record for the DK image: one encoder with a
DSI-host plus ADV7535 bridge chain, one connector; no LVDS, DSI or DPI connector besides it; the LTDC `port` has two
endpoints (DSI input and LVDS input); the LVDS node, its panel and its backlight are disabled and no LVDS device is bound;
the binding's "cannot be activated simultaneously" is quoted there too. Reading them against this note:

| Topology row | This note | Fit |
|---|---|---|
| One encoder, DSI host then ADV7535 | Rows 5, 6, 8: one working endpoint gives one encoder, a bridge chain behind it | consistent (inferred) |
| LVDS endpoint wired, LVDS node disabled | Row 5: a disabled remote gives `-ENODEV` and no encoder; row 15: no LVDS clock requested | consistent (inferred; the `-ENODEV` result is the code's own comment, the core helper not read) |
| Both at once: binding says no | Rows 20 to 25: one CRTC, no clone | consistent |
| `st,syscon` on the LTDC node | Row 18: nothing read consumes it | open |
| Kernel 6.6.129, compatible `st,stm32mp25-ltdc` | v6.18 selects the LVDS clock by `st,stm32mp255-ltdc` | the 6.6 code path is inferred, not read here |

## What this means for WP5-07

On the source read here, the STM32MP257 gives the backend **one output at a time**. The LTDC is a single CRTC with up to
four layers. The DSI route (to the ADV7535 HDMI chip on the DK), the LVDS route and a parallel RGB route are alternatives
that hang off one DT port and are chosen by which endpoint is enabled and which encoder is bound to the CRTC. The
driver provides no clone and no second timing generator, and the route is selected by the pixel-clock parent, not by a
syscfg register. So there is no second route to run next to the first, and nothing for the backend's output selection to
choose between while the DK image has only DSI enabled. A backend that models a second output on this SoC (the fake
two-output test) is modelling something this driver does not offer, and that model should stay labelled inferred. If a
second route is ever enabled (an owner-approved DT change), the backend would see two connectors and one CRTC, and a
route switch would be a full modeset. Whether the silicon could drive two outputs is a reference-manual question, not
settled here. All of this is read from source, with the inferred steps marked, and none of it is measured.

## Board checks that would confirm it (not run)

Read-only unless the owner enables the LVDS route (a device-tree change on boot media, outside the device rules).

1. List CRTCs, encoders and connectors with `modetest -c -e -p` (or the debugfs `state` and `bridge_chains`): expect one
   CRTC, one encoder per working endpoint, `possible_clones` 0 on each (rows 2, 6, 21).
2. Read `/sys/kernel/debug/clk/clk_summary` around the LTDC clocks: confirm the parent of the LTDC pixel clock is the
   kernel LTDC clock while DSI is active, and what `st,syscon`/`syscfg` the clock tree uses (rows 14, 18).
3. Read the LTDC node's properties in `/proc/device-tree` and the source of whatever consumes `st,syscon` in the board's
   6.6 kernel tree (row 18).
4. Compare the 6.6.129 kernel's `ltdc.c` clock branch with v6.18 (row 22 and the cross-reference table).
5. Only with an owner-approved DT enabling LVDS: an atomic `TEST_ONLY` commit with both connectors on the one CRTC (expect
   refusal, row 21); each connector alone; a switch between them with `fifo_underrun_error` watched (row 25).
6. Read the reference manual for the LTDC, DSI and LVDS blocks on a hard output mux or a dual-sink mode (rows 19, 26).
