/*
 * Stands in for hal_nxp's fsl_clock.h when
 * ../rt1170_lcdifv2_latch_probe/src/main.c is built for mps2/an500.
 * FAKE CLOCKS: they describe no hardware.
 */
#ifndef EMU_FSL_CLOCK_H
#define EMU_FSL_CLOCK_H

#include <stdint.h>

#include <zephyr/devicetree.h>
#include <zephyr/kernel.h>

typedef enum {
	kCLOCK_Root_M7,
	kCLOCK_Root_Lcdif,
	kCLOCK_Root_Lcdifv2,
} clock_root_t;

typedef struct {
	uint8_t mux;
	uint8_t div;
} clock_root_config_t;

/* M7: the rate of the counter in emu_app_shim.h. The pixel clock roots: the
 * devicetree's clock-frequency, which the simulated frame period comes from. */
static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	return root == kCLOCK_Root_M7
		       ? (uint32_t)sys_clock_hw_cycles_per_sec()
		       : DT_PROP(DT_CHILD(DT_CHOSEN(zephyr_display), display_timings),
				 clock_frequency);
}

static inline uint32_t CLOCK_GetRootClockMux(clock_root_t root)
{
	ARG_UNUSED(root);
	return 0;
}

static inline uint32_t CLOCK_GetRootClockDiv(clock_root_t root)
{
	ARG_UNUSED(root);
	return 1;
}

static inline void CLOCK_SetRootClock(clock_root_t root, const clock_root_config_t *config)
{
	ARG_UNUSED(root);
	ARG_UNUSED(config);
}

#endif /* EMU_FSL_CLOCK_H */
