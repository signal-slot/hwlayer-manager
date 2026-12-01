/*
 * SoW 3.1 bullet 5, seen from C: which of the desired, submitted,
 * hardware-latched and safely released states a C client can tell apart,
 * through the public header only. One frame goes through validate+commit
 * (ce_present), latch (backend event) and release (next frame latches).
 * Exit status 0 means every check passed. See the driver for the gaps.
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

enum { OUT = 3, PLANE = 5 };
enum { BUF_A = 1, BUF_B = 2 };

struct fake {
	bool pending;
	uint64_t pending_submission;
	bool latched_event;
	uint64_t latched_submission;
	int checks, commits;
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
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
	out->replace_pending = 0;
}

static ce_status fake_check(void *ctx, const ce_frame *frame, const ce_assignment *a, size_t n)
{
	struct fake *f = ctx;
	(void)frame;
	(void)a;
	(void)n;
	f->checks++;
	return CE_OK;
}

static ce_status fake_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			     const ce_assignment *a, size_t n)
{
	struct fake *f = ctx;
	(void)frame;
	(void)a;
	(void)n;
	f->pending = true;
	f->pending_submission = submission;
	f->commits++;
	return CE_OK;
}

static bool fake_poll_event(void *ctx, ce_backend_event *out)
{
	struct fake *f = ctx;
	if (!f->latched_event) {
		return false;
	}
	f->latched_event = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUT;
	out->submission = f->latched_submission;
	return true;
}

static void vsync(struct fake *f)
{
	if (f->pending) {
		f->pending = false;
		f->latched_event = true;
		f->latched_submission = f->pending_submission;
	}
}

static ce_layer layer_of(uint32_t buffer)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

int main(void)
{
	static const ce_backend_ops ops = {
		.capabilities = fake_capabilities,
		.check = fake_check,
		.commit = fake_commit,
		.poll_event = fake_poll_event,
	};
	struct fake f = { 0 };
	ce_event ev;
	ce_error_info info;
	uint64_t s1 = 0, s2 = 0;

	CHECK(CE_ABI_CHECK());
	ce_engine *e = ce_engine_init(storage, sizeof(storage), &ops, &f);
	CHECK(e != NULL);

	const ce_buffer_info bi = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_ARGB8888 };
	CHECK(ce_register_buffer(e, BUF_A, &bi) == CE_OK);
	CHECK(ce_register_buffer(e, BUF_B, &bi) == CE_OK);
	CHECK(ce_finish_write(e, BUF_A) == CE_OK);
	CHECK(ce_finish_write(e, BUF_B) == CE_OK);

	ce_layer layer = layer_of(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* Desired: the C client holds the frame description; the engine
	 * keeps none and nothing is queryable. Buffer is only "ready". */
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_READY);
	CHECK(f.checks == 0 && f.commits == 0);

	/* Submitted: validate and commit happen in ce_present; the
	 * submission id is returned and the buffer state says SUBMITTED. */
	CHECK(ce_present(e, &frame, &s1, &info) == CE_OK);
	CHECK(s1 != 0 && f.checks == 1 && f.commits == 1);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_SUBMITTED);
	/* Not latched: no event yet. There is no pending query; the only
	 * indirect sign is CE_ERR_BUSY on a second frame (backend without
	 * replace_pending). */
	CHECK(ce_poll_event(e, &ev) == 0);
	layer.buffer = BUF_B;
	CHECK(ce_present(e, &frame, &s2, &info) == CE_ERR_BUSY);
	CHECK(f.commits == 1);
	layer.buffer = BUF_A;

	/* Latched: PRESENTED event with the submission, buffer SCANNING.
	 * Not released: no RELEASED event, writing is refused. */
	vsync(&f);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_PRESENTED && ev.submission == s1 && ev.output == OUT);
	CHECK(ce_poll_event(e, &ev) == 0);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_SCANNING);
	CHECK(ce_begin_write(e, BUF_A) == CE_ERR_BUFFER_IN_USE);
	/* No longer pending: a second frame is accepted. */
	layer.buffer = BUF_B;
	CHECK(ce_present(e, &frame, &s2, &info) == CE_OK);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_SUBMITTED);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_SCANNING);

	/* Released: at the latch of the successor, RELEASED for A. */
	vsync(&f);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_PRESENTED && ev.submission == s2);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_RELEASED && ev.buffer == BUF_A);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_READY);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_SCANNING);

	puts("ok");
	return 0;
}
