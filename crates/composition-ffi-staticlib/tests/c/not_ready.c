/*
 * Baseline of today's readiness contract through the C interface: a buffer
 * that was not marked written is refused with CE_ERR_BUFFER_NOT_READY and
 * nothing reaches the backend; once ce_finish_write ran, the frame is
 * accepted. No fences are involved. This guards C callers that never use
 * readiness tokens.
 *
 * Exit status 0 means every check passed.
 */
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

static int failures;

#define CHECK_EQ(actual, expected) \
	do { \
		long long a_ = (long long)(actual), e_ = (long long)(expected); \
		if (a_ != e_) { \
			fprintf(stderr, "%s:%d: %s is %lld, expected %lld\n", __FILE__, __LINE__, \
				#actual, a_, e_); \
			failures++; \
		} \
	} while (0)

enum { OUT = 7, PLANE = 31, BUF = 1 };

struct backend {
	int commits;
	uint64_t last_submission;
};

static void be_capabilities(void *ctx, ce_capabilities *out)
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
	out->replace_pending = 1;
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *a, size_t n)
{
	(void)ctx;
	(void)frame;
	(void)a;
	(void)n;
	return CE_OK;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *a, size_t n)
{
	struct backend *b = ctx;
	(void)frame;
	(void)a;
	(void)n;
	b->commits++;
	b->last_submission = submission;
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	(void)ctx;
	(void)out;
	return false;
}

static const ce_backend_ops ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

int main(void)
{
	struct backend be;
	const ce_buffer_info buffer_info = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };
	ce_layer layer = {
		.buffer = BUF,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.z_order = 0,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };
	ce_error_info info;
	ce_event event;
	uint64_t submission = 0;

	memset(&be, 0, sizeof(be));
	if (!CE_ABI_CHECK()) {
		fprintf(stderr, "ABI mismatch\n");
		return 1;
	}
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, &be);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		return 1;
	}
	CHECK_EQ(ce_register_buffer(engine, BUF, &buffer_info), CE_OK);

	/* Registered, never marked written: refused, nothing reaches the backend. */
	CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_WRITABLE);
	memset(&info, 0, sizeof(info));
	CHECK_EQ(ce_present(engine, &frame, &submission, &info), CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.status, CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.buffer, BUF);
	CHECK_EQ(be.commits, 0);
	CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_WRITABLE);
	CHECK_EQ(ce_poll_event(engine, &event), 0);

	/* Marked written: the same frame is accepted. */
	CHECK_EQ(ce_finish_write(engine, BUF), CE_OK);
	CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_READY);
	CHECK_EQ(ce_present(engine, &frame, &submission, &info), CE_OK);
	CHECK_EQ(be.commits, 1);
	CHECK_EQ(be.last_submission, submission);
	CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_SUBMITTED);

	if (failures) {
		return 1;
	}
	puts("ok");
	return 0;
}
