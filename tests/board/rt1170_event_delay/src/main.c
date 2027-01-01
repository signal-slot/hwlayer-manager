/*
 * How long after the eLCDIF's frame event does the engine know of the latch?
 *
 * For the term d of docs/precomposition-latch-budget.md section 2, on the
 * i.MX RT1170 Cortex-M7 and Zephyr's default eLCDIF path. Per frame, with the
 * DWT cycle counter:
 *   event_to_handler   an upper bound only: nothing records when the event was
 *   handler_to_thread  the callback in the eLCDIF interrupt to the client thread
 *   thread_to_engine   the client thread to ce_poll_event having returned the latch
 *   handler_to_engine  the sum of the last two, frame by frame
 *
 * THE TIMES COUNT FROM THE FRAME EVENT, d COUNTS FROM THE LATCH. The offset
 * between the two comes from tests/board/rt1170_latch_probe (README.md).
 *
 * The engine's backend in this file is a measuring aid: it writes no register
 * and takes the frame event as the latch. It is not a display backend.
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
#include <fsl_clock.h>
#include <fsl_elcdif.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "composition_engine.h"

#if !DT_HAS_CHOSEN(zephyr_display) || !DT_HAS_COMPAT_STATUS_OKAY(nxp_imx_elcdif)
#error "No eLCDIF display: build with --shield rk055hdmipi4ma0 or rk055hdmipi4m (README.md)"
#endif

#define DISPLAY_NODE DT_CHOSEN(zephyr_display)
BUILD_ASSERT(DT_NODE_HAS_COMPAT(DISPLAY_NODE, nxp_imx_elcdif), "zephyr,display is not the eLCDIF");

#define PANEL_W DT_PROP(DISPLAY_NODE, width)
#define PANEL_H DT_PROP(DISPLAY_NODE, height)
#define LCDIF_BASE_PTR ((LCDIF_Type *)DT_REG_ADDR(DISPLAY_NODE))

#define FRAMES CONFIG_EVENT_DELAY_FRAMES
/* Untimed frames first. From the second on, every latch takes an earlier frame
 * off the screen, as in all measured frames. */
#define WARMUP       4
#define GUARD_FRAMES 100   /* frames per counter check, far below the wrap of CYCCNT */
#define STALL_MS     1000u /* a frame is not reported for this long: give up */

/* The half-width, half-height overlay of rows A1-A6 (docs/board-scenarios.md). */
#define OVER_W (PANEL_W / 2u)
#define OVER_H (PANEL_H / 2u)

#define OUTPUT_ID 1u
#define PLANE_ID  10u
#define LAYERS    2u
#define SETS      2u /* buffers per layer, used in turn */
#define BUFFER_ID(layer, set) (100u + 10u * (layer) + (set))

/* main is the client. The background thread runs whenever main waits, so the
 * idle thread never does: its WFI could stop CYCCNT. */
#define BACKGROUND_PRIO K_PRIO_PREEMPT(5)

enum client { CLIENT_WOKEN, CLIENT_POLLS };
enum background { BACKGROUND_WATCH, BACKGROUND_BLEND };

struct delay_case {
	const char *name;
	enum client client;
	enum background background;
};

static const struct delay_case cases[] = {
	{"woken", CLIENT_WOKEN, BACKGROUND_WATCH},
	{"poll", CLIENT_POLLS, BACKGROUND_WATCH},
	{"woken-blend", CLIENT_WOKEN, BACKGROUND_BLEND},
};

enum span { SPAN_EVENT_BOUND, SPAN_TO_THREAD, SPAN_TO_ENGINE, SPAN_SUM, SPANS };
static const char *const span_name[SPANS] = {"event_to_handler_at_most", "handler_to_thread",
					     "thread_to_engine", "handler_to_engine"};

/* What the frame-done callback records. Event n is in ring[n % RING] and valid
 * while event_count - n is 1 to RING. */
struct event_rec {
	uint32_t t;     /* CYCCNT, read first thing in the callback */
	uint32_t clear; /* flag_clear at that time */
};

#define RING 16u
static volatile struct event_rec ring[RING];
static volatile uint32_t event_count;
static volatile uint32_t underflow_events;
static volatile bool client_waits; /* the callback wakes the client */
static K_SEM_DEFINE(event_sem, 0, 1);

/* CYCCNT just before the latest read of the frame-done flag that found it
 * clear: the next event came after this. */
static volatile uint32_t flag_clear;

/* The display model behind the engine's callbacks. */
struct backend {
	bool pending;
	uint64_t submission;
	uint32_t event;   /* number of the first event after the commit */
	uint32_t commits, blends;
};

static struct backend backend;
static uint8_t engine_storage[CE_ENGINE_SIZE] __aligned(CE_ENGINE_ALIGN);

/* SDRAM (zephyr,sram). The eLCDIF scans screen all the time; the blend thread
 * works on buffers of its own, which are never shown. */
static uint16_t screen[PANEL_W * PANEL_H] __noinit __aligned(64);
static uint32_t blend_dst[PANEL_W * PANEL_H] __noinit __aligned(32);
static uint32_t blend_src[OVER_W * OVER_H] __noinit __aligned(32);

static K_THREAD_STACK_DEFINE(setup_stack, 2048);
static struct k_thread setup_thread;
static volatile int setup_error;

static K_THREAD_STACK_DEFINE(background_stack, 8192);
static struct k_thread background_thread;
static volatile bool background_stop;
static volatile uint32_t background_rounds; /* flag reads, or blends */
static volatile int64_t blend_error;

static K_TIMER_DEFINE(poll_timer, NULL, NULL);

static uint32_t samples[SPANS][FRAMES];
static uint32_t intervals[FRAMES]; /* event to event */
static uint32_t core_hz;
static unsigned int errors;
static unsigned int cases_done;

static const struct device *const display = DEVICE_DT_GET(DISPLAY_NODE);

static inline uint32_t cycles(void)
{
	return DWT->CYCCNT;
}

/* Printed before the display drivers start: the DSI driver polls without a
 * time limit, so a hang there would otherwise be silent. */
static int boot_line(void)
{
	printk("EVENT-DELAY-BOOT app=rt1170_event_delay starting display drivers\n");
	return 0;
}
SYS_INIT(boot_line, POST_KERNEL, 0);

#define FAIL(...)                                                                                  \
	do {                                                                                       \
		printk("EVENT-DELAY-ERROR " __VA_ARGS__);                                          \
		errors++;                                                                          \
	} while (false)

/* ---- Counter, clock and cache: as tests/board/rt1170_latch_probe and
 * tests/board/rt1170_engine_bench ---- */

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
		FAIL("DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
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
		FAIL("DWT CYCCNT does not count\n");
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

struct guard {
	uint32_t c, ms;
};

static struct guard guard_start(void)
{
	struct guard g = {.ms = k_uptime_get_32()};

	g.c = cycles();
	return g;
}

/* Checks the time since guard_start against the uptime (SysTick, the same
 * processor clock) and that the counter is still enabled: a debugger that
 * disconnects can clear DEMCR.TRCENA at any time. */
static bool guard_ok(const char *what, struct guard g)
{
	uint32_t n = cycles() - g.c;
	uint32_t ms = k_uptime_get_32() - g.ms;
	uint32_t demcr = DEMCR_REG, ctrl = DWT->CTRL;
	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (ms < SPAN_MAX_MS && n >= least && n <= most && (demcr & DEMCR_TRCENA) &&
	    (ctrl & DWT_CTRL_CYCCNTENA_Msk)) {
		return true;
	}
	FAIL("case=%s counted %u cycles in %u ms of uptime, DEMCR=0x%08x CTRL=0x%08x, the cycle "
	     "counter stopped, was changed or may have wrapped\n",
	     what, n, ms, demcr, ctrl);
	return false;
}

static void print_clock(void)
{
	uint32_t m7 = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);

	core_hz = m7 != 0 ? m7 : (uint32_t)sys_clock_hw_cycles_per_sec();
	printk("CLOCK m7_root_hz=%u sys_clock_hw_cycles_per_sec=%u lcdif_root_hz=%u\n", m7,
	       (uint32_t)sys_clock_hw_cycles_per_sec(), CLOCK_GetRootClockFreq(kCLOCK_Root_Lcdif));
	printk("CLOCK ns_from=%s hz=%u\n", m7 != 0 ? "m7_root" : "sys_clock_hw_cycles_per_sec",
	       core_hz);
}

static void print_cache(void)
{
	uint32_t ccr = SCB->CCR;

	printk("CACHE dcache=%s icache=%s ccr=0x%08x (board default, not changed by the app)\n",
	       (ccr & SCB_CCR_DC_Msk) ? "on" : "off", (ccr & SCB_CCR_IC_Msk) ? "on" : "off",
	       ccr);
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

/* Runs in the eLCDIF interrupt, after the driver's own handling of it
 * (display_mcux_elcdif.c, mcux_elcdif_isr). That turned the frame-done
 * interrupt off, so it is turned on again here. */
static enum display_event_result on_event(const struct device *dev, uint32_t evt,
					  const struct display_event_data *data, void *user_data)
{
	uint32_t now = cycles();

	ARG_UNUSED(dev);
	ARG_UNUSED(data);
	ARG_UNUSED(user_data);

	if (evt == DISPLAY_EVENT_FRAME_DONE) {
		uint32_t n = event_count;

		ring[n % RING].t = now;
		ring[n % RING].clear = flag_clear;
		event_count = n + 1;
		ELCDIF_EnableInterrupts(LCDIF_BASE_PTR, kELCDIF_CurFrameDoneInterruptEnable);
		if (client_waits) {
			k_sem_give(&event_sem);
		}
	} else if (evt == DISPLAY_EVENT_FIFO_UNDERFLOW) {
		underflow_events++;
	}
	return DISPLAY_EVENT_RESULT_CONTINUE;
}

/* In its own thread, because display_write waits without a time limit. */
static void setup_write(void *p1, void *p2, void *p3)
{
	const struct display_buffer_descriptor desc = {
		.buf_size = sizeof(screen),
		.width = PANEL_W,
		.height = PANEL_H,
		.pitch = PANEL_W,
	};

	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	setup_error = display_write(display, 0, 0, &desc, screen);
}

/* Waits for `n` events from now on, without sleeping. */
static bool wait_events(uint32_t n)
{
	uint32_t first = event_count, ms = k_uptime_get_32();

	while (event_count - first < n) {
		if (k_uptime_get_32() - ms > STALL_MS) {
			FAIL("no frame-done event for %u ms (events=%u)\n", STALL_MS, event_count);
			return false;
		}
	}
	return true;
}

/* One picture through the driver, then the callback, then the events: the
 * order of docs/rt1170-elcdif-latch-source.md section 5.1. */
static bool start_display(void)
{
	k_tid_t self = k_current_get();
	int prio = k_thread_priority_get(self);
	uint32_t handle, ms;
	int rc = display_blanking_off(display);

	if (rc != 0) {
		printk("EVENT-DELAY-INFO display_blanking_off returned %d\n", rc);
	}
	for (size_t i = 0; i < ARRAY_SIZE(screen); i++) {
		screen[i] = 0x001Fu;
	}

	k_thread_create(&setup_thread, setup_stack, K_THREAD_STACK_SIZEOF(setup_stack), setup_write,
			NULL, NULL, NULL, K_PRIO_PREEMPT(1), 0, K_NO_WAIT);
	/* Polls below that thread's priority instead of sleeping: no WFI. */
	ms = k_uptime_get_32();
	k_thread_priority_set(self, K_PRIO_PREEMPT(2));
	do {
		rc = k_thread_join(&setup_thread, K_NO_WAIT);
	} while (rc != 0 && k_uptime_get_32() - ms <= STALL_MS);
	k_thread_priority_set(self, prio);
	if (rc != 0) {
		FAIL("display_write did not return\n");
		return false;
	}
	if (setup_error != 0) {
		FAIL("display_write returned %d\n", setup_error);
		return false;
	}

	rc = display_register_event_cb(display, on_event, NULL,
				       DISPLAY_EVENT_FRAME_DONE | DISPLAY_EVENT_FIFO_UNDERFLOW, true,
				       &handle);
	if (rc != 0) {
		FAIL("display_register_event_cb returned %d\n", rc);
		return false;
	}
	ELCDIF_EnableInterrupts(LCDIF_BASE_PTR, kELCDIF_CurFrameDoneInterruptEnable);
	/* The first event may be a flag that was set earlier. */
	return wait_events(2);
}

/* ---- The background thread ---- */

/* Reads the frame-done flag in a loop. Each read that finds it clear moves the
 * time after which the next event must have come. */
static void watch_flag(void)
{
	uint32_t now = cycles();

	if ((ELCDIF_GetInterruptStatus(LCDIF_BASE_PTR) & kELCDIF_CurFrameDone) == 0) {
		flag_clear = now;
	}
}

/* One blend of the A1-A6 overlay in SDRAM, as tests/board/rt1170_blend_bench. */
static bool blend_once(void)
{
	const ce_blend_surface dst = {
		.pixels = blend_dst,
		.len = ARRAY_SIZE(blend_dst),
		.width = PANEL_W,
		.height = PANEL_H,
		.stride = PANEL_W,
	};
	const ce_blend_surface src = {
		.pixels = blend_src,
		.len = ARRAY_SIZE(blend_src),
		.width = OVER_W,
		.height = OVER_H,
		.stride = OVER_W,
	};
	const ce_blend_params params = {
		.dst_format = CE_FORMAT_XRGB8888,
		.src_width = OVER_W,
		.src_height = OVER_H,
		.dst_x = (PANEL_W - OVER_W) / 2u,
		.dst_y = (PANEL_H - OVER_H) / 2u,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_PREMULTIPLIED,
	};
	int64_t n = ce_blend(&dst, &src, &params, NULL, 0);

	if (n != (int64_t)OVER_W * OVER_H) {
		blend_error = n;
		return false;
	}
	return true;
}

static void background(void *p1, void *p2, void *p3)
{
	const struct delay_case *dc = p1;

	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	while (!background_stop) {
		if (dc->background == BACKGROUND_WATCH) {
			watch_flag();
		} else if (!blend_once()) {
			/* Keep running: the idle thread must not. */
			while (!background_stop) {
			}
			return;
		}
		background_rounds++;
	}
}

static void start_background(const struct delay_case *dc)
{
	background_stop = false;
	background_rounds = 0;
	blend_error = 0;
	flag_clear = cycles();
	k_thread_create(&background_thread, background_stack, K_THREAD_STACK_SIZEOF(background_stack),
			background, (void *)dc, NULL, NULL, BACKGROUND_PRIO, 0, K_NO_WAIT);
}

static bool stop_background(const struct delay_case *dc)
{
	background_stop = true;
	if (k_thread_join(&background_thread, K_MSEC(STALL_MS)) != 0) {
		k_thread_abort(&background_thread);
		FAIL("case=%s the background thread did not end\n", dc->name);
		return false;
	}
	if (blend_error != 0) {
		FAIL("case=%s ce_blend returned %" PRId64 "\n", dc->name, blend_error);
		return false;
	}
	return true;
}

/* ---- The engine's backend and blender: no register, no pixels ---- */

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	ce_plane_caps *p = &out->planes[0];

	ARG_UNUSED(ctx);
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){
		.id = OUTPUT_ID, .width = PANEL_W, .height = PANEL_H, .refresh_mhz = 60000};
	out->plane_count = 1;
	p->id = PLANE_ID;
	p->kind = CE_PLANE_PRIMARY;
	p->outputs = BIT(0);
	p->formats[0] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888};
	p->format_count = 1;
	p->blend_modes = BIT(CE_BLEND_OPAQUE);
	p->transforms = BIT(CE_TRANSFORM_NORMAL);
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			  size_t count)
{
	ARG_UNUSED(ctx);
	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	return count == 1 ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *assignments, size_t count)
{
	struct backend *be = ctx;

	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	ARG_UNUSED(count);
	be->submission = submission;
	be->event = event_count;
	be->pending = true;
	be->commits++;
	return CE_OK;
}

/* Reports the latch once the handler has recorded an event after the commit. */
static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	struct backend *be = ctx;

	if (!be->pending || event_count == be->event) {
		return false;
	}
	be->pending = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUTPUT_ID;
	out->submission = be->submission;
	return true;
}

static int64_t be_blend(void *user, uint32_t dst, const ce_blend_op *ops, size_t op_count)
{
	struct backend *be = user;

	ARG_UNUSED(dst);
	ARG_UNUSED(ops);
	ARG_UNUSED(op_count);
	be->blends++;
	return 0;
}

static const ce_backend_ops backend_ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

/* An engine call returned something else than it must. */
static bool status_ok(const char *name, int frame, const char *what, int32_t got, int32_t want)
{
	if (got == want) {
		return true;
	}
	FAIL("case=%s frame %d %s returned %d, expected %d\n", name, frame, what, got, want);
	return false;
}

static ce_engine *new_engine(const char *name)
{
	const ce_blender blender = {.user = &backend, .blend = be_blend};

	backend = (struct backend){0};

	ce_engine *engine =
		ce_engine_init(engine_storage, sizeof(engine_storage), &backend_ops, &backend);

	if (engine == NULL) {
		FAIL("case=%s ce_engine_init returned NULL\n", name);
		return NULL;
	}
	if (!status_ok(name, -1, "ce_set_blender", CE_SET_BLENDER(engine, &blender), CE_OK)) {
		return NULL;
	}
	for (uint32_t l = 0; l < LAYERS; l++) {
		const ce_buffer_info info = {
			.modifier = CE_MODIFIER_LINEAR,
			.width = l == 0 ? PANEL_W : OVER_W,
			.height = l == 0 ? PANEL_H : OVER_H,
			.format = l == 0 ? CE_FORMAT_XRGB8888 : CE_FORMAT_ARGB8888,
		};
		/* Only the destination of a composition is engine-writable. */
		uint32_t flags = l == 0 ? CE_BUFFER_FLAG_ENGINE_WRITABLE : 0u;

		for (uint32_t s = 0; s < SETS; s++) {
			uint32_t id = BUFFER_ID(l, s);

			if (!status_ok(name, -1, "ce_register_buffer_flags",
				       ce_register_buffer_flags(engine, id, &info, flags), CE_OK) ||
			    !status_ok(name, -1, "ce_finish_write", ce_finish_write(engine, id),
				       CE_OK)) {
				return NULL;
			}
		}
	}
	return engine;
}

/* Takes the queued events, untimed: the release of `buffer` only, or nothing
 * if `buffer` is 0. */
static bool drain(ce_engine *engine, const char *name, int frame, uint32_t buffer)
{
	ce_event ev;

	if (buffer != 0) {
		if (!status_ok(name, frame, "ce_poll_event (release)", ce_poll_event(engine, &ev),
			       1)) {
			return false;
		}
		if (ev.kind != CE_EVENT_RELEASED || ev.buffer != buffer) {
			FAIL("case=%s frame %d event kind=%u buffer=%u, expected the release of %u\n",
			     name, frame, ev.kind, ev.buffer, buffer);
			return false;
		}
	}
	return status_ok(name, frame, "ce_poll_event (empty)", ce_poll_event(engine, &ev), 0);
}

/* The scene "composed" of tests/board/rt1170_engine_bench: one plane, and a
 * second layer that is blended into the first one's buffer. */
static bool present(ce_engine *engine, const char *name, int frame, uint64_t *submission)
{
	uint32_t set = (uint32_t)frame % SETS;
	uint32_t blends = backend.blends, commits = backend.commits, written = 0;
	ce_layer layers[LAYERS];
	ce_composition comp;
	ce_error_info info;

	for (uint32_t l = 0; l < LAYERS; l++) {
		uint32_t id = BUFFER_ID(l, set);
		uint32_t w = l == 0 ? PANEL_W : OVER_W, h = l == 0 ? PANEL_H : OVER_H;

		if (!status_ok(name, frame, "ce_begin_write", ce_begin_write(engine, id), CE_OK) ||
		    !status_ok(name, frame, "ce_finish_write", ce_finish_write(engine, id), CE_OK)) {
			return false;
		}
		layers[l] = (ce_layer){
			.buffer = id,
			.source = {0, 0, w, h},
			.destination = {(int32_t)(PANEL_W - w) / 2, (int32_t)(PANEL_H - h) / 2, w, h},
			.z_order = (int32_t)l,
			.alpha = CE_ALPHA_OPAQUE,
			.blend = l == 0 ? CE_BLEND_OPAQUE : CE_BLEND_PREMULTIPLIED,
			.transform = CE_TRANSFORM_NORMAL,
		};
	}

	const ce_frame f = {.layers = layers, .layer_count = LAYERS, .output = OUTPUT_ID};

	if (!status_ok(name, frame, "ce_present_multi",
		       ce_present_multi(engine, &f, BIT(1), submission, &comp, 1, &written, &info),
		       CE_OK)) {
		return false;
	}
	if (backend.blends != blends + 1 || backend.commits != commits + 1 || written != 1) {
		FAIL("case=%s frame %d the present did not blend and commit once\n", name, frame);
		return false;
	}
	/* The blend releases the blended layer's buffer before the latch. Taken
	 * here, so that the next event of the engine is the latch. */
	return drain(engine, name, frame, BUFFER_ID(1, set));
}

/* ---- One case ---- */

struct counts {
	uint32_t late;        /* latches reported after a later event had come */
	uint32_t empty;       /* wake-ups at which the engine had nothing to report */
	uint32_t inside_poll; /* events that came after the client was running */
};

/* Waits for the client's next wake-up. Returns false if there is none. */
static bool client_wait(const struct delay_case *dc)
{
	if (dc->client == CLIENT_WOKEN) {
		return k_sem_take(&event_sem, K_MSEC(STALL_MS)) == 0;
	}
	k_timer_status_sync(&poll_timer);
	return true;
}

/* One frame: present, then wake up and poll the engine until it reports the
 * latch. n is the sample index, or negative for a warm-up frame. */
static bool run_frame(ce_engine *engine, const struct delay_case *dc, int frame, int n,
		      struct counts *counts)
{
	uint64_t submission = 0;
	uint32_t running, reported, ms;
	ce_event ev;
	int32_t got;

	if (!present(engine, dc->name, frame, &submission)) {
		return false;
	}
	ms = k_uptime_get_32();
	while (true) {
		bool woken = client_wait(dc);

		running = cycles();
		got = ce_poll_event(engine, &ev);
		reported = cycles();
		if (got != 0) {
			break;
		}
		if (!woken || k_uptime_get_32() - ms > STALL_MS) {
			FAIL("case=%s frame %d the engine reported no latch for %u ms (events=%u)\n",
			     dc->name, frame, STALL_MS, event_count);
			return false;
		}
		counts->empty += n >= 0;
	}

	if (!status_ok(dc->name, frame, "ce_poll_event", got, 1)) {
		return false;
	}
	if (ev.kind != CE_EVENT_PRESENTED || ev.output != OUTPUT_ID || ev.submission != submission) {
		FAIL("case=%s frame %d event kind=%u, expected the latch of this frame\n", dc->name,
		     frame, ev.kind);
		return false;
	}

	uint32_t event = backend.event;
	struct event_rec now = {ring[event % RING].t, ring[event % RING].clear};
	uint32_t before = ring[(event - 1) % RING].t;
	uint32_t behind = event_count - event;

	if (behind > RING - 2) {
		FAIL("case=%s frame %d the latch was reported %u events late\n", dc->name, frame,
		     behind);
		return false;
	}
	/* The frame before this one, if any, went off the screen. */
	if (!drain(engine, dc->name, frame,
		   frame == 0 ? 0 : BUFFER_ID(0, (uint32_t)(frame + 1) % SETS))) {
		return false;
	}
	if (n < 0) {
		return true;
	}

	/* An event after the client had read its time but before the engine asked
	 * the backend: the client did not have to wait for it. */
	bool inside = (int32_t)(running - now.t) < 0;

	counts->inside_poll += inside;
	counts->late += behind > 1;
	samples[SPAN_EVENT_BOUND][n] = now.t - now.clear;
	samples[SPAN_TO_THREAD][n] = inside ? 0 : running - now.t;
	samples[SPAN_TO_ENGINE][n] = reported - (inside ? now.t : running);
	samples[SPAN_SUM][n] = reported - now.t;
	intervals[n] = now.t - before;
	return true;
}

static bool run_frames(ce_engine *engine, const struct delay_case *dc, struct counts *counts)
{
	struct guard g = guard_start();

	for (int f = 0; f < WARMUP + FRAMES; f++) {
		if (!run_frame(engine, dc, f, f - WARMUP, counts)) {
			/* A stopped counter explains more than its symptom. */
			(void)guard_ok(dc->name, g);
			return false;
		}
		if ((f + 1) % GUARD_FRAMES == 0 || f + 1 == WARMUP + FRAMES) {
			if (!guard_ok(dc->name, g)) {
				return false;
			}
			g = guard_start();
		}
	}
	return true;
}

/* ---- Results ---- */

static void sort_u32(uint32_t *v, size_t n)
{
	/* Insertion sort: n is at most 2000, outside the timing. */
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

static uint64_t to_ns(uint32_t c)
{
	return ((uint64_t)c * 1000000000ull + core_hz / 2u) / core_hz;
}

/* Sorts v and prints the rest of a line; the median is the lower middle one. */
static void print_stats(uint32_t *v)
{
	sort_u32(v, FRAMES);
	uint32_t lo = v[0], mid = v[(FRAMES - 1) / 2], hi = v[FRAMES - 1];

	printk(" count=%u cycles_min=%u cycles_median=%u cycles_max=%u ns_min=%" PRIu64
	       " ns_median=%" PRIu64 " ns_max=%" PRIu64 "\n",
	       FRAMES, lo, mid, hi, to_ns(lo), to_ns(mid), to_ns(hi));
}

static bool run_case(const struct delay_case *dc)
{
	struct counts counts = {0};
	uint32_t underflows = underflow_events;
	ce_engine *engine = new_engine(dc->name);

	if (engine == NULL) {
		return false;
	}
	client_waits = dc->client == CLIENT_WOKEN;
	k_sem_reset(&event_sem);
	start_background(dc);
	if (dc->client == CLIENT_POLLS) {
		k_timer_start(&poll_timer, K_USEC(CONFIG_EVENT_DELAY_POLL_PERIOD_US),
			      K_USEC(CONFIG_EVENT_DELAY_POLL_PERIOD_US));
	}

	bool ok = run_frames(engine, dc, &counts);

	k_timer_stop(&poll_timer);
	client_waits = false;
	underflows = underflow_events - underflows;
	ok = stop_background(dc) && ok;
	if (ok && background_rounds == 0) {
		FAIL("case=%s the background thread did no work\n", dc->name);
		ok = false;
	}
	if (!ok) {
		return false;
	}

	printk("EVENT-DELAY-RUN case=%s client=%s background=%s rounds=%u late=%u empty_wakes=%u "
	       "inside_poll=%u underflows=%u\n",
	       dc->name, dc->client == CLIENT_WOKEN ? "semaphore" : "timer",
	       dc->background == BACKGROUND_WATCH ? "flag-reads" : "blend", background_rounds,
	       counts.late, counts.empty, counts.inside_poll, underflows);
	printk("EVENT-DELAY-CASE case=%s span=frame_interval", dc->name);
	print_stats(intervals);
	for (int s = 0; s < SPANS; s++) {
		if (s == SPAN_EVENT_BOUND && dc->background != BACKGROUND_WATCH) {
			printk("EVENT-DELAY-INFO case=%s %s not visible: nothing reads the flag "
			       "while the blend runs\n",
			       dc->name, span_name[s]);
			continue;
		}
		printk("EVENT-DELAY-CASE case=%s span=%s", dc->name, span_name[s]);
		print_stats(samples[s]);
	}
	cases_done++;
	return true;
}

static int done(void)
{
	printk("EVENT-DELAY-DONE status=%s cases=%u errors=%u\n", errors == 0 ? "ok" : "fail",
	       cases_done, errors);
	return 0;
}

int main(void)
{
	struct display_capabilities caps;
	size_t unused = 0;

	wait_boot_delay();

	printk("EVENT-DELAY v1 board=%s output=%ux%u overlay=%ux%u frames=%u warmup=%u\n",
	       CONFIG_BOARD_TARGET, PANEL_W, PANEL_H, OVER_W, OVER_H, FRAMES, WARMUP);
	if (!device_is_ready(display)) {
		FAIL("the display device is not ready, nothing measured\n");
		return done();
	}
	display_get_capabilities(display, &caps);
	if (caps.current_pixel_format != PIXEL_FORMAT_RGB_565 || caps.x_resolution != PANEL_W ||
	    caps.y_resolution != PANEL_H) {
		FAIL("unexpected mode %ux%u format=0x%x\n", caps.x_resolution, caps.y_resolution,
		     caps.current_pixel_format);
		return done();
	}
	if (!CE_ABI_CHECK() || !CE_ABI_CHECK_PRECOMPOSE() || !CE_ABI_CHECK_BLEND()) {
		FAIL("the header and the engine library do not match\n");
		return done();
	}
	print_clock();
	print_cache();
	if (core_hz == 0) {
		FAIL("the core clock reads 0 Hz\n");
		return done();
	}
	if (!dwt_init()) {
		return done();
	}

	uint32_t ticks = k_us_to_ticks_ceil32(CONFIG_EVENT_DELAY_POLL_PERIOD_US);

	printk("EVENT-DELAY-POLL period_us=%u ticks=%u tick_hz=%u period_ns=%" PRIu64 "\n",
	       CONFIG_EVENT_DELAY_POLL_PERIOD_US, ticks, CONFIG_SYS_CLOCK_TICKS_PER_SEC,
	       (uint64_t)ticks * 1000000000ull / CONFIG_SYS_CLOCK_TICKS_PER_SEC);
	/* With the one at=end, lets a host that timestamps the lines check the clock. */
	printk("EVENT-DELAY-INFO at=start uptime_ms=%" PRId64 "\n", k_uptime_get());

	for (size_t i = 0; i < ARRAY_SIZE(blend_dst); i++) {
		blend_dst[i] = 0xFF204060u;
	}
	for (size_t i = 0; i < ARRAY_SIZE(blend_src); i++) {
		blend_src[i] = 0x80804020u; /* premultiplied, alpha 0x80 */
	}
	if (start_display()) {
		for (size_t i = 0; i < ARRAY_SIZE(cases); i++) {
			if (!run_case(&cases[i])) {
				break;
			}
		}
	}

	if (k_thread_stack_space_get(k_current_get(), &unused) != 0) {
		FAIL("the unused stack could not be read\n");
	}
	printk("EVENT-DELAY-INFO at=end uptime_ms=%" PRId64 " main_stack_size=%d main_stack_unused=%zu\n",
	       k_uptime_get(), CONFIG_MAIN_STACK_SIZE, unused);
	return done();
}
