/*
 * Event order through ce_poll_event with readiness tokens, as a C caller
 * sees it. "Submitted" is the submission id that ce_present returns; the
 * events then follow in this order: PRESENTED, then RELEASED of the buffer
 * that was on screen. A failed or timed-out token gives DROPPED, then
 * RELEASED, and never PRESENTED for that submission. This is the order the
 * Rust side pins in crates/composition-fake/tests/readiness_events.rs.
 *
 * The C ABI exposes a readiness timeout (ce_set_readiness_timeout), so the
 * timed-out case is tested too. No difference from the Rust-side order was
 * observed.
 *
 * Host only. The backend is a model in C of a display controller with
 * shadow registers; nothing here talks to a device.
 *
 * Exit status 0 means every check passed.
 */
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

enum { OUT = 3, PLANE = 21 };
enum { BUF_A = 1, BUF_B = 2 };
enum { MAX_TOKENS = 8 };

struct fake_dc {
	/* Shadow registers: written by commit, latched at vsync. */
	bool pending;
	uint64_t pending_submission;
	uint32_t shadow;
	uint32_t active;
	bool latched_event;
	uint64_t latched_submission;

	/* Buffers that wait for a token; token 0 is a free slot. */
	struct {
		uint32_t buffer;
		uint64_t token;
	} tokens[MAX_TOKENS];
};

static void fake_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 1;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .zpos_min = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->replace_pending = 0;
}

static ce_status fake_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			    size_t count)
{
	(void)ctx;
	(void)frame;
	(void)assignments;
	return count <= 1 ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status fake_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			     const ce_assignment *assignments, size_t count)
{
	struct fake_dc *dc = ctx;
	dc->shadow = count > 0 ? frame->layers[assignments[0].layer].buffer : 0;
	dc->pending = true;
	dc->pending_submission = submission;
	return CE_OK;
}

static bool fake_poll_event(void *ctx, ce_backend_event *out)
{
	struct fake_dc *dc = ctx;
	if (!dc->latched_event) {
		return false;
	}
	dc->latched_event = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUT;
	out->submission = dc->latched_submission;
	return true;
}

static bool fake_waiting(const struct fake_dc *dc)
{
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].token != 0 && dc->tokens[i].buffer == dc->shadow) {
			return true;
		}
	}
	return false;
}

/* A vertical blank: the shadow registers latch unless they wait for a token. */
static void fake_vsync(struct fake_dc *dc)
{
	if (dc->pending && !fake_waiting(dc)) {
		dc->pending = false;
		dc->active = dc->shadow;
		dc->latched_event = true;
		dc->latched_submission = dc->pending_submission;
	}
}

static ce_status fake_set_readiness(void *ctx, uint32_t buffer, uint64_t token)
{
	struct fake_dc *dc = ctx;
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].token == 0) {
			dc->tokens[i].buffer = buffer;
			dc->tokens[i].token = token;
			return CE_OK;
		}
	}
	return CE_ERR_BACKEND_BUSY;
}

static void fake_clear_readiness(void *ctx, uint32_t buffer)
{
	struct fake_dc *dc = ctx;
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].buffer == buffer) {
			dc->tokens[i].token = 0;
		}
	}
}

static void fake_readiness_failed(void *ctx, uint64_t token)
{
	struct fake_dc *dc = ctx;
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].token == token) {
			/* The commit waiting on it never latches. */
			if (dc->pending && dc->tokens[i].buffer == dc->shadow) {
				dc->pending = false;
			}
			dc->tokens[i].token = 0;
		}
	}
}

static const ce_backend_ops ops = {
	.capabilities = fake_capabilities,
	.check = fake_check,
	.commit = fake_commit,
	.poll_event = fake_poll_event,
};

static const ce_readiness_ops readiness_ops = {
	.set_readiness = fake_set_readiness,
	.clear_readiness = fake_clear_readiness,
	.readiness_failed = fake_readiness_failed,
};

static const ce_buffer_info info_xrgb = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };

static ce_layer full_layer(uint32_t buffer)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.z_order = 0,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

/* The next event must be this one: submission for PRESENTED and DROPPED,
 * buffer for RELEASED. */
static int expect(ce_engine *engine, int kind, uint64_t submission, uint32_t buffer, int line)
{
	ce_event event;
	if (ce_poll_event(engine, &event) != 1 || (int)event.kind != kind ||
	    (kind == CE_EVENT_RELEASED ? event.buffer != buffer : event.submission != submission)) {
		fprintf(stderr, "%s:%d: unexpected event order\n", __FILE__, line);
		return 1;
	}
	return 0;
}

static int none(ce_engine *engine, int line)
{
	ce_event event;
	if (ce_poll_event(engine, &event) != 0) {
		fprintf(stderr, "%s:%d: unexpected extra event, kind %d\n", __FILE__, line,
			(int)event.kind);
		return 1;
	}
	return 0;
}

#define EXPECT(kind, sub, buf) \
	do { \
		if (expect(engine, kind, sub, buf, __LINE__)) \
			return 1; \
	} while (0)
#define NONE() \
	do { \
		if (none(engine, __LINE__)) \
			return 1; \
	} while (0)

static int run(void)
{
	struct fake_dc dc = { 0 };
	ce_error_info info;
	uint64_t s1 = 0, s2 = 0, s3 = 0, s4 = 0, s5 = 0;
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, &dc);
	CHECK(engine != NULL);
	CHECK(CE_SET_READINESS_OPS(engine, &readiness_ops) == CE_OK);
	CHECK(ce_register_buffer(engine, BUF_A, &info_xrgb) == CE_OK);
	CHECK(ce_register_buffer(engine, BUF_B, &info_xrgb) == CE_OK);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* (d) A tokenless buffer: submission id, then PRESENTED. Nothing was on
	 * screen before, so no RELEASED. */
	CHECK(ce_finish_write(engine, BUF_A) == CE_OK);
	CHECK(ce_present(engine, &frame, &s1, &info) == CE_OK);
	NONE(); /* no event before the latch */
	fake_vsync(&dc);
	EXPECT(CE_EVENT_PRESENTED, s1, 0);
	NONE();

	/* (a) A signalled token: submission id, the commit waits, then
	 * PRESENTED, then RELEASED of the buffer that was on screen. */
	layer = full_layer(BUF_B);
	CHECK(ce_finish_write_ready(engine, BUF_B, 21) == CE_OK);
	CHECK(ce_present(engine, &frame, &s2, &info) == CE_OK);
	CHECK(s2 != s1);
	fake_vsync(&dc);
	NONE(); /* pending: not latched, not presented */
	CHECK(ce_readiness_signalled(engine, 21) == 1);
	NONE(); /* the signal alone is not an event */
	fake_vsync(&dc);
	EXPECT(CE_EVENT_PRESENTED, s2, 0);
	EXPECT(CE_EVENT_RELEASED, 0, BUF_A);
	NONE();

	/* (b) A failed token: DROPPED, then RELEASED of the dropped buffer, and
	 * never PRESENTED, not even at a later vsync. */
	layer = full_layer(BUF_A);
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_A, 22) == CE_OK);
	CHECK(ce_present(engine, &frame, &s3, &info) == CE_OK);
	fake_vsync(&dc);
	NONE();
	CHECK(ce_readiness_failed(engine, 22) == 1);
	EXPECT(CE_EVENT_DROPPED, s3, 0);
	EXPECT(CE_EVENT_RELEASED, 0, BUF_A);
	NONE();
	fake_vsync(&dc);
	NONE();
	CHECK(dc.active == BUF_B);

	/* (c) A timed-out token (ce_set_readiness_timeout): the same as (b). */
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_set_readiness_timeout(engine, 30) == CE_OK);
	CHECK(ce_advance_time(engine, 1000) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_A, 23) == CE_OK);
	CHECK(ce_present(engine, &frame, &s4, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_advance_time(engine, 1029) == CE_OK);
	NONE();
	CHECK(ce_advance_time(engine, 1030) == CE_OK);
	EXPECT(CE_EVENT_DROPPED, s4, 0);
	EXPECT(CE_EVENT_RELEASED, 0, BUF_A);
	NONE();
	fake_vsync(&dc);
	NONE();
	CHECK(ce_set_readiness_timeout(engine, 0) == CE_OK);

	/* (d) again, after the drops: a tokenless buffer keeps today's order,
	 * PRESENTED, then RELEASED of the buffer that was on screen. */
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_A) == CE_OK);
	CHECK(ce_present(engine, &frame, &s5, &info) == CE_OK);
	CHECK(s5 != s4 && s5 != s3);
	fake_vsync(&dc);
	EXPECT(CE_EVENT_PRESENTED, s5, 0);
	EXPECT(CE_EVENT_RELEASED, 0, BUF_B);
	NONE();
	CHECK(dc.active == BUF_A);
	return 0;
}

int main(void)
{
	CHECK(CE_ABI_CHECK());
	if (run() != 0) {
		return 1;
	}
	puts("ok");
	return 0;
}
