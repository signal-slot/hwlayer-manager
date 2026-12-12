/*
 * The readiness scenario: the two-plane backend of backends/twoplane
 * (ce_twoplane.c, compiled into this app) behind a fake two-plane driver,
 * with the backend's readiness hooks registered (ce_set_readiness_ops).
 *
 * The fake driver: an application plane and a safety plane with shadow
 * registers. Every call that writes the planes counts as one commit. A
 * k_timer every 16 ms stands in for the vertical blank: in its interrupt it
 * copies the shadow registers to the active ones when a commit waits (the
 * latched count reaches the commit count) and calls the backend's vsync
 * callback. A second, one-shot k_timer stands in for a producer's DMA-done
 * interrupt: it calls ce_twoplane_token_ready, the backend's
 * interrupt-safe call (a flag and a wake-up). The engine thread waits on
 * the wake-up and polls the engine, which is where the backend writes a
 * frame it held. Nothing touches hardware.
 *
 * Cases, in this order, on one engine:
 *   ready    ce_finish_write_ready, present (held, nothing written), the
 *            DMA-done timer sets the flag, poll writes it, the vsync
 *            latches it: presented.
 *   failed   ce_finish_write_ready, present (held), ce_readiness_failed:
 *            dropped, no plane written.
 *   timeout  ce_set_readiness_timeout, ce_finish_write_ready, present
 *            (held), ce_advance_time from k_uptime_get until the engine
 *            drops it: dropped, no plane written.
 * Then one frame without a token, to show the backend goes on.
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#include <stdbool.h>
#include <stdint.h>

#include "composition_engine.h"
#include "ce_twoplane.h"
#include "twoplane_ready.h"

enum { WIDTH = 800, HEIGHT = 480, VSYNC_MS = 16 };
/* Engine timeouts, in milliseconds of k_uptime_get(). */
enum { LATCH_TIMEOUT_MS = 200, READY_TIMEOUT_MS = 50, DMA_DONE_MS = 20 };
/* How long to wait for an expected event before failing. */
enum { EVENT_WAIT_MS = 400 };

/* Buffer ids. */
enum { APP_A = 1, APP_B = 2, SAFETY_0 = 10, SAFETY_1 = 11 };

/* Tokens: indexes into the backend's flag table, one per case. */
enum { TOKEN_READY = 3, TOKEN_FAILED = 5, TOKEN_TIMEOUT = 7 };

#define CHECK(cond)                                                            \
	do {                                                                   \
		if (!(cond)) {                                                 \
			printk("FAIL %d %s\n", __LINE__, #cond);               \
			return false;                                          \
		}                                                              \
	} while (0)

/* ---- Fake two-plane driver ------------------------------------------ */

struct fake_regs {
	struct ce_twoplane_buf app;
	bool app_on;
	unsigned int safety; /* index into safety_mem */
};

static struct fake_drv {
	struct fake_regs shadow;
	struct fake_regs active;
	/* Commits written and commits latched; the vsync interrupt reads both. */
	volatile uint32_t commits;
	volatile uint32_t latched;
	volatile uint32_t vsyncs;
	/* Calls that wrote the planes, and those of them made in an interrupt. */
	uint32_t writes;
	uint32_t isr_writes;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
} drv;

/* Stand-ins for the memory the planes scan: only their addresses are used. */
static uint32_t safety_mem[2][16];
static uint32_t app_mem[2][16];

static void vsync_isr(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	drv.vsyncs++;
	if (drv.latched != drv.commits) {
		drv.active = drv.shadow;
		drv.latched = drv.commits;
	}
	if (drv.cb != NULL) {
		drv.cb(&drv, drv.cb_user);
	}
}

K_TIMER_DEFINE(vsync_timer, vsync_isr, NULL);

/* One write of the planes: one commit. Called with interrupts locked. */
static void wrote(void)
{
	drv.commits++;
	drv.writes++;
	if (k_is_in_isr()) {
		drv.isr_writes++;
	}
}

static bool hw_app_format_ok(uint32_t format)
{
	return format == CE_FORMAT_XRGB8888 || format == CE_FORMAT_ARGB8888;
}

static int hw_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	drv.shadow.app = *buf;
	wrote();
	irq_unlock(key);
	printk("ce: readiness write set_app_buffer buffer=%c uptime_ms=%u\n",
	       buf->pa == (uintptr_t)app_mem[0] ? 'A' : 'B', (unsigned int)k_uptime_get());
	return 0;
}

static int hw_enable_app_plane(const void *dev, bool enable)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	drv.shadow.app_on = enable;
	wrote();
	irq_unlock(key);
	printk("ce: readiness write enable_app_plane on=%d\n", enable);
	return 0;
}

static int hw_safety_flip(const void *dev)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	drv.shadow.safety ^= 1u;
	wrote();
	irq_unlock(key);
	printk("ce: readiness write safety_flip to=%u\n", drv.shadow.safety);
	return 0;
}

static void *hw_safety_buffer(const void *dev, uint32_t *width, uint32_t *height,
			      uint32_t *stride_bytes)
{
	ARG_UNUSED(dev);
	*width = WIDTH;
	*height = HEIGHT;
	*stride_bytes = WIDTH * 4;
	return safety_mem[drv.shadow.safety ^ 1u];
}

static void *hw_safety_front(const void *dev)
{
	ARG_UNUSED(dev);
	return safety_mem[drv.active.safety];
}

static int hw_safety_premultiplied(const void *dev, bool on)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(on);
	return 0;
}

static uint32_t hw_commit_count(const void *dev)
{
	ARG_UNUSED(dev);
	return drv.commits;
}

static uint32_t hw_latched_count(const void *dev)
{
	ARG_UNUSED(dev);
	return drv.latched;
}

static void hw_set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	drv.cb = cb;
	drv.cb_user = user;
	irq_unlock(key);
}

static const struct ce_twoplane_hw hw = {
	.app_format_ok = hw_app_format_ok,
	.set_app_buffer = hw_set_app_buffer,
	.enable_app_plane = hw_enable_app_plane,
	.safety_flip = hw_safety_flip,
	.safety_buffer = hw_safety_buffer,
	.safety_front = hw_safety_front,
	.safety_premultiplied = hw_safety_premultiplied,
	.commit_count = hw_commit_count,
	.latched_count = hw_latched_count,
	.set_vsync_callback = hw_set_vsync_callback,
};

/* ---- The port: Zephyr's interrupt lock and a semaphore as wake-up ----- */

K_SEM_DEFINE(wake_sem, 0, 1);

static struct ce_twoplane_record table[4];

static unsigned int port_irq_lock(void)
{
	return irq_lock();
}

static void port_irq_unlock(unsigned int key)
{
	irq_unlock(key);
}

static void port_wake(void *arg)
{
	k_sem_give((struct k_sem *)arg);
}

static const struct ce_twoplane_record *port_lookup(void *arg, uint32_t id)
{
	ARG_UNUSED(arg);
	for (size_t i = 0; i < ARRAY_SIZE(table); i++) {
		if (table[i].id == id) {
			return &table[i];
		}
	}
	return NULL;
}

static bool port_device_ready(const void *dev)
{
	return dev != NULL;
}

static const struct ce_twoplane_port port = {
	.irq_lock = port_irq_lock,
	.irq_unlock = port_irq_unlock,
	.wake = port_wake,
	.wake_arg = &wake_sem,
	.lookup = port_lookup,
	.lookup_arg = NULL,
	.device_ready = port_device_ready,
};

/* The backend's state, flag table included: the engine's ctx. */
static struct ce_twoplane backend;

/* ---- The producer's DMA-done interrupt ------------------------------ */

static volatile uint64_t dma_token;
static volatile int dma_rc;
static volatile uint32_t dma_fired;
static volatile uint32_t dma_writes_before;
static volatile uint32_t dma_writes_after;

static void dma_done_isr(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	dma_writes_before = drv.writes;
	dma_rc = ce_twoplane_token_ready(&backend, dma_token);
	dma_writes_after = drv.writes;
	dma_fired++;
}

K_TIMER_DEFINE(dma_timer, dma_done_isr, NULL);

/* ---- The engine ----------------------------------------------------- */

static _Alignas(CE_ENGINE_ALIGN) unsigned char engine_storage[CE_ENGINE_SIZE];

static const char *kind_name(uint8_t kind)
{
	switch (kind) {
	case CE_EVENT_PRESENTED:
		return "presented";
	case CE_EVENT_DROPPED:
		return "dropped";
	case CE_EVENT_RELEASED:
		return "released";
	case CE_EVENT_LATCH_TIMEOUT:
		return "latch_timeout";
	default:
		return "other";
	}
}

/*
 * Feeds k_uptime_get to the engine and polls it, waiting on the backend's
 * wake-up in between, until an event or the deadline. Returns 1 with
 * *event filled, 0 at the deadline, or a negative ce_status.
 */
static int32_t wait_event(ce_engine *engine, ce_event *event, int64_t deadline_ms)
{
	for (;;) {
		int64_t now = k_uptime_get();
		ce_status status = ce_advance_time(engine, (uint64_t)now);

		if (status != CE_OK) {
			return status;
		}
		int32_t got = ce_poll_event(engine, event);

		if (got != 0) {
			if (got == 1) {
				printk("ce: readiness event kind=%s submission=%u buffer=%u "
				       "uptime_ms=%u\n",
				       kind_name(event->kind), (unsigned int)event->submission,
				       event->buffer, (unsigned int)now);
			}
			return got;
		}
		if (now >= deadline_ms) {
			return 0;
		}
		(void)k_sem_take(&wake_sem, K_MSEC(2));
	}
}

static bool expect(ce_engine *engine, uint8_t kind, uint64_t submission, uint32_t buffer)
{
	ce_event e;

	CHECK(wait_event(engine, &e, k_uptime_get() + EVENT_WAIT_MS) == 1);
	CHECK(e.kind == kind);
	if (kind == CE_EVENT_RELEASED) {
		CHECK(e.buffer == buffer);
	} else {
		CHECK(e.submission == submission);
	}
	return true;
}

/* No event for ms milliseconds (some vsyncs go by). */
static bool quiet(ce_engine *engine, int64_t ms)
{
	ce_event e;

	CHECK(wait_event(engine, &e, k_uptime_get() + ms) == 0);
	return true;
}

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, WIDTH, HEIGHT },
		.destination = { 0, 0, WIDTH, HEIGHT },
		.z_order = z,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static ce_status present2(ce_engine *engine, uint32_t app, uint32_t safety, uint64_t *submission)
{
	const ce_layer layers[2] = { layer(safety, 10, CE_BLEND_PREMULTIPLIED),
				     layer(app, 0, CE_BLEND_OPAQUE) };
	const ce_frame frame = { .layers = layers, .layer_count = 2, .output = 0 };

	return ce_present(engine, &frame, submission, NULL);
}

static bool on_screen(uint32_t app, unsigned int safety)
{
	uintptr_t pa = (uintptr_t)app_mem[app == APP_A ? 0 : 1];

	return drv.active.app_on && drv.active.app.pa == pa && drv.shadow.app.pa == pa &&
	       drv.active.safety == safety;
}

static struct ce_twoplane_record make_record(uint32_t id, uintptr_t pa, uint32_t format)
{
	return (struct ce_twoplane_record){ .id = id,
					    .seq = 1,
					    .pa = pa,
					    .width = WIDTH,
					    .height = HEIGHT,
					    .stride_bytes = WIDTH * 4,
					    .format = format };
}

/* The backend, the engine on it with the readiness hooks, the buffers, and
 * APP_A with SAFETY_0 presented.
 */
static ce_engine *start(void)
{
	static const struct {
		uint32_t id;
		uint32_t format;
	} buffers[] = {
		{ APP_A, CE_FORMAT_XRGB8888 },
		{ APP_B, CE_FORMAT_XRGB8888 },
		{ SAFETY_0, CE_FORMAT_ARGB8888 },
		{ SAFETY_1, CE_FORMAT_ARGB8888 },
	};
	uint64_t s = 0;

	table[0] = make_record(APP_A, (uintptr_t)app_mem[0], CE_FORMAT_XRGB8888);
	table[1] = make_record(APP_B, (uintptr_t)app_mem[1], CE_FORMAT_XRGB8888);
	table[2] = make_record(SAFETY_0, (uintptr_t)safety_mem[0], CE_FORMAT_ARGB8888);
	table[3] = make_record(SAFETY_1, (uintptr_t)safety_mem[1], CE_FORMAT_ARGB8888);

	if (ce_twoplane_init(&backend, &hw, &port, &drv) != 0) {
		printk("FAIL %d %s\n", __LINE__, "ce_twoplane_init");
		return NULL;
	}
	ce_engine *engine =
		ce_engine_init(engine_storage, sizeof(engine_storage), &ce_twoplane_ops, &backend);

	if (engine == NULL || CE_SET_READINESS_OPS(engine, &ce_twoplane_readiness_ops) != CE_OK ||
	    ce_set_latch_timeout(engine, LATCH_TIMEOUT_MS) != CE_OK) {
		printk("FAIL %d %s\n", __LINE__, "engine with readiness ops");
		return NULL;
	}
	for (size_t i = 0; i < ARRAY_SIZE(buffers); i++) {
		const ce_buffer_info info = { CE_MODIFIER_LINEAR, WIDTH, HEIGHT,
					      buffers[i].format };

		if (ce_register_buffer(engine, buffers[i].id, &info) != CE_OK ||
		    ce_finish_write(engine, buffers[i].id) != CE_OK) {
			printk("FAIL %d %s\n", __LINE__, "register buffers");
			return NULL;
		}
	}
	printk("ce: readiness start slots=%u buffers=4 tokens_in_table=1..%u\n",
	       (unsigned int)CE_TWOPLANE_READY_SLOTS, (unsigned int)CE_TWOPLANE_READY_SLOTS - 1);

	k_timer_start(&vsync_timer, K_MSEC(VSYNC_MS), K_MSEC(VSYNC_MS));
	if (present2(engine, APP_A, SAFETY_0, &s) != CE_OK || !expect(engine, CE_EVENT_PRESENTED, s, 0) ||
	    !on_screen(APP_A, 0)) {
		printk("FAIL %d %s\n", __LINE__, "first frame");
		return NULL;
	}
	return engine;
}

/* ---- The cases ------------------------------------------------------ */

/* Token pending, frame held; the DMA-done interrupt sets the flag; poll
 * writes it; the vsync latches it: presented, the old buffer released.
 */
static bool case_ready(ce_engine *engine)
{
	uint64_t s = 0;
	ce_event e;

	/* Tokens the flag table cannot hold are refused, never ignored. */
	CHECK(ce_twoplane_readiness_ops.set_readiness(&backend, APP_B, CE_TWOPLANE_READY_SLOTS) ==
	      CE_ERR_BACKEND_REJECTED);
	CHECK(ce_twoplane_token_ready(&backend, 0) == -CE_TWOPLANE_EINVAL);

	CHECK(ce_begin_write(engine, APP_B) == CE_OK);
	CHECK(ce_finish_write_ready(engine, APP_B, TOKEN_READY) == CE_OK);
	CHECK(ce_buffer_readiness(engine, APP_B, NULL) == CE_READINESS_PENDING);

	uint32_t writes = drv.writes;

	CHECK(present2(engine, APP_B, SAFETY_0, &s) == CE_OK);
	printk("ce: readiness case=ready present submission=%u token=%u held=%d writes=%u\n",
	       (unsigned int)s, TOKEN_READY, backend.held, drv.writes - writes);
	CHECK(backend.held && backend.held_sub == s);
	CHECK(drv.writes == writes);

	/* Vsyncs go by: nothing written, nothing reported. */
	uint32_t vsyncs = drv.vsyncs;

	CHECK(quiet(engine, 3 * VSYNC_MS));
	CHECK(drv.vsyncs > vsyncs);
	CHECK(backend.held && drv.writes == writes && on_screen(APP_A, 0));
	printk("ce: readiness case=ready waiting vsyncs=%u writes=0 on_screen=A\n",
	       drv.vsyncs - vsyncs);

	/* The DMA completes. */
	dma_token = TOKEN_READY;
	k_timer_start(&dma_timer, K_MSEC(DMA_DONE_MS), K_NO_WAIT);
	CHECK(wait_event(engine, &e, k_uptime_get() + EVENT_WAIT_MS) == 1);
	CHECK(dma_fired == 1 && dma_rc == 0);
	/* the interrupt set a flag and woke the engine thread, nothing more */
	CHECK(dma_writes_after == dma_writes_before);
	printk("ce: readiness case=ready dma_done token=%u rc=%d writes_in_isr=%u\n", TOKEN_READY,
	       dma_rc, dma_writes_after - dma_writes_before);
	CHECK(e.kind == CE_EVENT_PRESENTED && e.submission == s);
	CHECK(!backend.held);
	CHECK(drv.writes == writes + 1); /* set_app_buffer, from poll_event */
	CHECK(on_screen(APP_B, 0));
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, APP_A));
	CHECK(quiet(engine, 2 * VSYNC_MS));
	CHECK(ce_buffer_readiness(engine, APP_B, NULL) == CE_READINESS_NONE);
	/* the latch cleared the flag for the token's next use */
	CHECK(backend.ready[TOKEN_READY] == 0);
	CHECK(drv.isr_writes == 0);
	printk("ce: readiness case=ready verdict=presented on_screen=B flag_cleared=1\n");
	return true;
}

/* Token pending, frame held; ce_readiness_failed: dropped, nothing written. */
static bool case_failed(ce_engine *engine)
{
	uint64_t s = 0;

	CHECK(ce_begin_write(engine, APP_A) == CE_OK);
	CHECK(ce_finish_write_ready(engine, APP_A, TOKEN_FAILED) == CE_OK);

	uint32_t writes = drv.writes;

	CHECK(present2(engine, APP_A, SAFETY_1, &s) == CE_OK);
	printk("ce: readiness case=failed present submission=%u token=%u held=%d writes=%u\n",
	       (unsigned int)s, TOKEN_FAILED, backend.held, drv.writes - writes);
	CHECK(backend.held && backend.held_sub == s && drv.writes == writes);
	CHECK(quiet(engine, 2 * VSYNC_MS));

	int32_t n = ce_readiness_failed(engine, TOKEN_FAILED);

	printk("ce: readiness case=failed readiness_failed token=%u buffers=%d\n", TOKEN_FAILED,
	       n);
	CHECK(n == 1);
	CHECK(!backend.held);
	CHECK(expect(engine, CE_EVENT_DROPPED, s, 0));
	/* its buffers that nothing else uses */
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, APP_A));
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, SAFETY_1));
	CHECK(quiet(engine, 2 * VSYNC_MS));
	CHECK(ce_buffer_readiness(engine, APP_A, NULL) == CE_READINESS_FAILED);
	CHECK(backend.ready[TOKEN_FAILED] == 0);
	/* neither plane written: no set_app_buffer, no flip */
	CHECK(drv.writes == writes && on_screen(APP_B, 0));
	CHECK(drv.isr_writes == 0);
	printk("ce: readiness case=failed verdict=dropped writes=0 on_screen=B\n");
	return true;
}

/* Token never set; the engine's readiness timeout drops the frame. */
static bool case_timeout(ce_engine *engine)
{
	uint64_t s = 0;

	CHECK(ce_set_readiness_timeout(engine, READY_TIMEOUT_MS) == CE_OK);
	CHECK(ce_advance_time(engine, (uint64_t)k_uptime_get()) == CE_OK);
	CHECK(ce_begin_write(engine, APP_A) == CE_OK);
	CHECK(ce_finish_write_ready(engine, APP_A, TOKEN_TIMEOUT) == CE_OK);

	int64_t t0 = k_uptime_get();
	uint32_t writes = drv.writes;

	CHECK(present2(engine, APP_A, SAFETY_0, &s) == CE_OK);
	printk("ce: readiness case=timeout present submission=%u token=%u held=%d "
	       "readiness_timeout_ms=%u uptime_ms=%u\n",
	       (unsigned int)s, TOKEN_TIMEOUT, backend.held, READY_TIMEOUT_MS, (unsigned int)t0);
	CHECK(backend.held && drv.writes == writes);

	CHECK(expect(engine, CE_EVENT_DROPPED, s, 0));
	int64_t t1 = k_uptime_get();

	/* not before the timeout (QEMU time, not a measurement) */
	CHECK(t1 - t0 >= READY_TIMEOUT_MS);
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, APP_A));
	CHECK(quiet(engine, 2 * VSYNC_MS));
	CHECK(ce_buffer_readiness(engine, APP_A, NULL) == CE_READINESS_TIMED_OUT);
	CHECK(!backend.held);
	CHECK(backend.ready[TOKEN_TIMEOUT] == 0);
	CHECK(drv.writes == writes && on_screen(APP_B, 0));
	CHECK(drv.isr_writes == 0);
	printk("ce: readiness case=timeout verdict=dropped writes=0 on_screen=B\n");
	CHECK(ce_set_readiness_timeout(engine, 0) == CE_OK);
	return true;
}

/* A frame without a token afterwards: written by commit, presented. */
static bool after(ce_engine *engine)
{
	uint64_t s = 0;

	CHECK(ce_begin_write(engine, APP_A) == CE_OK);
	CHECK(ce_finish_write(engine, APP_A) == CE_OK);
	CHECK(present2(engine, APP_A, SAFETY_0, &s) == CE_OK);
	CHECK(!backend.held);
	CHECK(expect(engine, CE_EVENT_PRESENTED, s, 0));
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, APP_B));
	CHECK(quiet(engine, 2 * VSYNC_MS));
	CHECK(on_screen(APP_A, 0));
	printk("ce: readiness after verdict=presented on_screen=A\n");
	return true;
}

bool twoplane_ready_run(void)
{
	ce_engine *engine = start();
	bool ok = engine != NULL && case_ready(engine) && case_failed(engine) &&
		  case_timeout(engine) && after(engine);

	k_timer_stop(&dma_timer);
	k_timer_stop(&vsync_timer);
	if (ok) {
		printk("ce: readiness summary writes=%u isr_writes=%u vsyncs=%u dma_done=%u\n",
		       drv.writes, drv.isr_writes, drv.vsyncs, dma_fired);
	}
	return ok;
}
