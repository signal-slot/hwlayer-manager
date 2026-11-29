/*
 * Edge cases of readiness tokens through the C interface that fence.c does
 * not cover: engine creation with NULL arguments, unknown tokens with a
 * waiting backend, signal after fail and fail after signal, a timeout
 * observed through ce_poll_event, two buffers sharing one token, and a
 * buffer finished again with a new token after its release.
 *
 * Host only. The backend is a model in C of a controller with shadow
 * registers; nothing here talks to a device.
 *
 * Cases left out because composition_engine.h documents nothing for them:
 * NULL engine or NULL event for ce_present and ce_poll_event, NULL engine
 * for ce_readiness_failed, and the result of ce_finish_write_ready on a
 * buffer that is not writable.
 *
 * Exit status 0 means every check passed.
 */
#include "composition_engine.h"

#include <stdio.h>

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); \
			return 1; \
		} \
	} while (0)

enum { OUT = 3, PLANE = 21 };
enum { BUF_A = 1, BUF_B = 2, BUF_C = 3 };
enum { MAX_TOKENS = 8 };

struct fake_dc {
	bool pending;
	uint64_t pending_submission;
	uint32_t shadow;
	uint32_t active;
	bool latched_event;
	uint64_t latched_submission;
	int commits;

	struct {
		uint32_t buffer;
		uint64_t token;
	} tokens[MAX_TOKENS]; /* token 0: free slot */
	int set_calls;
	int clear_calls;
	int failed_calls;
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
	dc->commits++;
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
	dc->set_calls++;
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
	dc->clear_calls++;
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].buffer == buffer) {
			dc->tokens[i].token = 0;
		}
	}
}

static void fake_readiness_failed(void *ctx, uint64_t token)
{
	struct fake_dc *dc = ctx;
	dc->failed_calls++;
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].token == token) {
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

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage_a[CE_ENGINE_SIZE];
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage_b[CE_ENGINE_SIZE];

static ce_engine *new_engine(unsigned char *storage, struct fake_dc *dc, bool waits)
{
	ce_engine *engine = ce_engine_init(storage, CE_ENGINE_SIZE, &ops, dc);
	if (engine == NULL) {
		return NULL;
	}
	if (waits && CE_SET_READINESS_OPS(engine, &readiness_ops) != CE_OK) {
		return NULL;
	}
	if (ce_register_buffer(engine, BUF_A, &info_xrgb) != CE_OK ||
	    ce_register_buffer(engine, BUF_B, &info_xrgb) != CE_OK ||
	    ce_register_buffer(engine, BUF_C, &info_xrgb) != CE_OK) {
		return NULL;
	}
	return engine;
}

/* Arguments the header says are refused or answered with -1. */
static int test_arguments(void)
{
	struct fake_dc dc = { 0 };
	uint64_t token = 55;

	/* NULL storage or ops: ce_engine_init returns NULL. */
	CHECK(ce_engine_init(NULL, CE_ENGINE_SIZE, &ops, &dc) == NULL);
	CHECK(ce_engine_init(storage_a, CE_ENGINE_SIZE, NULL, &dc) == NULL);

	ce_engine *engine = new_engine(storage_a, &dc, true);
	CHECK(engine != NULL);

	/* A NULL engine is -1 for the two queries that say so. */
	CHECK(ce_buffer_state(NULL, BUF_A) == -1);
	CHECK(ce_buffer_readiness(NULL, BUF_A, &token) == -1);
	CHECK(token == 55);

	/* Unregistered buffer: -1, and *token is left alone. */
	CHECK(ce_buffer_state(engine, 99) == CE_BUFFER_UNKNOWN);
	CHECK(ce_buffer_readiness(engine, 99, &token) == -1);
	CHECK(token == 55);

	/* CE_READINESS_NONE does not write *token either. */
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_NONE);
	CHECK(token == 55);

	/* A refused token changes nothing about the buffer. */
	CHECK(ce_finish_write_ready(engine, BUF_A, 0) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_WRITABLE);
	CHECK(ce_buffer_readiness(engine, BUF_A, NULL) == CE_READINESS_NONE);

	/* Token 0 is refused for signal and failure, with a waiting backend too. */
	CHECK(ce_readiness_signalled(engine, 0) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_readiness_failed(engine, 0) == CE_ERR_INVALID_ARGUMENT);
	CHECK(dc.failed_calls == 0 && dc.clear_calls == 0 && dc.set_calls == 0);
	return 0;
}

/* Unknown tokens, signal after fail, fail after signal, with a waiting backend. */
static int test_unknown_and_order(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t token = 0, submission = 0;
	ce_engine *engine = new_engine(storage_a, &dc, true);
	CHECK(engine != NULL);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* Unknown token, nothing pending: nothing changes. */
	CHECK(ce_readiness_signalled(engine, 77) == 0);
	CHECK(ce_readiness_failed(engine, 77) == 0);
	CHECK(dc.clear_calls == 0 && dc.failed_calls == 0);
	CHECK(ce_poll_event(engine, &event) == 0);

	/* Unknown token while another is pending: the pending one stays. */
	CHECK(ce_finish_write_ready(engine, BUF_A, 7) == CE_OK);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	CHECK(dc.set_calls >= 1);
	CHECK(ce_readiness_signalled(engine, 8) == 0);
	CHECK(ce_readiness_failed(engine, 8) == 0);
	CHECK(dc.clear_calls == 0 && dc.failed_calls == 0);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_PENDING);
	CHECK(token == 7);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_SUBMITTED);
	CHECK(ce_poll_event(engine, &event) == 0);

	/* Fail after signal: the signal won, the failure changes nothing. */
	CHECK(ce_readiness_signalled(engine, 7) == 1);
	CHECK(dc.clear_calls == 1);
	CHECK(ce_readiness_failed(engine, 7) == 0);
	CHECK(dc.failed_calls == 0);
	CHECK(ce_buffer_readiness(engine, BUF_A, NULL) == CE_READINESS_NONE);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == submission);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_SCANNING);

	/* Signal after fail: the failure won, the late signal changes nothing. */
	layer = full_layer(BUF_B);
	CHECK(ce_finish_write_ready(engine, BUF_B, 9) == CE_OK);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	CHECK(ce_readiness_failed(engine, 9) == 1);
	CHECK(dc.failed_calls == 1);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_DROPPED && event.submission == submission);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_B);
	CHECK(ce_poll_event(engine, &event) == 0);
	int clears = dc.clear_calls;
	CHECK(ce_readiness_signalled(engine, 9) == 0);
	CHECK(dc.clear_calls == clears);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_FAILED);
	CHECK(token == 9);
	CHECK(ce_poll_event(engine, &event) == 0);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.active == BUF_A);
	/* A second failure of the same token is not counted again. */
	CHECK(ce_readiness_failed(engine, 9) == 0);
	CHECK(dc.failed_calls == 1);
	CHECK(ce_poll_event(engine, &event) == 0);
	return 0;
}

/* A readiness timeout of a buffer nothing was submitted for. */
static int test_timeout_events(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t token = 0;
	ce_engine *engine = new_engine(storage_a, &dc, false);
	CHECK(engine != NULL);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* Without hooks a pending buffer is refused at present, so it submits
	 * nothing: its timeout has no submission to drop and queues no event. */
	CHECK(ce_set_readiness_timeout(engine, 10) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_A, 5) == CE_OK);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(ce_advance_time(engine, 10) == CE_OK);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_TIMED_OUT);
	CHECK(token == 5);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_READY);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.buffer == BUF_A);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.commits == 0);

	/* Time passing again does not change a timed out buffer. */
	CHECK(ce_advance_time(engine, 1000) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_A, NULL) == CE_READINESS_TIMED_OUT);
	CHECK(ce_poll_event(engine, &event) == 0);
	return 0;
}

/* Timeout with a waiting backend: the drop and the release, by poll. */
static int test_timeout_waiting_backend(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t submission = 0, token = 0;
	ce_engine *engine = new_engine(storage_b, &dc, true);
	CHECK(engine != NULL);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	CHECK(ce_set_readiness_timeout(engine, 20) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_A, 31) == CE_OK);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	CHECK(ce_advance_time(engine, 19) == CE_OK);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_advance_time(engine, 20) == CE_OK);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_DROPPED && event.submission == submission);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_A);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_TIMED_OUT);
	CHECK(token == 31);
	/* Signal and failure after the timeout change nothing. */
	CHECK(ce_readiness_signalled(engine, 31) == 0);
	CHECK(ce_readiness_failed(engine, 31) == 0);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.failed_calls == 1);
	return 0;
}

/* Two buffers waiting for one token. */
static int test_shared_token(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t token = 0, submission = 0;
	ce_engine *engine = new_engine(storage_a, &dc, false);
	CHECK(engine != NULL);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* One signal makes both ready. */
	CHECK(ce_finish_write_ready(engine, BUF_A, 40) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 40) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_PENDING);
	CHECK(token == 40);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_PENDING);
	CHECK(token == 40);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.buffer == BUF_A);
	CHECK(ce_readiness_signalled(engine, 40) == 2);
	CHECK(ce_buffer_readiness(engine, BUF_A, NULL) == CE_READINESS_NONE);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_NONE);
	CHECK(ce_readiness_signalled(engine, 40) == 0);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == submission);

	/* A buffer with another token is not affected by a failure elsewhere. */
	CHECK(ce_finish_write_ready(engine, BUF_C, 41) == CE_OK);
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 42) == CE_OK);
	CHECK(ce_readiness_failed(engine, 42) == 1);
	CHECK(ce_buffer_readiness(engine, BUF_C, &token) == CE_READINESS_PENDING);
	CHECK(token == 41);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_FAILED);
	return 0;
}

static int test_shared_token_failure(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	uint64_t token = 0;
	ce_engine *engine = new_engine(storage_a, &dc, false);
	CHECK(engine != NULL);

	CHECK(ce_finish_write_ready(engine, BUF_A, 50) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 50) == CE_OK);
	CHECK(ce_readiness_failed(engine, 50) == 2);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_FAILED);
	CHECK(token == 50);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_FAILED);
	CHECK(token == 50);
	CHECK(ce_readiness_signalled(engine, 50) == 0);
	CHECK(ce_readiness_failed(engine, 50) == 0);
	CHECK(ce_poll_event(engine, &event) == 0);

	/* The timeout of a shared token fails both. */
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_set_readiness_timeout(engine, 5) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_A, 51) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 51) == CE_OK);
	CHECK(ce_advance_time(engine, 5) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_TIMED_OUT);
	CHECK(token == 51);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_TIMED_OUT);
	CHECK(token == 51);
	CHECK(ce_readiness_signalled(engine, 51) == 0);
	return 0;
}

/* A released buffer is written and finished again with a new token. */
static int test_refinish_after_release(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t token = 0, first = 0, second = 0, third = 0;
	ce_engine *engine = new_engine(storage_b, &dc, false);
	CHECK(engine != NULL);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	CHECK(ce_finish_write_ready(engine, BUF_A, 60) == CE_OK);
	CHECK(ce_readiness_signalled(engine, 60) == 1);
	CHECK(ce_present(engine, &frame, &first, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == first);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_SCANNING);

	/* Show B, so that A is released. */
	layer = full_layer(BUF_B);
	CHECK(ce_finish_write(engine, BUF_B) == CE_OK);
	CHECK(ce_present(engine, &frame, &second, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == second);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_A);
	CHECK(ce_poll_event(engine, &event) == 0);

	/* The old token is gone; a new one, even of the same value, starts fresh. */
	CHECK(ce_buffer_readiness(engine, BUF_A, NULL) == CE_READINESS_NONE);
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_WRITABLE);
	CHECK(ce_finish_write_ready(engine, BUF_A, 60) == CE_OK);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_READY);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_PENDING);
	CHECK(token == 60);
	layer = full_layer(BUF_A);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.buffer == BUF_A);
	CHECK(ce_readiness_signalled(engine, 60) == 1);
	CHECK(ce_present(engine, &frame, &third, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == third);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_B);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.active == BUF_A);

	/* A failed token, then a new one for the same buffer. */
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 61) == CE_OK);
	CHECK(ce_readiness_failed(engine, 61) == 1);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_FAILED);
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_NONE);
	CHECK(ce_finish_write_ready(engine, BUF_B, 62) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_PENDING);
	CHECK(token == 62);
	/* The old token's late signal does not touch the new pending state. */
	CHECK(ce_readiness_signalled(engine, 61) == 0);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_PENDING);
	return 0;
}

int main(void)
{
	CHECK(CE_ABI_CHECK());
	CHECK(CE_ABI_CHECK_ADVISE());
	if (test_arguments() != 0 || test_unknown_and_order() != 0 ||
	    test_timeout_events() != 0 || test_timeout_waiting_backend() != 0 ||
	    test_shared_token() != 0 || test_shared_token_failure() != 0 ||
	    test_refinish_after_release() != 0) {
		return 1;
	}
	puts("ok");
	return 0;
}
