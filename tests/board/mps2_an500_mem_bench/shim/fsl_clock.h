/*
 * Stand-in for the MCUXpresso SDK's fsl_clock.h, which the RT1170 source
 * includes for the core clock. The emulated board has no such clock tree.
 *
 * FAKE CLOCK: 1000000000 Hz, a constant. It is not the clock of any core and
 * was chosen because the synthetic logs of scripts/rt1170-blend-vs-memory.test.sh
 * use it too.
 */
#ifndef EMU_FSL_CLOCK_H
#define EMU_FSL_CLOCK_H

#include <stdint.h>

#define EMU_FAKE_CORE_HZ 1000000000u

/* The RT1170's device header declares this variable; the sync bench prints it. */
#define SystemCoreClock EMU_FAKE_CORE_HZ

typedef enum { kCLOCK_Root_M7 } clock_root_t;

static inline uint32_t CLOCK_GetRootClockFreq(clock_root_t root)
{
	(void)root;
	return EMU_FAKE_CORE_HZ;
}

#endif /* EMU_FSL_CLOCK_H */
