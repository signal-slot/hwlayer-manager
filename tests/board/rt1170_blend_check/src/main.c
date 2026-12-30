/*
 * Bit-exactness check of the CPU pre-composition blend on the i.MX RT1170
 * Cortex-M7 under Zephyr.
 *
 * Runs ce_blend (crates/composition-ffi/include/composition_engine.h) over
 * the cases of vectors.h on inputs generated here from a fixed seed, and
 * compares the CRC-32 of the whole destination and the returned pixel count
 * with the values the host computes. Portability evidence only: never part
 * of M1 to M3, and not the M3-06 choice.
 *
 * Output (printk, console UART):
 *   BLEND-CHECK v1 ...   one header line
 *   CHECK case=<name> crc=<hex> expected=<hex> count=<n> result=<ok|fail>
 *   CHECK-DONE status=<ok|fail> cases=<n> failed=<n>
 * An unsuffixed case name has its buffers in SDRAM; .dtcm and .ocram repeat
 * the cases marked subset in on-chip SRAM.
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/crc.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>
#include <zephyr/linker/section_tags.h>
#include <zephyr/linker/devicetree_regions.h>
#include <zephyr/devicetree.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "composition_engine.h"
#include "vectors.h"

#define SURFACE_WORDS ((size_t)BLEND_CHECK_MAX_SIDE * BLEND_CHECK_MAX_STRIDE)
/* One bit per run of 16 pixels, rows start on a word (ce_blend_map_words). */
#define MAP_WORDS                                                                                  \
	((size_t)BLEND_CHECK_MAX_SIDE *                                                            \
	 DIV_ROUND_UP(DIV_ROUND_UP(BLEND_CHECK_MAX_SIDE, 16u), 32u))

/* SDRAM (zephyr,sram of the EVK cm7). */
static uint32_t sdram_dst[SURFACE_WORDS] __noinit __aligned(32);
static uint32_t sdram_src[SURFACE_WORDS] __noinit __aligned(32);
static uint32_t sdram_map[MAP_WORDS] __noinit __aligned(32);

/* DTCM. */
static uint32_t dtcm_dst[SURFACE_WORDS] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_src[SURFACE_WORDS] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_map[MAP_WORDS] __dtcm_noinit_section __aligned(32);

/* OCRAM: the destination in OCRAM1, source and map in OCRAM2. */
#define OCRAM1_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram1)))
#define OCRAM2_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram2)))
static uint32_t ocram_dst[SURFACE_WORDS] OCRAM1_SECTION __aligned(32);
static uint32_t ocram_src[SURFACE_WORDS] OCRAM2_SECTION __aligned(32);
static uint32_t ocram_map[MAP_WORDS] OCRAM2_SECTION __aligned(32);

struct placement {
	const char *suffix;
	uint32_t *dst, *src, *map;
};

/* The first one runs every case, the others the subset. */
static const struct placement places[] = {
	{"", sdram_dst, sdram_src, sdram_map},
	{".dtcm", dtcm_dst, dtcm_src, dtcm_map},
	{".ocram", ocram_dst, ocram_src, ocram_map},
};

/* xorshift32. The host test has the same generator: change both together. */
static uint32_t next(uint32_t *state)
{
	uint32_t x = *state;

	x ^= x << 13;
	x ^= x >> 17;
	x ^= x << 5;
	*state = x;
	return x;
}

/* Random words, except that each run of 16 pixels of a row is, one time in
 * four each, all transparent or all opaque, so that a coverage map has holes.
 * Colours are not limited by alpha: the blend's clamp is exercised too. */
static void fill_source(uint32_t *p, uint32_t height, uint32_t stride, uint32_t *state)
{
	for (uint32_t y = 0; y < height; y++) {
		uint32_t run = 0;

		for (uint32_t x = 0; x < stride; x++) {
			if (x % 16u == 0) {
				run = next(state) % 4u;
			}
			uint32_t v = next(state);

			if (run == 0) {
				v &= 0x00FFFFFFu;
			} else if (run == 1) {
				v |= 0xFF000000u;
			}
			p[(size_t)y * stride + x] = v;
		}
	}
}

/* Runs one case in one placement; prints its CHECK line. */
static bool run_case(const struct blend_check_case *c, const struct placement *pl)
{
	size_t dst_words = (size_t)c->dst_h * c->dst_stride;
	size_t src_words = (size_t)c->src_h * c->src_stride;
	size_t map_words = ce_blend_map_words(c->src_w, c->src_h);

	if (dst_words > SURFACE_WORDS || src_words > SURFACE_WORDS || map_words > MAP_WORDS) {
		printk("CHECK case=%s%s crc=00000000 expected=%08x count=0 result=fail\n", c->name,
		       pl->suffix, c->crc);
		return false;
	}

	uint32_t state = BLEND_CHECK_SEED;

	fill_source(pl->src, c->src_h, c->src_stride, &state);
	for (size_t i = 0; i < dst_words; i++) {
		pl->dst[i] = next(&state);
	}

	ce_blend_surface dst = {
		.pixels = pl->dst,
		.len = dst_words,
		.width = c->dst_w,
		.height = c->dst_h,
		.stride = c->dst_stride,
	};
	ce_blend_surface src = {
		.pixels = pl->src,
		.len = src_words,
		.width = c->src_w,
		.height = c->src_h,
		.stride = c->src_stride,
	};
	ce_blend_params params = {
		.dst_format = c->dst_format,
		.src_x = c->src_x,
		.src_y = c->src_y,
		.src_width = c->src_width,
		.src_height = c->src_height,
		.dst_x = c->dst_x,
		.dst_y = c->dst_y,
		.alpha = c->alpha,
		.blend = c->blend,
	};
	int64_t count = ce_blend(&dst, &src, &params, c->use_map ? pl->map : NULL,
				 c->use_map ? map_words : 0);
	/* The words are little-endian in memory, as on the host. */
	uint32_t crc = crc32_ieee((const uint8_t *)pl->dst, dst_words * sizeof(uint32_t));
	bool ok = count == (int64_t)c->count && crc == c->crc;

	printk("CHECK case=%s%s crc=%08x expected=%08x count=%" PRId64 " result=%s\n", c->name,
	       pl->suffix, crc, c->crc, count, ok ? "ok" : "fail");
	return ok;
}

/* Waits until CONFIG_BOOT_DELAY ms after boot. Zephyr's own wait for that
 * option (lib/os/boot_banner.c, before main) is one k_busy_wait, which counts
 * in 32-bit cycles: at 996 MHz it wraps every 4.3 s, and 45000 ms lasts only
 * about 1.9 s. The uptime is 64 bits. Busy, as Zephyr's: no WFI. */
static void wait_boot_delay(void)
{
	while (k_uptime_get() < CONFIG_BOOT_DELAY) {
		k_busy_wait(1000);
	}
}

int main(void)
{
	wait_boot_delay();

	bool abi = CE_ABI_CHECK_BLEND();
	unsigned int cases = 0;
	unsigned int failed = 0;

	printk("BLEND-CHECK v1 app=rt1170_blend_check board=%s table=%u seed=0x%08x "
	       "abi_check_blend=%d\n",
	       CONFIG_BOARD_TARGET, (unsigned int)ARRAY_SIZE(blend_check_cases),
	       BLEND_CHECK_SEED, abi ? 1 : 0);
	if (!abi) {
		/* The structures differ: ce_blend must not be called. */
		printk("CHECK-DONE status=fail cases=0 failed=0\n");
		return 0;
	}

	for (size_t p = 0; p < ARRAY_SIZE(places); p++) {
		for (size_t i = 0; i < ARRAY_SIZE(blend_check_cases); i++) {
			if (p != 0 && !blend_check_cases[i].subset) {
				continue;
			}
			cases++;
			if (!run_case(&blend_check_cases[i], &places[p])) {
				failed++;
			}
		}
	}
	printk("CHECK-DONE status=%s cases=%u failed=%u\n", failed == 0 ? "ok" : "fail", cases,
	       failed);
	return 0;
}
