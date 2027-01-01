/*
 * Stands in for hal_nxp's fsl_clock.h when ../rt1170_elcdif_underflow_probe/src/main.c is
 * built for mps2/an500. FAKE CLOCKS: they describe no hardware.
 */
#ifndef EMU_FSL_CLOCK_H
#define EMU_FSL_CLOCK_H

#include <stdint.h>

#include <zephyr/kernel.h>

typedef enum {
	kCLOCK_Root_M7,
	kCLOCK_Root_Lcdif,
} clock_root_t;

/* M7: the rate of the counter in emu_dwt_shim.h. LCDIF: a constant that is only
 * printed; the simulated controller does not run from it. */
static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	return root == kCLOCK_Root_M7 ? (uint32_t)sys_clock_hw_cycles_per_sec() : 58666666u;
}

#endif /* EMU_FSL_CLOCK_H */
