/*
 * Stands in for hal_nxp's fsl_cache.h when
 * ../rt1170_elcdif_underflow_probe/src/main.c is built for mps2/an500. The
 * "clean" only spends CONFIG_EMU_UF_CLEAN_US (../sim/sim_elcdif.c).
 */
#ifndef EMU_FSL_CACHE_H
#define EMU_FSL_CACHE_H

#include <stdint.h>

void DCACHE_CleanByRange(uint32_t address, uint32_t size_byte);

#endif /* EMU_FSL_CACHE_H */
