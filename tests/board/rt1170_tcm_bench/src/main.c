/*
 * ce_blend on the i.MX RT1170 Cortex-M7 with its code, stack and overlay rows
 * in tightly coupled memory (Zephyr).
 *
 * One blend: a 360x640 overlay over a 720x1280 XRGB8888 base in SDRAM (the
 * A1-A6 overlay shape), opaque and premul100 with the pixel values of
 * tests/board/rt1170_blend_bench. Per case:
 *   stack  the timed thread's stack is in SDRAM (cached) or in DTCM
 *   src    ce_blend reads the overlay from SDRAM, or the overlay is copied in
 *          bands of CONFIG_TCM_BENCH_BAND_ROWS rows into a DTCM buffer that
 *          ce_blend reads; the copy is inside the timed interval
 * Per build: the ce_blend code of libcomposition_engine.a is where the linker
 * puts it (flash) or in ITCM (CONFIG_TCM_BENCH_CODE_ITCM).
 *
 * docs/precomposition-design.md section 9. Portability and timing evidence
 * only: never part of M1 to M3, and not the M3-06 choice.
 *
 * Output: README.md, "Console output". The bench lines are PRECOMPOSE-BENCH v1
 * (scripts/precompose-bench-summary-README.md), path=blend.
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>
#include <zephyr/linker/section_tags.h>
#include <zephyr/devicetree.h>

#include <cmsis_core.h>
#include <fsl_clock.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "composition_engine.h"

#define OUT_W 720u
#define OUT_H 1280u
#define OVL_W (OUT_W / 2u)
#define OVL_H (OUT_H / 2u)
#define POS_X ((OUT_W - OVL_W) / 2u)
#define POS_Y ((OUT_H - OVL_H) / 2u)

#define ITERATIONS CONFIG_TCM_BENCH_ITERATIONS
#define BAND_ROWS ((uint32_t)CONFIG_TCM_BENCH_BAND_ROWS)

/* Pixel values of tests/board/rt1170_blend_bench. */
#define PX_BASE 0xFF002080u        /* the base D, blue */
#define PX_OPAQUE 0xFFFF0000u      /* opaque overlay, red */
#define PX_TRANSLUCENT 0x80804020u /* premultiplied, alpha 0x80 */

/* Words of one row of a coverage map: one bit per run of 16 pixels, rows start
 * on a word (composition_engine.h, ce_blend_map_words). Checked at run time. */
#define MAP_ROW_WORDS DIV_ROUND_UP(DIV_ROUND_UP(OVL_W, 16u), 32u)

/* SDRAM (zephyr,sram). __noinit: filled before use, not zeroed at boot. */
static uint32_t sdram_dst[OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t sdram_src[OVL_W * OVL_H] __noinit __aligned(32);
/* The coverage map stays in SDRAM in every case, so that it is no variable. */
static uint32_t sdram_map[MAP_ROW_WORDS * OVL_H] __noinit __aligned(32);
/* For the comparison, never touched in a timed interval. */
static uint32_t sdram_pattern[OVL_W * OVL_H] __noinit __aligned(32);
static uint32_t ref_pattern[OUT_W * OUT_H] __noinit __aligned(32);
static uint32_t ref_timed[OUT_W * OUT_H] __noinit __aligned(32);

/* DTCM (zephyr,dtcm, mapped not cacheable): the overlay rows of one band. */
static uint32_t dtcm_band[OVL_W * BAND_ROWS] __dtcm_noinit_section __aligned(32);

/* Two stacks of the same size; only their memory differs. Zephyr has no public
 * macro for a stack in a given section, hence Z_KERNEL_STACK_DEFINE_IN. */
#define STACK_SIZE 4096
static K_KERNEL_STACK_DEFINE(sdram_stack, STACK_SIZE);
static Z_KERNEL_STACK_DEFINE_IN(dtcm_stack, STACK_SIZE, __dtcm_noinit_section);
static struct k_thread worker;

enum kind { KIND_OPAQUE, KIND_PREMUL100 };
static const char *const kind_name[] = {"opaque", "premul100"};

#if defined(CONFIG_TCM_BENCH_CODE_ITCM)
#define CODE_NAME "itcm"
#define CODE_REGION "ITCM"
#else
#define CODE_NAME "flash"
#define CODE_REGION "FLASH"
#endif

static uint32_t samples[ITERATIONS];
static uint32_t sample_ms[ITERATIONS];
static uint32_t core_hz;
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

/* The memory an address is in, by the devicetree. */
static const char *region_of(const void *p)
{
	uintptr_t a = (uintptr_t)p;

#define IN_NODE(node) (a - DT_REG_ADDR(node) < DT_REG_SIZE(node))
	if (IN_NODE(DT_CHOSEN(zephyr_itcm))) {
		return "ITCM";
	}
	if (IN_NODE(DT_CHOSEN(zephyr_dtcm))) {
		return "DTCM";
	}
	if (IN_NODE(DT_CHOSEN(zephyr_sram))) {
		return "SDRAM";
	}
	if (a - CONFIG_FLASH_BASE_ADDRESS < CONFIG_FLASH_SIZE * 1024u) {
		return "FLASH";
	}
	return "OTHER";
}

/* Bit 0 of a function pointer is the Thumb bit. */
static const void *code_addr(uintptr_t fn)
{
	return (const void *)(fn & ~(uintptr_t)1);
}

static bool expect_region(const char *what, const void *p, const char *want)
{
	if (strcmp(region_of(p), want) == 0) {
		return true;
	}
	printk("BENCH-ERROR %s=%p is in %s, expected %s\n", what, p, region_of(p), want);
	errors++;
	return false;
}

/* The overlay of the comparison: every pixel differs from its neighbours, so
 * that a wrong row or band shows, which the timed overlay of one colour cannot
 * show. premul100 gets alphas from 0 to 0xFF, valid premultiplied colours and
 * whole 16-pixel runs of alpha 0, which the coverage map skips. */
static uint32_t pattern_pixel(enum kind k, uint32_t x, uint32_t y)
{
	uint32_t v = (y * OVL_W + x) * 2654435761u;

	v ^= v >> 15;
	if (k == KIND_OPAQUE) {
		return v;
	}
	if ((x / 16u + y) % 5u == 0u) {
		return 0;
	}

	uint32_t a = v >> 24;
	uint32_t r = ((v >> 16) & 0xFFu) * a / 255u;
	uint32_t g = ((v >> 8) & 0xFFu) * a / 255u;
	uint32_t b = (v & 0xFFu) * a / 255u;

	return a << 24 | r << 16 | g << 8 | b;
}

/* What a worker thread does. Everything but the stack it runs on is the same
 * for both stacks. */
struct job {
	enum kind kind;
	const uint32_t *src;
	bool banded;
	bool timed; /* one warm-up pass and ITERATIONS timed ones; else one pass */
	/* Results. */
	int64_t covered;   /* of the first pass, or a negative ce_status */
	int64_t different; /* the first later result that differs, else covered */
	const void *frame; /* an address in the thread's stack */
};

/* One whole overlay. Direct: one ce_blend call. Banded: per band, a memcpy per
 * row into DTCM, then a ce_blend call that reads only DTCM. Returns the pixels
 * written or the first negative ce_status. */
static ALWAYS_INLINE int64_t blend_pass(const ce_blend_surface *dst, const ce_blend_surface *src,
					const ce_blend_params *params, uint32_t *map, bool banded)
{
	if (!banded) {
		return ce_blend(dst, src, params, map, map ? MAP_ROW_WORDS * src->height : 0u);
	}

	int64_t sum = 0;

	for (uint32_t y = 0; y < src->height; y += BAND_ROWS) {
		uint32_t rows = MIN(BAND_ROWS, src->height - y);

		for (uint32_t r = 0; r < rows; r++) {
			memcpy(&dtcm_band[r * src->width],
			       src->pixels + (size_t)(y + r) * src->stride,
			       src->width * sizeof(uint32_t));
		}

		ce_blend_surface band = {
			.pixels = dtcm_band,
			.len = (size_t)rows * src->width,
			.width = src->width,
			.height = rows,
			.stride = src->width,
		};
		ce_blend_params p = *params;

		p.src_height = rows;
		p.dst_y += y;

		int64_t n = ce_blend(dst, &band, &p, map, map ? MAP_ROW_WORDS * rows : 0u);

		if (n < 0) {
			return n;
		}
		sum += n;
	}
	return sum;
}

/* The surfaces and parameters are locals: ce_blend reads them for every pixel,
 * so they belong to the stack placement. */
static void run_job(struct job *job, uint32_t *dst_pixels, int passes)
{
	ce_blend_surface dst = {
		.pixels = dst_pixels,
		.len = OUT_W * OUT_H,
		.width = OUT_W,
		.height = OUT_H,
		.stride = OUT_W,
	};
	ce_blend_surface src = {
		.pixels = (uint32_t *)job->src,
		.len = OVL_W * OVL_H,
		.width = OVL_W,
		.height = OVL_H,
		.stride = OVL_W,
	};
	ce_blend_params params = {
		.dst_format = CE_FORMAT_XRGB8888,
		.src_x = 0,
		.src_y = 0,
		.src_width = OVL_W,
		.src_height = OVL_H,
		.dst_x = POS_X,
		.dst_y = POS_Y,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = job->kind == KIND_OPAQUE ? CE_BLEND_OPAQUE : CE_BLEND_PREMULTIPLIED,
	};
	uint32_t *map = job->kind == KIND_OPAQUE ? NULL : sdram_map;
	bool banded = job->banded;

	job->frame = &params;
	for (int i = 0; i < passes; i++) {
		job->covered = blend_pass(&dst, &src, &params, map, banded);
	}
	job->different = job->covered;
	if (!job->timed || job->covered <= 0) {
		return;
	}
	for (int i = 0; i < ITERATIONS; i++) {
		uint32_t t0 = k_uptime_get_32();
		uint32_t c0 = DWT->CYCCNT;
		int64_t n = blend_pass(&dst, &src, &params, map, banded);
		uint32_t c1 = DWT->CYCCNT;
		uint32_t t1 = k_uptime_get_32();

		samples[i] = c1 - c0;
		sample_ms[i] = t1 - t0;
		if (n != job->covered) {
			job->different = n;
			return;
		}
	}
}

static void worker_main(void *job, void *unused1, void *unused2)
{
	ARG_UNUSED(unused1);
	ARG_UNUSED(unused2);
	run_job(job, sdram_dst, 1);
}

/* Runs the job in a thread on the given stack, at main's priority, while main
 * waits. Checks the results and that the stack is where the case says. */
static bool run_on_stack(const char *name, struct job *job, bool stack_dtcm)
{
	k_thread_create(&worker, stack_dtcm ? dtcm_stack : sdram_stack,
			stack_dtcm ? K_KERNEL_STACK_SIZEOF(dtcm_stack)
				   : K_KERNEL_STACK_SIZEOF(sdram_stack),
			worker_main, job, NULL, NULL, k_thread_priority_get(k_current_get()), 0,
			K_NO_WAIT);
	k_thread_join(&worker, K_FOREVER);

	if (!expect_region("stack", job->frame, stack_dtcm ? "DTCM" : "SDRAM")) {
		return false;
	}
	if (job->covered <= 0 || job->different != job->covered) {
		printk("BENCH-ERROR case=%s the blend returned %" PRId64 ", then %" PRId64 "\n",
		       name, job->covered, job->different);
		errors++;
		return false;
	}
	return true;
}

/* Compares the whole destination, not only the overlay's rectangle. */
static bool same_as(const char *name, const char *what, const uint32_t *ref)
{
	for (size_t i = 0; i < OUT_W * OUT_H; i++) {
		if (sdram_dst[i] != ref[i]) {
			printk("CASE-CHECK case=%s fail %s differs from the in-place blend at %u,%u: "
			       "0x%08x, expected 0x%08x\n",
			       name, what, (unsigned int)(i % OUT_W), (unsigned int)(i / OUT_W),
			       sdram_dst[i], ref[i]);
			errors++;
			return false;
		}
	}
	return true;
}

/* The overlays of a kind and the two destinations every case must reproduce,
 * made by plain ce_blend calls on the whole overlay from main's stack. */
static bool prepare_kind(enum kind k, int64_t *pattern_covered)
{
	for (uint32_t y = 0; y < OVL_H; y++) {
		for (uint32_t x = 0; x < OVL_W; x++) {
			sdram_pattern[y * OVL_W + x] = pattern_pixel(k, x, y);
		}
	}
	fill(sdram_src, ARRAY_SIZE(sdram_src), k == KIND_OPAQUE ? PX_OPAQUE : PX_TRANSLUCENT);
	fill(ref_pattern, ARRAY_SIZE(ref_pattern), PX_BASE);
	fill(ref_timed, ARRAY_SIZE(ref_timed), PX_BASE);

	struct job pattern = {.kind = k, .src = sdram_pattern};
	struct job timed = {.kind = k, .src = sdram_src};

	run_job(&pattern, ref_pattern, 1);
	/* As often as a case blends: the warm-up and the timed passes. */
	run_job(&timed, ref_timed, ITERATIONS + 1);

	uint32_t first = ref_timed[(size_t)POS_Y * OUT_W + POS_X];
	bool ok = pattern.covered > 0 && timed.covered == (int64_t)OVL_W * OVL_H &&
		  (k == KIND_OPAQUE ? first == PX_OPAQUE : first != PX_BASE);

	printk("BENCH-INFO in-place kind=%s pattern_covered=%" PRId64 " covered=%" PRId64
	       " first=0x%08x\n",
	       kind_name[k], pattern.covered, timed.covered, first);
	if (!ok) {
		printk("BENCH-ERROR in-place blend of kind=%s is wrong\n", kind_name[k]);
		errors++;
	}
	*pattern_covered = pattern.covered;
	return ok;
}

static void run_case(enum kind k, bool stack_dtcm, bool banded, int64_t pattern_covered)
{
	char src_name[24] = "sdram";
	char name[96];

	if (banded) {
		snprintk(src_name, sizeof(src_name), "dtcm-copy%u", BAND_ROWS);
	}
	snprintk(name, sizeof(name), "%ux%u-%s-blend.code-%s.stack-%s.src-%s", OVL_W, OVL_H,
		 kind_name[k], CODE_NAME, stack_dtcm ? "dtcm" : "sdram", src_name);

	printk("CASE-MEM case=%s code=%s stack=%s dst=%s src=%s blend_reads=%s map=%s "
	       "ce_blend_calls=%u dst_surface=%ux%u at=%u,%u\n",
	       name, CODE_REGION, stack_dtcm ? "DTCM" : "SDRAM", region_of(sdram_dst),
	       region_of(sdram_src), region_of(banded ? dtcm_band : sdram_src),
	       k == KIND_OPAQUE ? "none" : region_of(sdram_map),
	       banded ? DIV_ROUND_UP(OVL_H, BAND_ROWS) : 1u, OUT_W, OUT_H, POS_X, POS_Y);

	/* The comparison pass, apart from the timing. */
	struct job check = {.kind = k, .src = sdram_pattern, .banded = banded};

	fill(sdram_dst, ARRAY_SIZE(sdram_dst), PX_BASE);
	if (!run_on_stack(name, &check, stack_dtcm)) {
		return;
	}
	if (check.covered != pattern_covered) {
		printk("BENCH-ERROR case=%s covered %" PRId64 " pixels of the pattern, in place %"
		       PRId64 "\n",
		       name, check.covered, pattern_covered);
		errors++;
		return;
	}
	if (!same_as(name, "pattern", ref_pattern)) {
		return;
	}

	/* The timing. */
	struct job job = {.kind = k, .src = sdram_src, .banded = banded, .timed = true};

	fill(sdram_dst, ARRAY_SIZE(sdram_dst), PX_BASE);
	if (!run_on_stack(name, &job, stack_dtcm)) {
		return;
	}
	if (job.covered != (int64_t)OVL_W * OVL_H) {
		printk("BENCH-ERROR case=%s covered=%" PRId64 ", expected %u\n", name, job.covered,
		       OVL_W * OVL_H);
		errors++;
		return;
	}
	for (int i = 0; i < ITERATIONS; i++) {
		if (!sample_ok(name, i, samples[i], sample_ms[i])) {
			return;
		}
	}
	if (!counter_ok(name) || !same_as(name, "timed", ref_timed)) {
		return;
	}
	printk("CASE-CHECK case=%s ok pattern and timed results equal the in-place blend "
	       "stack_at=%p\n",
	       name, job.frame);

	sort_u32(samples, ITERATIONS);
	uint32_t cmin = samples[0], cmed = samples[(ITERATIONS - 1) / 2],
		 cmax = samples[ITERATIONS - 1];

	printk("CASE-CYCLES case=%s covered=%" PRId64 " min=%u median=%u max=%u\n", name,
	       job.covered, cmin, cmed, cmax);
	printk("BENCH case=%s dst=%ux%u src=%ux%u covered=%" PRId64
	       " path=blend ns_min=%" PRIu64 " ns_median=%" PRIu64 " ns_max=%" PRIu64 "\n",
	       name, OVL_W, OVL_H, OVL_W, OVL_H, job.covered, cycles_to_ns(cmin),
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

	const void *blend = code_addr((uintptr_t)ce_blend);

	printk("BENCH-INFO app=rt1170_tcm_bench board=%s output=%ux%u iterations=%d band_rows=%u "
	       "code=%s\n",
	       CONFIG_BOARD_TARGET, OUT_W, OUT_H, ITERATIONS, BAND_ROWS, CODE_NAME);
	printk("BENCH-INFO buffers sdram_dst=%p sdram_src=%p sdram_map=%p dtcm_band=%p\n",
	       sdram_dst, sdram_src, sdram_map, dtcm_band);
	printk("BENCH-INFO stacks sdram_stack=%p dtcm_stack=%p size=%d\n", sdram_stack, dtcm_stack,
	       STACK_SIZE);
	printk("BENCH-INFO placement ce_blend=%p memcpy=%p main=%p\n", blend,
	       code_addr((uintptr_t)memcpy), code_addr((uintptr_t)main));

	bool abi = CE_ABI_CHECK_BLEND();
	bool map_ok = ce_blend_map_words(OVL_W, OVL_H) == ARRAY_SIZE(sdram_map);
	bool placed = expect_region("ce_blend", blend, CODE_REGION);

	placed &= expect_region("dtcm_band", dtcm_band, "DTCM");
	placed &= expect_region("sdram_dst", sdram_dst, "SDRAM");
	placed &= expect_region("sdram_src", sdram_src, "SDRAM");
	placed &= expect_region("sdram_map", sdram_map, "SDRAM");

	printk("BENCH-INFO abi_check_blend=%d map_words_ok=%d\n", abi ? 1 : 0, map_ok ? 1 : 0);
	print_clock();
	print_cache();
	if (!abi || !map_ok || !placed || core_hz == 0 || !dwt_init()) {
		printk("BENCH-ERROR start-up failed (abi=%d map=%d placed=%d hz=%u)\n", abi ? 1 : 0,
		       map_ok ? 1 : 0, placed ? 1 : 0, core_hz);
		printk("BENCH-DONE status=fail errors=%u\n", errors + 1u);
		return 0;
	}

	/* This uptime and the one before BENCH-END let a host that timestamps the
	 * lines check the clock (README of rt1170_blend_bench). */
	printk("BENCH-INFO at=header uptime_ms=%" PRId64 "\n", k_uptime_get());
	printk("PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=%ux%u format=XR24 "
	       "iterations=%d\n",
	       OUT_W, OUT_H, ITERATIONS);
	for (int k = KIND_OPAQUE; k <= KIND_PREMUL100; k++) {
		int64_t pattern_covered;

		if (!prepare_kind((enum kind)k, &pattern_covered)) {
			continue;
		}
		for (int stack = 0; stack < 2; stack++) {
			for (int banded = 0; banded < 2; banded++) {
				run_case((enum kind)k, stack != 0, banded != 0, pattern_covered);
			}
		}
	}
	printk("BENCH-INFO at=end uptime_ms=%" PRId64 "\n", k_uptime_get());
	printk("BENCH-END cases=%u\n", bench_lines);
	printk("BENCH-DONE status=%s errors=%u\n", errors == 0 ? "ok" : "fail", errors);
	return 0;
}
