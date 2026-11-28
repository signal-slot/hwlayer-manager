/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * i.MX95 Cortex-M7: read-only DPU identification / status register probe.
 *
 * Reads a small, fixed set of 32-bit registers of the DPU's ComCtrl unit
 * from the M7 and prints each value. It answers one question for M2 (SoW
 * §5.1, WP3): can the M7 reach the DPU's register block at all under the
 * board's System Manager / TRDC configuration, and what does the block say
 * about itself (IP identifier, interrupt lock and enable/status words, which
 * show whether another core has programmed it)?
 *
 * This file only reads. It contains no register write, it does not enable a
 * clock, a power domain or a reset, and it sends no SCMI request. It does not
 * build or call the Zephyr DPU display driver.
 *
 * A read the TRDC denies may raise a BusFault. The k_sys_fatal_error_handler()
 * override below prints "DPUP: fault" with the register being read, then halts.
 *
 * Output (see README.md):
 *   DPUP: start ...
 *   DPUP: reg <name> 0x<value>      (one line per register)
 *   DPUP: done
 * or, on a fault,
 *   DPUP: fault reason=<n> reg=<name>
 */

#include <stdint.h>

#include <zephyr/kernel.h>
#include <zephyr/fatal.h>
#include <zephyr/version.h>
#include <zephyr/devicetree.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/sys_io.h>
#include <zephyr/sys/barrier.h>

/*
 * DPU base address: the reg property of the upstream devicetree node
 * "dpu: dpu@..." in dts/arm/nxp/imx/nxp_imx95_m7.dtsi (Zephyr v4.5.0,
 * line 1054-1061; docs/imx95-m7-dpu-driver.md §1 cites the same node at its
 * own Zephyr pin). The node is status = "disabled"; devicetree macros exist
 * for disabled nodes too, so no address literal appears here.
 */
#define DPU_NODE DT_NODELABEL(dpu)
BUILD_ASSERT(DT_NODE_EXISTS(DPU_NODE), "no 'dpu' node in the devicetree");
BUILD_ASSERT(DT_NODE_HAS_COMPAT(DPU_NODE, socionext_dpu),
	     "the 'dpu' node is not the socionext,dpu block");

#define DPU_BASE ((mem_addr_t)DT_REG_ADDR(DPU_NODE))

/*
 * Register offsets, from the ComCtrl unit layout of the NXP MCUX DPU HAL that
 * Zephyr's driver builds for the i.MX95 (hal_nxp, the revision Zephyr v4.5.0
 * pins in west.yml:215-216, a8b437ef366ff9a6f9bee3377dc189c4d2623f5b):
 *
 *   mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.c:19-30  typedef DPU_COMCTRL_Type
 *     :21  uint32_t COMCTRL_IPIDENTIFIER;           -> +0x0000
 *     :22  uint8_t  RESERVED_0[4092];
 *     :23  uint32_t IRQ_LOCKUNLOCK;                 -> +0x1000 (not read:
 *                                                      a lock/unlock key
 *                                                      register)
 *     :24  uint32_t IRQ_LOCKSTATUS;                 -> +0x1004
 *     :25  uint32_t IRQ_INTERRUPTENABLE[3];         -> +0x1008, 0x100C, 0x1010
 *     :26  uint32_t IRQ_INTERRUPTPRESET[3];         -> not read
 *     :27  uint32_t IRQ_INTERRUPTCLEAR[3];          -> not read
 *     :28  uint32_t IRQ_INTERRUPTSTATUS[3];         -> +0x102C, 0x1030, 0x1034
 *   mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.h:140
 *     #define DPU_COMCTRL_OFFSET 0x0000U (in the !DPU_USE_GENERATE_HEADER
 *     branch, before the MDR7/MDR5 split at :169, so it holds for the MDR5
 *     layout MIMX9596 M7 selects), so the unit starts at the DPU base.
 *   fsl_dpu.c:1199 / :2232 address IRQ_INTERRUPTENABLE / IRQ_INTERRUPTSTATUS
 *     at base + DPU_COMCTRL_OFFSET.
 *
 * docs/imx95-m7-dpu-driver.md ("What the driver does") cites the same lines
 * (fsl_dpu.c:19-30, :1199, :2232, fsl_dpu.h:140) at hal_nxp 1a8937f3; at
 * a8b437ef the same fields sit at those same lines (checked 2026-11-29).
 *
 * Note: the devicetree reg size of the node is 0x1000, so the IRQ_* words at
 * +0x1000.. lie past it. The HAL addresses them from the same base, which is
 * why they are read here; whether the block decodes them there is what a
 * board run would show (inferred, not checked on hardware).
 */
#define COMCTRL_IPIDENTIFIER        0x0000U
#define IRQ_LOCKSTATUS              0x1004U
#define IRQ_INTERRUPTENABLE(n)      (0x1008U + 4U * (n))
#define IRQ_INTERRUPTSTATUS(n)      (0x102CU + 4U * (n))

struct probe_reg {
	const char *name;
	uint32_t offset;
};

/* Fixed list, read in this order. Reads only; never a read-to-clear word. */
static const struct probe_reg regs[] = {
	{ "comctrl_ipidentifier", COMCTRL_IPIDENTIFIER },
	{ "irq_lockstatus", IRQ_LOCKSTATUS },
	{ "irq_interruptenable0", IRQ_INTERRUPTENABLE(0) },
	{ "irq_interruptenable1", IRQ_INTERRUPTENABLE(1) },
	{ "irq_interruptenable2", IRQ_INTERRUPTENABLE(2) },
	{ "irq_interruptstatus0", IRQ_INTERRUPTSTATUS(0) },
	{ "irq_interruptstatus1", IRQ_INTERRUPTSTATUS(1) },
	{ "irq_interruptstatus2", IRQ_INTERRUPTSTATUS(2) },
};

/* Every offset stays inside the ComCtrl unit (sizeof DPU_COMCTRL_Type is
 * 0x2000: fsl_dpu.c:19-30) and is 32-bit aligned.
 */
#define CHECK_REG(off) BUILD_ASSERT(((off) < 0x2000U) && (((off) & 3U) == 0U))
CHECK_REG(COMCTRL_IPIDENTIFIER);
CHECK_REG(IRQ_LOCKSTATUS);
CHECK_REG(IRQ_INTERRUPTENABLE(2));
CHECK_REG(IRQ_INTERRUPTSTATUS(2));

/* Name of the register being read, for the fault line. */
static const char *volatile current_reg = "none";

void k_sys_fatal_error_handler(unsigned int reason, const struct arch_esf *esf)
{
	ARG_UNUSED(esf);

	printk("DPUP: fault reason=%u reg=%s\n", reason, current_reg);
	k_fatal_halt(reason);
}

int main(void)
{
	printk("DPUP: start hwlm-imx95-m7-dpu-probe read-only, Zephyr %s, %s, "
	       "regs=%u\n",
	       KERNEL_VERSION_STRING, CONFIG_BOARD_TARGET,
	       (unsigned int)ARRAY_SIZE(regs));

	for (size_t i = 0; i < ARRAY_SIZE(regs); i++) {
		uint32_t v;

		current_reg = regs[i].name;
		v = sys_read32(DPU_BASE + regs[i].offset);
		/* Let a BusFault from this read be taken before the name moves on. */
		barrier_dsync_fence_full();
		printk("DPUP: reg %s 0x%08x\n", regs[i].name, v);
	}

	current_reg = "none";
	printk("DPUP: done\n");

	return 0;
}
