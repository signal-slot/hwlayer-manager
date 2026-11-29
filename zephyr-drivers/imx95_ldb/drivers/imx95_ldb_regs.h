/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Register offsets and bits of the i.MX95 LVDS route.
 *
 * Every value below is taken from NXP linux-imx, tag lf-6.6.52-2.2.2 (commit
 * 5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc), from the file named beside it.
 * The names are Linux's. The i.MX95 reference manual was not read, so none
 * of this is checked against the hardware specification.
 */

#ifndef HWLM_IMX95_LDB_REGS_H_
#define HWLM_IMX95_LDB_REGS_H_

#include <zephyr/sys/util.h>

/*
 * LVDS CSR block (Linux: fsl,imx95-dispmix-lvds-csr).
 */

/* drivers/gpu/drm/bridge/imx/imx95-ldb.c: LVDS_PHY_CLK_CTRL, LVDS_PHY_DIV2 */
#define LVDS_PHY_CLK_CTRL 0x00
#define LVDS_PHY_DIV2     BIT(0)
/*
 * drivers/clk/imx/imx95-blk-ctrl.c, lvds_clk_dev_data: lvds_ch0_gate and
 * lvds_ch1_gate are bits 1 and 2, lvds_di0_gate and lvds_di1_gate bits 3 and
 * 4, all CLK_GATE_SET_TO_DISABLE: a set bit stops the clock.
 */
#define LVDS_CH_GATE_OFF(ch) BIT(1 + (ch))
#define LVDS_DI_GATE_OFF(di) BIT(3 + (di))

/* imx95-ldb.c, imx95_ldb_probe: ctrl_reg = 0x4 */
#define LDB_CTRL 0x04
/* drivers/gpu/drm/bridge/imx/imx-ldb-helper.h */
#define LDB_CH0_MODE_EN_TO_DI0 BIT(0)
#define LDB_CH0_MODE_EN_MASK   (3 << 0)
#define LDB_CH1_MODE_EN_TO_DI1 (3 << 2)
#define LDB_CH1_MODE_EN_MASK   (3 << 2)
#define LDB_DATA_WIDTH_CH0_24  BIT(5)
#define LDB_BIT_MAP_CH0_JEIDA  BIT(6)
#define LDB_DATA_WIDTH_CH1_24  BIT(7)
#define LDB_BIT_MAP_CH1_JEIDA  BIT(8)
#define LDB_DI0_VS_POL_ACT_LOW BIT(9)
#define LDB_DI1_VS_POL_ACT_LOW BIT(10)
/* imx95-ldb.c */
#define LDB_DI0_HS_POL_ACT_LOW BIT(13)
#define LDB_DI1_HS_POL_ACT_LOW BIT(14)
#define LDB_VSYNC_ADJ_EN       BIT(19)

/*
 * drivers/phy/freescale/phy-fsl-imx8mp-lvds.c, imx8mp_lvds_phy_devdata:
 * lvds_ctrl is 0x8 for fsl,imx95-lvds0-phy and 0xc for fsl,imx95-lvds1-phy.
 */
#define LVDS_PHY_CTRL(ch) (0x08 + 4 * (ch))
/* Same file. */
#define PHY_CC_ADJ(n)       (((n) & 0x7) << 11)
#define PHY_PRE_EMPH_ADJ(n) (((n) & 0x7) << 5)
#define PHY_PRE_EMPH_EN     BIT(4)
#define PHY_BG_EN           BIT(2)
#define PHY_DISABLE_LVDS    BIT(1)
/*
 * CH_EN(id) is BIT(id) in that file, with id read from the "reg" of a child
 * of the PHY node. TODO: which id the i.MX95 uses was not read (bit 1 would
 * be DISABLE_LVDS), so the bit comes from the devicetree property
 * nxp,phy-ch-en-bit and has no default.
 */

/* imx8mp_lvds_phy_power_on: usleep_range(15, 20) and usleep_range(5, 10) */
#define PHY_BANDGAP_WAIT_US 20
#define PHY_SETTLE_WAIT_US  10

/*
 * Display-mix CSR block (Linux: fsl,imx95-dispmix-csr).
 */

/*
 * imx95-blk-ctrl.c, dispmix_csr_clk_dev_data: disp_engine0_sel is bits [1:0]
 * and disp_engine1_sel bits [3:2] of offset 0; parent 2 is ldb_pll_div7.
 */
#define DISPMIX_CLOCK_CTRL        0x00
#define DISPMIX_ENGINE_SEL_MASK(s) (0x3 << (2 * (s)))
#define DISPMIX_ENGINE_SEL_LDB(s)  (0x2 << (2 * (s)))

/*
 * Offset 0x4, written 0 for bypass. Taken from docs/imx95-m7-ldb-driver.md
 * section 3.2 (its reading of imx95-pixel-interleaver.c); that file was not
 * re-read for this module.
 */
#define DISPMIX_PIXEL_INTERLEAVER_CTRL 0x04

/* drivers/gpu/drm/bridge/imx/imx95-pixel-link.c: CTRL, PL_VALID, PL_ENABLE */
#define DISPMIX_PIXEL_LINK_CTRL 0x08
#define PL_VALID(n)             BIT(1 + 4 * (n))
#define PL_ENABLE(n)            BIT(4 * (n))

#endif /* HWLM_IMX95_LDB_REGS_H_ */
