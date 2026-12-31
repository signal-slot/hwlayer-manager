/*
 * Stand-in for hal_nxp's fsl_clock.h, for running the unchanged source of an
 * RT1170 bench on QEMU's mps2-an500. The source includes this file after
 * <cmsis_core.h>, so it can also replace the core registers that QEMU 8.2.2
 * does not model (README, "What the emulator lacks").
 *
 * EVERYTHING HERE IS FAKE: the clock, the cycle counter and the cache enable
 * bits. No time or cycle count of a build with this header has a meaning.
 *
 * mps2_an500_engine_bench and mps2_an500_producer_bench hold the same file.
 */
#ifndef MPS2_AN500_SHIM_FSL_CLOCK_H_
#define MPS2_AN500_SHIM_FSL_CLOCK_H_

#include <zephyr/kernel.h>
#include <cmsis_core.h>

/* ---- the clock ------------------------------------------------------------ */

typedef enum { kCLOCK_Root_M7 } clock_root_t;

/* Fake: the emulated board's SysTick rate (25 MHz), which is also the rate of
 * the counter below. It is not the RT1170's M7 clock. */
static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	ARG_UNUSED(root);
	return (uint32_t)sys_clock_hw_cycles_per_sec();
}

/* Zephyr's mps2 SoC has no such variable. The benches only print it. */
#define SystemCoreClock 0u

/* ---- DEMCR and the DWT cycle counter -------------------------------------- */

static DCB_Type shim_dcb_regs;
static DWT_Type shim_dwt_regs;
static SCB_Type shim_scb_regs;

/* CYCCNT is brought up to date at every use of DWT, from Zephyr's SysTick
 * cycle count, while both enable bits are set, as on the core. Unlike there, a
 * value written to CYCCNT is lost: it does not restart from 0. */
static inline DWT_Type *shim_dwt(void)
{
	if ((shim_dcb_regs.DEMCR & DCB_DEMCR_TRCENA_Msk) &&
	    (shim_dwt_regs.CTRL & DWT_CTRL_CYCCNTENA_Msk)) {
		shim_dwt_regs.CYCCNT = k_cycle_get_32();
	}
	return &shim_dwt_regs;
}

#undef DCB
#define DCB (&shim_dcb_regs)
#undef DWT
#define DWT (shim_dwt())

/* ---- SCB->CCR, read only -------------------------------------------------- */

/* QEMU drops writes to the cache enable bits, so they read 0 although Zephyr
 * enabled the caches at boot. Report what Zephyr was configured to enable.
 * Zephyr's own cache functions do not see this header: they use the real SCB. */
static inline const SCB_Type *shim_scb(void)
{
	shim_scb_regs.CCR = ((SCB_Type *)SCB_BASE)->CCR |
			    (IS_ENABLED(CONFIG_DCACHE) ? SCB_CCR_DC_Msk : 0u) |
			    (IS_ENABLED(CONFIG_ICACHE) ? SCB_CCR_IC_Msk : 0u);
	return &shim_scb_regs;
}

#undef SCB
#define SCB (shim_scb())

#endif /* MPS2_AN500_SHIM_FSL_CLOCK_H_ */
