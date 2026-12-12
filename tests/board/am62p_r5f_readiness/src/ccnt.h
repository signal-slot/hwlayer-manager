/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The Cortex-R5 PMU cycle counter (PMCCNTR) as a 32-bit timestamp, and the
 * conversion of counts to ns at the assumed core clock (R5F_CORE_HZ, set by
 * CMakeLists.txt; README.md, "Clock").
 */
#ifndef AM62P_R5F_READINESS_CCNT_H_
#define AM62P_R5F_READINESS_CCNT_H_

#include <stdint.h>

#ifndef R5F_CORE_HZ
#define R5F_CORE_HZ 800000000u
#endif

/* Enables PMCCNTR: PMCR.E on, PMCR.D off (count every cycle, not every
 * 64th), PMCR.C resets it to 0, PMCNTENSET.C on, the overflow flag cleared.
 * Privileged code only (Zephyr runs its threads privileged here).
 */
void ccnt_enable(void);

/* Read-backs of PMCR, PMCNTENSET (bit 31 = the cycle counter is enabled) and
 * PMOVSR (bit 31 = it wrapped), for the "PMU enable" line.
 */
uint32_t ccnt_pmcr(void);
uint32_t ccnt_pmcntenset(void);
uint32_t ccnt_pmovsr(void);

/* PMOVSR, then clears its cycle-counter bit (write-one-to-clear). */
uint32_t ccnt_pmovsr_take(void);

/* PMCCNTR. 32 bits: wraps after 2^32 cycles (5.4 s at 800 MHz); the app
 * times intervals far shorter than that, as unsigned differences.
 */
static inline uint32_t ccnt_read(void)
{
	uint32_t v;

	__asm__ volatile("mrc p15, 0, %0, c9, c13, 0" : "=r"(v)::"memory");
	return v;
}

/* cycles in ns at R5F_CORE_HZ. */
static inline uint64_t ccnt_to_ns(uint32_t cycles)
{
	return ((uint64_t)cycles * 1000000000ull) / (uint64_t)R5F_CORE_HZ;
}

#endif /* AM62P_R5F_READINESS_CCNT_H_ */
