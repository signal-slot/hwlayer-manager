/*
 * Frame interval of the default eLCDIF display path of the i.MX RT1170 under
 * Zephyr, for the RK055 panel shields, with the DWT cycle counter.
 *
 * docs/rt1170-rk055-frame-period-source.md derives two candidates from source
 * and leaves the choice to a board: (a) the devicetree pixel clock and (b) the
 * LCDIF root divider that Zephyr's soc.c programs. This app draws one static
 * test pattern through the public display API and timestamps the driver's
 * DISPLAY_EVENT_FRAME_DONE callback. README.md explains the method and what
 * could make it wrong, with file and line.
 *
 * Timing evidence only: never part of M1 to M3, and not the M3-06 choice.
 *
 * Output (printk, console UART):
 *   VSYNC-BOOT ...       before the display drivers start
 *   VSYNC-PROBE v1 ...   header
 *   VSYNC-INFO ...       device, clock, pattern and event facts
 *   VSYNC-ERROR ...      what went wrong; VSYNC-DONE then says fail
 *   VSYNC-CYCLES min=<n> median=<n> max=<n>
 *   VSYNC intervals=<n> us_min=<n> us_median=<n> us_max=<n>
 *   VSYNC-PARITY even_ns=<n> odd_ns=<n> mean_ns=<n>
 *   VSYNC-NEAREST candidate=<a|b> ... by the mean
 *   VSYNC-DONE status=<ok|nopanel|fail>
 */
#include <zephyr/kernel.h>
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/init.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>
#include <zephyr/timing/timing.h>

#include <fsl_clock.h>

#include <inttypes.h>
#include <stdbool.h>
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
#define HTOTAL                                                                                     \
	(PANEL_W + DT_PROP(TIMING_NODE, hsync_len) + DT_PROP(TIMING_NODE, hfront_porch) +          \
	 DT_PROP(TIMING_NODE, hback_porch))
#define VTOTAL                                                                                     \
	(PANEL_H + DT_PROP(TIMING_NODE, vsync_len) + DT_PROP(TIMING_NODE, vfront_porch) +          \
	 DT_PROP(TIMING_NODE, vback_porch))
#define FRAME_CLOCKS ((uint64_t)HTOTAL * VTOTAL)
#define DT_PIXEL_HZ DT_PROP(TIMING_NODE, clock_frequency)
/* The divider of soc/nxp/imxrt/imxrt11xx/soc.c:599-602. */
#define SOC_DIV (SYS_PLL2_FREQ / DT_PIXEL_HZ + 1)

#define INTERVALS CONFIG_VSYNC_PROBE_INTERVALS
/* Dropped first: the eLCDIF runs from its init, so the first event after the
 * first display_write can be an old, still pending one. */
#define WARMUP 8
#define STAMPS (WARMUP + INTERVALS + 1)
/* No frame for this long: give up. Far below the 4.3 s wrap of CYCCNT. */
#define STALL_MS 1000u

#define BORDER 40
#define RGB565(r, g, b) ((uint16_t)((((r) >> 3) << 11) | (((g) >> 2) << 5) | ((b) >> 3)))

/* SDRAM (zephyr,sram). A full-size buffer: the driver scans it directly and
 * cleans it from the D-cache (display_mcux_elcdif.c:104-109, :151-153). */
static uint16_t frame[PANEL_W * PANEL_H] __noinit __aligned(64);

static uint32_t stamps[STAMPS];
static volatile uint32_t stamp_count;
static volatile uint32_t vsync_events;
static volatile uint32_t underflow_events;
static volatile int write_error;
static volatile uint32_t writes;
static uint32_t intervals[INTERVALS];

static const struct device *const display = DEVICE_DT_GET(DISPLAY_NODE);
static const struct device *const panel = DEVICE_DT_GET(PANEL_NODE);

static K_THREAD_STACK_DEFINE(writer_stack, 2048);
static struct k_thread writer_thread;

static inline uint32_t cycles(void)
{
	return (uint32_t)timing_counter_get(); /* DWT->CYCCNT */
}

/* Printed before the display drivers start: the DSI and panel drivers poll
 * without a time limit, so a hang there would otherwise be silent. */
static int boot_line(void)
{
	printk("VSYNC-BOOT app=rt1170_vsync_probe starting display drivers\n");
	return 0;
}
SYS_INIT(boot_line, POST_KERNEL, 0);

/* Runs in the eLCDIF interrupt (display_mcux_elcdif.c:435-454). */
static enum display_event_result on_event(const struct device *dev, uint32_t evt,
					  const struct display_event_data *data, void *user_data)
{
	uint32_t now = cycles();

	ARG_UNUSED(dev);
	ARG_UNUSED(data);
	ARG_UNUSED(user_data);

	if (evt == DISPLAY_EVENT_FRAME_DONE) {
		uint32_t n = stamp_count;

		if (n < STAMPS) {
			stamps[n] = now;
			stamp_count = n + 1;
		}
	} else if (evt == DISPLAY_EVENT_VSYNC) {
		vsync_events++;
	} else if (evt == DISPLAY_EVENT_FIFO_UNDERFLOW) {
		underflow_events++;
	}
	return DISPLAY_EVENT_RESULT_CONTINUE;
}

/* Each display_write arms one frame-done interrupt and blocks until it came.
 * Its own thread, because that wait has no time limit. */
static void writer(void *p1, void *p2, void *p3)
{
	const struct display_buffer_descriptor desc = {
		.buf_size = sizeof(frame),
		.width = PANEL_W,
		.height = PANEL_H,
		.pitch = PANEL_W,
	};

	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);

	while (stamp_count < STAMPS) {
		int rc = display_write(display, 0, 0, &desc, frame);

		if (rc != 0) {
			write_error = rc;
			return;
		}
		writes++;
	}
}

/* Red, green / blue, yellow quadrants inside a white border. */
static void draw_pattern(void)
{
	for (uint32_t y = 0; y < PANEL_H; y++) {
		for (uint32_t x = 0; x < PANEL_W; x++) {
			bool left = x < PANEL_W / 2, top = y < PANEL_H / 2;
			uint16_t px;

			if (x < BORDER || x >= PANEL_W - BORDER || y < BORDER ||
			    y >= PANEL_H - BORDER) {
				px = RGB565(255, 255, 255);
			} else if (top) {
				px = left ? RGB565(255, 0, 0) : RGB565(0, 255, 0);
			} else {
				px = left ? RGB565(0, 0, 255) : RGB565(255, 255, 0);
			}
			frame[y * PANEL_W + x] = px;
		}
	}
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

static uint64_t scale(uint64_t n, uint64_t mul, uint64_t hz)
{
	return (n * mul + hz / 2) / hz;
}

/* Mean of n intervals with the given sum of cycles, in ns, rounded half up. In
 * two steps: sum * 10^9 can pass 64 bits. STALL_MS keeps an interval near 1 s at
 * most, so 3000 of them are about 3 * 10^12 cycles at 1 GHz. */
static uint64_t mean_ns(uint64_t sum, uint32_t n, uint32_t hz)
{
	const uint64_t den = (uint64_t)hz * n;
	const uint64_t us_num = sum * 1000000u;

	return us_num / den * 1000u + (us_num % den * 1000u + den / 2) / den;
}

static int done(const char *status)
{
	printk("VSYNC-DONE status=%s\n", status);
	return 0;
}

/* Waits for all stamps without ever sleeping: the idle thread's WFI could stop
 * CYCCNT, so this thread keeps the core busy while the writer is blocked. */
static bool wait_for_stamps(uint32_t core_hz)
{
	const uint32_t limit = core_hz / 1000u * STALL_MS;
	uint32_t seen = stamp_count;
	uint32_t since = cycles();

	while (seen < STAMPS) {
		uint32_t n = stamp_count;

		if (write_error != 0) {
			printk("VSYNC-ERROR display_write returned %d\n", write_error);
			return false;
		}
		if (n != seen) {
			seen = n;
			since = cycles();
		} else if (cycles() - since > limit) {
			printk("VSYNC-ERROR no frame-done event for %u ms (events=%u of %u)\n",
			       STALL_MS, seen, STAMPS);
			return false;
		}
	}
	return true;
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

	struct display_capabilities caps;
	uint32_t handle;
	int rc;

	printk("VSYNC-PROBE v1 board=%s panel=%s output=%ux%u intervals=%u\n",
	       CONFIG_BOARD_TARGET, DT_PROP_BY_IDX(PANEL_NODE, compatible, 0), PANEL_W, PANEL_H,
	       INTERVALS);

	bool display_ok = device_is_ready(display), panel_ok = device_is_ready(panel);

	printk("VSYNC-INFO display=%s ready=%d panel=%s ready=%d\n", display->name, display_ok,
	       panel->name, panel_ok);
	if (!display_ok || !panel_ok) {
		printk("VSYNC-INFO display device not ready, nothing measured\n");
		return done("nopanel");
	}

	display_get_capabilities(display, &caps);
	if (caps.current_pixel_format != PIXEL_FORMAT_RGB_565 || caps.x_resolution != PANEL_W ||
	    caps.y_resolution != PANEL_H) {
		printk("VSYNC-ERROR unexpected mode %ux%u format=0x%x\n", caps.x_resolution,
		       caps.y_resolution, caps.current_pixel_format);
		return done("fail");
	}

	/* Core clock from the CCM; SystemCoreClock is stale on this part. */
	uint32_t core_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	uint32_t lcdif_hz = CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif);

	printk("VSYNC-INFO core_hz=%u sys_clock_hw_cycles_per_sec=%u\n", core_hz,
	       (uint32_t)sys_clock_hw_cycles_per_sec());
	if (core_hz == 0 || lcdif_hz == 0) {
		printk("VSYNC-ERROR a clock root reads 0 Hz\n");
		return done("fail");
	}

	const uint64_t ns_a = scale(FRAME_CLOCKS, 1000000000u, DT_PIXEL_HZ);
	const uint64_t ns_b = scale(FRAME_CLOCKS * SOC_DIV, 1000000000u, SYS_PLL2_FREQ);

	/* What the CCM registers say, not a measurement. */
	printk("VSYNC-INFO lcdif_root_hz=%u mux=%u div=%u frame_clocks=%" PRIu64
	       " period_from_root_ns=%" PRIu64 "\n",
	       lcdif_hz, CLOCK_GetRootClockMux(kCLOCK_Root_Lcdif),
	       CLOCK_GetRootClockDiv(kCLOCK_Root_Lcdif), FRAME_CLOCKS,
	       scale(FRAME_CLOCKS, 1000000000u, lcdif_hz));
	printk("VSYNC-INFO candidate_a_ns=%" PRIu64 " (devicetree clock) candidate_b_ns=%" PRIu64
	       " (divider %u)\n",
	       ns_a, ns_b, (uint32_t)SOC_DIV);

	timing_init();
	timing_start();

	uint32_t c0 = cycles();

	k_busy_wait(1000);
	uint32_t c1 = cycles();

	printk("VSYNC-INFO dwt_cycles_in_1ms_busy_wait=%u\n", c1 - c0);
	if (c1 == c0) {
		printk("VSYNC-ERROR DWT CYCCNT does not count\n");
		return done("fail");
	}

	draw_pattern();
	printk("VSYNC-INFO pattern border=white top_left=red top_right=green bottom_left=blue "
	       "bottom_right=yellow\n");

	rc = display_register_event_cb(display, on_event, NULL,
				       DISPLAY_EVENT_FRAME_DONE | DISPLAY_EVENT_VSYNC |
					       DISPLAY_EVENT_FIFO_UNDERFLOW,
				       true, &handle);
	if (rc != 0) {
		printk("VSYNC-ERROR display_register_event_cb returned %d\n", rc);
		return done("fail");
	}
	rc = display_blanking_off(display);
	if (rc != 0) {
		printk("VSYNC-INFO display_blanking_off returned %d\n", rc);
	}

	printk("VSYNC-START warmup=%u\n", WARMUP);
	k_thread_create(&writer_thread, writer_stack, K_THREAD_STACK_SIZEOF(writer_stack), writer,
			NULL, NULL, NULL, K_PRIO_COOP(2), 0, K_NO_WAIT);

	bool complete = wait_for_stamps(core_hz);
	/* Printed right after the last frame: a host that timestamps the console
	 * can compare START to STOP with span_us as a coarse clock check. */
	uint64_t span = 0;

	for (uint32_t i = 1; i < stamp_count; i++) {
		span += stamps[i] - stamps[i - 1];
	}
	printk("VSYNC-STOP frames=%u span_us=%" PRIu64 "\n", stamp_count,
	       scale(span, 1000000u, core_hz));
	printk("VSYNC-INFO writes=%u vsync_events=%u underflow_events=%u\n", writes, vsync_events,
	       underflow_events);
	if (!complete) {
		return done("fail");
	}
	(void)display_unregister_event_cb(display, handle);

	/* By parity and before the sort: where two lengths alternate, the median is
	 * one of them, not the period. The unsigned difference is right across one wrap. */
	uint64_t sum[2] = {0, 0};

	for (uint32_t i = 0; i < INTERVALS; i++) {
		intervals[i] = stamps[WARMUP + i + 1] - stamps[WARMUP + i];
		sum[i & 1] += intervals[i];
	}
	sort_u32(intervals, INTERVALS);

	uint32_t cmin = intervals[0], cmed = intervals[(INTERVALS - 1) / 2],
		 cmax = intervals[INTERVALS - 1];
	uint32_t off = 0; /* more than 1 % from the median: a late or missed event */

	for (uint32_t i = 0; i < INTERVALS; i++) {
		uint32_t d = intervals[i] > cmed ? intervals[i] - cmed : cmed - intervals[i];

		off += d > cmed / 100u;
	}

	uint64_t ns = mean_ns(sum[0] + sum[1], INTERVALS, core_hz);
	uint64_t da = ns > ns_a ? ns - ns_a : ns_a - ns;
	uint64_t db = ns > ns_b ? ns - ns_b : ns_b - ns;
	bool is_a = da <= db;

	printk("VSYNC-CYCLES min=%u median=%u max=%u core_hz=%u off_median_1pct=%u\n", cmin, cmed,
	       cmax, core_hz, off);
	printk("VSYNC intervals=%u us_min=%" PRIu64 " us_median=%" PRIu64 " us_max=%" PRIu64 "\n",
	       INTERVALS, scale(cmin, 1000000u, core_hz), scale(cmed, 1000000u, core_hz),
	       scale(cmax, 1000000u, core_hz));
	printk("VSYNC-PARITY even_ns=%" PRIu64 " odd_ns=%" PRIu64 " mean_ns=%" PRIu64 "\n",
	       mean_ns(sum[0], (INTERVALS + 1) / 2, core_hz),
	       mean_ns(sum[1], INTERVALS / 2, core_hz), ns);
	printk("VSYNC-NEAREST candidate=%s candidate_ns=%" PRIu64 " mean_ns=%" PRIu64
	       " distance_ppm=%" PRIu64 "\n",
	       is_a ? "a" : "b", is_a ? ns_a : ns_b, ns,
	       scale(is_a ? da : db, 1000000u, is_a ? ns_a : ns_b));
	return done("ok");
}
