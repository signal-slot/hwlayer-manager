//! SoW §7.5 failures as a C caller sees them, through the C API only.
//!
//! The C program below is compiled against `composition_engine.h` and the
//! static library, like `not_ready.rs` does. Its backend is scripted by the
//! case: it can fail a commit with any status, withhold a latch, report a
//! device loss, or change the list of outputs. The C source is embedded in
//! this file because this item adds one file only.
//!
//! Cases (each is one Rust test, `sow7_c_fail_*`):
//! - a failed commit: the status code, `ce_error_info`, the buffers not
//!   reported as presented or released, the previous frame still on screen;
//! - a latch that never arrives: no early release, `CE_ERR_BUSY` for a later
//!   submission without `replace_pending`, one `CE_EVENT_LATCH_TIMEOUT`,
//!   recovery by a late latch; with `replace_pending` the pending frame is
//!   reported dropped, never presented;
//! - a backend reset (`CE_BACKEND_DEVICE_LOST`): the pending frame is
//!   dropped and the buffers come back, the caller hears it once;
//! - an output that disappears (`CE_BACKEND_CAPABILITIES_CHANGED` with
//!   fewer outputs).
//!
//! Found while writing this (recorded, not fixed; this item changes no
//! non-test file):
//! - `output_loss`: when the only output disappears through a capability
//!   change, the buffer on screen and the pending one are not returned (no
//!   dropped or released event, states unchanged). Only a device loss
//!   returns them. This is the defect that item fix-hotplug owns.
//! - `commit_device_lost`: `CE_ERR_DEVICE_LOST` returned by commit does not
//!   reset the engine; the frame on screen stays scanning and no
//!   `CE_EVENT_DEVICE_LOST` is queued. Only the backend event does that.
//!
//! Not provoked through the C API: a latch for the wrong submission or
//! output is `CE_ERR_UNEXPECTED_LATCH` and is covered in `event_order.c`.
//! A real VSYNC interrupt, a real atomic commit and hotplug need hardware.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The C program. `argv[1]` is the case name.
const C_SOURCE: &str = r#"
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

static int failures;

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "line %d: check failed: %s\n", __LINE__, #cond); \
			failures++; \
		} \
	} while (0)

#define CHECK_EQ(actual, expected) \
	do { \
		long long a_ = (long long)(actual), e_ = (long long)(expected); \
		if (a_ != e_) { \
			fprintf(stderr, "line %d: %s is %lld, expected %lld\n", __LINE__, #actual, a_, e_); \
			failures++; \
		} \
	} while (0)

enum { OUT = 7, PLANE = 31 };
enum { BUF_A = 1, BUF_B = 2, BUF_C = 3 };
enum { QUEUE = 32 };

struct script {
	ce_backend_event queue[QUEUE];
	size_t head, tail;
	ce_status commit_status;
	uint8_t replace_pending;
	uint32_t output_count;
	int commits;
	/* Queue a device loss from inside the next commit. */
	bool lose_device_in_commit;
};

static void push(struct script *s, uint8_t kind, uint32_t output, uint64_t submission)
{
	s->queue[s->tail++ % QUEUE] =
		(ce_backend_event){ .submission = submission, .output = output, .kind = kind };
}

static void script_capabilities(void *ctx, ce_capabilities *out)
{
	struct script *s = ctx;
	out->output_count = s->output_count;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 1;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->replace_pending = s->replace_pending;
}

static ce_status script_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			      size_t count)
{
	(void)ctx;
	(void)frame;
	(void)assignments;
	(void)count;
	return CE_OK;
}

static ce_status script_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			       const ce_assignment *assignments, size_t count)
{
	struct script *s = ctx;
	(void)submission;
	(void)frame;
	(void)assignments;
	(void)count;
	if (s->commit_status != CE_OK) {
		return s->commit_status;
	}
	if (s->lose_device_in_commit) {
		s->lose_device_in_commit = false;
		push(s, CE_BACKEND_DEVICE_LOST, 0, 0);
	}
	s->commits++;
	return CE_OK;
}

static bool script_poll_event(void *ctx, ce_backend_event *out)
{
	struct script *s = ctx;
	if (s->head == s->tail) {
		return false;
	}
	*out = s->queue[s->head++ % QUEUE];
	return true;
}

static const ce_backend_ops ops = {
	.capabilities = script_capabilities,
	.check = script_check,
	.commit = script_commit,
	.poll_event = script_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static const ce_buffer_info xrgb = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };

/* A fresh engine over a fresh script; three ready buffers A, B, C. */
static ce_engine *fresh(struct script *s, uint8_t replace_pending)
{
	memset(s, 0, sizeof(*s));
	memset(storage, 0xA5, sizeof(storage));
	s->replace_pending = replace_pending;
	s->output_count = 1;
	CHECK(CE_ABI_CHECK());
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, s);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		failures++;
		return NULL;
	}
	for (uint32_t b = BUF_A; b <= BUF_C; b++) {
		CHECK_EQ(ce_register_buffer(engine, b, &xrgb), CE_OK);
		CHECK_EQ(ce_finish_write(engine, b), CE_OK);
	}
	return engine;
}

static ce_status present_on(ce_engine *engine, uint32_t buffer, uint32_t output,
			    uint64_t *submission, ce_error_info *info)
{
	ce_layer l = {
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
	};
	ce_frame frame = { .layers = &l, .layer_count = 1, .output = output };
	return ce_present(engine, &frame, submission, info);
}

static ce_status present_one(ce_engine *engine, uint32_t buffer, uint64_t *submission)
{
	return present_on(engine, buffer, OUT, submission, NULL);
}

/* The events of one drain, in order. */
struct events {
	ce_event list[16];
	int count;
	int32_t result; /* the last poll result: 0 when drained */
};

static struct events drain(ce_engine *engine)
{
	struct events e;
	memset(&e, 0, sizeof(e));
	for (;;) {
		ce_event event;
		memset(&event, 0xEE, sizeof(event));
		int32_t r = ce_poll_event(engine, &event);
		if (r != 1) {
			e.result = r;
			return e;
		}
		if (e.count < 16) {
			e.list[e.count++] = event;
		} else {
			e.result = -1000;
			return e;
		}
	}
}

static int count_kind(const struct events *e, uint8_t kind)
{
	int n = 0;
	for (int i = 0; i < e->count; i++) {
		n += e->list[i].kind == kind;
	}
	return n;
}

/* Number of events of `kind` about `submission` (or about `buffer` if kind is RELEASED). */
static int count_for(const struct events *e, uint8_t kind, uint64_t submission, uint32_t buffer)
{
	int n = 0;
	for (int i = 0; i < e->count; i++) {
		if (e->list[i].kind != kind) {
			continue;
		}
		n += kind == CE_EVENT_RELEASED ? e->list[i].buffer == buffer
					       : e->list[i].submission == submission;
	}
	return n;
}

/* Puts buffer A on screen: present it and latch it. */
static uint64_t scan_a(struct script *s, ce_engine *engine)
{
	uint64_t sub = 0;
	CHECK_EQ(present_one(engine, BUF_A, &sub), CE_OK);
	push(s, CE_BACKEND_LATCHED, OUT, sub);
	struct events e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, sub, 0), 1);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	return sub;
}

/* ---- §7.5 atomic commit failure ------------------------------------------ */

/* Every failure status the backend may return from commit reaches the caller
 * unchanged; the buffer is not presented, not released, and the frame on
 * screen stays. */
static void case_commit_failure_codes(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	if (!engine) {
		return;
	}
	scan_a(&s, engine);
	const struct {
		ce_status commit;
		ce_status expected;
		int32_t platform;
	} table[] = {
		{ CE_ERR_BACKEND_REJECTED, CE_ERR_BACKEND_REJECTED, 0 },
		{ CE_ERR_BACKEND_BUSY, CE_ERR_BACKEND_BUSY, 0 },
		{ CE_ERR_BACKEND_UNKNOWN_BUFFER, CE_ERR_BACKEND_UNKNOWN_BUFFER, 0 },
		{ -22, CE_ERR_BACKEND_PLATFORM, -22 },
	};
	for (size_t i = 0; i < sizeof(table) / sizeof(table[0]); i++) {
		uint64_t sub = 12345;
		ce_error_info info;
		memset(&info, 0xEE, sizeof(info));
		s.commit_status = table[i].commit;
		CHECK_EQ(present_on(engine, BUF_B, OUT, &sub, &info), table[i].expected);
		CHECK_EQ(info.status, table[i].expected);
		if (table[i].expected == CE_ERR_BACKEND_PLATFORM) {
			CHECK_EQ(info.platform, table[i].platform);
		}
		/* The submission identifier is not handed out. */
		CHECK_EQ(sub, 12345);
		CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
		CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
		struct events e = drain(engine);
		CHECK_EQ(e.result, 0);
		CHECK_EQ(e.count, 0); /* no presented, dropped or released */
	}
	CHECK_EQ(s.commits, 1);
	/* The failure left nothing behind: the same buffer presents now. */
	s.commit_status = CE_OK;
	uint64_t sub = 0;
	CHECK_EQ(present_one(engine, BUF_B, &sub), CE_OK);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_SUBMITTED);
	push(&s, CE_BACKEND_LATCHED, OUT, sub);
	struct events e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, sub, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_A), 1);
}

/* A commit failure while an earlier frame is pending (not latched): the
 * pending frame is untouched and still latches; the failed one is not
 * reported presented. */
static void case_commit_failure_with_pending(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	s.commit_status = CE_ERR_BACKEND_REJECTED;
	CHECK_EQ(present_one(engine, BUF_B, &second), CE_ERR_BACKEND_REJECTED);
	struct events e = drain(engine);
	CHECK_EQ(e.count, 0);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
	s.commit_status = CE_OK;
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, first, 0), 1);
	CHECK_EQ(count_kind(&e, CE_EVENT_DROPPED), 0);
}

/* A backend that loses the device inside commit: the status is
 * CE_ERR_DEVICE_LOST, and the buffer of the failed frame is not presented. */
static void case_commit_device_lost(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	if (!engine) {
		return;
	}
	scan_a(&s, engine);
	uint64_t sub = 777;
	s.commit_status = CE_ERR_DEVICE_LOST;
	CHECK_EQ(present_one(engine, BUF_B, &sub), CE_ERR_DEVICE_LOST);
	CHECK_EQ(sub, 777);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
	struct events e = drain(engine);
	CHECK_EQ(e.result, 0);
	CHECK_EQ(count_kind(&e, CE_EVENT_PRESENTED), 0);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_B), 0);
	/* As found: a DEVICE_LOST status from commit does not reset the engine
	 * by itself; A stays on screen. Only the event CE_BACKEND_DEVICE_LOST
	 * does (see the reset cases). */
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	CHECK_EQ(count_kind(&e, CE_EVENT_DEVICE_LOST), 0);
}

/* ---- §7.5 a latch that never arrives -------------------------------------- */

/* Without replace_pending a second frame must wait: Busy, nothing released
 * early, the timeout is reported once, and a late latch recovers. */
static void case_latch_never_arrives(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 0);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	uint64_t a = scan_a(&s, engine);
	(void)a;
	CHECK_EQ(ce_set_latch_timeout(engine, 10), CE_OK);
	CHECK_EQ(ce_advance_time(engine, 1000), CE_OK);
	CHECK_EQ(present_one(engine, BUF_B, &first), CE_OK);
	for (int i = 0; i < 3; i++) {
		CHECK_EQ(present_one(engine, BUF_C, &second), CE_ERR_BUSY);
	}
	CHECK_EQ(s.commits, 2);
	CHECK_EQ(ce_buffer_state(engine, BUF_C), CE_BUFFER_READY);
	/* Time passes, the latch does not come. */
	CHECK_EQ(ce_advance_time(engine, 1005), CE_OK);
	struct events e = drain(engine);
	CHECK_EQ(e.count, 0);
	CHECK_EQ(ce_advance_time(engine, 1010), CE_OK);
	e = drain(engine);
	CHECK_EQ(e.count, 1);
	CHECK_EQ(count_for(&e, CE_EVENT_LATCH_TIMEOUT, first, 0), 1);
	/* Reported once; later time adds nothing. */
	CHECK_EQ(ce_advance_time(engine, 100000), CE_OK);
	e = drain(engine);
	CHECK_EQ(e.count, 0);
	/* Nothing was released or presented, and the buffers are still in use:
	 * A is still on screen, B still submitted. */
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_ERR_BUFFER_IN_USE);
	CHECK_EQ(ce_begin_write(engine, BUF_B), CE_ERR_BUFFER_IN_USE);
	CHECK_EQ(present_one(engine, BUF_C, &second), CE_ERR_BUSY);
	/* The late latch recovers: B is presented, A is released, C presents. */
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, first, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_A), 1);
	CHECK_EQ(count_kind(&e, CE_EVENT_DROPPED), 0);
	CHECK_EQ(present_one(engine, BUF_C, &second), CE_OK);
}

/* With replace_pending a new frame may take over a pending one that never
 * latched: the old one is reported dropped, never presented, and its
 * latch from the backend is then a protocol error. */
static void case_latch_never_arrives_replace(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	scan_a(&s, engine);
	CHECK_EQ(present_one(engine, BUF_B, &first), CE_OK);
	CHECK_EQ(present_one(engine, BUF_C, &second), CE_OK);
	/* The latch of the replaced frame never comes; the next one does. */
	push(&s, CE_BACKEND_LATCHED, OUT, second);
	struct events e = drain(engine);
	CHECK_EQ(e.result, 0);
	CHECK_EQ(count_for(&e, CE_EVENT_DROPPED, first, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, first, 0), 0);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, second, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_B), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_A), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_C), 0);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, BUF_C), CE_BUFFER_SCANNING);
}

/* ---- §7.5 backend reset ----------------------------------------------------- */

/* A device loss with one frame on screen and one pending: the pending one
 * is dropped, the buffers come back, the caller is told once, and the
 * engine presents again afterwards. */
static void case_backend_reset(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t pending = 0, again = 0;
	if (!engine) {
		return;
	}
	scan_a(&s, engine);
	CHECK_EQ(present_one(engine, BUF_B, &pending), CE_OK);
	push(&s, CE_BACKEND_DEVICE_LOST, 0, 0);
	struct events e = drain(engine);
	CHECK_EQ(e.result, 0);
	CHECK_EQ(count_kind(&e, CE_EVENT_DEVICE_LOST), 1);
	CHECK_EQ(count_kind(&e, CE_EVENT_PRESENTED), 0);
	CHECK_EQ(count_for(&e, CE_EVENT_DROPPED, pending, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_A), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_B), 1);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
	/* A late latch of the forgotten submission is refused, not shown. */
	push(&s, CE_BACKEND_LATCHED, OUT, pending);
	struct events late = drain(engine);
	CHECK_EQ(late.count, 0);
	CHECK_EQ(late.result, CE_ERR_UNEXPECTED_LATCH);
	/* After the reset the same buffers present normally. */
	CHECK_EQ(present_one(engine, BUF_B, &again), CE_OK);
	push(&s, CE_BACKEND_LATCHED, OUT, again);
	e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, again, 0), 1);
}

/* A reset after the latch timeout: the overdue submission is dropped, not
 * left pending forever. */
static void case_reset_after_timeout(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 0);
	uint64_t pending = 0, again = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(ce_set_latch_timeout(engine, 10), CE_OK);
	CHECK_EQ(ce_advance_time(engine, 100), CE_OK);
	CHECK_EQ(present_one(engine, BUF_A, &pending), CE_OK);
	CHECK_EQ(ce_advance_time(engine, 200), CE_OK);
	struct events e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_LATCH_TIMEOUT, pending, 0), 1);
	CHECK_EQ(present_one(engine, BUF_B, &again), CE_ERR_BUSY);
	push(&s, CE_BACKEND_DEVICE_LOST, 0, 0);
	e = drain(engine);
	CHECK_EQ(count_kind(&e, CE_EVENT_DEVICE_LOST), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_DROPPED, pending, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_A), 1);
	CHECK_EQ(count_kind(&e, CE_EVENT_PRESENTED), 0);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_READY);
	/* No longer Busy. */
	CHECK_EQ(present_one(engine, BUF_B, &again), CE_OK);
}

/* A device loss from inside commit, with the new frame accepted by the
 * backend first: the new frame is never shown. */
static void case_reset_inside_commit(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t second = 0;
	if (!engine) {
		return;
	}
	scan_a(&s, engine);
	s.lose_device_in_commit = true;
	ce_status r = present_one(engine, BUF_B, &second);
	struct events e = drain(engine);
	CHECK_EQ(e.result, 0);
	CHECK_EQ(count_kind(&e, CE_EVENT_DEVICE_LOST), 1);
	CHECK_EQ(count_kind(&e, CE_EVENT_PRESENTED), 0);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_READY);
	CHECK(ce_buffer_state(engine, BUF_B) == CE_BUFFER_READY);
	CHECK(r == CE_OK || r == CE_ERR_DEVICE_LOST);
}

/* ---- §7.5 output loss ------------------------------------------------------- */

/* The only output disappears (capabilities change to zero outputs). */
static void case_output_loss(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t pending = 0, sub = 0;
	if (!engine) {
		return;
	}
	scan_a(&s, engine);
	CHECK_EQ(present_one(engine, BUF_B, &pending), CE_OK);
	s.output_count = 0;
	push(&s, CE_BACKEND_CAPABILITIES_CHANGED, 0, 0);
	struct events e = drain(engine);
	CHECK_EQ(e.result, 0);
	CHECK_EQ(count_kind(&e, CE_EVENT_CAPABILITIES_CHANGED), 1);
	CHECK_EQ(count_kind(&e, CE_EVENT_PRESENTED), 0);
	/* Presenting to the lost output is refused as an unknown output, and
	 * the buffer is not touched. */
	CHECK_EQ(present_on(engine, BUF_C, OUT, &sub, NULL), CE_ERR_UNKNOWN_OUTPUT);
	CHECK_EQ(ce_buffer_state(engine, BUF_C), CE_BUFFER_READY);
	/* As found: the buffers of the lost output (A on screen, B pending)
	 * are not returned by the capability change: no dropped or released
	 * event, and the states do not change. A C caller must not rely on
	 * the loss of an output to give its buffers back. */
	int a = ce_buffer_state(engine, BUF_A);
	int b = ce_buffer_state(engine, BUF_B);
	CHECK_EQ(count_kind(&e, CE_EVENT_DROPPED), 0);
	CHECK_EQ(count_kind(&e, CE_EVENT_RELEASED), 0);
	CHECK_EQ(a, CE_BUFFER_SCANNING);
	CHECK_EQ(b, CE_BUFFER_SUBMITTED);
	/* A device reset is what returns them. */
	push(&s, CE_BACKEND_DEVICE_LOST, 0, 0);
	e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_DROPPED, pending, 0), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_A), 1);
	CHECK_EQ(count_for(&e, CE_EVENT_RELEASED, 0, BUF_B), 1);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
}

/* The output comes back: presenting works again. */
static void case_output_returns(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t sub = 0;
	if (!engine) {
		return;
	}
	s.output_count = 0;
	push(&s, CE_BACKEND_CAPABILITIES_CHANGED, 0, 0);
	struct events e = drain(engine);
	CHECK_EQ(count_kind(&e, CE_EVENT_CAPABILITIES_CHANGED), 1);
	CHECK_EQ(present_on(engine, BUF_A, OUT, &sub, NULL), CE_ERR_UNKNOWN_OUTPUT);
	s.output_count = 1;
	push(&s, CE_BACKEND_CAPABILITIES_CHANGED, 0, 0);
	e = drain(engine);
	CHECK_EQ(count_kind(&e, CE_EVENT_CAPABILITIES_CHANGED), 1);
	CHECK_EQ(present_one(engine, BUF_A, &sub), CE_OK);
	push(&s, CE_BACKEND_LATCHED, OUT, sub);
	e = drain(engine);
	CHECK_EQ(count_for(&e, CE_EVENT_PRESENTED, sub, 0), 1);
}

static const struct {
	const char *name;
	void (*run)(void);
} cases[] = {
	{ "commit_failure_codes", case_commit_failure_codes },
	{ "commit_failure_with_pending", case_commit_failure_with_pending },
	{ "commit_device_lost", case_commit_device_lost },
	{ "latch_never_arrives", case_latch_never_arrives },
	{ "latch_never_arrives_replace", case_latch_never_arrives_replace },
	{ "backend_reset", case_backend_reset },
	{ "reset_after_timeout", case_reset_after_timeout },
	{ "reset_inside_commit", case_reset_inside_commit },
	{ "output_loss", case_output_loss },
	{ "output_returns", case_output_returns },
};

int main(int argc, char **argv)
{
	if (argc != 2) {
		fprintf(stderr, "usage: %s <case>\n", argv[0]);
		return 2;
	}
	for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
		if (strcmp(cases[i].name, argv[1]) == 0) {
			cases[i].run();
			if (failures != 0) {
				fprintf(stderr, "%s: %d check(s) failed\n", argv[1], failures);
				return 1;
			}
			return 0;
		}
	}
	fprintf(stderr, "unknown case %s\n", argv[1]);
	return 2;
}
"#;

/// The JSON strings of a list that starts right after its `[`.
fn json_strings(list: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut chars = list.chars();
    while let Some(c) = chars.next() {
        match c {
            ']' => break,
            '"' => {
                let mut string = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => string.push('\n'),
                            Some('t') => string.push('\t'),
                            Some('r') => string.push('\r'),
                            Some('u') => {
                                let hex: String = chars.by_ref().take(4).collect();
                                let code = u32::from_str_radix(&hex, 16).unwrap();
                                string.push(char::from_u32(code).unwrap());
                            }
                            Some(other) => string.push(other),
                            None => break,
                        },
                        _ => string.push(c),
                    }
                }
                strings.push(string);
            }
            _ => {}
        }
    }
    strings
}

/// Builds the static library and returns its path, as Cargo reports it.
///
/// Cargo builds only the rlib of this crate for its tests, so the static
/// library is built by a nested cargo, in the same profile.
fn build_static_library(manifest: &Path) -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--lib", "-p", "composition-ffi-staticlib"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(manifest);
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let output = build.output().expect("cannot run cargo");
    assert!(
        output.status.success(),
        "cargo build of the static library failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let messages = String::from_utf8_lossy(&output.stdout);
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter_map(|line| line.split_once("\"filenames\":[").map(|(_, rest)| rest))
        .flat_map(json_strings)
        .map(PathBuf::from)
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "libcomposition_engine.a")
        });
    let library =
        library.unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "static library not found at {}",
        library.display()
    );
    library
}

/// Compiles the C program into a file of its own for this case, so that
/// parallel tests do not collide, and runs the case.
fn run_case(case: &str) -> Output {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let library = build_static_library(&manifest);

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join(format!("sow7_c_failures_{case}.c"));
    std::fs::write(&source, C_SOURCE).expect("cannot write the C source");
    let program = dir.join(format!("sow7_c_failures_{case}"));
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let output = Command::new(&compiler)
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("../composition-ffi/include"))
        .arg(&source)
        .arg(&library)
        // What the Rust standard library needs on Linux.
        .args(["-lpthread", "-ldl", "-lm"])
        .arg("-o")
        .arg(&program)
        .output()
        .unwrap_or_else(|e| panic!("cannot run the C compiler `{compiler}`: {e}"));
    assert!(
        output.status.success(),
        "C compilation failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Command::new(&program).arg(case).output().unwrap()
}

fn check(case: &str) {
    let run = run_case(case);
    assert!(
        run.status.success(),
        "C case {case} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn sow7_c_fail_commit_failure_codes() {
    check("commit_failure_codes");
}

#[test]
fn sow7_c_fail_commit_failure_with_pending() {
    check("commit_failure_with_pending");
}

#[test]
fn sow7_c_fail_commit_device_lost() {
    check("commit_device_lost");
}

#[test]
fn sow7_c_fail_latch_never_arrives() {
    check("latch_never_arrives");
}

#[test]
fn sow7_c_fail_latch_never_arrives_replace() {
    check("latch_never_arrives_replace");
}

#[test]
fn sow7_c_fail_backend_reset() {
    check("backend_reset");
}

#[test]
fn sow7_c_fail_reset_after_timeout() {
    check("reset_after_timeout");
}

#[test]
fn sow7_c_fail_reset_inside_commit() {
    check("reset_inside_commit");
}

#[test]
fn sow7_c_fail_output_loss() {
    check("output_loss");
}

#[test]
fn sow7_c_fail_output_returns() {
    check("output_returns");
}
