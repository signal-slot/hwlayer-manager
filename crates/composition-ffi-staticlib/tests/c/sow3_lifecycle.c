/*
 * SoW 3.2 (C ABI) and 3.1 bullet 4: the whole frame lifecycle driven from C
 * with only the public header, on a one-plane backend that does NOT accept a
 * commit before the latch (replace_pending = 0).
 *
 * smoke.c already covers one frame, the drop path and the latch timeout.
 * This program covers what it leaves out: three consecutive frames on a
 * single plane, the release of each previous buffer exactly at the latch of
 * its successor (after the PRESENTED event), CE_ERR_BUSY for a commit made
 * while one is pending, and the error codes of unknown buffers, unknown
 * outputs and unregistering a buffer in use.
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

enum { OUT = 3, PLANE = 5 };
enum { BUF_A = 1, BUF_B = 2, BUF_C = 3 };

struct fake {
	bool pending;
	uint64_t pending_submission;
	uint32_t shadow, active;
	bool latched_event;
	uint64_t latched_submission;
	int commits;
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
	(void)ctx;
	(void)frame;
	(void)a;
	(void)n;
	return CE_OK;
}

static ce_status fake_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			     const ce_assignment *a, size_t n)
{
	struct fake *f = ctx;
	f->shadow = n ? frame->layers[a[0].layer].buffer : 0;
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
		f->active = f->shadow;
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
	uint64_t s1 = 0, s2 = 0, s3 = 0;

	CHECK(CE_ABI_CHECK());
	ce_engine *e = ce_engine_init(storage, sizeof(storage), &ops, &f);
	CHECK(e != NULL);

	const ce_buffer_info bi = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_ARGB8888 };
	CHECK(ce_register_buffer(e, BUF_A, &bi) == CE_OK);
	CHECK(ce_register_buffer(e, BUF_B, &bi) == CE_OK);
	CHECK(ce_register_buffer(e, BUF_C, &bi) == CE_OK);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_WRITABLE);

	ce_layer layer = layer_of(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	/* Error paths first: none of them reaches the backend. */
	CHECK(ce_present(e, &frame, &s1, &info) == CE_ERR_BUFFER_NOT_READY);
	CHECK(info.status == CE_ERR_BUFFER_NOT_READY);
	layer.buffer = 99;
	CHECK(ce_present(e, &frame, &s1, &info) == CE_ERR_UNKNOWN_BUFFER);
	layer.buffer = BUF_A;
	CHECK(ce_finish_write(e, BUF_A) == CE_OK);
	frame.output = OUT + 1;
	CHECK(ce_present(e, &frame, &s1, &info) == CE_ERR_UNKNOWN_OUTPUT);
	frame.output = OUT;
	CHECK(f.commits == 0);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_READY);

	/* Frame 1: accepted is not shown. */
	CHECK(ce_present(e, &frame, &s1, &info) == CE_OK);
	CHECK(s1 != 0 && f.commits == 1);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_SUBMITTED);
	CHECK(ce_poll_event(e, &ev) == 0);
	CHECK(ce_unregister_buffer(e, BUF_A) == CE_ERR_BUFFER_IN_USE);

	/* Without replace_pending a second commit must wait for the latch. */
	CHECK(ce_finish_write(e, BUF_B) == CE_OK);
	layer.buffer = BUF_B;
	CHECK(ce_present(e, &frame, &s2, &info) == CE_ERR_BUSY);
	CHECK(f.commits == 1);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_READY);

	vsync(&f);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_PRESENTED && ev.submission == s1 && ev.output == OUT);
	CHECK(ce_poll_event(e, &ev) == 0); /* nothing to release yet */
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_SCANNING);
	CHECK(f.active == BUF_A);

	/* Frame 2: A stays on screen and protected until B latches. */
	CHECK(ce_present(e, &frame, &s2, &info) == CE_OK);
	CHECK(s2 > s1);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_SUBMITTED);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_SCANNING);
	CHECK(ce_begin_write(e, BUF_A) == CE_ERR_BUFFER_IN_USE);
	CHECK(ce_poll_event(e, &ev) == 0);
	vsync(&f);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_PRESENTED && ev.submission == s2);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_RELEASED && ev.buffer == BUF_A);
	CHECK(ce_poll_event(e, &ev) == 0);
	CHECK(f.active == BUF_B);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_SCANNING);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_READY);
	/* The released buffer is ours again. */
	CHECK(ce_begin_write(e, BUF_A) == CE_OK);
	CHECK(ce_buffer_state(e, BUF_A) == CE_BUFFER_WRITABLE);
	CHECK(ce_finish_write(e, BUF_A) == CE_OK);
	CHECK(ce_unregister_buffer(e, BUF_B) == CE_ERR_BUFFER_IN_USE);

	/* Frame 3 uses C; B is released at its latch. */
	CHECK(ce_finish_write(e, BUF_C) == CE_OK);
	layer.buffer = BUF_C;
	CHECK(ce_present(e, &frame, &s3, &info) == CE_OK);
	CHECK(s3 > s2);
	vsync(&f);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_PRESENTED && ev.submission == s3);
	CHECK(ce_poll_event(e, &ev) == 1);
	CHECK(ev.kind == CE_EVENT_RELEASED && ev.buffer == BUF_B);
	CHECK(ce_poll_event(e, &ev) == 0);
	CHECK(ce_buffer_state(e, BUF_C) == CE_BUFFER_SCANNING);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_READY);
	CHECK(ce_unregister_buffer(e, BUF_B) == CE_OK);
	CHECK(ce_buffer_state(e, BUF_B) == CE_BUFFER_UNKNOWN);

	puts("ok");
	return 0;
}
