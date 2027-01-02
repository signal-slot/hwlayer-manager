/*
 * Three ways to clean the D-cache after a sparse blend, on the i.MX RT1170
 * Cortex-M7 under Zephyr. Per case, timed apart with the DWT cycle counter:
 *
 *   blend         ce_blend alone, with a coverage map
 *   rect          sys_cache_data_flush_range over each row of the clipped rectangle
 *   ranges-list   ce_blend_touched_ranges with the map that ce_blend left
 *   ranges-flush  sys_cache_data_flush_range over each of those ranges, rounded
 *                 out to cache lines
 *   ranges-total  ranges-list and ranges-flush of the same pass, together
 *   all           sys_cache_data_flush_all
 *
 * An untimed ce_blend with the same arguments runs before every timed pass, so
 * that each starts from the cache state that a blend leaves. Outside the
 * timing the app checks that each clean was sufficient (check_case).
 *
 * Timing evidence only: never part of M1 to M3, and not the M3-06 choice.
 *
 * Output (printk, console UART), read by host/summary.py:
 *   SYNC-BENCH v1 board=<t> core_hz=<n> clock_from=<m7_root|sys_clock>
 *       dcache=<on|off> icache=<on|off> dcache_bytes=<n> iterations=<n>  (one line)
 *   SYNC-BENCH info ...
 *   SYNC-BENCH case=<name> dst=<mem> src=<mem> map=<mem> surface=<WxH> rect=<WxH> at=<x>,<y>
 *       covered=<n> alpha_px=<n> ranges=<n> rect_lines=<n> range_lines=<n>  (one line)
 *   SYNC-BENCH time case=<name> op=<op> cycles_min=<n> cycles_median=<n> cycles_max=<n>
 *       ns_median=<n>  (one line)
 *   SYNC-BENCH check case=<name> rect=<ok|fail> ranges=<ok|fail> all=<ok|fail>
 *       control=<differs|same|none> crc=<hex>  (one line)
 *   SYNC-BENCH error ...   something went wrong; SYNC-DONE then says fail
 *   SYNC-DONE status=<ok|fail> cases=<n> errors=<n>
 */
#include <zephyr/kernel.h>
#include <zephyr/cache.h>
#include <zephyr/sys/crc.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>
#include <zephyr/linker/section_tags.h>
#include <zephyr/linker/devicetree_regions.h>
#include <zephyr/devicetree.h>

#include <cmsis_core.h>
#include <fsl_clock.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "composition_engine.h"

#define ITERATIONS CONFIG_SYNC_BENCH_ITERATIONS

/* Pixel values of tests/board/rt1170_blend_bench. */
#define PX_BASE        0xFF002080u /* the destination before the blend */
#define PX_TRANSLUCENT 0x80804020u /* premultiplied, alpha 0x80 */

#define DCACHE_LINE 32u
#if defined(CONFIG_DCACHE)
BUILD_ASSERT(CONFIG_DCACHE_LINE_SIZE == DCACHE_LINE, "ranges are rounded to 32-byte lines");
#endif

#define RUN 16u /* pixels per bit of the coverage map */

/* Words of a coverage map (ce_blend_map_words, checked at run time). */
#define MAP_WORDS(w, h) ((size_t)(h) * DIV_ROUND_UP(DIV_ROUND_UP((w), RUN), 32u))

/* SDRAM: the A1-A6 overlay, 960x540 centred on a 1920x1080 destination, as
 * the half-size case of tests/board/rt1170_blend_bench. */
#define SDRAM_W     1920u
#define SDRAM_H     1080u
#define SDRAM_OVL_W 960u
#define SDRAM_OVL_H 540u
static uint32_t sdram_dst[SDRAM_W * SDRAM_H] __noinit __aligned(32);
static uint32_t sdram_src[SDRAM_OVL_W * SDRAM_OVL_H] __noinit __aligned(32);
static uint32_t sdram_map[MAP_WORDS(SDRAM_OVL_W, SDRAM_OVL_H)] __noinit __aligned(32);

/* OCRAM: the destination (OCRAM1) is a surface of the overlay's size; source
 * and map are in OCRAM2. The placement of the blend bench. */
#define OCRAM_W 256u
#define OCRAM_H 256u
#define OCRAM1_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram1)))
#define OCRAM2_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram2)))
static uint32_t ocram_dst[OCRAM_W * OCRAM_H] OCRAM1_SECTION __aligned(32);
static uint32_t ocram_src[OCRAM_W * OCRAM_H] OCRAM2_SECTION __aligned(32);
static uint32_t ocram_map[MAP_WORDS(OCRAM_W, OCRAM_H)] OCRAM2_SECTION __aligned(32);

/* The check invalidates a whole destination: it must not share a cache line
 * with anything else. */
BUILD_ASSERT(sizeof(sdram_dst) % DCACHE_LINE == 0 && sizeof(ocram_dst) % DCACHE_LINE == 0,
	     "a destination is whole cache lines");

/* The range list is in DTCM, which is not cached, so that writing it does not
 * push destination lines out of the D-cache. */
#define MAX_RANGES 4096u
static ce_blend_range ranges[MAX_RANGES] __dtcm_noinit_section __aligned(32);

enum overlay { OVL_FULL, OVL_BLOCK25, OVL_TEXT5, OVL_EMPTY };
static const char *const overlay_name[] = {"full", "block25", "text5", "empty"};

struct placement {
	const char *name; /* of the destination, source and map */
	uint32_t *dst, *src, *map;
	size_t map_words;
	uint32_t dst_w, dst_h; /* the destination surface */
	uint32_t w, h;         /* the overlay, all of it inside the destination */
	uint32_t x, y;
};

static const struct placement places[] = {
	{"SDRAM", sdram_dst, sdram_src, sdram_map, ARRAY_SIZE(sdram_map), SDRAM_W, SDRAM_H,
	 SDRAM_OVL_W, SDRAM_OVL_H, (SDRAM_W - SDRAM_OVL_W) / 2, (SDRAM_H - SDRAM_OVL_H) / 2},
	{"OCRAM", ocram_dst, ocram_src, ocram_map, ARRAY_SIZE(ocram_map), OCRAM_W, OCRAM_H,
	 OCRAM_W, OCRAM_H, 0, 0},
};

/* Everything a pass needs. */
struct job {
	char name[32];
	const struct placement *pl;
	ce_blend_surface dst, src;
	ce_blend_params params;
	int64_t covered;  /* what every ce_blend of the case must return */
	int64_t n_ranges; /* what every ce_blend_touched_ranges must return */
};

enum op { OP_BLEND, OP_RECT, OP_LIST, OP_FLUSH, OP_TOTAL, OP_ALL, OP_COUNT };
static const char *const op_name[] = {"blend",        "rect",         "ranges-list",
				      "ranges-flush", "ranges-total", "all"};

static uint32_t samples[OP_COUNT][ITERATIONS];
static uint32_t core_hz;
static unsigned int errors;
static unsigned int cases_done;

/* The DWT sequence of the blend bench (docs/cortex-m7-dwt-timing-source.md). */
static bool dwt_init(void)
{
#if defined(DCB)
	DCB->DEMCR |= DCB_DEMCR_TRCENA_Msk;
#else
	CoreDebug->DEMCR |= CoreDebug_DEMCR_TRCENA_Msk;
#endif
	uint32_t lsr = DWT->LSR;
	bool unlocked = false;

	if ((lsr & ITM_LSR_PRESENT_Msk) && (lsr & ITM_LSR_ACCESS_Msk)) {
		DWT->LAR = 0xC5ACCE55u;
		unlocked = true;
	}
	if (DWT->CTRL & DWT_CTRL_NOCYCCNT_Msk) {
		printk("SYNC-BENCH error DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
		return false;
	}
	DWT->CYCCNT = 0;
	DWT->CTRL |= DWT_CTRL_CYCCNTENA_Msk;

	uint32_t a = DWT->CYCCNT;
	volatile uint32_t spin = 0;

	for (int i = 0; i < 1000; i++) {
		spin++;
	}
	uint32_t b = DWT->CYCCNT;
	uint32_t c0 = DWT->CYCCNT;
	uint32_t c1 = DWT->CYCCNT;

	printk("SYNC-BENCH info dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u "
	       "read_overhead_cycles=%u\n",
	       lsr, unlocked ? 1 : 0, DWT->CTRL, b - a, c1 - c0);
	if (b == a) {
		printk("SYNC-BENCH error DWT CYCCNT does not count\n");
		return false;
	}
	return true;
}

/* D-cache size from CCSIDR (level 1, data), as in tests/board/rt1170_mem_bench. */
static uint32_t dcache_bytes(void)
{
	SCB->CSSELR = 0;
	__DSB();

	uint32_t id = SCB->CCSIDR;
	uint32_t sets = ((id & SCB_CCSIDR_NUMSETS_Msk) >> SCB_CCSIDR_NUMSETS_Pos) + 1u;
	uint32_t ways = ((id & SCB_CCSIDR_ASSOCIATIVITY_Msk) >> SCB_CCSIDR_ASSOCIATIVITY_Pos) + 1u;
	uint32_t line = 1u << (((id & SCB_CCSIDR_LINESIZE_Msk) >> SCB_CCSIDR_LINESIZE_Pos) + 4u);

	return sets * ways * line;
}

static void print_header(void)
{
	uint32_t m7 = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	uint32_t hw = (uint32_t)sys_clock_hw_cycles_per_sec();
	uint32_t ccr = SCB->CCR;

	core_hz = m7 != 0 ? m7 : hw;
	printk("SYNC-BENCH v1 board=%s core_hz=%u clock_from=%s dcache=%s icache=%s "
	       "dcache_bytes=%u iterations=%d\n",
	       CONFIG_BOARD_TARGET, core_hz, m7 != 0 ? "m7_root" : "sys_clock",
	       (ccr & SCB_CCR_DC_Msk) ? "on" : "off", (ccr & SCB_CCR_IC_Msk) ? "on" : "off",
	       dcache_bytes(), ITERATIONS);
	/* SystemCoreClock is a stale default on this part, printed only to show
	 * that it is not used (docs/cortex-m7-dwt-timing-source.md). */
	printk("SYNC-BENCH info clock m7_root_hz=%u sys_clock_hw_cycles_per_sec=%u "
	       "SystemCoreClock=%u (unused)\n",
	       m7, hw, (unsigned int)SystemCoreClock);
	printk("SYNC-BENCH info buffers sdram_dst=%p sdram_src=%p sdram_map=%p ocram_dst=%p "
	       "ocram_src=%p ocram_map=%p ranges=%p\n",
	       sdram_dst, sdram_src, sdram_map, ocram_dst, ocram_src, ocram_map, ranges);
}

/*
 * text5: a mark of 6x10 pixels in every tenth cell of 16x20 pixels, shifted
 * from line to line. A cell is one run wide and the mark stays inside it, so a
 * mark makes ce_blend visit 16x10 pixels: 10 % of the cells, 5 % of the area.
 */
static bool text_mark(uint32_t x, uint32_t y)
{
	uint32_t col = x / RUN, line = y / 20u;

	if ((line * 3u + col) % 10u != 0 || y % 20u >= 10u) {
		return false;
	}
	uint32_t left = (line * 5u + col * 3u) % 11u;

	return x % RUN >= left && x % RUN < left + 6u;
}

static uint32_t overlay_pixel(enum overlay o, uint32_t x, uint32_t y, uint32_t w, uint32_t h)
{
	bool on;

	switch (o) {
	case OVL_FULL:
		on = true;
		break;
	case OVL_BLOCK25: /* half by half, centred */
		on = x >= w / 4 && x < w / 4 + w / 2 && y >= h / 4 && y < h / 4 + h / 2;
		break;
	case OVL_TEXT5:
		on = text_mark(x, y);
		break;
	default:
		on = false;
		break;
	}
	return on ? PX_TRANSLUCENT : 0u;
}

static int64_t do_blend(const struct job *j)
{
	return ce_blend(&j->dst, &j->src, &j->params, j->pl->map, j->pl->map_words);
}

static int64_t do_list(const struct job *j)
{
	return ce_blend_touched_ranges(&j->dst, &j->src, &j->params, j->pl->map,
				       j->pl->map_words, ranges, MAX_RANGES);
}

/* The three cleans. Each Zephyr call ends with a DSB, so a clean is complete on
 * return. The first error stops it and is returned. */
static int clean_rect(const struct job *j)
{
	const struct placement *pl = j->pl;
	uint32_t *p = pl->dst + (size_t)pl->y * pl->dst_w + pl->x;

	for (uint32_t i = 0; i < pl->h; i++, p += pl->dst_w) {
		int rc = sys_cache_data_flush_range(p, pl->w * sizeof(uint32_t));

		if (rc != 0) {
			return rc;
		}
	}
	return 0;
}

static int clean_ranges(const struct job *j, int64_t n)
{
	uint8_t *base = (uint8_t *)j->pl->dst; /* on a cache line */

	for (size_t i = 0; i < (size_t)n; i++) {
		size_t start = ROUND_DOWN(ranges[i].offset, DCACHE_LINE);
		size_t end = ROUND_UP(ranges[i].offset + ranges[i].length, DCACHE_LINE);
		int rc = sys_cache_data_flush_range(base + start, end - start);

		if (rc != 0) {
			return rc;
		}
	}
	return 0;
}

static bool fail(const struct job *j, const char *what, int64_t value)
{
	printk("SYNC-BENCH error case=%s %s (%d)\n", j->name, what, (int)value);
	errors++;
	return false;
}

/*
 * The timed passes of one way; pass -1 is the untimed warm-up. The DSB after
 * the untimed blend completes its outstanding stores, so that they are not
 * charged to the clean, nor to the list instead of the flush.
 */
static bool time_way(const struct job *j, enum op op)
{
	for (int i = -1; i < ITERATIONS; i++) {
		int64_t covered = do_blend(j); /* untimed: the start state */
		int64_t n = j->n_ranges;
		int rc = 0;
		uint32_t t0 = k_uptime_get_32();
		uint32_t c0, c1, c2;

		__DSB();
		c0 = DWT->CYCCNT;
		switch (op) {
		case OP_BLEND:
			covered = do_blend(j);
			c1 = c2 = DWT->CYCCNT;
			break;
		case OP_RECT:
			rc = clean_rect(j);
			c1 = c2 = DWT->CYCCNT;
			break;
		case OP_LIST: /* with ranges-flush and ranges-total */
			n = do_list(j);
			c1 = DWT->CYCCNT;
			rc = clean_ranges(j, n);
			c2 = DWT->CYCCNT;
			break;
		default:
			rc = sys_cache_data_flush_all();
			c1 = c2 = DWT->CYCCNT;
			break;
		}

		if (k_uptime_get_32() - t0 >= 4000u) {
			/* CYCCNT is 32 bits: about 4.3 s at 996 MHz. */
			return fail(j, "a pass took 4 s or more, CYCCNT may wrap", i);
		}
		if (covered != j->covered) {
			return fail(j, "ce_blend returned another count", covered);
		}
		if (n != j->n_ranges) {
			return fail(j, "ce_blend_touched_ranges returned another count", n);
		}
		if (rc != 0) {
			return fail(j, "a D-cache clean failed", rc);
		}
		if (i < 0) {
			continue;
		}
		samples[op][i] = c1 - c0;
		if (op == OP_LIST) {
			samples[OP_FLUSH][i] = c2 - c1;
			samples[OP_TOTAL][i] = c2 - c0;
		}
	}
	return true;
}

/*
 * A debugger that disconnects during a run clears DEMCR, CYCCNT stops and a
 * sample can be 0. Called after the timing of a case, before its time lines.
 */
static bool counter_ok(const struct job *j)
{
#if defined(DCB)
	bool trace = (DCB->DEMCR & DCB_DEMCR_TRCENA_Msk) != 0;
#else
	bool trace = (CoreDebug->DEMCR & CoreDebug_DEMCR_TRCENA_Msk) != 0;
#endif

	if (!trace || (DWT->CTRL & DWT_CTRL_CYCCNTENA_Msk) == 0) {
		return fail(j, "the cycle counter was disabled", 0);
	}
	for (int op = 0; op < OP_COUNT; op++) {
		for (int i = 0; i < ITERATIONS; i++) {
			if (samples[op][i] == 0) {
				return fail(j, "a sample is 0 cycles, op", op);
			}
		}
	}
	return true;
}

static void sort_u32(uint32_t *v, size_t n)
{
	for (size_t i = 1; i < n; i++) {
		uint32_t x = v[i];
		size_t k = i;

		while (k > 0 && v[k - 1] > x) {
			v[k] = v[k - 1];
			k--;
		}
		v[k] = x;
	}
}

/* Cycles at core_hz to ns, rounded; used only after a case's timed passes. */
static uint64_t cycles_to_ns(uint32_t cycles)
{
	return ((uint64_t)cycles * 1000000000ull + core_hz / 2u) / core_hz;
}

enum way { WAY_NONE, WAY_RECT, WAY_RANGES, WAY_ALL };

/*
 * Checksum of the destination in memory after one blend over a fresh base and
 * one clean. The base is first written to memory and dropped from the cache.
 * After the clean the whole destination is invalidated, without a write-back,
 * so a dirty line that the clean missed is lost and memory still has the base
 * there. WAY_NONE does no clean.
 */
static bool memory_crc(const struct job *j, enum way way, uint32_t *crc)
{
	size_t bytes = j->dst.len * sizeof(uint32_t);
	int rc;

	for (size_t i = 0; i < j->dst.len; i++) {
		j->pl->dst[i] = PX_BASE;
	}
	rc = sys_cache_data_flush_and_invd_all();
	if (rc != 0) {
		return fail(j, "D-cache clean and invalidate failed", rc);
	}

	int64_t covered = do_blend(j);
	int64_t n = j->n_ranges;

	switch (way) {
	case WAY_RECT:
		rc = clean_rect(j);
		break;
	case WAY_RANGES:
		n = do_list(j);
		rc = clean_ranges(j, n);
		break;
	case WAY_ALL:
		rc = sys_cache_data_flush_all();
		break;
	default:
		break;
	}
	if (rc == 0) {
		rc = sys_cache_data_invd_range(j->pl->dst, bytes);
	}
	if (rc != 0) {
		return fail(j, "D-cache maintenance in the check failed", rc);
	}
	if (covered != j->covered || n != j->n_ranges) {
		return fail(j, "the blend of the check differs", covered);
	}
	*crc = crc32_ieee((const uint8_t *)j->pl->dst, bytes);
	return true;
}

/*
 * Were the cleans sufficient? The reference is the same blend followed by a
 * full clean; it must itself equal what the CPU sees without any maintenance.
 * The control skips the clean and must differ: otherwise a missed line would
 * not be noticed and an ok would mean nothing (nothing is written in the empty
 * case, so it has no control).
 */
static bool check_case(const struct job *j)
{
	uint32_t all, rect, rng, none;

	if (!memory_crc(j, WAY_ALL, &all) || !memory_crc(j, WAY_RECT, &rect) ||
	    !memory_crc(j, WAY_RANGES, &rng) || !memory_crc(j, WAY_NONE, &none)) {
		return false;
	}
	for (size_t i = 0; i < j->dst.len; i++) {
		j->pl->dst[i] = PX_BASE;
	}
	if (do_blend(j) != j->covered) {
		return fail(j, "the blend of the check differs", 0);
	}
	uint32_t cpu = crc32_ieee((const uint8_t *)j->pl->dst, j->dst.len * sizeof(uint32_t));
	bool control_ok = j->covered == 0 || none != all;

	printk("SYNC-BENCH check case=%s rect=%s ranges=%s all=%s control=%s crc=%08x\n", j->name,
	       rect == all ? "ok" : "fail", rng == all ? "ok" : "fail",
	       all == cpu ? "ok" : "fail",
	       j->covered == 0 ? "none" : (none != all ? "differs" : "same"), all);
	if (rect != all || rng != all || all != cpu || !control_ok) {
		return fail(j, "the check failed", 0);
	}
	return true;
}

static void run_case(const struct placement *pl, enum overlay o)
{
	struct job j = {
		.pl = pl,
		.dst = {
			.pixels = pl->dst,
			.len = (size_t)pl->dst_w * pl->dst_h,
			.width = pl->dst_w,
			.height = pl->dst_h,
			.stride = pl->dst_w,
		},
		.src = {
			.pixels = pl->src,
			.len = (size_t)pl->w * pl->h,
			.width = pl->w,
			.height = pl->h,
			.stride = pl->w,
		},
		.params = {
			.dst_format = CE_FORMAT_XRGB8888,
			.src_width = pl->w,
			.src_height = pl->h,
			.dst_x = pl->x,
			.dst_y = pl->y,
			.alpha = CE_ALPHA_OPAQUE,
			.blend = CE_BLEND_PREMULTIPLIED,
		},
	};
	uint32_t alpha_px = 0;

	snprintk(j.name, sizeof(j.name), "%ux%u-%s%s", pl->w, pl->h, overlay_name[o],
		 pl->dst == ocram_dst ? ".ocram" : "");
	if (ce_blend_map_words(pl->w, pl->h) != pl->map_words) {
		fail(&j, "the map has another size", 0);
		return;
	}

	for (size_t i = 0; i < j.dst.len; i++) {
		pl->dst[i] = PX_BASE;
	}
	for (uint32_t y = 0; y < pl->h; y++) {
		for (uint32_t x = 0; x < pl->w; x++) {
			uint32_t v = overlay_pixel(o, x, y, pl->w, pl->h);

			pl->src[(size_t)y * pl->w + x] = v;
			alpha_px += v != 0;
		}
	}

	j.covered = do_blend(&j);
	if (j.covered < 0 || (j.covered == 0) != (alpha_px == 0)) {
		fail(&j, "ce_blend returned", j.covered);
		return;
	}
	j.n_ranges = do_list(&j);
	/* A full list may have been widened: not the measurement meant here. */
	if (j.n_ranges < 0 || j.n_ranges >= MAX_RANGES) {
		fail(&j, "ce_blend_touched_ranges returned", j.n_ranges);
		return;
	}

	/* Lines each clean visits. The rows of every case are whole lines. */
	uint32_t rect_lines = pl->h * DIV_ROUND_UP(pl->w * sizeof(uint32_t), DCACHE_LINE);
	uint32_t range_lines = 0;

	for (size_t i = 0; i < (size_t)j.n_ranges; i++) {
		range_lines += (ROUND_UP(ranges[i].offset + ranges[i].length, DCACHE_LINE) -
				ROUND_DOWN(ranges[i].offset, DCACHE_LINE)) / DCACHE_LINE;
	}
	printk("SYNC-BENCH case=%s dst=%s src=%s map=%s surface=%ux%u rect=%ux%u at=%u,%u "
	       "covered=%u alpha_px=%u ranges=%u rect_lines=%u range_lines=%u\n",
	       j.name, pl->name, pl->name, pl->name, pl->dst_w, pl->dst_h, pl->w, pl->h, pl->x,
	       pl->y, (unsigned int)j.covered, alpha_px, (unsigned int)j.n_ranges, rect_lines,
	       range_lines);

	if (!time_way(&j, OP_BLEND) || !time_way(&j, OP_RECT) || !time_way(&j, OP_LIST) ||
	    !time_way(&j, OP_ALL)) {
		return;
	}
	if (!counter_ok(&j)) {
		return;
	}
	for (int op = 0; op < OP_COUNT; op++) {
		uint32_t *v = samples[op];

		sort_u32(v, ITERATIONS);
		printk("SYNC-BENCH time case=%s op=%s cycles_min=%u cycles_median=%u "
		       "cycles_max=%u ns_median=%" PRIu64 "\n",
		       j.name, op_name[op], v[0], v[(ITERATIONS - 1) / 2], v[ITERATIONS - 1],
		       cycles_to_ns(v[(ITERATIONS - 1) / 2]));
	}
	if (check_case(&j)) {
		cases_done++;
	}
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

	print_header();

	bool abi = CE_ABI_CHECK_BLEND();
	bool abi_range = CE_ABI_CHECK_BLEND_RANGE();
	bool dcache = (SCB->CCR & SCB_CCR_DC_Msk) != 0;

	printk("SYNC-BENCH info abi_check_blend=%d abi_check_blend_range=%d\n", abi ? 1 : 0,
	       abi_range ? 1 : 0);
	if (!abi || !abi_range || !dcache || core_hz == 0 || !dwt_init()) {
		printk("SYNC-BENCH error start-up failed (abi=%d range=%d dcache=%d hz=%u)\n",
		       abi ? 1 : 0, abi_range ? 1 : 0, dcache ? 1 : 0, core_hz);
		printk("SYNC-DONE status=fail cases=0 errors=1\n");
		return 0;
	}

	for (size_t p = 0; p < ARRAY_SIZE(places); p++) {
		for (int o = OVL_FULL; o <= OVL_EMPTY; o++) {
			run_case(&places[p], (enum overlay)o);
		}
	}
	printk("SYNC-DONE status=%s cases=%u errors=%u\n", errors == 0 ? "ok" : "fail",
	       cases_done, errors);
	return 0;
}
