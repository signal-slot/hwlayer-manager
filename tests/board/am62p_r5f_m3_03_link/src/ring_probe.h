/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The R5F side of the ring phase of the link probe's ring variant
 * (README.md, "Ring variant"; protocol in
 * ../../am62p_r5f_m3_03_a53/m3_ring_probe.h). The same source runs in the
 * R5F image (src/rings_main.c gives it the PMU, the vsync timer and printk)
 * and on the host (host/ring_host.c gives it clock_gettime and a shared
 * memory file), so that the host test of the A53 producer drives exactly
 * this code.
 *
 * It touches no display register. Nothing it prints is a display result or
 * an M3 pass.
 */
#ifndef RING_PROBE_H_
#define RING_PROBE_H_

#include <stdbool.h>
#include <stdint.h>

/* The R5F's barriers (docs/am62p-a53-barrier-source.md, reader on the R5F):
 * a full-system DMB after reading head or tail, a DSB before writing tail
 * or head. On the host the defaults of m3_shared.h apply.
 */
#if defined(__arm__) && defined(__ARM_ARCH_7R__)
#define M3_SHARED_BARRIER_CONSUME() __asm__ volatile("dmb" ::: "memory")
#define M3_SHARED_BARRIER_PUBLISH() __asm__ volatile("dsb" ::: "memory")
#endif

#include "m3_ring_probe.h"
#include "m3_shared.h"

struct rp_hooks {
	/* A free-running 32-bit cycle counter (the R5F PMU's PMCCNTR). */
	uint32_t (*cycles)(void);
	/* The vsync count (the probe's k_timer). */
	uint32_t (*vsyncs)(void);
	/* A millisecond clock, for the timeouts only. */
	uint32_t (*ms)(void);
	void (*log)(const char *fmt, ...);
	/* cycles() counts per millisecond, to print microseconds. */
	uint32_t cycles_per_ms;
	uint32_t hello_timeout_ms;
	/* The longest silence of the A53 once HELLO came. */
	uint32_t msg_timeout_ms;
	/* N, as M3_RP_SAMPLES: the same on both sides. */
	uint32_t samples;
};

struct rp_result {
	bool hello;
	bool bye;
	/* Samples printed: a2r busy, r2a busy, a2r vsync, r2a vsync. */
	uint32_t lat[4];
	uint32_t pixels_ok;
	uint32_t pixels_bad;
	uint32_t badcmds;
};

/* Writes the header of a section of M3_RP_SIZE bytes: magic 0 first, the
 * control lines zeroed, the header fields, then magic last (the section is
 * NOLOAD on the R5F, so nothing in it is assumed zero).
 */
void rp_section_init(volatile struct m3_shared *s);

/* The ring phase. Prints LAT, PIXELS, BADCMD and RING lines, never RESULT.
 * Clears magic at the end, so that no later producer takes the section for a
 * live one.
 */
void rp_run(const struct rp_hooks *h, volatile struct m3_shared *s, struct rp_result *out);

#endif /* RING_PROBE_H_ */
