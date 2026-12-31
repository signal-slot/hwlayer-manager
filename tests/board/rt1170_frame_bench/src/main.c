/*
 * One whole composed frame on the i.MX RT1170 Cortex-M7 under Zephyr.
 *
 * The terms of docs/precomposition-latch-budget.md have an app each
 * (rt1170_producer_bench, rt1170_engine_bench, rt1170_blend_bench,
 * rt1170_sync_bench). This one runs them in sequence, as one frame, so that
 * each step finds the caches as the step before left them:
 *
 *   ce_begin_write, a redraw of all of D, ce_finish_write, ce_present_multi
 *   (which calls the blender: ce_blend, then the D-cache clean of the ranges it
 *   wrote; then the backend's commit), the latch, and ce_poll_event until the
 *   next frame can start.
 *
 * Every case runs twice: as above, and (+draw_clean) with the producer's clean
 * of all of D from the D-cache between the redraw and ce_finish_write.
 *
 * The backend is a C table that touches no hardware. Portability and timing
 * evidence only: never part of M1 to M3, and not the M3-06 choice.
 *
 * Output (printk, console UART); README.md has the formats:
 *   FRAME-INFO ...       board, build and placement facts, uptime, stack
 *   CLOCK, CACHE, DWT    as tests/board/rt1170_blend_bench
 *   FRAME-BENCH v1 ...   header
 *   FRAME-SCENE ...      what the next case presents
 *   FRAME-CASE ...       the whole frame: min, median, max in cycles and ns
 *   FRAME-SPAN ...       a part of the frame, from the same readings
 *   FRAME-CHECK ...      the pixels of the case's last frame
 *   FRAME-ERROR ...      something went wrong; FRAME-DONE then says fail
 *   FRAME-DONE status=<ok|fail> cases=<n> errors=<n>
 */
#include <zephyr/kernel.h>
#include <zephyr/cache.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>
#include <zephyr/toolchain.h>
#include <zephyr/linker/section_tags.h>

#include <cmsis_core.h>
#include <fsl_clock.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "composition_engine.h"

#define ITERATIONS CONFIG_FRAME_BENCH_ITERATIONS
/* Untimed frames first: one per destination buffer. From the second on, every
 * latch takes an earlier frame off the screen, as in all timed frames. */
#define WARMUP 2

/* The EVK's RK055 panel, and the largest overlay: that of rows A1-A6
 * (docs/board-scenarios.md), half by half. */
#define OUT_W 720u
#define OUT_H 1280u
#define OVER_W (OUT_W / 2u)
#define OVER_H (OUT_H / 2u)

#define OUTPUT_ID 1u
#define PLANE_ID 10u
#define SETS 2u /* destination buffers, used in turn */
#define DST_ID(set) (100u + (set))
#define OVERLAY_ID 110u

/* D-cache line of the Cortex-M7 (d-cache-line-size of nxp_rt11xx_cm7.dtsi). */
#define DCACHE_LINE 32u
#if defined(CONFIG_DCACHE)
BUILD_ASSERT(CONFIG_DCACHE_LINE_SIZE == DCACHE_LINE, "ranges are rounded to 32-byte lines");
#endif

/* Words of a coverage map: one bit per run of 16 pixels, rows start on a word
 * (ce_blend_map_words, checked at run time). */
#define MAP_WORDS(w, h) ((size_t)(h) * DIV_ROUND_UP(DIV_ROUND_UP((w), 16u), 32u))

/* SDRAM (zephyr,sram of the EVK cm7). __noinit: filled before use. */
static uint32_t dst_px[SETS][OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t overlay_px[OVER_W * OVER_H] __noinit __aligned(32);
static uint32_t map_words[MAP_WORDS(OVER_W, OVER_H)] __noinit __aligned(32);

/* DTCM, not cached, as in tests/board/rt1170_sync_bench. One range per row of
 * the overlay; more room than that, so that the list is never widened. */
#define MAX_RANGES (OVER_H + 1u)
static ce_blend_range ranges[MAX_RANGES] __dtcm_noinit_section __aligned(32);

/* A case: the overlay, centred on the output; w == 0 is a frame without one.
 * draw_clean: the producer cleans D from the D-cache after its redraw. */
struct frame_case {
	const char *name;
	uint32_t w, h;
	uint8_t blend;
	bool draw_clean;
};

static const struct frame_case cases[] = {
	{"360x640-opaque", OVER_W, OVER_H, CE_BLEND_OPAQUE, false},
	{"360x640-premul", OVER_W, OVER_H, CE_BLEND_PREMULTIPLIED, false},
	{"64x64-opaque", 64, 64, CE_BLEND_OPAQUE, false},
	{"64x64-premul", 64, 64, CE_BLEND_PREMULTIPLIED, false},
	{"no-overlay", 0, 0, CE_BLEND_OPAQUE, false},
	{"360x640-opaque+draw_clean", OVER_W, OVER_H, CE_BLEND_OPAQUE, true},
	{"360x640-premul+draw_clean", OVER_W, OVER_H, CE_BLEND_PREMULTIPLIED, true},
	{"64x64-opaque+draw_clean", 64, 64, CE_BLEND_OPAQUE, true},
	{"64x64-premul+draw_clean", 64, 64, CE_BLEND_PREMULTIPLIED, true},
	{"no-overlay+draw_clean", 0, 0, CE_BLEND_OPAQUE, true},
};

/* The display model and the blender behind the callbacks. */
struct backend {
	const struct frame_case *fc;
	/* Written by the callbacks during one present. */
	uint32_t blend_in, blend_out, clean_out; /* CYCCNT */
	uint32_t blends, blend_dst, blend_src;
	int64_t blend_px, blend_ranges;
	int clean_rc;
	uint32_t commits, commit_count;
	uint64_t committed;
	/* A latch the engine has not taken yet. */
	bool latched;
	uint64_t latched_submission;
};

static struct backend backend;
static uint8_t engine_storage[CE_ENGINE_SIZE] __aligned(CE_ENGINE_ALIGN);

/* The parts of a frame; they add up to it in every iteration. A frame without
 * a blend cannot be split at one: its engine time is SPAN_ENGINE. */
enum span {
	SPAN_DRAW,
	SPAN_DRAW_CLEAN,
	SPAN_BEFORE_BLEND,
	SPAN_BLEND,
	SPAN_CLEAN,
	SPAN_AFTER_BLEND,
	SPAN_ENGINE,
	SPAN_REST,
	SPANS
};
static const char *const span_name[SPANS] = {
	"draw", "draw_clean", "before_blend", "blend", "clean", "after_blend", "engine", "rest"};

static bool span_used(const struct frame_case *fc, int s)
{
	switch (s) {
	case SPAN_DRAW:
	case SPAN_REST:
		return true;
	case SPAN_DRAW_CLEAN:
		return fc->draw_clean;
	case SPAN_ENGINE:
		return fc->w == 0;
	default:
		return fc->w != 0;
	}
}

static uint32_t samples[ITERATIONS];
static uint32_t span_samples[SPANS][ITERATIONS];
static uint32_t core_hz;
/* The vendor prefix of soc= in the header line. Only an RT11xx build has one:
 * its line reads nxp,mimxrt1176, and another SoC (the emulated board that
 * builds this source) is not called NXP's. */
#define SOC_VENDOR (IS_ENABLED(CONFIG_SOC_SERIES_IMXRT11XX) ? "nxp," : "")

static unsigned int errors;
static unsigned int case_lines;

#if defined(DCB)
#define DEMCR_REG DCB->DEMCR
#define DEMCR_TRCENA DCB_DEMCR_TRCENA_Msk
#else
#define DEMCR_REG CoreDebug->DEMCR
#define DEMCR_TRCENA CoreDebug_DEMCR_TRCENA_Msk
#endif

/* ---- the pixels ----------------------------------------------------------- */

/* The producer: draw_gradient of tests/board/rt1170_producer_bench. x in bits
 * 0..11 and y in bits 12..23, XOR the frame's seed: no two pixels of a frame
 * are equal, and the check can tell the last redraw from an earlier one. */
#define PX_ALPHA 0xFF000000u
#define POISON 0xDEADBEEFu

static inline uint32_t gradient_pixel(uint32_t x, uint32_t y, uint32_t seed)
{
	return (PX_ALPHA | (y << 12) | x) ^ seed;
}

static __noinline void draw_gradient(uint32_t *dst, uint32_t w, uint32_t h, uint32_t seed)
{
	for (uint32_t y = 0; y < h; y++) {
		for (uint32_t x = 0; x < w; x++) {
			*dst++ = gradient_pixel(x, y, seed);
		}
	}
}

/* The overlay's pixels depend on their position too. The premultiplied ones all
 * have alpha 0x80 and no colour above it. */
static uint32_t overlay_pixel(uint8_t blend, uint32_t x, uint32_t y)
{
	if (blend == CE_BLEND_OPAQUE) {
		return gradient_pixel(x, y, 0x00A50000u);
	}
	return 0x80000020u | ((y & 0x7Fu) << 16) | ((x & 0x7Fu) << 8);
}

/* What the blend must give, worked out here and not with the crate: an opaque
 * pixel replaces; a premultiplied one with alpha 128/255 gives s + d * 127/255
 * per channel, to the nearest integer (255 is odd: there are no ties). The top
 * byte of a written XRGB8888 pixel is 0xFF. */
static uint32_t expected_pixel(uint8_t blend, uint32_t s, uint32_t d)
{
	if (blend == CE_BLEND_OPAQUE) {
		return s | PX_ALPHA;
	}

	uint32_t r = ((s >> 16) & 0xFFu) + (((d >> 16) & 0xFFu) * 127u + 127u) / 255u;
	uint32_t g = ((s >> 8) & 0xFFu) + (((d >> 8) & 0xFFu) * 127u + 127u) / 255u;
	uint32_t b = (s & 0xFFu) + ((d & 0xFFu) * 127u + 127u) / 255u;

	return PX_ALPHA | (r << 16) | (g << 8) | b;
}

static uint32_t overlay_x(const struct frame_case *fc)
{
	return (OUT_W - fc->w) / 2u;
}

static uint32_t overlay_y(const struct frame_case *fc)
{
	return (OUT_H - fc->h) / 2u;
}

/* Compares every pixel of the last frame, as the CPU reads it. */
static bool check_pixels(const struct frame_case *fc, const uint32_t *p, uint32_t seed)
{
	uint32_t x0 = overlay_x(fc), y0 = overlay_y(fc);
	uint32_t inside = 0, inside_bad = 0, outside = 0, outside_bad = 0;

	compiler_barrier();
	for (uint32_t y = 0; y < OUT_H; y++) {
		for (uint32_t x = 0; x < OUT_W; x++, p++) {
			uint32_t want = gradient_pixel(x, y, seed);

			if (x >= x0 && x < x0 + fc->w && y >= y0 && y < y0 + fc->h) {
				want = expected_pixel(fc->blend,
						      overlay_pixel(fc->blend, x - x0, y - y0),
						      want);
				inside++;
				inside_bad += *p != want;
			} else {
				outside++;
				outside_bad += *p != want;
			}
			if (*p != want && inside_bad + outside_bad == 1) {
				printk("FRAME-ERROR case=%s pixel %u,%u is 0x%08x, expected 0x%08x\n",
				       fc->name, x, y, *p, want);
			}
		}
	}

	bool ok = inside_bad == 0 && outside_bad == 0;

	printk("FRAME-CHECK case=%s %s inside=%u inside_bad=%u outside=%u outside_bad=%u\n",
	       fc->name, ok ? "ok" : "fail", inside, inside_bad, outside, outside_bad);
	if (!ok) {
		errors++;
	}
	return ok;
}

/* ---- the backend (no hardware) and the blender ----------------------------- */

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	ARG_UNUSED(ctx);
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){
		.id = OUTPUT_ID, .width = OUT_W, .height = OUT_H, .refresh_mhz = 60000};
	/* One plane: an overlay has to be blended. */
	out->plane_count = 1;

	ce_plane_caps *p = &out->planes[0];

	p->id = PLANE_ID;
	p->kind = CE_PLANE_PRIMARY;
	p->outputs = BIT(0);
	p->formats[0] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888};
	p->formats[1] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888};
	p->format_count = 2;
	p->blend_modes = BIT(CE_BLEND_OPAQUE) | BIT(CE_BLEND_PREMULTIPLIED);
	p->transforms = BIT(CE_TRANSFORM_NORMAL);
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			  size_t count)
{
	ARG_UNUSED(ctx);
	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	return count <= 1 ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *assignments, size_t count)
{
	struct backend *be = ctx;

	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	be->commits++;
	be->commit_count = count;
	be->committed = submission;
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	struct backend *be = ctx;

	if (!be->latched) {
		return false;
	}
	be->latched = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUTPUT_ID;
	out->submission = be->latched_submission;
	return true;
}

/* clean_ranges of tests/board/rt1170_sync_bench: each range rounded out to
 * cache lines. Each Zephyr call ends with a DSB. The first error stops it. */
static int clean_ranges(uint32_t *dst, int64_t n)
{
	uint8_t *base = (uint8_t *)dst; /* on a cache line */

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

/* The blender: the real blend, then the clean of what it wrote, both before
 * the engine goes on to the backend's commit. */
static int64_t be_blend(void *user, uint32_t dst_id, const ce_blend_op *ops, size_t op_count)
{
	struct backend *be = user;

	be->blend_in = DWT->CYCCNT;
	be->blends++;
	be->blend_dst = dst_id;
	be->blend_src = ops[0].src;
	if (op_count != 1 || ops[0].src != OVERLAY_ID ||
	    (dst_id != DST_ID(0) && dst_id != DST_ID(1))) {
		return CE_ERR_BLEND_UNKNOWN_BUFFER;
	}

	const struct frame_case *fc = be->fc;
	const ce_blend_op *op = &ops[0];
	const ce_blend_surface dst = {
		.pixels = dst_px[dst_id - DST_ID(0)],
		.len = OUT_W * OUT_H,
		.width = OUT_W,
		.height = OUT_H,
		.stride = OUT_W,
	};
	const ce_blend_surface src = {
		.pixels = overlay_px,
		.len = (size_t)fc->w * fc->h,
		.width = fc->w,
		.height = fc->h,
		.stride = fc->w,
	};
	const ce_blend_params params = {
		.dst_format = CE_FORMAT_XRGB8888,
		.src_x = (uint32_t)op->src_rect.x,
		.src_y = (uint32_t)op->src_rect.y,
		.src_width = op->src_rect.width,
		.src_height = op->src_rect.height,
		.dst_x = (uint32_t)op->dst_rect.x,
		.dst_y = (uint32_t)op->dst_rect.y,
		.alpha = op->alpha,
		.blend = op->blend,
	};
	/* As the other benches: a map for a source with alpha only. */
	bool use_map = op->blend != CE_BLEND_OPAQUE;
	uint32_t *map = use_map ? map_words : NULL;
	size_t map_n = use_map ? ce_blend_map_words(fc->w, fc->h) : 0;

	be->blend_px = ce_blend(&dst, &src, &params, map, map_n);
	be->blend_out = DWT->CYCCNT;
	if (be->blend_px < 0) {
		return be->blend_px;
	}

	be->blend_ranges = ce_blend_touched_ranges(&dst, &src, &params, map, map_n, ranges,
						   MAX_RANGES);
	if (be->blend_ranges < 0) {
		return be->blend_ranges;
	}
	be->clean_rc = clean_ranges(dst.pixels, be->blend_ranges);
	be->clean_out = DWT->CYCCNT;
	return be->clean_rc == 0 ? be->blend_px : CE_ERR_BLEND_PLATFORM;
}

static const ce_backend_ops backend_ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

/* ---- cycle counter, clock and cache: as tests/board/rt1170_blend_bench ---- */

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
		printk("FRAME-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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
		printk("FRAME-ERROR DWT CYCCNT does not count\n");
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
		printk("FRAME-ERROR case=%s iteration %d took %u ms, CYCCNT may wrap\n", name, i,
		       ms);
		errors++;
		return false;
	}

	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (cycles < least || cycles > most) {
		printk("FRAME-ERROR case=%s iteration %d counted %u cycles in %u ms of uptime, "
		       "the cycle counter stopped or was changed\n",
		       name, i, cycles, ms);
		errors++;
		return false;
	}
	return true;
}

/* After a case's loop: the counter is still enabled and no sample is 0. A
 * debugger that disconnects can clear DEMCR.TRCENA at any time. span names the
 * samples, "-" for the whole frame. */
static bool counter_ok(const char *name, const char *span, const uint32_t *v)
{
	uint32_t demcr = DEMCR_REG;
	uint32_t ctrl = DWT->CTRL;
	uint32_t least = UINT32_MAX;

	for (int i = 0; i < ITERATIONS; i++) {
		least = MIN(least, v[i]);
	}
	if ((demcr & DEMCR_TRCENA) && (ctrl & DWT_CTRL_CYCCNTENA_Msk) && least != 0) {
		return true;
	}
	if ((demcr & DEMCR_TRCENA) && (ctrl & DWT_CTRL_CYCCNTENA_Msk)) {
		printk("FRAME-ERROR case=%s span=%s has a sample of 0 cycles, counter enabled: "
		       "DEMCR=0x%08x CTRL=0x%08x\n",
		       name, span, demcr, ctrl);
	} else {
		printk("FRAME-ERROR case=%s span=%s cycle counter disabled: DEMCR=0x%08x "
		       "CTRL=0x%08x min=%u\n",
		       name, span, demcr, ctrl, least);
	}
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

/* ---- results -------------------------------------------------------------- */

static void sort_u32(uint32_t *v, size_t n)
{
	/* Insertion sort: n is at most 1000, outside the timing. */
	for (size_t i = 1; i < n; i++) {
		uint32_t x = v[i];
		size_t j = i;

		while (j > 0 && v[j - 1] > x) {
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

/* Sorts v and prints the rest of a line; the median is the lower middle one. */
static void print_stats(uint32_t *v)
{
	sort_u32(v, ITERATIONS);
	uint32_t cmin = v[0], cmed = v[(ITERATIONS - 1) / 2], cmax = v[ITERATIONS - 1];

	printk(" cycles_min=%u cycles_median=%u cycles_max=%u ns_min=%" PRIu64
	       " ns_median=%" PRIu64 " ns_max=%" PRIu64 "\n",
	       cmin, cmed, cmax, cycles_to_ns(cmin), cycles_to_ns(cmed), cycles_to_ns(cmax));
}

/* ---- one case ------------------------------------------------------------- */

/* An engine call returned something else than it must. */
static bool status_ok(const char *name, int i, const char *what, int32_t got, int32_t want)
{
	if (got == want) {
		return true;
	}
	printk("FRAME-ERROR case=%s frame %d %s returned %d, expected %d\n", name, i, what, got,
	       want);
	errors++;
	return false;
}

/* A result or a callback record is not what the frame must give. */
static bool expect(const char *name, int i, const char *what, bool ok)
{
	if (!ok) {
		printk("FRAME-ERROR case=%s frame %d unexpected: %s\n", name, i, what);
		errors++;
	}
	return ok;
}

static ce_engine *case_engine(const struct frame_case *fc)
{
	backend = (struct backend){.fc = fc};

	ce_engine *engine =
		ce_engine_init(engine_storage, sizeof(engine_storage), &backend_ops, &backend);

	if (!expect(fc->name, -1, "ce_engine_init returned NULL", engine != NULL)) {
		return NULL;
	}

	const ce_blender blender = {.user = &backend, .blend = be_blend};

	if (!status_ok(fc->name, -1, "ce_set_blender", CE_SET_BLENDER(engine, &blender), CE_OK)) {
		return NULL;
	}

	const ce_buffer_info dst_info = {
		.modifier = CE_MODIFIER_LINEAR,
		.width = OUT_W,
		.height = OUT_H,
		.format = CE_FORMAT_XRGB8888,
	};

	for (uint32_t s = 0; s < SETS; s++) {
		if (!status_ok(fc->name, -1, "ce_register_buffer_flags",
			       ce_register_buffer_flags(engine, DST_ID(s), &dst_info,
							CE_BUFFER_FLAG_ENGINE_WRITABLE),
			       CE_OK) ||
		    /* Idle, so that every frame starts with ce_begin_write. */
		    !status_ok(fc->name, -1, "ce_finish_write", ce_finish_write(engine, DST_ID(s)),
			       CE_OK)) {
			return NULL;
		}
	}
	if (fc->w == 0) {
		return engine;
	}

	const ce_buffer_info overlay_info = {
		.modifier = CE_MODIFIER_LINEAR,
		.width = fc->w,
		.height = fc->h,
		.format = CE_FORMAT_ARGB8888,
	};

	if (!status_ok(fc->name, -1, "ce_register_buffer (overlay)",
		       ce_register_buffer(engine, OVERLAY_ID, &overlay_info), CE_OK) ||
	    !status_ok(fc->name, -1, "ce_finish_write (overlay)",
		       ce_finish_write(engine, OVERLAY_ID), CE_OK)) {
		return NULL;
	}
	return engine;
}

/* At most: the overlay's release, the latch, the release of the earlier D. */
#define MAX_EVENTS 3

/* The events of one frame: the latch of its submission, the release of the
 * blended overlay, and that of the destination it took off the screen, each
 * once and nothing else. */
static bool events_ok(const struct frame_case *fc, int frame_no, const ce_event *ev, int count,
		      uint64_t submission)
{
	uint32_t earlier = DST_ID((uint32_t)(frame_no + 1) % SETS);
	int presented = 0, overlay = 0, released = 0;

	for (int i = 0; i < count; i++) {
		if (ev[i].kind == CE_EVENT_PRESENTED && ev[i].output == OUTPUT_ID &&
		    ev[i].submission == submission) {
			presented++;
		} else if (ev[i].kind == CE_EVENT_RELEASED && ev[i].buffer == OVERLAY_ID) {
			overlay++;
		} else if (ev[i].kind == CE_EVENT_RELEASED && ev[i].buffer == earlier) {
			released++;
		} else {
			return false;
		}
	}
	return presented == 1 && overlay == (fc->w != 0 ? 1 : 0) &&
	       released == (frame_no > 0 ? 1 : 0);
}

/* One frame. n is the sample index, or negative for a warm-up frame. All
 * results are kept and looked at after the last reading. */
static bool run_frame(ce_engine *engine, const struct frame_case *fc, int frame_no, int n)
{
	uint32_t set = (uint32_t)frame_no % SETS;
	uint32_t dst_id = DST_ID(set);
	bool composed = fc->w != 0;
	const ce_layer layers[] = {
		{
			.buffer = dst_id,
			.source = {0, 0, OUT_W, OUT_H},
			.destination = {0, 0, OUT_W, OUT_H},
			.z_order = 0,
			.alpha = CE_ALPHA_OPAQUE,
			.blend = CE_BLEND_OPAQUE,
			.transform = CE_TRANSFORM_NORMAL,
		},
		{
			.buffer = OVERLAY_ID,
			.source = {0, 0, fc->w, fc->h},
			.destination = {(int32_t)overlay_x(fc), (int32_t)overlay_y(fc), fc->w,
					fc->h},
			.z_order = 1,
			.alpha = CE_ALPHA_OPAQUE,
			.blend = fc->blend,
			.transform = CE_TRANSFORM_NORMAL,
		},
	};
	const ce_frame frame = {
		.layers = layers, .layer_count = composed ? 2 : 1, .output = OUTPUT_ID};
	uint32_t compose_mask = composed ? BIT(1) : 0u;
	ce_composition comp;
	ce_error_info info = {0};
	ce_event ev[MAX_EVENTS + 1];
	uint64_t submission = 0;
	uint32_t written = UINT32_MAX;
	int32_t polled = 0;
	int events = 0;
	int draw_clean_rc = 0;
	ce_status begin_rc, finish_rc, present_rc;

	backend.blends = 0;
	backend.commits = 0;

	uint32_t ms0 = k_uptime_get_32();
	uint32_t c_start = DWT->CYCCNT;

	begin_rc = ce_begin_write(engine, dst_id);

	uint32_t c_draw = DWT->CYCCNT;

	compiler_barrier();
	draw_gradient(dst_px[set], OUT_W, OUT_H, (uint32_t)frame_no);
	compiler_barrier();

	uint32_t c_drawn = DWT->CYCCNT;
	uint32_t c_ready = c_drawn; /* D is ready for ce_finish_write */

	/* The producer's clean of all of D, as draw+clean of
	 * tests/board/rt1170_producer_bench. It ends with a DSB. */
	if (fc->draw_clean) {
		draw_clean_rc = sys_cache_data_flush_range(dst_px[set], sizeof(dst_px[set]));
		c_ready = DWT->CYCCNT;
	}

	finish_rc = ce_finish_write(engine, dst_id);
	present_rc = ce_present_multi(engine, &frame, compose_mask, &submission, &comp, 1,
				      &written, &info);

	uint32_t c_presented = DWT->CYCCNT;

	/* The latch, and the polls that take it and every release. */
	backend.latched_submission = submission;
	backend.latched = present_rc == CE_OK;
	while (events <= MAX_EVENTS) {
		polled = ce_poll_event(engine, &ev[events]);
		if (polled != 1) {
			break;
		}
		events++;
	}

	uint32_t c_end = DWT->CYCCNT;
	uint32_t ms1 = k_uptime_get_32();

	if (!status_ok(fc->name, frame_no, "ce_begin_write", begin_rc, CE_OK) ||
	    !status_ok(fc->name, frame_no, "D-cache clean after the redraw", draw_clean_rc, 0) ||
	    !status_ok(fc->name, frame_no, "ce_finish_write", finish_rc, CE_OK)) {
		return false;
	}
	if (!status_ok(fc->name, frame_no, "ce_present_multi", present_rc, CE_OK)) {
		printk("FRAME-ERROR case=%s frame %d present: reasons=0x%x platform=%d "
		       "clean_rc=%d\n",
		       fc->name, frame_no, info.reasons, info.platform, backend.clean_rc);
		return false;
	}
	if (!expect(fc->name, frame_no, "plan of ce_present_multi",
		    composed ? written == 1 && comp.has_composition == 1 &&
				       comp.destination_layer == 0 && comp.source_count == 1 &&
				       comp.blended == compose_mask
			     : written == 0 && comp.has_composition == 0) ||
	    !expect(fc->name, frame_no, "backend commit",
		    backend.commits == 1 && backend.commit_count == 1 &&
			    backend.committed == submission) ||
	    !expect(fc->name, frame_no, "blender call",
		    composed ? backend.blends == 1 && backend.blend_dst == dst_id &&
				       backend.blend_src == OVERLAY_ID
			     : backend.blends == 0) ||
	    /* Every overlay pixel has a non-zero alpha, and no overlay is as
	     * wide as D: one range per row. */
	    !expect(fc->name, frame_no, "pixels or ranges of the blend",
		    !composed || (backend.blend_px == (int64_t)fc->w * fc->h &&
				  backend.blend_ranges == fc->h)) ||
	    !status_ok(fc->name, frame_no, "the last ce_poll_event", polled, 0) ||
	    !expect(fc->name, frame_no, "events",
		    events_ok(fc, frame_no, ev, events, submission))) {
		return false;
	}

	uint32_t span[SPANS] = {0};

	span[SPAN_DRAW] = c_drawn - c_draw;
	span[SPAN_DRAW_CLEAN] = c_ready - c_drawn;
	if (composed) {
		span[SPAN_BEFORE_BLEND] = backend.blend_in - c_ready;
		span[SPAN_BLEND] = backend.blend_out - backend.blend_in;
		span[SPAN_CLEAN] = backend.clean_out - backend.blend_out;
		span[SPAN_AFTER_BLEND] = c_presented - backend.clean_out;
	} else {
		span[SPAN_ENGINE] = c_presented - c_ready;
	}
	span[SPAN_REST] = (c_draw - c_start) + (c_end - c_presented);

	/* In 64 bits: equal only if the readings are in order, that is if
	 * nothing rewrote the counter between them. */
	uint32_t cycles = c_end - c_start;
	uint64_t sum = 0;

	for (int s = 0; s < SPANS; s++) {
		sum += span[s];
	}
	if (!expect(fc->name, frame_no, "the spans do not add up to the frame", sum == cycles)) {
		return false;
	}
	if (n < 0) {
		return true;
	}
	if (!sample_ok(fc->name, n, cycles, ms1 - ms0)) {
		return false;
	}
	samples[n] = cycles;
	for (int s = 0; s < SPANS; s++) {
		span_samples[s][n] = span[s];
	}
	return true;
}

static void run_case(const struct frame_case *fc)
{
	printk("FRAME-SCENE case=%s output=%ux%u overlay=%ux%u at=%u,%u blend=%s\n", fc->name,
	       OUT_W, OUT_H, fc->w, fc->h, fc->w != 0 ? overlay_x(fc) : 0,
	       fc->w != 0 ? overlay_y(fc) : 0,
	       fc->w == 0                     ? "none"
	       : fc->blend == CE_BLEND_OPAQUE ? "opaque"
					      : "premultiplied");

	if (fc->w != 0 && ce_blend_map_words(fc->w, fc->h) > ARRAY_SIZE(map_words)) {
		expect(fc->name, -1, "the coverage map is too small", false);
		return;
	}
	for (uint32_t y = 0; y < fc->h; y++) {
		for (uint32_t x = 0; x < fc->w; x++) {
			overlay_px[(size_t)y * fc->w + x] = overlay_pixel(fc->blend, x, y);
		}
	}
	for (uint32_t s = 0; s < SETS; s++) {
		for (size_t i = 0; i < OUT_W * OUT_H; i++) {
			dst_px[s][i] = POISON;
		}
	}
	compiler_barrier();
	/* So that no case pays for lines an earlier one left dirty. */
	if (!status_ok(fc->name, -1, "D-cache flush and invalidate",
		       sys_cache_data_flush_and_invd_all(), 0)) {
		return;
	}

	ce_engine *engine = case_engine(fc);

	if (engine == NULL) {
		return;
	}
	for (int f = 0; f < WARMUP + ITERATIONS; f++) {
		if (!run_frame(engine, fc, f, f - WARMUP)) {
			return;
		}
	}

	const int last = WARMUP + ITERATIONS - 1;

	if (!counter_ok(fc->name, "-", samples)) {
		return;
	}
	for (int s = 0; s < SPANS; s++) {
		if (span_used(fc, s) &&
		    !counter_ok(fc->name, span_name[s], span_samples[s])) {
			return;
		}
	}
	if (!check_pixels(fc, dst_px[last % SETS], (uint32_t)last)) {
		return;
	}
	printk("FRAME-CASE case=%s", fc->name);
	print_stats(samples);
	case_lines++;
	for (int s = 0; s < SPANS; s++) {
		if (span_used(fc, s)) {
			printk("FRAME-SPAN case=%s span=%s", fc->name, span_name[s]);
			print_stats(span_samples[s]);
		}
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

	printk("FRAME-INFO app=rt1170_frame_bench board=%s iterations=%d warmup=%d\n",
	       CONFIG_BOARD_TARGET, ITERATIONS, WARMUP);
	printk("FRAME-INFO buffers dst0=%p dst1=%p overlay=%p map=%p ranges=%p\n",
	       (void *)dst_px[0], (void *)dst_px[1], (void *)overlay_px, (void *)map_words,
	       (void *)ranges);
	/* Bit 0 of a function pointer is the Thumb bit. */
	printk("FRAME-INFO placement ce_present_multi=%p ce_blend=%p engine=%p main_stack=%p\n",
	       (void *)((uintptr_t)ce_present_multi & ~(uintptr_t)1),
	       (void *)((uintptr_t)ce_blend & ~(uintptr_t)1), (void *)engine_storage,
	       __builtin_frame_address(0));

	bool abi = CE_ABI_CHECK() && CE_ABI_CHECK_PRECOMPOSE() && CE_ABI_CHECK_BLEND() &&
		   CE_ABI_CHECK_BLEND_RANGE();
	/* With the D-cache off the clean would measure nothing. */
	bool dcache = (SCB->CCR & SCB_CCR_DC_Msk) != 0;

	printk("FRAME-INFO abi_check=%d\n", abi ? 1 : 0);
	print_clock();
	print_cache();
	if (!abi || !dcache || core_hz == 0 || !dwt_init()) {
		printk("FRAME-ERROR start-up failed (abi=%d dcache=%d hz=%u)\n", abi ? 1 : 0,
		       dcache ? 1 : 0, core_hz);
		printk("FRAME-DONE status=fail cases=0 errors=1\n");
		return 0;
	}

	/* This uptime and the one at the end let a host that timestamps the
	 * lines check the clock (rt1170_blend_bench README, "Clock and cycles"). */
	printk("FRAME-INFO at=header uptime_ms=%" PRId64 "\n", k_uptime_get());
	printk("FRAME-BENCH v1 soc=%s%s output=%ux%u iterations=%d\n", SOC_VENDOR,
	       CONFIG_SOC, OUT_W, OUT_H, ITERATIONS);
	for (size_t c = 0; c < ARRAY_SIZE(cases); c++) {
		run_case(&cases[c]);
	}

	size_t unused = 0;

	if (k_thread_stack_space_get(k_current_get(), &unused) != 0) {
		printk("FRAME-ERROR the unused stack could not be read\n");
		errors++;
	}
	printk("FRAME-INFO at=end uptime_ms=%" PRId64 " main_stack_size=%d main_stack_unused=%zu\n",
	       k_uptime_get(), CONFIG_MAIN_STACK_SIZE, unused);
	printk("FRAME-DONE status=%s cases=%u errors=%u\n", errors == 0 ? "ok" : "fail",
	       case_lines, errors);
	return 0;
}
