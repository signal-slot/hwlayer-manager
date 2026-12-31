/*
 * EMULATION SHIM, force-included before the unchanged RT1170 source (see
 * CMakeLists.txt). It replaces what QEMU 8.2.2's Cortex-M7 does not model:
 *
 * CONFIG_EMU_SHIM_CYCLE_COUNTER  the DWT cycle counter and DEMCR.TRCENA, which
 *                                QEMU reads as 0 and does not store;
 * CONFIG_EMU_SHIM_DCACHE         the cache enable bits of SCB->CCR and the size
 *                                in SCB->CCSIDR, which QEMU reads as 0.
 *
 * Both work by redefining the CMSIS macros DWT, DCB (or CoreDebug) and SCB
 * after every header has been read, so only the application's source sees
 * them; Zephyr and the CMSIS inline functions keep the emulated registers.
 *
 * NOTHING READ THROUGH THIS FILE IS A MEASUREMENT.
 *
 * The same file is in mps2_an500_mem_bench/shim and mps2_an500_sync_bench/shim.
 */
#ifndef EMU_CORE_SHIM_H
#define EMU_CORE_SHIM_H

#include <zephyr/kernel.h>
#include <zephyr/cache.h>
#include <cmsis_core.h>
#include <stdint.h>

#include "fsl_clock.h"

#if defined(CONFIG_EMU_SHIM_CYCLE_COUNTER)

#if defined(DCB)
static DCB_Type emu_dcb_regs;
#undef DCB
#define DCB (&emu_dcb_regs)
#define EMU_TRACE_ON ((emu_dcb_regs.DEMCR & DCB_DEMCR_TRCENA_Msk) != 0)
#else
static CoreDebug_Type emu_dcb_regs;
#undef CoreDebug
#define CoreDebug (&emu_dcb_regs)
#define EMU_TRACE_ON ((emu_dcb_regs.DEMCR & CoreDebug_DEMCR_TRCENA_Msk) != 0)
#endif

static DWT_Type emu_dwt_regs;

/*
 * Every use of DWT in the source comes through here first and brings CYCCNT up
 * to date: Zephyr's system timer scaled to the fake clock, plus 1 per access
 * so that two reads always differ. As in the hardware it only counts while
 * TRCENA and CYCCNTENA are set, and it can be written.
 */
static inline DWT_Type *emu_dwt(void)
{
	static uint32_t last;
	uint32_t now = k_cycle_get_32() * (EMU_FAKE_CORE_HZ / CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC);

	if (EMU_TRACE_ON && (emu_dwt_regs.CTRL & DWT_CTRL_CYCCNTENA_Msk) != 0) {
		emu_dwt_regs.CYCCNT += now - last + 1u;
	}
	last = now;
	return &emu_dwt_regs;
}

BUILD_ASSERT(EMU_FAKE_CORE_HZ % CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC == 0,
	     "the fake clock is a multiple of the system timer");

#undef DWT
#define DWT (emu_dwt())

#endif /* CONFIG_EMU_SHIM_CYCLE_COUNTER */

#if defined(CONFIG_EMU_SHIM_DCACHE)

/* Pretended: both caches on, D-cache of 256 sets, 4 ways, 32-byte lines. */
static SCB_Type emu_scb_regs = {
	.CCR = SCB_CCR_DC_Msk | SCB_CCR_IC_Msk,
	.CCSIDR = (255u << SCB_CCSIDR_NUMSETS_Pos) | (3u << SCB_CCSIDR_ASSOCIATIVITY_Pos) |
		  (1u << SCB_CCSIDR_LINESIZE_Pos),
};
#undef SCB
#define SCB (&emu_scb_regs)

#endif /* CONFIG_EMU_SHIM_DCACHE */

#endif /* EMU_CORE_SHIM_H */
