/*
 * Blending through the C interface: a display with one plane, a C backend
 * that blends into its buffers, and a client that shows two and three layers.
 *
 * Host only, with a model of a display. This is software composition; the
 * program says nothing about any display hardware.
 *
 * Exit status 0 means every check passed.
 */
#include "composition_engine.h"

#include <stddef.h>
#include <stdio.h>
#include <string.h>

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); \
			return 1; \
		} \
	} while (0)

/* The layout tests/abi_blend.rs of composition-ffi writes out. */
_Static_assert(sizeof(ce_blend_op) == 40, "ce_blend_op");
_Static_assert(offsetof(ce_blend_op, source_rect) == 4, "source_rect");
_Static_assert(offsetof(ce_blend_op, target_rect) == 20, "target_rect");
_Static_assert(offsetof(ce_blend_op, alpha) == 36, "alpha");
_Static_assert(offsetof(ce_blend_op, blend) == 38, "blend");
_Static_assert(sizeof(ce_blend_ops) == 2 * sizeof(void *), "ce_blend_ops");
_Static_assert(sizeof(ce_composition) == 8, "ce_composition");

enum { OUT = 3, PLANE = 21, WIDTH = 8, HEIGHT = 4, BUFFERS = 5 };
enum { APP = 1, SAFETY = 2, CURSOR = 3, PRIVATE = 4 };

#define BLACK 0xFF000000u
#define RED 0xFFFF0000u
#define GREEN 0xFF00FF00u

struct model {
	uint32_t pixels[BUFFERS][HEIGHT][WIDTH];
	uint32_t shadow;
	uint32_t screen;
	uint64_t pending; /* 0: none */
	uint64_t latched; /* to be reported; 0: none */
	int blends;
	ce_status fail_commit;
	ce_status fail_blend;
	bool can_blend;
};

static void capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = WIDTH, .height = HEIGHT,
					    .refresh_mhz = 60000 };
	out->plane_count = 1;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE, .kind = CE_PLANE_PRIMARY, .outputs = 1, .format_count = 1,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
}

static ce_status check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
		       size_t count)
{
	(void)ctx;
	(void)frame;
	(void)assignments;
	return count <= 1 ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status commit(void *ctx, uint64_t submission, const ce_frame *frame,
			const ce_assignment *assignments, size_t count)
{
	struct model *m = ctx;
	if (m->fail_commit != CE_OK) {
		return m->fail_commit;
	}
	m->shadow = count > 0 ? frame->layers[assignments[0].layer].buffer : 0;
	m->pending = submission;
	return CE_OK;
}

static bool poll_event(void *ctx, ce_backend_event *out)
{
	struct model *m = ctx;
	if (m->latched == 0) {
		return false;
	}
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUT;
	out->submission = m->latched;
	m->latched = 0;
	return true;
}

static void vsync(struct model *m)
{
	m->screen = m->shadow;
	m->latched = m->pending;
	m->pending = 0;
}

static bool can_blend(void *ctx, uint32_t target, const ce_blend_op *op)
{
	const struct model *m = ctx;
	return m->can_blend && target < BUFFERS && op->source < BUFFERS;
}

/* Copies opaque pixels and skips the others: enough to see where it wrote. */
static ce_status blend(void *ctx, uint32_t target, const ce_blend_op *op, uint32_t *pixels)
{
	struct model *m = ctx;
	if (m->fail_blend != CE_OK) {
		return m->fail_blend;
	}
	if (op->blend != CE_BLEND_PREMULTIPLIED || op->alpha != CE_ALPHA_OPAQUE) {
		return CE_ERR_INVALID_ARGUMENT;
	}
	m->blends++;
	for (uint32_t y = 0; y < op->source_rect.height; y++) {
		for (uint32_t x = 0; x < op->source_rect.width; x++) {
			uint32_t pixel = m->pixels[op->source][(uint32_t)op->source_rect.y + y]
						  [(uint32_t)op->source_rect.x + x];
			if (pixel >> 24 == 0xFF) {
				m->pixels[target][(uint32_t)op->target_rect.y + y]
					 [(uint32_t)op->target_rect.x + x] = pixel;
				++*pixels;
			}
		}
	}
	return CE_OK;
}

static const ce_backend_ops ops = { capabilities, check, commit, poll_event };
static const ce_blend_ops blend_ops = { can_blend, blend };

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static struct model model;

static void fill(uint32_t buffer, uint32_t colour)
{
	for (int y = 0; y < HEIGHT; y++) {
		for (int x = 0; x < WIDTH; x++) {
			model.pixels[buffer][y][x] = colour;
		}
	}
}

static ce_engine *start(void)
{
	static const ce_buffer_info xrgb = { CE_MODIFIER_LINEAR, WIDTH, HEIGHT,
					     CE_FORMAT_XRGB8888 };
	static const ce_buffer_info argb = { CE_MODIFIER_LINEAR, WIDTH, HEIGHT,
					     CE_FORMAT_ARGB8888 };
	memset(&model, 0, sizeof(model));
	model.can_blend = true;
	fill(APP, BLACK);
	fill(PRIVATE, BLACK);
	fill(SAFETY, RED);
	fill(CURSOR, GREEN);
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, &model);
	if (engine == NULL || CE_SET_BLEND_OPS(engine, &blend_ops) != CE_OK ||
	    ce_register_engine_writable(engine, APP, &xrgb) != CE_OK ||
	    ce_register_buffer(engine, PRIVATE, &xrgb) != CE_OK ||
	    ce_register_buffer(engine, SAFETY, &argb) != CE_OK ||
	    ce_register_buffer(engine, CURSOR, &argb) != CE_OK) {
		return NULL;
	}
	for (uint32_t buffer = APP; buffer <= PRIVATE; buffer++) {
		if (ce_finish_write(engine, buffer) != CE_OK) {
			return NULL;
		}
	}
	return engine;
}

static ce_layer base(uint32_t buffer)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, WIDTH, HEIGHT },
		.destination = { 0, 0, WIDTH, HEIGHT },
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
	};
}

static ce_layer small(uint32_t buffer, int32_t x, int32_t z_order)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, 2, 1 },
		.destination = { x, 1, 2, 1 },
		.z_order = z_order,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_PREMULTIPLIED,
	};
}

static int test_two_layers_are_blended(void)
{
	ce_engine *engine = start();
	ce_event event;
	ce_error_info info;
	ce_composition composition;
	uint64_t submission = 0;
	/* The second small layer hangs over the right edge. */
	ce_layer layers[] = { base(APP), small(SAFETY, 1, 1), small(CURSOR, 7, 2) };
	ce_frame frame = { .layers = layers, .layer_count = 3, .output = OUT };

	CHECK(engine != NULL);
	/* Nothing is blended unless the client says so. */
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_ERR_NO_PLANE);
	CHECK(model.blends == 0);

	CHECK(ce_present_blending(engine, &frame, 0x6, &composition, &submission, &info) ==
	      CE_OK);
	CHECK(info.status == CE_OK);
	CHECK(composition.target == 0 && composition.layers == 0x6);
	CHECK(model.blends == 2);
	for (int x = 0; x < WIDTH; x++) {
		uint32_t want = x == 1 || x == 2 ? RED : x == 7 ? GREEN : BLACK;
		CHECK(model.pixels[APP][1][x] == want);
		CHECK(model.pixels[APP][0][x] == BLACK);
	}

	/* The sources are free at once, the target with a later frame. */
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == SAFETY);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == CURSOR);
	CHECK(ce_poll_event(engine, &event) == 0);
	CHECK(ce_buffer_state(engine, APP) == CE_BUFFER_SUBMITTED);
	vsync(&model);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED && event.submission == submission);
	CHECK(model.screen == APP);

	/* APP still holds the two layers. */
	frame.layer_count = 1;
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_ERR_ALREADY_BLENDED);
	CHECK(info.buffer == APP);

	/* With enough planes for the frame there is no composition. */
	layers[0] = base(PRIVATE);
	CHECK(ce_present_blending(engine, &frame, 0xFFFFFFFFu, &composition, NULL, NULL) ==
	      CE_OK);
	CHECK(composition.layers == 0);
	return 0;
}

static int test_refusals(void)
{
	ce_engine *engine = start();
	ce_error_info info;
	ce_composition composition = { 77, 77 };
	ce_layer layers[] = { base(APP), small(SAFETY, 1, 1) };
	ce_frame frame = { .layers = layers, .layer_count = 2, .output = OUT };

	CHECK(engine != NULL);
	CHECK(ce_present_blending(engine, &frame, 0x1, &composition, NULL, &info) ==
	      CE_ERR_NO_COMPOSITION);
	CHECK(info.layer == 1 && info.reasons == CE_COMPOSE_BLOCKER_NOT_ALLOWED);
	layers[0] = base(PRIVATE);
	CHECK(ce_present_blending(engine, &frame, 0x2, &composition, NULL, &info) ==
	      CE_ERR_NO_COMPOSITION);
	CHECK(info.layer == 0 && info.reasons == CE_COMPOSE_BLOCKER_TARGET_NOT_WRITABLE);
	layers[0] = base(APP);
	model.can_blend = false;
	CHECK(ce_present_blending(engine, &frame, 0x2, &composition, NULL, &info) ==
	      CE_ERR_NO_COMPOSITION);
	CHECK(info.layer == 1 && info.reasons == CE_COMPOSE_BLOCKER_BACKEND);
	model.can_blend = true;
	CHECK(CE_SET_BLEND_OPS(engine, NULL) == CE_OK);
	CHECK(ce_present_blending(engine, &frame, 0x2, &composition, NULL, &info) ==
	      CE_ERR_NO_COMPOSITION);
	CHECK(info.reasons == CE_COMPOSE_BLOCKER_BACKEND);
	CHECK(composition.target == 77 && composition.layers == 77);
	CHECK(model.blends == 0);
	return 0;
}

static int test_failures(void)
{
	ce_engine *engine = start();
	ce_event event;
	ce_error_info info;
	ce_layer layers[] = { base(APP), small(SAFETY, 1, 1) };
	ce_frame frame = { .layers = layers, .layer_count = 2, .output = OUT };

	CHECK(engine != NULL);
	/* A commit that fails after the blend: retried without a second one. */
	model.fail_commit = CE_ERR_BACKEND_BUSY;
	CHECK(ce_present_blending(engine, &frame, 0x2, NULL, NULL, &info) ==
	      CE_ERR_BACKEND_BUSY);
	CHECK(ce_poll_event(engine, &event) == 0);
	model.fail_commit = CE_OK;
	CHECK(ce_present_blending(engine, &frame, 0x2, NULL, NULL, &info) == CE_OK);
	CHECK(model.blends == 1);

	/* A blend that fails: the target has to be drawn again. */
	engine = start();
	CHECK(engine != NULL);
	model.fail_blend = -1234;
	CHECK(ce_present_blending(engine, &frame, 0x2, NULL, NULL, &info) == CE_ERR_BLEND);
	CHECK(info.platform == -1234);
	CHECK(model.pending == 0);
	model.fail_blend = CE_OK;
	CHECK(ce_present_blending(engine, &frame, 0x2, NULL, NULL, &info) ==
	      CE_ERR_ALREADY_BLENDED);
	CHECK(ce_begin_write(engine, APP) == CE_OK);
	CHECK(ce_finish_write(engine, APP) == CE_OK);
	CHECK(ce_present_blending(engine, &frame, 0x2, NULL, NULL, &info) == CE_OK);
	return 0;
}

static int test_arguments(void)
{
	ce_engine *engine = start();
	ce_layer layer = base(APP);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };
	const ce_buffer_info info = { CE_MODIFIER_LINEAR, WIDTH, HEIGHT, CE_FORMAT_XRGB8888 };
	ce_blend_ops partial = blend_ops;

	CHECK(engine != NULL);
	CHECK(CE_SET_BLEND_OPS(NULL, &blend_ops) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_set_blend_ops(engine, &blend_ops, sizeof(blend_ops) - 1) ==
	      CE_ERR_INVALID_ARGUMENT);
	partial.can_blend = NULL;
	CHECK(CE_SET_BLEND_OPS(engine, &partial) == CE_ERR_INVALID_ARGUMENT);
	partial = blend_ops;
	partial.blend = NULL;
	CHECK(CE_SET_BLEND_OPS(engine, &partial) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_register_engine_writable(NULL, 50, &info) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_register_engine_writable(engine, 50, NULL) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_register_engine_writable(engine, APP, &info) == CE_ERR_DUPLICATE_BUFFER);
	CHECK(ce_present_blending(NULL, &frame, 0, NULL, NULL, NULL) == CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_present_blending(engine, NULL, 0, NULL, NULL, NULL) == CE_ERR_INVALID_ARGUMENT);
	return 0;
}

int main(void)
{
	if (!CE_ABI_CHECK()) {
		fprintf(stderr, "header and library disagree\n");
		return 1;
	}
	return test_two_layers_are_blended() || test_refusals() || test_failures() ||
	       test_arguments();
}
