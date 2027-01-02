/*
 * The same opaque overlay through ce_blend and through ce_blend_copy_opaque,
 * timed on the i.MX RT1170 Cortex-M7 under Zephyr.
 *
 * Both are entry points of crates/composition-ffi/include/composition_engine.h
 * and leave the same pixels for an opaque overlay at full plane alpha. ce_blend
 * loads each destination pixel and runs the general arithmetic;
 * ce_blend_copy_opaque never loads the destination. Each call is timed with the
 * DWT cycle counter, alone and with the D-cache clean of the rows it wrote.
 * Counter, clock, clean, cache state and boot delay follow
 * tests/board/rt1170_blend_bench.
 *
 * Portability and timing evidence only: never part of M1 to M3, and not the
 * M3-06 choice.
 *
 * Output (printk, console UART); README.md explains every line:
 *   BENCH-INFO, CLOCK, CACHE, DWT                 as rt1170_blend_bench
 *   PRECOMPOSE-BENCH v1, BENCH, BENCH-END         the ce_blend runs, in the
 *       format of scripts/precompose-bench-summary-README.md
 *   COPY-BENCH path=<copy|copy+sync> case=<name> ...   the copy runs, for which
 *       that format has no path name. path= comes first on purpose: a tool that
 *       looks for the text "BENCH case=" must not take the line for a v1 one.
 *   CASE-MEM, CASE-CHECK, CASE-SYNC, CASE-CYCLES, CASE-RESULT   per case or run
 *   BENCH-ERROR ...                               the run then ends in fail
 *   COPY-BENCH-DONE status=<ok|fail> errors=<n>   always the last line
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

#include "composition_engine.h"

/* The full frame: the base surface of the SDRAM cases. */
#define OUT_W 1280u
#define OUT_H 720u

#define ITERATIONS CONFIG_COPY_BENCH_ITERATIONS

/* Pixel values of rt1170_blend_bench. */
#define PX_BASE 0xFF002080u   /* the base, blue */
#define PX_OPAQUE 0xFFFF0000u /* the timed overlay, red */

/* D-cache line of the Cortex-M7 (d-cache-line-size of nxp_rt11xx_cm7.dtsi). */
#define DCACHE_LINE 32u
#if defined(CONFIG_DCACHE)
BUILD_ASSERT(CONFIG_DCACHE_LINE_SIZE == DCACHE_LINE, "buffers are aligned to 32-byte lines");
#endif

/* SDRAM (zephyr,sram of the EVK cm7 is sdram0, 64 MiB at 0x80000000).
 * __noinit: every buffer is filled before use. ref holds the pixels of
 * ce_blend for the comparison, in every case; it is never timed. */
static uint32_t sdram_dst[OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t sdram_src[OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t ref[OUT_W * OUT_H] __noinit __aligned(32);

/* On chip, for the 64x64 overlay: DTCM (zephyr,dtcm, not cached), and OCRAM1
 * (destination) with OCRAM2 (source), the zephyr,memory-region nodes of
 * nxp_rt1170.dtsi (cached, NOLOAD sections). */
#define CHIP_PIXELS (64u * 64u)
#define OCRAM1_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram1)))
#define OCRAM2_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram2)))
static uint32_t dtcm_dst[CHIP_PIXELS] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_src[CHIP_PIXELS] __dtcm_noinit_section __aligned(32);
static uint32_t ocram_dst[CHIP_PIXELS] OCRAM1_SECTION __aligned(32);
static uint32_t ocram_src[CHIP_PIXELS] OCRAM2_SECTION __aligned(32);

/* Where the buffers of a case live. */
struct placement {
	const char *suffix; /* appended to the case name; "" for SDRAM */
	const char *name;
	uint32_t *dst, *src;
	size_t words;     /* of dst, and of src */
	bool full_output; /* dst is the full frame with the overlay centred */
	bool cacheable;   /* write-back in the board's MPU table: has +sync runs */
};

static const struct placement sdram = {
	"", "SDRAM", sdram_dst, sdram_src, ARRAY_SIZE(sdram_dst), true, true};
static const struct placement dtcm = {
	".dtcm", "DTCM", dtcm_dst, dtcm_src, ARRAY_SIZE(dtcm_dst), false, false};
static const struct placement ocram = {
	".ocram", "OCRAM", ocram_dst, ocram_src, ARRAY_SIZE(ocram_dst), false, true};

struct bench_case {
	uint32_t w, h;
	const struct placement *pl;
};

static const struct bench_case cases[] = {
	{OUT_W, OUT_H, &sdram},
	{960, 540, &sdram},
	{64, 64, &sdram},
	{64, 64, &dtcm},
	{64, 64, &ocram},
};

enum op { OP_BLEND, OP_COPY };
static const char *const op_name[] = {"blend", "copy"};

static uint32_t samples[ITERATIONS];
static uint32_t core_hz;
/* The vendor prefix of soc= in the header line. Only an RT11xx build has one:
 * its line reads nxp,mimxrt1176, and another SoC (the emulated board that
 * might build this source) is not called NXP's. */
#define SOC_VENDOR (IS_ENABLED(CONFIG_SOC_SERIES_IMXRT11XX) ? "nxp," : "")

static unsigned int errors;
static unsigned int bench_lines; /* BENCH lines: the ce_blend runs */
static unsigned int copy_lines;  /* COPY-BENCH lines: the copy runs */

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

/* The destination rows a call wrote, as whole cache lines. */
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

/* One case, set up for both entry points: the same structures go to each. */
struct work {
	ce_blend_surface dst, src;
	ce_blend_params params;
	struct clean_range range;
	char size[32]; /* "<W>x<H>-opaque" */
	const struct placement *pl;
};

/* No map: ce_blend neither builds nor reads one for CE_BLEND_OPAQUE. */
static ALWAYS_INLINE int64_t call_op(enum op op, const struct work *wk)
{
	return op == OP_BLEND ? ce_blend(&wk->dst, &wk->src, &wk->params, NULL, 0)
			      : ce_blend_copy_opaque(&wk->dst, &wk->src, &wk->params);
}

/* Overlay pixels for the comparison: every pixel another value, alpha bytes
 * other than 0xFF among them (an opaque source's alpha byte is ignored). */
static uint32_t pattern(uint32_t i)
{
	return i * 2654435761u ^ (i >> 7);
}

/* Both entry points over the same base with the same patterned overlay; then
 * every pixel of the destination surface is compared, outside the overlay too.
 * The pixels of ce_blend are also compared with the expected ones, so that two
 * calls that both do nothing do not pass. */
static bool same_pixels(const struct work *wk)
{
	const ce_blend_params *p = &wk->params;
	size_t n = wk->dst.len;
	int64_t want = (int64_t)wk->src.width * wk->src.height;

	for (size_t i = 0; i < wk->src.len; i++) {
		wk->src.pixels[i] = pattern(i);
	}
	fill(wk->dst.pixels, n, PX_BASE);
	int64_t blended = call_op(OP_BLEND, wk);

	for (size_t i = 0; i < n; i++) {
		ref[i] = wk->dst.pixels[i];
	}
	fill(wk->dst.pixels, n, PX_BASE);
	int64_t copied = call_op(OP_COPY, wk);

	uint32_t differ = 0, wrong = 0;
	size_t first = 0;

	for (size_t i = 0; i < n; i++) {
		/* Wraps to a large value left of and above the overlay. */
		uint32_t x = i % wk->dst.stride - p->dst_x;
		uint32_t y = i / wk->dst.stride - p->dst_y;
		uint32_t expected = x < p->src_width && y < p->src_height
					    ? pattern(y * wk->src.stride + x) | 0xFF000000u
					    : PX_BASE;

		if (wk->dst.pixels[i] != ref[i] && differ++ == 0) {
			first = i;
		}
		wrong += ref[i] != expected;
	}

	bool ok = blended == want && copied == want && differ == 0 && wrong == 0;

	printk("CASE-CHECK case=%s%s %s blend_returned=%" PRId64 " copy_returned=%" PRId64
	       " pixels=%zu differ=%u blend_wrong=%u\n",
	       wk->size, wk->pl->suffix, ok ? "ok" : "fail", blended, copied, n, differ, wrong);
	if (differ != 0) {
		printk("BENCH-ERROR case=%s%s the two paths differ, first at %u,%u: blend=0x%08x "
		       "copy=0x%08x\n",
		       wk->size, wk->pl->suffix, (uint32_t)(first % wk->dst.stride),
		       (uint32_t)(first / wk->dst.stride), ref[first], wk->dst.pixels[first]);
	}
	if (!ok) {
		errors++;
	}
	return ok;
}

/* The timed loop. As in rt1170_blend_bench, every timed call starts right after
 * a call with the same arguments to the same entry point with nothing cleaned;
 * with sync, where the previous iteration ended in a clean, that is an untimed
 * call before each timed interval. */
static bool time_op(const char *name, enum op op, bool sync, const struct work *wk)
{
	int64_t want = (int64_t)wk->src.width * wk->src.height;
	int64_t warm = call_op(op, wk); /* warm-up, untimed */
	int rc = sync ? clean_dst(&wk->range) : 0;

	if (warm != want || rc != 0) {
		printk("BENCH-ERROR case=%s warm-up returned %" PRId64 ", clean %d\n", name, warm,
		       rc);
		errors++;
		return false;
	}
	for (int i = 0; i < ITERATIONS; i++) {
		int64_t prep = sync ? call_op(op, wk) : want; /* untimed */
		uint32_t t0 = k_uptime_get_32();
		uint32_t c0 = DWT->CYCCNT;
		int64_t n = call_op(op, wk);

		if (sync) {
			rc = clean_dst(&wk->range);
		}

		uint32_t c1 = DWT->CYCCNT;
		uint32_t t1 = k_uptime_get_32();

		if (prep != want || n != want || rc != 0) {
			printk("BENCH-ERROR case=%s iteration %d returned %" PRId64 " and %" PRId64
			       ", clean %d\n",
			       name, i, prep, n, rc);
			errors++;
			return false;
		}
		samples[i] = c1 - c0;
		if (!sample_ok(name, i, samples[i], t1 - t0)) {
			return false;
		}
	}
	return counter_ok(name);
}

static void run_op(enum op op, bool sync, const struct work *wk)
{
	uint32_t w = wk->src.width, h = wk->src.height;
	char name[64];

	snprintk(name, sizeof(name), "%s-%s%s%s", wk->size, op_name[op], sync ? "+sync" : "",
		 wk->pl->suffix);
	if (sync) {
		printk("CASE-SYNC case=%s clean=dst rows=%u row_bytes=%zu calls=%u "
		       "start=after_untimed_%s src_invalidate=none\n",
		       name, h, (size_t)w * sizeof(uint32_t), wk->range.calls,
		       op == OP_BLEND ? "ce_blend" : "ce_blend_copy_opaque");
		if (!(SCB->CCR & SCB_CCR_DC_Msk)) {
			printk("BENCH-ERROR case=%s D-cache is off, a clean would measure nothing\n",
			       name);
			errors++;
			return;
		}
	}

	fill(wk->src.pixels, wk->src.len, PX_OPAQUE);
	fill(wk->dst.pixels, wk->dst.len, PX_BASE);
	if (!time_op(name, op, sync, wk)) {
		return;
	}

	/* The timed calls left the overlay, outside the timing. */
	const uint32_t *overlay = wk->range.first;
	uint32_t wrong = 0;

	for (uint32_t y = 0; y < h; y++) {
		for (uint32_t x = 0; x < w; x++) {
			wrong += overlay[(size_t)y * wk->dst.stride + x] != PX_OPAQUE;
		}
	}
	printk("CASE-RESULT case=%s %s wrong=%u\n", name, wrong == 0 ? "ok" : "fail", wrong);
	if (wrong != 0) {
		printk("BENCH-ERROR case=%s the timed calls left wrong pixels\n", name);
		errors++;
		return;
	}

	sort_u32(samples, ITERATIONS);
	uint32_t cmin = samples[0], cmed = samples[(ITERATIONS - 1) / 2],
		 cmax = samples[ITERATIONS - 1];

	if (op == OP_BLEND) {
		printk("CASE-CYCLES case=%s covered=%u min=%u median=%u max=%u\n", name, w * h,
		       cmin, cmed, cmax);
		printk("BENCH case=%s dst=%ux%u src=%ux%u covered=%u path=%s ns_min=%" PRIu64
		       " ns_median=%" PRIu64 " ns_max=%" PRIu64 "\n",
		       name, w, h, w, h, w * h, sync ? "blend+sync" : "blend",
		       cycles_to_ns(cmin), cycles_to_ns(cmed), cycles_to_ns(cmax));
		bench_lines++;
	} else {
		printk("COPY-BENCH path=%s case=%s dst=%ux%u src=%ux%u covered=%u cycles_min=%u "
		       "cycles_median=%u cycles_max=%u ns_min=%" PRIu64 " ns_median=%" PRIu64
		       " ns_max=%" PRIu64 "\n",
		       sync ? "copy+sync" : "copy", name, w, h, w, h, w * h, cmin, cmed, cmax,
		       cycles_to_ns(cmin), cycles_to_ns(cmed), cycles_to_ns(cmax));
		copy_lines++;
	}
}

static void run_case(const struct bench_case *bc)
{
	const struct placement *pl = bc->pl;
	uint32_t w = bc->w, h = bc->h;
	uint32_t dst_w = pl->full_output ? OUT_W : w, dst_h = pl->full_output ? OUT_H : h;
	uint32_t pos_x = (dst_w - w) / 2, pos_y = (dst_h - h) / 2;
	bool contiguous = w == dst_w;
	struct work wk = {
		.dst = {
			.pixels = pl->dst,
			.len = (size_t)dst_w * dst_h,
			.width = dst_w,
			.height = dst_h,
			.stride = dst_w,
		},
		.src = {
			.pixels = pl->src,
			.len = (size_t)w * h,
			.width = w,
			.height = h,
			.stride = w,
		},
		.params = {
			.dst_format = CE_FORMAT_XRGB8888,
			.src_width = w,
			.src_height = h,
			.dst_x = pos_x,
			.dst_y = pos_y,
			.alpha = CE_ALPHA_OPAQUE,
			.blend = CE_BLEND_OPAQUE,
		},
		.range = {
			.first = pl->dst + (size_t)pos_y * dst_w + pos_x,
			.stride_words = dst_w,
			.bytes = (size_t)w * sizeof(uint32_t) * (contiguous ? h : 1u),
			.calls = contiguous ? 1u : h,
		},
		.pl = pl,
	};

	snprintk(wk.size, sizeof(wk.size), "%ux%u-opaque", w, h);
	printk("CASE-MEM case=%s%s dst=%s src=%s map=none dst_surface=%ux%u at=%u,%u\n", wk.size,
	       pl->suffix, pl->name, pl->name, dst_w, dst_h, pos_x, pos_y);

	/* The buffers hold the case, and a clean touches whole lines only. */
	if (wk.dst.len > pl->words || wk.src.len > pl->words ||
	    ((uintptr_t)wk.range.first | wk.range.bytes | (dst_w * sizeof(uint32_t))) %
			    DCACHE_LINE != 0) {
		printk("BENCH-ERROR case=%s%s does not fit its buffers or whole cache lines\n",
		       wk.size, pl->suffix);
		errors++;
		return;
	}
	if (!same_pixels(&wk)) {
		return; /* times of two different results are not comparable */
	}
	run_op(OP_BLEND, false, &wk);
	run_op(OP_COPY, false, &wk);
	if (pl->cacheable) {
		run_op(OP_BLEND, true, &wk);
		run_op(OP_COPY, true, &wk);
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

	printk("BENCH-INFO app=rt1170_copy_bench board=%s output=%ux%u iterations=%d\n",
	       CONFIG_BOARD_TARGET, OUT_W, OUT_H, ITERATIONS);
	printk("BENCH-INFO buffers sdram_dst=%p sdram_src=%p ref=%p\n", sdram_dst, sdram_src, ref);
	printk("BENCH-INFO buffers dtcm_dst=%p dtcm_src=%p ocram_dst=%p ocram_src=%p\n", dtcm_dst,
	       dtcm_src, ocram_dst, ocram_src);
	/* Bit 0 of a function pointer is the Thumb bit. */
	printk("BENCH-INFO placement ce_blend=%p ce_blend_copy_opaque=%p main_stack=%p\n",
	       (void *)((uintptr_t)ce_blend & ~(uintptr_t)1),
	       (void *)((uintptr_t)ce_blend_copy_opaque & ~(uintptr_t)1),
	       __builtin_frame_address(0));

	bool abi = CE_ABI_CHECK_BLEND();

	printk("BENCH-INFO abi_check_blend=%d\n", abi ? 1 : 0);
	print_clock();
	print_cache();
	if (!abi || core_hz == 0 || !dwt_init()) {
		printk("BENCH-ERROR start-up failed (abi=%d hz=%u)\n", abi ? 1 : 0, core_hz);
		printk("COPY-BENCH-DONE status=fail errors=1\n");
		return 0;
	}

	/* This uptime and the one at the end let a host that timestamps the lines
	 * check the clock (rt1170_blend_bench README, "Clock and cycles"). */
	printk("BENCH-INFO at=header uptime_ms=%" PRId64 "\n", k_uptime_get());
	/* Header: the format token as drm-harness prints it (XRGB8888 -> XR24). */
	printk("PRECOMPOSE-BENCH v1 date=@DATE@ soc=%s%s output=%ux%u format=XR24 "
	       "iterations=%d\n",
	       SOC_VENDOR, CONFIG_SOC, OUT_W, OUT_H, ITERATIONS);
	for (size_t c = 0; c < ARRAY_SIZE(cases); c++) {
		run_case(&cases[c]);
	}
	printk("BENCH-INFO at=end uptime_ms=%" PRId64 " copy_lines=%u\n", k_uptime_get(),
	       copy_lines);
	printk("BENCH-END cases=%u\n", bench_lines);
	printk("COPY-BENCH-DONE status=%s errors=%u\n", errors == 0 ? "ok" : "fail", errors);
	return 0;
}
