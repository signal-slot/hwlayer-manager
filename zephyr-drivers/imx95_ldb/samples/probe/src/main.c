/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Probe sample of the i.MX95 LDB driver skeleton: prints the register plan
 * of the devicetree instance and checks the word builders against words
 * computed by hand from the Linux bit positions. It reads and writes no
 * display register and never calls imx95_ldb_prepare()/enable().
 */

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#include <imx95_ldb.h>

#define LDB_NODE DT_NODELABEL(ldb)

struct word_case {
	struct imx95_ldb_link link;
	int ret;
	uint32_t word;
};

/*
 * Expected words, by hand: VSYNC_ADJ_EN is bit 19 (0x80000). Channel 0 from
 * DI0 is 0x1, 24-bit 0x20, JEIDA 0x40, VS low 0x200, HS low 0x2000.
 * Channel 1 from DI1 is 0xc, 24-bit 0x80, JEIDA 0x100, VS low 0x400, HS low
 * 0x4000.
 */
static const struct word_case cases[] = {
	/* 24-bit SPWG, both syncs active low: the overlay's panel. */
	{{0, 24, IMX95_LDB_MAPPING_SPWG, true, true}, 0, 0x00082221},
	{{0, 18, IMX95_LDB_MAPPING_SPWG, false, false}, 0, 0x00080001},
	{{0, 24, IMX95_LDB_MAPPING_JEIDA, false, true}, 0, 0x00080261},
	{{1, 24, IMX95_LDB_MAPPING_SPWG, true, true}, 0, 0x0008448c},
	{{1, 24, IMX95_LDB_MAPPING_JEIDA, false, false}, 0, 0x0008018c},
	{{0, 18, IMX95_LDB_MAPPING_JEIDA, false, false}, -EINVAL, 0},
	{{2, 24, IMX95_LDB_MAPPING_SPWG, false, false}, -EINVAL, 0},
	{{0, 16, IMX95_LDB_MAPPING_SPWG, false, false}, -EINVAL, 0},
};

static int check_builders(void)
{
	int failed = 0;
	uint32_t word;
	int ret;

	for (size_t i = 0; i < ARRAY_SIZE(cases); i++) {
		word = 0;
		ret = imx95_ldb_ctrl_word(&cases[i].link, &word);
		if (ret != cases[i].ret || (ret == 0 && word != cases[i].word)) {
			printk("LDB: ctrl case %u FAIL ret=%d word=0x%08x\n", (unsigned int)i, ret,
			       word);
			failed++;
		}
	}

	/* CC_ADJ(2) = 0x1000, PRE_EMPH_EN = 0x10, PRE_EMPH_ADJ(3) = 0x60. */
	word = 0;
	ret = imx95_ldb_phy_init_word(2, 3, &word);
	if (ret != 0 || word != 0x00001070) {
		printk("LDB: phy init FAIL ret=%d word=0x%08x\n", ret, word);
		failed++;
	}
	if (imx95_ldb_phy_init_word(8, 3, &word) != -EINVAL) {
		printk("LDB: phy init range FAIL\n");
		failed++;
	}

	return failed;
}

int main(void)
{
	const struct device *dev = DEVICE_DT_GET(LDB_NODE);
	struct imx95_ldb_plan plan;
	int failed;
	int ret;

	printk("LDB: imx95_ldb probe sample (plan only, no register access)\n");

	if (!device_is_ready(dev)) {
		printk("LDB: device not ready\n");
		return 0;
	}

	ret = imx95_ldb_get_plan(dev, &plan);
	if (ret < 0) {
		printk("LDB: get_plan: %d\n", ret);
		return 0;
	}

	printk("LDB: lvds-csr=0x%08lx dispmix-csr=0x%08lx channel=%u dpu-stream=%u\n",
	       (unsigned long)plan.lvds_csr_base, (unsigned long)plan.dispmix_csr_base,
	       plan.channel, plan.dpu_stream);
	printk("LDB: pixel-clock=%u Hz ldbpll-needed=%u Hz\n", plan.pixel_clock_hz,
	       plan.ldbpll_hz);
	printk("LDB: lvds-csr+0x00 clear=0x%08x\n", plan.phy_clk_ctrl_clear);
	printk("LDB: lvds-csr+0x04 ldb-ctrl=0x%08x\n", plan.ldb_ctrl);
	printk("LDB: lvds-csr+0x%02x phy-init=0x%08x ch-en=0x%08x%s\n", plan.phy_ctrl_offset,
	       plan.phy_ctrl_init, plan.phy_ch_en,
	       plan.phy_ch_en == 0 ? " (TODO: bit not known)" : "");
	printk("LDB: dispmix-csr+0x00 mask=0x%08x value=0x%08x\n", plan.clock_ctrl_mask,
	       plan.clock_ctrl_value);
	printk("LDB: dispmix-csr+0x08 valid=0x%08x enable=0x%08x\n", plan.pixel_link_valid,
	       plan.pixel_link_enable);

	failed = check_builders();
	printk("LDB: builders %s (%d failed)\n", failed == 0 ? "PASS" : "FAIL", failed);

	ret = imx95_ldb_prepare(dev);
	if (IS_ENABLED(CONFIG_IMX95_LDB_HW_ACCESS)) {
		/* Never reached in this sample's configuration. */
		printk("LDB: prepare: %d\n", ret);
	} else {
		printk("LDB: prepare: %d (expected %d: register path not compiled)\n", ret,
		       -ENOTSUP);
	}

	return 0;
}
