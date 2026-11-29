/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * i.MX95 LDB / LVDS display bridge: driver skeleton for Zephyr on the
 * Cortex-M7. Design: docs/imx95-m7-ldb-driver.md. Not run on hardware.
 */

#ifndef HWLM_IMX95_LDB_H_
#define HWLM_IMX95_LDB_H_

#include <stdbool.h>
#include <stdint.h>

#include <zephyr/device.h>

#ifdef __cplusplus
extern "C" {
#endif

/** LVDS bit mapping of a channel. */
enum imx95_ldb_mapping {
	IMX95_LDB_MAPPING_SPWG = 0,
	IMX95_LDB_MAPPING_JEIDA = 1,
};

/** What one single-link channel needs; input of the word builders. */
struct imx95_ldb_link {
	uint8_t channel;                /**< 0 or 1 */
	uint8_t data_width;             /**< 18 or 24 */
	enum imx95_ldb_mapping mapping;
	bool hsync_active_low;
	bool vsync_active_low;
};

/**
 * The register words the driver would write for the devicetree instance.
 * Offsets are relative to the two blocks of the node's reg property.
 */
struct imx95_ldb_plan {
	uintptr_t lvds_csr_base;
	uintptr_t dispmix_csr_base;

	uint8_t channel;
	uint8_t dpu_stream;

	/** Pixel clock from the display controller's display-timings, Hz. */
	uint32_t pixel_clock_hz;
	/** Rate the LDB PLL must have for a single link: 7 x pixel clock. */
	uint32_t ldbpll_hz;

	/** LVDS CSR offset 0x0: bits to clear so the channel is clocked. */
	uint32_t phy_clk_ctrl_clear;
	/** LVDS CSR offset 0x4: the whole LDB control word at enable. */
	uint32_t ldb_ctrl;
	/** Offset of this channel's PHY control word in the LVDS CSR. */
	uint32_t phy_ctrl_offset;
	/** PHY control word written before power-on. */
	uint32_t phy_ctrl_init;
	/** PHY channel-enable bit mask; 0 when the devicetree does not give it. */
	uint32_t phy_ch_en;

	/** Display-mix CSR offset 0x0: mask and value of the clock selector. */
	uint32_t clock_ctrl_mask;
	uint32_t clock_ctrl_value;
	/** Display-mix CSR offset 0x8: pixel link VALID and ENABLE bits. */
	uint32_t pixel_link_valid;
	uint32_t pixel_link_enable;
};

/**
 * LDB control word (LVDS CSR offset 0x4) of a single-link channel, built the
 * way the Linux driver builds it. Returns -EINVAL for a combination Linux
 * does not have (channel above 1, a width other than 18 or 24, JEIDA with 18
 * bits).
 */
int imx95_ldb_ctrl_word(const struct imx95_ldb_link *link, uint32_t *word);

/**
 * PHY control word written before power-on (Linux imx8mp_lvds_phy_init).
 * Both arguments are 3-bit fields; -EINVAL above 7.
 */
int imx95_ldb_phy_init_word(uint8_t cc_adj, uint8_t pre_emph_adj, uint32_t *word);

/** Copy the plan of a device. Touches no hardware. */
int imx95_ldb_get_plan(const struct device *dev, struct imx95_ldb_plan *plan);

/**
 * Steps before the display controller starts: LDB control word cleared, PHY
 * control word, clock gates of the channel opened, display engine clock set
 * to the LDB PLL, pixel interleaver in bypass.
 *
 * Returns -ENOTSUP without CONFIG_IMX95_LDB_HW_ACCESS, -ERANGE when the LDB
 * PLL does not run at 7 x the pixel clock (this driver does not set it).
 */
int imx95_ldb_prepare(const struct device *dev);

/**
 * Steps after the display controller runs: pixel link, PHY power-on, LDB
 * control word.
 *
 * Returns -ENOTSUP without CONFIG_IMX95_LDB_HW_ACCESS or when the devicetree
 * does not give the PHY channel-enable bit.
 */
int imx95_ldb_enable(const struct device *dev);

/** Reverse of imx95_ldb_enable() and imx95_ldb_prepare(). */
int imx95_ldb_disable(const struct device *dev);

#ifdef __cplusplus
}
#endif

#endif /* HWLM_IMX95_LDB_H_ */
