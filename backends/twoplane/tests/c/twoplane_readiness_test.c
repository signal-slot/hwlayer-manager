/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Host test of the two-plane backend's readiness hooks
 * (ce_twoplane_readiness_ops, ce_twoplane_token_ready) behind a fake driver,
 * through the engine's C API with ce_set_readiness_ops.
 *
 * The fake driver is the one of twoplane_test.c, cut down, with a write
 * log: every call that writes the planes is logged with whether it was made
 * from the fake's interrupt (the vsync callback, or the producer's DMA-done
 * interrupt the test simulates around ce_twoplane_token_ready). A frame
 * start copies the shadow registers to the active ones when a commit waits.
 *
 * Usage: twoplane_readiness_test CASE, with CASE one of ready, never_ready,
 * failed, token_reused_after_release, failed_after_flag_set. Exit status 0
 * means every check of the case passed.
 */
#include "ce_twoplane.h"
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); \
			return 1; \
		} \
	} while (0)

enum { WIDTH = 800, HEIGHT = 480 };

/* Buffer ids. */
enum {
	APP_A = 1,
	APP_B = 2,
	SAFETY_0 = 10, /* the driver's first safety buffer */
	SAFETY_1 = 11, /* the driver's second safety buffer */
};

/* ---- The fake driver, with a write log ---- */

struct regs {
	struct ce_twoplane_buf app;
	bool app_on;
	unsigned safety; /* index into fake.safety_mem */
};

struct write {
	char kind;       /* 'S' set_app_buffer, 'E' enable_app_plane, 'F' safety_flip */
	uintptr_t value; /* S: the address; E: on or off */
	bool in_isr;
};

static struct fake {
	struct regs shadow;
	struct regs active;
	uint32_t commits;
	uint32_t latched;
	bool in_isr;
	struct write log[64];
	unsigned writes;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	unsigned lock_depth;
	unsigned max_lock_depth;
	bool bad_unlock;
	bool isr_deferred;
	unsigned wakes;
	uint32_t safety_mem[2][16];
} fake;

static uint32_t app_mem[2][16];

static void run_isr(void)
{
	if (fake.cb == NULL) {
		return;
	}
	if (fake.lock_depth > 0) {
		fake.isr_deferred = true; /* masked: runs at irq_unlock */
		return;
	}
	fake.in_isr = true;
	fake.cb(&fake, fake.cb_user);
	fake.in_isr = false;
}

static void frame_start(void)
{
	if (fake.latched != fake.commits) {
		fake.active = fake.shadow;
		fake.latched = fake.commits;
	}
	run_isr();
}

static void wrote(char kind, uintptr_t value)
{
	if (fake.writes < sizeof(fake.log) / sizeof(fake.log[0])) {
		fake.log[fake.writes] = (struct write){kind, value, fake.in_isr};
	}
	fake.writes++;
	fake.commits++;
}

static bool hw_app_format_ok(uint32_t format)
{
	return format == CE_FORMAT_RGB565 || format == CE_FORMAT_XRGB8888 ||
	       format == CE_FORMAT_ARGB8888;
}

static int hw_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	(void)dev;
	fake.shadow.app = *buf;
	wrote('S', buf->pa);
	return 0;
}

static int hw_enable_app_plane(const void *dev, bool enable)
{
	(void)dev;
	fake.shadow.app_on = enable;
	wrote('E', enable);
	return 0;
}

static int hw_safety_flip(const void *dev)
{
	(void)dev;
	fake.shadow.safety ^= 1u;
	wrote('F', fake.shadow.safety);
	return 0;
}

static void *hw_safety_buffer(const void *dev, uint32_t *width, uint32_t *height,
			      uint32_t *stride_bytes)
{
	(void)dev;
	*width = WIDTH;
	*height = HEIGHT;
	*stride_bytes = WIDTH * 4;
	return fake.safety_mem[fake.shadow.safety ^ 1u];
}

static void *hw_safety_front(const void *dev)
{
	(void)dev;
	return fake.safety_mem[fake.active.safety];
}

static int hw_safety_premultiplied(const void *dev, bool on)
{
	(void)dev;
	(void)on;
	return 0;
}

static uint32_t hw_commit_count(const void *dev)
{
	(void)dev;
	return fake.commits;
}

static uint32_t hw_latched_count(const void *dev)
{
	(void)dev;
	return fake.latched;
}

static void hw_set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	(void)dev;
	fake.cb = cb;
	fake.cb_user = user;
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

/* ---- The port and the integrator's buffer table ---- */

static struct ce_twoplane_record table[4];

static unsigned int port_irq_lock(void)
{
	unsigned int key = fake.lock_depth++;

	if (fake.lock_depth > fake.max_lock_depth) {
		fake.max_lock_depth = fake.lock_depth;
	}
	return key;
}

static void port_irq_unlock(unsigned int key)
{
	if (fake.lock_depth == 0 || key != fake.lock_depth - 1) {
		fake.bad_unlock = true;
		return;
	}
	fake.lock_depth = key;
	if (fake.lock_depth == 0 && fake.isr_deferred) {
		fake.isr_deferred = false;
		run_isr();
	}
}

static void port_wake(void *arg)
{
	(void)arg;
	fake.wakes++;
}

static const struct ce_twoplane_record *port_lookup(void *arg, uint32_t id)
{
	(void)arg;
	for (size_t i = 0; i < sizeof(table) / sizeof(table[0]); i++) {
		if (table[i].id == id) {
			return &table[i];
		}
	}
	return NULL;
}

static bool port_device_ready(const void *dev)
{
	(void)dev;
	return true;
}

static const struct ce_twoplane_port port = {
	.irq_lock = port_irq_lock,
	.irq_unlock = port_irq_unlock,
	.wake = port_wake,
	.wake_arg = NULL,
	.lookup = port_lookup,
	.lookup_arg = NULL,
	.device_ready = port_device_ready,
};

static struct ce_twoplane_record make_record(uint32_t id, uintptr_t pa, uint32_t format)
{
	uint32_t bpp = format == CE_FORMAT_RGB565 ? 2 : 4;

	return (struct ce_twoplane_record){.id = id,
					   .seq = 1,
					   .pa = pa,
					   .width = WIDTH,
					   .height = HEIGHT,
					   .stride_bytes = WIDTH * bpp,
					   .format = format};
}

/* ---- The engine ---- */

static struct ce_twoplane backend;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer,
		.source = {0, 0, WIDTH, HEIGHT},
		.destination = {0, 0, WIDTH, HEIGHT},
		.z_order = z,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static ce_status present2(uint32_t app, uint32_t safety, uint64_t *submission)
{
	ce_layer layers[2] = {layer(safety, 10, CE_BLEND_PREMULTIPLIED),
			      layer(app, 0, CE_BLEND_OPAQUE)};
	ce_frame frame = {.layers = layers, .layer_count = 2, .output = 0};

	return ce_present(engine, &frame, submission, NULL);
}

/* The next event is kind for submission (or, for a release, buffer). */
static bool next_is(uint8_t kind, uint64_t submission, uint32_t buffer)
{
	ce_event e;
	int32_t rc = ce_poll_event(engine, &e);

	if (rc != 1) {
		fprintf(stderr, "  expected event %u, ce_poll_event gave %d\n", kind, rc);
		return false;
	}
	if (e.kind != kind || (kind == CE_EVENT_RELEASED ? e.buffer != buffer
							   : e.submission != submission)) {
		fprintf(stderr, "  expected event %u/%llu/%u, got %u/%llu/%u\n", kind,
			(unsigned long long)submission, buffer, e.kind,
			(unsigned long long)e.submission, e.buffer);
		return false;
	}
	return true;
}

static bool no_event(void)
{
	ce_event e;
	int32_t rc = ce_poll_event(engine, &e);

	if (rc != 0) {
		fprintf(stderr, "  expected no event, got %d (kind %u, submission %llu)\n", rc,
			e.kind, (unsigned long long)e.submission);
	}
	return rc == 0;
}

static unsigned isr_writes(void)
{
	unsigned n = 0;

	for (unsigned i = 0; i < fake.writes && i < sizeof(fake.log) / sizeof(fake.log[0]); i++) {
		n += fake.log[i].in_isr;
	}
	return n;
}

/* The producer's DMA-done interrupt reports token complete. */
static int dma_done_isr(uint64_t token)
{
	unsigned before = fake.writes;

	fake.in_isr = true;
	int rc = ce_twoplane_token_ready(&backend, token);

	fake.in_isr = false;
	CHECK(rc == 0);
	CHECK(fake.writes == before); /* a flag and a wake-up, no register write */
	return 0;
}

/*
 * The backend, an engine on it with the readiness hooks, and APP_A with
 * SAFETY_0 on screen (latched and presented), the write log then emptied.
 * APP_B is ready for a frame finished with a token.
 */
static int start(void)
{
	static const struct {
		uint32_t id;
		uint32_t format;
	} buffers[] = {
		{APP_A, CE_FORMAT_RGB565},
		{APP_B, CE_FORMAT_RGB565},
		{SAFETY_0, CE_FORMAT_ARGB8888},
		{SAFETY_1, CE_FORMAT_ARGB8888},
	};
	uint64_t s;

	memset(&fake, 0, sizeof(fake));
	table[0] = make_record(APP_A, (uintptr_t)app_mem[0], CE_FORMAT_RGB565);
	table[1] = make_record(APP_B, (uintptr_t)app_mem[1], CE_FORMAT_RGB565);
	table[2] = make_record(SAFETY_0, (uintptr_t)fake.safety_mem[0], CE_FORMAT_ARGB8888);
	table[3] = make_record(SAFETY_1, (uintptr_t)fake.safety_mem[1], CE_FORMAT_ARGB8888);

	CHECK(ce_twoplane_init(&backend, &hw, &port, &fake) == 0);
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	CHECK(engine != NULL);
	CHECK(CE_SET_READINESS_OPS(engine, &ce_twoplane_readiness_ops) == CE_OK);
	for (size_t i = 0; i < sizeof(buffers) / sizeof(buffers[0]); i++) {
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, WIDTH, HEIGHT, buffers[i].format};

		CHECK(ce_register_buffer(engine, buffers[i].id, &info) == CE_OK);
		CHECK(ce_finish_write(engine, buffers[i].id) == CE_OK);
	}
	CHECK(present2(APP_A, SAFETY_0, &s) == CE_OK);
	CHECK(fake.writes == 2); /* set APP_A, enable */
	frame_start();
	CHECK(next_is(CE_EVENT_PRESENTED, s, 0));
	CHECK(no_event());
	CHECK(fake.active.app.pa == (uintptr_t)app_mem[0] && fake.active.app_on);
	fake.writes = 0;
	return 0;
}

/* The producer draws APP_B again and hands it over before its DMA is done. */
static int hand_over_b(uint64_t token)
{
	CHECK(ce_begin_write(engine, APP_B) == CE_OK);
	CHECK(ce_finish_write_ready(engine, APP_B, token) == CE_OK);
	return 0;
}

static bool a_on_screen(void)
{
	return fake.active.app.pa == (uintptr_t)app_mem[0] &&
	       fake.shadow.app.pa == (uintptr_t)app_mem[0] && fake.active.app_on;
}

static bool port_misused(void)
{
	bool bad = fake.lock_depth != 0 || fake.max_lock_depth > 1 || fake.bad_unlock ||
		   fake.isr_deferred;

	if (bad) {
		fprintf(stderr, "port misused: depth %u max %u bad_unlock %d deferred %d\n",
			fake.lock_depth, fake.max_lock_depth, fake.bad_unlock, fake.isr_deferred);
	}
	return bad;
}

/* ---- The cases ---- */

/* A token pending, then its flag set, then poll: the planes are written, then
 * presented.
 */
static int ready(void)
{
	const uint64_t token = 3;
	uint64_t s;
	int32_t state;

	CHECK(start() == 0);
	/* tokens the table cannot hold are refused, never ignored */
	CHECK(ce_twoplane_readiness_ops.set_readiness(&backend, APP_B, CE_TWOPLANE_READY_SLOTS) ==
	      CE_ERR_BACKEND_REJECTED);
	CHECK(ce_twoplane_readiness_ops.set_readiness(&backend, APP_B, 0) ==
	      CE_ERR_BACKEND_REJECTED);
	CHECK(ce_twoplane_token_ready(&backend, 0) == -CE_TWOPLANE_EINVAL);
	CHECK(ce_twoplane_token_ready(&backend, CE_TWOPLANE_READY_SLOTS) == -CE_TWOPLANE_EINVAL);

	CHECK(hand_over_b(token) == 0);
	CHECK(present2(APP_B, SAFETY_0, &s) == CE_OK);
	/* held: nothing written for a frame still waiting on its token */
	CHECK(backend.held && backend.held_sub == s);
	CHECK(fake.writes == 0);
	CHECK(no_event());
	frame_start();
	CHECK(no_event());
	CHECK(fake.writes == 0 && a_on_screen());

	/* the DMA-done interrupt: a flag and a wake-up */
	unsigned wakes = fake.wakes;

	CHECK(dma_done_isr(token) == 0);
	CHECK(fake.wakes == wakes + 1);
	CHECK(backend.ready[token] != 0);
	CHECK(fake.writes == 0);

	/* the engine's poll writes it, on the engine's thread */
	CHECK(no_event());
	CHECK(!backend.held);
	CHECK(fake.writes == 1);
	CHECK(fake.log[0].kind == 'S' && fake.log[0].value == (uintptr_t)app_mem[1]);
	CHECK(fake.active.app.pa == (uintptr_t)app_mem[0]); /* not latched yet */

	frame_start();
	CHECK(next_is(CE_EVENT_PRESENTED, s, 0));
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_A));
	CHECK(no_event());
	CHECK(fake.active.app.pa == (uintptr_t)app_mem[1]);
	state = ce_buffer_readiness(engine, APP_B, NULL);
	CHECK(state == CE_READINESS_NONE);
	/* the latch cleared the token's flag for its next use */
	CHECK(backend.ready[token] == 0);
	CHECK(isr_writes() == 0);
	return 0;
}

/* ce_set_readiness_timeout plus ce_advance_time: dropped, no register write,
 * the old frame stays.
 */
static int never_ready(void)
{
	const uint64_t token = 4;
	uint64_t s;

	CHECK(start() == 0);
	CHECK(ce_set_readiness_timeout(engine, 5) == CE_OK);
	CHECK(ce_advance_time(engine, 100) == CE_OK);
	CHECK(hand_over_b(token) == 0);
	CHECK(present2(APP_B, SAFETY_0, &s) == CE_OK);
	CHECK(backend.held && fake.writes == 0);

	CHECK(ce_advance_time(engine, 102) == CE_OK);
	CHECK(no_event());
	frame_start();
	CHECK(no_event());
	CHECK(backend.held && fake.writes == 0);

	CHECK(ce_advance_time(engine, 110) == CE_OK);
	CHECK(next_is(CE_EVENT_DROPPED, s, 0));
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_B));
	CHECK(no_event());
	CHECK(ce_buffer_readiness(engine, APP_B, NULL) == CE_READINESS_TIMED_OUT);
	CHECK(!backend.held);
	CHECK(backend.ready[token] == 0);

	/* the DMA finishing late changes nothing on screen */
	CHECK(dma_done_isr(token) == 0);
	CHECK(no_event());
	frame_start();
	CHECK(no_event());
	CHECK(fake.writes == 0 && a_on_screen());
	CHECK(isr_writes() == 0);
	return 0;
}

/* ce_readiness_failed: dropped, no register write. */
static int failed(void)
{
	const uint64_t token = 5;
	uint64_t s;

	CHECK(start() == 0);
	CHECK(hand_over_b(token) == 0);
	CHECK(present2(APP_B, SAFETY_1, &s) == CE_OK);
	CHECK(backend.held && fake.writes == 0);

	CHECK(ce_readiness_failed(engine, token) == 1);
	CHECK(!backend.held);
	CHECK(next_is(CE_EVENT_DROPPED, s, 0));
	/* its buffers nothing else uses: APP_B and SAFETY_1 */
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_B));
	CHECK(next_is(CE_EVENT_RELEASED, 0, SAFETY_1));
	CHECK(no_event());
	CHECK(ce_buffer_readiness(engine, APP_B, NULL) == CE_READINESS_FAILED);

	CHECK(dma_done_isr(token) == 0);
	CHECK(no_event());
	frame_start();
	CHECK(no_event());
	/* neither plane was written: no flip either */
	CHECK(fake.writes == 0 && a_on_screen());
	CHECK(fake.active.safety == 0);
	CHECK(isr_writes() == 0);
	return 0;
}

/* The same token value used for a later frame after the first was released:
 * the slot starts unset, and the stale flag does not let the new frame
 * through.
 */
static int token_reused_after_release(void)
{
	const uint64_t token = 6;
	uint64_t s1, s2, s3;

	CHECK(start() == 0);
	/* first use: APP_B waits on the token, which completes */
	CHECK(hand_over_b(token) == 0);
	CHECK(present2(APP_B, SAFETY_0, &s1) == CE_OK);
	CHECK(dma_done_isr(token) == 0);
	CHECK(no_event());
	frame_start();
	CHECK(next_is(CE_EVENT_PRESENTED, s1, 0));
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_A));
	CHECK(no_event());

	/* APP_A again, without a token: APP_B is released */
	CHECK(present2(APP_A, SAFETY_0, &s2) == CE_OK);
	frame_start();
	CHECK(next_is(CE_EVENT_PRESENTED, s2, 0));
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_B));
	CHECK(no_event());
	CHECK(a_on_screen());

	/* second use of the same value, for APP_B drawn again: the flag the
	 * first use set does not count */
	CHECK(backend.ready[token] == 0);
	CHECK(hand_over_b(token) == 0);
	fake.writes = 0;
	CHECK(present2(APP_B, SAFETY_0, &s3) == CE_OK);
	CHECK(backend.held && backend.held_sub == s3);
	CHECK(no_event());
	frame_start();
	CHECK(no_event());
	CHECK(fake.writes == 0 && a_on_screen());

	/* its own completion lets it through */
	CHECK(dma_done_isr(token) == 0);
	CHECK(no_event());
	CHECK(fake.writes == 1 && fake.log[0].kind == 'S' &&
	      fake.log[0].value == (uintptr_t)app_mem[1]);
	frame_start();
	CHECK(next_is(CE_EVENT_PRESENTED, s3, 0));
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_A));
	CHECK(no_event());
	CHECK(backend.ready[token] == 0);
	CHECK(isr_writes() == 0);
	return 0;
}

/*
 * The flag is set, but ce_readiness_failed comes before any poll: the
 * engine's own poll (it collects latches before it drops a frame) writes
 * the frame, and the engine then drops it. Its latch is never reported and
 * the next poll writes the planes back to what the engine has on screen.
 */
static int failed_after_flag_set(void)
{
	const uint64_t token = 7;
	uint64_t s;

	CHECK(start() == 0);
	CHECK(hand_over_b(token) == 0);
	CHECK(present2(APP_B, SAFETY_0, &s) == CE_OK);
	CHECK(dma_done_isr(token) == 0);
	CHECK(fake.writes == 0);

	CHECK(ce_readiness_failed(engine, token) == 1);
	CHECK(fake.writes == 1); /* written by the engine's poll before the drop */
	CHECK(next_is(CE_EVENT_DROPPED, s, 0));
	CHECK(next_is(CE_EVENT_RELEASED, 0, APP_B));
	CHECK(no_event()); /* this poll writes APP_A back */
	CHECK(fake.writes == 2 && fake.log[1].kind == 'S' &&
	      fake.log[1].value == (uintptr_t)app_mem[0]);
	frame_start();
	CHECK(no_event()); /* no latch reported for the dropped frame */
	CHECK(a_on_screen());
	CHECK(!backend.pending && !backend.restore);

	/* and the backend goes on as before, APP_B drawn again */
	CHECK(ce_begin_write(engine, APP_B) == CE_OK);
	CHECK(ce_finish_write(engine, APP_B) == CE_OK);
	CHECK(present2(APP_B, SAFETY_1, &s) == CE_OK);
	frame_start();
	CHECK(next_is(CE_EVENT_PRESENTED, s, 0));
	CHECK(fake.active.app.pa == (uintptr_t)app_mem[1] && fake.active.safety == 1);
	CHECK(isr_writes() == 0);
	return 0;
}

int main(int argc, char **argv)
{
	static const struct {
		const char *name;
		int (*run)(void);
	} cases[] = {
		{"ready", ready},
		{"never_ready", never_ready},
		{"failed", failed},
		{"token_reused_after_release", token_reused_after_release},
		{"failed_after_flag_set", failed_after_flag_set},
	};

	CHECK(CE_ABI_CHECK());
	CHECK(argc == 2);
	for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
		if (strcmp(argv[1], cases[i].name) == 0) {
			if (cases[i].run() != 0 || port_misused()) {
				fprintf(stderr, "FAILED %s\n", cases[i].name);
				return 1;
			}
			printf("ok %s\n", cases[i].name);
			return 0;
		}
	}
	fprintf(stderr, "unknown case %s\n", argv[1]);
	return 2;
}
