/*
 * composition-blend timing on the i.MX RT1170 Cortex-M7 under Zephyr.
 *
 * Times ce_blend (crates/composition-ffi/include/composition_engine.h, the
 * C entry point to composition-blend) with the DWT cycle counter, over the
 * cases of drm-harness precompose-bench (tools/drm-harness/src/precompose.rs):
 * a full-output XRGB8888 base D (blue 0xFF002080) and centred overlays of
 * 64x64, 256x256, 1920x120 and the full output (each clipped to the output),
 * plus the overlay of rows A1-A6 (docs/board-scenarios.md), half the output
 * width by half its height at (w/4, h/4), which the harness does not list,
 * as opaque XRGB8888 (red 0xFFFF0000), premultiplied ARGB8888 0x80804020 on
 * every row (premul100) and on the top quarter of the rows only, the rest
 * alpha 0 (premul25). As in the harness, a premultiplied case rebuilds the
 * coverage map inside the timed call (ce_blend with a map) and the opaque
 * case blends without one. Small cases run a second time with every buffer
 * in on-chip SRAM (DTCM or OCRAM), named with a .dtcm or .ocram suffix.
 *
 * docs/precomposition-design.md section 9. Portability and timing evidence
 * only: never part of M1 to M3, and not the M3-06 choice.
 *
 * Output (printk, console UART). Non-bench lines:
 *   BENCH-INFO ...       board, build and memory facts; at=header and at=end
 *                        carry the uptime, to check the clock from the host
 *   CLOCK ...            core clock read at run time, and the build-time one
 *   CACHE ...            SCB->CCR D-cache and I-cache bits at run time
 *   DWT ...              cycle counter set-up and a check that it counts
 *   CASE-MEM case=<name> dst=<SDRAM|OCRAM|DTCM> src=<...> map=<...|none>
 *   CASE-CYCLES case=<name> covered=<n> min=<c> median=<c> max=<c>
 *   CASE-CHECK case=<name> ok|fail <why>
 *   BENCH-ERROR ...      something went wrong; BENCH-DONE then says fail
 * Bench lines (scripts/precompose-bench-summary-README.md, v1):
 *   PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=<WxH> format=XR24 iterations=<n>
 *   BENCH case=<name> dst=<WxH> src=<WxH> covered=<n> path=blend ns_min=<n> ns_median=<n> ns_max=<n>
 *   BENCH-END cases=<n>
 * The MCU has no wall clock: date=@DATE@ is a placeholder that
 * host/extract.sh replaces with the host's UTC time. Last line:
 *   BENCH-DONE status=<ok|fail> errors=<n>
 *
 * Two paths. path=blend times ce_blend alone (it does no cache maintenance).
 * path=blend+sync times the same call plus the D-cache clean of the rows it
 * wrote (sys_cache_data_flush_range), which a non-coherent display master
 * needs before it reads them; only for the buffers in cacheable memory (SDRAM
 * and OCRAM). The clean is inside the timed interval; no invalidate is done or
 * timed. Its extra line, printed before the timing:
 *   CASE-SYNC case=<name> clean=dst rows=<n> row_bytes=<n> calls=<n> ...
 */
#include <zephyr/kernel.h>
#include <zephyr/cache.h>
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
#include <string.h>

#include "composition_engine.h"

#if defined(CONFIG_BLEND_BENCH_OUTPUT_720X1280)
#define OUT_W 720u
#define OUT_H 1280u
#else
#define OUT_W 1920u
#define OUT_H 1080u
#endif

#define ITERATIONS CONFIG_BLEND_BENCH_ITERATIONS

/* Pixel values of tools/drm-harness/src/precompose.rs. */
#define PX_BASE 0xFF002080u        /* the base D, blue */
#define PX_OPAQUE 0xFFFF0000u      /* opaque overlay, red */
#define PX_TRANSLUCENT 0x80804020u /* premultiplied, alpha 0x80 */

/* D-cache line of the Cortex-M7 (d-cache-line-size of nxp_rt11xx_cm7.dtsi). */
#define DCACHE_LINE 32u
#if defined(CONFIG_DCACHE)
BUILD_ASSERT(CONFIG_DCACHE_LINE_SIZE == DCACHE_LINE, "buffers are aligned to 32-byte lines");
#endif

/* Words of a coverage map: one bit per run of 16 pixels, rows start on a word
 * (composition_engine.h, ce_blend_map_words). Checked at run time. */
#define MAP_WORDS(w, h) ((size_t)(h) * DIV_ROUND_UP(DIV_ROUND_UP((w), 16u), 32u))

/* The RAM image (ram.overlay, RAM-IMAGE.md) disables sdram0, which nothing
 * initialises there: the cases with buffers in SDRAM are left out. A board
 * without that node (the emulated one) keeps them. */
#if DT_NODE_EXISTS(DT_NODELABEL(sdram0)) && !DT_NODE_HAS_STATUS_OKAY(DT_NODELABEL(sdram0))
#define HAS_SDRAM 0
#else
#define HAS_SDRAM 1
#endif

/* Code linked into ITCM (the RAM image) is another case than code run from
 * flash, so its case names say so. */
#if DT_NODE_EXISTS(DT_NODELABEL(itcm)) && \
	DT_SAME_NODE(DT_CHOSEN(zephyr_flash), DT_NODELABEL(itcm))
#define CODE_SUFFIX ".code-itcm"
#else
#define CODE_SUFFIX ""
#endif

/* SDRAM (zephyr,sram of the EVK cm7 is sdram0, 64 MiB at 0x80000000):
 * the full-output base and overlay, and their map. __noinit: no zeroing of
 * 16 MB at boot; every buffer is filled before use. */
#if HAS_SDRAM
static uint32_t sdram_dst[OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t sdram_src[OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t sdram_map[MAP_WORDS(OUT_W, OUT_H)] __noinit __aligned(32);
#endif

/* DTCM (zephyr,dtcm, 256 KiB at 0x20000000, not cached): 64x64 cases. */
#define DTCM_PIXELS (64u * 64u)
static uint32_t dtcm_dst[DTCM_PIXELS] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_src[DTCM_PIXELS] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_map[MAP_WORDS(64u, 64u)] __dtcm_noinit_section __aligned(32);

/* OCRAM1 and OCRAM2 (512 KiB each at 0x20240000 and 0x202c0000, the
 * zephyr,memory-region nodes of nxp_rt1170.dtsi; NOLOAD sections): 64x64
 * and 256x256 cases, the destination in OCRAM1, source and map in OCRAM2. */
#define OCRAM_PIXELS (256u * 256u)
#define OCRAM1_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram1)))
#define OCRAM2_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram2)))
static uint32_t ocram_dst[OCRAM_PIXELS] OCRAM1_SECTION __aligned(32);
static uint32_t ocram_src[OCRAM_PIXELS] OCRAM2_SECTION __aligned(32);
static uint32_t ocram_map[MAP_WORDS(256u, 256u)] OCRAM2_SECTION __aligned(32);

enum kind { KIND_OPAQUE, KIND_PREMUL100, KIND_PREMUL25 };
static const char *const kind_name[] = {"opaque", "premul100", "premul25"};

enum mem { MEM_SDRAM, MEM_DTCM, MEM_OCRAM };

/* One memory placement: where dst, src and map live and how big they are. */
struct placement {
	const char *suffix; /* appended to the case name; "" for SDRAM */
	const char *dst_name, *src_name, *map_name;
	uint32_t *dst, *src, *map;
	size_t dst_words, src_words, map_words;
	bool full_output; /* dst is the full output with the overlay centred */
	bool cacheable;   /* mapped write-back by the board's MPU table: has blend+sync cases */
};

static const struct placement places[] = {
#if HAS_SDRAM
	[MEM_SDRAM] = {"", "SDRAM", "SDRAM", "SDRAM", sdram_dst, sdram_src, sdram_map,
		       ARRAY_SIZE(sdram_dst), ARRAY_SIZE(sdram_src), ARRAY_SIZE(sdram_map),
		       true, true},
#endif
	[MEM_DTCM] = {".dtcm", "DTCM", "DTCM", "DTCM", dtcm_dst, dtcm_src, dtcm_map,
		      ARRAY_SIZE(dtcm_dst), ARRAY_SIZE(dtcm_src), ARRAY_SIZE(dtcm_map), false,
		      false},
	[MEM_OCRAM] = {".ocram", "OCRAM", "OCRAM", "OCRAM", ocram_dst, ocram_src, ocram_map,
		       ARRAY_SIZE(ocram_dst), ARRAY_SIZE(ocram_src), ARRAY_SIZE(ocram_map),
		       false, true},
};

/* A case: the overlay size asked for, and where its buffers are. */
struct bench_case {
	uint32_t w, h;
	enum mem mem;
	bool part_lines; /* written rows may start or end inside a cache line */
};

static const struct bench_case cases[] = {
#if HAS_SDRAM
	/* drm-harness sizes over the full-output base in SDRAM. */
	{64, 64, MEM_SDRAM},
	{256, 256, MEM_SDRAM},
	{1920, 120, MEM_SDRAM},
	{OUT_W, OUT_H, MEM_SDRAM},
	/* The overlay of rows A1-A6, (w/2) x (h/2); centred, so at (w/4, h/4)
	 * (docs/precompose-overlay-sizes-source.md). At 720x1280 x = 180 px is
	 * 720 bytes, the middle of a line, so its clean covers more than the
	 * written bytes. */
	{OUT_W / 2, OUT_H / 2, MEM_SDRAM, true},
#endif
	/* On-chip SRAM: the destination is a surface of the overlay's size. */
	{64, 64, MEM_DTCM},
	{64, 64, MEM_OCRAM},
	{256, 256, MEM_OCRAM},
};

static uint32_t samples[ITERATIONS];
static uint32_t core_hz;
/* The vendor prefix of soc= in the header line. Only an RT11xx build has one:
 * its line reads nxp,mimxrt1176, and another SoC (the emulated board that
 * builds this source) is not called NXP's. */
#define SOC_VENDOR (IS_ENABLED(CONFIG_SOC_SERIES_IMXRT11XX) ? "nxp," : "")

static unsigned int errors;
static unsigned int bench_lines;

#if defined(DCB)
#define DEMCR_REG DCB->DEMCR
#define DEMCR_TRCENA DCB_DEMCR_TRCENA_Msk
#else
#define DEMCR_REG CoreDebug->DEMCR
#define DEMCR_TRCENA CoreDebug_DEMCR_TRCENA_Msk
#endif

/* Enables the DWT cycle counter (docs/cortex-m7-dwt-timing-source.md:
 * TRCENA, the M7 lock, CYCCNT = 0, CYCCNTENA) and checks that it counts. */
static bool dwt_init(void)
{
	DEMCR_REG |= DEMCR_TRCENA;
	uint32_t lsr = DWT->LSR;
	bool unlocked = false;

	if ((lsr & ITM_LSR_PRESENT_Msk) && (lsr & ITM_LSR_ACCESS_Msk)) {
		DWT->LAR = 0xC5ACCE55u;
		unlocked = true;
	}
	if (DWT->CTRL & DWT_CTRL_NOCYCCNT_Msk) {
		printk("BENCH-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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

	printk("DWT lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u read_overhead_cycles=%u\n",
	       lsr, unlocked ? 1 : 0, DWT->CTRL, b - a, c1 - c0);
	if (b == a) {
		printk("BENCH-ERROR DWT CYCCNT does not count\n");
		return false;
	}
	return true;
}

/* Longest sample accepted: CYCCNT is 32 bits, about 4.3 s at 996 MHz. */
#define SAMPLE_MAX_MS 4000u

/* Allowed difference between CYCCNT and the uptime over one sample. Both
 * uptime reads round down to a whole ms, so their difference is off by less
 * than 1 ms either way. The other 1 ms is for the code between an uptime read
 * and its CYCCNT read, a tick interrupt included. */
#define UPTIME_SLACK_MS 2u
BUILD_ASSERT(CONFIG_SYS_CLOCK_TICKS_PER_SEC >= 1000, "UPTIME_SLACK_MS assumes ticks of at most 1 ms");

/* Checks one sample against the uptime around it: too long for CYCCNT, or a
 * counter that stopped or was rewritten in mid-sample. The uptime comes from
 * SysTick, which counts the same processor clock, so the build-time rate is
 * the right one here whatever the real clock is. A sample of up to
 * UPTIME_SLACK_MS has no lower bound: counter_ok covers those. */
static bool sample_ok(const char *name, int i, uint32_t cycles, uint32_t ms)
{
	if (ms >= SAMPLE_MAX_MS) {
		printk("BENCH-ERROR case=%s iteration %d took %u ms, CYCCNT may wrap\n", name, i,
		       ms);
		errors++;
		return false;
	}

	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (cycles < least || cycles > most) {
		printk("BENCH-ERROR case=%s iteration %d counted %u cycles in %u ms of uptime, "
		       "the cycle counter stopped or was changed\n",
		       name, i, cycles, ms);
		errors++;
		return false;
	}
	return true;
}

/* After a case's loop: the counter is still enabled and no sample is 0. A
 * debugger that disconnects can clear DEMCR.TRCENA at any time. */
static bool counter_ok(const char *name)
{
	uint32_t demcr = DEMCR_REG;
	uint32_t ctrl = DWT->CTRL;
	uint32_t least = UINT32_MAX;

	for (int i = 0; i < ITERATIONS; i++) {
		least = MIN(least, samples[i]);
	}
	if ((demcr & DEMCR_TRCENA) && (ctrl & DWT_CTRL_CYCCNTENA_Msk) && least != 0) {
		return true;
	}
	printk("BENCH-ERROR case=%s cycle counter stopped: DEMCR=0x%08x CTRL=0x%08x min=%u\n", name,
	       demcr, ctrl, least);
	errors++;
	return false;
}

static void print_clock(void)
{
	uint32_t m7 = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	uint32_t hw = (uint32_t)sys_clock_hw_cycles_per_sec();

	/* SystemCoreClock is printed only to show it is not used: the hal's
	 * value is a stale default on this part (docs/cortex-m7-dwt-timing-source.md). */
	printk("CLOCK m7_root_hz=%u sys_clock_hw_cycles_per_sec=%u SystemCoreClock=%u (unused)\n",
	       m7, hw, (unsigned int)SystemCoreClock);
	if (m7 != 0) {
		core_hz = m7;
		printk("CLOCK ns_from=m7_root hz=%u\n", core_hz);
	} else {
		core_hz = hw;
		printk("CLOCK ns_from=sys_clock_hw_cycles_per_sec hz=%u (m7 root read 0)\n",
		       core_hz);
	}
}

static void print_cache(void)
{
	uint32_t ccr = SCB->CCR;

	printk("CACHE dcache=%s icache=%s ccr=0x%08x (board default, not changed by the app)\n",
	       (ccr & SCB_CCR_DC_Msk) ? "on" : "off", (ccr & SCB_CCR_IC_Msk) ? "on" : "off",
	       ccr);
}

static void fill(uint32_t *p, size_t words, uint32_t v)
{
	for (size_t i = 0; i < words; i++) {
		p[i] = v;
	}
}

/* precompose.rs Kind::pixel: rows below ceil(h / 4) are alpha 0 in premul25. */
static uint32_t overlay_pixel(enum kind k, uint32_t y, uint32_t h)
{
	switch (k) {
	case KIND_OPAQUE:
		return PX_OPAQUE;
	case KIND_PREMUL25:
		return y < DIV_ROUND_UP(h, 4u) ? PX_TRANSLUCENT : 0u;
	default:
		return PX_TRANSLUCENT;
	}
}

static int cmp_u32(const void *a, const void *b)
{
	uint32_t x = *(const uint32_t *)a, y = *(const uint32_t *)b;

	return x < y ? -1 : x > y;
}

static void sort_u32(uint32_t *v, size_t n)
{
	/* Insertion sort: n is at most 1000, outside the timing. */
	for (size_t i = 1; i < n; i++) {
		uint32_t x = v[i];
		size_t j = i;

		while (j > 0 && cmp_u32(&v[j - 1], &x) > 0) {
			v[j] = v[j - 1];
			j--;
		}
		v[j] = x;
	}
}

static uint64_t cycles_to_ns(uint32_t cycles)
{
	return ((uint64_t)cycles * 1000000000ull + core_hz / 2u) / core_hz;
}

/* The destination rows a blend wrote, as whole cache lines. */
struct clean_range {
	uint32_t *first;     /* first written pixel */
	size_t stride_words; /* of the destination surface */
	size_t bytes;        /* per call */
	uint32_t calls;      /* one per row; 1 when the rows are contiguous */
};

/* Cleans the range to memory; the first error stops it and is returned. The
 * Zephyr call ends with a DSB (CMSIS SCB_CleanDCache_by_Addr), so the clean is
 * complete on return. */
static int clean_dst(const struct clean_range *r)
{
	uint32_t *p = r->first;

	for (uint32_t i = 0; i < r->calls; i++, p += r->stride_words) {
		int rc = sys_cache_data_flush_range(p, r->bytes);

		if (rc != 0) {
			return rc;
		}
	}
	return 0;
}

/* The path=blend+sync samples. Every timed interval is ce_blend plus
 * clean_dst. path=blend starts each timed call right after a ce_blend of the
 * same arguments with nothing cleaned; so that this path starts from the same
 * state, and not from the lines its own previous clean left clean, an untimed
 * ce_blend runs before each timed interval. */
static bool time_blend_sync(const char *name, const ce_blend_surface *dst,
			    const ce_blend_surface *src, const ce_blend_params *params,
			    uint32_t *map, size_t map_n, int64_t covered,
			    const struct clean_range *range)
{
	/* Warm-up of the clean, untimed (the caller has just blended). */
	int rc = clean_dst(range);

	if (rc != 0) {
		printk("BENCH-ERROR case=%s warm-up D-cache clean returned %d\n", name, rc);
		errors++;
		return false;
	}

	for (int i = 0; i < ITERATIONS; i++) {
		int64_t prep = ce_blend(dst, src, params, map, map_n); /* untimed */
		uint32_t t0 = k_uptime_get_32();
		uint32_t c0 = DWT->CYCCNT;
		int64_t n = ce_blend(dst, src, params, map, map_n);

		rc = clean_dst(range);

		uint32_t c1 = DWT->CYCCNT;
		uint32_t t1 = k_uptime_get_32();

		if (rc != 0) {
			printk("BENCH-ERROR case=%s iteration %d D-cache clean returned %d\n", name,
			       i, rc);
			errors++;
			return false;
		}
		if (prep != covered || n != covered) {
			printk("BENCH-ERROR case=%s iteration %d wrote %" PRId64 " and %" PRId64
			       " pixels, warm-up %" PRId64 "\n",
			       name, i, prep, n, covered);
			errors++;
			return false;
		}
		samples[i] = c1 - c0;
		if (!sample_ok(name, i, samples[i], t1 - t0)) {
			return false;
		}
	}
	return true;
}

static void run_case(const struct bench_case *bc, enum kind k, bool sync)
{
	const struct placement *pl = &places[bc->mem];
	char name[64];

	snprintk(name, sizeof(name), "%ux%u-%s-blend%s%s" CODE_SUFFIX, bc->w, bc->h, kind_name[k],
		 sync ? "+sync" : "", pl->suffix);

	/* precompose.rs placement(): clipped to the output, centred on it. */
	uint32_t w = MIN(bc->w, OUT_W), h = MIN(bc->h, OUT_H);
	uint32_t dst_w = OUT_W, dst_h = OUT_H, pos_x = (OUT_W - w) / 2, pos_y = (OUT_H - h) / 2;

	if (!pl->full_output) {
		dst_w = w;
		dst_h = h;
		pos_x = 0;
		pos_y = 0;
	}
	bool map_used = k != KIND_OPAQUE;
	size_t need_map = ce_blend_map_words(w, h);

	printk("CASE-MEM case=%s dst=%s src=%s map=%s dst_surface=%ux%u at=%u,%u\n", name,
	       pl->dst_name, pl->src_name, map_used ? pl->map_name : "none", dst_w, dst_h,
	       pos_x, pos_y);

	if ((size_t)dst_w * dst_h > pl->dst_words || (size_t)w * h > pl->src_words ||
	    (map_used && need_map > pl->map_words)) {
		printk("BENCH-ERROR case=%s buffers too small (map needs %zu words)\n", name,
		       need_map);
		errors++;
		return;
	}

	fill(pl->dst, (size_t)dst_w * dst_h, PX_BASE);
	for (uint32_t y = 0; y < h; y++) {
		fill(pl->src + (size_t)y * w, w, overlay_pixel(k, y, h));
	}

	ce_blend_surface dst = {
		.pixels = pl->dst,
		.len = (size_t)dst_w * dst_h,
		.width = dst_w,
		.height = dst_h,
		.stride = dst_w,
	};
	ce_blend_surface src = {
		.pixels = pl->src,
		.len = (size_t)w * h,
		.width = w,
		.height = h,
		.stride = w,
	};
	ce_blend_params params = {
		.dst_format = CE_FORMAT_XRGB8888,
		.src_x = 0,
		.src_y = 0,
		.src_width = w,
		.src_height = h,
		.dst_x = pos_x,
		.dst_y = pos_y,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = k == KIND_OPAQUE ? CE_BLEND_OPAQUE : CE_BLEND_PREMULTIPLIED,
	};
	uint32_t *map = map_used ? pl->map : NULL;
	size_t map_n = map_used ? need_map : 0;

	/* Warm-up, untimed. */
	int64_t covered = ce_blend(&dst, &src, &params, map, map_n);

	if (covered <= 0) {
		printk("BENCH-ERROR case=%s warm-up ce_blend returned %" PRId64 "\n", name,
		       covered);
		errors++;
		return;
	}

	/* The rows with a non-zero alpha, which are the ones written. */
	uint32_t rows = k == KIND_PREMUL25 ? DIV_ROUND_UP(h, 4u) : h;

	if (covered != (int64_t)w * rows) {
		printk("BENCH-ERROR case=%s covered=%" PRId64 ", expected %u rows of %u pixels\n",
		       name, covered, rows, w);
		errors++;
		return;
	}

	if (sync) {
		bool contiguous = w == dst_w;
		struct clean_range range = {
			.first = pl->dst + (size_t)pos_y * dst_w + pos_x,
			.stride_words = dst_w,
			.bytes = (size_t)w * sizeof(uint32_t) * (contiguous ? rows : 1u),
			.calls = contiguous ? 1u : rows,
		};

		printk("CASE-SYNC case=%s clean=dst rows=%u row_bytes=%zu calls=%u "
		       "start=after_untimed_ce_blend src_invalidate=none\n",
		       name, rows, (size_t)w * sizeof(uint32_t), range.calls);
		if (!(SCB->CCR & SCB_CCR_DC_Msk)) {
			printk("BENCH-ERROR case=%s D-cache is off, a clean would measure nothing\n",
			       name);
			errors++;
			return;
		}
		/* The clean takes every line the range touches; only a part_lines
		 * case may start or end inside one. */
		bool whole_lines = ((uintptr_t)range.first | range.bytes |
				    (dst_w * sizeof(uint32_t))) % DCACHE_LINE == 0;

		if (!whole_lines && !bc->part_lines) {
			printk("BENCH-ERROR case=%s clean range is not whole cache lines\n", name);
			errors++;
			return;
		}
		if (!time_blend_sync(name, &dst, &src, &params, map, map_n, covered, &range)) {
			return;
		}
	} else {
		for (int i = 0; i < ITERATIONS; i++) {
			uint32_t t0 = k_uptime_get_32();
			uint32_t c0 = DWT->CYCCNT;
			int64_t n = ce_blend(&dst, &src, &params, map, map_n);
			uint32_t c1 = DWT->CYCCNT;
			uint32_t t1 = k_uptime_get_32();

			if (n != covered) {
				printk("BENCH-ERROR case=%s iteration %d wrote %" PRId64
				       " pixels, warm-up %" PRId64 "\n",
				       name, i, n, covered);
				errors++;
				return;
			}
			samples[i] = c1 - c0;
			if (!sample_ok(name, i, samples[i], t1 - t0)) {
				return;
			}
		}
	}
	if (!counter_ok(name)) {
		return;
	}

	/* Sanity of the result, outside the timing. */
	uint32_t first = pl->dst[(size_t)pos_y * dst_w + pos_x];
	uint32_t last_row = pl->dst[(size_t)(pos_y + h - 1) * dst_w + pos_x];
	bool ok;
	const char *why;

	switch (k) {
	case KIND_OPAQUE:
		ok = first == PX_OPAQUE && last_row == PX_OPAQUE;
		why = "opaque copy";
		break;
	case KIND_PREMUL100:
		ok = first != PX_BASE && last_row != PX_BASE;
		why = "every row blended";
		break;
	default:
		ok = first != PX_BASE && (h < 4 || last_row == PX_BASE);
		why = "top quarter blended, last row untouched";
		break;
	}
	printk("CASE-CHECK case=%s %s %s first=0x%08x last_row=0x%08x\n", name,
	       ok ? "ok" : "fail", why, first, last_row);
	if (!ok) {
		errors++;
	}

	sort_u32(samples, ITERATIONS);
	uint32_t cmin = samples[0], cmed = samples[(ITERATIONS - 1) / 2],
		 cmax = samples[ITERATIONS - 1];

	printk("CASE-CYCLES case=%s covered=%" PRId64 " min=%u median=%u max=%u\n", name,
	       covered, cmin, cmed, cmax);
	printk("BENCH case=%s dst=%ux%u src=%ux%u covered=%" PRId64
	       " path=%s ns_min=%" PRIu64 " ns_median=%" PRIu64 " ns_max=%" PRIu64 "\n",
	       name, w, h, w, h, covered, sync ? "blend+sync" : "blend", cycles_to_ns(cmin),
	       cycles_to_ns(cmed), cycles_to_ns(cmax));
	bench_lines++;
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

	printk("BENCH-INFO app=rt1170_blend_bench board=%s output=%ux%u iterations=%d\n",
	       CONFIG_BOARD_TARGET, OUT_W, OUT_H, ITERATIONS);
#if HAS_SDRAM
	printk("BENCH-INFO buffers sdram_dst=%p sdram_src=%p sdram_map=%p\n", sdram_dst,
	       sdram_src, sdram_map);
#endif
	printk("BENCH-INFO buffers dtcm_dst=%p dtcm_src=%p dtcm_map=%p\n", dtcm_dst, dtcm_src,
	       dtcm_map);
	printk("BENCH-INFO buffers ocram_dst=%p ocram_src=%p ocram_map=%p\n", ocram_dst,
	       ocram_src, ocram_map);
	/* The same in every case, .dtcm ones included. Bit 0 of a function
	 * pointer is the Thumb bit. */
	printk("BENCH-INFO placement ce_blend=%p main_stack=%p\n",
	       (void *)((uintptr_t)ce_blend & ~(uintptr_t)1), __builtin_frame_address(0));

	bool abi = CE_ABI_CHECK_BLEND();

	printk("BENCH-INFO abi_check_blend=%d\n", abi ? 1 : 0);
	print_clock();
	print_cache();
	if (!abi || core_hz == 0 || !dwt_init()) {
		printk("BENCH-ERROR start-up failed (abi=%d hz=%u)\n", abi ? 1 : 0, core_hz);
		printk("BENCH-DONE status=fail errors=1\n");
		return 0;
	}

	/* This uptime and the one before BENCH-END let a host that timestamps the
	 * lines check the clock (README, "Clock and cycles"). */
	printk("BENCH-INFO at=header uptime_ms=%" PRId64 "\n", k_uptime_get());
	/* Header: the format token as drm-harness prints it (XRGB8888 -> XR24). */
	printk("PRECOMPOSE-BENCH v1 date=@DATE@ soc=%s%s output=%ux%u format=XR24 "
	       "iterations=%d\n",
	       SOC_VENDOR, CONFIG_SOC, OUT_W, OUT_H, ITERATIONS);
	for (size_t c = 0; c < ARRAY_SIZE(cases); c++) {
		for (int k = KIND_OPAQUE; k <= KIND_PREMUL25; k++) {
			run_case(&cases[c], (enum kind)k, false);
		}
	}
	/* After all path=blend cases, so that their sequence is unchanged. */
	for (size_t c = 0; c < ARRAY_SIZE(cases); c++) {
		if (!places[cases[c].mem].cacheable) {
			continue;
		}
		for (int k = KIND_OPAQUE; k <= KIND_PREMUL25; k++) {
			run_case(&cases[c], (enum kind)k, true);
		}
	}
	printk("BENCH-INFO at=end uptime_ms=%" PRId64 "\n", k_uptime_get());
	printk("BENCH-END cases=%u\n", bench_lines);
	printk("BENCH-DONE status=%s errors=%u\n", errors == 0 ? "ok" : "fail", errors);
	return 0;
}
