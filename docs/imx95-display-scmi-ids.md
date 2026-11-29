# i.MX95 display path: SCMI clock and power-domain IDs across Zephyr, linux-imx and imx-sm

Source cross-check, written 2026-11-29. SoW §5.1 / §9 M2 (WP3).

**Nothing in this note was observed on hardware.** No board was accessed,
nothing was built or run; this is a read of three pinned source trees, done on
2026-11-29. Each row carries one of two tags: **read from source** (the value
or name is in the cited file at the pinned commit) or **inferred** (a
conclusion drawn from what was read, not stated by any one file).

What this note adds to the existing ID note
[imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md): one row per display ID with
the name it has in each of the three trees side by side, every mismatch
marked, Zephyr and Linux line numbers taken with `grep -n` on local clones
(not hand-counted), and the owning LM in the Verdin SM configuration taken
from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4. Clock-tree
and permission behaviour stay in
[imx95-display-clocks.md](imx95-display-clocks.md) and power behaviour in
[imx95-display-power.md](imx95-display-power.md). The enable order is the
subject of the planned `docs/imx95-m7-bringup-ldb.md` and
`docs/imx95-m7-bringup-dpu.md`; neither exists on the tip this note was
written on, so they are not linked and their content is not repeated here.

## 1. Sources and pins

| Id | Source | Pin | Files read | How read |
|---|---|---|---|---|
| ZP | upstream Zephyr, <https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0> | tag `v4.5.0` (tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`, peeled commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`). This is `ZEPHYR_TAG=v4.5.0` of `scripts/prepare-zephyr.sh:17` | `include/zephyr/dt-bindings/clock/imx95_clock.h`, `include/zephyr/dt-bindings/power/imx95_power.h`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `soc/nxp/imx/imx9/imx95/m7/soc.c` | local west workspace in the project's deps dir; checked-out `HEAD` and `packed-refs` read to confirm the commit; lines by `grep -n` |
| LX | NXP linux-imx, <https://github.com/nxp-imx/linux-imx/tree/lf-6.6.52-2.2.2> | tag `lf-6.6.52-2.2.2` (tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`, peeled commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`) | `include/dt-bindings/clock/fsl,imx95-clock.h`, `include/dt-bindings/power/fsl,imx95-power.h`, `arch/arm64/boot/dts/freescale/imx95.dtsi` | local checkout in the deps dir at that commit (`packed-refs` peeled line); lines by `grep -n` |
| SM | NXP imx-sm, <https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec> | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` = tag `lf-6.6.52-2.2.2` = `rel_imx_sm_2025q3`, the P1 pin of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2 | `devices/MIMX95/sm/dev_sm_clock.h`, `dev_sm_power.h`, `dev_sm_perf.h` | raw files at the commit over HTTPS through a page fetcher; **line numbers were counted by the fetcher**, not by `grep`, and could be off by one |
| TD | Toradex Verdin iMX95 kernel DT and display overlays | `linux-toradex` `64f85d65c112c45ceb6c7e0566885afc62b1a551`; `device-tree-overlays` `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` (pins as recorded in [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §1) | not re-read here | secondhand: taken from [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3 and [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) §3, so every TD fact below is tagged **inferred** |
| CFG | Verdin SM configuration `configs/verdin-imx95.cfg` in Toradex `imx-sm-toradex` | commit `9e5555333eb27c75dc670945443a13dfc2760f16` | not re-read here | the owner column is taken **only** from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 (line numbers there are `verdin-imx95.cfg` lines) |

Limits of the pins (inferred): the board runs Toradex Reference Multimedia
7.8.0 with kernel 6.6.157-7.8.0. LX is NXP's tag, not the Toradex kernel, and
SM is NXP's tree, not the Toradex fork the Verdin SM is built from. The
Toradex fork's own `devices/MIMX95/sm/dev_sm_clock.h` was not read: the local
blob-less clone of the fork lacks that blob, and the tool permissions on this
node refused a network fetch of it. The IDs are a fixed SoC numbering shared by
all three trees, and §9.2 of the SM-config note found the Verdin cfg differs
from `mx95evk.cfg` in no display line, so a different value in the fork is
unlikely but not excluded.

## 2. How the numbering works (read from source)

- Clock IDs 0-40 are clock sources (oscillators and PLL outputs) and 41 on are
  CCM clock roots. SM writes them as `DEV_SM_CLK_<name>` with the value only
  in a trailing comment (`/*!< 80: DISP1PIX root */`), built from
  `CLOCK_SRC_*` and `CLOCK_ROOT_* + CLOCK_NUM_SRC` (SM `dev_sm_clock.h:68-108`
  sources, `:110-232` roots). LX and ZP write roots as
  `IMX95_CCM_NUM_CLK_SRC + n` with `IMX95_CCM_NUM_CLK_SRC` = 41 (LX
  `fsl,imx95-clock.h:50`, ZP `imx95_clock.h:51`).
- Power-domain IDs are SCMI power-protocol domain IDs, `DEV_SM_PD_*` in SM
  (`dev_sm_power.h:71-93`), `IMX95_PD_*` in LX (`fsl,imx95-power.h:9-31`)
  and ZP (`imx95_power.h:10-32`).
- Performance-domain IDs are `DEV_SM_PERF_*` in SM (`dev_sm_perf.h:64-76`)
  and `IMX95_PERF_*` in LX (`fsl,imx95-power.h:33-53`). ZP has no
  performance-domain binding for the i.MX95 (no `IMX95_PERF` in
  `include/zephyr/dt-bindings`).
- Not SCMI: the LVDS/LDB gate clocks are provided by the `lvds_csr` block
  itself (`IMX95_CLK_DISPMIX_LVDS_PHY_DIV` 0 .. `IMX95_CLK_DISPMIX_PIX_DI1_GATE`
  4, LX `fsl,imx95-clock.h:194-199`), and the `dispmix_csr` mux clocks
  likewise (`IMX95_CLK_DISPMIX_ENG0_SEL` 0, `ENG1_SEL` 1, `:190-192`). These
  are local indices of a Linux clock provider, not SCMI IDs. Neither SM nor ZP
  defines them.

## 3. The table

Legend: **=** the three trees agree on value and name; **≠ name** the value
agrees but the name differs; **missing** the tree has no define for it.
Owner = the holder in the Verdin SM cfg per
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 (cfg line in
brackets). "AP-NS" is the Linux agent of LM2, "LM0" the SM itself, "LM1" the M7.

### 3.1 Clocks

| Block | ID | ZP name (`imx95_clock.h`) | LX name (`fsl,imx95-clock.h`) | SM name (`dev_sm_clock.h`) | Match | Owner, Verdin SM cfg (§9.4) | Tag |
|---|---|---|---|---|---|---|---|
| Video PLL | 18 | `IMX95_CLK_VIDEOPLL1_VCO` (:27) | `IMX95_CLK_VIDEOPLL1_VCO` (:26) | `DEV_SM_CLK_VIDEOPLL1_VCO` (:86) | = | AP-NS, `VIDEO_PLL1 OWNER` [879]; that the line covers the VCO as well as the output is inferred | read from source |
| Video PLL | 19 | `IMX95_CLK_VIDEOPLL1` (:28) | `IMX95_CLK_VIDEOPLL1` (:27) | `DEV_SM_CLK_VIDEOPLL1` (:87) | = | AP-NS, `VIDEO_PLL1 OWNER` [879] | read from source |
| LDB PLL | 37 | `IMX95_CLK_LDBPLL_VCO` (:46) | `IMX95_CLK_LDBPLL_VCO` (:45) | `DEV_SM_CLK_LDBPLL_VCO` (:105) | = | AP-NS API, `LDB_PLL ALL` [584]; that it covers the VCO is inferred | read from source |
| LDB PLL | 38 | `IMX95_CLK_LDBPLL` (:47) | `IMX95_CLK_LDBPLL` (:46) | `DEV_SM_CLK_LDBPLL` (:106) | = | AP-NS API, `LDB_PLL ALL` [584] | read from source |
| DSI APB (comparison) | 62 | `IMX95_CLK_CAMAPB` (:74) | `IMX95_CLK_CAMAPB` (:73) | `DEV_SM_CLK_CAMAPB` (:131) | = | not listed in §9.4 | read from source |
| MIPI PHY (comparison) | 66 | `IMX95_CLK_MIPIPHYCFG` (:78) | `IMX95_CLK_MIPIPHYCFG` (:77) | `DEV_SM_CLK_MIPIPHYCFG` (:135) | = | not listed in §9.4 | read from source |
| MIPI PHY (comparison) | 67 | `IMX95_CLK_MIPIPHYPLLBYPASS` (:79) | `IMX95_CLK_MIPIPHYPLLBYPASS` (:78) | `DEV_SM_CLK_MIPIPHYPLLBYPASS` (:136) | = | not listed in §9.4 | read from source |
| MIPI PHY (comparison) | 68 | `IMX95_CLK_MIPIPHYPLLREF` (:80) | `IMX95_CLK_MIPIPHYPLLREF` (:79) | `DEV_SM_CLK_MIPIPHYPLLREF` (:137) | = | not listed in §9.4 | read from source |
| MIPI PHY (comparison) | 69 | `IMX95_CLK_MIPITESTBYTE` (:81) | `IMX95_CLK_MIPITESTBYTE` (:80) | `DEV_SM_CLK_MIPITESTBYTE` (:138) | = | not listed in §9.4 | read from source |
| Display APB | 75 | `IMX95_CLK_DISPAPB` (:87) | `IMX95_CLK_DISPAPB` (:86) | `DEV_SM_CLK_DISPAPB` (:144) | = | LM0 (SM), `CLK_DISPAPB ALL` [163] | read from source |
| Display AXI | 76 | `IMX95_CLK_DISPAXI` (:88) | `IMX95_CLK_DISPAXI` (:87) | `DEV_SM_CLK_DISPAXI` (:145) | = | LM0 (SM), `CLK_DISPAXI ALL` [164] | read from source |
| Display (DP) | 77 | `IMX95_CLK_DISPDP` (:89) | `IMX95_CLK_DISPDP` (:88) | `DEV_SM_CLK_RESERVED77` (:146) | **≠ name**: SM calls it reserved | not listed in §9.4 | read from source; that it plays no part in the LVDS path is inferred (no LX display node names it) |
| Display OCRAM | 78 | `IMX95_CLK_DISPOCRAM` (:90) | `IMX95_CLK_DISPOCRAM` (:89) | `DEV_SM_CLK_DISPOCRAM` (:147) | = | LM0 (SM), `CLK_DISPOCRAM ALL` [165] | read from source |
| Display (USB3.1) | 79 | `IMX95_CLK_DISPUSB31` (:91) | `IMX95_CLK_DISPUSB31` (:90) | `DEV_SM_CLK_RESERVED79` (:148) | **≠ name**: SM calls it reserved | not listed in §9.4 | read from source; not in the display path (inferred, as for 77) |
| DPU pixel clock 1 | 80 | `IMX95_CLK_DISP1PIX` (:92) | `IMX95_CLK_DISP1PIX` (:91) | `DEV_SM_CLK_DISP1PIX` (:149) | = | AP-NS API, `CLOCK_DISP1PIX ALL` [570] | read from source |
| DPU pixel clock 2 | 81 | `IMX95_CLK_DISP2PIX` (:93) | `IMX95_CLK_DISP2PIX` (:92) | `DEV_SM_CLK_DISP2PIX` (:150) | = | AP-NS API, `CLOCK_DISP2PIX ALL` [571] | read from source |
| DPU pixel clock 3 | 82 | `IMX95_CLK_DISP3PIX` (:94) | `IMX95_CLK_DISP3PIX` (:93) | `DEV_SM_CLK_DISP3PIX` (:151) | = | AP-NS API, `CLOCK_DISP3PIX ALL` [572] | read from source |
| LDB pixel / channel gates (`lvds_di0/1`, `lvds_ch0/1`, `lvds_phy_div`) | none (CSR-local 0-4) | **missing** | `IMX95_CLK_DISPMIX_*` 0-4 on the `lvds_csr` provider (:194-199), not SCMI | **missing** | not an SCMI clock in any tree | `LVDS OWNER` [791] holds the CSR block, AP-NS | read from source (the absence in ZP and SM); "an M7 driver writes these gates as CSR registers, not through SCMI" is inferred |

### 3.2 Power and performance domains

| Block | ID | ZP name | LX name | SM name | Match | Owner, Verdin SM cfg (§9.4) | Tag |
|---|---|---|---|---|---|---|---|
| Display mix: DPU, display CSR / BLK_CTRL, LDB, LVDS PHY, pixel link, interleaver, display irqsteer | PD 13 | `IMX95_PD_DISPLAY` (`imx95_power.h:23`) | `IMX95_PD_DISPLAY` (`fsl,imx95-power.h:22`) | `DEV_SM_PD_DISPLAY` (`dev_sm_power.h:84`) | = | no `PD_DISPLAY` line in the cfg; follows the display resources AP-NS owns | read from source (IDs and the absence); "follows the resources" inferred, as in §9.4 |
| Camera mix: MIPI DSI and its PHY (comparison) | PD 3 | `IMX95_PD_CAMERA` (:13) | `IMX95_PD_CAMERA` (:12) | `DEV_SM_PD_CAMERA` (:74) | = | not listed in §9.4 (`MIPI_DSI`, `MIPI_PHY OWNER` [794, 795] are AP-NS) | read from source |
| M7 platform (for the driver's own core) | PD 17 | `IMX95_PD_M7` (:27) | `IMX95_PD_M7` (:26) | `DEV_SM_PD_M7` (:88) | = | LM1, `PD_M7 test` [403] | read from source |
| Display performance domain | PERF 12 | **missing** (no i.MX95 perf binding) | `IMX95_PERF_DISP` (`fsl,imx95-power.h:45`) | `DEV_SM_PERF_DISP` (`dev_sm_perf.h:76`) | **missing in ZP** | no `PERF_DISP` line in the cfg (§9.4) | read from source |

## 4. Where each tree uses the IDs on the display path

| Consumer | ZP (`nxp_imx95_m7.dtsi` / `m7/soc.c`) | LX (`imx95.dtsi`) | Mismatch | Tag |
|---|---|---|---|---|
| DPU node | `dpu: dpu@4b400000` (dtsi:1054-1061): `socionext,dpu`, `interrupts = <215 0>`, **no `clocks`, no `power-domains`** | `dpu: display-controller@4b400000` (2604): `clocks` DISP1PIX 80, DISPAPB 75, DISPAXI 76, DISPOCRAM 78, `ldb_pll_pixel`, LDBPLL_VCO 37, names `pix apb axi ocram ldb ldb_vco` (2716-2722); `power-domains = <&scmi_devpd IMX95_PD_DISPLAY>` (2723) | **ZP lists no clock or PD for the DPU**; LX lists six clocks and PD 13 | read from source |
| LDB pixel clock source | **missing** (no LDB node) | `ldb_pll_pixel: ldb_pll_div7`, `fixed-factor-clock` of LDBPLL 38, div 7 (345-352) | ZP has no LDB clock path | read from source |
| Display CSR / BLK_CTRL | **missing** as a node; `soc.c:272-274` writes `DISPLAY__BLK_CTRL_DISPLAYMIX->PIXEL_LINK_CTRL` directly, under `CONFIG_MIPI_DSI_NXP_DWC` | `dispmix_csr: syscon@4b010000` (2350): `clocks` DISPAPB 75, PD 13 (2356-2357); `assigned-clocks` DISPAXI 76, DISPOCRAM 78, DISPAPB 75, parents `SYSPLL1_PFD1`, `SYSPLL1_PFD1`, `SYSPLL1_PFD1_DIV2`, rates 400000000, 400000000, 133333333 (2358-2364) | ZP sets no display bus clock rate; LX does | read from source |
| LVDS CSR, LDB, LVDS PHYs | **missing** | `lvds_csr: syscon@4b0c0000` (2447): DISPAPB 75, PD 13 (2453-2454); `ldb@4` clocks from `lvds_csr` gates (2461-2464); `ldb0_phy` and `ldb1_phy`: DISPAPB 75, PD 13 (2517-2519, 2534-2536) | ZP has nothing on the LVDS route | read from source |
| Pixel interleaver | **missing** | `pixel_interleaver: bridge@4b0d0000` (2546): DISPAPB 75 (2553) | — | read from source |
| Display irqsteer | `disp_irqsteer` (dtsi:983-991): `power-domains = <&disp_mix>` (990), where `disp_mix: power-domain@d` has `reg = <0xd>` = 13 (120-124) | `displaymix_irqsteer` (2426): PD 13, DISPAPB 75 (2437-2438) | ZP gives the PD (13, =) but no clock | read from source |
| MIPI DSI (comparison) | `mipi_dsi` (dtsi:1063-1073): **`clocks = <&scmi_clk 0>`** (1071). `soc.c:236-358`: PD 13 on, PD 3 on, VIDEOPLL1_VCO 18 at 4008000000 Hz, VIDEOPLL1 19 at 446333333 Hz, DISP1PIX 80 parent VIDEOPLL1 at 148444444 Hz, MIPIPHYPLLBYPASS 67 and MIPITESTBYTE 69 parent VIDEOPLL1 | `mipi_dsi: dsi@4acf0000` (2140): clocks MIPIPHYCFG 66, MIPIPHYPLLBYPASS 67, MIPIPHYPLLREF 68, CAMAPB 62, DISP1PIX 80 (2145-2150); parents 24M, VIDEOPLL1 19, 24M (2154-2156); PD 3 (2158) | **ZP's DT clock 0 is `IMX95_CLK_EXT`, not a DSI clock**; ZP's `soc.c` does the clock setup instead. That the ZP driver ignores the `clocks` cell is inferred (the DSI driver was not read) | read from source; the last clause inferred |
| Verdin LVDS overlays (TD) | — | enable `&dpu`, `&display_pixel_link`, `&displaymix_irqsteer`, `&pixel_interleaver`, `&ldb`, `&ldb0_phy`; `assigned-clocks` LDBPLL_VCO 37 and LDBPLL 38 at 2986200000 / 497700000 Hz (original panel) or 2709000000 / 451500000 Hz (V2) | — | inferred (secondhand from [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3) |

## 5. Mismatches, summarised

1. **IDs 77 and 79: name mismatch.** ZP and LX call them `DISPDP` and
   `DISPUSB31`; SM at `af1e3702` calls them `RESERVED77` and `RESERVED79`
   (`dev_sm_clock.h:146, 148`). The value is the same in all three. Neither is
   used by a display node in LX or ZP. Read from source.
2. **Performance domain 12 (`DISP`) is missing in ZP.** LX and SM agree on
   12. LX also defines perf IDs 13-20 (`IMX95_PERF_A55PER` .. `A55C5`,
   `fsl,imx95-power.h:46-53`) beyond SM's `DEV_SM_NUM_PERF 13U`
   (`dev_sm_perf.h:58`) at this pin; these are not display IDs. That they come
   from a newer SM is inferred. Read from source.
3. **LDB / LVDS gate clocks have no SCMI ID.** They exist only as `lvds_csr`
   provider indices in LX. ZP and SM have no define. Read from source.
4. **ZP's DPU node carries no clock and no power domain.** LX's has six clocks
   and PD 13. An M7 driver cannot take these from ZP's DT as it stands. Read
   from source.
5. **ZP's `mipi_dsi` has `clocks = <&scmi_clk 0>`** (ID 0 = `EXT`), unlike
   LX's five DSI clocks; the DSI clock setup lives in `soc.c` under
   `CONFIG_MIPI_DSI_NXP_DWC`. Read from source.
6. **ZP has no node for `dispmix_csr`, `lvds_csr`, the LDB, the LVDS PHYs, the
   pixel link or the pixel interleaver.** Read from source.
7. No numeric mismatch was found: every display clock and power-domain ID
   present in more than one tree has the same value in each. Read from source.

## 6. Use in M2

An M7 LDB/DPU driver for the LVDS route on this board would have to ask the SM,
over SCMI, for the IDs below. The list is inferred from §3-§4 (the IDs LX's
display nodes consume on the LVDS route, plus what ZP's `soc.c` sets for DSI).
The order of the calls is out of scope here.

| ID | SCMI protocol | What for | Holder in the Verdin SM cfg (§9.4) |
|---|---|---|---|
| PD 13 `DISPLAY` | power | the whole display mix | no line; follows AP-NS's display resources |
| clock 75 `DISPAPB` | clock | register access to DPU, CSRs, LDB, PHYs | LM0 (SM) |
| clock 76 `DISPAXI` | clock | DPU memory fetch | LM0 (SM) |
| clock 78 `DISPOCRAM` | clock | DPU "ocram" clock in LX | LM0 (SM) |
| clock 80 `DISP1PIX` (81, 82 if a second or third stream is used) | clock | DPU pixel clock; LX's DPU names it "pix" | AP-NS API |
| clock 37 `LDBPLL_VCO`, clock 38 `LDBPLL` | clock | LVDS serial clock; LDB pixel clock is 38 ÷ 7 in LX's DT | AP-NS API |
| clock 18 `VIDEOPLL1_VCO`, clock 19 `VIDEOPLL1` | clock | only if DISP1PIX is parented on the video PLL, as ZP's DSI setup does | AP-NS owner |
| perf 12 `DISP` | performance | only if the driver sets the display mix operating point; ZP has no binding, so the number would be hard-coded | no line in the cfg |

Not requested through SCMI (inferred): the LDB pixel and channel gates and the
LVDS PHY divider, which are `lvds_csr` registers, and the pixel-link enable in
`BLK_CTRL_DISPLAYMIX`, which ZP's `soc.c` writes as a register.

With the shipped Verdin SM cfg, LM1 (the M7) holds none of these (§9.4: "Any
display ... entry in LM1: none in 334-428"). So every request in the table
would need a rebuilt SM configuration first, as drafted in
[imx95-sm-display-lm.md](imx95-sm-display-lm.md) (inferred, following §9.5 of
the SM-config note). Whether the SM answers such a request with `DENIED`
was not observed.
