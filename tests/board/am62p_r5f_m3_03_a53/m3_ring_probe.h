/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The ring phase of the link probe's ring variant
 * (tests/board/am62p_r5f_m3_03_link, -DM3_A53_RINGS=ON) and of the A53
 * producer (producer/m3_a53_ring_producer.c): the parts of the protocol that
 * both sides must agree on beyond m3_shared.h. Design:
 * docs/m3-03-a53-producer-design.md §10 step 3, open questions 2, 3, 4, 6.
 *
 * The probe touches no display register. Nothing measured with it is a
 * display result or an M3 pass.
 *
 * Sequence (the A53 leads, the R5F answers):
 *
 *   1. HELLO (seq 1)                     -> RESET (arg: epoch 1)
 *   2. for mode busy, then mode vsync:
 *      a. A53 leads, N + 1 times:  PING (arg: mode, i, LAST on the last)
 *                                  -> PONG (same arg); the A53 sends the next
 *                                  PING as soon as it sees the PONG
 *      b. R5F leads, N times:      EVT_PING (arg: mode, i, LAST on the last)
 *                                  -> CMD_PONG (same arg)
 *   3. for APP_1, then APP_2:  ACQUIRE -> GRANT; the A53 fills the buffer
 *      with the seeded pattern below (aligned 32-bit stores), a barrier,
 *      then DONE (arg: the A53's checksum) -> RELEASED (arg: the R5F's
 *      checksum of what it read)
 *   4. BYE
 *
 * In mode busy the R5F polls the command ring continuously; in mode vsync it
 * drains it once per vsync. The R5F prints one LAT line per sample:
 *   dir=a2r: R5F's PONG i-1 published -> A53's PING i read (i = 1 .. N),
 *   dir=r2a: R5F's EVT_PING published -> A53's CMD_PONG read (N samples),
 * both round trips on the R5F's cycle counter (basis=rt). They differ in who
 * starts the exchange, not in what the round trip contains.
 *
 * Needs <stdint.h> and m3_shared.h only.
 */
#ifndef M3_RING_PROBE_H_
#define M3_RING_PROBE_H_

#include <stdint.h>

#include "m3_shared.h"

/* arg of PING and PONG: mode in bits 16-23, LAST in bit 15, index 0-14. */
#define M3_RP_MODE_BUSY  1u
#define M3_RP_MODE_VSYNC 2u
#define M3_RP_LAST       0x8000u
#define M3_RP_INDEX_MAX  0x7fffu
#define M3_RP_ARG(mode, i, last)                                                                  \
	(((uint32_t)(mode) << 16) | ((last) ? M3_RP_LAST : 0u) | ((uint32_t)(i) & M3_RP_INDEX_MAX))
#define M3_RP_ARG_MODE(arg)  (((arg) >> 16) & 0xffu)
#define M3_RP_ARG_INDEX(arg) ((arg) & M3_RP_INDEX_MAX)
#define M3_RP_ARG_LAST(arg)  (((arg) & M3_RP_LAST) != 0u)

/* Samples per group, unless the build or the command line says otherwise.
 * Both sides must use the same number: the A53 sends N + 1 PINGs, the R5F
 * sends N EVT_PINGs and marks the last one.
 */
#ifndef M3_RP_SAMPLES
#define M3_RP_SAMPLES 16u
#endif
#define M3_RP_SAMPLES_MAX 256u

/* The probe's application buffers. They live in the section, which sits in
 * the 2 MiB non-cacheable LINK_SHM region of the R5F (MPU region 5 of the
 * springboard, docs/am62p-r5f-mpu-nocache-source.md recipe A); the scenes'
 * 1280 x 800 buffers do not fit there (two are about 3.9 MiB), so the probe
 * uses 640 x 400 RGB565.
 */
#define M3_RP_APP_WIDTH  640u
#define M3_RP_APP_HEIGHT 400u
#define M3_RP_APP_STRIDE (M3_RP_APP_WIDTH * 2u)
#define M3_RP_APP_BYTES  (M3_RP_APP_HEIGHT * M3_RP_APP_STRIDE)
#define M3_RP_SIZE       M3_SHARED_SIZE(M3_RP_APP_HEIGHT, M3_RP_APP_STRIDE)
/* CE_FORMAT_RGB565 of composition_engine.h (fourcc 'RG16'), repeated so
 * that the producer does not need the engine's header.
 */
#define M3_RP_FORMAT_RGB565 0x36314752u

_Static_assert(M3_RP_APP_BYTES % 4u == 0u, "whole 32-bit words");

/* The pattern: word k of buffer b is the k-th output of xorshift32 started
 * at m3_rp_seed(seed, b). Never zero.
 */
static inline uint32_t m3_rp_seed(uint32_t seed, uint32_t buf)
{
	uint32_t x = seed ^ (buf * 0x9e3779b9u);

	return x != 0u ? x : 0x6d2b79f5u;
}

static inline uint32_t m3_rp_next(uint32_t *x)
{
	uint32_t v = *x;

	v ^= v << 13;
	v ^= v >> 17;
	v ^= v << 5;
	*x = v;
	return v;
}

/* The checksum: 32-bit FNV-1a over the words (not the bytes), in order. */
#define M3_RP_SUM_INIT 0x811c9dc5u
static inline uint32_t m3_rp_sum(uint32_t h, uint32_t word)
{
	return (h ^ word) * 0x01000193u;
}

/* The checksum of words words read with aligned 32-bit loads. */
static inline uint32_t m3_rp_sum_words(const volatile uint32_t *p, uint32_t words)
{
	uint32_t h = M3_RP_SUM_INIT;

	for (uint32_t k = 0; k < words; k++) {
		h = m3_rp_sum(h, p[k]);
	}
	return h;
}

#endif /* M3_RING_PROBE_H_ */
