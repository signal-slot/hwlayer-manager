/*
 * Time of a full redraw of a destination buffer D by a simple CPU producer on
 * the i.MX RT1170 Cortex-M7 under Zephyr: the term p of
 * docs/precomposition-latch-budget.md (sections 2, 3 and 6 item 3).
 *
 * Three producers, all writing 32-bit pixels over the whole buffer: a solid
 * fill, a gradient in which every pixel differs, and a memcpy of a complete
 * frame from an SDRAM buffer. Each is timed with the DWT cycle counter twice:
 * the drawing alone (path=draw), and the drawing followed by a D-cache clean
 * of the written rows (path=draw+clean). The SDRAM cases also time the drawing
 * followed by a clean of the whole D-cache (path=draw+clean-all).
 *
 * Portability and timing evidence only: never part of M1 to M3, and not the
 * M3-06 choice.
 *
 * Output (printk, console UART):
 *   PRODUCER-BENCH v1 board=<t> iterations=<n>
 *   PRODUCER-INFO ...    buffer addresses; at=header and at=end carry the uptime
 *   CLOCK ...            core clock read at run time, and the build-time one
 *   CACHE ...            SCB->CCR D-cache and I-cache bits at run time
 *   DWT ...              cycle counter set-up and a check that it counts
 *   PRODUCER-CASE case=<name> op=<fill|gradient|memcpy>
 *       path=<draw|draw+clean|draw+clean-all> size=<WxH> bytes=<n>
 *       dst=<SDRAM|OCRAM> src=<SDRAM|none>                          (one line)
 *   PRODUCER-CHECK case=<name> <ok|fail> sum=<hex> want=<hex>
 *   PRODUCER-RESULT case=<name> cycles_min=<n> cycles_median=<n> cycles_max=<n>
 *       ns_min=<n> ns_median=<n> ns_max=<n> ns_per_px_median=<n.nnn> (one line)
 *   PRODUCER-ERROR ...   something went wrong; PRODUCER-DONE then says fail
 *   PRODUCER-DONE status=<ok|fail> cases=<n> errors=<n>
 */
#include <zephyr/kernel.h>
#include <zephyr/cache.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>
#include <zephyr/toolchain.h>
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

#define ITERATIONS CONFIG_PRODUCER_BENCH_ITERATIONS

#define BIG_W 1920u
#define BIG_H 1080u
#define OCRAM_W 256u
#define OCRAM_H 256u

/* The solid colour and the gradient's alpha. Each iteration XORs its number
 * into the pixels, so that the check can tell the last redraw from an earlier
 * one. */
#define PX_FILL 0xFF002080u
#define PX_ALPHA 0xFF000000u
/* Seed of the memcpy source frame and of the value the destination holds
 * before a case; both differ from every iteration number. */
#define SRC_SEED 0x00A50000u
#define POISON 0xDEADBEEFu

/* D-cache line of the Cortex-M7 (d-cache-line-size of nxp_rt11xx_cm7.dtsi). */
#define DCACHE_LINE 32u
#if defined(CONFIG_DCACHE)
BUILD_ASSERT(CONFIG_DCACHE_LINE_SIZE == DCACHE_LINE, "buffers are aligned to 32-byte lines");
#endif

/* SDRAM (zephyr,sram of the EVK cm7): destination and memcpy source, both
 * large enough for 1920x1080. __noinit: filled before use. */
static uint32_t sdram_dst[BIG_W * BIG_H] __noinit __aligned(32);
static uint32_t sdram_src[BIG_W * BIG_H] __noinit __aligned(32);

/* OCRAM1 (512 KiB at 0x20240000, the zephyr,memory-region node of
 * nxp_rt1170.dtsi; NOLOAD): the smaller destination. */
#define OCRAM1_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram1)))
static uint32_t ocram_dst[OCRAM_W * OCRAM_H] OCRAM1_SECTION __aligned(32);

enum op { OP_FILL, OP_GRADIENT, OP_MEMCPY };
static const char *const op_name[] = {"fill", "gradient", "memcpy"};

/* What follows the redraw inside the timing: nothing, a D-cache clean of D by
 * address, or a clean of the whole D-cache. */
enum path { PATH_DRAW, PATH_CLEAN, PATH_CLEAN_ALL };
static const char *const path_name[] = {"draw", "draw+clean", "draw+clean-all"};

struct target {
	uint32_t w, h;
	const char *mem;
	uint32_t *dst;
};

static const struct target targets[] = {
	{720, 1280, "SDRAM", sdram_dst},
	{BIG_W, BIG_H, "SDRAM", sdram_dst},
	{OCRAM_W, OCRAM_H, "OCRAM", ocram_dst},
};

static uint32_t samples[ITERATIONS];
static uint32_t core_hz;
static unsigned int errors;
static unsigned int result_lines;

#if defined(DCB)
#define DEMCR_REG DCB->DEMCR
#define DEMCR_TRCENA DCB_DEMCR_TRCENA_Msk
#else
#define DEMCR_REG CoreDebug->DEMCR
#define DEMCR_TRCENA CoreDebug_DEMCR_TRCENA_Msk
#endif

/*
 * The producers: ordinary C over ordinary memory, as a renderer would be. Not
 * inlined, so that each can be found in the disassembly. The compiler_barrier()
 * calls around them keep their stores between the two CYCCNT reads.
 */
static __noinline void draw_fill(uint32_t *dst, uint32_t w, uint32_t h, uint32_t v)
{
	size_t n = (size_t)w * h;

	for (size_t i = 0; i < n; i++) {
		dst[i] = v;
	}
}

/* x in bits 0..11 and y in bits 12..23: no two pixels of a frame are equal. */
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

static __noinline void draw_memcpy(uint32_t *dst, const uint32_t *src, uint32_t w, uint32_t h)
{
	memcpy(dst, src, (size_t)w * h * sizeof(uint32_t));
}

static void draw(enum op op, const struct target *t, uint32_t seed)
{
	switch (op) {
	case OP_FILL:
		draw_fill(t->dst, t->w, t->h, PX_FILL ^ seed);
		break;
	case OP_GRADIENT:
		draw_gradient(t->dst, t->w, t->h, seed);
		break;
	default:
		draw_memcpy(t->dst, sdram_src, t->w, t->h);
		break;
	}
}

/* Untimed, before each redraw: a memcpy frame carries the iteration number in
 * its first pixel. */
static void prepare(enum op op, uint32_t seed)
{
	if (op == OP_MEMCPY) {
		sdram_src[0] = seed;
	}
	compiler_barrier();
}

/* FNV-1a over words: depends on every pixel and on its position. */
#define SUM_INIT 2166136261u
static inline uint32_t sum_step(uint32_t sum, uint32_t v)
{
	return (sum ^ v) * 16777619u;
}

/* The checksum of the buffer against the one computed from what the last
 * redraw, number seed, must have written. */
static bool check(const char *name, enum op op, const struct target *t, uint32_t seed)
{
	uint32_t sum = SUM_INIT, want = SUM_INIT;
	const uint32_t *p = t->dst;

	compiler_barrier();
	for (uint32_t y = 0; y < t->h; y++) {
		for (uint32_t x = 0; x < t->w; x++) {
			uint32_t v;

			if (op == OP_FILL) {
				v = PX_FILL ^ seed;
			} else if (op == OP_GRADIENT) {
				v = gradient_pixel(x, y, seed);
			} else {
				v = (x == 0 && y == 0) ? seed : gradient_pixel(x, y, SRC_SEED);
			}
			sum = sum_step(sum, *p++);
			want = sum_step(want, v);
		}
	}
	printk("PRODUCER-CHECK case=%s %s sum=0x%08x want=0x%08x\n", name,
	       sum == want ? "ok" : "fail", sum, want);
	if (sum != want) {
		errors++;
		return false;
	}
	return true;
}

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
		printk("PRODUCER-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
		errors++;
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
		printk("PRODUCER-ERROR DWT CYCCNT does not count\n");
		errors++;
		return false;
	}
	return true;
}

/* Longest sample accepted: CYCCNT is 32 bits, about 4.3 s at 996 MHz. */
#define SAMPLE_MAX_MS 4000u

/* Allowed difference between CYCCNT and the uptime over one sample: less than
 * 1 ms for the two rounded uptime reads, 1 ms for the code between. */
#define UPTIME_SLACK_MS 2u
BUILD_ASSERT(CONFIG_SYS_CLOCK_TICKS_PER_SEC >= 1000, "UPTIME_SLACK_MS assumes ticks of at most 1 ms");

/* Checks one sample against the uptime around it: too long for CYCCNT, or a
 * counter that stopped or was rewritten in mid-sample. SysTick counts the same
 * processor clock, so the build-time rate is the right one here. A sample of up
 * to UPTIME_SLACK_MS has no lower bound: counter_ok covers those. */
static bool sample_ok(const char *name, int i, uint32_t cycles, uint32_t ms)
{
	if (ms >= SAMPLE_MAX_MS) {
		printk("PRODUCER-ERROR case=%s iteration %d took %u ms, CYCCNT may wrap\n", name,
		       i, ms);
		errors++;
		return false;
	}

	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (cycles < least || cycles > most) {
		printk("PRODUCER-ERROR case=%s iteration %d counted %u cycles in %u ms of uptime, "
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
	printk("PRODUCER-ERROR case=%s cycle counter stopped: DEMCR=0x%08x CTRL=0x%08x min=%u\n",
	       name, demcr, ctrl, least);
	errors++;
	return false;
}

static void print_clock(void)
{
	uint32_t m7 = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	uint32_t hw = (uint32_t)sys_clock_hw_cycles_per_sec();

	/* SystemCoreClock is printed only to show it is not used
	 * (docs/cortex-m7-dwt-timing-source.md). */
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

static void run_case(enum op op, const struct target *t, enum path path)
{
	size_t pixels = (size_t)t->w * t->h;
	size_t bytes = pixels * sizeof(uint32_t);
	bool clean = path != PATH_DRAW;
	char name[48];

	snprintk(name, sizeof(name), "%s-%ux%u-%s-%s", op_name[op], t->w, t->h,
		 t->dst == ocram_dst ? "ocram" : "sdram", path_name[path]);
	printk("PRODUCER-CASE case=%s op=%s path=%s size=%ux%u bytes=%zu dst=%s src=%s\n", name,
	       op_name[op], path_name[path], t->w, t->h, bytes, t->mem,
	       op == OP_MEMCPY ? "SDRAM" : "none");

	if (clean && !(SCB->CCR & SCB_CCR_DC_Msk)) {
		printk("PRODUCER-ERROR case=%s D-cache is off, a clean would measure nothing\n",
		       name);
		errors++;
		return;
	}

	draw_fill(t->dst, t->w, t->h, POISON);
	if (op == OP_MEMCPY) {
		draw_gradient(sdram_src, t->w, t->h, SRC_SEED);
	}
	compiler_barrier();
	/* So that no case pays for lines an earlier one left dirty. */
	int rc = sys_cache_data_flush_and_invd_all();

	if (rc != 0) {
		printk("PRODUCER-ERROR case=%s D-cache flush and invalidate returned %d\n", name,
		       rc);
		errors++;
		return;
	}

	uint32_t seed = 0;

	/* Warm-up, untimed. */
	prepare(op, seed);
	draw(op, t, seed);
	compiler_barrier();

	for (int i = 0; i < ITERATIONS; i++) {
		if (clean) {
			/* An untimed redraw, so that the timed one starts from what
			 * a redraw leaves in the cache, as path=draw does, and not
			 * from the lines the previous clean left clean. */
			prepare(op, ++seed);
			draw(op, t, seed);
		}
		prepare(op, ++seed);

		uint32_t t0 = k_uptime_get_32();
		uint32_t c0 = DWT->CYCCNT;

		compiler_barrier();
		draw(op, t, seed);
		compiler_barrier();
		/* The rows are contiguous: one call covers all the written rows.
		 * The whole-cache clean only writes dirty lines back, so it is
		 * safe with the stack cached (README, "The whole-cache clean"). */
		if (path == PATH_CLEAN) {
			rc = sys_cache_data_flush_range(t->dst, bytes);
		} else if (path == PATH_CLEAN_ALL) {
			rc = sys_cache_data_flush_all();
		} else {
			rc = 0;
		}

		uint32_t c1 = DWT->CYCCNT;
		uint32_t t1 = k_uptime_get_32();

		if (rc != 0) {
			printk("PRODUCER-ERROR case=%s iteration %d D-cache clean returned %d\n",
			       name, i, rc);
			errors++;
			return;
		}
		samples[i] = c1 - c0;
		if (!sample_ok(name, i, samples[i], t1 - t0)) {
			return;
		}
	}
	if (!counter_ok(name) || !check(name, op, t, seed)) {
		return;
	}

	sort_u32(samples, ITERATIONS);
	uint32_t cmin = samples[0], cmed = samples[(ITERATIONS - 1) / 2],
		 cmax = samples[ITERATIONS - 1];
	/* Picoseconds per pixel, rounded, printed as ns with three decimals. */
	uint32_t ps = (uint32_t)((cycles_to_ns(cmed) * 1000u + pixels / 2u) / pixels);

	printk("PRODUCER-RESULT case=%s cycles_min=%u cycles_median=%u cycles_max=%u "
	       "ns_min=%" PRIu64 " ns_median=%" PRIu64 " ns_max=%" PRIu64
	       " ns_per_px_median=%u.%03u\n",
	       name, cmin, cmed, cmax, cycles_to_ns(cmin), cycles_to_ns(cmed),
	       cycles_to_ns(cmax), ps / 1000u, ps % 1000u);
	result_lines++;
}

/* Waits until CONFIG_BOOT_DELAY ms after boot. Zephyr's own wait for that
 * option is one k_busy_wait, which counts in 32-bit cycles and wraps at this
 * clock (tests/board/rt1170_blend_bench/README.md, "Boot delay"). */
static void wait_boot_delay(void)
{
	while (k_uptime_get() < CONFIG_BOOT_DELAY) {
		k_busy_wait(1000);
	}
}

int main(void)
{
	wait_boot_delay();

	printk("PRODUCER-BENCH v1 board=%s iterations=%d\n", CONFIG_BOARD_TARGET, ITERATIONS);
	printk("PRODUCER-INFO buffers sdram_dst=%p sdram_src=%p ocram_dst=%p\n", sdram_dst,
	       sdram_src, ocram_dst);
	print_clock();
	print_cache();
	if (core_hz == 0 || !dwt_init()) {
		printk("PRODUCER-ERROR start-up failed (hz=%u)\n", core_hz);
		errors++;
		printk("PRODUCER-DONE status=fail cases=0 errors=%u\n", errors);
		return 0;
	}

	printk("PRODUCER-INFO at=header uptime_ms=%" PRId64 "\n", k_uptime_get());
	for (size_t s = 0; s < ARRAY_SIZE(targets); s++) {
		for (int op = OP_FILL; op <= OP_MEMCPY; op++) {
			run_case((enum op)op, &targets[s], PATH_DRAW);
			run_case((enum op)op, &targets[s], PATH_CLEAN);
			/* A redraw of D in OCRAM1 has no whole-cache case. */
			if (targets[s].dst == sdram_dst) {
				run_case((enum op)op, &targets[s], PATH_CLEAN_ALL);
			}
		}
	}
	printk("PRODUCER-INFO at=end uptime_ms=%" PRId64 "\n", k_uptime_get());
	printk("PRODUCER-DONE status=%s cases=%u errors=%u\n", errors == 0 ? "ok" : "fail",
	       result_lines, errors);
	return 0;
}
