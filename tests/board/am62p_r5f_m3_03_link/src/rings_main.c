/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Ring variant of the link probe (README.md, "Ring variant"; built only with
 * -DM3_A53_RINGS=ON). It links the section .m3_shared, 64 KiB aligned, with
 * the symbol m3_shared at its start, into the board's LINK_SHM memory
 * (rings.overlay, rings.ld): the last 2 MiB of the MCU R5F's DDR firmware
 * carve-out, which the springboard's MPU region 5 already maps Normal
 * non-cacheable (docs/am62p-r5f-mpu-nocache-source.md, recipe A). The
 * section holds the header, the control lines and both rings of
 * ../../am62p_r5f_m3_03_a53/m3_shared.h, and APP_1 and APP_2 at 640 x 400
 * RGB565 (m3_ring_probe.h).
 *
 * m3_rings_phase() runs before the scenes: it starts the PMU cycle counter,
 * calibrates it against the 25 MHz system timer, prints the SHARED line with
 * the MPU attribute read back for the section's address, and runs the ring
 * phase of ring_probe.c with an A53 producer. It prints no RESULT line; the
 * scenes print the single RESULT line after it.
 *
 * The probe touches no display register. Nothing it prints is a display
 * result or an M3 pass.
 */
#include <zephyr/devicetree.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/atomic.h>
#include <zephyr/sys/printk.h>

#include "ring_probe.h"

#ifndef M3_RINGS_HELLO_MS
#define M3_RINGS_HELLO_MS 45000u
#endif
#ifndef M3_RINGS_MSG_MS
#define M3_RINGS_MSG_MS 5000u
#endif

/* The start of the firmware carve-out: the resource table "must start the
 * firmware region" (the board's DTS header). SHARED prints the offset from
 * it, not a bus address.
 */
#define CARVEOUT_BASE DT_REG_ADDR(DT_NODELABEL(rsc_table))

union m3_shared_mem {
	struct m3_shared s;
	uint8_t bytes[M3_RP_SIZE];
};

/* rings.ld puts .m3_shared (NOLOAD, ALIGN(65536)) into the M3_SHARED region
 * of rings.overlay; this object is its only content, so m3_shared is the
 * section's start.
 */
__attribute__((section(".m3_shared"), aligned(M3_SHARED_SECTION_ALIGN),
	       used)) union m3_shared_mem m3_shared;

BUILD_ASSERT(sizeof(union m3_shared_mem) == M3_RP_SIZE, "section size");
BUILD_ASSERT(M3_RP_SIZE <= DT_REG_SIZE(DT_NODELABEL(link_shm)), "fits LINK_SHM");

static atomic_t vsyncs;

/* main.c, from the vsync timer's interrupt. */
void m3_rings_vsync(void)
{
	(void)atomic_inc(&vsyncs);
}

/* The Cortex-R5 PMU cycle counter (docs/am62p-r5f-cycle-counter-source.md
 * §1): PMCR.E and PMCR.C set, PMCR.D clear (every core cycle), then
 * PMCNTENSET bit 31.
 */
static void pmu_start(void)
{
	uint32_t pmcr;

	__asm__ volatile("mrc p15, 0, %0, c9, c12, 0" : "=r"(pmcr));
	pmcr = (pmcr | 1u | 4u) & ~8u;
	__asm__ volatile("mcr p15, 0, %0, c9, c12, 0" ::"r"(pmcr));
	__asm__ volatile("mcr p15, 0, %0, c9, c12, 1" ::"r"(1u << 31));
	__asm__ volatile("isb" ::: "memory");
}

static uint32_t pmu_cycles(void)
{
	uint32_t v;

	__asm__ volatile("mrc p15, 0, %0, c9, c13, 0" : "=r"(v));
	return v;
}

static uint32_t hook_vsyncs(void)
{
	return (uint32_t)atomic_get(&vsyncs);
}

static uint32_t hook_ms(void)
{
	return k_uptime_get_32();
}

/* The MPU region that decides the attribute of addr: the highest-numbered
 * enabled region containing it (docs/am62p-r5f-mpu-nocache-source.md §3; no
 * sub-regions are decoded, the springboard sets none). Writes a token with
 * no spaces into buf.
 */
static void mpu_attr(uintptr_t addr, char *buf, size_t len)
{
	uint32_t mpuir, rgnr, nreg, best = 0xffffffffu, dracr = 0;
	const char *kind;

	__asm__ volatile("mrc p15, 0, %0, c0, c0, 4" : "=r"(mpuir));
	nreg = (mpuir >> 8) & 0xffu;
	__asm__ volatile("mrc p15, 0, %0, c6, c2, 0" : "=r"(rgnr));
	for (uint32_t r = 0; r < nreg; r++) {
		uint32_t base, size, acc;

		__asm__ volatile("mcr p15, 0, %0, c6, c2, 0" ::"r"(r));
		__asm__ volatile("isb" ::: "memory");
		__asm__ volatile("mrc p15, 0, %0, c6, c1, 0" : "=r"(base));
		__asm__ volatile("mrc p15, 0, %0, c6, c1, 2" : "=r"(size));
		__asm__ volatile("mrc p15, 0, %0, c6, c1, 4" : "=r"(acc));
		if ((size & 1u) != 0u && ((size >> 8) & 0xffu) == 0u) {
			uint32_t n = ((size >> 1) & 0x1fu) + 1u;
			uint64_t mask = ~(((uint64_t)1 << n) - 1u);

			if (((uint64_t)addr & mask) == ((uint64_t)(base & ~0x1fu) & mask)) {
				best = r;
				dracr = acc;
			}
		}
	}
	__asm__ volatile("mcr p15, 0, %0, c6, c2, 0" ::"r"(rgnr));
	__asm__ volatile("isb" ::: "memory");

	if (best == 0xffffffffu) {
		kind = "background";
	} else {
		uint32_t tex = (dracr >> 3) & 7u, c = (dracr >> 1) & 1u, b = dracr & 1u;

		if (tex == 1u && c == 0u && b == 0u) {
			kind = "normal-noncacheable";
		} else if (tex == 1u && c == 1u && b == 1u) {
			kind = "normal-wb-wa";
		} else if (tex == 0u && c == 0u && b == 0u) {
			kind = "strongly-ordered";
		} else if (tex == 0u && c == 0u && b == 1u) {
			kind = "device";
		} else {
			kind = "other";
		}
	}
	snprintk(buf, len, "%s,region=%d,nreg=%u,dracr=0x%04x", kind,
		 best == 0xffffffffu ? -1 : (int)best, (unsigned)nreg, (unsigned)dracr);
}

void m3_rings_phase(void)
{
	volatile struct m3_shared *s = &m3_shared.s;
	const uintptr_t addr = (uintptr_t)&m3_shared;
	uint32_t c0, c1, t0, t1, cpm;
	struct rp_result res;
	char attr[80];

	printk("m3-03 link probe, ring variant: polled rings with an A53 producer; "
	       "touches no display register, not a display result, not an M3 pass\n");
	pmu_start();
	t0 = k_cycle_get_32();
	c0 = pmu_cycles();
	k_busy_wait(100000);
	t1 = k_cycle_get_32();
	c1 = pmu_cycles();
	cpm = (uint32_t)((uint64_t)(c1 - c0) * (uint64_t)sys_clock_hw_cycles_per_sec() /
			 ((uint64_t)(t1 - t0) * 1000u));
	printk("RING cal: pmu %u cycles over %u timer cycles at %u Hz (busy wait 100 ms): "
	       "%u cycles per ms\n",
	       (unsigned)(c1 - c0), (unsigned)(t1 - t0), (unsigned)sys_clock_hw_cycles_per_sec(),
	       (unsigned)cpm);
	if (cpm == 0u) {
		cpm = 1u;
	}

	rp_section_init(s);
	mpu_attr(addr, attr, sizeof(attr));
	printk("SHARED off=0x%x size=%u attr=%s\n", (unsigned)(addr - CARVEOUT_BASE),
	       (unsigned)sizeof(m3_shared), attr);

	const struct rp_hooks hooks = {
		.cycles = pmu_cycles,
		.vsyncs = hook_vsyncs,
		.ms = hook_ms,
		.log = printk,
		.cycles_per_ms = cpm,
		.hello_timeout_ms = M3_RINGS_HELLO_MS,
		.msg_timeout_ms = M3_RINGS_MSG_MS,
		.samples = M3_RP_SAMPLES,
	};

	rp_run(&hooks, s, &res);
}
