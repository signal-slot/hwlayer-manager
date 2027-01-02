/*
 * Plain memory cost on the i.MX RT1170 Cortex-M7 under Zephyr: the time under
 * the blend of tests/board/rt1170_blend_bench, without its arithmetic.
 *
 * Over 32-bit words, per region (DTCM, OCRAM, SDRAM): read, write, copy,
 * read-modify-write (load src, load dst, store dst: the accesses of a blend),
 * copy from SDRAM to OCRAM, and for the cacheable regions the D-cache clean
 * (sys_cache_data_flush_range) of a range just dirtied and of the same range
 * again. Timed with the DWT cycle counter, set up and used as in the bench
 * app; interrupts stay enabled, as there.
 *
 * Timing evidence only: never part of M1 to M3, and not the M3-06 choice.
 *
 * Output (printk, console UART):
 *   MEM-BENCH v1 board=<t> core_hz=<n> clock_from=<m7_root|sys_clock>
 *       dcache=<on|off> icache=<on|off> dcache_bytes=<n> iterations=<n>   (one line)
 *   MEM-INFO ...        build facts, buffer addresses, DWT check
 *   MEM case=<name> region=<r> op=<op> bytes=<n> cycles_min=<n> cycles_median=<n> cycles_max=<n>
 *       ns_median=<n>   (one line)
 *   MEM-ERROR ...       something went wrong; MEM-DONE then says fail
 *   MEM-DONE status=<ok|fail> cases=<n> errors=<n>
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

#define ITERATIONS CONFIG_MEM_BENCH_ITERATIONS

#define SMALL_BYTES KB(16)
#define MID_BYTES   KB(128)
#define LARGE_BYTES KB(2048)

/* Every source word holds SRC_WORD, every written word FILL_WORD. */
#define SRC_WORD  0x80804020u
#define FILL_WORD 0xFF002080u

/* Buffers, placed as the bench app places them: SDRAM is the default RAM
 * (__noinit, filled before use), DTCM by its noinit section, OCRAM by the
 * ocram1 (destination) and ocram2 (source) memory regions. All on 32-byte
 * D-cache lines. */
static uint32_t sdram_dst[LARGE_BYTES / 4] __noinit __aligned(32);
static uint32_t sdram_src[LARGE_BYTES / 4] __noinit __aligned(32);

static uint32_t dtcm_dst[MID_BYTES / 4] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_src[MID_BYTES / 4] __dtcm_noinit_section __aligned(32);

#define OCRAM1_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram1)))
#define OCRAM2_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(ocram2)))
static uint32_t ocram_dst[MID_BYTES / 4] OCRAM1_SECTION __aligned(32);
static uint32_t ocram_src[MID_BYTES / 4] OCRAM2_SECTION __aligned(32);

static volatile uint32_t sink;

static uint32_t samples[ITERATIONS];
static uint32_t samples2[ITERATIONS];
static uint32_t core_hz;
static unsigned int errors;
static unsigned int case_lines;

/*
 * The measured loops. The buffers are accessed through volatile pointers, so
 * the compiler must make exactly one 32-bit load or store per word, in order:
 * it cannot drop a loop, call memset or memcpy for it, or move it across the
 * CYCCNT reads. Not inlined, so that each can be found in the disassembly.
 */
static __noinline void loop_read(const volatile uint32_t *src, size_t words)
{
	uint32_t sum = 0;

	for (size_t i = 0; i < words; i++) {
		sum += src[i];
	}
	sink = sum;
}

static __noinline void loop_write(volatile uint32_t *dst, size_t words, uint32_t v)
{
	for (size_t i = 0; i < words; i++) {
		dst[i] = v;
	}
}

static __noinline void loop_copy(volatile uint32_t *dst, const volatile uint32_t *src,
				 size_t words)
{
	for (size_t i = 0; i < words; i++) {
		dst[i] = src[i];
	}
}

static __noinline void loop_rmw(volatile uint32_t *dst, const volatile uint32_t *src,
				size_t words)
{
	for (size_t i = 0; i < words; i++) {
		uint32_t s = src[i];

		dst[i] = dst[i] ^ s;
	}
}

/* The DWT sequence of the bench app (docs/cortex-m7-dwt-timing-source.md). */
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
		printk("MEM-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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

	printk("MEM-INFO dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u "
	       "read_overhead_cycles=%u\n",
	       lsr, unlocked ? 1 : 0, DWT->CTRL, b - a, c1 - c0);
	if (b == a) {
		printk("MEM-ERROR DWT CYCCNT does not count\n");
		return false;
	}
	return true;
}

/* D-cache size from CCSIDR (level 1, data). */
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
	/* The core clock as the bench app reads it: the M7 root, else the
	 * build-time system timer rate. */
	uint32_t m7 = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	uint32_t ccr = SCB->CCR;

	core_hz = m7 != 0 ? m7 : (uint32_t)sys_clock_hw_cycles_per_sec();
	printk("MEM-BENCH v1 board=%s core_hz=%u clock_from=%s dcache=%s icache=%s "
	       "dcache_bytes=%u iterations=%d\n",
	       CONFIG_BOARD_TARGET, core_hz, m7 != 0 ? "m7_root" : "sys_clock",
	       (ccr & SCB_CCR_DC_Msk) ? "on" : "off", (ccr & SCB_CCR_IC_Msk) ? "on" : "off",
	       dcache_bytes(), ITERATIONS);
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

/* Cycles at core_hz to ns, rounded; used only after a case's timed passes. */
static uint64_t cycles_to_ns(uint32_t cycles)
{
	return ((uint64_t)cycles * 1000000000ull + core_hz / 2u) / core_hz;
}

static void report(const char *region, const char *op, size_t bytes, uint32_t *v)
{
	sort_u32(v, ITERATIONS);
	printk("MEM case=%s-%s-%zu region=%s op=%s bytes=%zu cycles_min=%u cycles_median=%u "
	       "cycles_max=%u ns_median=%" PRIu64 "\n",
	       region, op, bytes, region, op, bytes, v[0], v[(ITERATIONS - 1) / 2],
	       v[ITERATIONS - 1], cycles_to_ns(v[(ITERATIONS - 1) / 2]));
	case_lines++;
}

enum op { OP_READ, OP_WRITE, OP_COPY, OP_RMW };

static const char *const op_name[] = {"read", "write", "copy", "rmw"};

static void run_pass(enum op op, uint32_t *dst, const uint32_t *src, size_t words)
{
	switch (op) {
	case OP_READ:
		loop_read(src, words);
		break;
	case OP_WRITE:
		loop_write(dst, words, FILL_WORD);
		break;
	case OP_COPY:
		loop_copy(dst, src, words);
		break;
	default:
		loop_rmw(dst, src, words);
		break;
	}
}

/* Each case starts from an empty D-cache with the buffers in memory, so that
 * it does not pay for lines an earlier case left dirty. */
static bool empty_dcache(void)
{
	int rc = sys_cache_data_flush_and_invd_all();

	if (rc != 0) {
		printk("MEM-ERROR D-cache flush and invalidate returned %d\n", rc);
		errors++;
		return false;
	}
	return true;
}

/* CYCCNT is 32 bits: about 4.3 s at 996 MHz before it wraps. */
static bool too_long(uint32_t t0_ms)
{
	if (k_uptime_get_32() - t0_ms >= 4000u) {
		printk("MEM-ERROR an iteration took 4 s or more, CYCCNT may wrap\n");
		errors++;
		return true;
	}
	return false;
}

/*
 * A debugger that disconnects during a run clears DEMCR, CYCCNT stops and a
 * sample can be 0. Called after a case, before its result lines.
 */
static bool counter_ok(const char *region, const char *op, size_t bytes, const uint32_t *v)
{
#if defined(DCB)
	bool trace = (DCB->DEMCR & DCB_DEMCR_TRCENA_Msk) != 0;
#else
	bool trace = (CoreDebug->DEMCR & CoreDebug_DEMCR_TRCENA_Msk) != 0;
#endif
	bool counting = trace && (DWT->CTRL & DWT_CTRL_CYCCNTENA_Msk) != 0;
	bool zero = false;

	for (int i = 0; i < ITERATIONS; i++) {
		zero = zero || v[i] == 0;
	}
	if (!counting || zero) {
		printk("MEM-ERROR %s-%s-%zu cycle counter stopped (enabled=%d zero_sample=%d)\n",
		       region, op, bytes, counting ? 1 : 0, zero ? 1 : 0);
		errors++;
		return false;
	}
	return true;
}

/* For op read only src is used (the caller passes the region's dst buffer
 * filled like a source); for op write only dst. */
static void run_case(const char *region, enum op op, uint32_t *dst, uint32_t *src, size_t bytes)
{
	size_t words = bytes / 4;

	loop_write(src, words, SRC_WORD);
	if (dst != src) {
		loop_write(dst, words, 0);
	}
	if (!empty_dcache()) {
		return;
	}
	run_pass(op, dst, src, words); /* warm-up, untimed */

	for (int i = 0; i < ITERATIONS; i++) {
		uint32_t t0 = k_uptime_get_32();
		uint32_t c0 = DWT->CYCCNT;

		run_pass(op, dst, src, words);

		uint32_t c1 = DWT->CYCCNT;

		if (too_long(t0)) {
			return;
		}
		samples[i] = c1 - c0;
	}

	/* The first and last word of the result, outside the timing. rmw XORs
	 * SRC_WORD into 0 once per pass, warm-up included. */
	uint32_t want, first, last;

	switch (op) {
	case OP_READ:
		want = (uint32_t)words * SRC_WORD;
		first = last = sink;
		break;
	case OP_WRITE:
		want = FILL_WORD;
		first = dst[0];
		last = dst[words - 1];
		break;
	case OP_COPY:
		want = SRC_WORD;
		first = dst[0];
		last = dst[words - 1];
		break;
	default:
		want = (ITERATIONS + 1) % 2 ? SRC_WORD : 0u;
		first = dst[0];
		last = dst[words - 1];
		break;
	}
	if (first != want || last != want) {
		printk("MEM-ERROR %s-%s-%zu wrong result first=0x%08x last=0x%08x want=0x%08x\n",
		       region, op_name[op], bytes, first, last, want);
		errors++;
		return;
	}
	if (!counter_ok(region, op_name[op], bytes, samples)) {
		return;
	}
	report(region, op_name[op], bytes, samples);
}

/*
 * flush-dirty and flush-clean from one loop: dirty the range (untimed), time
 * its clean, time the clean of the same range again. The range is dirtied by
 * read-modify-write, not by a fill, so that the loads bring the lines into the
 * D-cache before the stores. A range larger than the D-cache cannot be dirty
 * as a whole: the earlier lines were written back when they were evicted.
 */
static void run_flush(const char *region, uint32_t *dst, uint32_t *src, size_t bytes)
{
	size_t words = bytes / 4;

	if (!(SCB->CCR & SCB_CCR_DC_Msk)) {
		printk("MEM-ERROR %s D-cache is off, a clean would measure nothing\n", region);
		errors++;
		return;
	}
	loop_write(src, words, SRC_WORD);
	loop_write(dst, words, 0);
	if (!empty_dcache()) {
		return;
	}

	/* i = -1 is the untimed warm-up. */
	for (int i = -1; i < ITERATIONS; i++) {
		loop_rmw(dst, src, words);

		uint32_t t0 = k_uptime_get_32();
		uint32_t c0 = DWT->CYCCNT;
		int rc_dirty = sys_cache_data_flush_range(dst, bytes);
		uint32_t c1 = DWT->CYCCNT;
		uint32_t c2 = DWT->CYCCNT;
		int rc_clean = sys_cache_data_flush_range(dst, bytes);
		uint32_t c3 = DWT->CYCCNT;

		if (rc_dirty != 0 || rc_clean != 0) {
			printk("MEM-ERROR %s-flush-%zu D-cache clean returned %d and %d\n", region,
			       bytes, rc_dirty, rc_clean);
			errors++;
			return;
		}
		if (too_long(t0)) {
			return;
		}
		if (i >= 0) {
			samples[i] = c1 - c0;
			samples2[i] = c3 - c2;
		}
	}
	if (!counter_ok(region, "flush-dirty", bytes, samples) ||
	    !counter_ok(region, "flush-clean", bytes, samples2)) {
		return;
	}
	report(region, "flush-dirty", bytes, samples);
	report(region, "flush-clean", bytes, samples2);
}

static void run_region(const char *region, uint32_t *dst, uint32_t *src, const size_t *sizes,
		       size_t n_sizes, bool cacheable)
{
	for (size_t s = 0; s < n_sizes; s++) {
		size_t bytes = sizes[s];

		/* read takes the dst buffer as its source: the other ops'
		 * destination. */
		run_case(region, OP_READ, dst, dst, bytes);
		run_case(region, OP_WRITE, dst, src, bytes);
		run_case(region, OP_COPY, dst, src, bytes);
		run_case(region, OP_RMW, dst, src, bytes);
		if (cacheable) {
			run_flush(region, dst, src, bytes);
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

	static const size_t chip_sizes[] = {SMALL_BYTES, MID_BYTES};
	static const size_t sdram_sizes[] = {SMALL_BYTES, MID_BYTES, LARGE_BYTES};

	print_header();
	printk("MEM-INFO buffers dtcm_dst=%p dtcm_src=%p ocram_dst=%p ocram_src=%p "
	       "sdram_dst=%p sdram_src=%p\n",
	       dtcm_dst, dtcm_src, ocram_dst, ocram_src, sdram_dst, sdram_src);
	if (core_hz == 0 || !dwt_init()) {
		printk("MEM-ERROR start-up failed (hz=%u)\n", core_hz);
		printk("MEM-DONE status=fail cases=0 errors=1\n");
		return 0;
	}

	run_region("dtcm", dtcm_dst, dtcm_src, chip_sizes, ARRAY_SIZE(chip_sizes), false);
	run_region("ocram", ocram_dst, ocram_src, chip_sizes, ARRAY_SIZE(chip_sizes), true);
	run_region("sdram", sdram_dst, sdram_src, sdram_sizes, ARRAY_SIZE(sdram_sizes), true);
	for (size_t s = 0; s < ARRAY_SIZE(chip_sizes); s++) {
		run_case("sdram-ocram", OP_COPY, ocram_dst, sdram_src, chip_sizes[s]);
	}

	printk("MEM-DONE status=%s cases=%u errors=%u\n", errors == 0 ? "ok" : "fail",
	       case_lines, errors);
	return 0;
}
