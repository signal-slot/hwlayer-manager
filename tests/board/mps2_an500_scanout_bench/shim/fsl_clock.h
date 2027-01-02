/*
 * Stands in for hal_nxp's fsl_clock.h, and for the SEMC registers that come
 * with it, when ../rt1170_scanout_bench/src/main.c is built for mps2/an500.
 * FAKE CLOCKS AND FAKE REGISTER VALUES: they describe no hardware.
 */
#ifndef EMU_FSL_CLOCK_H
#define EMU_FSL_CLOCK_H

#include <stdint.h>

#include <zephyr/kernel.h>

typedef enum {
	kCLOCK_Root_M7,
	kCLOCK_Root_Lcdif,
	kCLOCK_Root_Semc,
} clock_root_t;

/* LCDIF: the pixel clock of the overlay, from which ../sim/sim_elcdif.c works
 * out its frame period. */
#define EMU_LCDIF_HZ 62346240u
#define EMU_SEMC_HZ  1000000u

/* M7: the rate of the counter in emu_dwt_shim.h. */
static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	switch (root) {
	case kCLOCK_Root_M7:
		return (uint32_t)sys_clock_hw_cycles_per_sec();
	case kCLOCK_Root_Lcdif:
		return EMU_LCDIF_HZ;
	default:
		return EMU_SEMC_HZ;
	}
}

/* Only the registers that the source prints. Values that are easy to tell from
 * real ones. */
typedef struct {
	uint32_t BMCR0, BMCR1, SDRAMCR0, SDRAMCR1, SDRAMCR2, SDRAMCR3;
} SEMC_Type;

static const volatile SEMC_Type emu_semc = {
	0xEEEE0001u, 0xEEEE0002u, 0xEEEE0003u, 0xEEEE0004u, 0xEEEE0005u, 0xEEEE0006u,
};
#define SEMC (&emu_semc)

#endif /* EMU_FSL_CLOCK_H */
