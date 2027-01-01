/*
 * EMULATION SHIM, force-included before the unchanged RT1170 source (see
 * CMakeLists.txt). QEMU 8.2.2's Cortex-M7 has no DWT cycle counter and does not
 * store DEMCR.TRCENA. This redefines the CMSIS macros DWT and DCB (or
 * CoreDebug) after the CMSIS headers, so only that source sees it.
 *
 * CYCCNT is Zephyr's system timer (SysTick), the same time base as the
 * simulated LCDIFv2. The shims of the sibling apps add 1 at every access; that
 * would make the counter run faster in polling loops than between frames, which
 * this probe would see as moving frame boundaries, so it is not done here.
 * A write to CYCCNT is lost at the next access.
 *
 * It also wraps the app's display_write call, to tell sim/sim_lcdifv2.c when a
 * call starts and returns: that is how the simulation knows the true answer.
 *
 * NOTHING READ THROUGH THIS FILE IS A MEASUREMENT.
 */
#ifndef EMU_APP_SHIM_H
#define EMU_APP_SHIM_H

#include <stdint.h>

#include <zephyr/drivers/display.h>
#include <zephyr/kernel.h>
#include <cmsis_core.h>

#if defined(DCB)
static DCB_Type emu_dcb_regs;
#undef DCB
#define DCB          (&emu_dcb_regs)
#define EMU_TRACE_ON ((emu_dcb_regs.DEMCR & DCB_DEMCR_TRCENA_Msk) != 0)
#else
static CoreDebug_Type emu_dcb_regs;
#undef CoreDebug
#define CoreDebug    (&emu_dcb_regs)
#define EMU_TRACE_ON ((emu_dcb_regs.DEMCR & CoreDebug_DEMCR_TRCENA_Msk) != 0)
#endif

static DWT_Type emu_dwt_regs;

/* As the hardware, it counts only while TRCENA and CYCCNTENA are set. */
static inline DWT_Type *emu_dwt(void)
{
	if (EMU_TRACE_ON && (emu_dwt_regs.CTRL & DWT_CTRL_CYCCNTENA_Msk) != 0) {
		emu_dwt_regs.CYCCNT = k_cycle_get_32();
	}
	return &emu_dwt_regs;
}

#undef DWT
#define DWT (emu_dwt())

/* sim/sim_lcdifv2.c */
void emu_call_enters(void);
void emu_call_returned(void);

static inline int emu_display_write(const struct device *dev, const uint16_t x, const uint16_t y,
				    const struct display_buffer_descriptor *desc, const void *buf)
{
	emu_call_enters();
	int rc = display_write(dev, x, y, desc, buf);

	emu_call_returned();
	return rc;
}
#define display_write emu_display_write

#endif /* EMU_APP_SHIM_H */
