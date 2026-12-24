/*
 * Pre-composition through the C interface: a C caller with a blender in plain
 * C over static uint32_t arrays, on a display model with one plane.
 *
 * The base buffer is registered engine-writable; a two-layer frame fits the
 * one plane only if the overlay is blended into the base, which the compose
 * mask allows. The blended picture is compared with the same picture drawn
 * flat, and a second frame blending into the same destination without a
 * redraw is refused with CE_ERR_ALREADY_BLENDED.
 *
 * Host only. Nothing here talks to a device or says how a mapped DMA-BUF
 * behaves.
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
enum { BUF_D = 1, BUF_U = 2 };
enum { W = 64, H = 48, UW = 8, UH = 6 };

/* Premultiplied ARGB8888: the base's background and the overlay's colour. */
#define BACKGROUND 0xFF204060u
#define OVERLAY 0x80800000u

static uint32_t base_pixels[W * H];
static uint32_t over_pixels[UW * UH];
static uint32_t flat_pixels[W * H];

/* ---- the display model: one plane, shadow registers, a latch ------------ */

struct fake_dc {
	bool pending;
	uint64_t pending_submission;
	bool latched_event;
	uint64_t latched_submission;
	int commits;
	/* What the blender saw, in order of the calls. */
	int blender_calls;
	int commits_at_blend; /* commits made when the blender ran */
	size_t last_op_count;
	ce_blend_op last_op;
	uint32_t last_dst;
	int64_t forced; /* returned by the blender if not 0 */
};

static void fake_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = W, .height = H,
					    .refresh_mhz = 60000 };
	out->plane_count = 1;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 2, .zpos_min = 0,
		.blend_modes = (1u << CE_BLEND_OPAQUE) | (1u << CE_BLEND_PREMULTIPLIED),
		.transforms = 1u << CE_TRANSFORM_NORMAL,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->planes[0].formats[1] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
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
	(void)frame;
	(void)assignments;
	(void)count;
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

static void fake_vsync(struct fake_dc *dc)
{
	if (dc->pending) {
		dc->pending = false;
		dc->latched_event = true;
		dc->latched_submission = dc->pending_submission;
	}
}

static const ce_backend_ops backend = {
	.capabilities = fake_capabilities,
	.check = fake_check,
	.commit = fake_commit,
	.poll_event = fake_poll_event,
};

/* ---- the blender, in plain C ---------------------------------------------- */

/* Premultiplied source over destination, rounded to nearest, per channel. */
static uint32_t blend_over(uint32_t src, uint32_t dst, uint16_t alpha)
{
	uint32_t s[4], d[4], out = 0;
	for (int i = 0; i < 4; i++) {
		unsigned shift = 24u - 8u * (unsigned)i;
		s[i] = (((src >> shift) & 0xFFu) * alpha + 0x7FFFu) / 0xFFFFu;
		d[i] = (dst >> shift) & 0xFFu;
	}
	for (int i = 0; i < 4; i++) {
		unsigned shift = 24u - 8u * (unsigned)i;
		uint32_t c = s[i] + (d[i] * (255u - s[0]) + 127u) / 255u;
		out |= (c > 255u ? 255u : c) << shift;
	}
	return out;
}

static int64_t c_blend(void *user, uint32_t dst, const ce_blend_op *ops, size_t op_count)
{
	struct fake_dc *dc = user;
	int64_t written = 0;

	dc->blender_calls++;
	dc->commits_at_blend = dc->commits;
	dc->last_op_count = op_count;
	dc->last_dst = dst;
	if (op_count > 0) {
		dc->last_op = ops[0];
	}
	if (dc->forced != 0) {
		return dc->forced;
	}
	if (dst != BUF_D) {
		return CE_ERR_BLEND_UNKNOWN_BUFFER;
	}
	for (size_t i = 0; i < op_count; i++) {
		const ce_blend_op *op = &ops[i];
		if (op->src != BUF_U) {
			return CE_ERR_BLEND_UNKNOWN_BUFFER;
		}
		if (op->src_rect.x < 0 || op->src_rect.y < 0 || op->dst_rect.x < 0 ||
		    op->dst_rect.y < 0 || op->src_rect.width != op->dst_rect.width ||
		    op->src_rect.height != op->dst_rect.height ||
		    (uint32_t)op->src_rect.x + op->src_rect.width > UW ||
		    (uint32_t)op->src_rect.y + op->src_rect.height > UH ||
		    (uint32_t)op->dst_rect.x + op->dst_rect.width > W ||
		    (uint32_t)op->dst_rect.y + op->dst_rect.height > H) {
			return -1000;
		}
		for (uint32_t row = 0; row < op->src_rect.height; row++) {
			for (uint32_t col = 0; col < op->src_rect.width; col++) {
				uint32_t s = over_pixels[((uint32_t)op->src_rect.y + row) * UW +
							 (uint32_t)op->src_rect.x + col];
				uint32_t *d = &base_pixels[((uint32_t)op->dst_rect.y + row) * W +
							   (uint32_t)op->dst_rect.x + col];
				*d = op->blend == CE_BLEND_OPAQUE ? (s | 0xFF000000u)
								  : blend_over(s, *d, op->alpha);
				written++;
			}
		}
	}
	return written;
}

/* ---- the flat render: the picture drawn pixel by pixel, not by rectangles -- */

static void render_flat(int ox, int oy)
{
	for (int y = 0; y < H; y++) {
		for (int x = 0; x < W; x++) {
			uint32_t px = BACKGROUND;
			if (x >= ox && x < ox + UW && y >= oy && y < oy + UH) {
				px = blend_over(OVERLAY, BACKGROUND, CE_ALPHA_OPAQUE);
			}
			flat_pixels[y * W + x] = px;
		}
	}
}

static void draw_base(void)
{
	for (size_t i = 0; i < W * H; i++) {
		base_pixels[i] = BACKGROUND;
	}
}

static size_t differing_pixels(void)
{
	size_t n = 0;
	for (size_t i = 0; i < W * H; i++) {
		n += base_pixels[i] != flat_pixels[i];
	}
	return n;
}

/* ---- the frame ------------------------------------------------------------ */

static void make_scene(ce_layer layers[2], int x, int y)
{
	layers[0] = (ce_layer){
		.buffer = BUF_D, .source = { 0, 0, W, H }, .destination = { 0, 0, W, H },
		.z_order = 0, .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
	layers[1] = (ce_layer){
		.buffer = BUF_U, .source = { 0, 0, UW, UH }, .destination = { x, y, UW, UH },
		.z_order = 1, .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_PREMULTIPLIED,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static int count_events(ce_engine *engine, uint8_t kind, uint32_t buffer, int *total)
{
	ce_event event;
	int matching = 0;
	*total = 0;
	while (ce_poll_event(engine, &event) == 1) {
		(*total)++;
		if (event.kind == kind && (kind != CE_EVENT_RELEASED || event.buffer == buffer)) {
			matching++;
		}
	}
	return matching;
}

/*
 * The producer starts over: a blank frame takes both buffers off the display,
 * then it redraws the base whole and the overlay, as the design requires.
 */
static int redraw_all(ce_engine *engine, struct fake_dc *dc)
{
	const ce_frame blank = { .layers = NULL, .layer_count = 0, .output = OUT };
	int total;

	CHECK(ce_present(engine, &blank, NULL, NULL) == CE_OK);
	fake_vsync(dc);
	(void)count_events(engine, CE_EVENT_PRESENTED, 0, &total);
	CHECK(ce_buffer_state(engine, BUF_D) == CE_BUFFER_READY);
	CHECK(ce_begin_write(engine, BUF_D) == CE_OK);
	draw_base();
	CHECK(ce_finish_write(engine, BUF_D) == CE_OK);
	CHECK(ce_begin_write(engine, BUF_U) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_U) == CE_OK);
	return 0;
}

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

int main(void)
{
	/* The header and the library must agree before anything else. */
	CHECK(CE_ABI_CHECK());
	CHECK(CE_ABI_CHECK_PRECOMPOSE());

	struct fake_dc dc;
	memset(&dc, 0, sizeof(dc));
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &backend, &dc);
	CHECK(engine != NULL);

	const ce_buffer_info info_d = { .modifier = CE_MODIFIER_LINEAR, .width = W, .height = H,
					.format = CE_FORMAT_XRGB8888 };
	const ce_buffer_info info_u = { .modifier = CE_MODIFIER_LINEAR, .width = UW, .height = UH,
					.format = CE_FORMAT_ARGB8888 };
	CHECK(ce_register_buffer_flags(engine, BUF_D, &info_d, CE_BUFFER_FLAG_ENGINE_WRITABLE) ==
	      CE_OK);
	CHECK(ce_register_buffer(engine, BUF_U, &info_u) == CE_OK);
	CHECK(ce_register_buffer_flags(engine, 9, &info_u, 1u << 7) == CE_ERR_INVALID_ARGUMENT);

	draw_base();
	for (size_t i = 0; i < UW * UH; i++) {
		over_pixels[i] = OVERLAY;
	}
	CHECK(ce_finish_write(engine, BUF_D) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_U) == CE_OK);

	ce_layer layers[2];
	make_scene(layers, 10, 20);
	const ce_frame frame = { .layers = layers, .layer_count = 2, .output = OUT };
	ce_error_info err;
	ce_composition comp;
	uint64_t submission = 0;

	/* Without a mask the frame does not fit one plane. */
	memset(&err, 0, sizeof(err));
	CHECK(ce_validate_mask(engine, &frame, 0, &comp, &err) == CE_ERR_NO_PLANE);
	CHECK(err.layer == 1);

	/* With the overlay in the mask it fits, and says what it would blend. */
	memset(&comp, 0xAA, sizeof(comp));
	memset(&err, 0, sizeof(err));
	CHECK(ce_validate_mask(engine, &frame, 1u << 1, &comp, &err) == CE_OK);
	CHECK(comp.has_composition == 1);
	CHECK(comp.destination_layer == 0);
	CHECK(comp.source_count == 1);
	CHECK(comp.blended == (1u << 1));
	CHECK(comp.sources[0].layer == 1);
	CHECK(comp.sources[0].source.width == UW && comp.sources[0].source.height == UH);
	CHECK(comp.sources[0].destination.x == 10 && comp.sources[0].destination.y == 20);
	CHECK(comp.sources[0].destination.width == UW && comp.sources[0].destination.height == UH);
	/* Planning writes nothing. */
	CHECK(dc.blender_calls == 0 && dc.commits == 0);
	CHECK(base_pixels[20 * W + 10] == BACKGROUND);

	/* A composition without a blender fails before anything is written. */
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &frame, 1u << 1, &submission, &comp, &err) ==
	      CE_ERR_NO_BLENDER);
	CHECK(dc.commits == 0 && base_pixels[20 * W + 10] == BACKGROUND);

	/* A blender table of the wrong size, or without blend, is refused. */
	const ce_blender table = { .user = &dc, .blend = c_blend };
	const ce_blender no_blend = { .user = &dc, .blend = NULL };
	CHECK(ce_set_blender(engine, &table, sizeof(table) - 1) == CE_ERR_INVALID_ARGUMENT);
	CHECK(CE_SET_BLENDER(engine, &no_blend) == CE_ERR_INVALID_ARGUMENT);
	CHECK(CE_SET_BLENDER(engine, &table) == CE_OK);

	/* Commit through the blender. */
	memset(&err, 0, sizeof(err));
	memset(&comp, 0xAA, sizeof(comp));
	CHECK(ce_present_mask(engine, &frame, 1u << 1, &submission, &comp, &err) == CE_OK);
	CHECK(comp.has_composition == 1 && comp.blended == (1u << 1));
	CHECK(dc.blender_calls == 1);
	CHECK(dc.commits_at_blend == 0); /* blended before the backend committed */
	CHECK(dc.commits == 1);
	CHECK(dc.last_dst == BUF_D && dc.last_op_count == 1);
	CHECK(dc.last_op.src == BUF_U);
	CHECK(dc.last_op.dst_rect.x == 10 && dc.last_op.dst_rect.y == 20);
	CHECK(dc.last_op.src_rect.width == UW && dc.last_op.src_rect.height == UH);
	CHECK(dc.last_op.blend == CE_BLEND_PREMULTIPLIED && dc.last_op.alpha == CE_ALPHA_OPAQUE);

	/* The pixels equal the same picture drawn flat, and are not the base. */
	render_flat(10, 20);
	CHECK(flat_pixels[20 * W + 10] != BACKGROUND);
	CHECK(differing_pixels() == 0);

	/* The overlay's buffer was released when the blend returned, before the latch. */
	CHECK(ce_buffer_state(engine, BUF_U) == CE_BUFFER_READY);
	CHECK(ce_buffer_state(engine, BUF_D) == CE_BUFFER_SUBMITTED);
	int total = 0;
	CHECK(count_events(engine, CE_EVENT_RELEASED, BUF_U, &total) == 1);
	CHECK(total == 1); /* no PRESENTED yet */

	/* The latch arrives: D is on screen, and still counts as blended. */
	fake_vsync(&dc);
	CHECK(count_events(engine, CE_EVENT_PRESENTED, 0, &total) == 1);
	CHECK(ce_buffer_state(engine, BUF_D) == CE_BUFFER_SCANNING);
	CHECK(differing_pixels() == 0);

	/* A second plan into D without a redraw (the overlay moved) is refused. */
	ce_layer moved[2];
	make_scene(moved, 30, 5);
	const ce_frame moved_frame = { .layers = moved, .layer_count = 2, .output = OUT };
	uint32_t before[W * H];
	memcpy(before, base_pixels, sizeof(before));
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &moved_frame, 1u << 1, &submission, &comp, &err) ==
	      CE_ERR_ALREADY_BLENDED);
	CHECK(err.status == CE_ERR_ALREADY_BLENDED);
	CHECK(err.buffer == BUF_D);
	CHECK(dc.blender_calls == 1 && dc.commits == 1);
	CHECK(memcmp(before, base_pixels, sizeof(before)) == 0);

	/* The producer redraws D whole and the overlay moves: the next frame blends. */
	CHECK(redraw_all(engine, &dc) == 0);
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &moved_frame, 1u << 1, &submission, NULL, &err) == CE_OK);
	CHECK(dc.blender_calls == 2 && dc.commits == 3);
	render_flat(30, 5);
	CHECK(differing_pixels() == 0);
	fake_vsync(&dc);
	CHECK(count_events(engine, CE_EVENT_PRESENTED, 0, &total) == 1);

	/* A blender failure is reported with its code, and nothing is committed. */
	CHECK(redraw_all(engine, &dc) == 0);
	dc.forced = CE_ERR_BLEND_UNSUPPORTED;
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &frame, 1u << 1, &submission, &comp, &err) ==
	      CE_ERR_BLEND_UNSUPPORTED);
	CHECK(dc.blender_calls == 3 && dc.commits == 4);
	/* A failed blend counts as blended until the producer redraws. */
	dc.forced = 0;
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &moved_frame, 1u << 1, &submission, &comp, &err) ==
	      CE_ERR_ALREADY_BLENDED);
	CHECK(err.buffer == BUF_D);
	CHECK(redraw_all(engine, &dc) == 0);
	dc.forced = -77;
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &frame, 1u << 1, &submission, &comp, &err) ==
	      CE_ERR_BLEND_PLATFORM);
	CHECK(err.platform == -77);
	CHECK(dc.blender_calls == 4 && dc.commits == 5);

	/* Removing the blender: a composition fails again. */
	CHECK(ce_set_blender(engine, NULL, 0) == CE_OK);
	CHECK(redraw_all(engine, &dc) == 0);
	memset(&err, 0, sizeof(err));
	CHECK(ce_present_mask(engine, &frame, 1u << 1, &submission, &comp, &err) ==
	      CE_ERR_NO_BLENDER);
	CHECK(dc.blender_calls == 4);

	return 0;
}
