# i.MX95 display path: SCMI clock and power-domain IDs across Zephyr, linux-imx and imx-sm

Source cross-check, written 2026-11-29, ID table (§3) re-checked and reshaped
on 2026-11-30. SoW §5.1 / §9 M2 (WP3).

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
| SM | NXP imx-sm, <https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec> | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` = tag `lf-6.6.52-2.2.2` = `rel_imx_sm_2025q3`, the P1 pin of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2 | `devices/MIMX95/sm/dev_sm_clock.h`, `dev_sm_power.h`, `dev_sm_perf.h` | raw files at the commit over HTTPS through a page fetcher, on 2026-11-29 and again on 2026-11-30 (both reads gave the same lines); **line numbers were counted by the fetcher**, not by `grep`, and could be off by one |
| TD | Toradex Verdin iMX95 kernel DT and display overlays | `linux-toradex` `64f85d65c112c45ceb6c7e0566885afc62b1a551`; `device-tree-overlays` `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` (pins as recorded in [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §1) | not re-read here | secondhand: taken from [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3 and [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) §3, so every TD fact below is tagged **inferred** |
| TF | Toradex SM fork, <https://git.toradex.com/imx-sm-toradex.git> | commit `9e5555333eb27c75dc670945443a13dfc2760f16` (the `SRCREV` of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2; commit date 2026-02-10, subject "board: toradex: ensure SMARC EC always catches the WDOG_ANY signal") | `devices/MIMX95/sm/dev_sm_clock.h`, `dev_sm_power.h`, `dev_sm_perf.h` | `git init` plus `git fetch --depth 1 <URL> <full SHA>` over HTTPS into a scratch directory on 2026-11-30; fetched `HEAD` confirmed equal to the full SHA; lines by `grep -n` on that checkout |
| CFG | Verdin SM configuration `configs/verdin-imx95.cfg` in Toradex `imx-sm-toradex` | commit `9e5555333eb27c75dc670945443a13dfc2760f16` | not re-read here | the owner column is taken **only** from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 (line numbers there are `verdin-imx95.cfg` lines) |

Limits of the pins (inferred): the board runs Toradex Reference Multimedia
7.8.0 with kernel 6.6.157-7.8.0. LX is NXP's tag, not the Toradex kernel. SM
is NXP's tree; the Toradex fork the Verdin SM is built from was read
separately on 2026-11-30 and is compared in §3.1 (TF row below).
The Toradex kernel headers were not read (§7).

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

One row per SCMI ID. Every ID was read from the pinned file named in the
Source column; the URL carries the commit (imx-sm) or the tag (Zephyr
`v4.5.0`, linux-imx `lf-6.6.52-2.2.2`) and the line. Zephyr and linux-imx
lines are `grep -n` on the local trees at the §1 commits (re-run
2026-11-30); imx-sm lines were counted by the page fetcher (see §1).
"Match" compares imx-sm with Zephyr on value and name; linux-imx is the
optional third column and agrees with Zephyr on every row. The role column
says where LX's DT uses the ID (§4); it is not a statement about the
Verdin SM configuration. For owners in the Verdin SM cfg see
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 and §6 below.

| Kind | Name (role on the display path) | ID in imx-sm `af1e3702` | ID in Zephyr `v4.5.0` | Match (imx-sm vs Zephyr) | ID in linux-imx `lf-6.6.52-2.2.2` | Source (URL with commit or tag, line) | Tag |
|---|---|---|---|---|---|---|---|
| clock | Video PLL VCO (parent of DISP1PIX in Zephyr's DSI setup) | 18 `DEV_SM_CLK_VIDEOPLL1_VCO` | 18 `IMX95_CLK_VIDEOPLL1_VCO` | yes | 18 `IMX95_CLK_VIDEOPLL1_VCO` | [imx-sm `dev_sm_clock.h`:86](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L86); [Zephyr `imx95_clock.h`:27](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L27); [linux-imx `fsl,imx95-clock.h`:26](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L26) | read from source |
| clock | Video PLL output | 19 `DEV_SM_CLK_VIDEOPLL1` | 19 `IMX95_CLK_VIDEOPLL1` | yes | 19 `IMX95_CLK_VIDEOPLL1` | [imx-sm `dev_sm_clock.h`:87](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L87); [Zephyr `imx95_clock.h`:28](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L28); [linux-imx `fsl,imx95-clock.h`:27](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L27) | read from source |
| clock | LDB PLL VCO (LVDS serial clock) | 37 `DEV_SM_CLK_LDBPLL_VCO` | 37 `IMX95_CLK_LDBPLL_VCO` | yes | 37 `IMX95_CLK_LDBPLL_VCO` | [imx-sm `dev_sm_clock.h`:105](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L105); [Zephyr `imx95_clock.h`:46](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L46); [linux-imx `fsl,imx95-clock.h`:45](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L45) | read from source |
| clock | LDB PLL output (LDB pixel clock source) | 38 `DEV_SM_CLK_LDBPLL` | 38 `IMX95_CLK_LDBPLL` | yes | 38 `IMX95_CLK_LDBPLL` | [imx-sm `dev_sm_clock.h`:106](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L106); [Zephyr `imx95_clock.h`:47](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L47); [linux-imx `fsl,imx95-clock.h`:46](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L46) | read from source |
| clock | Display APB (register clock of the DPU, display CSR / BLK_CTRL, LVDS CSR and LDB PHYs in LX's DT) | 75 `DEV_SM_CLK_DISPAPB` | 75 `IMX95_CLK_DISPAPB` | yes | 75 `IMX95_CLK_DISPAPB` | [imx-sm `dev_sm_clock.h`:144](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L144); [Zephyr `imx95_clock.h`:87](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L87); [linux-imx `fsl,imx95-clock.h`:86](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L86) | read from source |
| clock | Display AXI (DPU "axi" clock in LX's DT) | 76 `DEV_SM_CLK_DISPAXI` | 76 `IMX95_CLK_DISPAXI` | yes | 76 `IMX95_CLK_DISPAXI` | [imx-sm `dev_sm_clock.h`:145](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L145); [Zephyr `imx95_clock.h`:88](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L88); [linux-imx `fsl,imx95-clock.h`:87](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L87) | read from source |
| clock | Display root 77 | 77 `DEV_SM_CLK_RESERVED77` | 77 `IMX95_CLK_DISPDP` | value yes, name no (imx-sm: reserved) | 77 `IMX95_CLK_DISPDP` | [imx-sm `dev_sm_clock.h`:146](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L146); [Zephyr `imx95_clock.h`:89](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L89); [linux-imx `fsl,imx95-clock.h`:88](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L88) | read from source |
| clock | Display OCRAM (DPU "ocram" clock in LX's DT) | 78 `DEV_SM_CLK_DISPOCRAM` | 78 `IMX95_CLK_DISPOCRAM` | yes | 78 `IMX95_CLK_DISPOCRAM` | [imx-sm `dev_sm_clock.h`:147](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L147); [Zephyr `imx95_clock.h`:90](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L90); [linux-imx `fsl,imx95-clock.h`:89](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L89) | read from source |
| clock | Display root 79 | 79 `DEV_SM_CLK_RESERVED79` | 79 `IMX95_CLK_DISPUSB31` | value yes, name no (imx-sm: reserved) | 79 `IMX95_CLK_DISPUSB31` | [imx-sm `dev_sm_clock.h`:148](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L148); [Zephyr `imx95_clock.h`:91](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L91); [linux-imx `fsl,imx95-clock.h`:90](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L90) | read from source |
| clock | DPU pixel clock, stream 1 | 80 `DEV_SM_CLK_DISP1PIX` | 80 `IMX95_CLK_DISP1PIX` | yes | 80 `IMX95_CLK_DISP1PIX` | [imx-sm `dev_sm_clock.h`:149](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L149); [Zephyr `imx95_clock.h`:92](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L92); [linux-imx `fsl,imx95-clock.h`:91](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L91) | read from source |
| clock | DPU pixel clock, stream 2 | 81 `DEV_SM_CLK_DISP2PIX` | 81 `IMX95_CLK_DISP2PIX` | yes | 81 `IMX95_CLK_DISP2PIX` | [imx-sm `dev_sm_clock.h`:150](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L150); [Zephyr `imx95_clock.h`:93](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L93); [linux-imx `fsl,imx95-clock.h`:92](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L92) | read from source |
| clock | DPU pixel clock, stream 3 | 82 `DEV_SM_CLK_DISP3PIX` | 82 `IMX95_CLK_DISP3PIX` | yes | 82 `IMX95_CLK_DISP3PIX` | [imx-sm `dev_sm_clock.h`:151](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L151); [Zephyr `imx95_clock.h`:94](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L94); [linux-imx `fsl,imx95-clock.h`:93](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L93) | read from source |
| clock | DSI APB (comparison: DSI route) | 62 `DEV_SM_CLK_CAMAPB` | 62 `IMX95_CLK_CAMAPB` | yes | 62 `IMX95_CLK_CAMAPB` | [imx-sm `dev_sm_clock.h`:131](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L131); [Zephyr `imx95_clock.h`:74](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L74); [linux-imx `fsl,imx95-clock.h`:73](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L73) | read from source |
| clock | MIPI PHY config (comparison) | 66 `DEV_SM_CLK_MIPIPHYCFG` | 66 `IMX95_CLK_MIPIPHYCFG` | yes | 66 `IMX95_CLK_MIPIPHYCFG` | [imx-sm `dev_sm_clock.h`:135](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L135); [Zephyr `imx95_clock.h`:78](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L78); [linux-imx `fsl,imx95-clock.h`:77](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L77) | read from source |
| clock | MIPI PHY PLL bypass (comparison) | 67 `DEV_SM_CLK_MIPIPHYPLLBYPASS` | 67 `IMX95_CLK_MIPIPHYPLLBYPASS` | yes | 67 `IMX95_CLK_MIPIPHYPLLBYPASS` | [imx-sm `dev_sm_clock.h`:136](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L136); [Zephyr `imx95_clock.h`:79](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L79); [linux-imx `fsl,imx95-clock.h`:78](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L78) | read from source |
| clock | MIPI PHY PLL ref (comparison) | 68 `DEV_SM_CLK_MIPIPHYPLLREF` | 68 `IMX95_CLK_MIPIPHYPLLREF` | yes | 68 `IMX95_CLK_MIPIPHYPLLREF` | [imx-sm `dev_sm_clock.h`:137](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L137); [Zephyr `imx95_clock.h`:80](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L80); [linux-imx `fsl,imx95-clock.h`:79](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L79) | read from source |
| clock | MIPI test byte (comparison) | 69 `DEV_SM_CLK_MIPITESTBYTE` | 69 `IMX95_CLK_MIPITESTBYTE` | yes | 69 `IMX95_CLK_MIPITESTBYTE` | [imx-sm `dev_sm_clock.h`:138](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L138); [Zephyr `imx95_clock.h`:81](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h#L81); [linux-imx `fsl,imx95-clock.h`:80](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L80) | read from source |
| power domain | Display mix (DPU, display CSR / BLK_CTRL, LDB, LVDS PHYs, pixel link, interleaver, display irqsteer in LX's DT) | 13 `DEV_SM_PD_DISPLAY` | 13 `IMX95_PD_DISPLAY` | yes | 13 `IMX95_PD_DISPLAY` | [imx-sm `dev_sm_power.h`:84](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_power.h#L84); [Zephyr `imx95_power.h`:23](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/power/imx95_power.h#L23); [linux-imx `fsl,imx95-power.h`:22](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/power/fsl,imx95-power.h#L22) | read from source |
| power domain | Camera mix (comparison: MIPI DSI and its PHY) | 3 `DEV_SM_PD_CAMERA` | 3 `IMX95_PD_CAMERA` | yes | 3 `IMX95_PD_CAMERA` | [imx-sm `dev_sm_power.h`:74](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_power.h#L74); [Zephyr `imx95_power.h`:13](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/power/imx95_power.h#L13); [linux-imx `fsl,imx95-power.h`:12](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/power/fsl,imx95-power.h#L12) | read from source |
| power domain | M7 platform (the driver's own core) | 17 `DEV_SM_PD_M7` | 17 `IMX95_PD_M7` | yes | 17 `IMX95_PD_M7` | [imx-sm `dev_sm_power.h`:88](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_power.h#L88); [Zephyr `imx95_power.h`:27](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/power/imx95_power.h#L27); [linux-imx `fsl,imx95-power.h`:26](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/power/fsl,imx95-power.h#L26) | read from source |
| perf domain | Display performance domain | 12 `DEV_SM_PERF_DISP` | absent | no: absent in Zephyr | 12 `IMX95_PERF_DISP` | [imx-sm `dev_sm_perf.h`:76](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_perf.h#L76); Zephyr: no `IMX95_PERF` define anywhere in [`include/zephyr/dt-bindings` at v4.5.0](https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0/include/zephyr/dt-bindings); [linux-imx `fsl,imx95-power.h`:45](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/power/fsl,imx95-power.h#L45) | read from source |
| not SCMI | LDB / LVDS gates: `lvds_phy_div`, `lvds_ch0/1`, `lvds_di0/1` | absent | absent | yes (absent in both) | CSR-local indices 0-4, `IMX95_CLK_DISPMIX_LVDS_PHY_DIV` .. `IMX95_CLK_DISPMIX_PIX_DI1_GATE`, on the `lvds_csr` provider; not SCMI IDs | [linux-imx `fsl,imx95-clock.h`:195-199](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L195-L199); imx-sm: no LVDS gate among the sources and roots from [`dev_sm_clock.h`:68](https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h#L68); Zephyr: none in [`imx95_clock.h` at v4.5.0](https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h) | read from source |
| not SCMI | LDB pixel clock (LDB PLL ÷ 7) | absent | absent | yes (absent in both) | 175 `IMX95_CLK_LDBPLLDIV7`, a Linux-side ID above imx-sm's last clock (`DEV_SM_CLK_GPU_CGC`, 174) | [linux-imx `fsl,imx95-clock.h`:187](https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h#L187); LX's DT builds the clock as `ldb_pll_pixel`, a `fixed-factor-clock` of clock 38 (§4) | read from source |

Result: no numeric mismatch. Every display clock and power-domain ID that
imx-sm and Zephyr both define has the same value, and linux-imx agrees
with both. The differences are names (imx-sm calls 77 and 79 reserved)
and one absence (perf domain 12 has no Zephyr binding). Read from source.

## 3.1 The same IDs in the Toradex SM fork (read from source, 2026-11-30)

Source: Toradex `imx-sm-toradex`, <https://git.toradex.com/imx-sm-toradex.git>, commit
`9e5555333eb27c75dc670945443a13dfc2760f16`, files `devices/MIMX95/sm/dev_sm_clock.h`,
`dev_sm_power.h`, `dev_sm_perf.h` (fetched, not browsed). The fork value is the `/*!< N: ... */`
comment next to each define, as in §3; the `CLOCK_ROOT_*` / `PWR_MIX_SLICE_IDX_*`
macros were not followed. Lines are `grep -n` on the fetched checkout. "Same"
means value and name equal to the §3 imx-sm column (`af1e3702`).

| Kind | ID and name in the fork | Fork file:line | vs imx-sm `af1e3702` (§3) | Tag |
|---|---|---|---|---|
| clock | 18 `DEV_SM_CLK_VIDEOPLL1_VCO` | `dev_sm_clock.h`:86 | same (value, name, line) | read from source |
| clock | 19 `DEV_SM_CLK_VIDEOPLL1` | `dev_sm_clock.h`:87 | same | read from source |
| clock | 37 `DEV_SM_CLK_LDBPLL_VCO` | `dev_sm_clock.h`:105 | same | read from source |
| clock | 38 `DEV_SM_CLK_LDBPLL` | `dev_sm_clock.h`:106 | same | read from source |
| clock | 75 `DEV_SM_CLK_DISPAPB` | `dev_sm_clock.h`:144 | same | read from source |
| clock | 76 `DEV_SM_CLK_DISPAXI` | `dev_sm_clock.h`:145 | same | read from source |
| clock | 77 `DEV_SM_CLK_RESERVED77` | `dev_sm_clock.h`:146 | same (still reserved; differs from Zephyr/linux-imx `DISPDP`, as in §5 item 1) | read from source |
| clock | 78 `DEV_SM_CLK_DISPOCRAM` | `dev_sm_clock.h`:147 | same | read from source |
| clock | 79 `DEV_SM_CLK_RESERVED79` | `dev_sm_clock.h`:148 | same (still reserved; differs from `DISPUSB31` elsewhere) | read from source |
| clock | 80 `DEV_SM_CLK_DISP1PIX` | `dev_sm_clock.h`:149 | same | read from source |
| clock | 81 `DEV_SM_CLK_DISP2PIX` | `dev_sm_clock.h`:150 | same | read from source |
| clock | 82 `DEV_SM_CLK_DISP3PIX` | `dev_sm_clock.h`:151 | same | read from source |
| clock | 62 `DEV_SM_CLK_CAMAPB` | `dev_sm_clock.h`:131 | same | read from source |
| clock | 66 `DEV_SM_CLK_MIPIPHYCFG` | `dev_sm_clock.h`:135 | same | read from source |
| clock | 67 `DEV_SM_CLK_MIPIPHYPLLBYPASS` | `dev_sm_clock.h`:136 | same | read from source |
| clock | 68 `DEV_SM_CLK_MIPIPHYPLLREF` | `dev_sm_clock.h`:137 | same | read from source |
| clock | 69 `DEV_SM_CLK_MIPITESTBYTE` | `dev_sm_clock.h`:138 | same | read from source |
| power domain | 13 `DEV_SM_PD_DISPLAY` | `dev_sm_power.h`:84 | same | read from source |
| power domain | 3 `DEV_SM_PD_CAMERA` | `dev_sm_power.h`:74 | same | read from source |
| power domain | 17 `DEV_SM_PD_M7` | `dev_sm_power.h`:88 | same | read from source |
| perf domain | 12 `DEV_SM_PERF_DISP` (`12U`; `DEV_SM_NUM_PERF` `13U`) | `dev_sm_perf.h`:76 (`:58`) | same | read from source |

Result: every display clock, power-domain and performance-domain ID of §3
that the SM defines is the **same** in the Toradex fork at `9e5555333eb2`: same
value, same name, same line. No ID is different. The two "not SCMI" rows of §3
have no SM define and none was found in the fork's `dev_sm_clock.h` source and root lists
(the fork's last-clock comment `DEV_SM_CLK_GPU_CGC` is a multi-line define at
line 255; its value 174 was not recomputed). The comparison covers only the listed defines. Read from source.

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

## 7. Not checked

- Toradex fork headers: **read** on 2026-11-30 (§3.1), at the full commit
  `9e5555333eb27c75dc670945443a13dfc2760f16` of <https://git.toradex.com/imx-sm-toradex.git>; all display IDs the SM defines are the same
  as NXP's. Still not read: the fork's other SM files and its `.cfg`
  resolution of `CLOCK_ROOT_*` / `PWR_MIX_SLICE_IDX_*` (comment values used).
- The Toradex kernel (`linux-toradex`, 6.6.157-7.8.0 on the board): its
  `fsl,imx95-clock.h` and `fsl,imx95-power.h` were not read; the linux-imx
  column is NXP's tag. **Left open** by this pass.
- imx-sm line numbers: counted by a page fetcher on two reads, not by
  `grep -n` on a local tree (a network fetch into a local copy was refused
  on this node). The values come from the `/*!< N: ... */` comments; the
  macros behind them (`CLOCK_SRC_*`, `CLOCK_ROOT_*`, `CLOCK_NUM_SRC`,
  `PWR_MIX_SLICE_IDX_*`) were not followed into their headers, so the
  comment values were not recomputed.
- imx-sm `rel_imx_sm_2026q3` (`eec232878ab7`) and Zephyr `main`: not
  compared. Whether 77 and 79 are still reserved there, or whether a Zephyr
  perf binding exists, is not known.
- Reset IDs: out of scope here; see
  [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) and
  [imx95-display-resets.md](imx95-display-resets.md).
- No ID was read back from a running SM over SCMI; nothing was observed on
  hardware.
