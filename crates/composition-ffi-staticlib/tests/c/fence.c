/*
 * Readiness tokens through the C interface: a C caller finishing buffers
 * whose content completes later, and C backends that either cannot wait for
 * a token (no readiness hooks) or wait for it themselves (ce_readiness_ops).
 *
 * Host only. The backends are models in C of a display controller with
 * shadow registers; nothing here talks to a device, and nothing here says
 * how a real driver treats a fence.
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
	int commits;

	/* Readiness hooks, used only when registered. */
	struct {
		uint32_t buffer;
		uint64_t token;
	} tokens[MAX_TOKENS]; /* token 0: free slot */
	int set_calls;
	int clear_calls;
	int failed_calls;
	uint64_t last_set_token;
	uint32_t last_set_buffer;
	uint32_t last_cleared;
	uint64_t last_failed;
	uint64_t refuse_token; /* set_readiness refuses this one */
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

/* Whether the shadow buffer still waits for a token. */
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
	dc->last_set_buffer = buffer;
	dc->last_set_token = token;
	if (token == dc->refuse_token) {
		return CE_ERR_BACKEND_REJECTED;
	}
	int free_slot = -1;
	for (int i = 0; i < MAX_TOKENS; i++) {
		if (dc->tokens[i].token != 0 && dc->tokens[i].buffer == buffer) {
			dc->tokens[i].token = token;
			return CE_OK;
		}
		if (dc->tokens[i].token == 0 && free_slot < 0) {
			free_slot = i;
		}
	}
	if (free_slot < 0) {
		return CE_ERR_BACKEND_BUSY;
	}
	dc->tokens[free_slot].buffer = buffer;
	dc->tokens[free_slot].token = token;
	return CE_OK;
}

static void fake_clear_readiness(void *ctx, uint32_t buffer)
{
	struct fake_dc *dc = ctx;
	dc->clear_calls++;
	dc->last_cleared = buffer;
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
	dc->last_failed = token;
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

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage_plain[CE_ENGINE_SIZE];
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage_waiting[CE_ENGINE_SIZE];

/* A backend without readiness hooks: pending buffers are refused. */
static int test_backend_that_cannot_wait(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t token = 0, submission = 0;
	ce_engine *engine = ce_engine_init(storage_plain, sizeof(storage_plain), &ops, &dc);
	CHECK(engine != NULL);
	CHECK(ce_register_buffer(engine, BUF_A, &info_xrgb) == CE_OK);
	CHECK(ce_register_buffer(engine, BUF_B, &info_xrgb) == CE_OK);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* Invalid arguments are refused, never ignored. */
	CHECK(ce_finish_write_ready(engine, BUF_A, 0) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_WRITABLE);
	CHECK(ce_finish_write_ready(NULL, BUF_A, 7) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_finish_write_ready(engine, 99, 7) == CE_ERR_UNKNOWN_BUFFER);
	CHECK(ce_readiness_signalled(engine, 0) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_readiness_failed(engine, 0) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_readiness_signalled(NULL, 7) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_set_readiness_timeout(NULL, 5) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_buffer_readiness(engine, 99, &token) == -1);
	CHECK(ce_buffer_readiness(NULL, BUF_A, &token) == -1);

	/* Pending: ready by state, but refused by ce_present. */
	CHECK(ce_finish_write_ready(engine, BUF_A, 7) == CE_OK);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_READY);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_PENDING);
	CHECK(token == 7);
	CHECK(ce_buffer_readiness(engine, BUF_A, NULL) == CE_READINESS_PENDING);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.status == CE_ERR_BUFFER_NOT_READY && info.buffer == BUF_A);
	CHECK(dc.commits == 0);
	CHECK(ce_poll_event(engine, &event) == 0);

	/* An unrelated token changes nothing; the right one allows the frame. */
	CHECK(ce_readiness_signalled(engine, 8) == 0);
	CHECK(ce_readiness_signalled(engine, 7) == 1);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_NONE);
	CHECK(ce_readiness_signalled(engine, 7) == 0);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	CHECK(dc.commits == 1);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == submission);

	/* Failure: refused until written again; a late signal changes nothing. */
	layer = full_layer(BUF_B);
	CHECK(ce_finish_write_ready(engine, BUF_B, 9) == CE_OK);
	CHECK(ce_readiness_failed(engine, 9) == 1);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_FAILED);
	CHECK(token == 9);
	CHECK(ce_readiness_failed(engine, 9) == 0);
	CHECK(ce_readiness_signalled(engine, 9) == 0);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_FAILED);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.buffer == BUF_B);
	CHECK(dc.commits == 1);
	/* Nothing was submitted, so nothing is dropped. */
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_NONE);

	/* Timeout, counted from the time the buffer was finished. */
	CHECK(ce_set_readiness_timeout(engine, 50) == CE_OK);
	CHECK(ce_advance_time(engine, 100) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 10) == CE_OK);
	CHECK(ce_advance_time(engine, 149) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_PENDING);
	CHECK(ce_advance_time(engine, 150) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_TIMED_OUT);
	CHECK(token == 10);
	CHECK(ce_readiness_signalled(engine, 10) == 0);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_set_readiness_timeout(engine, 0) == CE_OK);

	/* Old calls are unchanged: write, finish, present, latch, release. */
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_B) == CE_OK);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_NONE);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == submission);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_A);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.active == BUF_B);
	/* The hooks were never registered, so never called. */
	CHECK(dc.set_calls == 0 && dc.clear_calls == 0 && dc.failed_calls == 0);
	return 0;
}

/* A backend with readiness hooks: it receives the token and waits. */
static int test_backend_that_waits(void)
{
	struct fake_dc dc = { 0 };
	ce_event event;
	ce_error_info info;
	uint64_t token = 0, first = 0, second = 0, third = 0;
	ce_engine *engine = ce_engine_init(storage_waiting, sizeof(storage_waiting), &ops, &dc);
	CHECK(engine != NULL);

	/* Registration is checked: size and a set_readiness are required. */
	CHECK(ce_set_readiness_ops(NULL, &readiness_ops, sizeof(readiness_ops)) ==
	      CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_set_readiness_ops(engine, &readiness_ops, sizeof(readiness_ops) - 1) ==
	      CE_ERR_INVALID_ARGUMENT);
	const ce_readiness_ops no_set = { .clear_readiness = fake_clear_readiness };
	CHECK(CE_SET_READINESS_OPS(engine, &no_set) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_set_readiness_ops(engine, NULL, 0) == CE_OK);
	CHECK(CE_SET_READINESS_OPS(engine, &readiness_ops) == CE_OK);

	CHECK(ce_register_buffer(engine, BUF_A, &info_xrgb) == CE_OK);
	CHECK(ce_register_buffer(engine, BUF_B, &info_xrgb) == CE_OK);
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* A buffer finished without a token gives the backend nothing. */
	CHECK(ce_finish_write(engine, BUF_B) == CE_OK);
	layer = full_layer(BUF_B);
	CHECK(ce_present(engine, &frame, &first, &info) == CE_OK);
	CHECK(dc.set_calls == 0);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == first);

	/* Pending: committed, the backend has the token and does not latch. */
	layer = full_layer(BUF_A);
	CHECK(ce_finish_write_ready(engine, BUF_A, 11) == CE_OK);
	CHECK(ce_present(engine, &frame, &second, &info) == CE_OK);
	CHECK(dc.set_calls >= 1);
	CHECK(dc.last_set_buffer == BUF_A && dc.last_set_token == 11);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_SUBMITTED);
	CHECK(ce_buffer_readiness(engine, BUF_A, &token) == CE_READINESS_PENDING);
	CHECK(token == 11);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.active == BUF_B);

	/* The signal clears the backend's token; the next vsync latches. */
	CHECK(ce_readiness_signalled(engine, 11) == 1);
	CHECK(dc.clear_calls == 1 && dc.last_cleared == BUF_A);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == second);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_B);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(dc.active == BUF_A);

	/* Failure: the backend forgets the token, the submission is dropped. */
	layer = full_layer(BUF_B);
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 12) == CE_OK);
	CHECK(ce_present(engine, &frame, &third, &info) == CE_OK);
	CHECK(dc.last_set_buffer == BUF_B && dc.last_set_token == 12);
	CHECK(ce_readiness_failed(engine, 12) == 1);
	CHECK(dc.failed_calls == 1 && dc.last_failed == 12);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_DROPPED && event.submission == third && event.output == OUT);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_B);
	CHECK(ce_poll_event(engine, &event) == 0);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 0);
	/* What was on screen stays. */
	CHECK(dc.active == BUF_A);
	CHECK(ce_buffer_state(engine, BUF_A) == CE_BUFFER_SCANNING);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_FAILED);
	/* A failed buffer is refused even by a backend that waits. */
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.buffer == BUF_B);

	/* Timeout: the waiting submission is reported as dropped. */
	uint64_t fourth = 0;
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_set_readiness_timeout(engine, 30) == CE_OK);
	CHECK(ce_advance_time(engine, 1000) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 13) == CE_OK);
	CHECK(ce_present(engine, &frame, &fourth, &info) == CE_OK);
	CHECK(dc.last_set_token == 13);
	fake_vsync(&dc);
	CHECK(ce_advance_time(engine, 1029) == CE_OK);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_advance_time(engine, 1030) == CE_OK);
	CHECK(dc.failed_calls == 2 && dc.last_failed == 13);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_DROPPED && event.submission == fourth);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_B);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_buffer_readiness(engine, BUF_B, &token) == CE_READINESS_TIMED_OUT);
	CHECK(token == 13);
	CHECK(ce_set_readiness_timeout(engine, 0) == CE_OK);

	/* A token the backend cannot honour is refused with its code. */
	int commits = dc.commits;
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(ce_finish_write_ready(engine, BUF_B, 14) == CE_OK);
	dc.refuse_token = 14;
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_BACKEND_REJECTED);
	CHECK(dc.commits == commits);
	CHECK(ce_buffer_state(engine, BUF_B) == CE_BUFFER_READY);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_PENDING);
	CHECK(ce_poll_event(engine, &event) == 0);

	/* Rewriting the buffer clears the token on the backend too. */
	int clears = dc.clear_calls;
	CHECK(ce_begin_write(engine, BUF_B) == CE_OK);
	CHECK(dc.clear_calls == clears + 1 && dc.last_cleared == BUF_B);
	CHECK(ce_buffer_readiness(engine, BUF_B, NULL) == CE_READINESS_NONE);
	return 0;
}

int main(void)
{
	CHECK(CE_ABI_CHECK());
	CHECK(CE_ABI_CHECK_ADVISE());
	if (test_backend_that_cannot_wait() != 0) {
		return 1;
	}
	if (test_backend_that_waits() != 0) {
		return 1;
	}
	puts("ok");
	return 0;
}
