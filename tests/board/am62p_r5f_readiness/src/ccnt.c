/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * The Cortex-R5 PMU cycle counter (ccnt.h). Register encodings: ARMv7-R
 * CP15 c9, as the Cortex-R5 Technical Reference Manual lists them
 * (PMCR c9,c12,0; PMCNTENSET c9,c12,1; PMOVSR c9,c12,3; PMCCNTR c9,c13,0).
 */
#include <stdint.h>

#include "ccnt.h"

#define PMCR_E (1u << 0) /* all counters on */
#define PMCR_C (1u << 2) /* reset the cycle counter */
#define PMCR_D (1u << 3) /* count every 64th cycle */
#define PMU_CCNT (1u << 31) /* the cycle counter's bit in PMCNTENSET, PMOVSR */

void ccnt_enable(void)
{
	uint32_t pmcr;

	__asm__ volatile("mrc p15, 0, %0, c9, c12, 0" : "=r"(pmcr));
	pmcr |= PMCR_E | PMCR_C;
	pmcr &= ~PMCR_D;
	__asm__ volatile("mcr p15, 0, %0, c9, c12, 0" ::"r"(pmcr));
	__asm__ volatile("mcr p15, 0, %0, c9, c12, 3" ::"r"(PMU_CCNT));
	__asm__ volatile("mcr p15, 0, %0, c9, c12, 1" ::"r"(PMU_CCNT));
	__asm__ volatile("isb" ::: "memory");
}

uint32_t ccnt_pmcr(void)
{
	uint32_t v;

	__asm__ volatile("mrc p15, 0, %0, c9, c12, 0" : "=r"(v));
	return v;
}

uint32_t ccnt_pmcntenset(void)
{
	uint32_t v;

	__asm__ volatile("mrc p15, 0, %0, c9, c12, 1" : "=r"(v));
	return v;
}

uint32_t ccnt_pmovsr(void)
{
	uint32_t v;

	__asm__ volatile("mrc p15, 0, %0, c9, c12, 3" : "=r"(v));
	return v;
}

uint32_t ccnt_pmovsr_take(void)
{
	uint32_t v = ccnt_pmovsr();

	__asm__ volatile("mcr p15, 0, %0, c9, c12, 3" ::"r"(PMU_CCNT));
	__asm__ volatile("isb" ::: "memory");
	return v;
}
