/*
 * Stands in for hal_nxp's fsl_clock.h when ../rt1170_blend_bench/src/main.c is
 * built for mps2/an500 and run under QEMU. Nothing here describes an RT1170,
 * and no time or cycle count that comes out of it means anything.
 *
 * main.c includes this file after <cmsis_core.h> and all Zephyr headers, so the
 * macros below change the register accesses of main.c only.
 */
#ifndef MPS2_AN500_BLEND_BENCH_FSL_CLOCK_H_
#define MPS2_AN500_BLEND_BENCH_FSL_CLOCK_H_

#include <stdint.h>

#include <zephyr/kernel.h>
#include <cmsis_core.h>

/*
 * The clock. FAKE: the "M7 root clock" is the emulated board's system clock,
 * 25 MHz, which is also the rate of the stand-in counter below.
 */
typedef enum {
	kCLOCK_Root_M7,
} clock_root_t;

static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	ARG_UNUSED(root);
	return (uint32_t)sys_clock_hw_cycles_per_sec();
}

/* From hal_nxp's device files there; main.c only prints it. 0: not provided. */
static const uint32_t SystemCoreClock;

#if defined(CONFIG_MPS2_AN500_BLEND_BENCH_CORE_SHIM)

/*
 * DCB and DWT. QEMU has neither: writes are ignored and every read is 0. Here
 * they are plain memory, and each use of DWT first brings CYCCNT up to date
 * from k_cycle_get_32(), Zephyr's SysTick clock. It counts only while
 * DCB->DEMCR.TRCENA and DWT->CTRL.CYCCNTENA are set, and goes on from a value
 * written to it. LSR reads 0 (no lock), so the unlock of main.c does not run.
 */
static DCB_Type shim_dcb;
static DWT_Type shim_dwt_regs;

static inline DWT_Type *shim_dwt(void)
{
	static uint32_t last; /* CYCCNT as this function left it */
	static uint32_t base; /* k_cycle_get_32() when CYCCNT was 0 */
	uint32_t now = k_cycle_get_32();
	uint32_t count = shim_dwt_regs.CYCCNT;

	if (count != last || !(shim_dcb.DEMCR & DCB_DEMCR_TRCENA_Msk) ||
	    !(shim_dwt_regs.CTRL & DWT_CTRL_CYCCNTENA_Msk)) {
		base = now - count; /* written, or stopped: go on from here */
	}
	last = now - base;
	shim_dwt_regs.CYCCNT = last;
	return &shim_dwt_regs;
}

/*
 * SCB, for the CCR reads of main.c. QEMU has no cache and does not keep the
 * enable bits that Zephyr sets at boot, and main.c refuses its blend+sync
 * cases with the D-cache off. FAKE: DC and IC always read as set.
 */
static inline SCB_Type *shim_scb(void)
{
	static SCB_Type regs;

	regs.CCR = ((SCB_Type *)SCB_BASE)->CCR | SCB_CCR_DC_Msk | SCB_CCR_IC_Msk;
	return &regs;
}

#undef DCB
#define DCB (&shim_dcb)
#undef DWT
#define DWT (shim_dwt())
#undef SCB
#define SCB (shim_scb())

#endif /* CONFIG_MPS2_AN500_BLEND_BENCH_CORE_SHIM */

#endif /* MPS2_AN500_BLEND_BENCH_FSL_CLOCK_H_ */
