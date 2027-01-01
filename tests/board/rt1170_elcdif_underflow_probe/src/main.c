/*
 * Does display_write of Zephyr's eLCDIF driver return before the new frame is
 * latched, after a TX FIFO underflow, on the i.MX RT1170?
 *
 * Section 6 of docs/rt1170-elcdif-latch-source.md ("the page" below) finds a
 * path for it in the driver and lists what only a board can show. This app
 * records that evidence around calls of the unmodified upstream driver.
 * README.md gives the method, the line formats, every register written here and
 * how to read each outcome. The app prints no verdict.
 *
 * Portability and timing evidence only: never part of M1 to M3, and not the
 * M3-06 choice.
 */
#include <zephyr/kernel.h>
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/init.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <cmsis_core.h>
#include <fsl_cache.h>
#include <fsl_clock.h>
#include <fsl_elcdif.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#if !DT_HAS_CHOSEN(zephyr_display) || !DT_HAS_COMPAT_STATUS_OKAY(nxp_imx_elcdif)
#error "No eLCDIF display: build with --shield rk055hdmipi4ma0 (README.md)"
#endif

#define DISPLAY_NODE DT_CHOSEN(zephyr_display)
BUILD_ASSERT(DT_NODE_HAS_COMPAT(DISPLAY_NODE, nxp_imx_elcdif), "zephyr,display is not the eLCDIF");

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

/* CTRL1: flags and enables are separate bits (page 6.1). */
#define FD LCDIF_CTRL1_CUR_FRAME_DONE_IRQ_MASK
#define FD_EN LCDIF_CTRL1_CUR_FRAME_DONE_IRQ_EN_MASK
#define VS LCDIF_CTRL1_VSYNC_EDGE_IRQ_MASK
#define VS_EN LCDIF_CTRL1_VSYNC_EDGE_IRQ_EN_MASK
#define UF LCDIF_CTRL1_UNDERFLOW_IRQ_MASK
#define UF_EN LCDIF_CTRL1_UNDERFLOW_IRQ_EN_MASK

#define STALL_MS 2000 /* no progress for this long: the watcher ends the run */
#define SETTLE_CALLS 8
#define CLEAN_RUNS 9
#define CAL_CALLS 120
#define LOCK_STREAK 2 /* writes in step, one after the other, before a trial */
#define LOCK_TRIES 16
#define INJECT_POLL_US 100u

/* Entry after the anchor, in eighths of the frame period. The first two are
 * before the next frame-done event, so its flag cannot be waiting there. */
static const uint8_t delay_eighths[] = {2, 6, 10, 14, 18, 22, 28, 36};
#define DELAY_POINTS ARRAY_SIZE(delay_eighths)
#define FOLLOW_EIGHTHS 18
#define NATURAL_EIGHTHS 18
#define FOLLOW_CALLS 5 /* the write after the injection, and four more */

/* SDRAM (zephyr,sram), full-size: the driver scans them directly. Written
 * once, before the first display_write. */
static uint16_t buf_a[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint16_t buf_b[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint16_t *const bufs[] = {buf_a, buf_b};

/* One display_write. Times are CYCCNT values. */
struct call {
	uint32_t ctrl_in, cur_in, next_in; /* just before entry */
	uint32_t entry, ret;
	uint32_t cur_out, next_out, ctrl_out; /* just after return */
	uint8_t buf;
};

enum injection { INJ_RAN, INJ_NO_EFFECT, INJ_NOT_ARMED };
static const char *const injection_name[] = {"ran", "no_effect", "not_armed"};

struct inject_rec {
	enum injection result;
	uint32_t before, after; /* CTRL1 */
	uint32_t waited;        /* cycles from the store to the last read */
};

struct range {
	int64_t min, max;
};
#define EMPTY_RANGE {INT64_MAX, INT64_MIN}

static uint32_t core_hz;
static uint32_t period;       /* T: median interval of writes of one buffer, cycles */
static uint32_t latch_frames; /* periods per back-to-back write of the other buffer */
static uint32_t inject_count[ARRAY_SIZE(injection_name)]; /* of the current part */
static volatile uint32_t calls;
static uint8_t last_buf;
static unsigned int cases;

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

static inline uint32_t cycles(void)
{
	return DWT->CYCCNT;
}

/* Printed before the display drivers start: the DSI driver polls without a
 * time limit, so a hang there would otherwise be silent. */
static int boot_line(void)
{
	printk("ELCDIF-UF-BOOT v1 app=rt1170_elcdif_underflow_probe starting display drivers\n");
	return 0;
}
SYS_INIT(boot_line, POST_KERNEL, 0);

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
		printk("ELCDIF-UF-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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

	printk("ELCDIF-UF-INFO dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n", lsr,
	       unlocked ? 1 : 0, DWT->CTRL, b - a);
	if (b == a) {
		printk("ELCDIF-UF-ERROR DWT CYCCNT does not count\n");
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
	printk("ELCDIF-UF-ERROR %s: counted %u cycles in %u ms of uptime, DEMCR=0x%08x "
	       "CTRL=0x%08x, the cycle counter stopped, was changed or may have wrapped\n",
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

static uint32_t eighths(uint32_t n)
{
	return (uint32_t)((uint64_t)n * period / 8u);
}

/* Without sleeping. Returns at once if the time has passed. */
static void wait_until(uint32_t t)
{
	while ((int32_t)(cycles() - t) < 0) {
	}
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

static uint32_t address(uint8_t buf)
{
	return (uint32_t)(uintptr_t)bufs[buf];
}

static char letter(uint32_t addr)
{
	return addr == address(0) ? 'a' : addr == address(1) ? 'b' : '?';
}

/* CUR_BUF was the queued buffer just after the return. */
static bool latched(const struct call *c)
{
	return c->cur_out == address(c->buf);
}

/* Every display_write enables the underflow interrupt, and only the driver's
 * handler disables it, after an underflow flag (page 6.1). */
static bool underflow_seen(uint32_t ctrl1)
{
	return (ctrl1 & UF) != 0 || (ctrl1 & UF_EN) == 0;
}

/* Entries of the driver's handler with the underflow flag set, in part 5. */
static volatile uint32_t handler_underflows;

/* In the handler, after its register accesses (display_mcux_elcdif.c:418-457).
 * Only counts. */
static enum display_event_result count_underflow(const struct device *dev, uint32_t evt,
						 const struct display_event_data *data,
						 void *user_data)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(evt);
	ARG_UNUSED(data);
	ARG_UNUSED(user_data);

	handler_underflows++;
	return DISPLAY_EVENT_RESULT_CONTINUE;
}

static void print_bits(uint32_t v)
{
	printk(" fd=%d fd_en=%d vs=%d vs_en=%d uf=%d uf_en=%d", (v & FD) != 0, (v & FD_EN) != 0,
	       (v & VS) != 0, (v & VS_EN) != 0, (v & UF) != 0, (v & UF_EN) != 0);
}

/* The fields of one call that all parts print. */
static void print_call(const struct call *c)
{
	printk(" buf=%c dur_ns=%" PRId64 " cur_in=%c next_in=%c cur_out=%c next_out=%c "
	       "ctrl1_in=0x%08x ctrl1_out=0x%08x",
	       c->buf ? 'b' : 'a', to_ns(c->ret - c->entry), letter(c->cur_in), letter(c->next_in),
	       letter(c->cur_out), letter(c->next_out), c->ctrl_in, c->ctrl_out);
}

/* ---- The call and the injection ---- */

/* Lowest priority. Runs only while the probe thread is blocked. */
static void background(void *p1, void *p2, void *p3)
{
	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);

	for (;;) {
		(void)cycles();
	}
}

/* One full-screen write. Only reads registers of the controller itself. */
static bool write_buffer(uint8_t buf, struct call *c)
{
	static const struct display_buffer_descriptor desc = {
		.buf_size = sizeof(buf_a),
		.width = PANEL_W,
		.height = PANEL_H,
		.pitch = PANEL_W,
	};
	LCDIF_Type *base = LCDIF_REGS;

	k_sem_give(&progress);
	calls++;
	last_buf = buf;
	c->buf = buf;
	in_call = true;
	c->ctrl_in = base->CTRL1;
	c->cur_in = base->CUR_BUF;
	c->next_in = base->NEXT_BUF;
	c->entry = cycles();

	int rc = display_write(display, 0, 0, &desc, bufs[buf]);

	c->ret = cycles();
	c->cur_out = base->CUR_BUF;
	c->next_out = base->NEXT_BUF;
	c->ctrl_out = base->CTRL1;
	in_call = false;
	if (rc != 0) {
		printk("ELCDIF-UF-ERROR %s: display_write returned %d\n", step, rc);
		return false;
	}
	return true;
}

static bool write_other(struct call *c)
{
	return write_buffer(last_buf ^ 1u, c);
}

/* Page 6.3, design: set the underflow flag through the SET alias of CTRL1. The
 * handler ran if the underflow enable goes from set to clear. This store is the
 * only write the app itself makes to an eLCDIF register. */
static struct inject_rec inject(void)
{
	LCDIF_Type *base = LCDIF_REGS;
	uint32_t limit = (uint32_t)((uint64_t)core_hz * INJECT_POLL_US / 1000000u);
	struct inject_rec r = {.before = base->CTRL1};

	if (underflow_seen(r.before)) {
		/* A real one came first; the handler could not be observed. */
		r.after = r.before;
		r.result = INJ_NOT_ARMED;
	} else {
		uint32_t t = cycles();

		base->CTRL1_SET = LCDIF_CTRL1_SET_UNDERFLOW_IRQ_MASK;
		do {
			r.after = base->CTRL1;
			r.waited = cycles() - t;
		} while ((r.after & UF_EN) && r.waited < limit);
		r.result = (r.after & UF_EN) ? INJ_NO_EFFECT : INJ_RAN;
	}
	inject_count[r.result]++;
	return r;
}

static void print_injection(const struct inject_rec *r)
{
	printk(" inj=%s inj_before=0x%08x inj_after=0x%08x inj_ns=%" PRId64,
	       injection_name[r->result], r->before, r->after, to_ns(r->waited));
}

/* A result of its own: did the injection work at all in this part? */
static void print_injection_result(const char *part)
{
	uint32_t ran = inject_count[INJ_RAN], none = inject_count[INJ_NO_EFFECT];
	uint32_t not_armed = inject_count[INJ_NOT_ARMED];

	printk("ELCDIF-UF-INJECTION part=%s n=%u ran=%u no_effect=%u not_armed=%u: %s\n", part,
	       ran + none + not_armed, ran, none, not_armed,
	       ran + none == 0 ? "injection was never tried"
	       : ran == 0      ? "injection had no effect"
	       : none == 0     ? "the handler ran"
			       : "injection had no effect in some trials");
}

/* Writes the other buffer, back to back, until calls are in step again: each
 * returned with its own buffer in CUR_BUF, which was not there at entry, with
 * the frame-done interrupt off and no underflow seen. An old semaphore count is
 * used up on the way (page 6.2). The last return, the anchor, is then just
 * after a frame-done event. False: the run cannot go on. */
static bool lock(struct call *c, bool *locked)
{
	uint32_t streak = 0;

	for (int i = 0; i < LOCK_TRIES && streak < LOCK_STREAK; i++) {
		if (!write_other(c)) {
			return false;
		}
		bool in_step = latched(c) && c->cur_in != address(c->buf) &&
			       (c->ctrl_out & FD_EN) == 0 && !underflow_seen(c->ctrl_out);

		streak = in_step ? streak + 1 : 0;
	}
	*locked = streak >= LOCK_STREAK;
	return true;
}

/* ---- Calibration ---- */

/* The clean at the start of display_write (display_mcux_elcdif.c:152): the time
 * a call takes even if it does not wait. Same function, same buffers. */
static uint32_t calibrate_clean(void)
{
	uint32_t v[CLEAN_RUNS];

	for (size_t i = 0; i < CLEAN_RUNS; i++) {
		uint32_t t = cycles();

		DCACHE_CleanByRange(address(i & 1u), sizeof(buf_a));
		v[i] = cycles() - t;
	}
	sort_u32(v, CLEAN_RUNS);
	printk("ELCDIF-UF-CAL clean_ns_min=%" PRId64 " clean_ns_median=%" PRId64
	       " clean_ns_max=%" PRId64 "\n",
	       to_ns(v[0]), to_ns(v[CLEAN_RUNS / 2]), to_ns(v[CLEAN_RUNS - 1]));
	return v[CLEAN_RUNS / 2];
}

/* Intervals between the returns of back-to-back writes. Gives the median, and
 * how many were more than 1/64 away from it. */
static bool intervals(const char *kind, bool alternate, uint32_t *median, uint32_t *irregular)
{
	static uint32_t v[CAL_CALLS];
	struct call c;

	if (!write_other(&c)) {
		return false;
	}

	uint32_t prev = c.ret;
	struct span s = span_start();

	for (size_t i = 0; i < CAL_CALLS; i++) {
		if (!write_buffer(alternate ? last_buf ^ 1u : last_buf, &c)) {
			return false;
		}
		v[i] = c.ret - prev;
		prev = c.ret;
		if (i % 32 == 31) {
			if (!span_ok(s)) {
				return false;
			}
			s = span_start();
		}
	}
	sort_u32(v, CAL_CALLS);
	*median = v[CAL_CALLS / 2];
	*irregular = 0;
	for (size_t i = 0; i < CAL_CALLS; i++) {
		uint32_t d = v[i] > *median ? v[i] - *median : *median - v[i];

		*irregular += d > *median / 64u;
	}
	printk("ELCDIF-UF-CAL buffers=%s calls=%u ns_min=%" PRId64 " ns_median=%" PRId64
	       " ns_max=%" PRId64 " irregular=%u\n",
	       kind, CAL_CALLS, to_ns(v[0]), to_ns(*median), to_ns(v[CAL_CALLS - 1]), *irregular);
	return true;
}

static bool calibrate(void)
{
	struct call c;
	uint32_t latch, irregular, latch_irregular;

	step = "calibration";
	for (int i = 0; i < SETTLE_CALLS; i++) {
		if (!write_other(&c)) {
			return false;
		}
	}
	printk("ELCDIF-UF-INFO settled calls=%u ctrl1=0x%08x cur_buf=0x%08x next_buf=0x%08x\n",
	       SETTLE_CALLS, c.ctrl_out, c.cur_out, c.next_out);

	uint32_t clean = calibrate_clean();

	/* The same buffer: CUR_BUF already matches, so every frame-done event
	 * ends a call. The other buffer: the time a new address takes. */
	if (!intervals("same", false, &period, &irregular) ||
	    !intervals("other", true, &latch, &latch_irregular)) {
		return false;
	}
	latch_frames = period != 0 ? (latch + period / 2u) / period : 0;
	printk("ELCDIF-UF-CAL period_ns=%" PRId64 " latch_frames=%u\n", to_ns(period), latch_frames);
	if (irregular > CAL_CALLS / 10 || latch_frames == 0 || latch_frames > 4) {
		printk("ELCDIF-UF-ERROR back-to-back calls do not follow the frame period\n");
		return false;
	}
	if (clean >= period) {
		printk("ELCDIF-UF-ERROR the D-cache clean takes a frame period or more\n");
		return false;
	}
	return true;
}

/* ---- Part 1 ---- */

/* Page 6.3: does the frame-done flag set while its interrupt is off? */
static bool part_flag(void)
{
	uint32_t unlocked = 0, uf = 0, set = 0, clear = 0, enabled = 0;

	step = "part flag";
	for (uint32_t rep = 0; rep < CONFIG_ELCDIF_UF_FLAG_REPEATS; rep++) {
		struct span s = span_start();
		struct call c = {0};
		bool locked;

		if (!lock(&c, &locked)) {
			return false;
		}
		/* Half a period more, to read far from an event. */
		wait_until(c.ret + eighths(8u * CONFIG_ELCDIF_UF_FLAG_WAIT_FRAMES + 4u));

		uint32_t v = LCDIF_REGS->CTRL1; /* one read: flags and enables together */
		uint32_t waited = cycles() - c.ret;

		if (!span_ok(s)) {
			return false;
		}
		if (!locked) {
			unlocked++;
		} else if (underflow_seen(v)) {
			uf++;
		} else if (v & FD_EN) {
			enabled++;
		} else if (v & FD) {
			set++;
		} else {
			clear++;
		}
		printk("ELCDIF-UF-FLAG rep=%u locked=%d wait_ns=%" PRId64
		       " ctrl1_out=0x%08x ctrl1=0x%08x",
		       rep, locked, to_ns(waited), c.ctrl_out, v);
		print_bits(v);
		printk("\n");
		cases++;
	}
	printk("ELCDIF-UF-SUMMARY part=flag n=%u unlocked=%u uf_seen=%u fd_set_en_clear=%u "
	       "fd_clear_en_clear=%u fd_en_set=%u\n",
	       CONFIG_ELCDIF_UF_FLAG_REPEATS, unlocked, uf, set, clear, enabled);
	return true;
}

/* ---- Parts 2 and 3 ---- */

struct delay_sum {
	uint32_t n, unlocked, uf_seen, used, latched, not_latched, before_boundary;
	uint32_t fd1, fd1_not_latched, fd0, fd0_not_latched;
	struct range dur_latched, dur_not_latched;
};

/* From t to the next predicted frame-done event, counted from the anchor. */
static uint32_t to_boundary(uint32_t t, uint32_t anchor)
{
	return period - (t - anchor) % period;
}

/* One write of the other buffer, `q` eighths of a period after the anchor. The
 * injection, if any, comes one eighth earlier. */
static bool run_delay(bool injected, uint32_t q, uint32_t rep, struct delay_sum *sum)
{
	struct span s = span_start();
	struct inject_rec inj = {0};
	struct call a = {0}, c;
	bool locked;

	if (!lock(&a, &locked)) {
		return false;
	}
	if (injected) {
		wait_until(a.ret + eighths(q - 1u));
		inj = inject();
	}
	wait_until(a.ret + eighths(q));
	if (!write_other(&c) || !span_ok(s)) {
		return false;
	}

	uint32_t dur = c.ret - c.entry, left = to_boundary(c.entry, a.ret);
	bool uf = underflow_seen(c.ctrl_in);
	/* What the driver would find: the flag as it was at the injection, or
	 * at the entry. */
	bool fd = ((injected ? inj.before : c.ctrl_in) & FD) != 0;

	sum->n++;
	sum->unlocked += !locked;
	sum->uf_seen += !injected && uf;
	if (locked && (injected ? inj.result == INJ_RAN : !uf)) {
		bool ok = latched(&c);

		sum->used++;
		sum->latched += ok;
		sum->not_latched += !ok;
		sum->before_boundary += (uint64_t)dur + period / 16u < left;
		sum->fd1 += fd;
		sum->fd1_not_latched += fd && !ok;
		sum->fd0 += !fd;
		sum->fd0_not_latched += !fd && !ok;
		range_add(ok ? &sum->dur_latched : &sum->dur_not_latched, to_ns(dur));
	}

	printk("ELCDIF-UF-DELAY part=%s delay8=%u rep=%u locked=%d entry_ns=%" PRId64
	       " to_boundary_ns=%" PRId64,
	       injected ? "injected" : "control", q, rep, locked, to_ns(c.entry - a.ret),
	       to_ns(left));
	print_call(&c);
	if (injected) {
		print_injection(&inj);
	} else {
		printk(" uf_seen=%d", uf);
	}
	printk("\n");
	cases++;
	return true;
}

static bool part_delay(bool injected)
{
	const char *part = injected ? "injected" : "control";
	struct delay_sum sum = {.dur_latched = EMPTY_RANGE, .dur_not_latched = EMPTY_RANGE};

	step = injected ? "part injected" : "part control";
	memset(inject_count, 0, sizeof(inject_count));
	for (uint32_t rep = 0; rep < CONFIG_ELCDIF_UF_DELAY_REPEATS; rep++) {
		for (size_t i = 0; i < DELAY_POINTS; i++) {
			if (!run_delay(injected, delay_eighths[i], rep, &sum)) {
				return false;
			}
		}
	}
	if (injected) {
		print_injection_result(part);
	}
	printk("ELCDIF-UF-SUMMARY part=%s n=%u unlocked=%u uf_seen=", part, sum.n, sum.unlocked);
	if (injected) {
		printk("na");
	} else {
		printk("%u", sum.uf_seen);
	}
	printk(" used=%u latched=%u not_latched=%u before_boundary=%u fd1=%u fd1_not_latched=%u "
	       "fd0=%u fd0_not_latched=%u",
	       sum.used, sum.latched, sum.not_latched, sum.before_boundary, sum.fd1,
	       sum.fd1_not_latched, sum.fd0, sum.fd0_not_latched);
	range_print("latched_dur_ns", &sum.dur_latched);
	range_print("not_latched_dur_ns", &sum.dur_not_latched);
	printk("\n");
	return true;
}

/* ---- Part 4 ---- */

/* Page 6.2, "What the next write does". One injection, then FOLLOW_CALLS writes.
 * long: entries latch_frames + 1 periods apart, so that the write before has
 * been latched. short: an eighth of a period after the return before. */
static bool run_follow(bool long_gap, uint32_t rep, uint32_t *early, uint32_t *by_seq)
{
	const char *gap = long_gap ? "long" : "short";
	struct span s = span_start();
	struct call a = {0}, c[FOLLOW_CALLS];
	struct inject_rec inj;
	bool locked;

	if (!lock(&a, &locked)) {
		return false;
	}

	uint32_t at = a.ret + eighths(FOLLOW_EIGHTHS);

	wait_until(at - eighths(1));
	inj = inject();
	for (size_t i = 0; i < FOLLOW_CALLS; i++) {
		if (i > 0) {
			at = long_gap ? at + (latch_frames + 1u) * period
				      : c[i - 1].ret + eighths(1);
		}
		wait_until(at);
		if (!write_other(&c[i])) {
			return false;
		}
	}
	if (!span_ok(s)) {
		return false;
	}

	/* Sums over the sequences that start with a return before the latch. */
	bool counted = locked && inj.result == INJ_RAN && !latched(&c[0]);

	*early += counted;
	for (size_t i = 0; i < FOLLOW_CALLS; i++) {
		by_seq[i] += counted && !latched(&c[i]);
		k_sem_give(&progress);
		printk("ELCDIF-UF-FOLLOW gap=%s rep=%u seq=%u locked=%d gap_ns=%" PRId64
		       " to_boundary_ns=%" PRId64,
		       gap, rep, (uint32_t)i, locked,
		       to_ns(c[i].entry - (i > 0 ? c[i - 1].ret : a.ret)),
		       to_ns(to_boundary(c[i].entry, a.ret)));
		print_call(&c[i]);
		if (i == 0) {
			print_injection(&inj);
		}
		printk("\n");
	}
	cases++;
	return true;
}

static bool part_follow(void)
{
	static const char *const names[] = {"follow-long", "follow-short"};

	for (int g = 0; g < 2; g++) {
		uint32_t early = 0, by_seq[FOLLOW_CALLS] = {0};

		step = g == 0 ? "part follow, long gap" : "part follow, short gap";
		memset(inject_count, 0, sizeof(inject_count));
		for (uint32_t rep = 0; rep < CONFIG_ELCDIF_UF_FOLLOW_REPEATS; rep++) {
			if (!run_follow(g == 0, rep, &early, by_seq)) {
				return false;
			}
		}
		print_injection_result(names[g]);
		printk("ELCDIF-UF-SUMMARY part=%s n=%u first_not_latched=%u not_latched_by_seq=",
		       names[g], CONFIG_ELCDIF_UF_FOLLOW_REPEATS, early);
		for (size_t i = 0; i < FOLLOW_CALLS; i++) {
			printk("%s%u", i > 0 ? "," : "", by_seq[i]);
		}
		printk("\n");
	}
	return true;
}

/* ---- Part 5 ---- */

/* Real underflows. Each write is followed by 2 1/4 periods of waiting, so that
 * most of the wait comes after a frame-done event, as the page's path needs. An
 * underflow leaves its trace in CTRL1 until the next write enables the interrupt
 * again, which it does after its clean: one during the clean leaves none. The
 * driver's event callback counts those too. It is registered for this part only,
 * so that the handler is the same as without it in all the others. Lines are
 * printed after the last write, so that there is no gap in which one could be
 * missed. */
static bool part_natural(void)
{
	static struct {
		struct call c;
		uint32_t after; /* CTRL1 at the end of the wait */
		/* handler_underflows at the return and at the end of the wait */
		uint32_t cb_ret, cb_after;
	} rec[CONFIG_ELCDIF_UF_NATURAL_WRITES];
	uint32_t in_call_n = 0, in_wait_n = 0, any = 0, not_latched = 0;
	uint32_t cb_writes = 0, cb_call_n = 0, cb_wait_n = 0;
	struct range dur = EMPTY_RANGE;
	struct call a = {0};
	uint32_t handle, cb_before;
	bool locked;
	int64_t ms;
	int rc;

	step = "part natural";
	rc = display_register_event_cb(display, count_underflow, NULL, DISPLAY_EVENT_FIFO_UNDERFLOW,
				       true, &handle);
	if (rc != 0) {
		printk("ELCDIF-UF-ERROR %s: display_register_event_cb returned %d\n", step, rc);
		return false;
	}
	if (!lock(&a, &locked)) {
		return false;
	}
	cb_before = handler_underflows;
	ms = k_uptime_get();
	for (uint32_t i = 0; i < ARRAY_SIZE(rec); i++) {
		struct span s = span_start();

		if (!write_other(&rec[i].c)) {
			return false;
		}
		rec[i].cb_ret = handler_underflows;
		wait_until(rec[i].c.ret + eighths(NATURAL_EIGHTHS));
		rec[i].after = LCDIF_REGS->CTRL1;
		rec[i].cb_after = handler_underflows;
		if (!span_ok(s)) {
			return false;
		}
	}
	ms = k_uptime_get() - ms;
	rc = display_unregister_event_cb(display, handle);
	if (rc != 0) {
		printk("ELCDIF-UF-ERROR %s: display_unregister_event_cb returned %d\n", step, rc);
		return false;
	}

	for (uint32_t i = 0; i < ARRAY_SIZE(rec); i++) {
		const struct call *c = &rec[i].c;
		uint32_t in = c->ctrl_in, out = c->ctrl_out, after = rec[i].after;
		/* A flag left from the wait before ends the call with the
		 * enable clear; it was counted there. */
		bool in_call_uf = underflow_seen(out) && !(in & UF);
		bool in_wait_uf = underflow_seen(out) ? (after & UF) && !(out & UF)
						      : underflow_seen(after);
		/* From the end of the wait before, so that none is left out. */
		uint32_t cb_call = rec[i].cb_ret - cb_before;
		uint32_t cb_wait = rec[i].cb_after - rec[i].cb_ret;

		cb_before = rec[i].cb_after;
		cb_call_n += cb_call;
		cb_wait_n += cb_wait;
		cb_writes += cb_call + cb_wait > 0;
		in_call_n += in_call_uf;
		in_wait_n += in_wait_uf;
		any += in_call_uf || in_wait_uf;
		not_latched += !latched(c);
		range_add(&dur, to_ns(c->ret - c->entry));
		k_sem_give(&progress);
		printk("ELCDIF-UF-NATURAL n=%u", i);
		print_call(c);
		printk(" ctrl1_after=0x%08x uf_call=%d uf_wait=%d cb_call=%u cb_wait=%u\n", after,
		       in_call_uf, in_wait_uf, cb_call, cb_wait);
		cases++;
	}
	printk("ELCDIF-UF-SUMMARY part=natural n=%u locked=%d ms=%" PRId64
	       " underflow_writes=%u uf_call=%u uf_wait=%u not_latched=%u",
	       (uint32_t)ARRAY_SIZE(rec), locked, ms, any, in_call_n, in_wait_n, not_latched);
	range_print("dur_ns", &dur);
	printk(" cb_writes=%u cb_call=%u cb_wait=%u\n", cb_writes, cb_call_n, cb_wait_n);
	return true;
}

/* ---- The probe thread, then main: the header and the watcher ---- */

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

	draw_buffers();
	/* The natural part before the first injection, so that no flag set by
	 * the app can be counted in it. */
	passed = calibrate() && part_flag() && part_delay(false) && part_natural() &&
		 part_delay(true) && part_follow();
	finished = true;
	k_sem_give(&progress);
}

static int done(bool ok)
{
	printk("ELCDIF-UF-DONE status=%s cases=%u errors=%d\n", ok ? "ok" : "fail", cases, !ok);
	return 0;
}

int main(void)
{
	struct display_capabilities caps;

	BUILD_ASSERT(CONFIG_MAIN_THREAD_PRIORITY < 5, "main must preempt the probe thread");

	wait_boot_delay();

	printk("ELCDIF-UF-PROBE v1 board=%s panel=%s output=%ux%u fb_num=%d flag=%ux%u_frames "
	       "delay=%ux%u follow=2x%ux%u natural=%u\n",
	       CONFIG_BOARD_TARGET, DT_PROP_BY_IDX(PANEL_NODE, compatible, 0), PANEL_W, PANEL_H,
	       CONFIG_MCUX_ELCDIF_FB_NUM, CONFIG_ELCDIF_UF_FLAG_REPEATS,
	       CONFIG_ELCDIF_UF_FLAG_WAIT_FRAMES, (uint32_t)DELAY_POINTS,
	       CONFIG_ELCDIF_UF_DELAY_REPEATS, CONFIG_ELCDIF_UF_FOLLOW_REPEATS, FOLLOW_CALLS,
	       CONFIG_ELCDIF_UF_NATURAL_WRITES);

	bool display_ok = device_is_ready(display), panel_ok = device_is_ready(panel);

	printk("ELCDIF-UF-INFO display=%s ready=%d panel=%s ready=%d\n", display->name, display_ok,
	       panel->name, panel_ok);
	if (!display_ok || !panel_ok) {
		printk("ELCDIF-UF-ERROR a display device is not ready, nothing measured\n");
		return done(false);
	}
	display_get_capabilities(display, &caps);
	if (caps.current_pixel_format != PIXEL_FORMAT_RGB_565 || caps.x_resolution != PANEL_W ||
	    caps.y_resolution != PANEL_H) {
		printk("ELCDIF-UF-ERROR unexpected mode %ux%u format=0x%x\n", caps.x_resolution,
		       caps.y_resolution, caps.current_pixel_format);
		return done(false);
	}

	/* Core clock from the CCM; SystemCoreClock is stale on this part. */
	uint32_t pixel_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif);

	core_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	if (core_hz == 0 || pixel_hz == 0) {
		printk("ELCDIF-UF-ERROR a clock root reads 0 Hz\n");
		return done(false);
	}
	printk("ELCDIF-UF-INFO core_hz=%u lcdif_root_hz=%u period_ns_from_root=%" PRIu64
	       " (computed, not measured)\n",
	       core_hz, pixel_hz, (uint64_t)HTOTAL * VTOTAL * 1000000000ull / pixel_hz);
	if (!dwt_init()) {
		return done(false);
	}
	printk("ELCDIF-UF-INFO buffers a=0x%08x b=0x%08x bytes=%u\n", address(0), address(1),
	       (uint32_t)sizeof(buf_a));

	int rc = display_blanking_off(display);

	if (rc != 0) {
		printk("ELCDIF-UF-INFO display_blanking_off returned %d\n", rc);
	}
	/* With the one at=end, lets a host that timestamps the lines check the clock. */
	printk("ELCDIF-UF-INFO at=start uptime_ms=%" PRId64 "\n", k_uptime_get());

	k_thread_create(&background_thread, background_stack,
			K_THREAD_STACK_SIZEOF(background_stack), background, NULL, NULL, NULL,
			K_PRIO_PREEMPT(10), 0, K_NO_WAIT);
	k_thread_create(&probe_thread, probe_stack, K_THREAD_STACK_SIZEOF(probe_stack), probe, NULL,
			NULL, NULL, K_PRIO_PREEMPT(5), 0, K_NO_WAIT);

	/* The watcher. It preempts the probe thread, so it also catches a loop
	 * that never ends. */
	while (!finished) {
		if (k_sem_take(&progress, K_MSEC(STALL_MS)) != 0) {
			LCDIF_Type *base = LCDIF_REGS;

			k_thread_abort(&probe_thread);
			printk("\nELCDIF-UF-ERROR no progress for %u ms in step=%s, %s (calls=%u "
			       "buf=%c ctrl1=0x%08x cur_buf=0x%08x next_buf=0x%08x)\n",
			       STALL_MS, step,
			       in_call ? "display_write did not return" : "outside display_write",
			       calls, last_buf ? 'b' : 'a', base->CTRL1, base->CUR_BUF,
			       base->NEXT_BUF);
			break;
		}
	}
	k_thread_abort(&background_thread);

	printk("ELCDIF-UF-INFO at=end uptime_ms=%" PRId64 " calls=%u\n", k_uptime_get(), calls);
	return done(finished && passed);
}
