# i.MX95 M7: MIPI DSI as an alternative display route (source study)

Desk research, 2026-11-29. Nothing here was observed on a board and no hardware claim is made. Tags: **read from source** = read in the named file at the named pin; **inferred** = concluded from what was read. A gap is written **NOT READ**. The LVDS route is in [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) and [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md); the DPU side is in [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md).

## 1. Pins

| Ref | URL | Pin |
|---|---|---|
| Upstream Zephyr | `https://github.com/zephyrproject-rtos/zephyr` | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`). Files via `https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/v4.5.0/<path>` |
| NXP Linux | `https://github.com/nxp-imx/linux-imx` | tag `lf-6.6.52-2.2.2`. Files via `https://raw.githubusercontent.com/nxp-imx/linux-imx/lf-6.6.52-2.2.2/<path>`; the tree is `https://github.com/nxp-imx/linux-imx/tree/lf-6.6.52-2.2.2/drivers/gpu/drm/bridge/imx` |
| Toradex kernel | `https://git.toradex.com/linux-toradex.git` | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (BSP 7.8.0, 6.6.157) |
| Toradex overlays | `https://git.toradex.com/device-tree-overlays.git` | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69`, directory `overlays/` |

The Toradex trees could not be fetched in this study (the `git.toradex.com` web interface answered a bot challenge; `github.com/toradex/*` answered 404, 2026-11-29). Section 4 therefore repeats what [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) and [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) recorded from those commits; it is second-hand here. The Linux SoC file `arch/arm64/boot/dts/freescale/imx95.dtsi` is at `lf-6.6.52-2.2.2`, not the Toradex 6.6.157 tree; that the two agree is **inferred**.

## 2. What Zephyr has at the pin (v4.5.0)

| Finding | Source | Tag |
|---|---|---|
| Host driver `drivers/mipi_dsi/dsi_nxp_dwc.c`, `DT_DRV_COMPAT nxp_mipi_dsi_dwc`, built on the MCUX `fsl_mipi_dsi.h` calls | `drivers/mipi_dsi/dsi_nxp_dwc.c` | read from source |
| `attach` selects video mode (`MIPI_DSI_MODE_VIDEO`) or command mode, then `DSI_Init`, `DSI_SetDpiConfig`, `DSI_InitDphy`, `DSI_ConfigDphy`, `DSI_PowerUp`. On `CONFIG_SOC_MIMX9596_M7` it also writes `CAMERA__DSI_OR_CSI_PHY_CSR->COMBO_PHY_FREQ_CONTROL` and `COMBO_PHY_MODE_CONTROL`, `CAMERA__DSI_MASTER_CSR->DSI_PIXEL_LINK_CONTROL` and `DISPLAY__BLK_CTRL_DISPLAYMIX->PIXEL_LINK_CTRL` (`PL0_enable`, `PL0_valid`) | same file | read from source |
| Transfers use `DSI_TransferBlocking`: DCS and generic writes only; DCS read and generic read return `-ENOTSUP`. `detach` only disables command mode | same file | read from source |
| No ISR and no `IRQ_CONNECT`, although the binding marks `interrupts` required. Sync polarity is fixed active-low; `noncontinuous_hs_clk` is never set (always false) | same file | read from source |
| Width, height and porches come from the `display-timings` child of the DPU node through `nxp,dc` | same file | read from source |
| The only `clock_control` call is `clock_control_set_rate` of the PHY configuration clock (`<&scmi_clk 0>`) to `dphy-ref-frequency` | same file | read from source |
| Binding `dts/bindings/mipi-dsi/nxp,mipi-dsi-dwc.yaml`: `nxp,dc`, `dpi-color-coding`, `dpi-video-mode`, required `dphy-ref-frequency`, optional `data-rate-clock` | that file | read from source |
| `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`: `dpu@4b400000` (`socionext,dpu`, IRQ 215, `disabled`, no clocks or power domains) and `mipi-dsi@4acf0000` (`nxp,mipi-dsi-dwc`, `nxp,dc = <&dpu>`, parent `disp_irqsteer_master0`, IRQ 48, `clocks = <&scmi_clk 0>`, `disabled`) | that file | read from source |
| The `nxp_mx9_dsi_oled` shield enables `zephyr_dpu` (1080x2340 ARGB8888, 148444444 Hz) and `zephyr_mipi_dsi` (24-bit, `non-burst-sync-pulse`, `dphy-ref-frequency` 24000000, `data-rate-clock` 890666666, 4 lanes) with a `raydium,rm692c9` panel and an `adi,adp5585` GPIO expander on `display_i2c` | `boards/shields/nxp_mx9_dsi_oled/nxp_mx9_dsi_oled.overlay` | read from source |
| No Verdin iMX95 board in `boards/toradex/` (see [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) S7) | feasibility doc | read from source |

**Inferred:** DSI is the only route with a stock Zephyr output driver; support is "builds and has a shield for the NXP EVK panel", with video mode, blocking writes, no reads and no error interrupts. Nothing in these files says it was run on a Verdin.

## 3. What DSI needs beyond LVDS

Zephyr's `soc/nxp/imx/imx9/imx95/m7/soc.c` at `v4.5.0`, in `soc_init()` under `#if defined(CONFIG_MIPI_DSI_NXP_DWC)` (read from source):

| Need | What Zephyr does | Tag |
|---|---|---|
| Power domains | SCMI power-on of both `IMX95_PD_DISPLAY` and `IMX95_PD_CAMERA`, polled until on | read from source |
| Interrupts | `DPU_IRQSTEER->CHN_MASK[13] = 0x10249U` | read from source |
| Pixel link | `CAMERA__DSI_MASTER_CSR` pixel-link select 0 and `DISPLAYMIX PIXEL_LINK_CTRL` PL0 | read from source |
| Clocks (SCMI) | `VIDEOPLL1_VCO` 4008000000 and `VIDEOPLL1` 446333333 (enabled); `DISP1PIX` 148444444, `MIPIPHYPLLBYPASS` and `MIPITESTBYTE` set with parent `VIDEOPLL1`. `MIPIPHYCFG` and `MIPIPHYPLLREF` are not set in `soc_init()` | read from source |

Linux at `lf-6.6.52-2.2.2` (`imx95.dtsi`, node `dsi@4acf0000`, `nxp,imx95-mipi-dsi`) names five clocks `cfg`, `bypass`, `ref`, `pclk`, `pix` = `MIPIPHYCFG`, `MIPIPHYPLLBYPASS`, `MIPIPHYPLLREF`, `CAMAPB`, `DISP1PIX`; assigns `MIPIPHYCFG` and `MIPIPHYPLLREF` to the 24M source and `MIPIPHYPLLBYPASS` to `VIDEOPLL1`; sits on `IMX95_PD_CAMERA`; and uses `display_master_csr`, `display_stream_csr` and `mipi_tx_phy_csr` (a mux for `Pixel_link_sel`). Its IRQ 48 goes through `displaymix_irqsteer`. Its driver is under `drivers/gpu/drm/bridge/imx/` (`imx95-mipi-dsi.c`, beside `imx95-ldb.c` and `imx95-pixel-link.c`; the file contents were not opened) (read from source).

Compared with the LVDS route ([imx95-display-clocks.md](imx95-display-clocks.md), [imx95-display-power.md](imx95-display-power.md)):

- LVDS uses `LDB_PLL` and needs no `IMX95_PD_CAMERA`; DSI adds the camera-mix domain, the camera-side CSRs, `VIDEOPLL1` and the MIPI PHY clocks (inferred from the two lists above).
- Zephyr never sets `MIPIPHYCFG` or `MIPIPHYPLLREF`, which Linux assigns, so the M7 depends on their reset or boot state (inferred; the SM defaults were not read).
- SM ownership: in the SM configs read by [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) and [imx95-sm-display-lm.md](imx95-sm-display-lm.md), `MIPI_DSI` and `MIPI_PHY` belong to the same AP-NS (Linux) logical machine as `LVDS`, and LM1 (M7) has no display, DSI or PD entry (read from source, pins in those docs). The M7 would need the same grant for DSI as for LVDS, plus `PD_CAMERA` and the MIPI clocks.

## 4. What the board exposes

| Finding | Source | Tag |
|---|---|---|
| Toradex 10.1" panel overlays: four native-LDB LVDS ones (standard and mezzanine connector, two revisions) and two `dsi-to-lvds` ones, `verdin-imx95_dsi-to-lvds_panel-cap-touch-10inch-lvds_overlay.dts` (SN65DSI84 bridge adapter) and its `-v2` | `overlays/` at `e9a3ca6f...` (via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md)); only the file names of the `-v2` one were read | read from source (second-hand) |
| `imx95-verdin-mallow.dtsi` enables `lpi2c3` ("I2C_2_DSI") and `tpm6` ("PWM_3_DSI"); no `&mipi_dsi`, panel, bridge or display node is enabled in the Verdin or Mallow files | `linux-toradex` `64f85d65...` (via [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md), which read branch head `8ad2b7ff` for these files) | read from source (second-hand) |
| A Mallow DSI connector, and what sits on it | the net names above suggest a DSI-labelled I2C and PWM; the carrier schematic was not read | inferred; **NOT READ** |
| The panel the 7.8.0 image drives is `panel-lvds` on LDB channel 0 and the board's `dsi@4acf0000` is `disabled` (see [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) rows around S1/S2) | feasibility doc | recorded observation, not repeated here |

**Inferred:** a DSI panel on this board would be a Toradex DSI-to-LVDS adapter plus the same 10.1" LVDS panel, or a separate DSI display; no source read shows either wired up on the board in use, and the Toradex DSI-to-LVDS overlay needs an I2C-configured SN65DSI84, for which Zephyr at `v4.5.0` has no driver (not searched beyond the feasibility doc's listing of the panel and bridge drivers in [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) section 7).

## 5. Would DSI avoid an LVDS blocker?

| LVDS blocker | Does DSI avoid it? | Tag |
|---|---|---|
| No LDB/LVDS driver in Zephyr at the pin | Yes for the output driver (`dsi_nxp_dwc.c` exists), but only with a panel or bridge a Zephyr driver and a connected display exist for | inferred |
| SM gives the M7 no display, LVDS, clock or PD rights | **No.** DSI, MIPI PHY, the DPU and the display CSRs sit with the same LM; DSI adds `PD_CAMERA` and MIPI clocks to the rights needed | read from source, inferred |
| Linux owns the DPU and the display PD | **No**; the DPU, pixel link and `VIDEOPLL1` are shared by both routes | inferred |
| Shared `VIDEOPLL1`/pixel clock with Linux | Worse: DSI uses `VIDEOPLL1`, which Linux's LDB route does not (Linux uses `LDB_PLL`) | inferred |
| The Verdin's panel is LVDS | Not avoided: DSI needs a DSI-to-LVDS adapter (SN65DSI84) or another DSI panel on the board | inferred |

**Inferred conclusion:** DSI removes only the missing-LDB-driver blocker, and only if a DSI display or bridge is physically present. It adds PD, clock and CSR needs and leaves the SM ownership blocker unchanged. It is a reduced-scope option, not a way round the ownership question.

## 6. Open items

- Read the Mallow schematic or a Toradex DSI connector description: NOT READ.
- Read `imx95-mipi-dsi.c` at `lf-6.6.52-2.2.2` and the SM defaults of `MIPIPHYCFG` and `MIPIPHYPLLREF`: NOT READ.
- Re-fetch the Toradex files at `64f85d65...` from a route that is not blocked.
