/*
 * Stands in for hal_nxp's fsl_cache.h, for the app and for Zephyr's
 * display_mcux_lcdifv2.c (line 112). QEMU has no cache: this "clean" only takes
 * CONFIG_EMU_LCDIFV2_CLEAN_US, a made-up time.
 */
#ifndef EMU_FSL_CACHE_H
#define EMU_FSL_CACHE_H

#include <stdint.h>

#include <zephyr/kernel.h>

static inline void DCACHE_CleanByRange(uint32_t address, uint32_t size_byte)
{
	uint32_t start = k_cycle_get_32();

	ARG_UNUSED(address);
	ARG_UNUSED(size_byte);
	while (k_cycle_get_32() - start < k_us_to_cyc_ceil32(CONFIG_EMU_LCDIFV2_CLEAN_US)) {
	}
}

#endif /* EMU_FSL_CACHE_H */
