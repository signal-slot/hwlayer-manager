/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * i.MX95 LDB / LVDS display bridge: driver skeleton for Zephyr on the
 * Cortex-M7 (docs/imx95-m7-ldb-driver.md). Not run on hardware.
 *
 * Single link only. The sequence follows the Linux drivers named in
 * imx95_ldb_regs.h, in the order proposed by the design note, section 5.3.
 * The init function touches no hardware.
 */

#define DT_DRV_COMPAT nxp_imx95_ldb

#include <errno.h>

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/kernel.h>
#include <zephyr/logging/log.h>
#include <zephyr/sys/util.h>

#ifdef CONFIG_IMX95_LDB_HW_ACCESS
#include <zephyr/drivers/clock_control.h>
#include <zephyr/sys/sys_io.h>
#endif

#include <imx95_ldb.h>

#include "imx95_ldb_regs.h"

LOG_MODULE_REGISTER(imx95_ldb, CONFIG_IMX95_LDB_LOG_LEVEL);

struct imx95_ldb_config {
	uintptr_t lvds_csr;
	uintptr_t dispmix_csr;
	uint32_t pixel_clock_hz;
	struct imx95_ldb_link link;
	uint8_t dpu_stream;
	uint8_t phy_cc_adj;
	uint8_t phy_pre_emph_adj;
	uint32_t phy_ch_en;
#ifdef CONFIG_IMX95_LDB_HW_ACCESS
	const struct device *apb_clk_dev;
	clock_control_subsys_t apb_clk;
	const struct device *ldbpll_clk_dev;
	clock_control_subsys_t ldbpll_clk;
#endif
};

struct imx95_ldb_data {
	struct imx95_ldb_plan plan;
	bool prepared;
};

int imx95_ldb_ctrl_word(const struct imx95_ldb_link *link, uint32_t *word)
{
	uint32_t w;

	if (link == NULL || word == NULL || link->channel > 1) {
		return -EINVAL;
	}
	if (link->data_width != 18 && link->data_width != 24) {
		return -EINVAL;
	}
	/* Linux has no 18-bit JEIDA format (imx95_ldb_bus_output_fmts). */
	if (link->mapping == IMX95_LDB_MAPPING_JEIDA && link->data_width != 24) {
		return -EINVAL;
	}

	/* imx95_ldb_bridge_mode_set: always set. */
	w = LDB_VSYNC_ADJ_EN;

	if (link->channel == 0) {
		/* imx95_ldb_bridge_atomic_enable: channel 0 from DI0. */
		w |= LDB_CH0_MODE_EN_TO_DI0;
		/* ldb_bridge_mode_set_helper */
		if (link->data_width == 24) {
			w |= LDB_DATA_WIDTH_CH0_24;
		}
		if (link->mapping == IMX95_LDB_MAPPING_JEIDA) {
			w |= LDB_BIT_MAP_CH0_JEIDA;
		}
		/* imx95_ldb_bridge_mode_set */
		if (link->vsync_active_low) {
			w |= LDB_DI0_VS_POL_ACT_LOW;
		}
		if (link->hsync_active_low) {
			w |= LDB_DI0_HS_POL_ACT_LOW;
		}
	} else {
		/* Single link: channel 1 from DI1. */
		w |= LDB_CH1_MODE_EN_TO_DI1;
		if (link->data_width == 24) {
			w |= LDB_DATA_WIDTH_CH1_24;
		}
		if (link->mapping == IMX95_LDB_MAPPING_JEIDA) {
			w |= LDB_BIT_MAP_CH1_JEIDA;
		}
		if (link->vsync_active_low) {
			w |= LDB_DI1_VS_POL_ACT_LOW;
		}
		if (link->hsync_active_low) {
			w |= LDB_DI1_HS_POL_ACT_LOW;
		}
	}

	*word = w;
	return 0;
}

int imx95_ldb_phy_init_word(uint8_t cc_adj, uint8_t pre_emph_adj, uint32_t *word)
{
	if (word == NULL || cc_adj > 7 || pre_emph_adj > 7) {
		return -EINVAL;
	}

	/* imx8mp_lvds_phy_init: CC_ADJ(0x2) | PRE_EMPH_EN | PRE_EMPH_ADJ(0x3) */
	*word = PHY_CC_ADJ(cc_adj) | PHY_PRE_EMPH_EN | PHY_PRE_EMPH_ADJ(pre_emph_adj);
	return 0;
}

int imx95_ldb_get_plan(const struct device *dev, struct imx95_ldb_plan *plan)
{
	const struct imx95_ldb_data *data = dev->data;

	if (plan == NULL) {
		return -EINVAL;
	}

	*plan = data->plan;
	return 0;
}

static int imx95_ldb_init(const struct device *dev)
{
	const struct imx95_ldb_config *cfg = dev->config;
	struct imx95_ldb_data *data = dev->data;
	struct imx95_ldb_plan *plan = &data->plan;
	uint8_t ch = cfg->link.channel;
	uint8_t stream = cfg->dpu_stream;
	int ret;

	plan->lvds_csr_base = cfg->lvds_csr;
	plan->dispmix_csr_base = cfg->dispmix_csr;
	plan->channel = ch;
	plan->dpu_stream = stream;
	plan->pixel_clock_hz = cfg->pixel_clock_hz;

	/*
	 * Single link: the PHY clock is the LDB PLL undivided and the pixel
	 * clock is the LDB PLL / 7 (ldb_pll_div7). 7 x a pixel clock above
	 * about 613 MHz does not fit 32 bits; Linux rejects more than 165 MHz
	 * on a single link anyway (imx95_ldb_bridge_mode_valid).
	 */
	if (cfg->pixel_clock_hz == 0 || cfg->pixel_clock_hz > 165000000U) {
		LOG_ERR("pixel clock %u Hz out of range", cfg->pixel_clock_hz);
		return -EINVAL;
	}
	plan->ldbpll_hz = 7U * cfg->pixel_clock_hz;

	ret = imx95_ldb_ctrl_word(&cfg->link, &plan->ldb_ctrl);
	if (ret < 0) {
		LOG_ERR("unsupported mapping/width for channel %u", ch);
		return ret;
	}

	ret = imx95_ldb_phy_init_word(cfg->phy_cc_adj, cfg->phy_pre_emph_adj,
				      &plan->phy_ctrl_init);
	if (ret < 0) {
		return ret;
	}

	/* Channel n uses DI n in single-link mode, so both gates share n. */
	plan->phy_clk_ctrl_clear = LVDS_PHY_DIV2 | LVDS_CH_GATE_OFF(ch) | LVDS_DI_GATE_OFF(ch);
	plan->phy_ctrl_offset = LVDS_PHY_CTRL(ch);
	plan->phy_ch_en = cfg->phy_ch_en;

	/*
	 * TODO (design note 3.4): whether the LDB input index must equal the
	 * DPU stream index is not settled. Linux feeds stream 0 to channel 0.
	 */
	plan->clock_ctrl_mask = DISPMIX_ENGINE_SEL_MASK(stream);
	plan->clock_ctrl_value = DISPMIX_ENGINE_SEL_LDB(stream);
	plan->pixel_link_valid = PL_VALID(stream);
	plan->pixel_link_enable = PL_ENABLE(stream);

	return 0;
}

#ifdef CONFIG_IMX95_LDB_HW_ACCESS

static void ldb_update(uintptr_t addr, uint32_t clear, uint32_t set)
{
	sys_write32((sys_read32(addr) & ~clear) | set, addr);
}

int imx95_ldb_prepare(const struct device *dev)
{
	const struct imx95_ldb_config *cfg = dev->config;
	struct imx95_ldb_data *data = dev->data;
	const struct imx95_ldb_plan *plan = &data->plan;
	int ret;

	/*
	 * TODO: the DISPLAY power domain is not switched here. The node may
	 * carry power-domains, but who may switch the domain is the System
	 * Manager question the design note leaves open (section 4.2).
	 */

	if (cfg->apb_clk_dev != NULL) {
		if (!device_is_ready(cfg->apb_clk_dev)) {
			return -ENODEV;
		}
		ret = clock_control_on(cfg->apb_clk_dev, cfg->apb_clk);
		if (ret < 0) {
			LOG_ERR("apb clock: %d", ret);
			return ret;
		}
	}

	/*
	 * TODO: the LDB PLL rate is not set. The SCMI set_rate argument form
	 * has to be checked first (design note 4.1), and the VCO/PLL pair for
	 * a given pixel clock was not read. The rate is only read back, which
	 * also covers the case where an SCMI enable reports success without
	 * acting.
	 */
	if (cfg->ldbpll_clk_dev != NULL) {
		uint32_t rate = 0;

		if (!device_is_ready(cfg->ldbpll_clk_dev)) {
			return -ENODEV;
		}
		ret = clock_control_get_rate(cfg->ldbpll_clk_dev, cfg->ldbpll_clk, &rate);
		if (ret < 0) {
			LOG_ERR("ldbpll rate: %d", ret);
			return ret;
		}
		if (rate != plan->ldbpll_hz) {
			LOG_ERR("ldbpll is %u Hz, need %u Hz", rate, plan->ldbpll_hz);
			return -ERANGE;
		}
	} else {
		LOG_WRN("no ldbpll clock in devicetree; rate not checked");
	}

	/* Design note 5.3 step 2. */
	sys_write32(0, plan->lvds_csr_base + LDB_CTRL);
	sys_write32(plan->phy_ctrl_init, plan->lvds_csr_base + plan->phy_ctrl_offset);
	ldb_update(plan->lvds_csr_base + LVDS_PHY_CLK_CTRL, plan->phy_clk_ctrl_clear, 0);

	/* Step 3: display engine clock from the LDB PLL, interleaver bypass. */
	ldb_update(plan->dispmix_csr_base + DISPMIX_CLOCK_CTRL, plan->clock_ctrl_mask,
		   plan->clock_ctrl_value);
	sys_write32(0, plan->dispmix_csr_base + DISPMIX_PIXEL_INTERLEAVER_CTRL);

	data->prepared = true;
	return 0;
}

int imx95_ldb_enable(const struct device *dev)
{
	struct imx95_ldb_data *data = dev->data;
	const struct imx95_ldb_plan *plan = &data->plan;
	uintptr_t phy = plan->lvds_csr_base + plan->phy_ctrl_offset;
	uint32_t val;
	bool bg_en;

	if (plan->phy_ch_en == 0) {
		LOG_ERR("nxp,phy-ch-en-bit missing; refusing to power the PHY");
		return -ENOTSUP;
	}
	if (!data->prepared) {
		return -EPERM;
	}

	/* Step 5, imx95_pl_bridge_enable: VALID, then ENABLE. */
	ldb_update(plan->dispmix_csr_base + DISPMIX_PIXEL_LINK_CTRL, 0, plan->pixel_link_valid);
	ldb_update(plan->dispmix_csr_base + DISPMIX_PIXEL_LINK_CTRL, 0, plan->pixel_link_enable);

	/* Step 6, imx8mp_lvds_phy_power_on. */
	val = sys_read32(phy);
	bg_en = (val & PHY_BG_EN) != 0;
	val |= PHY_BG_EN;
	val &= ~PHY_DISABLE_LVDS;
	sys_write32(val, phy);
	if (!bg_en) {
		k_busy_wait(PHY_BANDGAP_WAIT_US);
	}
	sys_write32(sys_read32(phy) | plan->phy_ch_en, phy);
	k_busy_wait(PHY_SETTLE_WAIT_US);

	/* ldb_bridge_enable_helper: the whole control word, once. */
	sys_write32(plan->ldb_ctrl, plan->lvds_csr_base + LDB_CTRL);

	return 0;
}

int imx95_ldb_disable(const struct device *dev)
{
	struct imx95_ldb_data *data = dev->data;
	const struct imx95_ldb_plan *plan = &data->plan;
	uintptr_t phy = plan->lvds_csr_base + plan->phy_ctrl_offset;
	uint32_t mode_mask = plan->channel == 0 ? LDB_CH0_MODE_EN_MASK : LDB_CH1_MODE_EN_MASK;
	uint32_t val;

	if (!data->prepared) {
		return -EALREADY;
	}

	/* ldb_bridge_disable_helper: clear the channel mode. */
	sys_write32(plan->ldb_ctrl & ~mode_mask, plan->lvds_csr_base + LDB_CTRL);

	/* imx8mp_lvds_phy_power_off: two writes. */
	val = sys_read32(phy) & ~PHY_BG_EN;
	sys_write32(val, phy);
	val = sys_read32(phy) & ~plan->phy_ch_en;
	val |= PHY_DISABLE_LVDS;
	sys_write32(val, phy);

	/* imx95_ldb_bridge_atomic_disable: gate the channel and DI clocks. */
	ldb_update(plan->lvds_csr_base + LVDS_PHY_CLK_CTRL, 0,
		   plan->phy_clk_ctrl_clear & ~LVDS_PHY_DIV2);

	/*
	 * imx95_pl_bridge_disable: ENABLE, then VALID. Where Linux's bridge
	 * chain puts this relative to the LDB disable was not read.
	 */
	ldb_update(plan->dispmix_csr_base + DISPMIX_PIXEL_LINK_CTRL, plan->pixel_link_enable, 0);
	ldb_update(plan->dispmix_csr_base + DISPMIX_PIXEL_LINK_CTRL, plan->pixel_link_valid, 0);

	/*
	 * The apb clock stays on and the display engine clock selector stays
	 * as set: the display controller shares both.
	 */
	data->prepared = false;
	return 0;
}

#else /* !CONFIG_IMX95_LDB_HW_ACCESS */

int imx95_ldb_prepare(const struct device *dev)
{
	ARG_UNUSED(dev);
	return -ENOTSUP;
}

int imx95_ldb_enable(const struct device *dev)
{
	ARG_UNUSED(dev);
	return -ENOTSUP;
}

int imx95_ldb_disable(const struct device *dev)
{
	ARG_UNUSED(dev);
	return -ENOTSUP;
}

#endif /* CONFIG_IMX95_LDB_HW_ACCESS */

/* The display-timings child of the display controller the node points at. */
#define LDB_TIMINGS(n) DT_CHILD(DT_INST_PHANDLE(n, nxp_dc), display_timings)

/* Fields taken from the (single) enabled channel child. */
#define LDB_CHANNEL_FIELDS(ch)                                                                     \
	.link.channel = DT_REG_ADDR(ch),                                                           \
	.link.data_width = DT_PROP(ch, data_width),                                                \
	.link.mapping = DT_ENUM_IDX(ch, data_mapping),                                             \
	.phy_cc_adj = DT_PROP(ch, nxp_phy_cc_adj),                                                 \
	.phy_pre_emph_adj = DT_PROP(ch, nxp_phy_pre_emph_adj),                                     \
	.phy_ch_en = COND_CODE_1(DT_NODE_HAS_PROP(ch, nxp_phy_ch_en_bit),                          \
				 (BIT(DT_PROP(ch, nxp_phy_ch_en_bit))), (0)),

#define LDB_CLOCK_DEV(n, clk)                                                                      \
	COND_CODE_1(DT_INST_CLOCKS_HAS_NAME(n, clk),                                               \
		    (DEVICE_DT_GET(DT_INST_CLOCKS_CTLR_BY_NAME(n, clk))), (NULL))
/* "name" is the cell of an arm,scmi-clock specifier: the SCMI clock ID. */
#define LDB_CLOCK_ID(n, clk)                                                                       \
	COND_CODE_1(DT_INST_CLOCKS_HAS_NAME(n, clk),                                               \
		    ((clock_control_subsys_t)DT_INST_CLOCKS_CELL_BY_NAME(n, clk, name)), (NULL))

#define LDB_CLOCK_FIELDS(n)                                                                        \
	IF_ENABLED(CONFIG_IMX95_LDB_HW_ACCESS,                                                     \
		   (.apb_clk_dev = LDB_CLOCK_DEV(n, apb),                                          \
		    .apb_clk = LDB_CLOCK_ID(n, apb),                                               \
		    .ldbpll_clk_dev = LDB_CLOCK_DEV(n, ldbpll),                                    \
		    .ldbpll_clk = LDB_CLOCK_ID(n, ldbpll),))

#define IMX95_LDB_DEVICE(n)                                                                        \
	BUILD_ASSERT(DT_INST_CHILD_NUM_STATUS_OKAY(n) == 1,                                        \
		     "nxp,imx95-ldb: exactly one channel must be enabled (no dual link)");         \
	BUILD_ASSERT(DT_NODE_EXISTS(LDB_TIMINGS(n)),                                               \
		     "nxp,imx95-ldb: the nxp,dc node needs a display-timings child");              \
	static const struct imx95_ldb_config imx95_ldb_config_##n = {                              \
		.lvds_csr = DT_INST_REG_ADDR_BY_NAME(n, lvds),                                \
		.dispmix_csr = DT_INST_REG_ADDR_BY_NAME(n, dispmix),                          \
		.pixel_clock_hz = DT_PROP(LDB_TIMINGS(n), clock_frequency),                        \
		.link.hsync_active_low = DT_PROP(LDB_TIMINGS(n), hsync_active) == 0,               \
		.link.vsync_active_low = DT_PROP(LDB_TIMINGS(n), vsync_active) == 0,               \
		.dpu_stream = DT_INST_PROP(n, nxp_dpu_stream),                                     \
		DT_INST_FOREACH_CHILD_STATUS_OKAY(n, LDB_CHANNEL_FIELDS)                           \
		LDB_CLOCK_FIELDS(n)                                                                \
	};                                                                                         \
	static struct imx95_ldb_data imx95_ldb_data_##n;                                           \
	DEVICE_DT_INST_DEFINE(n, imx95_ldb_init, NULL, &imx95_ldb_data_##n,                        \
			      &imx95_ldb_config_##n, POST_KERNEL,                                  \
			      CONFIG_IMX95_LDB_INIT_PRIORITY, NULL);

DT_INST_FOREACH_STATUS_OKAY(IMX95_LDB_DEVICE)
