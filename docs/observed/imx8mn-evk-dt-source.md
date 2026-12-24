# i.MX 8M Nano EVK device tree: display path, read from source

Written 2026-12-24 for plan #488, item `evk-dt-source`. Source study: no
device was used, nothing here is **observed**, and no hardware claim is made.
It tells the board session which device-tree facts to compare against what the
board actually runs. The board may run a vendor (NXP/Toradex-style) device
tree that differs from mainline; the board-facts page
(`docs/observed/imx8mn-board-facts-*.md`) records what the board really has.

## Tree pinned

* Repository `https://github.com/torvalds/linux.git`, tag `v6.18`, commit
  `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (the tag object is
  `f7b88edb52c8dd01b7e576390d658ae6eef0e134`). Fetched as a blobless
  depth-1 clone and read with `git show`, 2026-12-24. Tag form below:
  `read from source (linux@v6.18 7d0a66e4)`; every file:line refers to that
  tree, under `arch/arm64/boot/dts/freescale/`. Abbreviations: `mn.dtsi` =
  `imx8mn.dtsi`, `evk.dtsi` = `imx8mn-evk.dtsi`.
* Files read: `imx8mn.dtsi`, `imx8mn-evk.dts`, `imx8mn-evk.dtsi`,
  `imx8mn-ddr4-evk.dts`, `imx8mn-ddr3l-evk.dts`.
* `imx8mm-evk.dtsi` is **not** included by any i.MX 8M Nano file (the Nano
  EVK files include only `imx8mn.dtsi` and `imx8mn-evk.dtsi`:
  `imx8mn-evk.dts:8-9`) and was not read.

## Short answer

**read from source (linux@v6.18 7d0a66e4):** the default mainline EVK device
tree enables one display output **without any overlay**: LCDIF -> MIPI-DSI
(samsung-dsim) -> ADV7535 HDMI bridge -> HDMI-A connector. `lcdif` and
`mipi_dsi` are `disabled` in the SoC dtsi and set `okay` in `imx8mn-evk.dtsi`;
the ADV7535 sits on I2C2 at `0x3d` and an `hdmi-connector` node ends the
chain. There is **no** panel node, no backlight and no display overlay for the
Nano EVK in this tree (section "Panels and overlays"). The GPU node has no
`status` property, so it is enabled by default. There is no `reserved-memory`
or CMA node: the CMA size comes from the kernel config or command line, not
from this device tree.

## Which top-level DTBs exist

* `imx8mn-evk.dtb`, `imx8mn-ddr3l-evk.dtb`, `imx8mn-ddr4-evk.dtb` are the
  three EVK DTBs (`Makefile:180-182`). All three include `imx8mn.dtsi` and
  `imx8mn-evk.dtsi` (`imx8mn-evk.dts:8-9`, `imx8mn-ddr4-evk.dts:8-9`,
  `imx8mn-ddr3l-evk.dts:5-6`), so the display path below is common to all
  three. They differ in model and compatible: `imx8mn-evk.dts:13-14`
  (`NXP i.MX8MNano EVK board`, `fsl,imx8mn-evk`), `imx8mn-ddr4-evk.dts:12-13`,
  `imx8mn-ddr3l-evk.dts:10-11`. (read from source)
* Which of the three matches the board is **not measured**.

## LCDIF node

`mn.dtsi:1066-1082`, label `lcdif`, at `0x32e00000` (read from source):

| Property | Value | Line |
| --- | --- | --- |
| compatible | `fsl,imx8mn-lcdif`, `fsl,imx6sx-lcdif` | 1067 |
| reg | `0x32e00000`, size `0x10000` | 1068 |
| clocks / clock-names | `DISP_PIXEL_ROOT` ("pix"), `DISP_APB_ROOT` ("axi"), `DISP_AXI_ROOT` ("disp_axi") | 1069-1072 |
| interrupts | GIC SPI 5, level high | 1073 |
| power-domains | `disp_blk_ctrl` `IMX8MN_DISPBLK_PD_LCDIF` | 1074 |
| status | `disabled` | 1075 |
| port | one endpoint `lcdif_to_dsim` -> `dsim_from_lcdif` | 1077-1081 |

* The node itself has **no** `assigned-clocks` or `assigned-clock-rates`. The
  pixel clock root is configured by the blk-ctrl node (below).
* Enabled by `evk.dtsi:353-355` (`&lcdif { status = "okay"; }`). (read from
  source) The LCDIF has a single `port` (no `ports`), so one output only; the
  device-tree wiring does not describe a second connector, e.g. a parallel
  RGB output. (read from source; the pins are **not measured**)
* inferred: the driver bound to `fsl,imx8mn-lcdif` is the mxsfb DRM driver;
  that is covered by the mxsfb source page, not here.

## MIPI-DSI node and port graph

`mn.dtsi:1084-1117`, label `mipi_dsi`, at `0x32e10000` (read from source):

* compatible `fsl,imx8mn-mipi-dsim`, `fsl,imx8mm-mipi-dsim` (1085); reg size
  `0x400` (1086); clocks `DSI_CORE` ("bus_clk") and `DSI_PHY_REF`
  ("sclk_mipi") (1087-1089); interrupts GIC SPI 18 (1090); power domain
  `disp_blk_ctrl` `IMX8MN_DISPBLK_PD_MIPI_DSI` (1091); `status = "disabled"`
  (1092).
* Ports (1094-1110): `port@0` endpoint `dsim_from_lcdif` <-> `lcdif_to_dsim`
  (input from LCDIF); `port@1` endpoint `mipi_dsi_out` with no remote in the
  SoC dtsi (the output, left for the board).
* Board side, `evk.dtsi:357-371`: `&mipi_dsi` sets
  `samsung,esc-clock-frequency = <10000000>` (358), `status = "okay"`
  (359), and gives `port@1` the endpoint `dsi_out` with
  `remote-endpoint = <&adv7535_in>` and `data-lanes = <1 2 3 4>` (362-367).
  (read from source) Four data lanes.

Resulting graph (read from source): `lcdif` port -> `mipi_dsi` port@0;
`mipi_dsi` port@1 (`dsi_out`) -> `adv7535_in` (port@0 of the bridge);
`adv7535_out` (port@1) -> `hdmi_connector_in`.

## Bridge and connector enabled by default

* ADV7535: `evk.dtsi:225-253`, inside `&i2c2` (`evk.dtsi:215`, `status =
  "okay"`). Node `hdmi@3d`: compatible `adi,adv7535` (225), reg `0x3d`
  (226), interrupt on `gpio1` pin 9, falling edge (227-228),
  `adi,dsi-lanes = <4>` (229), `v3p3-supply = <&reg_vddext_3v3>` (230),
  `ports` with `port@0` endpoint `adv7535_in` (-> `dsi_out`) and `port@1`
  endpoint `adv7535_out` (-> `hdmi_connector_in`). The node has no `status`,
  so it is enabled. (read from source)
* Connector: `evk.dtsi:26-35`, node `hdmi-connector`, compatible
  `hdmi-connector`, label `hdmi`, type `a`, port endpoint
  `hdmi_connector_in` <- `adv7535_out`. (read from source)
* The ADV7535 driver and the samsung-dsim host are covered by the
  dsi-bridge source page, not here.
* inferred: the ADV7535 exposes its output as an HDMI-A connector through
  the bridge chain, so the DRM card has one connector in the default DT.
  not measured: whether a monitor is attached, EDID, modes.

## Panels and overlays

* There is **no** panel node (no `panel-dsi`, no `raydium,rm67191`, no
  backlight) in `imx8mn-evk.dtsi` or the three EVK `.dts` files: a grep for
  `panel`, `backlight`, `rm67` in those files returns nothing. (read from
  source)
* There is **no** `imx8mn-evk*.dtso` in `v6.18`. The `.dtso` files with
  `imx8mn` in the name are `imx8mn-tqma8mqnl-mba8mx-lvds-tm070jvhg33.dtso`
  and `imx8mn-tqma8mqnl-mba8mx-usbotg.dtso`, for the TQ-Systems board, not
  the EVK (directory listing at the pinned commit; `Makefile:188-191`).
  (read from source)
* Therefore a MIPI-DSI panel on the EVK (NXP ships an `rm67191` panel
  adapter for the i.MX 8M EVKs) **needs a device tree that is not in
  mainline v6.18**: either a vendor DT/overlay or an out-of-tree change.
  inferred (from the absence of any such file); not measured on the board.
* Overlay-wise, the only EVK-like overlays in `v6.18` for HDMI/DSI are for
  `imx8mp-evk` (`imx8mp-evk-lvds*.dtso`) and are unrelated to the Nano.

## GPU node

`mn.dtsi:1265-1289`, label `gpu`, at `0x38000000` (read from source):

* compatible `vivante,gc` (1266); reg size `0x8000` (1267); interrupts GIC
  SPI 3 (1268); clocks `GPU_AHB` ("reg"), `GPU_BUS_ROOT` ("bus"),
  `GPU_CORE_ROOT` ("core"), `GPU_SHADER` ("shader") (1269-1273).
* `assigned-clocks` (1274-1278): `GPU_CORE`, `GPU_SHADER`, `GPU_AXI`,
  `GPU_AHB`, `GPU_PLL`; parents (1279-1282) `GPU_PLL_OUT` for core and
  shader, `SYS_PLL1_800M` for AXI and AHB; rates (1283-1287) 400 MHz core,
  400 MHz shader, 800 MHz AXI, 400 MHz AHB, 1200 MHz GPU PLL.
* power domain `pgc_gpumix` (1288).
* **No `status` property**, so the node is `okay` by default; the EVK files
  contain no `&gpu` override (grep). (read from source)
* `vivante,gc` is the generic Vivante GC binding used by the etnaviv driver
  (inferred from the compatible string; the driver is not read here, see the
  gpu-source page). Whether the board's kernel instead loads a vendor
  `galcore` module is **not measured**.

## Power domains for display and GPU

SoC power domains, `mn.dtsi:680-711` (read from source):

* `pgc_gpumix` (691-698): reg `IMX8MN_POWER_DOMAIN_GPUMIX`; clocks
  `GPU_CORE_ROOT`, `GPU_SHADER`, `GPU_BUS_ROOT`, `GPU_AHB`.
* `pgc_dispmix` (700-705): reg `IMX8MN_POWER_DOMAIN_DISPMIX`; clocks
  `DISP_AXI_ROOT`, `DISP_APB_ROOT`.
* `pgc_mipi` (707-711): reg `IMX8MN_POWER_DOMAIN_MIPI`, itself a child of
  `pgc_dispmix` (710).

Display blk-ctrl, `mn.dtsi:1139-1177`, label `disp_blk_ctrl`, at
`0x32e28000`, compatible `fsl,imx8mn-disp-blk-ctrl`, `syscon` (read from
source):

* power-domains (1142-1144): `pgc_dispmix` for "bus", "isi", "lcdif";
  `pgc_mipi` for "mipi-dsi", "mipi-csi" (names at 1146-1147). It exposes
  `#power-domain-cells = <1>` (1176), and the LCDIF and DSI nodes consume
  `IMX8MN_DISPBLK_PD_LCDIF` and `IMX8MN_DISPBLK_PD_MIPI_DSI` (1074, 1091).
* clocks (1148-1158) and clock-names (1159-1163) include "lcdif-axi",
  "lcdif-apb", "lcdif-pix", "dsi-pclk", "dsi-ref".
* assigned-clocks (1164-1168): `DSI_CORE`, `DSI_PHY_REF`, `DISP_PIXEL`,
  `DISP_AXI`, `DISP_APB`; parents `SYS_PLL1_266M`, `24M`, `VIDEO_PLL1_OUT`,
  `SYS_PLL2_1000M`, `SYS_PLL1_800M` (1169-1173); rates (1174-1178) 266 MHz,
  24 MHz, **24 MHz** (`DISP_PIXEL`), 500 MHz, 200 MHz.
* inferred: the 24 MHz initial pixel-clock rate is only a starting point; the
  actual pixel rate is set when a mode is programmed through the video PLL
  (driver behaviour, not read). not measured.

## Memory, reserved memory and CMA

* `evk.dtsi:38-41`: `memory@40000000`, `reg = <0x0 0x40000000 0 0x80000000>`:
  one bank of 2 GiB at `0x40000000`. (read from source) A board with a
  different RAM size relies on the bootloader fixing up this node; not
  measured.
* `imx8mn.dtsi`, `imx8mn-evk.dtsi` and the three EVK `.dts` files contain no
  `reserved-memory` node, no `linux,cma` / `shared-dma-pool` and no
  `cma=` in `chosen` (`evk.dtsi:10-12` has only `stdout-path = &uart2`).
  (read from source, by grep)
* Consequence (inferred): in this tree the DRM scanout buffers come from the
  kernel's default CMA region, whose size is set by `CONFIG_CMA_SIZE_MBYTES`
  or a `cma=` command-line argument, and the GPU has no dedicated
  device-tree carve-out. The size actually used by the board is **not
  measured** and belongs on the board-facts page.

## What this page does not cover

* Vendor device trees (NXP `lf-6.x`, Toradex/other BSPs): not read. The board
  may run one; it can enable the same chain with different nodes, add the
  rm67191 panel, or use the `galcore` GPU node. **not measured.**
* The mxsfb, samsung-dsim, ADV7535 and etnaviv drivers: separate source
  pages.
* `imx8mm-evk.dtsi`: not read, not included by the Nano.
