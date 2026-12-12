/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Readiness app (README.md): the two-plane backend's readiness wait on the
 * Verdin AM62P MCU R5F, with no display. The backend
 * (backends/twoplane/ce_twoplane.c, compiled as it is) runs behind the stub
 * driver of hw_stub.c, with its readiness hooks registered
 * (CE_SET_READINESS_OPS). A 16 ms k_timer is the vsync. The engine thread
 * (main) feeds k_uptime_get() to ce_advance_time, polls the engine and
 * waits on the backend's wake-up semaphore between polls.
 *
 * The cases are those of the QEMU readiness scenario
 * (tests/zephyr/qemu_engine/src/twoplane_ready.c): ready, failed, timeout,
 * then a frame without a token. The readiness signal comes from a one-shot
 * k_timer (its expiry function runs in the system timer's interrupt) or
 * from a second, cooperative thread, as separate scenes; each timed case
 * runs TEST_REPS times. The R5F PMU cycle counter (ccnt.h) stamps the
 * signal, the engine thread's wait returning after it, and the plane write
 * or the drop that follows.
 *
 * Output (README.md, "Output"): READINESS, CLOCK, TIME and SCENE lines, a
 * STACK line and one RESULT line. Nothing here touches a register other
 * than the PMU's; nothing is drawn. Not a display result.
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#include <stdbool.h>
#include <stdint.h>

#include "composition_engine.h"
#include "ce_twoplane.h"
#include "ccnt.h"
#include "hw_stub.h"

#ifndef TEST_REPS
#define TEST_REPS 32
#endif

enum { WIDTH = HW_STUB_WIDTH, HEIGHT = HW_STUB_HEIGHT, VSYNC_MS = 16 };
/* Engine timeouts, in milliseconds of k_uptime_get() (the engine's ticks). */
enum { LATCH_TIMEOUT_MS = 200, READY_TIMEOUT_MS = 50 };
/* The signal comes SET_DELAY_MS + (rep % SET_DELAY_SPREAD) ms after the
 * present, so that it falls at different points of the 16 ms vsync period.
 */
enum { SET_DELAY_MS = 20, SET_DELAY_SPREAD = 7 };
/* How long to wait for an expected event; the engine thread's wait between
 * polls when nothing wakes it.
 */
enum { EVENT_WAIT_MS = 400, WAKE_POLL_MS = 2 };
/* The window the PMU's rate is measured over, against the system timer. */
enum { CLOCK_WINDOW_MS = 100 };

/* Buffer ids. */
enum { APP_A = 1, APP_B = 2, SAFETY_0 = 10, SAFETY_1 = 11 };
/* Tokens: indexes into the backend's flag table, one per case. */
enum { TOKEN_READY = 3, TOKEN_FAILED = 5, TOKEN_TIMEOUT = 7 };

static unsigned int checks_failed;

#define CHECK(cond)                                                            \
	do {                                                                   \
		if (!(cond)) {                                                 \
			printk("FAIL %d %s\n", __LINE__, #cond);               \
			checks_failed++;                                       \
			return false;                                          \
		}                                                              \
	} while (0)

/* ---- The port: Zephyr's interrupt lock and a semaphore as wake-up ----- */

static K_SEM_DEFINE(wake_sem, 0, 1);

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
	return dev == &hw_stub;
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

static _Alignas(CE_ENGINE_ALIGN) unsigned char engine_storage[CE_ENGINE_SIZE];

/* ---- The vsync ------------------------------------------------------ */

static void vsync_isr(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	hw_stub_vsync();
}

static K_TIMER_DEFINE(vsync_timer, vsync_isr, NULL);

/* ---- The readiness signal ------------------------------------------- */

enum { SIG_READY = 0, SIG_FAILED = 1 };

/* One signal per repetition. Written by the signaller (interrupt or second
 * thread) and read by the engine thread; armed by the engine thread before
 * the signaller is started.
 */
static struct {
	uint32_t kind;
	uint32_t token;
	volatile uint32_t t_set;      /* PMCCNTR just before the signal */
	volatile uint32_t tb_set;     /* k_cycle_get_32 (25 MHz) just before t_set */
	volatile bool set_done;       /* t_set is valid */
	volatile uint32_t failed_req; /* SIG_FAILED: the token, for the engine thread */
	volatile int rc;              /* ce_twoplane_token_ready's return */
	volatile bool in_isr;
	volatile uint32_t writes_before;
	volatile uint32_t writes_after;
	volatile uint32_t fired;
	volatile uint32_t t_wake;     /* PMCCNTR as the engine thread's wait returned */
	volatile uint32_t tb_wake;    /* k_cycle_get_32 just after t_wake */
	volatile bool wake_seen;
} sig;

/* The signal itself, in the k_timer interrupt or in the second thread.
 * ready: the backend's interrupt-safe ce_twoplane_token_ready (a flag and
 * the wake-up, nothing else). failed: the engine is not thread safe, so
 * the signaller only hands the token to the engine thread and gives the
 * same wake-up; the engine thread calls ce_readiness_failed.
 */
static void signal_now(void)
{
	sig.writes_before = hw_stub.writes;
	sig.in_isr = k_is_in_isr();
	sig.tb_set = k_cycle_get_32();
	sig.t_set = ccnt_read();
	if (sig.kind == SIG_FAILED) {
		sig.failed_req = sig.token;
	}
	sig.set_done = true;
	compiler_barrier();
	if (sig.kind == SIG_READY) {
		sig.rc = ce_twoplane_token_ready(&backend, sig.token);
	} else {
		k_sem_give(&wake_sem);
		sig.rc = 0;
	}
	sig.writes_after = hw_stub.writes;
	sig.fired++;
}

static void set_timer_isr(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	signal_now();
}

static K_TIMER_DEFINE(set_timer, set_timer_isr, NULL);

/* The second thread: cooperative and above main, so that the engine thread
 * cannot run between the stamp and the signal.
 */
static K_SEM_DEFINE(setter_go, 0, 1);
static volatile uint32_t setter_delay_ms;

static void setter_entry(void *a, void *b, void *c)
{
	ARG_UNUSED(a);
	ARG_UNUSED(b);
	ARG_UNUSED(c);
	for (;;) {
		(void)k_sem_take(&setter_go, K_FOREVER);
		k_msleep((int32_t)setter_delay_ms);
		signal_now();
	}
}

K_THREAD_DEFINE(setter_tid, 1024, setter_entry, NULL, NULL, NULL,
		K_PRIO_COOP(CONFIG_NUM_COOP_PRIORITIES - 1), 0, 0);

static void sig_arm(uint32_t kind, uint32_t token)
{
	sig.kind = kind;
	sig.token = token;
	sig.set_done = false;
	sig.failed_req = 0;
	sig.rc = -1;
	sig.wake_seen = false;
	sig.fired = 0;
}

static void sig_start(bool from_isr, unsigned int rep)
{
	uint32_t delay = SET_DELAY_MS + rep % SET_DELAY_SPREAD;

	if (from_isr) {
		k_timer_start(&set_timer, K_MSEC(delay), K_NO_WAIT);
	} else {
		setter_delay_ms = delay;
		k_sem_give(&setter_go);
	}
}

/* The engine thread's wait on the backend's wake-up. The first return after
 * the signal (set_done read after the wait, then the stamp) is the "wake".
 */
static void wake_wait(int32_t ms)
{
	(void)k_sem_take(&wake_sem, K_MSEC(ms));
	bool post = sig.set_done;

	compiler_barrier();
	uint32_t now = ccnt_read();
	uint32_t tb_now = k_cycle_get_32();

	if (post && !sig.wake_seen) {
		sig.t_wake = now;
		sig.tb_wake = tb_now;
		sig.wake_seen = true;
	}
}

/* ---- Timing --------------------------------------------------------- */

struct stat {
	uint32_t count;
	uint32_t min;
	uint32_t max;
	uint64_t sum;
	/* the same spans on the 25 MHz system timer (k_cycle_get_32), in ticks */
	uint32_t tb_count;
	uint32_t tb_min;
	uint32_t tb_max;
	uint64_t tb_sum;
};

static void stat_add(struct stat *s, uint32_t cycles)
{
	if (s->count == 0 || cycles < s->min) {
		s->min = cycles;
	}
	if (s->count == 0 || cycles > s->max) {
		s->max = cycles;
	}
	s->sum += cycles;
	s->count++;
}

static void stat_add_tb(struct stat *s, uint32_t ticks)
{
	if (s->tb_count == 0 || ticks < s->tb_min) {
		s->tb_min = ticks;
	}
	if (s->tb_count == 0 || ticks > s->tb_max) {
		s->tb_max = ticks;
	}
	s->tb_sum += ticks;
	s->tb_count++;
}

static void stat_print(unsigned int scene, const char *name, const char *metric,
		       const struct stat *s)
{
	uint32_t mean = s->count == 0 ? 0 : (uint32_t)(s->sum / s->count);

	printk("TIME %u %s %s: count %u cycles min %u max %u mean %u ns min %u max %u mean %u\n",
	       scene, name, metric, s->count, s->min, s->max, mean,
	       (uint32_t)ccnt_to_ns(s->min), (uint32_t)ccnt_to_ns(s->max),
	       (uint32_t)ccnt_to_ns(mean));
}

/* "PMU span": the 25 MHz delta of the same spans as the TIME line before it,
 * the mean PMU delta (cycles) of those spans, and PMOVSR (read, then cleared:
 * the bit says the PMU cycle counter wrapped since the previous PMU line).
 */
static void stat_print_tb(unsigned int scene, const char *name, const char *metric,
			  const struct stat *s)
{
	uint32_t pmean = s->count == 0 ? 0 : (uint32_t)(s->sum / s->count);
	uint32_t tmean = s->tb_count == 0 ? 0 : (uint32_t)(s->tb_sum / s->tb_count);

	printk("PMU span %u %s %s: count %u pmu_cycles_mean %u ticks25 min %u max %u mean %u "
	       "tb_count %u pmovsr 0x%08x\n",
	       scene, name, metric, s->count, pmean, s->tb_min, s->tb_max, tmean, s->tb_count,
	       ccnt_pmovsr_take());
}

/* ---- The engine ----------------------------------------------------- */

/* Feeds k_uptime_get to the engine and polls it, waiting on the backend's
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
			return got;
		}
		if (now >= deadline_ms) {
			return 0;
		}
		wake_wait(WAKE_POLL_MS);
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

static uintptr_t app_pa(uint32_t app)
{
	return (uintptr_t)hw_stub_app_mem[app == APP_A ? 0 : 1];
}

/* The stub's active and shadow registers both show app, with this safety
 * buffer.
 */
static bool on_screen(uint32_t app, unsigned int safety)
{
	uintptr_t pa = app_pa(app);

	return hw_stub.active.app_on && hw_stub.active.app.pa == pa &&
	       hw_stub.shadow.app.pa == pa && hw_stub.active.safety == safety;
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

/* The application buffer on screen; each case presents the other one. */
static uint32_t cur_app;

static uint32_t other_app(void)
{
	return cur_app == APP_A ? APP_B : APP_A;
}

/* ---- Scene 1: start ------------------------------------------------- */

static uint32_t clock_measured_hz;

/* PMCCNTR's rate against the system timer (k_cycle_get_32, at
 * sys_clock_hw_cycles_per_sec()) over CLOCK_WINDOW_MS.
 */
static void measure_clock(void)
{
	uint32_t window = (uint32_t)((uint64_t)sys_clock_hw_cycles_per_sec() * CLOCK_WINDOW_MS /
				     1000u);
	uint32_t c0 = k_cycle_get_32();
	uint32_t p0 = ccnt_read();
	uint32_t c1;

	do {
		c1 = k_cycle_get_32();
	} while (c1 - c0 < window);
	uint32_t p1 = ccnt_read();
	uint64_t hz = (uint64_t)(p1 - p0) * sys_clock_hw_cycles_per_sec() / (c1 - c0);

	clock_measured_hz = (uint32_t)hz;
	printk("CLOCK assumed_hz %u measured_hz %u window_ms %u system_timer_hz %u\n",
	       (unsigned int)R5F_CORE_HZ, clock_measured_hz, (unsigned int)CLOCK_WINDOW_MS,
	       (unsigned int)sys_clock_hw_cycles_per_sec());
}

/* "PMU overhead": back-to-back read pairs (end - start, nothing between), for
 * PMCCNTR and for k_cycle_get_32, interrupts not locked: the minimum and the
 * median of OVERHEAD_PAIRS pairs (a histogram, differences above
 * OVERHEAD_BINS - 1 land in the last bin). The timed spans are not corrected
 * with it.
 */
enum { OVERHEAD_PAIRS = 1024, OVERHEAD_BINS = 256 };

static void overhead_line(const char *which, bool pmu)
{
	static uint16_t hist[OVERHEAD_BINS];
	uint32_t min = UINT32_MAX;

	for (unsigned int i = 0; i < OVERHEAD_BINS; i++) {
		hist[i] = 0;
	}
	for (unsigned int i = 0; i < OVERHEAD_PAIRS; i++) {
		uint32_t a = pmu ? ccnt_read() : k_cycle_get_32();
		uint32_t b = pmu ? ccnt_read() : k_cycle_get_32();
		uint32_t d = b - a;

		if (d < min) {
			min = d;
		}
		hist[d < OVERHEAD_BINS ? d : OVERHEAD_BINS - 1]++;
	}
	uint32_t seen = 0;
	uint32_t median = 0;

	for (unsigned int i = 0; i < OVERHEAD_BINS; i++) {
		seen += hist[i];
		if (seen * 2 >= OVERHEAD_PAIRS) {
			median = i;
			break;
		}
	}
	printk("PMU overhead %s: pairs %u min %u median %u unit %s\n", which,
	       (unsigned int)OVERHEAD_PAIRS, min, median, pmu ? "pmu_cycles" : "ticks25");
}

/* "PMU calib": k_busy_wait(CALIB_US) timed with both counters; f_core_hz =
 * pmu_cycles * system_timer_hz / ticks25 (integer, rounded down). The
 * span includes one read of each counter. Not the CLOCK line's window.
 */
enum { CALIB_US = 10000, CALIB_SPANS = 3 };

static void calib_lines(void)
{
	for (unsigned int i = 0; i < CALIB_SPANS; i++) {
		uint32_t b0 = k_cycle_get_32();
		uint32_t p0 = ccnt_read();

		k_busy_wait(CALIB_US);

		uint32_t p1 = ccnt_read();
		uint32_t b1 = k_cycle_get_32();
		uint32_t ticks = b1 - b0;
		uint32_t cycles = p1 - p0;
		uint32_t hz = ticks == 0 ? 0
			: (uint32_t)((uint64_t)cycles * sys_clock_hw_cycles_per_sec() / ticks);

		printk("PMU calib %u: busy_wait_us %u ticks25 %u pmu_cycles %u f_core_hz %u "
		       "pmovsr 0x%08x\n",
		       i + 1, (unsigned int)CALIB_US, ticks, cycles, hz, ccnt_pmovsr_take());
	}
}

static bool scene_start(ce_engine **out)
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

	/* the cycle counter counts */
	uint32_t p0 = ccnt_read();

	k_busy_wait(10);
	CHECK(ccnt_read() != p0);
	measure_clock();
	overhead_line("pmccntr", true);
	overhead_line("k_cycle_get_32", false);
	calib_lines();
	CHECK(clock_measured_hz != 0);

	CHECK(CE_ABI_CHECK());
	table[0] = make_record(APP_A, app_pa(APP_A), CE_FORMAT_XRGB8888);
	table[1] = make_record(APP_B, app_pa(APP_B), CE_FORMAT_XRGB8888);
	table[2] = make_record(SAFETY_0, (uintptr_t)hw_stub_safety_mem[0], CE_FORMAT_ARGB8888);
	table[3] = make_record(SAFETY_1, (uintptr_t)hw_stub_safety_mem[1], CE_FORMAT_ARGB8888);

	CHECK(ce_twoplane_init(&backend, &hw_stub_ops, &port, &hw_stub) == 0);
	ce_engine *engine =
		ce_engine_init(engine_storage, sizeof(engine_storage), &ce_twoplane_ops, &backend);

	CHECK(engine != NULL);
	CHECK(CE_SET_READINESS_OPS(engine, &ce_twoplane_readiness_ops) == CE_OK);
	CHECK(ce_set_latch_timeout(engine, LATCH_TIMEOUT_MS) == CE_OK);
	for (size_t i = 0; i < ARRAY_SIZE(buffers); i++) {
		const ce_buffer_info info = { CE_MODIFIER_LINEAR, WIDTH, HEIGHT,
					      buffers[i].format };

		CHECK(ce_register_buffer(engine, buffers[i].id, &info) == CE_OK);
		CHECK(ce_finish_write(engine, buffers[i].id) == CE_OK);
	}
	/* Tokens the flag table cannot hold are refused, never ignored. */
	CHECK(ce_twoplane_readiness_ops.set_readiness(&backend, APP_B, CE_TWOPLANE_READY_SLOTS) ==
	      CE_ERR_BACKEND_REJECTED);
	CHECK(ce_twoplane_token_ready(&backend, 0) == -CE_TWOPLANE_EINVAL);

	k_timer_start(&vsync_timer, K_MSEC(VSYNC_MS), K_MSEC(VSYNC_MS));
	CHECK(present2(engine, APP_A, SAFETY_0, &s) == CE_OK);
	CHECK(expect(engine, CE_EVENT_PRESENTED, s, 0));
	CHECK(on_screen(APP_A, 0));
	cur_app = APP_A;
	*out = engine;
	return true;
}

/* ---- Scenes 2 and 3: ready ------------------------------------------ */

/* Token pending, frame held, nothing written; the signal sets the flag; the
 * engine thread's poll writes the application plane; the vsync latches it:
 * presented, the old buffer released, the flag cleared.
 */
static bool ready_rep(ce_engine *engine, bool from_isr, unsigned int rep, struct stat *to_wake,
		      struct stat *to_write)
{
	const uint32_t next = other_app();
	uint64_t s = 0;
	ce_event e;

	CHECK(ce_begin_write(engine, next) == CE_OK);
	CHECK(ce_finish_write_ready(engine, next, TOKEN_READY) == CE_OK);
	CHECK(ce_buffer_readiness(engine, next, NULL) == CE_READINESS_PENDING);

	const uint32_t writes = hw_stub.writes;

	CHECK(present2(engine, next, SAFETY_0, &s) == CE_OK);
	CHECK(backend.held && backend.held_sub == s);
	CHECK(hw_stub.writes == writes);

	sig_arm(SIG_READY, TOKEN_READY);
	sig_start(from_isr, rep);
	CHECK(wait_event(engine, &e, k_uptime_get() + EVENT_WAIT_MS) == 1);
	CHECK(sig.fired == 1 && sig.rc == 0);
	CHECK(sig.in_isr == from_isr);
	/* the signal set a flag and woke the engine thread, nothing more */
	CHECK(sig.writes_after == sig.writes_before);
	CHECK(sig.writes_before == writes);
	CHECK(e.kind == CE_EVENT_PRESENTED && e.submission == s);
	CHECK(!backend.held);
	CHECK(hw_stub.writes == writes + 1); /* set_app_buffer, from poll_event */
	CHECK(sig.wake_seen);

	const uint32_t d_wake = sig.t_wake - sig.t_set;
	const uint32_t d_write = hw_stub.last_app_write_ccnt - sig.t_set;
	const uint32_t tb_wake = sig.tb_wake - sig.tb_set;
	const uint32_t tb_write = hw_stub.last_app_write_tb - sig.tb_set;

	CHECK((int32_t)d_wake >= 0 && (int32_t)d_write > 0);
	CHECK(on_screen(next, 0));
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, cur_app));
	CHECK(ce_buffer_readiness(engine, next, NULL) == CE_READINESS_NONE);
	/* the latch cleared the flag for the token's next use */
	CHECK(backend.ready[TOKEN_READY] == 0);
	CHECK(hw_stub.isr_writes == 0);
	stat_add(to_wake, d_wake);
	stat_add(to_write, d_write);
	stat_add_tb(to_wake, tb_wake);
	stat_add_tb(to_write, tb_write);
	cur_app = next;
	return true;
}

/* ---- Scenes 4 and 5: failed ----------------------------------------- */

/* Token pending, frame held; the signaller reports the failure, the engine
 * thread calls ce_readiness_failed: dropped, its buffers released, no plane
 * written.
 */
static bool failed_rep(ce_engine *engine, bool from_isr, unsigned int rep, struct stat *to_wake,
		       struct stat *to_drop)
{
	const uint32_t next = other_app();
	uint64_t s = 0;
	ce_event e;

	CHECK(ce_begin_write(engine, next) == CE_OK);
	CHECK(ce_finish_write_ready(engine, next, TOKEN_FAILED) == CE_OK);

	const uint32_t writes = hw_stub.writes;

	CHECK(present2(engine, next, SAFETY_1, &s) == CE_OK);
	CHECK(backend.held && backend.held_sub == s && hw_stub.writes == writes);

	sig_arm(SIG_FAILED, TOKEN_FAILED);
	sig_start(from_isr, rep);

	const int64_t deadline = k_uptime_get() + EVENT_WAIT_MS;

	while (!sig.wake_seen) {
		int64_t now = k_uptime_get();

		CHECK(now < deadline);
		CHECK(ce_advance_time(engine, (uint64_t)now) == CE_OK);
		/* held: nothing to report while the token is pending */
		CHECK(ce_poll_event(engine, &e) == 0);
		wake_wait(WAKE_POLL_MS);
	}
	CHECK(sig.failed_req == TOKEN_FAILED && sig.in_isr == from_isr);

	int32_t n = ce_readiness_failed(engine, sig.failed_req);

	CHECK(n == 1);
	CHECK(!backend.held);
	CHECK(wait_event(engine, &e, k_uptime_get() + EVENT_WAIT_MS) == 1);

	const uint32_t t_drop = ccnt_read();
	const uint32_t tb_drop = k_cycle_get_32();

	CHECK(e.kind == CE_EVENT_DROPPED && e.submission == s);

	/* its buffers that nothing else uses, in either order */
	bool rel_app = false;
	bool rel_safety = false;

	for (int i = 0; i < 2; i++) {
		CHECK(wait_event(engine, &e, k_uptime_get() + EVENT_WAIT_MS) == 1);
		CHECK(e.kind == CE_EVENT_RELEASED);
		if (e.buffer == next) {
			rel_app = true;
		} else if (e.buffer == SAFETY_1) {
			rel_safety = true;
		}
	}
	CHECK(rel_app && rel_safety);
	CHECK(ce_buffer_readiness(engine, next, NULL) == CE_READINESS_FAILED);
	CHECK(backend.ready[TOKEN_FAILED] == 0);
	/* neither plane written: no set_app_buffer, no flip */
	CHECK(hw_stub.writes == writes && on_screen(cur_app, 0));
	CHECK(hw_stub.isr_writes == 0);

	const uint32_t d_wake = sig.t_wake - sig.t_set;
	const uint32_t d_drop = t_drop - sig.t_set;
	const uint32_t tb_wake = sig.tb_wake - sig.tb_set;
	const uint32_t tb_dropd = tb_drop - sig.tb_set;

	CHECK((int32_t)d_wake >= 0 && (int32_t)d_drop > 0);
	stat_add(to_wake, d_wake);
	stat_add(to_drop, d_drop);
	stat_add_tb(to_wake, tb_wake);
	stat_add_tb(to_drop, tb_dropd);
	return true;
}

/* ---- Scene 6: timeout ----------------------------------------------- */

/* Token never set; the engine's readiness timeout drops the frame. Timed
 * from the present (no signal exists): the drop is due READY_TIMEOUT_MS
 * after the engine time given just before ce_finish_write_ready.
 */
static bool timeout_rep(ce_engine *engine, struct stat *to_drop, int64_t *late_max_ms)
{
	const uint32_t next = other_app();
	uint64_t s = 0;
	ce_event e;

	const int64_t t0 = k_uptime_get();

	CHECK(ce_advance_time(engine, (uint64_t)t0) == CE_OK);
	CHECK(ce_begin_write(engine, next) == CE_OK);
	CHECK(ce_finish_write_ready(engine, next, TOKEN_TIMEOUT) == CE_OK);

	const uint32_t writes = hw_stub.writes;
	const uint32_t c0 = ccnt_read();
	const uint32_t b0 = k_cycle_get_32();

	CHECK(present2(engine, next, SAFETY_0, &s) == CE_OK);
	CHECK(backend.held && hw_stub.writes == writes);
	CHECK(wait_event(engine, &e, k_uptime_get() + EVENT_WAIT_MS) == 1);

	const uint32_t c1 = ccnt_read();
	const uint32_t b1 = k_cycle_get_32();
	const int64_t t1 = k_uptime_get();

	CHECK(e.kind == CE_EVENT_DROPPED && e.submission == s);
	/* not before the timeout */
	CHECK(t1 - t0 >= READY_TIMEOUT_MS);
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, next));
	CHECK(ce_buffer_readiness(engine, next, NULL) == CE_READINESS_TIMED_OUT);
	CHECK(!backend.held);
	CHECK(backend.ready[TOKEN_TIMEOUT] == 0);
	CHECK(hw_stub.writes == writes && on_screen(cur_app, 0));
	CHECK(hw_stub.isr_writes == 0);
	if (t1 - t0 - READY_TIMEOUT_MS > *late_max_ms) {
		*late_max_ms = t1 - t0 - READY_TIMEOUT_MS;
	}
	stat_add(to_drop, c1 - c0);
	stat_add_tb(to_drop, b1 - b0);
	return true;
}

/* ---- Scene 7: after ------------------------------------------------- */

/* A frame without a token: written by the commit, presented. */
static bool scene_after(ce_engine *engine)
{
	const uint32_t next = other_app();
	uint64_t s = 0;

	CHECK(ce_begin_write(engine, next) == CE_OK);
	CHECK(ce_finish_write(engine, next) == CE_OK);
	CHECK(present2(engine, next, SAFETY_0, &s) == CE_OK);
	CHECK(!backend.held);
	CHECK(expect(engine, CE_EVENT_PRESENTED, s, 0));
	CHECK(expect(engine, CE_EVENT_RELEASED, 0, cur_app));
	CHECK(on_screen(next, 0));
	CHECK(hw_stub.isr_writes == 0);
	cur_app = next;
	return true;
}

/* ---- The run -------------------------------------------------------- */

static const char *const scene_names[] = {
	"", "start", "ready-isr", "ready-thread", "failed-isr", "failed-thread", "timeout", "after",
};
enum { SCENES = 7 };

static unsigned int scenes_failed;
static bool stopped; /* a scene failed: the engine's state is unknown */

static void scene_line(unsigned int n, bool ok, const char *what)
{
	printk("SCENE %u %s: %s: %s\n", n, scene_names[n], what, ok ? "ok" : "FAIL");
	if (!ok) {
		scenes_failed++;
		stopped = true;
	}
}

static void run_ready(ce_engine *engine, unsigned int n, bool from_isr)
{
	struct stat to_wake = { 0 };
	struct stat to_write = { 0 };
	bool ok = true;

	for (unsigned int rep = 0; ok && rep < TEST_REPS; rep++) {
		ok = ready_rep(engine, from_isr, rep, &to_wake, &to_write);
	}
	stat_print(n, scene_names[n], "set-to-wake", &to_wake);
	stat_print_tb(n, scene_names[n], "set-to-wake", &to_wake);
	stat_print(n, scene_names[n], "set-to-write", &to_write);
	stat_print_tb(n, scene_names[n], "set-to-write", &to_write);
	printk("SCENE %u %s: flag set from %s, reps %u, presented %u, plane writes in the "
	       "signaller 0, flag cleared at latch: %s\n",
	       n, scene_names[n], from_isr ? "a k_timer interrupt" : "a second thread",
	       (unsigned int)TEST_REPS, to_wake.count, ok ? "ok" : "FAIL");
	if (!ok) {
		scenes_failed++;
		stopped = true;
	}
}

static void run_failed(ce_engine *engine, unsigned int n, bool from_isr)
{
	struct stat to_wake = { 0 };
	struct stat to_drop = { 0 };
	bool ok = true;

	for (unsigned int rep = 0; ok && rep < TEST_REPS; rep++) {
		ok = failed_rep(engine, from_isr, rep, &to_wake, &to_drop);
	}
	stat_print(n, scene_names[n], "set-to-wake", &to_wake);
	stat_print_tb(n, scene_names[n], "set-to-wake", &to_wake);
	stat_print(n, scene_names[n], "set-to-dropped", &to_drop);
	stat_print_tb(n, scene_names[n], "set-to-dropped", &to_drop);
	printk("SCENE %u %s: failure reported from %s, reps %u, dropped %u, no plane written: "
	       "%s\n",
	       n, scene_names[n], from_isr ? "a k_timer interrupt" : "a second thread",
	       (unsigned int)TEST_REPS, to_drop.count, ok ? "ok" : "FAIL");
	if (!ok) {
		scenes_failed++;
		stopped = true;
	}
}

static void run_timeout(ce_engine *engine, unsigned int n)
{
	struct stat to_drop = { 0 };
	int64_t late_max_ms = 0;
	bool ok = ce_set_readiness_timeout(engine, READY_TIMEOUT_MS) == CE_OK;

	if (!ok) {
		printk("FAIL %d %s\n", __LINE__, "ce_set_readiness_timeout");
		checks_failed++;
	}
	for (unsigned int rep = 0; ok && rep < TEST_REPS; rep++) {
		ok = timeout_rep(engine, &to_drop, &late_max_ms);
	}
	if (ok && ce_set_readiness_timeout(engine, 0) != CE_OK) {
		printk("FAIL %d %s\n", __LINE__, "ce_set_readiness_timeout 0");
		checks_failed++;
		ok = false;
	}
	stat_print(n, scene_names[n], "present-to-dropped", &to_drop);
	stat_print_tb(n, scene_names[n], "present-to-dropped", &to_drop);
	printk("SCENE %u %s: no signal, readiness timeout %u ms, reps %u, dropped %u, not before "
	       "the timeout, at most %u ms after it, no plane written: %s\n",
	       n, scene_names[n], (unsigned int)READY_TIMEOUT_MS, (unsigned int)TEST_REPS,
	       to_drop.count, (unsigned int)late_max_ms, ok ? "ok" : "FAIL");
	if (!ok) {
		scenes_failed++;
		stopped = true;
	}
}

int main(void)
{
	ce_engine *engine = NULL;

	ccnt_enable();
	printk("readiness: two-plane readiness wait on the AM62P MCU R5F, stub hardware layer, "
	       "no display, not a display result\n");
	printk("READINESS reps %u vsync_ms %u set_delay_ms %u..%u ready_timeout_ms %u "
	       "latch_timeout_ms %u\n",
	       (unsigned int)TEST_REPS, (unsigned int)VSYNC_MS, (unsigned int)SET_DELAY_MS,
	       (unsigned int)(SET_DELAY_MS + SET_DELAY_SPREAD - 1), (unsigned int)READY_TIMEOUT_MS,
	       (unsigned int)LATCH_TIMEOUT_MS);
	printk("PMU enable pmcr 0x%08x pmcntenset 0x%08x pmovsr 0x%08x\n", ccnt_pmcr(),
	       ccnt_pmcntenset(), ccnt_pmovsr());

	scene_line(1, scene_start(&engine),
		   "cycle counter counts, engine with readiness ops, out-of-table tokens "
		   "refused, first frame presented");
	for (unsigned int n = 2; n <= SCENES; n++) {
		if (stopped) {
			printk("SCENE %u %s: not run, an earlier scene failed: FAIL\n", n,
			       scene_names[n]);
			scenes_failed++;
			continue;
		}
		switch (n) {
		case 2:
			run_ready(engine, n, true);
			break;
		case 3:
			run_ready(engine, n, false);
			break;
		case 4:
			run_failed(engine, n, true);
			break;
		case 5:
			run_failed(engine, n, false);
			break;
		case 6:
			run_timeout(engine, n);
			break;
		default:
			scene_line(n, scene_after(engine),
				   "frame without a token written by the commit, presented");
			break;
		}
	}

	k_timer_stop(&set_timer);
	k_timer_stop(&vsync_timer);

	size_t unused = 0;

	if (k_thread_stack_space_get(k_current_get(), &unused) == 0) {
		printk("STACK main unused %u of %u\n", (unsigned int)unused,
		       (unsigned int)CONFIG_MAIN_STACK_SIZE);
	}
	printk("SUMMARY writes %u isr_writes %u vsyncs %u\n", hw_stub.writes, hw_stub.isr_writes,
	       hw_stub.vsyncs);
	if (scenes_failed == 0 && checks_failed == 0) {
		printk("RESULT PASS (scenes 1-%u, reps %u, checks failed 0)\n", (unsigned int)SCENES,
		       (unsigned int)TEST_REPS);
	} else {
		printk("RESULT FAIL (scenes failed %u, checks failed %u)\n", scenes_failed,
		       checks_failed);
	}

	for (;;) {
		k_sleep(K_FOREVER);
	}
	return 0;
}
