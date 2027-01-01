/*
 * When does the eLCDIF of the i.MX RT1170 take a new frame buffer address?
 *
 * Implements the measurement designed in section 5 of
 * docs/rt1170-elcdif-latch-source.md ("the page" below): with two different
 * buffers A and B, store B's address in NEXT_BUF at a chosen time around a
 * frame boundary and tell from the CRC of the frames sent whether B was taken
 * at that boundary or one frame later. README.md maps every step of the page
 * to this file and gives the line formats and the limits.
 *
 * Portability and timing evidence only: never part of M1 to M3, and not the
 * M3-06 choice.
 */
#include <zephyr/kernel.h>
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/init.h>
#include <zephyr/irq.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <cmsis_core.h>
#include <fsl_clock.h>
#include <fsl_elcdif.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#if !DT_HAS_CHOSEN(zephyr_display) || !DT_HAS_COMPAT_STATUS_OKAY(nxp_imx_elcdif)
#error "No eLCDIF display: build with --shield rk055hdmipi4ma0 or rk055hdmipi4m (README.md)"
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
#define VTOTAL                                                                                     \
	(PANEL_H + DT_PROP(TIMING_NODE, vsync_len) + DT_PROP(TIMING_NODE, vfront_porch) +          \
	 DT_PROP(TIMING_NODE, vback_porch))

#define LCDIF_BASE_PTR ((LCDIF_Type *)DT_REG_ADDR(DISPLAY_NODE))
#define LCDIF_IRQ DT_IRQN(DISPLAY_NODE)
#define IRQ_SOURCES (kELCDIF_CurFrameDoneInterruptEnable | kELCDIF_VsyncEdgeInterruptEnable)

#define CAL_FRAMES 600     /* page 5.3 step 1 */
#define CRC_FRAMES 100     /* page 5.3 step 3 */
#define LATENCY_FRAMES 100 /* page 5.2 */
#define GUARD_FRAMES 100   /* frames per counter check, far below the wrap of CYCCNT */
#define STALL_MS 1000u     /* no frame for this long: give up */
#define SETUP_WAIT_MS 100u /* page 6.3: about 6 frames without a display_write */

/* Page 5.5, in lines relative to F1. The first one is the control. */
static const int16_t coarse_lines[] = {-656, -256, -64, -32, -16, -8, -4, -2, -1,
				       0,    1,    2,   4,   8,   14, 15, 16, 17,
				       18,   24,   30,  31,  32,  33, 40, 64};
#define COARSE_OFFSETS ARRAY_SIZE(coarse_lines)
#define FINE_OFFSETS 9
#define COARSE_REPEATS CONFIG_LATCH_PROBE_COARSE_REPEATS
#define FINE_REPEATS CONFIG_LATCH_PROBE_FINE_REPEATS
/* Offsets are kept in 1/8 line, the step of pass 2 between adjacent lines. */
#define O_UNIT 8

/* A trial lasts 6 frames whatever its class (run_trial), so without more every
 * offset would meet the same one of two alternating deadlines in every repeat.
 * In each round over the offsets EXTRA_FRAMES trials, picked with SEQ_SEED,
 * therefore start one frame later. The pick is the same in every round of a
 * pass: then an offset comes again after exactly one round, and because a round
 * is a prime number of frames it meets the frames of any shorter period in
 * turn, as often each (README.md, "Which frames a trial meets"). A new pick per
 * round would spoil that. */
#define TRIAL_FRAMES 6u
#define EXTRA_FRAMES 7u
#define SEQ_SEED     1u
#define ROUND_FRAMES(n_off) (TRIAL_FRAMES * (n_off) + EXTRA_FRAMES)
BUILD_ASSERT(ROUND_FRAMES(COARSE_OFFSETS) == 163 && ROUND_FRAMES(FINE_OFFSETS) == 61,
	     "Choose EXTRA_FRAMES again: both rounds must be a prime number of frames");

/* SDRAM (zephyr,sram), full-size: the driver scans them directly and cleans
 * them from the D-cache. Written once, before the first display_write. */
static uint16_t buf_a[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint16_t buf_b[PANEL_W * PANEL_H] __noinit __aligned(64);
#define ADDR_A ((uint32_t)(uintptr_t)buf_a)
#define ADDR_B ((uint32_t)(uintptr_t)buf_b)

/* What the frame-done callback records. crc belongs to the frame that just
 * ended; vsync_after is filled in by the vsync callback that follows. */
struct frame_rec {
	uint32_t t; /* CYCCNT, read first thing in the callback */
	uint32_t cur_buf;
	uint32_t next_buf;
	uint32_t crc;
	uint32_t vsync_after; /* cycles from t to the vsync callback; 0: none */
};

/* Frame n is in ring[n % RING] and valid while frame_count > n. */
#define RING 16u
static volatile struct frame_rec ring[RING];
static volatile uint32_t frame_count;
static volatile uint32_t underflow_events;

enum trial_class { CLASS_NEXT, CLASS_LATER, CLASS_NEVER, CLASS_MIXED, CLASS_BAD };
static const char *const class_name[] = {"next", "later", "never", "mixed", "bad"};

/* All times in cycles relative to F1. */
struct trial {
	int32_t w;       /* CYCCNT just before the store */
	int32_t cur_lo;  /* last read of CUR_BUF that gave A, or w */
	int32_t cur_hi;  /* first read that gave B, if cur_seen */
	uint8_t cur_seen;
	uint8_t class;
	uint32_t f1; /* number of the frame that ended at F1 */
	char crc[4]; /* at F1, F2, F3: 'A', 'B' or '?' */
	char cur[4];
};

struct offset_sum {
	int32_t o; /* 1/8 lines */
	uint32_t count[ARRAY_SIZE(class_name)];
	uint32_t parity[2][ARRAY_SIZE(class_name)]; /* the same for even and odd f1 */
	uint32_t disagree;
	uint32_t cur_f1_b;
	int32_t w_min, w_max;
};

#define MAX_TRIALS                                                                                 \
	MAX(COARSE_OFFSETS * COARSE_REPEATS, FINE_OFFSETS * FINE_REPEATS)
static struct trial trials[MAX_TRIALS];
static struct offset_sum sums[MAX(COARSE_OFFSETS, FINE_OFFSETS)];
/* '1': the trial of this offset starts one frame later. A string, to print. */
static char extra[MAX(COARSE_OFFSETS, FINE_OFFSETS) + 1];

static uint32_t core_hz;
static uint32_t period;      /* T: median interval, cycles */
static uint64_t span_cycles; /* of CAL_FRAMES frames, for the mean interval */
static uint32_t crc_a, crc_b;
static uint32_t store_max; /* longest CYCCNT difference around the store */
static unsigned int errors;
static uint32_t intervals[CAL_FRAMES];
static uint32_t vsync_after[CAL_FRAMES];

static const struct device *const display = DEVICE_DT_GET(DISPLAY_NODE);
static const struct device *const panel = DEVICE_DT_GET(PANEL_NODE);

static K_THREAD_STACK_DEFINE(setup_stack, 2048);
static struct k_thread setup_thread;
static volatile int setup_error;
static const uint16_t *const setup_order[] = {buf_a, buf_b, buf_a};
static uint32_t setup_cycles[ARRAY_SIZE(setup_order)]; /* of each display_write */
static volatile uint32_t setup_returned;               /* how many have returned */

static inline uint32_t cycles(void)
{
	return DWT->CYCCNT;
}

/* Printed before the display drivers start: the DSI driver polls without a
 * time limit, so a hang there would otherwise be silent. */
static int boot_line(void)
{
	printk("LATCH-BOOT app=rt1170_latch_probe starting display drivers\n");
	return 0;
}
SYS_INIT(boot_line, POST_KERNEL, 0);

/* ---- Counter guard, as tests/board/rt1170_blend_bench/src/main.c ---- */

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
		printk("LATCH-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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

	printk("LATCH-INFO dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n", lsr,
	       unlocked ? 1 : 0, DWT->CTRL, b - a);
	if (b == a) {
		printk("LATCH-ERROR DWT CYCCNT does not count\n");
		return false;
	}
	return true;
}

/* Longest span accepted: CYCCNT is 32 bits, about 4.3 s at 996 MHz. */
#define SPAN_MAX_MS 4000u
/* Allowed difference between CYCCNT and the uptime over one span: both uptime
 * reads round down to a whole ms, and there is code between the reads. */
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

/* Checks the span against the uptime (SysTick, the same processor clock) and
 * that the counter is still enabled: a debugger that disconnects can clear
 * DEMCR.TRCENA at any time. */
static bool span_ok(const char *what, struct span s)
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
	printk("LATCH-ERROR %s: counted %u cycles in %u ms of uptime, DEMCR=0x%08x CTRL=0x%08x, "
	       "the cycle counter stopped, was changed or may have wrapped\n",
	       what, n, ms, demcr, ctrl);
	return false;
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

/* ---- Frame events ---- */

/* Runs in the eLCDIF interrupt (display_mcux_elcdif.c:435-454). The driver's
 * handler has just turned the interrupt off, so it is turned on again here
 * (page 5.1). The underflow interrupt is not: its flag is still reported. */
static enum display_event_result on_event(const struct device *dev, uint32_t evt,
					  const struct display_event_data *data, void *user_data)
{
	uint32_t now = cycles();
	LCDIF_Type *base = LCDIF_BASE_PTR;
	uint32_t n = frame_count;

	ARG_UNUSED(dev);
	ARG_UNUSED(data);
	ARG_UNUSED(user_data);

	if (evt == DISPLAY_EVENT_FRAME_DONE) {
		volatile struct frame_rec *r = &ring[n % RING];

		r->t = now;
		r->cur_buf = base->CUR_BUF;
		r->next_buf = base->NEXT_BUF;
		r->crc = ELCDIF_GetCrcValue(base);
		r->vsync_after = 0;
		frame_count = n + 1;
		ELCDIF_EnableInterrupts(base, IRQ_SOURCES);
	} else if (evt == DISPLAY_EVENT_VSYNC) {
		if (n > 0) {
			ring[(n - 1) % RING].vsync_after = now - ring[(n - 1) % RING].t;
		}
		ELCDIF_EnableInterrupts(base, IRQ_SOURCES);
	} else if (evt == DISPLAY_EVENT_FIFO_UNDERFLOW) {
		underflow_events++;
	}
	return DISPLAY_EVENT_RESULT_CONTINUE;
}

static struct frame_rec frame(uint32_t n)
{
	volatile struct frame_rec *r = &ring[n % RING];

	return (struct frame_rec){r->t, r->cur_buf, r->next_buf, r->crc, r->vsync_after};
}

/* Waits for frame n without sleeping: the idle thread's WFI could stop CYCCNT. */
static bool wait_frame(uint32_t n)
{
	uint32_t ms = k_uptime_get_32();
	uint32_t seen = frame_count;

	while ((int32_t)(frame_count - n) <= 0) {
		if (frame_count != seen) {
			seen = frame_count;
			ms = k_uptime_get_32();
		} else if (k_uptime_get_32() - ms > STALL_MS) {
			printk("LATCH-ERROR no frame-done event for %u ms (frames=%u)\n", STALL_MS,
			       seen);
			return false;
		}
	}
	return true;
}

/* Waits for `n` frame-done events from now on. */
static bool wait_frames(uint32_t n)
{
	return wait_frame(frame_count + n - 1);
}

/* ---- Small helpers ---- */

static int64_t to_ns(int64_t c)
{
	int64_t half = c < 0 ? -(int64_t)(core_hz / 2u) : (int64_t)(core_hz / 2u);

	return (c * 1000000000ll + half) / (int64_t)core_hz;
}

static void sort_i32(int32_t *v, size_t n)
{
	for (size_t i = 1; i < n; i++) {
		int32_t x = v[i];
		size_t j = i;

		while (j > 0 && v[j - 1] > x) {
			v[j] = v[j - 1];
			j--;
		}
		v[j] = x;
	}
}

/* Sorts intervals, all far below 2^31 cycles (2.1 s). */
static void sort_u32(uint32_t *v, size_t n)
{
	sort_i32((int32_t *)v, n);
}

/* An offset in 1/8 lines as a decimal number of lines. */
static const char *lines_str(int32_t o)
{
	static char s[16];
	uint32_t m = o < 0 ? -o : o;

	snprintk(s, sizeof(s), "%s%u.%03u", o < 0 ? "-" : "", m / O_UNIT,
		 m % O_UNIT * (1000u / O_UNIT));
	return s;
}

static char addr_letter(uint32_t v)
{
	return v == ADDR_A ? 'A' : v == ADDR_B ? 'B' : '?';
}

static char crc_letter(uint32_t v)
{
	return v == crc_a ? 'A' : v == crc_b ? 'B' : '?';
}

static int done(const char *status)
{
	printk("LATCH-DONE status=%s\n", status);
	return 0;
}

/* ---- Set-up, page 5.1 ---- */

/* A: red, green / blue, yellow quadrants. B: A inverted, so that every pixel
 * and every line of the two buffers differs. */
static void draw_buffers(void)
{
	static const uint16_t quadrant[] = {0xF800u, 0x07E0u, 0x001Fu, 0xFFE0u};

	for (uint32_t y = 0; y < PANEL_H; y++) {
		for (uint32_t x = 0; x < PANEL_W; x++) {
			uint16_t px = quadrant[(y >= PANEL_H / 2) * 2 + (x >= PANEL_W / 2)];

			buf_a[y * PANEL_W + x] = px;
			buf_b[y * PANEL_W + x] = (uint16_t)~px;
		}
	}
}

/* In its own thread, because display_write waits without a time limit. */
static void setup_writes(void *p1, void *p2, void *p3)
{
	const struct display_buffer_descriptor desc = {
		.buf_size = sizeof(buf_a),
		.width = PANEL_W,
		.height = PANEL_H,
		.pitch = PANEL_W,
	};

	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);

	for (size_t i = 0; i < ARRAY_SIZE(setup_order) && setup_error == 0; i++) {
		uint32_t t = cycles();

		setup_error = display_write(display, 0, 0, &desc, setup_order[i]);
		setup_cycles[i] = cycles() - t;
		setup_returned = i + 1;
	}
}

/* Joins the set-up thread without sleeping: while display_write is blocked the
 * idle thread's WFI could stop CYCCNT and make the call look short. This thread
 * polls below the set-up thread's priority instead, so it never delays it. */
static int join_setup(void)
{
	k_tid_t self = k_current_get();
	int prio = k_thread_priority_get(self);
	uint32_t ms = k_uptime_get_32();
	int rc;

	k_thread_priority_set(self, K_PRIO_PREEMPT(2));
	do {
		rc = k_thread_join(&setup_thread, K_NO_WAIT);
	} while (rc != 0 && k_uptime_get_32() - ms <= 3 * STALL_MS);
	k_thread_priority_set(self, prio);
	return rc;
}

/* Page 6.3: does the frame-done flag set while its interrupt is off? Only reads
 * CTRL1 (flags are cleared through CTRL1_CLR), so what the driver relies on is
 * untouched. Flags left pending are what start_display's step 4 discards. */
static void print_setup_flags(void)
{
	k_busy_wait(SETUP_WAIT_MS * 1000u);

	uint32_t v = LCDIF_BASE_PTR->CTRL1; /* one read: flags and enables together */

	printk("LATCH-SETUP flags wait_ms=%u ctrl1=0x%08x frame_done=%d frame_done_en=%d vsync=%d "
	       "vsync_en=%d underflow=%d underflow_en=%d\n",
	       SETUP_WAIT_MS, v, (v & kELCDIF_CurFrameDone) != 0,
	       (v & kELCDIF_CurFrameDoneInterruptEnable) != 0, (v & kELCDIF_VsyncEdge) != 0,
	       (v & kELCDIF_VsyncEdgeInterruptEnable) != 0, (v & kELCDIF_TxFifoUnderflow) != 0,
	       (v & kELCDIF_TxFifoUnderflowInterruptEnable) != 0);
}

static bool start_display(void)
{
	uint32_t handle;
	int rc = display_blanking_off(display);

	if (rc != 0) {
		printk("LATCH-INFO display_blanking_off returned %d\n", rc);
	}

	/* 1. The three writes, with no callback registered. */
	draw_buffers();
	k_thread_create(&setup_thread, setup_stack, K_THREAD_STACK_SIZEOF(setup_stack),
			setup_writes, NULL, NULL, NULL, K_PRIO_PREEMPT(1), 0, K_NO_WAIT);
	rc = join_setup();
	for (uint32_t i = 0; i < setup_returned; i++) {
		printk("LATCH-SETUP write=%u buf=%c ns=%" PRId64 "\n", i + 1,
		       setup_order[i] == buf_a ? 'A' : 'B', to_ns(setup_cycles[i]));
	}
	if (rc != 0) {
		printk("LATCH-ERROR display_write did not return\n");
		return false;
	}
	if (setup_error != 0) {
		printk("LATCH-ERROR display_write returned %d\n", setup_error);
		return false;
	}
	print_setup_flags();

	/* 2. The callback. */
	rc = display_register_event_cb(display, on_event, NULL,
				       DISPLAY_EVENT_FRAME_DONE | DISPLAY_EVENT_VSYNC |
					       DISPLAY_EVENT_FIFO_UNDERFLOW,
				       true, &handle);
	if (rc != 0) {
		printk("LATCH-ERROR display_register_event_cb returned %d\n", rc);
		return false;
	}

	/* 3. Start the chain; the callback keeps it going from here. */
	ELCDIF_EnableInterrupts(LCDIF_BASE_PTR, IRQ_SOURCES);

	/* 4. The first handler entry may report flags latched earlier. The
	 * second frame-done event cannot. */
	return wait_frames(2);
}

/* ---- Calibration, page 5.3 ---- */

/* Steps 1 and 2: the frame interval, and vsync after frame-done. */
static bool calibrate_period(void)
{
	uint32_t first = frame_count, nv = 0, off = 0;
	uint32_t prev = 0;
	struct span s = span_start();

	for (uint32_t i = 0; i <= CAL_FRAMES; i++) {
		if (!wait_frame(first + i)) {
			return false;
		}
		uint32_t t = frame(first + i).t;

		if (i > 0) {
			uint32_t v = frame(first + i - 1).vsync_after;

			intervals[i - 1] = t - prev;
			span_cycles += t - prev;
			if (v != 0) {
				vsync_after[nv++] = v;
			}
			if (i % GUARD_FRAMES == 0) {
				if (!span_ok("calibration", s)) {
					return false;
				}
				s = span_start();
			}
		}
		prev = t;
	}

	sort_u32(intervals, CAL_FRAMES);
	period = intervals[(CAL_FRAMES - 1) / 2];
	for (uint32_t i = 0; i < CAL_FRAMES; i++) {
		uint32_t d = intervals[i] > period ? intervals[i] - period : period - intervals[i];

		off += d > period / VTOTAL;
	}
	printk("LATCH-CAL frames=%u t_ns_min=%" PRId64 " t_ns_median=%" PRId64
	       " t_ns_max=%" PRId64 " off_by_a_line=%u line_ns=%" PRId64 "\n",
	       CAL_FRAMES, to_ns(intervals[0]), to_ns(period), to_ns(intervals[CAL_FRAMES - 1]),
	       off, to_ns(period / VTOTAL));
	if (nv == 0) {
		printk("LATCH-CAL vsync_after_done unavailable (no vsync event)\n");
		return true;
	}
	sort_u32(vsync_after, nv);
	printk("LATCH-CAL vsync_after_done n=%u ns_min=%" PRId64 " ns_median=%" PRId64
	       " ns_max=%" PRId64 "\n",
	       nv, to_ns(vsync_after[0]), to_ns(vsync_after[(nv - 1) / 2]),
	       to_ns(vsync_after[nv - 1]));
	return true;
}

/* Steps 3 and 4 for one buffer. False: no frame events. */
static bool watch_buffer(uint32_t addr, uint32_t *crc, bool *stable, bool *readback)
{
	ELCDIF_SetNextBufferAddr(LCDIF_BASE_PTR, addr);
	if (!wait_frames(3)) {
		return false;
	}

	uint32_t first = frame_count;

	for (uint32_t i = 0; i < CRC_FRAMES; i++) {
		if (!wait_frame(first + i)) {
			return false;
		}
		struct frame_rec r = frame(first + i);

		if (i == 0) {
			*crc = r.crc;
		}
		*stable = *stable && r.crc == *crc;
		*readback = *readback && r.cur_buf == addr && r.next_buf == addr;
	}
	return true;
}

static bool calibrate_crc(void)
{
	bool stable = true, readback = true;

	if (!watch_buffer(ADDR_A, &crc_a, &stable, &readback) ||
	    !watch_buffer(ADDR_B, &crc_b, &stable, &readback)) {
		return false;
	}
	printk("LATCH-CAL crc_a=0x%08x crc_b=0x%08x crc_stable=%d readback_ok=%d\n", crc_a, crc_b,
	       stable, readback);
	if (!stable || crc_a == crc_b) {
		printk("LATCH-ERROR the frame CRC does not tell the two buffers apart\n");
		return false;
	}
	if (!readback) {
		printk("LATCH-ERROR CUR_BUF or NEXT_BUF does not read back as the buffer\n");
		return false;
	}
	return true;
}

/* The phase of an event `total` cycles after the reference, modulo the mean
 * frame interval, in cycles between about -T/2 and T/2. */
static int32_t phase(uint64_t total)
{
	uint64_t k = (total * CAL_FRAMES + span_cycles / 2u) / span_cycles;

	return (int32_t)((int64_t)total - (int64_t)((k * span_cycles + CAL_FRAMES / 2u) / CAL_FRAMES));
}

/* Step 5, page 5.2: how long the callback runs after the hardware flag. With
 * the interrupt disabled in the NVIC the flag is polled, and its phase is
 * compared with the callback's. Unavailable is not an error.
 *
 * The poll sees the flag late, so the latency reads low. gap bounds by how
 * much: the longest time from just before a poll that did not see the flag to
 * just before the next poll, or to the time taken for the flag if that poll saw
 * it. The flag set after the first of the two, so no time taken is later than
 * that. */
static bool calibrate_latency(void)
{
	static int32_t cb[LATENCY_FRAMES], flag[LATENCY_FRAMES];
	LCDIF_Type *base = LCDIF_BASE_PTR;
	uint32_t first = frame_count, prev, n = 0, gap = 0;
	uint64_t total = 0;
	struct span s = span_start();

	if (!wait_frame(first)) {
		return false;
	}
	prev = frame(first).t;
	for (uint32_t i = 0; i < LATENCY_FRAMES; i++) {
		if (!wait_frame(first + 1 + i)) {
			return false;
		}
		uint32_t t = frame(first + 1 + i).t;

		total += t - prev;
		prev = t;
		cb[i] = phase(total);
	}
	if (!span_ok("latency, callback half", s)) {
		return false;
	}

	s = span_start();
	irq_disable(LCDIF_IRQ);

	uint32_t unset = cycles(); /* the flag was not set yet, or is cleared next */

	ELCDIF_ClearInterruptStatus(base, kELCDIF_CurFrameDone);
	while (n < LATENCY_FRAMES) {
		uint32_t ms = k_uptime_get_32();
		bool seen = true;

		while (true) {
			uint32_t now = cycles();

			if (ELCDIF_GetInterruptStatus(base) & kELCDIF_CurFrameDone) {
				break;
			}
			gap = MAX(gap, now - unset);
			unset = now;
			if (k_uptime_get_32() - ms > STALL_MS) {
				seen = false;
				break;
			}
		}
		uint32_t t = cycles();

		if (!seen) {
			break;
		}
		gap = MAX(gap, t - unset);
		unset = t;
		ELCDIF_ClearInterruptStatus(base, kELCDIF_CurFrameDone);
		total += t - prev;
		prev = t;
		flag[n++] = phase(total);
	}
	irq_enable(LCDIF_IRQ);
	if (!span_ok("latency, polling half", s)) {
		return false;
	}

	if (n < LATENCY_FRAMES) {
		printk("LATCH-CAL irq_latency_ns=unavailable (the flag did not set with the "
		       "interrupt disabled; times are relative to the callback)\n");
	} else {
		sort_i32(cb, LATENCY_FRAMES);
		sort_i32(flag, LATENCY_FRAMES);
		printk("LATCH-CAL irq_latency_ns=%" PRId64 "\n",
		       to_ns((int64_t)cb[(LATENCY_FRAMES - 1) / 2] -
			     flag[(LATENCY_FRAMES - 1) / 2]));
		printk("LATCH-CAL poll_gap_ns_max=%" PRId64 "\n", to_ns(gap));
	}
	/* The first callback may come from a flag latched meanwhile. */
	return wait_frames(2);
}

/* ---- Trials, page 5.4 ---- */

/* The page's table: the CRCs at F1, F2, F3. */
static enum trial_class classify(const char *crc)
{
	if (crc[0] == 'A' && crc[1] == 'B' && crc[2] == 'B') {
		return CLASS_NEXT;
	}
	if (crc[0] == 'A' && crc[1] == 'A' && crc[2] == 'B') {
		return CLASS_LATER;
	}
	if (crc[0] == 'A' && crc[1] == 'A' && crc[2] == 'A') {
		return CLASS_NEVER;
	}
	return CLASS_MIXED;
}

/* One write at offset o (1/8 lines). False: the run cannot go on. */
static bool run_trial(int32_t o, struct trial *tr)
{
	LCDIF_Type *base = LCDIF_BASE_PTR;
	struct span s = span_start();

	/* 1. Restore A. F0 is the third frame-done after the store. */
	ELCDIF_SetNextBufferAddr(base, ADDR_A);

	uint32_t f0 = frame_count + 2;

	if (!wait_frame(f0)) {
		return false;
	}
	if (base->CUR_BUF != ADDR_A) {
		printk("LATCH-ERROR CUR_BUF is 0x%08x three frames after A was queued\n",
		       base->CUR_BUF);
		return false;
	}

	/* 2. The write, at F0 + T + o lines. F2 must not have come by then. */
	uint32_t t0 = frame(f0).t;
	uint32_t target = t0 + period + (int32_t)((int64_t)o * period / (O_UNIT * VTOTAL));

	while ((int32_t)(cycles() - target) < 0) {
		if ((int32_t)(frame_count - f0) > 2) {
			(void)span_ok("trial", s); /* names a stopped counter */
			printk("LATCH-ERROR the write time was missed\n");
			return false;
		}
	}

	unsigned int key = irq_lock();
	uint32_t w0 = cycles();

	ELCDIF_SetNextBufferAddr(base, ADDR_B);

	uint32_t w1 = cycles();

	irq_unlock(key);
	store_max = MAX(store_max, w1 - w0);

	/* 3. Follow CUR_BUF until it reads B or F3 has come. Never longer: the
	 * next trial must start TRIAL_FRAMES after this one whatever its class
	 * is, and a write after F1 plus 3 periods would end after F4. The time
	 * limit only ends the loop if the events stop. Each time is read on the
	 * side of the register read that keeps the pair an enclosing one. */
	uint32_t lo = w0, hi = 0;
	bool seen = false;

	while (cycles() - w0 < 3u * period && (int32_t)(frame_count - f0) <= 3) {
		uint32_t before = cycles();
		uint32_t cur = base->CUR_BUF;
		uint32_t after = cycles();

		if (cur == ADDR_B) {
			hi = after;
			seen = true;
			break;
		}
		if (cur == ADDR_A) {
			lo = before;
		}
	}

	/* 4. The records at F1, F2, F3. */
	if (!wait_frame(f0 + 3)) {
		return false;
	}

	uint32_t prev = t0, f1 = frame(f0 + 1).t;
	bool regular = true;

	for (uint32_t i = 0; i < 3; i++) {
		struct frame_rec r = frame(f0 + 1 + i);
		uint32_t d = r.t - prev;

		/* An event missed or late by more than a line: the frames
		 * cannot be numbered, or F1 is not where it was expected. */
		regular = regular && (d > period ? d - period : period - d) <= period / VTOTAL;
		prev = r.t;
		tr->crc[i] = crc_letter(r.crc);
		tr->cur[i] = addr_letter(r.cur_buf);
	}
	tr->f1 = f0 + 1;
	tr->crc[3] = '\0';
	tr->cur[3] = '\0';
	tr->w = (int32_t)(w0 - f1);
	tr->cur_lo = (int32_t)(lo - f1);
	tr->cur_hi = (int32_t)(hi - f1);
	tr->cur_seen = seen;
	tr->class = regular ? classify(tr->crc) : CLASS_BAD;
	return span_ok("trial", s);
}

static bool all_next(const struct offset_sum *s, uint32_t reps)
{
	return s->count[CLASS_NEXT] == reps;
}

/* Picks EXTRA_FRAMES of the n_off offsets, each choice equally likely. */
static void pick_extra(size_t n_off)
{
	uint32_t x = SEQ_SEED, need = EXTRA_FRAMES;

	for (size_t i = 0; i < n_off; i++) {
		x = x * 1103515245u + 12345u;
		bool take = (x >> 16) % (n_off - i) < need;

		extra[i] = take ? '1' : '0';
		need -= take;
	}
	extra[n_off] = '\0';
}

/* Do the classes depend on whether the frame number is even? Yes if the share
 * of a class differs by 3/4 or more between the two. */
static bool parity_matters(const struct offset_sum *s)
{
	uint32_t n[2] = {0, 0};

	for (size_t c = 0; c < ARRAY_SIZE(class_name); c++) {
		n[0] += s->parity[0][c];
		n[1] += s->parity[1][c];
	}
	if (n[0] < 2 || n[1] < 2) {
		return false;
	}
	for (size_t c = 0; c < ARRAY_SIZE(class_name); c++) {
		uint32_t a = s->parity[0][c] * n[1], b = s->parity[1][c] * n[0];

		if (4u * (a > b ? a - b : b - a) >= 3u * n[0] * n[1]) {
			return true;
		}
	}
	return false;
}

/* One line per offset, then how many of them depend on the parity. */
static void print_parity(int pass, size_t n_off)
{
	static const char *const name[] = {"even", "odd"};
	uint32_t dependent = 0;

	for (size_t i = 0; i < n_off; i++) {
		const struct offset_sum *s = &sums[i];
		bool matters = parity_matters(s);

		printk("LATCH-PARITY pass=%d o_lines=%s", pass, lines_str(s->o));
		for (int p = 0; p < 2; p++) {
			for (size_t c = 0; c < ARRAY_SIZE(class_name); c++) {
				printk(" %s_%s=%u", name[p], class_name[c], s->parity[p][c]);
			}
		}
		printk(" depends=%d\n", matters);
		dependent += matters;
	}
	printk("LATCH-PARITY pass=%d dependent_offsets=%u\n", pass, dependent);
}

/* Runs one pass round-robin (page 5.5), then prints it. sums[].o is set. */
static bool run_pass(int pass, size_t n_off, uint32_t reps)
{
	pick_extra(n_off);
	for (uint32_t rep = 0; rep < reps; rep++) {
		for (size_t i = 0; i < n_off; i++) {
			if (extra[i] == '1' && !wait_frames(1)) {
				return false;
			}
			if (!run_trial(sums[i].o, &trials[rep * n_off + i])) {
				printk("LATCH-ERROR pass=%d stopped at o_lines=%s rep=%u\n", pass,
				       lines_str(sums[i].o), rep);
				return false;
			}
		}
	}

	for (size_t i = 0; i < n_off; i++) {
		struct offset_sum *s = &sums[i];

		*s = (struct offset_sum){.o = s->o, .w_min = INT32_MAX, .w_max = INT32_MIN};
		for (uint32_t rep = 0; rep < reps; rep++) {
			const struct trial *t = &trials[rep * n_off + i];
			bool disagree = false;

			for (int f = 0; f < 3; f++) {
				disagree = disagree || (t->cur[f] == 'B' && t->crc[f] == 'A');
			}
			s->count[t->class]++;
			s->parity[t->f1 % 2u][t->class]++;
			s->disagree += disagree;
			s->cur_f1_b += t->cur[0] == 'B';
			s->w_min = MIN(s->w_min, t->w);
			s->w_max = MAX(s->w_max, t->w);
		}
		errors += s->count[CLASS_BAD];
	}

	if (IS_ENABLED(CONFIG_LATCH_PROBE_PRINT_TRIALS)) {
		for (uint32_t k = 0; k < reps * n_off; k++) {
			const struct trial *t = &trials[k];

			printk("LATCH-TRIAL pass=%d o_lines=%s rep=%u w_ns=%" PRId64
			       " cur_lo_ns=%" PRId64 " cur_hi_ns=",
			       pass, lines_str(sums[k % n_off].o), (uint32_t)(k / n_off),
			       to_ns(t->w), to_ns(t->cur_lo));
			if (t->cur_seen) {
				printk("%" PRId64, to_ns(t->cur_hi));
			} else {
				printk("none");
			}
			printk(" cur=%s crc=%s class=%s\n", t->cur, t->crc, class_name[t->class]);
		}
	}
	printk("LATCH-SEQ pass=%d seed=%u trial_frames=%u extra=%s round_frames=%u f1_first=%u "
	       "f1_last=%u\n",
	       pass, SEQ_SEED, TRIAL_FRAMES, extra, (uint32_t)ROUND_FRAMES(n_off), trials[0].f1,
	       trials[reps * n_off - 1].f1);
	for (size_t i = 0; i < n_off; i++) {
		const struct offset_sum *s = &sums[i];

		printk("LATCH-OFFSET pass=%d o_lines=%s n=%u next=%u later=%u never=%u mixed=%u "
		       "bad=%u disagree=%u cur_f1_b=%u w_ns_min=%" PRId64 " w_ns_max=%" PRId64
		       "\n",
		       pass, lines_str(s->o), reps, s->count[CLASS_NEXT], s->count[CLASS_LATER],
		       s->count[CLASS_NEVER], s->count[CLASS_MIXED], s->count[CLASS_BAD],
		       s->disagree, s->cur_f1_b, to_ns(s->w_min), to_ns(s->w_max));
	}
	print_parity(pass, n_off);
	return true;
}

/* When CUR_BUF changed, from the control offset of pass 1 only: its write is
 * half a frame before the boundary and so does not shape the time. */
static void print_cur_change(size_t n_off, uint32_t reps)
{
	int32_t lo = INT32_MAX, hi = INT32_MIN;

	for (uint32_t rep = 0; rep < reps; rep++) {
		const struct trial *t = &trials[rep * n_off];

		if (!t->cur_seen) {
			printk("LATCH-CUR none (CUR_BUF never read B in a control trial)\n");
			return;
		}
		lo = MIN(lo, t->cur_lo);
		hi = MAX(hi, t->cur_hi);
	}
	printk("LATCH-CUR n=%u change_ns_lo=%" PRId64 " change_ns_hi=%" PRId64 "\n", reps, to_ns(lo),
	       to_ns(hi));
}

/* The last offset where every trial was next and the first where none was. An
 * offset with mixed trials is never that first one: a mixed trial does not say
 * that the write came too late. The next offset without any is taken, which can
 * only widen the window.
 * Prints their write times only if the page's method gives them; otherwise a
 * reason and no figure. */
static bool print_result(int pass, size_t n_off, uint32_t reps, size_t *last_all,
			 size_t *first_none)
{
	size_t la = n_off, fn = n_off; /* n_off: not found */
	bool monotonic = true, bad = false, skipped = false;
	const char *why = NULL;

	for (size_t i = 0; i < n_off; i++) {
		const struct offset_sum *s = &sums[i];

		bad = bad || s->count[CLASS_BAD] != 0;
		if (all_next(s, reps)) {
			/* All next again after an offset that was not. */
			monotonic = monotonic && (i == 0 || la == i - 1);
			la = i;
		} else if (s->count[CLASS_NEXT] == 0 && s->count[CLASS_MIXED] != 0) {
			skipped = true;
		} else if (s->count[CLASS_NEXT] == 0) {
			fn = MIN(fn, i);
		} else {
			/* Some next again after an offset that had none. */
			monotonic = monotonic && fn == n_off;
		}
	}

	if (bad) {
		why = "bad_trials";
	} else if (!monotonic) {
		why = "not_monotonic";
	} else if (la == n_off) {
		why = "no_offset_all_next";
	} else if (fn == n_off) {
		why = skipped ? "only_mixed_without_next" : "no_offset_without_next";
	} else if (sums[la].w_max >= sums[fn].w_min) {
		why = "write_times_overlap";
	}
	if (why != NULL) {
		printk("LATCH-RESULT pass=%d none reason=%s monotonic=%d\n", pass, why, monotonic);
		return false;
	}
	printk("LATCH-RESULT pass=%d last_all_next_w_ns=%" PRId64 " first_no_next_w_ns=%" PRId64
	       " monotonic=1\n",
	       pass, to_ns(sums[la].w_max), to_ns(sums[fn].w_min));
	*last_all = la;
	*first_none = fn;
	return true;
}

static bool measure(void)
{
	size_t la, fn;

	for (size_t i = 0; i < COARSE_OFFSETS; i++) {
		sums[i].o = coarse_lines[i] * O_UNIT;
	}
	if (!run_pass(1, COARSE_OFFSETS, COARSE_REPEATS)) {
		return false;
	}
	if (!all_next(&sums[0], COARSE_REPEATS)) {
		printk("LATCH-ERROR the control (o_lines=%s) was not next every time, so the "
		       "classes cannot be trusted; no result\n",
		       lines_str(sums[0].o));
		return false;
	}
	print_cur_change(COARSE_OFFSETS, COARSE_REPEATS);
	if (!print_result(1, COARSE_OFFSETS, COARSE_REPEATS, &la, &fn)) {
		printk("LATCH-INFO pass=2 skipped: pass 1 gave no pair of offsets\n");
		return true;
	}

	int32_t from = sums[la].o, step = (sums[fn].o - from) / (FINE_OFFSETS - 1);

	for (size_t i = 0; i < FINE_OFFSETS; i++) {
		sums[i].o = from + (int32_t)i * step;
	}
	if (!run_pass(2, FINE_OFFSETS, FINE_REPEATS)) {
		return false;
	}
	(void)print_result(2, FINE_OFFSETS, FINE_REPEATS, &la, &fn);
	return true;
}

int main(void)
{
	struct display_capabilities caps;

	wait_boot_delay();

	printk("LATCH-PROBE v1 board=%s panel=%s output=%ux%u vtotal=%u coarse=%ux%u fine=%ux%u\n",
	       CONFIG_BOARD_TARGET, DT_PROP_BY_IDX(PANEL_NODE, compatible, 0), PANEL_W, PANEL_H,
	       VTOTAL, (uint32_t)COARSE_OFFSETS, COARSE_REPEATS, FINE_OFFSETS, FINE_REPEATS);

	bool display_ok = device_is_ready(display), panel_ok = device_is_ready(panel);

	printk("LATCH-INFO display=%s ready=%d panel=%s ready=%d\n", display->name, display_ok,
	       panel->name, panel_ok);
	if (!display_ok || !panel_ok) {
		printk("LATCH-ERROR a display device is not ready, nothing measured\n");
		return done("fail");
	}
	display_get_capabilities(display, &caps);
	if (caps.current_pixel_format != PIXEL_FORMAT_RGB_565 || caps.x_resolution != PANEL_W ||
	    caps.y_resolution != PANEL_H) {
		printk("LATCH-ERROR unexpected mode %ux%u format=0x%x\n", caps.x_resolution,
		       caps.y_resolution, caps.current_pixel_format);
		return done("fail");
	}

	/* Core clock from the CCM; SystemCoreClock is stale on this part. */
	core_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	printk("LATCH-INFO core_hz=%u sys_clock_hw_cycles_per_sec=%u lcdif_root_hz=%u\n", core_hz,
	       (uint32_t)sys_clock_hw_cycles_per_sec(), CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif));
	if (core_hz == 0) {
		printk("LATCH-ERROR the core clock root reads 0 Hz\n");
		return done("fail");
	}
	if (!dwt_init()) {
		return done("fail");
	}
	printk("LATCH-INFO buffers a=0x%08x b=0x%08x\n", ADDR_A, ADDR_B);
	/* With the one at=end, lets a host that timestamps the lines check the clock. */
	printk("LATCH-INFO at=start uptime_ms=%" PRId64 "\n", k_uptime_get());

	bool ok = start_display() && calibrate_period() && calibrate_crc() &&
		  calibrate_latency() && measure();

	printk("LATCH-INFO underflow_events=%u store_ns_max=%" PRId64 "\n", underflow_events,
	       to_ns(store_max));
	printk("LATCH-INFO at=end uptime_ms=%" PRId64 "\n", k_uptime_get());
	if (errors != 0) {
		printk("LATCH-ERROR %u bad trials\n", errors);
	}
	return done(ok && errors == 0 ? "ok" : "fail");
}
