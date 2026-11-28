/*
 * SoW section 3.2 (C ABI) and section 3.3 (what the final API must also
 * define), pinned through the C header and the static library.
 *
 * Prints one line per item: "SOW3 <item>: covered by <symbol>[; <note>]" or
 * "SOW3 <item>: not exposed[; <note>]". A line is printed only after the
 * checks behind it passed. The Rust driver compares the lines with its
 * expectation, so a change of the C interface shows up as a diff.
 *
 * Host test only: it says nothing about hardware.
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

enum { OUT = 7 };

struct dss {
	unsigned planes;
	unsigned outputs;
	uint8_t replace;
	ce_status commit_result;
	int commits;
	bool latch;
	uint64_t latch_submission;
	int pending_event; /* -1 none, else CE_BACKEND_* kind, delivered once */
};

static void caps(void *ctx, ce_capabilities *out)
{
	struct dss *d = ctx;
	out->output_count = d->outputs;
	for (unsigned i = 0; i < d->outputs && i < CE_MAX_OUTPUTS; i++) {
		out->outputs[i] = (ce_output_caps){ .id = OUT + i, .width = 640, .height = 480 };
	}
	out->plane_count = d->planes;
	for (unsigned i = 0; i < d->planes && i < CE_MAX_PLANES; i++) {
		out->planes[i] = (ce_plane_caps){
			.id = 100 + i,
			.kind = i == 0 ? CE_PLANE_PRIMARY : CE_PLANE_OVERLAY,
			.outputs = (1u << d->outputs) - 1,
			.format_count = 1,
			.zpos_min = (int32_t)i,
			.zpos_max = (int32_t)i,
			.blend_modes = (1u << CE_BLEND_OPAQUE) | (1u << CE_BLEND_PREMULTIPLIED),
		};
		out->planes[i].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	}
	out->replace_pending = d->replace;
}

static ce_status check(void *ctx, const ce_frame *f, const ce_assignment *a, size_t n)
{
	(void)ctx;
	(void)f;
	(void)a;
	(void)n;
	return CE_OK;
}

static ce_status commit(void *ctx, uint64_t s, const ce_frame *f, const ce_assignment *a, size_t n)
{
	struct dss *d = ctx;
	(void)f;
	(void)a;
	(void)n;
	if (d->commit_result != CE_OK) {
		return d->commit_result;
	}
	d->commits++;
	d->latch_submission = s;
	return CE_OK;
}

static bool poll(void *ctx, ce_backend_event *out)
{
	struct dss *d = ctx;
	if (d->pending_event >= 0) {
		out->kind = (uint8_t)d->pending_event;
		d->pending_event = -1;
		return true;
	}
	if (d->latch) {
		d->latch = false;
		out->kind = CE_BACKEND_LATCHED;
		out->output = OUT;
		out->submission = d->latch_submission;
		return true;
	}
	return false;
}

static const ce_backend_ops OPS = { caps, check, commit, poll };
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

static ce_engine *fresh(struct dss *d, unsigned planes)
{
	memset(d, 0, sizeof(*d));
	d->planes = planes;
	d->outputs = 1;
	d->pending_event = -1;
	return ce_engine_init(storage, sizeof(storage), &OPS, d);
}

static ce_layer layer(uint32_t buffer, int32_t z)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.z_order = z,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_PREMULTIPLIED,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static const ce_buffer_info INFO = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };

/* Registers buffers 1..n and marks them complete. */
static int ready(ce_engine *e, uint32_t n)
{
	for (uint32_t b = 1; b <= n; b++) {
		CHECK(ce_register_buffer(e, b, &INFO) == CE_OK);
		CHECK(ce_finish_write(e, b) == CE_OK);
	}
	return 0;
}

int main(void)
{
	struct dss d;
	ce_event ev;
	ce_error_info info;
	uint64_t s1 = 0, s2 = 0, s3 = 0;

	CHECK(CE_ABI_CHECK());
	CHECK(CE_ABI_CHECK_ADVISE());

	/*
	 * Opaque buffer handles: a 32-bit id and an immutable description of
	 * modifier, size and format. 24 bytes with padding: nothing in it
	 * carries a file descriptor or an address.
	 */
	CHECK(sizeof(ce_buffer_info) == 8 + 3 * 4 + 4);
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		uint32_t handle = 0xABCD;
		CHECK(ce_register_buffer(e, handle, &INFO) == CE_OK);
		CHECK(ce_buffer_state(e, handle) == CE_BUFFER_WRITABLE);
		CHECK(ce_register_buffer(e, handle, &INFO) == CE_ERR_DUPLICATE_BUFFER);
		CHECK(ce_register_buffer(e, 5, NULL) == CE_ERR_INVALID_ARGUMENT);
		CHECK(ce_unregister_buffer(e, handle) == CE_OK);
		CHECK(ce_buffer_state(e, handle) == CE_BUFFER_UNKNOWN);
	}
	puts("SOW3 opaque-handles: covered by ce_register_buffer; uint32_t id, no fd or address in ce_buffer_info");
	puts("SOW3 buffer-import: not exposed; no fd or dma-buf import call, only ce_register_buffer of a caller id");
	puts("SOW3 buffer-registration: covered by ce_register_buffer, ce_unregister_buffer");
	puts("SOW3 immutable-metadata: covered by ce_buffer_info; set once at ce_register_buffer, no setter");

	/* Bounded memory: compile-time maxima and caller-provided storage. */
	CHECK(CE_MAX_OUTPUTS == 4 && CE_MAX_PLANES == 16 && CE_MAX_LAYERS == 16);
	CHECK(CE_MAX_BUFFERS == 64 && CE_ENGINE_SIZE > 0);
	CHECK(ce_engine_init(storage, 16, &OPS, &d) == NULL);
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		for (uint32_t b = 1; b <= CE_MAX_BUFFERS; b++) {
			CHECK(ce_register_buffer(e, b, &INFO) == CE_OK);
		}
		ce_status full = ce_register_buffer(e, CE_MAX_BUFFERS + 1, &INFO);
		CHECK(full == CE_ERR_BUFFER_TABLE_FULL || full == CE_ERR_TOO_MANY_BUFFERS);
		ce_layer ls[CE_MAX_LAYERS + 1];
		for (int i = 0; i < CE_MAX_LAYERS + 1; i++) {
			ls[i] = layer(1, i);
		}
		ce_frame f = { ls, CE_MAX_LAYERS + 1, OUT };
		CHECK(ce_present(e, &f, NULL, &info) == CE_ERR_TOO_MANY_LAYERS);
	}
	puts("SOW3 max-buffers: covered by CE_MAX_BUFFERS, ce_register_buffer");
	puts("SOW3 max-layers: covered by CE_MAX_LAYERS, ce_present");
	{
		/* The last output the table holds is usable. */
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		d.outputs = CE_MAX_OUTPUTS;
		d.pending_event = CE_BACKEND_CAPABILITIES_CHANGED;
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_CAPABILITIES_CHANGED);
		CHECK(ready(e, 1) == 0);
		ce_layer l = layer(1, 0);
		ce_frame f = { &l, 1, OUT + CE_MAX_OUTPUTS - 1 };
		CHECK(ce_present(e, &f, NULL, &info) == CE_OK);
	}
	puts("SOW3 max-outputs: covered by CE_MAX_OUTPUTS, ce_capabilities.outputs");
	puts("SOW3 max-planes: covered by CE_MAX_PLANES, ce_capabilities.planes");
	puts("SOW3 engine-storage: covered by CE_ENGINE_SIZE, CE_ENGINE_ALIGN, ce_engine_init");
	{
		/* In flight: one submission per output unless the backend may replace. */
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		CHECK(ready(e, 2) == 0);
		ce_layer l = layer(1, 0);
		ce_frame f = { &l, 1, OUT };
		CHECK(ce_present(e, &f, &s1, &info) == CE_OK);
		l = layer(2, 0);
		CHECK(ce_present(e, &f, &s2, &info) == CE_ERR_BUSY);
		CHECK(ce_buffer_state(e, 2) == CE_BUFFER_READY);
	}
	puts("SOW3 max-in-flight: covered by CE_ERR_BUSY, ce_present; one per output, no constant or query");

	/* Input readiness: an explicit flag, no fence. */
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		CHECK(ce_register_buffer(e, 1, &INFO) == CE_OK);
		ce_layer l = layer(1, 0);
		ce_frame f = { &l, 1, OUT };
		CHECK(ce_present(e, &f, NULL, &info) == CE_ERR_BUFFER_NOT_READY);
		CHECK(info.buffer == 1 && d.commits == 0);
		CHECK(ce_finish_write(e, 1) == CE_OK);
		CHECK(ce_present(e, &f, NULL, &info) == CE_OK);
	}
	puts("SOW3 input-readiness: covered by ce_finish_write, CE_ERR_BUFFER_NOT_READY; no fence or fd wait");

	/* Timeout: a latch timeout is reported; there is no per-call timeout. */
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		CHECK(ready(e, 1) == 0);
		ce_layer l = layer(1, 0);
		ce_frame f = { &l, 1, OUT };
		CHECK(ce_set_latch_timeout(e, 10) == CE_OK);
		CHECK(ce_advance_time(e, 100) == CE_OK);
		CHECK(ce_present(e, &f, &s1, &info) == CE_OK);
		CHECK(ce_advance_time(e, 120) == CE_OK);
		CHECK(ce_poll_event(e, &ev) == 1);
		CHECK(ev.kind == CE_EVENT_LATCH_TIMEOUT && ev.submission == s1);
		CHECK(ce_poll_event(e, &ev) == 0);
	}
	puts("SOW3 timeout: covered by ce_set_latch_timeout, ce_advance_time, CE_EVENT_LATCH_TIMEOUT; latch only");
	puts("SOW3 cancellation: not exposed; no call withdraws a submitted frame, only replace_pending drops one");

	/* Event ordering: events come in the order they happened. */
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		d.replace = 1;
		d.pending_event = CE_BACKEND_CAPABILITIES_CHANGED; /* re-probe: replace is now on */
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_CAPABILITIES_CHANGED);
		CHECK(ready(e, 2) == 0);
		ce_layer l = layer(1, 0);
		ce_frame f = { &l, 1, OUT };
		CHECK(ce_present(e, &f, &s1, &info) == CE_OK);
		l = layer(2, 0);
		CHECK(ce_present(e, &f, &s2, &info) == CE_OK);
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_DROPPED && ev.submission == s1);
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_RELEASED && ev.buffer == 1);
		CHECK(ce_poll_event(e, &ev) == 0);
		d.latch = true;
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_PRESENTED && ev.submission == s2);
		CHECK(ce_poll_event(e, &ev) == 0);
		CHECK(ce_buffer_state(e, 1) == CE_BUFFER_READY); /* released: complete and idle */
		l = layer(1, 0);
		CHECK(ce_present(e, &f, &s3, &info) == CE_OK);
		d.latch = true;
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_PRESENTED && ev.submission == s3);
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_RELEASED && ev.buffer == 2);
		CHECK(ce_poll_event(e, &ev) == 0);
	}
	puts("SOW3 event-ordering: covered by ce_poll_event; DROPPED before RELEASED, PRESENTED before RELEASED");

	/* Device loss: a commit reports it, a backend event surfaces it. */
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		CHECK(ready(e, 1) == 0);
		ce_layer l = layer(1, 0);
		ce_frame f = { &l, 1, OUT };
		d.commit_result = CE_ERR_DEVICE_LOST;
		CHECK(ce_present(e, &f, NULL, &info) == CE_ERR_DEVICE_LOST);
		CHECK(ce_buffer_state(e, 1) == CE_BUFFER_READY);
		d.commit_result = CE_OK;
		d.pending_event = CE_BACKEND_DEVICE_LOST;
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_DEVICE_LOST);
		CHECK(ce_poll_event(e, &ev) == 0);
	}
	puts("SOW3 device-loss: covered by CE_ERR_DEVICE_LOST, CE_BACKEND_DEVICE_LOST, CE_EVENT_DEVICE_LOST");

	/* Reconfiguration and the validated state: the engine plans against the
	 * capabilities it last read, and reads them again on the backend's word. */
	{
		ce_engine *e = fresh(&d, 2);
		CHECK(e != NULL);
		CHECK(ready(e, 2) == 0);
		ce_layer ls[2] = { layer(1, 0), layer(2, 1) };
		ce_frame f = { ls, 2, OUT };
		d.planes = 1; /* the second plane goes away; the engine does not know yet */
		CHECK(ce_present(e, &f, &s1, &info) == CE_OK);
		d.latch = true;
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_PRESENTED);
		CHECK(ce_poll_event(e, &ev) == 0);
		d.pending_event = CE_BACKEND_CAPABILITIES_CHANGED;
		CHECK(ce_poll_event(e, &ev) == 1 && ev.kind == CE_EVENT_CAPABILITIES_CHANGED);
		CHECK(ce_present(e, &f, NULL, &info) == CE_ERR_NO_PLANE);
		CHECK(info.layer == 1);
	}
	puts("SOW3 reconfiguration: covered by CE_BACKEND_CAPABILITIES_CHANGED, CE_EVENT_CAPABILITIES_CHANGED; no call to force a re-probe");
	puts("SOW3 plan-binding: not exposed; ce_present validates and commits in one call, no plan handle or stale-plan status");

	return 0;
}
