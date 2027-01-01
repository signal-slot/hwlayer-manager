/*
 * Does display_write return before the LCDIFv2 of the i.MX RT1170 has latched
 * the new frame?
 *
 * Records the evidence that section 4.1 of docs/rt1170-lcdifv2-source.md ("the
 * page" below, with its cases A to D) asks for, around calls of the unmodified
 * upstream driver. The app only reads LCDIFv2 registers. README.md explains
 * the method, the line formats and the limits.
 *
 * Portability and timing evidence only: never part of M1 to M3, and not the
 * M3-06 choice.
 */
#include <zephyr/kernel.h>
#include <zephyr/device.h>
#include <zephyr/devicetree.h>

/* Before the HAL headers: without the LCDIFv2 driver they are not found. */
#if !DT_HAS_CHOSEN(zephyr_display)
#error "rt1170_lcdifv2_latch_probe: no zephyr,display; build with --shield rk055hdmipi4ma0 (README.md)"
#elif !DT_NODE_HAS_COMPAT(DT_CHOSEN(zephyr_display), nxp_imx_lcdifv2)
#error "rt1170_lcdifv2_latch_probe: zephyr,display is not the LCDIFv2; app.overlay must move it (README.md)"
#elif DT_HAS_COMPAT_STATUS_OKAY(nxp_imx_elcdif)
#error "rt1170_lcdifv2_latch_probe: the eLCDIF is enabled too, soc.c would connect it to the DSI host"
#elif !DT_HAS_COMPAT_STATUS_OKAY(himax_hx8394)
#error "rt1170_lcdifv2_latch_probe: app.overlay holds the timings of --shield rk055hdmipi4ma0 only"
#endif

#include <zephyr/drivers/display.h>
#include <zephyr/init.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <cmsis_core.h>
#include <fsl_cache.h>
#include <fsl_clock.h>
#include <fsl_lcdifv2.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define DISPLAY_NODE DT_CHOSEN(zephyr_display)
#define PANEL_NODE DT_COMPAT_GET_ANY_STATUS_OKAY(himax_hx8394)
#define DSI_NODE DT_NODELABEL(mipi_dsi)
#define TIMING_NODE DT_CHILD(DISPLAY_NODE, display_timings)

BUILD_ASSERT(CONFIG_MCUX_LCDIFV2_FB_NUM == 0, "the driver must not own frame buffers");
BUILD_ASSERT(DT_SAME_NODE(DT_PHANDLE(DSI_NODE, nxp_lcdif), DISPLAY_NODE),
	     "the DSI host is not described with the LCDIFv2 as its input");

/* app.overlay repeats what the shield wrote to the (now disabled) eLCDIF. */
#define SHIELD_NODE DT_NODELABEL(zephyr_lcdif)
#define SAME(prop)                                                                                 \
	BUILD_ASSERT(DT_PROP(DISPLAY_NODE, prop) == DT_PROP(SHIELD_NODE, prop),                    \
		     "app.overlay and the shield differ: " #prop)
#define SAME_TIMING(prop)                                                                          \
	BUILD_ASSERT(DT_PROP(TIMING_NODE, prop) ==                                                 \
			     DT_PROP(DT_CHILD(SHIELD_NODE, display_timings), prop),                \
		     "app.overlay and the shield differ: " #prop)
SAME(width);
SAME(height);
SAME(pixel_format);
SAME_TIMING(hsync_len);
SAME_TIMING(hfront_porch);
SAME_TIMING(hback_porch);
SAME_TIMING(vsync_len);
SAME_TIMING(vfront_porch);
SAME_TIMING(vback_porch);
SAME_TIMING(hsync_active);
SAME_TIMING(vsync_active);
SAME_TIMING(de_active);
SAME_TIMING(pixelclk_active);
SAME_TIMING(clock_frequency);

#define PANEL_W DT_PROP(DISPLAY_NODE, width)
#define PANEL_H DT_PROP(DISPLAY_NODE, height)
#define HTOTAL                                                                                     \
	(PANEL_W + DT_PROP(TIMING_NODE, hsync_len) + DT_PROP(TIMING_NODE, hfront_porch) +          \
	 DT_PROP(TIMING_NODE, hback_porch))
#define VTOTAL                                                                                     \
	(PANEL_H + DT_PROP(TIMING_NODE, vsync_len) + DT_PROP(TIMING_NODE, vfront_porch) +          \
	 DT_PROP(TIMING_NODE, vback_porch))
#define PIXEL_HZ DT_PROP(TIMING_NODE, clock_frequency)
#define PERIOD_NS(hz) ((uint64_t)HTOTAL * VTOTAL * 1000000000ull / (hz))

#define LCDIFV2_REGS ((LCDIFV2_Type *)DT_REG_ADDR(DISPLAY_NODE))
#define SHADOW_LOAD_EN LCDIFV2_CTRLDESCL5_SHADOW_LOAD_EN_MASK

#define STALL_MS 2000 /* no progress for this long: the watcher ends the run */
#define SETTLE_CALLS 8
#define CAL_CALLS 120
#define CLEAN_RUNS 9
#define LOCK_CALLS 4 /* back-to-back calls before each trial; one more in odd repeats */
#define LOCK_TRIES 5
#define TOL_NS 5000 /* a return this close to a predicted boundary is "at" it */

/* Delay sweep: entry after the anchor, in eighths of the frame period. */
static const uint8_t delay_eighths[] = {0, 1, 2, 3,  4,  5,  6,  7,  8,
					9, 10, 12, 14, 16, 20, 24, 28, 32};
#define DELAY_POINTS ARRAY_SIZE(delay_eighths)

/* Phase sweep: outer points, in ns, around the fine part. */
static const int32_t outer_ns[] = {-1000000, -300000, -100000, 100000, 300000, 1000000};
#define OUTER_HALF (ARRAY_SIZE(outer_ns) / 2)
#define FINE_POINTS (2 * CONFIG_LCDIFV2_PROBE_PHASE_STEPS + 1)
#define PHASE_POINTS (ARRAY_SIZE(outer_ns) + FINE_POINTS)

/* SDRAM (zephyr,sram). Written once, before the first display_write. */
static uint16_t buf_a[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint16_t buf_b[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint16_t *const bufs[] = {buf_a, buf_b};

/* One display_write. Times are CYCCNT values. */
struct call {
	uint32_t entry, ret;
	uint32_t int_before; /* INT_STATUS, domain 0, just before entry */
	uint32_t l5_ret;     /* CTRLDESCL5 of layer 0, just after return */
	uint32_t l5_wait;    /* the last one read while the call was blocked */
	bool l5_wait_valid;
	uint8_t buf;
};

struct range {
	int64_t min, max;
};

static uint32_t core_hz;
static uint32_t dsi_root_hz_before;
static uint32_t period;       /* T: mean frame period, see calibrate_period(), cycles */
static uint32_t clean_cycles; /* D-cache clean of one buffer, as in display_write */
static volatile uint32_t calls; /* calls made; also picks the buffer */
static unsigned int cases, off_returns;

static const struct device *const display = DEVICE_DT_GET(DISPLAY_NODE);
static const struct device *const panel = DEVICE_DT_GET(PANEL_NODE);

/* main watches (highest priority), the probe thread calls display_write, and
 * the background thread keeps the core out of WFI while the probe waits. */
static K_THREAD_STACK_DEFINE(probe_stack, 4096);
static K_THREAD_STACK_DEFINE(background_stack, 1024);
static struct k_thread probe_thread, background_thread;
static K_SEM_DEFINE(progress, 0, 1);
static volatile bool finished, passed;
static volatile bool in_call;
static const char *volatile step = "start";

/* Written by the background thread: value first, then the call it is from. */
static volatile uint32_t wait_l5, wait_call;

static inline uint32_t cycles(void)
{
	return DWT->CYCCNT;
}

static inline uint32_t read_l5(void)
{
	return LCDIFV2_REGS->LAYER[0].CTRLDESCL5;
}

/* Runs before the display drivers start (they are POST_KERNEL, 85 and 90).
 *
 * The DSI host driver works out its horizontal porches from the clock root of
 * the eLCDIF, whichever controller feeds it (dsi_mcux.c:182, :210-212), and
 * soc.c sets that root only for the eLCDIF (soc.c:593-604). Give it the source
 * and divider that soc.c gave the LCDIFv2 root (soc.c:606-617). The eLCDIF is
 * disabled, so nothing else uses it.
 *
 * The boot line is printed here because the DSI driver polls without a time
 * limit, so a hang there would otherwise be silent. */
static int before_display(void)
{
	const clock_root_config_t cfg = {
		.mux = CLOCK_GetRootClockMux(kCLOCK_Root_Lcdifv2),
		.div = CLOCK_GetRootClockDiv(kCLOCK_Root_Lcdifv2),
	};

	printk("LCDIFV2-BOOT app=rt1170_lcdifv2_latch_probe starting display drivers\n");
	dsi_root_hz_before = CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif);
	CLOCK_SetRootClock(kCLOCK_Root_Lcdif, &cfg);
	return 0;
}
SYS_INIT(before_display, POST_KERNEL, 0);

/* ---- Counter guard, as tests/board/rt1170_latch_probe/src/main.c ---- */

#if defined(DCB)
#define DEMCR_REG DCB->DEMCR
#define DEMCR_TRCENA DCB_DEMCR_TRCENA_Msk
#else
#define DEMCR_REG CoreDebug->DEMCR
#define DEMCR_TRCENA CoreDebug_DEMCR_TRCENA_Msk
#endif

/* Enables the DWT cycle counter (docs/cortex-m7-dwt-timing-source.md) and
 * checks that it counts. */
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
		printk("LCDIFV2-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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

	printk("LCDIFV2-INFO dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n", lsr,
	       unlocked ? 1 : 0, DWT->CTRL, b - a);
	if (b == a) {
		printk("LCDIFV2-ERROR DWT CYCCNT does not count\n");
		return false;
	}
	return true;
}

/* Longest span accepted: CYCCNT is 32 bits, about 4.3 s at 996 MHz. */
#define SPAN_MAX_MS 4000u
/* Both uptime reads round down to a whole ms. */
#define UPTIME_SLACK_MS 2u
BUILD_ASSERT(CONFIG_SYS_CLOCK_TICKS_PER_SEC >= 1000, "UPTIME_SLACK_MS assumes ticks of at most 1 ms");

struct span {
	uint32_t c, ms;
};

static struct span span_start(void)
{
	struct span s = {.ms = k_uptime_get_32()};

	s.c = cycles();
	return s;
}

/* Checks the span against the uptime, and that the counter is still enabled: a
 * debugger that disconnects can clear DEMCR.TRCENA at any time. */
static bool span_ok(struct span s)
{
	uint32_t n = cycles() - s.c;
	uint32_t ms = k_uptime_get_32() - s.ms;
	uint32_t demcr = DEMCR_REG, ctrl = DWT->CTRL;
	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (ms < SPAN_MAX_MS && n >= least && n <= most && (demcr & DEMCR_TRCENA) &&
	    (ctrl & DWT_CTRL_CYCCNTENA_Msk)) {
		return true;
	}
	printk("LCDIFV2-ERROR %s: counted %u cycles in %u ms of uptime, DEMCR=0x%08x CTRL=0x%08x, "
	       "the cycle counter stopped, was changed or may have wrapped\n",
	       step, n, ms, demcr, ctrl);
	return false;
}

/* Waits until CONFIG_BOOT_DELAY ms after boot. Zephyr's own wait for that
 * option (lib/os/boot_banner.c) wraps at 4.3 s on this clock. */
static void wait_boot_delay(void)
{
	while (k_uptime_get() < CONFIG_BOOT_DELAY) {
		k_busy_wait(1000);
	}
}

/* ---- Small helpers ---- */

static int64_t to_ns(int64_t c)
{
	int64_t half = c < 0 ? -(int64_t)(core_hz / 2u) : (int64_t)(core_hz / 2u);

	return (c * 1000000000ll + half) / (int64_t)core_hz;
}

static int32_t to_cycles(int32_t ns)
{
	return (int32_t)((int64_t)ns * core_hz / 1000000000ll);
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

static uint32_t distance(uint32_t a, uint32_t b)
{
	return a > b ? a - b : b - a;
}

static void range_add(struct range *r, int64_t v)
{
	r->min = MIN(r->min, v);
	r->max = MAX(r->max, v);
}

/* Prints " <name>_min=<n> <name>_max=<n>", or none if nothing was added. */
static void range_print(const char *name, const struct range *r)
{
	if (r->min > r->max) {
		printk(" %s_min=none %s_max=none", name, name);
	} else {
		printk(" %s_min=%" PRId64 " %s_max=%" PRId64, name, r->min, name, r->max);
	}
}

/* ---- The call ---- */

/* Lowest priority. Runs only while the probe thread is blocked, which is in
 * k_sem_take inside display_write, after the shadow load was triggered. */
static void background(void *p1, void *p2, void *p3)
{
	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);

	for (;;) {
		uint32_t n = calls;
		uint32_t v = read_l5();

		/* If a new call started in between, n is old and the value
		 * is not used. */
		wait_l5 = v;
		wait_call = n;
	}
}

/* One full-screen write of the other buffer. Nothing is printed and nothing is
 * written to the controller here. */
static bool write_frame(struct call *c)
{
	static const struct display_buffer_descriptor desc = {
		.buf_size = sizeof(buf_a),
		.width = PANEL_W,
		.height = PANEL_H,
		.pitch = PANEL_W,
	};

	calls++;
	c->buf = calls & 1u;
	in_call = true;
	c->int_before = LCDIFV2_GetInterruptStatus(LCDIFV2_REGS, 0);
	c->entry = cycles();

	int rc = display_write(display, 0, 0, &desc, bufs[c->buf]);

	c->ret = cycles();
	c->l5_ret = read_l5();
	in_call = false;
	c->l5_wait_valid = wait_call == calls;
	c->l5_wait = wait_l5;
	if (rc != 0) {
		printk("LCDIFV2-ERROR %s: display_write returned %d\n", step, rc);
		return false;
	}
	return true;
}

/* ---- Calibration ---- */

/* The clean at the start of display_write (display_mcux_lcdifv2.c:112), which
 * separates the entry from the interrupt enable. Same function, same buffers,
 * already clean, as in every call after the first two. */
static void calibrate_clean(void)
{
	uint32_t v[CLEAN_RUNS];

	for (size_t i = 0; i < CLEAN_RUNS + 2; i++) {
		uint32_t t = cycles();

		DCACHE_CleanByRange((uint32_t)(uintptr_t)bufs[i & 1u], sizeof(buf_a));
		t = cycles() - t;
		if (i >= 2) {
			v[i - 2] = t;
		}
	}
	sort_u32(v, CLEAN_RUNS);
	clean_cycles = v[CLEAN_RUNS / 2];
	printk("LCDIFV2-CAL clean_ns_min=%" PRId64 " clean_ns_median=%" PRId64
	       " clean_ns_max=%" PRId64 "\n",
	       to_ns(v[0]), to_ns(clean_cycles), to_ns(v[CLEAN_RUNS - 1]));
}

/* The interval between returns of back-to-back calls. The handler has cleared
 * the blanking flag at each return, so the next call has to wait for a new
 * blanking start whether or not the flag sets while its interrupt is off.
 *
 * T is half the median of the sums of two neighbouring intervals. If two frame
 * lengths alternate, the median interval is one of them, and boundary * T would
 * drift away from the real boundaries; each such sum holds one of each. */
static bool calibrate_period(void)
{
	static uint32_t v[CAL_CALLS], pair[CAL_CALLS - 1];
	struct call c;
	struct span s;
	uint32_t prev, irregular = 0;

	for (int i = 0; i < SETTLE_CALLS; i++) {
		k_sem_give(&progress);
		if (!write_frame(&c)) {
			return false;
		}
	}
	prev = c.ret;
	s = span_start();
	for (int i = 0; i < CAL_CALLS; i++) {
		k_sem_give(&progress);
		if (!write_frame(&c)) {
			return false;
		}
		v[i] = c.ret - prev;
		prev = c.ret;
	}
	if (!span_ok(s)) {
		return false;
	}
	for (int i = 0; i < CAL_CALLS - 1; i++) {
		pair[i] = v[i] + v[i + 1];
	}
	sort_u32(pair, CAL_CALLS - 1);
	period = pair[(CAL_CALLS - 1) / 2] / 2u;
	sort_u32(v, CAL_CALLS);
	for (int i = 0; i < CAL_CALLS; i++) {
		irregular += distance(v[i], period) > to_cycles(TOL_NS);
	}
	printk("LCDIFV2-CAL calls=%u t_ns_min=%" PRId64 " t_ns_median=%" PRId64
	       " t_ns_max=%" PRId64 " irregular=%u tol_ns=%u\n",
	       CAL_CALLS, to_ns(v[0]), to_ns(period), to_ns(v[CAL_CALLS - 1]), irregular, TOL_NS);
	if (irregular > CAL_CALLS / 10) {
		printk("LCDIFV2-ERROR back-to-back calls do not return once per frame period\n");
		return false;
	}
	if (clean_cycles > period / 2) {
		printk("LCDIFV2-ERROR the D-cache clean takes more than half a period\n");
		return false;
	}
	return true;
}

/* ---- Trials ---- */

/* Back-to-back calls until the last interval is one period. The last return,
 * the anchor, then marks a blanking start, with the flag just cleared.
 *
 * lock_calls sets on which frame parity the trial falls. A retry therefore
 * makes LOCK_CALLS calls, an even number, and leaves that parity as it is. */
static bool find_anchor(uint32_t lock_calls, uint32_t *anchor)
{
	struct call c = {0};

	for (int try = 0; try < LOCK_TRIES; try++) {
		uint32_t prev = 0, n = try == 0 ? lock_calls : LOCK_CALLS;

		k_sem_give(&progress);
		for (uint32_t i = 0; i < n; i++) {
			prev = c.ret;
			if (!write_frame(&c)) {
				return false;
			}
		}
		if (distance(c.ret - prev, period) <= to_cycles(TOL_NS)) {
			*anchor = c.ret;
			return true;
		}
	}
	printk("LCDIFV2-ERROR %s: calls did not settle on the frame period\n", step);
	return false;
}

BUILD_ASSERT(LOCK_CALLS % 2 == 0, "a retry would change the frame parity of a trial");

struct point_sum {
	uint32_t at, off, vs_blank, ret_set, frame_set, cleared;
	struct range dur, phase, clear;
};

/* One measured call, entered `after` cycles after the anchor. at_ns names the
 * point in the log. */
static bool run_trial(const char *sweep, int64_t at_ns, uint32_t rep, uint32_t after,
		      struct point_sum *sum)
{
	struct span s = span_start();
	struct call c;
	uint32_t anchor;

	/* One more call in every second repeat: with the same number, a point
	 * whose repeats last an even number of frames would meet only one of two
	 * alternating kinds of frame. */
	if (!find_anchor(LOCK_CALLS + (rep & 1u), &anchor)) {
		return false;
	}
	while (cycles() - anchor < after) {
	}
	if (!write_frame(&c)) {
		return false;
	}

	/* Follow CTRLDESCL5 for two periods. set_last and clear_first enclose
	 * the moment SHADOW_LOAD_EN cleared. */
	uint32_t set_last = c.ret, clear_first = 0, l5_frame = 0;
	bool set_seen = (c.l5_ret & SHADOW_LOAD_EN) != 0, cleared = false, frame_read = false;

	for (;;) {
		uint32_t before = cycles();
		uint32_t v = read_l5();
		uint32_t now = cycles();

		if (!frame_read && before - c.ret >= period) {
			l5_frame = v;
			frame_read = true;
		}
		if (v & SHADOW_LOAD_EN) {
			if (!cleared) {
				set_last = before;
				set_seen = true;
			}
		} else if (set_seen && !cleared) {
			clear_first = now;
			cleared = true;
		}
		if (before - c.ret >= 2u * period) {
			break;
		}
	}
	if (!span_ok(s)) {
		return false;
	}

	/* The boundary nearest to the return, counted from the anchor. */
	uint32_t since = c.ret - anchor;
	uint32_t boundary = (since + period / 2u) / period;
	int32_t phase = (int32_t)(since - boundary * period);
	bool at = phase >= -to_cycles(TOL_NS) && phase <= to_cycles(TOL_NS);

	sum->at += at;
	sum->off += !at;
	sum->vs_blank += (c.int_before & LCDIFV2_INT_STATUS_VS_BLANK_MASK) != 0;
	sum->ret_set += (c.l5_ret & SHADOW_LOAD_EN) != 0;
	sum->frame_set += (l5_frame & SHADOW_LOAD_EN) != 0;
	sum->cleared += cleared;
	range_add(&sum->dur, to_ns(c.ret - c.entry));
	range_add(&sum->phase, to_ns(phase));
	if (cleared) {
		range_add(&sum->clear, to_ns(clear_first - c.ret));
	}

	if (IS_ENABLED(CONFIG_LCDIFV2_PROBE_PRINT_CALLS)) {
		printk("LCDIFV2-CALL sweep=%s at_ns=%" PRId64 " rep=%u buf=%c entry_cyc=%u ret_cyc=%u "
		       "entry_ns=%" PRId64 " dur_ns=%" PRId64 " boundary=%u phase_ns=%" PRId64
		       " pos=%s int_before=0x%08x l5_wait=",
		       sweep, at_ns, rep, c.buf ? 'b' : 'a', c.entry, c.ret, to_ns(c.entry - anchor),
		       to_ns(c.ret - c.entry), boundary, to_ns(phase), at ? "at" : "off",
		       c.int_before);
		if (c.l5_wait_valid) {
			printk("0x%08x", c.l5_wait);
		} else {
			printk("none");
		}
		printk(" l5_ret=0x%08x l5_frame=0x%08x", c.l5_ret, l5_frame);
		if (cleared) {
			printk(" set_last_ns=%" PRId64 " clear_first_ns=%" PRId64 "\n",
			       to_ns(set_last - c.ret), to_ns(clear_first - c.ret));
		} else {
			printk(" set_last_ns=%s clear_first_ns=none\n", set_seen ? "end" : "none");
		}
	}
	return true;
}

static bool run_point(const char *sweep, int64_t at_ns, uint32_t after, uint32_t reps)
{
	const struct range empty = {INT64_MAX, INT64_MIN};
	struct point_sum sum = {.dur = empty, .phase = empty, .clear = empty};

	for (uint32_t rep = 0; rep < reps; rep++) {
		if (!run_trial(sweep, at_ns, rep, after, &sum)) {
			printk("LCDIFV2-ERROR stopped at sweep=%s at_ns=%" PRId64 " rep=%u\n", sweep,
			       at_ns, rep);
			return false;
		}
	}
	printk("LCDIFV2-POINT sweep=%s at_ns=%" PRId64 " n=%u at=%u off=%u vs_blank_before=%u "
	       "sle_ret=%u sle_frame=%u sle_cleared=%u",
	       sweep, at_ns, reps, sum.at, sum.off, sum.vs_blank, sum.ret_set, sum.frame_set,
	       sum.cleared);
	range_print("dur_ns", &sum.dur);
	range_print("phase_ns", &sum.phase);
	range_print("clear_first_ns", &sum.clear);
	printk("\n");
	off_returns += sum.off;
	cases++;
	return true;
}

/* Case B: the entry 0 to 4 periods after a return. */
static bool delay_sweep(void)
{
	step = "delay sweep";
	for (size_t i = 0; i < DELAY_POINTS; i++) {
		uint32_t after = (uint32_t)((uint64_t)delay_eighths[i] * period / 8u);

		if (!run_point("delay", to_ns(after), after, CONFIG_LCDIFV2_PROBE_DELAY_REPEATS)) {
			return false;
		}
	}
	return true;
}

static int32_t phase_point_ns(size_t i)
{
	if (i < OUTER_HALF) {
		return CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS + outer_ns[i];
	}
	i -= OUTER_HALF;
	if (i < FINE_POINTS) {
		return CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS +
		       ((int32_t)i - CONFIG_LCDIFV2_PROBE_PHASE_STEPS) *
			       CONFIG_LCDIFV2_PROBE_PHASE_STEP_NS;
	}
	return CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS + outer_ns[i - FINE_POINTS + OUTER_HALF];
}

/* Case A: the entry early by the D-cache clean, so that the driver's interrupt
 * enable falls near the first blanking start after the anchor. */
static bool phase_sweep(void)
{
	step = "phase sweep";
	for (size_t i = 0; i < PHASE_POINTS; i++) {
		int32_t o = phase_point_ns(i);
		int64_t after = (int64_t)period - clean_cycles + to_cycles(o);

		if (after < 0) {
			printk("LCDIFV2-ERROR at_ns=%d lies before the anchor\n", o);
			return false;
		}
		if (!run_point("phase", o, (uint32_t)after, CONFIG_LCDIFV2_PROBE_PHASE_REPEATS)) {
			return false;
		}
	}
	return true;
}

static void draw_buffers(void)
{
	static const uint16_t quadrant[] = {0xF800u, 0x07E0u, 0x001Fu, 0xFFE0u};

	for (uint32_t y = 0; y < PANEL_H; y++) {
		for (uint32_t x = 0; x < PANEL_W; x++) {
			uint16_t px = quadrant[(y >= PANEL_H / 2) * 2 + (x >= PANEL_W / 2)];

			/* The same picture but for one block, to spare the eyes. */
			buf_a[y * PANEL_W + x] = px;
			buf_b[y * PANEL_W + x] = (x < 64 && y < 64) ? 0xFFFFu : px;
		}
	}
}

static void probe(void *p1, void *p2, void *p3)
{
	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);

	step = "calibration";
	draw_buffers();
	calibrate_clean();
	passed = calibrate_period() && delay_sweep() && phase_sweep();
	finished = true;
	k_sem_give(&progress);
}

/* ---- main: the header, then the watcher ---- */

static int done(bool ok)
{
	printk("LCDIFV2-DONE status=%s cases=%u errors=%d\n", ok ? "ok" : "fail", cases, !ok);
	return 0;
}

int main(void)
{
	struct display_capabilities caps;

	BUILD_ASSERT(CONFIG_MAIN_THREAD_PRIORITY < 5, "main must preempt the probe thread");

	wait_boot_delay();

	/* Core clock from the CCM; SystemCoreClock is stale on this part. */
	core_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	printk("LCDIFV2-PROBE v1 board=%s core_hz=%u panel=%ux%u period_ns_computed=%" PRIu64
	       " (devicetree clock, not measured) delay=%ux%u phase=%ux%u\n",
	       CONFIG_BOARD_TARGET, core_hz, PANEL_W, PANEL_H, PERIOD_NS(PIXEL_HZ),
	       (uint32_t)DELAY_POINTS, CONFIG_LCDIFV2_PROBE_DELAY_REPEATS, (uint32_t)PHASE_POINTS,
	       CONFIG_LCDIFV2_PROBE_PHASE_REPEATS);

	bool display_ok = device_is_ready(display), panel_ok = device_is_ready(panel);

	printk("LCDIFV2-INFO display=%s ready=%d panel=%s ready=%d fb_num=%d\n", display->name,
	       display_ok, panel->name, panel_ok, CONFIG_MCUX_LCDIFV2_FB_NUM);
	if (!display_ok || !panel_ok) {
		printk("LCDIFV2-ERROR a display device is not ready, nothing measured\n");
		return done(false);
	}
	display_get_capabilities(display, &caps);
	if (caps.current_pixel_format != PIXEL_FORMAT_RGB_565 || caps.x_resolution != PANEL_W ||
	    caps.y_resolution != PANEL_H) {
		printk("LCDIFV2-ERROR unexpected mode %ux%u format=0x%x\n", caps.x_resolution,
		       caps.y_resolution, caps.current_pixel_format);
		return done(false);
	}

	uint32_t pixel_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdifv2);

	if (core_hz == 0 || pixel_hz == 0) {
		printk("LCDIFV2-ERROR a clock root reads 0 Hz\n");
		return done(false);
	}
	printk("LCDIFV2-INFO lcdifv2_root_hz=%u period_ns_from_root=%" PRIu64
	       " (computed, not measured) htotal=%u vtotal=%u\n",
	       pixel_hz, PERIOD_NS(pixel_hz), HTOTAL, VTOTAL);
	printk("LCDIFV2-INFO dsi_dpi_root_hz=%u dsi_dpi_root_hz_before=%u\n",
	       CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif), dsi_root_hz_before);
	if (!dwt_init()) {
		return done(false);
	}
	printk("LCDIFV2-INFO buffers a=0x%08x b=0x%08x bytes=%u\n", (uint32_t)(uintptr_t)buf_a,
	       (uint32_t)(uintptr_t)buf_b, (uint32_t)sizeof(buf_a));
	/* With the one at=end, lets a host that timestamps the lines check the clock. */
	printk("LCDIFV2-INFO at=start uptime_ms=%" PRId64 "\n", k_uptime_get());

	k_thread_create(&background_thread, background_stack,
			K_THREAD_STACK_SIZEOF(background_stack), background, NULL, NULL, NULL,
			K_PRIO_PREEMPT(10), 0, K_NO_WAIT);
	k_thread_create(&probe_thread, probe_stack, K_THREAD_STACK_SIZEOF(probe_stack), probe, NULL,
			NULL, NULL, K_PRIO_PREEMPT(5), 0, K_NO_WAIT);

	/* The watcher. It preempts the probe thread, so it also catches a loop
	 * that never ends. */
	while (!finished) {
		if (k_sem_take(&progress, K_MSEC(STALL_MS)) != 0) {
			k_thread_abort(&probe_thread);
			printk("\nLCDIFV2-ERROR no progress for %u ms in step=%s, %s (calls=%u)\n",
			       STALL_MS, step,
			       in_call ? "display_write did not return" : "outside display_write",
			       calls);
			break;
		}
	}
	k_thread_abort(&background_thread);

	printk("LCDIFV2-INFO calls=%u off_returns=%u (off_returns=0 does not exclude case A)\n",
	       calls, off_returns);
	printk("LCDIFV2-INFO at=end uptime_ms=%" PRId64 "\n", k_uptime_get());
	return done(finished && passed);
}
