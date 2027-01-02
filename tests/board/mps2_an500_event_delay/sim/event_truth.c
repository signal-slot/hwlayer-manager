/*
 * The simulated eLCDIF of ../../mps2_an500_latch_probe, and the true times of
 * the points that ../../rt1170_event_delay/src/main.c measures between.
 *
 * The app's source is unchanged and does not know of this file. What it cannot
 * know on hardware, the simulation does: when the frame-done flag was set. The
 * other points are caught from outside the app, each between two readings of
 * the same counter that the app uses:
 *
 *   handler   after the interrupt code calls the app's callback, before the
 *             callback's own call of ELCDIF_EnableInterrupts
 *   client    after the kernel switched to the client's thread (or its previous
 *             engine call returned), before it calls ce_poll_event
 *   reported  after ce_poll_event returned the latch, before the client's next
 *             call of it
 *
 * The frame event that belongs to a latch is the first one after the engine's
 * commit callback. From these, per frame, come the least and the most that each
 * span can be. Both are sorted like the app's samples, so the app's minimum,
 * median and maximum must each lie between the two EMU-TRUTH values.
 *
 * NO TIME HERE DESCRIBES HARDWARE.
 */
#include <sim_elcdif.c> /* for boundary_time and callback, which are static */

#include "composition_engine.h"

#define CASES  3
#define WARMUP 4 /* as the app's */
#define FRAMES CONFIG_EVENT_DELAY_FRAMES

static const char *const case_name[CASES] = {"woken", "poll", "woken-blend"};

enum span { INTERVAL, EVENT_TO_HANDLER, TO_THREAD, TO_ENGINE, TO_ENGINE_SUM, SPANS };
static const char *const span_name[SPANS] = {"frame_interval", "event_to_handler",
					     "handler_to_thread", "thread_to_engine",
					     "handler_to_engine"};

/* A point in time, known to lie between two readings. */
struct point {
	uint32_t from, to;
};

struct event {
	uint32_t flag; /* just before the frame-done flag was set */
	struct point handler;
};

#define RING 16u
static struct event ring[RING];
static volatile uint32_t events;

static uint32_t least[CASES][SPANS][FRAMES], most[CASES][SPANS][FRAMES];
static struct {
	uint32_t late_least, late_most, inside_least, inside_most;
} counts[CASES];

static int case_no = -1;
static int frame;             /* latches reported in this case */
static uint32_t commit_event; /* number of the first event after the commit */

static k_tid_t client;
static volatile uint32_t client_switched_in;
static uint32_t last_return; /* of the client's latest ce_poll_event */

/* The latch that was just reported; `reported` ends at the next engine call. */
static bool open_sample;
static struct point running, reported;

/* ---- The interrupt side ---- */

static display_event_cb_t app_callback;

#if CONFIG_EMU_STALL_EVERY > 0
static K_SEM_DEFINE(stall_sem, 0, 1);

static void stall(void *p1, void *p2, void *p3)
{
	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	while (true) {
		k_sem_take(&stall_sem, K_FOREVER);
		k_busy_wait(CONFIG_EMU_STALL_US);
	}
}
K_THREAD_DEFINE(stall_thread, 1024, stall, NULL, NULL, NULL, K_PRIO_COOP(1), 0, 0);
#endif

#if CONFIG_EMU_HOLD_EVERY > 0
static K_SEM_DEFINE(hold_sem, 0, 1);

/* After an event: busy from 3 ms before the next one until just before it. */
static void hold(void *p1, void *p2, void *p3)
{
	const uint32_t per_us = sys_clock_hw_cycles_per_sec() / USEC_PER_SEC;

	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	for (uint32_t i = 0;; i++) {
		k_sem_take(&hold_sem, K_FOREVER);

		uint32_t end = boundary_time + (LINES_US(VTOTAL) - i % 13) * per_us;

		k_sleep(K_USEC(LINES_US(VTOTAL) - 3000));
		while ((int32_t)(k_cycle_get_32() - end) < 0) {
		}
	}
}
K_THREAD_DEFINE(hold_thread, 1024, hold, NULL, NULL, NULL, K_PRIO_COOP(1), 0, 0);
#endif

static enum display_event_result note_event(const struct device *dev, uint32_t evt,
					    const struct display_event_data *data, void *user_data)
{
	if (evt == DISPLAY_EVENT_FRAME_DONE) {
		struct event *e = &ring[events % RING];

		e->flag = boundary_time;
#if CONFIG_EMU_STALL_EVERY > 0
		if (case_no >= 0 && events % CONFIG_EMU_STALL_EVERY == 0) {
			k_sem_give(&stall_sem);
		}
#endif
#if CONFIG_EMU_HOLD_EVERY > 0
		if (case_no >= 0 && events % CONFIG_EMU_HOLD_EVERY == 0) {
			k_sem_give(&hold_sem);
		}
#endif
		events++;
		e->handler.from = k_cycle_get_32();
	}
	return app_callback(dev, evt, data, user_data);
}

void __real_ELCDIF_EnableInterrupts(LCDIF_Type *base, uint32_t mask);

/* The app calls this last when it starts, after registering its callback, and
 * in every frame event, after reading the counter. */
void __wrap_ELCDIF_EnableInterrupts(LCDIF_Type *base, uint32_t mask)
{
	uint32_t now = k_cycle_get_32();

	if (k_is_in_isr()) {
		ring[(events - 1) % RING].handler.to = now;
	} else if (callback != NULL && callback != note_event) {
		unsigned int key = irq_lock();

		app_callback = callback;
		callback = note_event;
		irq_unlock(key);
	}
	__real_ELCDIF_EnableInterrupts(base, mask);
}

/* ---- The client side ---- */

/* Called by the kernel at every thread switch (CONFIG_TRACING_USER). */
void sys_trace_thread_switched_in_user(void)
{
	if (client != NULL && k_current_get() == client) {
		client_switched_in = k_cycle_get_32();
	}
}

static ce_status (*app_commit)(void *ctx, uint64_t submission, const ce_frame *f,
			       const ce_assignment *assignments, size_t count);

/* With interrupts off, so that the app and this file see the same last event. */
static ce_status note_commit(void *ctx, uint64_t submission, const ce_frame *f,
			     const ce_assignment *assignments, size_t count)
{
	unsigned int key = irq_lock();
	ce_status status = app_commit(ctx, submission, f, assignments, count);

	commit_event = events;
	irq_unlock(key);
	return status;
}

ce_engine *__real_ce_engine_init(void *storage, size_t size, const ce_backend_ops *ops, void *ctx);

/* The app makes one engine per case. */
ce_engine *__wrap_ce_engine_init(void *storage, size_t size, const ce_backend_ops *ops, void *ctx)
{
	ce_backend_ops noted = *ops; /* the engine copies it */

	app_commit = ops->commit;
	noted.commit = note_commit;
	client = k_current_get();
	case_no++;
	frame = 0;
	return __real_ce_engine_init(storage, size, &noted, ctx);
}

static bool after(uint32_t a, uint32_t b)
{
	return (int32_t)(a - b) > 0;
}

/* later - earlier, or 0 if it is not later. */
static uint32_t since(uint32_t later, uint32_t earlier)
{
	return after(later, earlier) ? later - earlier : 0;
}

static uint32_t later_of(uint32_t a, uint32_t b)
{
	return after(a, b) ? a : b;
}

static void store(enum span s, uint32_t lo, uint32_t hi)
{
	least[case_no][s][frame - WARMUP] = lo;
	most[case_no][s][frame - WARMUP] = hi;
}

static void close_sample(uint32_t now, uint32_t events_now, uint32_t events_then)
{
	open_sample = false;
	reported.to = now;
	if (case_no < CASES && frame >= WARMUP && frame < WARMUP + FRAMES) {
		const struct event e = ring[commit_event % RING];
		const struct point h = e.handler;
		const struct point b = ring[(commit_event - 1) % RING].handler;

		store(INTERVAL, h.from - b.to, h.to - b.from);
		store(EVENT_TO_HANDLER, h.from - e.flag, h.to - e.flag);
		/* 0 if the event came after the client was running; the next
		 * span then starts at the handler. */
		store(TO_THREAD, since(running.from, h.to), since(running.to, h.from));
		store(TO_ENGINE, reported.from - later_of(h.to, running.to),
		      reported.to - later_of(h.from, running.from));
		store(TO_ENGINE_SUM, reported.from - h.to, reported.to - h.from);
		counts[case_no].inside_least += after(h.from, running.to);
		counts[case_no].inside_most += after(h.to, running.from);
		counts[case_no].late_least += events_then - commit_event > 1;
		counts[case_no].late_most += events_now - commit_event > 1;
	}
	frame++;
}

int32_t __real_ce_poll_event(ce_engine *engine, ce_event *event);

int32_t __wrap_ce_poll_event(ce_engine *engine, ce_event *event)
{
	static uint32_t events_then;
	uint32_t enter = k_cycle_get_32();

	if (open_sample) {
		close_sample(enter, events, events_then);
	}
	running.from = later_of(client_switched_in, last_return);
	running.to = enter;

	int32_t got = __real_ce_poll_event(engine, event);

	events_then = events;
	last_return = k_cycle_get_32();
	if (got == 1 && event->kind == CE_EVENT_PRESENTED) {
		reported.from = last_return;
		open_sample = true;
	}
	return got;
}

/* ---- The result ---- */

static void sort_u32(uint32_t *v, size_t n)
{
	for (size_t i = 1; i < n; i++) {
		uint32_t x = v[i];
		size_t j = i;

		for (; j > 0 && v[j - 1] > x; j--) {
			v[j] = v[j - 1];
		}
		v[j] = x;
	}
}

static void print_truth(void)
{
	for (int c = 0; c < CASES && c <= case_no; c++) {
		printk("EMU-TRUTH case=%s late=%u..%u inside_poll=%u..%u\n", case_name[c],
		       counts[c].late_least, counts[c].late_most, counts[c].inside_least,
		       counts[c].inside_most);
		for (int s = 0; s < SPANS; s++) {
			uint32_t *lo = least[c][s], *hi = most[c][s];

			sort_u32(lo, FRAMES);
			sort_u32(hi, FRAMES);
			printk("EMU-TRUTH case=%s span=%s cycles_min=%u..%u cycles_median=%u..%u "
			       "cycles_max=%u..%u\n",
			       case_name[c], span_name[s], lo[0], hi[0], lo[(FRAMES - 1) / 2],
			       hi[(FRAMES - 1) / 2], lo[FRAMES - 1], hi[FRAMES - 1]);
		}
	}
}

int __real_z_impl_k_thread_stack_space_get(const struct k_thread *thread, size_t *unused_ptr);

/* The app calls this once, after its last case and before EVENT-DELAY-DONE. */
int __wrap_z_impl_k_thread_stack_space_get(const struct k_thread *thread, size_t *unused_ptr)
{
	print_truth();
	return __real_z_impl_k_thread_stack_space_get(thread, unused_ptr);
}
