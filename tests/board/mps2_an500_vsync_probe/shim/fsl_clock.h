/*
 * Stands in for hal_nxp's fsl_clock.h when ../rt1170_vsync_probe/src/main.c is
 * built for mps2/an500. FAKE CLOCKS: constants that describe no hardware.
 */
#ifndef EMU_FSL_CLOCK_H
#define EMU_FSL_CLOCK_H

#include <stdint.h>

#include <zephyr/devicetree.h>
#include <zephyr/kernel.h>

typedef enum {
	kCLOCK_Root_M7,
	kCLOCK_Root_Lcdif,
} clock_root_t;

#define SYS_PLL2_FREQ 528000000u

/* The LCDIF root as soc/nxp/imxrt/imxrt11xx/soc.c:593-603 programs it: PLL2
 * (mux 4) and this divider. The simulated display does not run from it. */
#define EMU_LCDIF_MUX 4u
#define EMU_LCDIF_DIV                                                                              \
	(SYS_PLL2_FREQ / DT_PROP(DT_CHILD(DT_CHOSEN(zephyr_display), display_timings),             \
				 clock_frequency) + 1u)

/* The M7 root is the rate of the counter in ../sim/sim_timing.c. */
static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	if (root == kCLOCK_Root_M7) {
		return IS_ENABLED(CONFIG_EMU_VSYNC_FAULT_M7_ROOT_ZERO)
			       ? 0u
			       : (uint32_t)sys_clock_hw_cycles_per_sec();
	}
	return IS_ENABLED(CONFIG_EMU_VSYNC_FAULT_LCDIF_ROOT_ZERO) ? 0u
								  : SYS_PLL2_FREQ / EMU_LCDIF_DIV;
}

/* main.c asks these two for the LCDIF root only. */
static inline uint32_t CLOCK_GetRootClockMux(clock_root_t root)
{
	ARG_UNUSED(root);
	return EMU_LCDIF_MUX;
}

static inline uint32_t CLOCK_GetRootClockDiv(clock_root_t root)
{
	ARG_UNUSED(root);
	return EMU_LCDIF_DIV;
}

#endif /* EMU_FSL_CLOCK_H */
