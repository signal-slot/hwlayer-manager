/*
 * Stand-in for the NXP HAL's fsl_clock.h, for the emulated build only. It is
 * the last system header ../rt1170_frame_bench/src/main.c includes, so it also
 * replaces the core registers that QEMU 8.2.2 does not model for this CPU:
 * DWT and DCB->DEMCR read 0 and ignore writes, and SCB->CCR never shows the
 * D-cache enabled. The app would stop at its start-up checks.
 *
 * Nothing here measures anything. Every time in the output is meaningless.
 */
#ifndef MPS2_AN500_FRAME_BENCH_FSL_CLOCK_H
#define MPS2_AN500_FRAME_BENCH_FSL_CLOCK_H

#include <zephyr/kernel.h>
#include <cmsis_core.h>

#include <stdint.h>

/* The fake core clock: the rate of the emulated SysTick (25 MHz), which also
 * drives the fake cycle counter below, so that the app's comparison of the
 * counter with the uptime holds. It is not a clock of the RT1170. */
typedef enum { kCLOCK_Root_M7 } clock_root_t;

static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	ARG_UNUSED(root);
	return CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC;
}

/* The NXP device files declare it; the app prints it and does not use it. */
static const uint32_t SystemCoreClock;

/* CYCCNT advances with Zephyr's cycle counter (SysTick) while the app has it
 * enabled, and is brought up to date at every use of DWT. */
static DWT_Type emu_dwt;
static DCB_Type emu_dcb;

static __noinline DWT_Type *emu_dwt_now(void)
{
	static uint32_t last;
	uint32_t now = k_cycle_get_32();

	if ((emu_dcb.DEMCR & DCB_DEMCR_TRCENA_Msk) && (emu_dwt.CTRL & DWT_CTRL_CYCCNTENA_Msk)) {
		emu_dwt.CYCCNT += now - last;
	}
	last = now;
	return &emu_dwt;
}

/* Only CCR is used, and only read: "both caches on". */
static const SCB_Type emu_scb = {.CCR = SCB_CCR_DC_Msk | SCB_CCR_IC_Msk};

#undef DWT
#define DWT (emu_dwt_now())
#undef DCB
#define DCB (&emu_dcb)
#undef SCB
#define SCB (&emu_scb)

#endif
