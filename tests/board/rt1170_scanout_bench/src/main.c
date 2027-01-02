/*
 * What does the panel's scanout cost a blend, on the i.MX RT1170 Cortex-M7?
 *
 * Times the same ce_blend call with the DWT cycle counter while the eLCDIF is
 * stopped and while it reads its frame buffer from the same SDRAM. Blocks of
 * the two alternate within one run. One more case reads the SDRAM and blends
 * nothing. README.md gives the method, every line
 * printed, how scanout is stopped and the limits.
 *
 * Not a display backend: the scanned buffer is never blended into. Portability
 * and timing evidence only: never part of M1 to M3, and not the M3-06 choice.
 */
#include <zephyr/kernel.h>
#include <zephyr/cache.h>
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/init.h>
#include <zephyr/irq.h>
#include <zephyr/linker/section_tags.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <cmsis_core.h>
#include <fsl_clock.h>
#include <fsl_elcdif.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "composition_engine.h"

#if !DT_HAS_CHOSEN(zephyr_display) || !DT_HAS_COMPAT_STATUS_OKAY(nxp_imx_elcdif)
#error "No eLCDIF display: build with --shield rk055hdmipi4ma0 (README.md)"
#endif

#define DISPLAY_NODE DT_CHOSEN(zephyr_display)
BUILD_ASSERT(DT_NODE_HAS_COMPAT(DISPLAY_NODE, nxp_imx_elcdif), "zephyr,display is not the eLCDIF");
BUILD_ASSERT(CONFIG_MCUX_ELCDIF_FB_NUM == 0 && !IS_ENABLED(CONFIG_MCUX_ELCDIF_START_ON_INIT),
	     "the first blocks need a controller that the driver has not started");

/* The panel controller on the DSI bus, whichever RK055 variant it is. */
#if DT_HAS_COMPAT_STATUS_OKAY(himax_hx8394)
#define PANEL_NODE DT_COMPAT_GET_ANY_STATUS_OKAY(himax_hx8394)
#elif DT_HAS_COMPAT_STATUS_OKAY(raydium_rm68200)
#define PANEL_NODE DT_COMPAT_GET_ANY_STATUS_OKAY(raydium_rm68200)
#else
#error "No RK055 panel controller (himax,hx8394 or raydium,rm68200) in the devicetree"
#endif

#define TIMING_NODE DT_CHILD(DISPLAY_NODE, display_timings)
#define PANEL_W DT_PROP(DISPLAY_NODE, width)
#define PANEL_H DT_PROP(DISPLAY_NODE, height)
#define HTOTAL                                                                                     \
	(PANEL_W + DT_PROP(TIMING_NODE, hsync_len) + DT_PROP(TIMING_NODE, hfront_porch) +          \
	 DT_PROP(TIMING_NODE, hback_porch))
#define VTOTAL                                                                                     \
	(PANEL_H + DT_PROP(TIMING_NODE, vsync_len) + DT_PROP(TIMING_NODE, vfront_porch) +          \
	 DT_PROP(TIMING_NODE, vback_porch))

#define LCDIF_REGS ((LCDIF_Type *)DT_REG_ADDR(DISPLAY_NODE))
#define LCDIF_IRQ DT_IRQN(DISPLAY_NODE)
#define ENABLES                                                                                    \
	(kELCDIF_CurFrameDoneInterruptEnable | kELCDIF_VsyncEdgeInterruptEnable |                  \
	 kELCDIF_TxFifoUnderflowInterruptEnable | kELCDIF_BusMasterErrorInterruptEnable)

#if defined(CONFIG_SCANOUT_BENCH_SCAN_XRGB8888)
#define SCAN_FORMAT PIXEL_FORMAT_XRGB_8888
#define SCAN_NAME "XRGB8888"
#define SCAN_BYTES 4u
typedef uint32_t scan_px;
#else
#define SCAN_FORMAT PIXEL_FORMAT_RGB_565
#define SCAN_NAME "RGB565"
#define SCAN_BYTES 2u
typedef uint16_t scan_px;
#endif

#define SAMPLES CONFIG_SCANOUT_BENCH_SAMPLES
#define BLOCKS (4 * CONFIG_SCANOUT_BENCH_ROUNDS)
#define MODE_SAMPLES (BLOCKS / 2 * SAMPLES) /* of off, and of on */
#define WAIT_MS 200u       /* no frame, or no stop, for this long: give up */
#define SETTLE_FRAMES 4u   /* after a start */
#define PERIOD_FRAMES 120u /* for the mean period; about 2 s, below the wrap of CYCCNT */

#define SMALL 64u
#define PX_ALPHA 0xFF000000u

/* Pixel values of tests/board/rt1170_blend_bench, for the cases it has too. */
#define PX_BASE 0xFF002080u        /* the destination */
#define PX_OPAQUE 0xFFFF0000u      /* opaque overlay */
#define PX_TRANSLUCENT 0x80804020u /* premultiplied, alpha 0x80 */

#define DCACHE_LINE 32u
#if defined(CONFIG_DCACHE)
BUILD_ASSERT(CONFIG_DCACHE_LINE_SIZE == DCACHE_LINE, "the read loop takes one word of each line");
#endif

#define MAP_WORDS(w, h) ((size_t)(h) * DIV_ROUND_UP(DIV_ROUND_UP((w), 16u), 32u))

/* SDRAM (zephyr,sram). The eLCDIF reads scan_buf and nothing else. */
static scan_px scan_buf[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint32_t sdram_dst[PANEL_W * PANEL_H] __noinit __aligned(32);
static uint32_t sdram_src[PANEL_W * PANEL_H] __noinit __aligned(32);
static uint32_t sdram_map[MAP_WORDS(PANEL_W, PANEL_H)] __noinit __aligned(32);

/* DTCM, on the chip and not cached: the control. */
static uint32_t dtcm_dst[SMALL * SMALL] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_src[SMALL * SMALL] __dtcm_noinit_section __aligned(32);
static uint32_t dtcm_map[MAP_WORDS(SMALL, SMALL)] __dtcm_noinit_section __aligned(32);

/* OPAQUE and PREMUL have pixels that depend on their position. The BENCH kinds
 * have the content of the same names in tests/board/rt1170_blend_bench. READ
 * makes no blend: it only reads the source buffer. */
enum kind { OPAQUE, PREMUL, BENCH_OPAQUE, BENCH_PREMUL100, BENCH_PREMUL25, READ };
static const char *const kind_name[] = {"opaque",    "premul",   "opaque",
					"premul100", "premul25", "read"};

struct bench_case {
	uint32_t w, h; /* of the source, centred on the destination */
	enum kind kind;
	bool dtcm; /* all buffers in DTCM, and the destination as large as the source */
};

static const struct bench_case cases[] = {
	{PANEL_W, PANEL_H, OPAQUE, false},
	{PANEL_W, PANEL_H, PREMUL, false},
	/* The overlay of rows A1-A6: half by half, so centred is at (w/4, h/4). */
	{PANEL_W / 2, PANEL_H / 2, BENCH_OPAQUE, false},
	{PANEL_W / 2, PANEL_H / 2, BENCH_PREMUL100, false},
	{PANEL_W / 2, PANEL_H / 2, BENCH_PREMUL25, false},
	{SMALL, SMALL, PREMUL, false},
	{SMALL, SMALL, PREMUL, true},
	{PANEL_W, PANEL_H, READ, false},
};

/* One timed call, ready to make. */
struct job {
	char name[32];
	enum kind kind;
	uint32_t covered;  /* pixels the call has to return */
	uint32_t read_sum; /* READ: what the words read add up to */
	ce_blend_surface dst, src;
	ce_blend_params params;
	uint32_t *map;
	size_t map_words;
};

/* PRE: before the controller has ever been started. */
enum scan { SCAN_PRE, SCAN_OFF, SCAN_ON, SCANS };
static const char *const scan_name[SCANS] = {"pre", "off", "on"};

static uint32_t pre_samples[ARRAY_SIZE(cases)][SAMPLES];
static uint32_t off_samples[MODE_SAMPLES];
static uint32_t on_samples[MODE_SAMPLES];

static uint32_t core_hz;
static uint32_t period; /* of a frame, cycles: from the timings, later measured */
static bool running;    /* the app has started the controller and not stopped it */
static uint32_t flags_seen;
static unsigned int errors;

static const struct device *const display = DEVICE_DT_GET(DISPLAY_NODE);
static const struct device *const panel = DEVICE_DT_GET(PANEL_NODE);

#define FAIL(fmt, ...)                                                                             \
	do {                                                                                       \
		printk("SCANOUT-ERROR " fmt "\n", ##__VA_ARGS__);                                  \
		errors++;                                                                          \
	} while (false)

static inline uint32_t cycles(void)
{
	return DWT->CYCCNT;
}

static int64_t to_ns(int64_t c)
{
	int64_t half = c < 0 ? -(int64_t)(core_hz / 2u) : (int64_t)(core_hz / 2u);

	return (c * 1000000000ll + half) / (int64_t)core_hz;
}

/* Printed before the display drivers start: the DSI driver polls without a
 * time limit, so a hang there would otherwise be silent. */
static int boot_line(void)
{
	printk("SCANOUT-BOOT app=rt1170_scanout_bench starting display drivers\n");
	return 0;
}
SYS_INIT(boot_line, POST_KERNEL, 0);

/* ---- Cycle counter, as tests/board/rt1170_blend_bench/src/main.c ---- */

#if defined(DCB)
#define DEMCR_REG DCB->DEMCR
#define DEMCR_TRCENA DCB_DEMCR_TRCENA_Msk
#else
#define DEMCR_REG CoreDebug->DEMCR
#define DEMCR_TRCENA CoreDebug_DEMCR_TRCENA_Msk
#endif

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
		FAIL("DWT has no cycle counter (CTRL=0x%08x)", DWT->CTRL);
		return false;
	}
	DWT->CYCCNT = 0;
	DWT->CTRL |= DWT_CTRL_CYCCNTENA_Msk;

	uint32_t a = cycles();
	volatile uint32_t spin = 0;

	for (int i = 0; i < 1000; i++) {
		spin++;
	}
	uint32_t b = cycles();

	printk("SCANOUT-DWT lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n", lsr,
	       unlocked, DWT->CTRL, b - a);
	if (b == a) {
		FAIL("DWT CYCCNT does not count");
		return false;
	}
	return true;
}

/* Longest span accepted: CYCCNT is 32 bits, about 4.3 s at 996 MHz. */
#define SPAN_MAX_MS 4000u
/* Both uptime reads round down to a whole ms, and there is code between an
 * uptime read and its counter read. */
#define UPTIME_SLACK_MS 2u
BUILD_ASSERT(CONFIG_SYS_CLOCK_TICKS_PER_SEC >= 1000, "UPTIME_SLACK_MS assumes ticks of at most 1 ms");

/* Checks a span against the uptime (SysTick, the same processor clock) and that
 * the counter is still enabled: a debugger that disconnects can clear TRCENA. */
static bool span_ok(const char *what, uint32_t n, uint32_t ms)
{
	uint32_t demcr = DEMCR_REG, ctrl = DWT->CTRL;
	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (ms < SPAN_MAX_MS && n != 0 && n >= least && n <= most && (demcr & DEMCR_TRCENA) &&
	    (ctrl & DWT_CTRL_CYCCNTENA_Msk)) {
		return true;
	}
	FAIL("%s: counted %u cycles in %u ms of uptime, DEMCR=0x%08x CTRL=0x%08x, the cycle "
	     "counter stopped, was changed or may have wrapped",
	     what, n, ms, demcr, ctrl);
	return false;
}

/* Waits until CONFIG_BOOT_DELAY ms after boot. Zephyr's own wait for that
 * option is one k_busy_wait, which counts in 32-bit cycles and wraps every
 * 4.3 s at 996 MHz. Busy, as Zephyr's: no WFI. */
static void wait_boot_delay(void)
{
	while (k_uptime_get() < CONFIG_BOOT_DELAY) {
		k_busy_wait(1000);
	}
}

/* Busy-waits until n cycles after `from`, at most a few frames. The time limit
 * is for a counter that stopped. */
static bool wait_cycles(uint32_t from, uint32_t n)
{
	uint32_t ms = k_uptime_get_32();

	while (cycles() - from < n) {
		if (k_uptime_get_32() - ms > WAIT_MS) {
			FAIL("the cycle counter did not advance %u cycles in %u ms, DEMCR=0x%08x "
			     "CTRL=0x%08x",
			     n, WAIT_MS, DEMCR_REG, DWT->CTRL);
			return false;
		}
	}
	return true;
}

/* ---- The controller ---- */

/* Reads the flags, clears those read and adds them to flags_seen. The eLCDIF
 * interrupt is off in the NVIC, so nothing else clears them. */
static uint32_t take_flags(void)
{
	uint32_t f = ELCDIF_GetInterruptStatus(LCDIF_REGS);

	ELCDIF_ClearInterruptStatus(LCDIF_REGS, f);
	flags_seen |= f;
	return f;
}

/* Waits for a frame-done flag that sets after the call. */
static bool wait_frame_done(void)
{
	uint32_t ms = k_uptime_get_32();

	(void)take_flags();
	while (!(take_flags() & kELCDIF_CurFrameDone)) {
		if (k_uptime_get_32() - ms > WAIT_MS) {
			FAIL("no frame-done flag for %u ms, CTRL=0x%08x CTRL1=0x%08x", WAIT_MS,
			     LCDIF_REGS->CTRL, LCDIF_REGS->CTRL1);
			return false;
		}
	}
	return true;
}

#define CTRL_ACTIVE (LCDIF_CTRL_RUN_MASK | LCDIF_CTRL_DOTCLK_MODE_MASK)

static bool start_scanout(void)
{
	/* Both registers, as ELCDIF_RgbModeInit sets them: the driver, which has
	 * no buffer, left 0 in them. */
	LCDIF_REGS->CUR_BUF = (uint32_t)(uintptr_t)scan_buf;
	ELCDIF_SetNextBufferAddr(LCDIF_REGS, (uint32_t)(uintptr_t)scan_buf);
	ELCDIF_RgbModeStart(LCDIF_REGS);
	running = true;
	for (uint32_t i = 0; i < SETTLE_FRAMES; i++) {
		if (!wait_frame_done()) {
			return false;
		}
	}
	return true;
}

/* ELCDIF_RgbModeStop with a time limit: clear DOTCLK_MODE, then wait until the
 * hardware clears RUN at the end of the transfer. Then no frame may end. */
static bool stop_scanout(void)
{
	uint32_t ms = k_uptime_get_32();

	LCDIF_REGS->CTRL_CLR = LCDIF_CTRL_DOTCLK_MODE_MASK;
	while (LCDIF_REGS->CTRL & CTRL_ACTIVE) {
		if (k_uptime_get_32() - ms > WAIT_MS) {
			FAIL("the controller did not stop in %u ms, CTRL=0x%08x", WAIT_MS,
			     LCDIF_REGS->CTRL);
			return false;
		}
	}
	running = false;
	/* The last frame's flags may still come; drop them. */
	if (!wait_cycles(cycles(), period)) {
		return false;
	}
	(void)take_flags();
	if (!wait_cycles(cycles(), 2u * period)) {
		return false;
	}
	if (take_flags() & kELCDIF_CurFrameDone) {
		FAIL("a frame ended after the stop, CTRL=0x%08x", LCDIF_REGS->CTRL);
		return false;
	}
	return true;
}

static bool set_scanout(bool on)
{
	if (on == running) {
		return true;
	}
	return on ? start_scanout() : stop_scanout();
}

static void print_state(const char *when)
{
	LCDIF_Type *r = LCDIF_REGS;
	uint32_t ctrl = r->CTRL;

	printk("SCANOUT-STATE when=%s ctrl=0x%08x run=%d dotclk=%d ctrl1=0x%08x cur_buf=0x%08x "
	       "next_buf=0x%08x vdctrl4=0x%08x stat=0x%08x\n",
	       when, ctrl, (ctrl & LCDIF_CTRL_RUN_MASK) != 0,
	       (ctrl & LCDIF_CTRL_DOTCLK_MODE_MASK) != 0, r->CTRL1, r->CUR_BUF, r->NEXT_BUF,
	       r->VDCTRL4, r->STAT);
}

/* What the SDRAM controller and the eLCDIF's bus side are set to. Only read. */
static void print_bus_settings(void)
{
	printk("SCANOUT-BUS semc_bmcr0=0x%08x semc_bmcr1=0x%08x semc_sdramcr0=0x%08x "
	       "semc_sdramcr1=0x%08x semc_sdramcr2=0x%08x semc_sdramcr3=0x%08x lcdif_ctrl2=0x%08x\n",
	       SEMC->BMCR0, SEMC->BMCR1, SEMC->SDRAMCR0, SEMC->SDRAMCR1, SEMC->SDRAMCR2,
	       SEMC->SDRAMCR3, LCDIF_REGS->CTRL2);
}

static bool measure_period(void)
{
	uint32_t nominal = period;

	if (!wait_frame_done()) {
		return false;
	}
	uint32_t ms = k_uptime_get_32();
	uint32_t c = cycles();

	for (uint32_t i = 0; i < PERIOD_FRAMES; i++) {
		if (!wait_frame_done()) {
			return false;
		}
	}
	c = cycles() - c;
	ms = k_uptime_get_32() - ms;
	if (!span_ok("frame period", c, ms)) {
		return false;
	}
	period = c / PERIOD_FRAMES;
	printk("SCANOUT-FRAME frames=%u period_ns=%" PRId64 " nominal_ns=%" PRId64
	       " scan_bytes=%u\n",
	       PERIOD_FRAMES, to_ns(period), to_ns(nominal), (uint32_t)sizeof(scan_buf));
	return true;
}

/* ---- The blend ---- */

/* Pixels that depend on their position: opaque ones, and premultiplied ones
 * with alpha 0x80 and no colour above it. */
static uint32_t base_pixel(uint32_t x, uint32_t y)
{
	return PX_ALPHA | (y << 12) | x;
}

static uint32_t dest_pixel(enum kind k, uint32_t x, uint32_t y)
{
	return k == BENCH_OPAQUE || k == BENCH_PREMUL100 || k == BENCH_PREMUL25 ? PX_BASE
										: base_pixel(x, y);
}

/* Rows that are not fully transparent: in premul25 the top quarter, rounded up. */
static uint32_t covered_rows(enum kind k, uint32_t h)
{
	return k == BENCH_PREMUL25 ? DIV_ROUND_UP(h, 4u) : h;
}

/* h is the height of the source. */
static uint32_t source_pixel(enum kind k, uint32_t x, uint32_t y, uint32_t h)
{
	switch (k) {
	case PREMUL:
		return 0x80000020u | ((y & 0x7Fu) << 16) | ((x & 0x7Fu) << 8);
	case BENCH_OPAQUE:
		return PX_OPAQUE;
	case BENCH_PREMUL100:
	case BENCH_PREMUL25:
		return y < covered_rows(k, h) ? PX_TRANSLUCENT : 0u;
	default:
		return base_pixel(x, y) ^ 0x00A50000u;
	}
}

/* Worked out here and not with the crate, as tests/board/rt1170_frame_bench:
 * s + d * 127 / 255 per channel, to the nearest integer. Every premultiplied
 * source pixel has alpha 0x80, or is 0 and leaves the destination as it is. */
static uint32_t expected_pixel(enum kind k, uint32_t s, uint32_t d)
{
	if (k == OPAQUE || k == BENCH_OPAQUE) {
		return s | PX_ALPHA;
	}
	if (k == READ || s == 0u) {
		return d;
	}

	uint32_t r = ((s >> 16) & 0xFFu) + (((d >> 16) & 0xFFu) * 127u + 127u) / 255u;
	uint32_t g = ((s >> 8) & 0xFFu) + (((d >> 8) & 0xFFu) * 127u + 127u) / 255u;
	uint32_t b = (s & 0xFFu) + ((d & 0xFFu) * 127u + 127u) / 255u;

	return PX_ALPHA | (r << 16) | (g << 8) | b;
}

/* Loads one word of every cache line of the source, so that the core does
 * little but wait for the memory. Returns the pixels of the lines read, or -1
 * if the words do not add up. */
static int64_t read_source(const struct job *j)
{
	const volatile uint32_t *p = j->src.pixels;
	uint32_t sum = 0;

	for (size_t i = 0; i < j->src.len; i += DCACHE_LINE / sizeof(*p)) {
		sum += p[i];
	}
	return sum == j->read_sum ? (int64_t)j->src.len : -1;
}

/* The timed call. */
static int64_t run_job(const struct job *j)
{
	if (j->kind == READ) {
		return read_source(j);
	}
	return ce_blend(&j->dst, &j->src, &j->params, j->map, j->map_words);
}

static bool make_job(const struct bench_case *bc, struct job *j)
{
	uint32_t dw = bc->dtcm ? bc->w : PANEL_W, dh = bc->dtcm ? bc->h : PANEL_H;
	bool premul = bc->kind == PREMUL || bc->kind == BENCH_PREMUL100 || bc->kind == BENCH_PREMUL25;
	size_t room = bc->dtcm ? ARRAY_SIZE(dtcm_map) : ARRAY_SIZE(sdram_map);

	*j = (struct job){
		.kind = bc->kind,
		.covered = bc->w * covered_rows(bc->kind, bc->h),
		.dst = {.pixels = bc->dtcm ? dtcm_dst : sdram_dst,
			.len = (size_t)dw * dh,
			.width = dw,
			.height = dh,
			.stride = dw},
		.src = {.pixels = bc->dtcm ? dtcm_src : sdram_src,
			.len = (size_t)bc->w * bc->h,
			.width = bc->w,
			.height = bc->h,
			.stride = bc->w},
		.params = {.dst_format = CE_FORMAT_XRGB8888,
			   .src_width = bc->w,
			   .src_height = bc->h,
			   .dst_x = (dw - bc->w) / 2u,
			   .dst_y = (dh - bc->h) / 2u,
			   .alpha = CE_ALPHA_OPAQUE,
			   .blend = premul ? CE_BLEND_PREMULTIPLIED : CE_BLEND_OPAQUE},
		/* As drm-harness and the blend bench: no map for an opaque source. */
		.map = !premul ? NULL : bc->dtcm ? dtcm_map : sdram_map,
		.map_words = premul ? ce_blend_map_words(bc->w, bc->h) : 0,
	};
	snprintk(j->name, sizeof(j->name), "%ux%u-%s%s", bc->w, bc->h,
		 kind_name[bc->kind], bc->dtcm ? ".dtcm" : "");
	if (j->map_words > room) {
		FAIL("case=%s the map needs %zu words", j->name, j->map_words);
		return false;
	}
	return true;
}

/* Fills the buffers, makes the call once and compares every pixel of the
 * destination. */
static bool prepare(struct job *j, int phase)
{
	const ce_blend_params *p = &j->params;
	uint32_t bad = 0;

	j->read_sum = 0;
	for (uint32_t y = 0; y < j->src.height; y++) {
		for (uint32_t x = 0; x < j->src.width; x++) {
			size_t i = (size_t)y * j->src.stride + x;
			uint32_t s = source_pixel(j->kind, x, y, j->src.height);

			j->src.pixels[i] = s;
			if (i % (DCACHE_LINE / sizeof(s)) == 0) {
				j->read_sum += s;
			}
		}
	}
	for (uint32_t y = 0; y < j->dst.height; y++) {
		for (uint32_t x = 0; x < j->dst.width; x++) {
			j->dst.pixels[(size_t)y * j->dst.stride + x] = dest_pixel(j->kind, x, y);
		}
	}

	int64_t n = run_job(j);

	for (uint32_t y = 0; y < j->dst.height; y++) {
		for (uint32_t x = 0; x < j->dst.width; x++) {
			uint32_t want = dest_pixel(j->kind, x, y);

			if (x - p->dst_x < p->src_width && y - p->dst_y < p->src_height) {
				uint32_t s = source_pixel(j->kind, x - p->dst_x, y - p->dst_y,
							  p->src_height);

				want = expected_pixel(j->kind, s, want);
			}
			bad += j->dst.pixels[(size_t)y * j->dst.stride + x] != want;
		}
	}

	bool ok = bad == 0 && n == j->covered;

	printk("SCANOUT-CHECK case=%s phase=%d %s covered=%" PRId64 " pixels=%u bad=%u\n", j->name,
	       phase, ok ? "ok" : "fail", n, (uint32_t)j->dst.len, bad);
	errors += !ok;
	return ok;
}

/* ---- Blocks ---- */

/* SAMPLES timed calls with the scanout as asked. Each starts with an empty
 * D-cache, at its own point of a frame: i + 1/2 parts of SAMPLES after a
 * frame-done flag, or after nothing in particular when no frames run. */
static bool run_block(const struct job *j, int block, enum scan scan, uint32_t *out)
{
	LCDIF_Type *r = LCDIF_REGS;
	const uint32_t active = scan == SCAN_ON ? CTRL_ACTIVE : 0u;
	uint32_t uf_calls = 0, uf_gaps = 0, seen = 0;
	uint64_t sum = 0;

	if (!set_scanout(scan == SCAN_ON)) {
		return false;
	}
	(void)take_flags();

	uint32_t ctrl_before = r->CTRL;

	for (uint32_t i = 0; i < SAMPLES; i++) {
		flags_seen = 0;
		if (scan == SCAN_ON && !wait_frame_done()) {
			return false;
		}
		uint32_t anchor = cycles();
		int rc = sys_cache_data_flush_and_invd_all();

		if (rc != 0) {
			FAIL("case=%s D-cache clean and invalidate returned %d", j->name, rc);
			return false;
		}
		if (!wait_cycles(anchor,
				 (uint32_t)((uint64_t)period * (2u * i + 1u) / (2u * SAMPLES)))) {
			return false;
		}
		(void)take_flags();
		uf_gaps += (flags_seen & kELCDIF_TxFifoUnderflow) != 0;

		uint32_t ms = k_uptime_get_32();
		uint32_t c0 = cycles();
		int64_t n = run_job(j);
		uint32_t c1 = cycles();

		ms = k_uptime_get_32() - ms;
		uf_calls += (take_flags() & kELCDIF_TxFifoUnderflow) != 0;
		seen |= flags_seen;
		if (n != j->covered) {
			FAIL("case=%s block=%d sample %u returned %" PRId64 ", not %u pixels",
			     j->name, block, i, n, j->covered);
			return false;
		}
		if (!span_ok(j->name, c1 - c0, ms)) {
			return false;
		}
		out[i] = c1 - c0;
		sum += out[i];
	}

	/* Still running: another frame ends, and its CRC is that of scan_buf. */
	if (scan == SCAN_ON && !wait_frame_done()) {
		return false;
	}

	uint32_t crc = ELCDIF_GetCrcValue(r);
	uint32_t ctrl_after = r->CTRL;
	bool frames = (seen & kELCDIF_CurFrameDone) != 0;
	bool state_ok = (ctrl_before & CTRL_ACTIVE) == active &&
			(ctrl_after & CTRL_ACTIVE) == active && frames == (scan == SCAN_ON) &&
			(scan != SCAN_ON || r->CUR_BUF == (uint32_t)(uintptr_t)scan_buf);
	bool bus_error = (seen & kELCDIF_BusMasterError) != 0;

	printk("SCANOUT-BLOCK case=%s block=%d scan=%s state_ok=%d ctrl_before=0x%08x "
	       "ctrl_after=0x%08x frame_done=%d vsync=%d bus_error=%d crc=0x%08x n=%d "
	       "mean_cycles=%u underflow_calls=%u underflow_gaps=%u\n",
	       j->name, block, scan_name[scan], state_ok, ctrl_before, ctrl_after, frames,
	       (seen & kELCDIF_VsyncEdge) != 0, bus_error, crc, SAMPLES,
	       (uint32_t)(sum / SAMPLES), uf_calls, uf_gaps);
	if (!state_ok || bus_error) {
		FAIL("case=%s block=%d the controller was not in the state asked for", j->name,
		     block);
		return false;
	}
	return true;
}

static void sort_u32(uint32_t *v, size_t n)
{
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

/* Sorts the samples and prints them; returns the median. */
static uint32_t print_case(const struct job *j, enum scan scan, uint32_t *v, uint32_t n)
{
	sort_u32(v, n);

	uint32_t median = v[(n - 1) / 2];

	printk("SCANOUT-CASE case=%s covered=%u scan=%s n=%u min=%u median=%u max=%u ns_min=%" PRId64
	       " ns_median=%" PRId64 " ns_max=%" PRId64 "\n",
	       j->name, j->covered, scan_name[scan], n, v[0], median,
	       v[n - 1], to_ns(v[0]), to_ns(median), to_ns(v[n - 1]));
	return median;
}

static void print_diff(const struct job *j, enum scan a, uint32_t ma, enum scan b, uint32_t mb)
{
	int64_t d = (int64_t)ma - mb;

	printk("SCANOUT-DIFF case=%s of=%s_minus_%s median_cycles=%" PRId64 " median_ns=%" PRId64
	       " permille=%" PRId64 "\n",
	       j->name, scan_name[a], scan_name[b], d, to_ns(d), d * 1000 / mb);
}

/* Blocks in the order off, on, on, off: a steady drift adds the same to both. */
static bool run_case(size_t c)
{
	struct job j;
	uint32_t n_off = 0, n_on = 0;

	if (!make_job(&cases[c], &j) || !prepare(&j, 2)) {
		return false;
	}
	for (int b = 0; b < BLOCKS; b++) {
		bool on = b % 4 == 1 || b % 4 == 2;
		uint32_t *out = on ? &on_samples[n_on] : &off_samples[n_off];

		if (!run_block(&j, b + 1, on ? SCAN_ON : SCAN_OFF, out)) {
			return false;
		}
		*(on ? &n_on : &n_off) += SAMPLES;
	}

	uint32_t pre = print_case(&j, SCAN_PRE, pre_samples[c], SAMPLES);
	uint32_t off = print_case(&j, SCAN_OFF, off_samples, n_off);
	uint32_t on = print_case(&j, SCAN_ON, on_samples, n_on);

	print_diff(&j, SCAN_ON, on, SCAN_OFF, off);
	print_diff(&j, SCAN_OFF, off, SCAN_PRE, pre);
	return true;
}

/* ---- Set-up ---- */

/* Before the first start: format, buffer, flags polled instead of interrupts. */
static bool setup_display(void)
{
	struct display_capabilities caps;
	int rc;

	irq_disable(LCDIF_IRQ);
	rc = display_set_pixel_format(display, SCAN_FORMAT);
	if (rc != 0) {
		FAIL("display_set_pixel_format returned %d", rc);
		return false;
	}
	display_get_capabilities(display, &caps);
	if (caps.current_pixel_format != SCAN_FORMAT || caps.x_resolution != PANEL_W ||
	    caps.y_resolution != PANEL_H) {
		FAIL("unexpected mode %ux%u format=0x%x", caps.x_resolution, caps.y_resolution,
		     caps.current_pixel_format);
		return false;
	}
	rc = display_blanking_off(display);
	if (rc != 0) {
		printk("SCANOUT-INFO display_blanking_off returned %d\n", rc);
	}

	for (uint32_t y = 0; y < PANEL_H; y++) {
		for (uint32_t x = 0; x < PANEL_W; x++) {
			scan_buf[y * PANEL_W + x] = (scan_px)(base_pixel(x, y) * 7u);
		}
	}
	rc = sys_cache_data_flush_range(scan_buf, sizeof(scan_buf));
	if (rc != 0) {
		FAIL("D-cache clean of the scanned buffer returned %d", rc);
		return false;
	}
	/* Whether a flag sets with its enable clear is not known from source. The
	 * interrupt itself stays off in the NVIC. */
	ELCDIF_EnableInterrupts(LCDIF_REGS, ENABLES);
	return true;
}

static bool measure(void)
{
	if (!setup_display()) {
		return false;
	}
	print_state("never_started");
	print_bus_settings();
	for (size_t c = 0; c < ARRAY_SIZE(cases); c++) {
		struct job j;

		if (!make_job(&cases[c], &j)) {
			return false;
		}
		printk("SCANOUT-MEM case=%s mem=%s dst=0x%08x dst_surface=%ux%u at=%u,%u "
		       "src=0x%08x map=0x%08x map_words=%u\n",
		       j.name, cases[c].dtcm ? "DTCM" : "SDRAM",
		       (uint32_t)(uintptr_t)j.dst.pixels, j.dst.width, j.dst.height, j.params.dst_x,
		       j.params.dst_y, (uint32_t)(uintptr_t)j.src.pixels,
		       (uint32_t)(uintptr_t)j.map, (uint32_t)j.map_words);
		if (!prepare(&j, 1) || !run_block(&j, 0, SCAN_PRE, pre_samples[c])) {
			return false;
		}
	}

	if (!start_scanout()) {
		return false;
	}
	print_state("started");
	if (!measure_period()) {
		return false;
	}
	if (!stop_scanout()) {
		return false;
	}
	print_state("stopped");
	for (size_t c = 0; c < ARRAY_SIZE(cases); c++) {
		if (!run_case(c)) {
			return false;
		}
	}
	return true;
}

static bool start_up(void)
{
	bool display_ok = device_is_ready(display), panel_ok = device_is_ready(panel);
	uint32_t ccr = SCB->CCR;
	uint32_t lcdif_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif);

	printk("SCANOUT-INFO display=%s ready=%d panel=%s ready=%d\n", display->name, display_ok,
	       panel->name, panel_ok);
	if (!display_ok || !panel_ok) {
		FAIL("a display device is not ready");
		return false;
	}
	/* Core clock from the CCM; SystemCoreClock is stale on this part. */
	core_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	printk("SCANOUT-CLOCK core_hz=%u sys_clock_hw_cycles_per_sec=%u lcdif_root_hz=%u "
	       "semc_root_hz=%u\n",
	       core_hz, (uint32_t)sys_clock_hw_cycles_per_sec(), lcdif_hz,
	       CLOCK_GetRootClockFreq(kCLOCK_Root_Semc));
	if (core_hz == 0 || lcdif_hz == 0) {
		FAIL("a clock root reads 0 Hz");
		return false;
	}
	period = (uint32_t)((uint64_t)HTOTAL * VTOTAL * core_hz / lcdif_hz);
	printk("SCANOUT-CACHE dcache=%s icache=%s ccr=0x%08x\n",
	       (ccr & SCB_CCR_DC_Msk) ? "on" : "off", (ccr & SCB_CCR_IC_Msk) ? "on" : "off", ccr);
	if (!CE_ABI_CHECK_BLEND()) {
		FAIL("composition_engine.h does not match the library");
		return false;
	}
	return dwt_init();
}

int main(void)
{
	wait_boot_delay();

	printk("SCANOUT-BENCH v1 app=rt1170_scanout_bench board=%s soc=%s panel=%s output=%ux%u "
	       "scan_format=%s samples=%d blocks=%d\n",
	       CONFIG_BOARD_TARGET, CONFIG_SOC, DT_PROP_BY_IDX(PANEL_NODE, compatible, 0), PANEL_W,
	       PANEL_H, SCAN_NAME, SAMPLES, BLOCKS);

	bool ok = start_up();

	if (ok) {
		printk("SCANOUT-INFO scan_buf=0x%08x ce_blend=0x%08x main_stack=0x%08x\n",
		       (uint32_t)(uintptr_t)scan_buf, (uint32_t)(uintptr_t)ce_blend & ~1u,
		       (uint32_t)(uintptr_t)__builtin_frame_address(0));
		/* With at=end, lets a host that timestamps the lines check the clock. */
		printk("SCANOUT-INFO at=start uptime_ms=%" PRId64 "\n", k_uptime_get());
		ok = measure();
		printk("SCANOUT-INFO at=end uptime_ms=%" PRId64 "\n", k_uptime_get());
	}
	printk("SCANOUT-DONE status=%s errors=%u\n", ok && errors == 0 ? "ok" : "fail", errors);
	return 0;
}
