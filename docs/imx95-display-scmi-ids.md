# i.MX95 display path: SCMI clock and power-domain IDs (NXP imx-sm vs Zephyr v4.5.0)

Date of this reading: 2026-11-30. Every row below is **read from source**: the
header lines were read on that date at the pins in the last column. Nothing here
was observed on a board. No hardware claim is made.

Scope is the ID table only: which SCMI clock ID and which SCMI power-domain ID
each display-path name has in NXP's System Manager (SM) headers and in Zephyr's
mimx95 devicetree binding headers, and whether they match. Who may *use* an ID
(SM permissions) is in [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) and is not
repeated here.

## Pins

| Label | Source | Pin |
|---|---|---|
| SM | https://github.com/nxp-imx/imx-sm | tag `rel_imx_sm_2025q3` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (as recorded in [imx95-source-pins.md](imx95-source-pins.md) section 1.1); files read: `devices/MIMX95/sm/dev_sm_clock.h`, `devices/MIMX95/sm/dev_sm_power.h`, fetched as raw files at that commit |
| ZEP | https://github.com/zephyrproject-rtos/zephyr | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`; files read: `include/zephyr/dt-bindings/clock/imx95_clock.h`, `include/zephyr/dt-bindings/power/imx95_power.h` (local checkout whose HEAD is that commit) |
| LNX | https://github.com/nxp-imx/linux-imx | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`; files read: `include/dt-bindings/clock/fsl,imx95-clock.h`, `include/dt-bindings/power/fsl,imx95-power.h` (local checkout whose HEAD is that commit) |

The SM numbers are given in the header's own comments (`/*!< 80: DISP1PIX root */`);
the macros are `CLOCK_ROOT_x + CLOCK_NUM_SRC`. Zephyr and Linux write the same
IDs as `IMX95_CCM_NUM_CLK_SRC + n` with `IMX95_CCM_NUM_CLK_SRC` = 41
(ZEP `imx95_clock.h:51`, LNX `fsl,imx95-clock.h:50`), so the sum is shown in the
table. Line numbers are those of the pinned files.

## Table

"Match" compares the numeric ID of the SM with the Zephyr one. The Linux column
is an extra cross-check (read from source, same date).

| Name | ID in imx-sm | ID in Zephyr v4.5.0 | Linux (linux-imx) | Match (SM = Zephyr) | Source (URL and pin) | Tag |
|---|---|---|---|---|---|---|
| `DISPAPB` (display APB clock, root) | 75, `DEV_SM_CLK_DISPAPB`, `dev_sm_clock.h:144` | `IMX95_CLK_DISPAPB` = 41+34 = 75, `imx95_clock.h:87` | 75, `fsl,imx95-clock.h:86` | yes | SM: https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_clock.h; ZEP: https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/clock/imx95_clock.h | read from source |
| `DISPAXI` (display AXI, root) | 76, `:145` | 41+35 = 76, `:88` | 76, `:87` | yes | same as `DISPAPB` | read from source |
| `DISPOCRAM` (display OCRAM, root) | 78, `:147` | 41+37 = 78, `:90` | 78, `:89` | yes | same as `DISPAPB` | read from source |
| `DISP1PIX` (DPU pixel clock 1, root) | 80, `:149` | 41+39 = 80, `:92` | 80, `:91` | yes | same as `DISPAPB` | read from source |
| `DISP2PIX` (pixel clock 2, root) | 81, `:150` | 41+40 = 81, `:93` | 81, `:92` | yes | same as `DISPAPB` | read from source |
| `DISP3PIX` (pixel clock 3, root) | 82, `:151` | 41+41 = 82, `:94` | 82, `:93` | yes | same as `DISPAPB` | read from source |
| ID 77 | `DEV_SM_CLK_RESERVED77`, `:146` (reserved) | `IMX95_CLK_DISPDP` = 41+36 = 77, `:89` | `IMX95_CLK_DISPDP`, `:88` | **no** (ID agrees, name does not: SM reserves it) | same as `DISPAPB` | read from source |
| ID 79 | `DEV_SM_CLK_RESERVED79`, `:148` (reserved) | `IMX95_CLK_DISPUSB31` = 41+38 = 79, `:91` | `IMX95_CLK_DISPUSB31`, `:90` | **no** (same reason) | same as `DISPAPB` | read from source |
| `LDBPLL_VCO` (LDB PLL VCO, clock source) | 37, `DEV_SM_CLK_LDBPLL_VCO`, `:105` | `IMX95_CLK_LDBPLL_VCO` = 37, `:46` | 37, `:45` | yes | same as `DISPAPB` | read from source |
| `LDBPLL` (LDB PLL, clock source; LVDS pixel parent) | 38, `DEV_SM_CLK_LDBPLL`, `:106` | `IMX95_CLK_LDBPLL` = 38, `:47` | 38, `:46` | yes | same as `DISPAPB` | read from source |
| `CAMAPB` (camera APB, root; used by the DSI/pixel-link path, not LVDS) | 62, `:131` | 41+21 = 62, `:74` | 62, `:73` | yes | same as `DISPAPB` | read from source |
| Power domain `DISPLAY` (display mix, powers DPU, LDB and the display CSR blocks) | 13, `DEV_SM_PD_DISPLAY`, `dev_sm_power.h:84` | `IMX95_PD_DISPLAY` = 13, `imx95_power.h:23` | 13, `fsl,imx95-power.h:22` | yes | SM: https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/sm/dev_sm_power.h; ZEP: https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/include/zephyr/dt-bindings/power/imx95_power.h | read from source |
| Power domain `CAMERA` (DSI path only) | 3, `DEV_SM_PD_CAMERA`, `:74` | `IMX95_PD_CAMERA` = 3, `imx95_power.h:13` | not read (Linux power header line not grepped) | yes | as the `DISPLAY` row | read from source |
| Display CSR / block control (`dispmix_csr`, `lvds_csr`) | **no SCMI ID**: no `DEV_SM_CLK_*` or `DEV_SM_PD_*` name for these blocks in the two SM files | **none**: no such name in the Zephyr clock or power binding | clock-provider indices 0-4 (`IMX95_CLK_DISPMIX_ENG0/1_SEL` = 0, 1; `LVDS_PHY_DIV` = 0; `LVDS_CH0/1_GATE` = 1, 2; `PIX_DI0/1_GATE` = 3, 4), `fsl,imx95-clock.h:191-199` | n/a (not an SCMI ID on either side) | LNX: https://github.com/nxp-imx/linux-imx/blob/lf-6.6.52-2.2.2/include/dt-bindings/clock/fsl,imx95-clock.h | read from source |
| LDB pixel / serial gates (LVDS channel gates, pixel-input gates) | no SM ID (see the CSR row) | none | provider indices 1-4 of `lvds_csr` (same lines) | n/a | as the CSR row | read from source |

Reading the table:

- Every display clock the DPU node needs (`DISPAPB`, `DISPAXI`, `DISPOCRAM`,
  `DISP1PIX`) and the LDB PLL pair have the same numeric ID in the SM and in
  Zephyr v4.5.0. The only name-level differences are IDs 77 and 79, which the SM
  reserves and the two DT bindings name `DISPDP` and `DISPUSB31`.
- The LVDS pixel clock the DPU takes as "ldb" is a Linux devicetree
  fixed-factor clock, not an SCMI ID, and has no row here.
- LVDS needs one SCMI power domain: `DISPLAY` = 13, equal in all three trees.
- The display CSR and LDB gate/divider bits are display-mix register bits, not
  SCMI clocks, so the table has no SCMI ID for them. The Linux provider indices
  are local to that provider and must not be passed to SCMI.

## Not checked

- Whether the Toradex Verdin SM (`imx-sm-toradex`) changes any of these IDs: its
  `configs/verdin-imx95.cfg` and headers were not read in this item.
- The imx-sm release 2026q3 headers (`rel_imx_sm_2026q3`): only 2025q3 was read.
- Zephyr `main` after v4.5.0: only the v4.5.0 tag was read.
- The Linux `IMX95_PD_CAMERA` value (marked "not read" in the table).
- The SCMI reset IDs (`DEV_SM_RST_*`) and performance domain `IMX95_PERF_DISP`:
  not part of this table.
- Whether the numeric IDs resolve to the names at run time on the board
  (clock-describe over SCMI): not measured, no device used.
- Which of the `dev_sm_clock.h` comments are wrong: the file's GPR_SEL comments
  repeat ID 163 and skip 164; irrelevant to the display IDs, not investigated.
