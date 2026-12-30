/*
 * Second check of the engine on a Cortex-M7 build, through the public C API of
 * crates/composition-ffi/include/composition_engine.h with a backend that has
 * no hardware: what ../mps2_an500_engine_check leaves out. Functional evidence
 * only, no timing.
 *
 * Every buffer has a copy that says what it must hold. The copies are changed
 * here, by the blend's definition and without the library, and every word of
 * every buffer is compared with them. The expected status codes, events and
 * states are those of the header and of docs/precomposition-q10-multi.md and
 * docs/precomposition-q10-stopped-producer.md; README.md lists them.
 *
 * Output (printk, console UART):
 *   ENGINE-CHECK2 v1 ...   one header line
 *   CHECK name=<name> result=<ok|fail> [why=<text> got=<n> want=<n>]
 *   ENGINE-CHECK2-INFO main_stack_size=<bytes> main_stack_unused=<bytes>
 *   ENGINE-CHECK2-DONE status=<ok|fail> checks=<n> failed=<n>
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "composition_engine.h"

#define OUTPUT_ID 1u
#define PLANE_ID(i) (10u + (i))
#define MAX_PLANES_USED 2u

/* ---- results -------------------------------------------------------------- */

static unsigned int checks;
static unsigned int failed;
static int64_t why_got, why_want;

/* A check function returns NULL, or what went wrong. */
#define REQUIRE_EQ(got, want, text)                                                                \
	do {                                                                                       \
		int64_t got_ = (int64_t)(got), want_ = (int64_t)(want);                            \
                                                                                                   \
		if (got_ != want_) {                                                               \
			why_got = got_;                                                            \
			why_want = want_;                                                          \
			return text;                                                               \
		}                                                                                  \
	} while (0)
#define REQUIRE(cond, text) REQUIRE_EQ((cond) ? 1 : 0, 1, text)
#define PROPAGATE(call)                                                                            \
	do {                                                                                       \
		const char *why_ = (call);                                                         \
                                                                                                   \
		if (why_ != NULL) {                                                                \
			return why_;                                                               \
		}                                                                                  \
	} while (0)

static void report(const char *scene, const char *what, const char *why)
{
	checks++;
	if (why == NULL) {
		printk("CHECK name=%s-%s result=ok\n", scene, what);
		return;
	}
	failed++;
	printk("CHECK name=%s-%s result=fail why=%s got=%lld want=%lld\n", scene, what, why,
	       (long long)why_got, (long long)why_want);
}

static const char *status_is(ce_status got, ce_status want)
{
	REQUIRE_EQ(got, want, "status");
	return NULL;
}

/* ---- buffers -------------------------------------------------------------- */

/* Sizes in pixels. The strides are larger than the widths, and guard words lie
 * before and after each surface: all of them are compared too. */
#define OUT_W 96u
#define OUT_H 64u
#define HALF_W 48u
#define OVER_W 40u
#define OVER_H 24u
#define GUARD 64u
#define WORDS(stride, h) (GUARD + (stride) * (h) + GUARD)

/* Two destinations of each size, so that one can be on screen while the other
 * is drawn; two overlays; a background for each size of destination. */
enum { D0, D1, T0, T1, U0, U1, G, GT, BUFFERS };
#define NONE BUFFERS
#define D(set) (D0 + (set))
#define T(set) (T0 + (set))

#define FULL_WORDS WORDS(104u, OUT_H)
#define HALF_WORDS WORDS(52u, OUT_H)
#define OVER_WORDS WORDS(44u, OVER_H)
#define AT_T (2u * FULL_WORDS)
#define AT_U (AT_T + 2u * HALF_WORDS)
#define AT_G (AT_U + 2u * OVER_WORDS)
#define AT_GT (AT_G + FULL_WORDS)
#define POOL_WORDS (AT_GT + HALF_WORDS)

static const struct buffer {
	const char *name;
	uint32_t id, w, h, stride;
	size_t at; /* the first guard word in the pool */
	bool writable;
} buffers[BUFFERS] = {
	[D0] = {"D0", 100, OUT_W, OUT_H, 104, 0, true},
	[D1] = {"D1", 101, OUT_W, OUT_H, 104, FULL_WORDS, true},
	[T0] = {"T0", 110, HALF_W, OUT_H, 52, AT_T, true},
	[T1] = {"T1", 111, HALF_W, OUT_H, 52, AT_T + HALF_WORDS, true},
	[U0] = {"U0", 200, OVER_W, OVER_H, 44, AT_U, false},
	[U1] = {"U1", 201, OVER_W, OVER_H, 44, AT_U + OVER_WORDS, false},
	[G] = {"G", 300, OUT_W, OUT_H, 104, AT_G, false},
	[GT] = {"GT", 310, HALF_W, OUT_H, 52, AT_GT, false},
};

static uint32_t pool[POOL_WORDS];
/* What the pool must hold, and by how much each channel of a word may differ
 * from that. */
static uint32_t want_px[POOL_WORDS];
static uint8_t tolerance[POOL_WORDS];
static uint32_t format[BUFFERS];

static size_t words_of(uint32_t b)
{
	return WORDS(buffers[b].stride, buffers[b].h);
}

static size_t pixel_at(uint32_t b, uint32_t x, uint32_t y)
{
	return buffers[b].at + GUARD + y * buffers[b].stride + x;
}

static uint32_t buffer_of_id(uint32_t id)
{
	uint32_t b = 0;

	while (b < BUFFERS && buffers[b].id != id) {
		b++;
	}
	return b;
}

/* xorshift32. */
static uint32_t rng = 0x1170b1e6u;

static uint32_t next(void)
{
	rng ^= rng << 13;
	rng ^= rng >> 17;
	rng ^= rng << 5;
	return rng;
}

/* New pixels. XRGB8888 gets a top byte of 0: every pixel the blend writes gets
 * 0xFF there. ARGB8888 gets a quarter each transparent and opaque pixels, with
 * no colour above alpha unless `straight`; in overlays the first 16 columns of
 * odd rows are transparent, so that the coverage map has clear runs. */
static void draw_pixels(uint32_t b, bool straight)
{
	const struct buffer *s = &buffers[b];

	for (size_t i = 0; i < words_of(b); i++) {
		uint32_t kind = next() % 4u;
		uint32_t a = kind == 0 ? 0u : kind == 1 ? 255u : 1u + next() % 254u;
		size_t at = i - GUARD; /* wraps in the guard, which is never read */
		uint32_t px;

		if ((b == U0 || b == U1) && at / s->stride % 2u == 1 && at % s->stride < 16u) {
			a = 0;
		}
		if (format[b] == CE_FORMAT_XRGB8888) {
			px = next() & 0x00FFFFFFu;
		} else if (straight) {
			px = a << 24 | (next() & 0x00FFFFFFu);
		} else {
			px = a << 24 | (next() % (a + 1u)) << 16 | (next() % (a + 1u)) << 8 |
			     next() % (a + 1u);
		}
		pool[s->at + i] = px;
		want_px[s->at + i] = px;
		tolerance[s->at + i] = 0;
	}
}

/* One pixel of s over d by the definition, in exact fractions of 255 * 65535,
 * rounded once, p the plane alpha and sa the source's (1 if opaque):
 *   colour  s * p + d * (1 - sa * p), or s * sa * p + d * (1 - sa * p) for
 *           coverage, whose colours are not multiplied by alpha yet
 *   alpha   sa * p + da * (1 - sa * p), da = 1 for XRGB8888
 * A source alpha of 0 leaves d as it is. */
static uint32_t over_px(uint32_t s, uint32_t d, uint8_t blend, uint16_t plane, uint32_t dst_format)
{
	const uint64_t one = 255ull * 65535ull;
	uint64_t sa = blend == CE_BLEND_OPAQUE ? 255u : s >> 24;
	uint64_t cover = sa * plane;
	uint32_t out = 0;

	if (sa == 0) {
		return d;
	}
	for (uint32_t shift = 0; shift < 32u; shift += 8u) {
		uint64_t sc = s >> shift & 0xFFu, dc = d >> shift & 0xFFu;
		uint64_t weight = blend == CE_BLEND_COVERAGE ? cover : 255ull * plane;

		if (shift == 24u) {
			sc = 255u;
			dc = dst_format == CE_FORMAT_XRGB8888 ? 255u : dc;
			weight = cover;
		}
		out |= (uint32_t)((2u * (sc * weight + dc * (one - cover)) + one) / (2u * one))
		       << shift;
	}
	return out;
}

/* Blends the first `rows` rows of op into what dst must hold. */
static void expect_op(uint32_t dst, const ce_blend_op *op, uint32_t rows)
{
	uint32_t src = buffer_of_id(op->src);

	for (uint32_t y = 0; y < rows; y++) {
		for (uint32_t x = 0; x < op->src_rect.width; x++) {
			size_t s = pixel_at(src, (uint32_t)op->src_rect.x + x,
					    (uint32_t)op->src_rect.y + y);
			size_t d = pixel_at(dst, (uint32_t)op->dst_rect.x + x,
					    (uint32_t)op->dst_rect.y + y);

			want_px[d] = over_px(want_px[s], want_px[d], op->blend, op->alpha,
					     format[dst]);
			/* The header allows 1 LSB. Without plane alpha the result
			 * is the exact value rounded to nearest. */
			tolerance[d] = op->alpha == CE_ALPHA_OPAQUE ? 0 : 1;
		}
	}
}

static bool close_px(uint32_t a, uint32_t b, uint8_t tol)
{
	for (uint32_t shift = 0; shift < 32u; shift += 8u) {
		int32_t diff = (int32_t)(a >> shift & 0xFFu) - (int32_t)(b >> shift & 0xFFu);

		if (diff > tol || diff < -(int32_t)tol) {
			return false;
		}
	}
	return true;
}

/* The first word of any buffer that is not as expected, or POOL_WORDS. */
static size_t first_wrong(void)
{
	for (size_t i = 0; i < POOL_WORDS; i++) {
		if (!close_px(pool[i], want_px[i], tolerance[i])) {
			return i;
		}
	}
	return POOL_WORDS;
}

/* Every word of every buffer, padding and guards included. */
static const char *check_pixels(void)
{
	size_t at = first_wrong();

	if (at < POOL_WORDS) {
		uint32_t b = BUFFERS - 1u;

		while (buffers[b].at > at) {
			b--;
		}
		size_t i = at - buffers[b].at;

		printk("PIXEL buffer=%s word=%u x=%d y=%d got=0x%08x want=0x%08x tolerance=%u\n",
		       buffers[b].name, (unsigned int)i,
		       i < GUARD ? -1 : (int)((i - GUARD) % buffers[b].stride),
		       i < GUARD ? -1 : (int)((i - GUARD) / buffers[b].stride), pool[at],
		       want_px[at], tolerance[at]);
	}
	REQUIRE_EQ(at, POOL_WORDS, "first-wrong-word");
	return NULL;
}

/* ---- the backend and the blender ------------------------------------------ */

#define MAX_OPS 2u
#define MAX_CALLS 4u

struct call {
	uint32_t dst, count;
	ce_blend_op ops[MAX_OPS];
};

static struct {
	/* Set by new_engine(). */
	uint32_t planes;
	/* Written by the callbacks, cleared by forget_calls(). */
	uint32_t blends, commits;
	struct call calls[MAX_CALLS];
	uint32_t commit_count, commit_layers, commit_output;
	ce_assignment assigned[MAX_PLANES_USED];
	uint32_t assigned_buffer[MAX_PLANES_USED];
	size_t wrong_at_commit;
	/* Kept until the next commit. */
	uint64_t committed;
	/* Set by the scenes: the blend call to fail, from 1 (0 for none), after
	 * half of the rows of its first op, and what it returns. */
	uint32_t fail_at;
	int64_t fail_code;
	ce_status commit_status;
	/* The next event of the backend. */
	bool has_event;
	ce_backend_event event;
} be;

static void forget_calls(void)
{
	be.blends = 0;
	be.commits = 0;
}

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	ARG_UNUSED(ctx);
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){
		.id = OUTPUT_ID, .width = OUT_W, .height = OUT_H, .refresh_mhz = 60000};
	out->plane_count = be.planes;
	for (uint32_t i = 0; i < be.planes; i++) {
		ce_plane_caps *p = &out->planes[i];

		p->id = PLANE_ID(i);
		p->kind = i == 0 ? CE_PLANE_PRIMARY : CE_PLANE_OVERLAY;
		p->outputs = BIT(0);
		p->zpos_min = (int32_t)i;
		p->zpos_max = (int32_t)i;
		p->formats[0] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888};
		p->formats[1] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888};
		p->format_count = 2;
		p->blend_modes = BIT(CE_BLEND_OPAQUE) | BIT(CE_BLEND_PREMULTIPLIED);
		p->transforms = BIT(CE_TRANSFORM_NORMAL);
	}
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			  size_t count)
{
	ARG_UNUSED(ctx);
	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	return count <= be.planes ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *assignments, size_t count)
{
	ARG_UNUSED(ctx);
	be.commits++;
	be.commit_count = count;
	be.commit_layers = frame->layer_count;
	be.commit_output = frame->output;
	be.committed = submission;
	for (size_t i = 0; i < MIN(count, MAX_PLANES_USED); i++) {
		be.assigned[i] = assignments[i];
		be.assigned_buffer[i] = frame->layers[assignments[i].layer].buffer;
	}
	/* The blends must be complete by now. */
	be.wrong_at_commit = first_wrong();
	return be.commit_status;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	ARG_UNUSED(ctx);
	if (!be.has_event) {
		return false;
	}
	be.has_event = false;
	*out = be.event;
	return true;
}

static ce_blend_surface surface_of(uint32_t b)
{
	return (ce_blend_surface){
		.pixels = &pool[pixel_at(b, 0, 0)],
		.len = buffers[b].stride * buffers[b].h,
		.width = buffers[b].w,
		.height = buffers[b].h,
		.stride = buffers[b].stride,
	};
}

static int64_t be_blend(void *user, uint32_t dst_id, const ce_blend_op *ops, size_t op_count)
{
	/* One word per row: no buffer is wider than 16 * 32 pixels. */
	static uint32_t map[OUT_H];
	uint32_t dst = buffer_of_id(dst_id);
	int64_t written = 0;

	ARG_UNUSED(user);
	if (be.blends < MAX_CALLS) {
		struct call *c = &be.calls[be.blends];

		c->dst = dst_id;
		c->count = op_count;
		for (size_t i = 0; i < MIN(op_count, MAX_OPS); i++) {
			c->ops[i] = ops[i];
		}
	}
	be.blends++;
	if (dst == NONE) {
		return CE_ERR_BLEND_UNKNOWN_BUFFER;
	}
	for (size_t i = 0; i < op_count; i++) {
		const ce_blend_op *op = &ops[i];
		uint32_t src = buffer_of_id(op->src);
		bool fail = be.fail_at != 0 && be.blends == be.fail_at;

		if (src == NONE) {
			return CE_ERR_BLEND_UNKNOWN_BUFFER;
		}

		const ce_blend_surface to = surface_of(dst), from = surface_of(src);
		const ce_blend_params params = {
			.dst_format = format[dst],
			.src_x = (uint32_t)op->src_rect.x,
			.src_y = (uint32_t)op->src_rect.y,
			.src_width = op->src_rect.width,
			.src_height = fail ? op->src_rect.height / 2u : op->src_rect.height,
			.dst_x = (uint32_t)op->dst_rect.x,
			.dst_y = (uint32_t)op->dst_rect.y,
			.alpha = op->alpha,
			.blend = op->blend,
		};
		int64_t n = ce_blend(&to, &from, &params, map, ARRAY_SIZE(map));

		if (n < 0) {
			return n;
		}
		if (fail) {
			return be.fail_code;
		}
		written += n;
	}
	return written;
}

static const ce_backend_ops backend_ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};
static const ce_blender blender = {.user = NULL, .blend = be_blend};

/* ---- the engine ------------------------------------------------------------ */

static uint8_t engine_storage[CE_ENGINE_SIZE] __aligned(CE_ENGINE_ALIGN);
static ce_engine *engine;

static int32_t state_of(uint32_t b)
{
	return ce_buffer_state(engine, buffers[b].id);
}

/* A new engine for a display of `planes` planes, with every buffer registered
 * and none drawn yet. D0, D1 and their background have the format given, all
 * others ARGB8888. */
static const char *new_engine(uint32_t planes, uint32_t d_format)
{
	memset(&be, 0, sizeof(be));
	be.planes = planes;
	engine = ce_engine_init(engine_storage, sizeof(engine_storage), &backend_ops, &be);
	REQUIRE(engine != NULL, "ce_engine_init");
	REQUIRE_EQ(CE_SET_BLENDER(engine, &blender), CE_OK, "ce_set_blender");
	for (uint32_t b = 0; b < BUFFERS; b++) {
		format[b] = b == D0 || b == D1 || b == G ? d_format : CE_FORMAT_ARGB8888;

		const ce_buffer_info info = {CE_MODIFIER_LINEAR, buffers[b].w, buffers[b].h,
					     format[b]};
		uint32_t flags = buffers[b].writable ? CE_BUFFER_FLAG_ENGINE_WRITABLE : 0;

		REQUIRE_EQ(ce_register_buffer_flags(engine, buffers[b].id, &info, flags), CE_OK,
			   "ce_register_buffer_flags");
		REQUIRE_EQ(state_of(b), CE_BUFFER_WRITABLE, "state-after-register");
	}
	return NULL;
}

/* The producer of b draws a whole new frame. */
static const char *draw_one(uint32_t b, bool straight)
{
	REQUIRE_EQ(ce_begin_write(engine, buffers[b].id), CE_OK, "ce_begin_write");
	draw_pixels(b, straight);
	REQUIRE_EQ(ce_finish_write(engine, buffers[b].id), CE_OK, "ce_finish_write");
	REQUIRE_EQ(state_of(b), CE_BUFFER_READY, "state-after-drawing");
	return NULL;
}

/* ---- frames ---------------------------------------------------------------- */

#define MAX_LAYERS_USED 4u

/* A frame and how it must be planned: composition i blends the layers sources[]
 * into the buffer of layer `into`. The other layers are on planes, bottom
 * first. */
struct frame {
	uint32_t count, mask, compositions;
	ce_layer layers[MAX_LAYERS_USED];
	struct {
		uint32_t into, count, sources[MAX_OPS];
	} comp[CE_MAX_COMPOSITIONS];
};

/* An overlay: a window of the buffer, unscaled, at (x, y) of the output. */
struct overlay {
	uint32_t src_x, src_y, w, h;
	int32_t x, y;
	uint16_t alpha;
	uint8_t blend;
};

#define FULL CE_ALPHA_OPAQUE
#define PREMULT CE_BLEND_PREMULTIPLIED
#define COVERAGE CE_BLEND_COVERAGE
#define WHOLE 0, 0, OVER_W, OVER_H

static uint32_t add_layer(struct frame *f, uint32_t b, const struct overlay *o)
{
	f->layers[f->count] = (ce_layer){
		.buffer = buffers[b].id,
		.source = {(int32_t)o->src_x, (int32_t)o->src_y, o->w, o->h},
		.destination = {o->x, o->y, o->w, o->h},
		.z_order = (int32_t)f->count,
		.alpha = o->alpha,
		.blend = o->blend,
	};
	return f->count++;
}

static void add_destination(struct frame *f, uint32_t b, int32_t x, uint8_t blend)
{
	const struct overlay o = {0, 0, buffers[b].w, buffers[b].h, x, 0, FULL, blend};

	f->comp[f->compositions].into = add_layer(f, b, &o);
	f->compositions++;
}

/* Blended into the destination added last. */
static void add_blended(struct frame *f, uint32_t b, const struct overlay *o)
{
	uint32_t i = add_layer(f, b, o), c = f->compositions - 1u;

	f->comp[c].sources[f->comp[c].count++] = i;
	f->mask |= BIT(i);
}

/* D(set) over the output, with U0 over its left half; T(set) over the right
 * half, premultiplied, with an overlay over that. Two planes cannot take it with
 * one composition. The destinations are not in the mask. */
static struct frame two_runs(uint32_t set, const struct overlay *low, uint32_t high_buffer,
			     const struct overlay *high)
{
	struct frame f = {0};

	add_destination(&f, D(set), 0, CE_BLEND_OPAQUE);
	add_blended(&f, U0, low);
	add_destination(&f, T(set), HALF_W, PREMULT);
	add_blended(&f, high_buffer, high);
	return f;
}

static struct frame one_run(uint32_t set, const struct overlay *o)
{
	struct frame f = {0};

	add_destination(&f, D(set), 0, CE_BLEND_OPAQUE);
	add_blended(&f, U0, o);
	return f;
}

/* The op that blends source i of composition c: clipped to the output, in the
 * pixels of both buffers. */
static ce_blend_op op_of(const struct frame *f, uint32_t c, uint32_t i)
{
	const ce_layer *into = &f->layers[f->comp[c].into];
	const ce_layer *l = &f->layers[f->comp[c].sources[i]];
	int32_t x0 = MAX(l->destination.x, 0), y0 = MAX(l->destination.y, 0);
	int32_t x1 = MIN(l->destination.x + (int32_t)l->destination.width, (int32_t)OUT_W);
	int32_t y1 = MIN(l->destination.y + (int32_t)l->destination.height, (int32_t)OUT_H);
	uint32_t w = (uint32_t)(x1 - x0), h = (uint32_t)(y1 - y0);

	return (ce_blend_op){
		.src = l->buffer,
		.src_rect = {l->source.x + x0 - l->destination.x,
			     l->source.y + y0 - l->destination.y, w, h},
		.dst_rect = {x0 - into->destination.x, y0 - into->destination.y, w, h},
		.alpha = l->alpha,
		.blend = l->blend,
	};
}

/* Notes what a complete blend of composition c makes of its destination. */
static void expect_composition(const struct frame *f, uint32_t c)
{
	uint32_t dst = buffer_of_id(f->layers[f->comp[c].into].buffer);

	for (uint32_t i = 0; i < f->comp[c].count; i++) {
		ce_blend_op op = op_of(f, c, i);

		expect_op(dst, &op, op.src_rect.height);
	}
}

/* Notes what the failing blend of composition c leaves: half its first op. */
static void expect_half(const struct frame *f, uint32_t c)
{
	ce_blend_op op = op_of(f, c, 0);

	expect_op(buffer_of_id(f->layers[f->comp[c].into].buffer), &op, op.src_rect.height / 2u);
}

/* The results of a present, filled with a pattern beforehand. */
static struct {
	uint64_t submission;
	ce_composition out[CE_MAX_COMPOSITIONS];
	uint32_t written;
	ce_error_info info;
} res;

#define PATTERN 0xA5
#define PATTERN32 0xA5A5A5A5u

static bool all_bytes(const void *p, uint8_t value, size_t size)
{
	for (size_t i = 0; i < size; i++) {
		if (((const uint8_t *)p)[i] != value) {
			return false;
		}
	}
	return true;
}

static ce_status present_room(const struct frame *f, size_t out_count)
{
	const ce_frame frame = {
		.layers = f->layers, .layer_count = f->count, .output = OUTPUT_ID};

	forget_calls();
	memset(&res, PATTERN, sizeof(res));
	return ce_present_multi(engine, &frame, f->mask, &res.submission, res.out, out_count,
				&res.written, &res.info);
}

static ce_status present(const struct frame *f)
{
	return present_room(f, ARRAY_SIZE(res.out));
}

/* A failed present writes only *info. */
static const char *results_untouched(void)
{
	REQUIRE(all_bytes(&res.submission, PATTERN, sizeof(res.submission)),
		"submission-written-on-failure");
	REQUIRE(all_bytes(&res.written, PATTERN, sizeof(res.written)),
		"written-written-on-failure");
	REQUIRE(all_bytes(res.out, PATTERN, sizeof(res.out)), "composition-written-on-failure");
	return NULL;
}

/* ---- what is checked after a present -------------------------------------- */

static const char *same_rect(const ce_rect *a, const ce_rect *b, const char *text)
{
	REQUIRE_EQ(a->x, b->x, text);
	REQUIRE_EQ(a->y, b->y, text);
	REQUIRE_EQ(a->width, b->width, text);
	REQUIRE_EQ(a->height, b->height, text);
	return NULL;
}

/* Blender call `n` was for composition c. */
static const char *check_call(const struct frame *f, uint32_t n, uint32_t c)
{
	const struct call *call = &be.calls[n];

	REQUIRE_EQ(call->dst, f->layers[f->comp[c].into].buffer, "blender-destination");
	REQUIRE_EQ(call->count, f->comp[c].count, "blender-ops");
	for (uint32_t i = 0; i < f->comp[c].count; i++) {
		const ce_blend_op op = op_of(f, c, i);

		REQUIRE_EQ(call->ops[i].src, op.src, "op-buffer");
		PROPAGATE(same_rect(&call->ops[i].src_rect, &op.src_rect, "op-source"));
		PROPAGATE(same_rect(&call->ops[i].dst_rect, &op.dst_rect, "op-destination"));
		REQUIRE_EQ(call->ops[i].alpha, op.alpha, "op-alpha");
		REQUIRE_EQ(call->ops[i].blend, op.blend, "op-blend");
	}
	return NULL;
}

/* The blender was called once for each composition in the mask `ran`, bottom
 * first. */
static const char *check_calls(const struct frame *f, uint32_t ran)
{
	uint32_t n = 0;

	for (uint32_t c = 0; c < f->compositions; c++) {
		n += (ran & BIT(c)) != 0;
	}
	REQUIRE_EQ(be.blends, n, "blender-calls");
	n = 0;
	for (uint32_t c = 0; c < f->compositions; c++) {
		if ((ran & BIT(c)) != 0) {
			PROPAGATE(check_call(f, n++, c));
		}
	}
	return NULL;
}

/* Every composition reported, bottom first, the rest of the array zeroed. */
static const char *check_compositions(const struct frame *f)
{
	REQUIRE_EQ(res.written, f->compositions, "compositions-written");
	for (uint32_t c = 0; c < f->compositions; c++) {
		const ce_composition *out = &res.out[c];
		uint32_t blended = 0;

		REQUIRE_EQ(out->has_composition, 1, "has_composition");
		REQUIRE_EQ(out->destination_layer, f->comp[c].into, "destination_layer");
		REQUIRE_EQ(out->source_count, f->comp[c].count, "source_count");
		for (uint32_t i = 0; i < f->comp[c].count; i++) {
			const ce_blend_op op = op_of(f, c, i);

			blended |= BIT(f->comp[c].sources[i]);
			REQUIRE_EQ(out->sources[i].layer, f->comp[c].sources[i], "source-layer");
			PROPAGATE(same_rect(&out->sources[i].source, &op.src_rect,
					    "source-rectangle"));
			PROPAGATE(same_rect(&out->sources[i].destination, &op.dst_rect,
					    "destination-rectangle"));
		}
		REQUIRE_EQ(out->blended, blended, "blended-mask");
	}
	for (uint32_t c = f->compositions; c < ARRAY_SIZE(res.out); c++) {
		REQUIRE(all_bytes(&res.out[c], 0, sizeof(res.out[c])), "unused-entry-not-zero");
	}
	return NULL;
}

/* One commit, of the destinations on the planes, with the pixels complete. */
static const char *check_commit(const struct frame *f)
{
	REQUIRE_EQ(be.commits, 1, "commits");
	REQUIRE_EQ(be.commit_count, f->compositions, "planes-committed");
	REQUIRE_EQ(be.commit_layers, f->count, "layers-in-frame");
	REQUIRE_EQ(be.commit_output, OUTPUT_ID, "output");
	REQUIRE_EQ(be.committed, res.submission, "submission");
	for (uint32_t c = 0; c < f->compositions; c++) {
		const ce_layer *l = &f->layers[f->comp[c].into];
		uint32_t i = 0;

		/* The order of the assignments is not documented. */
		while (i < f->compositions && be.assigned[i].layer != f->comp[c].into) {
			i++;
		}
		REQUIRE(i < f->compositions, "destination-not-on-a-plane");
		REQUIRE_EQ(be.assigned_buffer[i], l->buffer, "buffer-on-the-plane");
		REQUIRE_EQ(be.assigned[i].plane, PLANE_ID(c), "plane");
		REQUIRE_EQ(be.assigned[i].plane_index, c, "plane-index");
		REQUIRE_EQ(be.assigned[i].zpos, c, "zpos");
		PROPAGATE(same_rect(&be.assigned[i].source, &l->source, "assigned-source"));
		PROPAGATE(same_rect(&be.assigned[i].destination, &l->destination,
				    "assigned-destination"));
		REQUIRE_EQ(ce_buffer_state(engine, l->buffer), CE_BUFFER_SUBMITTED, "state");
	}
	REQUIRE_EQ(be.wrong_at_commit, POOL_WORDS, "wrong-word-at-the-commit");
	return NULL;
}

/* An event that must come. Those of a lower group come first; the order within
 * a group is not looked at. */
struct expected {
	uint32_t group;
	uint8_t kind;
	uint64_t what; /* the buffer (an index) of a release, or the submission */
};

#define RELEASED(group, b) {(group), CE_EVENT_RELEASED, (b)}

/* Takes every event: each of the list once, and nothing else. */
static const char *check_events(const struct expected *list, size_t count)
{
	uint32_t seen = 0;

	for (;;) {
		ce_event ev;
		int32_t rc = ce_poll_event(engine, &ev);
		size_t first = 0, i;

		if (rc == 0) {
			break;
		}
		REQUIRE_EQ(rc, 1, "ce_poll_event");
		while (first < count && (seen & BIT(first)) != 0) {
			first++;
		}
		for (i = first; i < count; i++) {
			const struct expected *e = &list[i];
			bool release = e->kind == CE_EVENT_RELEASED;
			bool plain = e->kind == CE_EVENT_DEVICE_LOST;

			if ((seen & BIT(i)) == 0 && e->group == list[first].group &&
			    e->kind == ev.kind &&
			    ev.buffer == (release ? buffers[e->what].id : 0u) &&
			    ev.submission == (release || plain ? 0u : e->what) &&
			    ev.output == (release || plain ? 0u : OUTPUT_ID)) {
				break;
			}
		}
		if (i == count) {
			printk("EVENT kind=%u output=%u buffer=%u submission=%llu\n", ev.kind,
			       ev.output, ev.buffer, (unsigned long long)ev.submission);
		}
		REQUIRE(i < count, "event-not-expected");
		seen |= BIT(i);
	}
	REQUIRE_EQ(seen, BIT_MASK(count), "events-seen");
	return NULL;
}

/* The overlays of the compositions in `ran` are free once blended, before the
 * latch: released once each, bottom composition first. */
static const char *check_released(const struct frame *f, uint32_t ran)
{
	struct expected list[MAX_LAYERS_USED];
	size_t n = 0;

	for (uint32_t c = 0; c < f->compositions; c++) {
		for (uint32_t i = 0; (ran & BIT(c)) != 0 && i < f->comp[c].count; i++) {
			uint32_t b = buffer_of_id(f->layers[f->comp[c].sources[i]].buffer);
			bool twice = false;

			for (size_t k = 0; k < n; k++) {
				twice = twice || list[k].what == b;
			}
			if (!twice) {
				list[n] = (struct expected)RELEASED(n, b);
				n++;
			}
		}
	}
	PROPAGATE(check_events(list, n));
	for (size_t k = 0; k < n; k++) {
		REQUIRE_EQ(state_of((uint32_t)list[k].what), CE_BUFFER_READY, "overlay-state");
	}
	return NULL;
}

static void backend_event(uint8_t kind)
{
	be.event = (ce_backend_event){.kind = kind};
	if (kind == CE_BACKEND_LATCHED) {
		be.event.output = OUTPUT_ID;
		be.event.submission = be.committed;
	}
	be.has_event = true;
}

/* The display latches the frame: it is on screen, and the destinations of the
 * frame before it (NULL for none) are released. */
static const char *check_latch(const struct frame *f, const struct frame *previous)
{
	struct expected list[1 + CE_MAX_COMPOSITIONS] = {{0, CE_EVENT_PRESENTED, be.committed}};
	size_t n = 1;

	for (uint32_t c = 0; previous != NULL && c < previous->compositions; c++) {
		uint32_t b = buffer_of_id(previous->layers[previous->comp[c].into].buffer);

		list[n++] = (struct expected)RELEASED(1, b);
	}
	backend_event(CE_BACKEND_LATCHED);
	PROPAGATE(check_events(list, n));
	for (uint32_t c = 0; c < f->compositions; c++) {
		REQUIRE_EQ(ce_buffer_state(engine, f->layers[f->comp[c].into].buffer),
			   CE_BUFFER_SCANNING, "state");
	}
	for (size_t i = 1; i < n; i++) {
		REQUIRE_EQ(state_of((uint32_t)list[i].what), CE_BUFFER_READY, "previous-state");
	}
	return NULL;
}

/* CONFIG_ENGINE_CHECK2_WRONG_PIXEL: a word whose expected value the next
 * check_shown() makes wrong, for its own checks only. */
static size_t wrong_word = POOL_WORDS;

/* A present that must succeed, up to the latch. The compositions in `ran` need
 * their blend; the others were blended before. */
static void check_shown(const char *name, const struct frame *f, uint32_t ran)
{
	for (uint32_t c = 0; c < f->compositions; c++) {
		if ((ran & BIT(c)) != 0) {
			expect_composition(f, c);
		}
	}
	if (wrong_word < POOL_WORDS) {
		want_px[wrong_word] ^= 1u;
	}
	report(name, "present", status_is(present(f), CE_OK));
	report(name, "compositions", check_compositions(f));
	report(name, "blends", check_calls(f, ran));
	report(name, "pixels", check_pixels());
	report(name, "commit", check_commit(f));
	report(name, "overlays-released", check_released(f, ran));
	if (wrong_word < POOL_WORDS) {
		want_px[wrong_word] ^= 1u;
		wrong_word = POOL_WORDS;
	}
}

static void get_states(int32_t *states)
{
	for (uint32_t b = 0; b < BUFFERS; b++) {
		states[b] = state_of(b);
	}
}

/* No blend, no commit, no pixel and no buffer state changed. */
static const char *nothing_happened(const int32_t *states)
{
	REQUIRE_EQ(be.blends, 0, "blender-calls");
	REQUIRE_EQ(be.commits, 0, "commits");
	for (uint32_t b = 0; b < BUFFERS; b++) {
		REQUIRE_EQ(state_of(b), states[b], "state-changed");
	}
	return check_pixels();
}

static const char *check_info(ce_status got, ce_status want, uint32_t info_buffer)
{
	REQUIRE_EQ(got, want, "status");
	REQUIRE_EQ(res.info.status, want, "info-status");
	if (info_buffer != NONE) {
		REQUIRE_EQ(res.info.buffer, buffers[info_buffer].id, "info-buffer");
	}
	return NULL;
}

/* A present that must be refused with `status` before anything happens. */
static const char *refused_room(const struct frame *f, size_t out_count, ce_status status,
				uint32_t info_buffer)
{
	int32_t states[BUFFERS];

	get_states(states);
	PROPAGATE(check_info(present_room(f, out_count), status, info_buffer));
	PROPAGATE(results_untouched());
	return nothing_happened(states);
}

static const char *refused(const struct frame *f, ce_status status, uint32_t info_buffer)
{
	return refused_room(f, ARRAY_SIZE(res.out), status, info_buffer);
}

/* ---- ARGB8888 destinations and coverage overlays --------------------------- */

struct scene {
	const char *name;
	uint32_t count;
	struct overlay over[2]; /* bottom first; overlay i shows U0 + i */
};

/* Source window x y w h, position x y, plane alpha, blend. */
static const struct scene argb_scenes[] = {
	{"argb-premultiplied", 1, {{WHOLE, 21, 13, FULL, PREMULT}}},
	{"argb-coverage", 1, {{WHOLE, 33, 27, FULL, COVERAGE}}},
	{"argb-opaque", 1, {{WHOLE, 30, 7, FULL, CE_BLEND_OPAQUE}}},
	{"argb-premultiplied-alpha", 1, {{WHOLE, 40, 20, 0x9C41, PREMULT}}},
	{"argb-coverage-alpha", 1, {{WHOLE, 8, 31, 0x5A17, COVERAGE}}},
	{"argb-coverage-clipped", 1, {{5, 3, 29, 17, -6, 52, FULL, COVERAGE}}},
	{"argb-two-overlays",
	 2,
	 {{WHOLE, 20, 10, FULL, PREMULT}, {WHOLE, 37, 21, FULL, COVERAGE}}},
};
static const struct scene xrgb_scenes[] = {
	{"xrgb-coverage", 1, {{WHOLE, 21, 13, FULL, COVERAGE}}},
	{"xrgb-coverage-alpha", 1, {{WHOLE, 44, 9, 0x9C41, COVERAGE}}},
	{"xrgb-coverage-clipped", 1, {{WHOLE, 75, -5, FULL, COVERAGE}}},
	{"xrgb-two-overlays",
	 2,
	 {{WHOLE, 20, 10, FULL, COVERAGE}, {WHOLE, 37, 21, FULL, PREMULT}}},
};

static const char *draw_scene(const struct scene *sc, uint32_t set)
{
	PROPAGATE(draw_one(D(set), false));
	for (uint32_t i = 0; i < sc->count; i++) {
		PROPAGATE(draw_one(U0 + i, sc->over[i].blend == COVERAGE));
	}
	return NULL;
}

/* One plane; every scene in turn, the two destinations used alternately. */
static void run_scenes(const char *run, uint32_t d_format, const struct scene *scenes, size_t count,
		       bool wrong_pixel)
{
	struct frame shown = {0};

	report(run, "setup", new_engine(1, d_format));
	for (size_t i = 0; i < count; i++) {
		const struct scene *sc = &scenes[i];
		uint32_t set = i % 2u;
		struct frame f = {0};

		add_destination(&f, D(set), 0, CE_BLEND_OPAQUE);
		for (uint32_t o = 0; o < sc->count; o++) {
			add_blended(&f, U0 + o, &sc->over[o]);
		}
		report(sc->name, "draw", draw_scene(sc, set));
		if (wrong_pixel && i == 0) {
			wrong_word = pixel_at(D(set), (uint32_t)sc->over[0].x,
					      (uint32_t)sc->over[0].y);
		}
		check_shown(sc->name, &f, BIT(0));
		report(sc->name, "latch", check_latch(&f, i == 0 ? NULL : &shown));
		shown = f;
	}
}

/* ---- two compositions in one frame ------------------------------------------ */

static const struct overlay low_a = {WHOLE, 5, 9, FULL, COVERAGE};
static const struct overlay low_b = {WHOLE, -9, 45, FULL, PREMULT};
static const struct overlay high_a = {WHOLE, 52, 30, FULL, PREMULT};
/* Beyond the right edge of the output. */
static const struct overlay high_b = {WHOLE, 70, -7, FULL, COVERAGE};

/* Both destinations and both overlays, coverage or not as the frame shows them. */
static const char *draw_two(uint32_t set, bool low_straight, bool high_straight)
{
	PROPAGATE(draw_one(D(set), false));
	PROPAGATE(draw_one(T(set), false));
	PROPAGATE(draw_one(U0, low_straight));
	return draw_one(U1, high_straight);
}

static const char *new_engine_for_two(void)
{
	PROPAGATE(new_engine(2, CE_FORMAT_XRGB8888));
	REQUIRE_EQ(ce_set_max_compositions(engine, 2), CE_OK, "ce_set_max_compositions");
	return NULL;
}

static const char *check_commit_failed(const struct frame *f)
{
	expect_composition(f, 0);
	expect_composition(f, 1);
	be.commit_status = CE_ERR_BACKEND_BUSY;

	ce_status rc = present(f);

	be.commit_status = CE_OK;
	PROPAGATE(check_info(rc, CE_ERR_BACKEND_BUSY, NONE));
	PROPAGATE(results_untouched());
	PROPAGATE(check_calls(f, BIT(0) | BIT(1)));
	REQUIRE_EQ(be.commits, 1, "commits");
	for (uint32_t c = 0; c < f->compositions; c++) {
		REQUIRE_EQ(ce_buffer_state(engine, f->layers[f->comp[c].into].buffer),
			   CE_BUFFER_READY, "state");
	}
	PROPAGATE(check_pixels());
	return check_released(f, BIT(0) | BIT(1));
}

static void run_two_compositions(void)
{
	const struct frame a = two_runs(0, &low_a, U1, &high_a);
	const struct frame b = two_runs(1, &low_b, U1, &high_b);
	/* U0 is blended into both destinations. */
	const struct frame shared = two_runs(0, &low_a, U0, &high_b);
	const struct frame retried = two_runs(1, &low_a, U1, &high_a);

	report("two", "setup", new_engine(2, CE_FORMAT_XRGB8888));
	report("two", "draw", draw_two(0, true, false));
	report("two", "refused-by-default", refused(&a, CE_ERR_NO_PLANE, NONE));
	report("two", "maximum-0-refused",
	       status_is(ce_set_max_compositions(engine, 0), CE_ERR_INVALID_ARGUMENT));
	report("two", "maximum-3-refused",
	       status_is(ce_set_max_compositions(engine, CE_MAX_COMPOSITIONS + 1),
			 CE_ERR_INVALID_ARGUMENT));
	report("two", "still-refused", refused(&a, CE_ERR_NO_PLANE, NONE));
	report("two", "maximum-2", status_is(ce_set_max_compositions(engine, 2), CE_OK));
	report("two", "array-of-one-refused",
	       refused_room(&a, 1, CE_ERR_INVALID_ARGUMENT, NONE));
	check_shown("two-first", &a, BIT(0) | BIT(1));
	report("two-first", "latch", check_latch(&a, NULL));

	report("two-clipped", "draw", draw_two(1, false, true));
	check_shown("two-clipped", &b, BIT(0) | BIT(1));
	report("two-clipped", "latch", check_latch(&b, &a));

	report("two-shared-overlay", "draw", draw_two(0, true, false));
	check_shown("two-shared-overlay", &shared, BIT(0) | BIT(1));
	report("two-shared-overlay", "latch", check_latch(&shared, &b));

	/* The backend refuses the commit after both blends. */
	report("two-commit-failure", "draw", draw_two(1, true, false));
	report("two-commit-failure", "blended-once", check_commit_failed(&retried));
	check_shown("two-commit-retry", &retried, 0);
	report("two-commit-retry", "latch", check_latch(&retried, &shared));
}

/* ---- ce_fill_buffer ---------------------------------------------------------- */

static uint32_t fill_pixels;

static ce_status fill(uint32_t spare, uint32_t background)
{
	forget_calls();
	memset(&res.info, PATTERN, sizeof(res.info));
	fill_pixels = PATTERN32;
	return ce_fill_buffer(engine, buffers[spare].id, buffers[background].id, &blender,
			      &fill_pixels, &res.info);
}

static ce_blend_op fill_op(uint32_t spare, uint32_t background)
{
	const ce_rect whole = {0, 0, buffers[spare].w, buffers[spare].h};

	return (ce_blend_op){.src = buffers[background].id,
			     .src_rect = whole,
			     .dst_rect = whole,
			     .alpha = CE_ALPHA_OPAQUE,
			     .blend = CE_BLEND_OPAQUE};
}

/* One blender call with the one op of a fill; no commit, no event. */
static const char *check_fill_call(uint32_t spare, uint32_t background)
{
	const ce_blend_op op = fill_op(spare, background);

	REQUIRE_EQ(be.blends, 1, "blender-calls");
	REQUIRE_EQ(be.calls[0].dst, buffers[spare].id, "blender-destination");
	REQUIRE_EQ(be.calls[0].count, 1, "blender-ops");
	REQUIRE_EQ(be.calls[0].ops[0].src, op.src, "op-buffer");
	PROPAGATE(same_rect(&be.calls[0].ops[0].src_rect, &op.src_rect, "op-source"));
	PROPAGATE(same_rect(&be.calls[0].ops[0].dst_rect, &op.dst_rect, "op-destination"));
	REQUIRE_EQ(be.calls[0].ops[0].alpha, op.alpha, "op-alpha");
	REQUIRE_EQ(be.calls[0].ops[0].blend, op.blend, "op-blend");
	REQUIRE_EQ(be.commits, 0, "commits");
	return check_events(NULL, 0);
}

static const char *check_filled(uint32_t spare, uint32_t background)
{
	const ce_blend_op op = fill_op(spare, background);

	expect_op(spare, &op, op.src_rect.height);
	PROPAGATE(check_info(fill(spare, background), CE_OK, NONE));
	REQUIRE_EQ(fill_pixels, buffers[spare].w * buffers[spare].h, "pixels-returned");
	PROPAGATE(check_fill_call(spare, background));
	REQUIRE_EQ(state_of(spare), CE_BUFFER_READY, "state");
	REQUIRE_EQ(state_of(background), CE_BUFFER_READY, "background-state");
	return check_pixels();
}

/* A fill refused before anything happens. */
static const char *fill_refused(uint32_t spare, uint32_t background, ce_status status,
				uint32_t info_buffer)
{
	int32_t states[BUFFERS];

	get_states(states);
	PROPAGATE(check_info(fill(spare, background), status, info_buffer));
	REQUIRE_EQ(fill_pixels, PATTERN32, "pixels-written-on-failure");
	PROPAGATE(check_events(NULL, 0));
	return nothing_happened(states);
}

/* The blender writes half of the spare and returns `code`. */
static const char *fill_failed(uint32_t spare, uint32_t background, int64_t code, ce_status status,
			       int32_t platform, uint32_t info_buffer)
{
	const ce_blend_op op = fill_op(spare, background);

	expect_op(spare, &op, op.src_rect.height / 2u);
	be.fail_at = 1;
	be.fail_code = code;

	ce_status rc = fill(spare, background);

	be.fail_at = 0;
	PROPAGATE(check_info(rc, status, info_buffer));
	if (status == CE_ERR_BLEND_PLATFORM) {
		REQUIRE_EQ(res.info.platform, platform, "info-platform");
	}
	REQUIRE_EQ(fill_pixels, PATTERN32, "pixels-written-on-failure");
	PROPAGATE(check_fill_call(spare, background));
	REQUIRE_EQ(state_of(spare), CE_BUFFER_READY, "state");
	return check_pixels();
}

/* D0 and D1 are the spares, G their background. */
static void run_fill(const char *run, const char *shown_0, const char *shown_1, const char *shown_2,
		     uint32_t d_format)
{
	const struct overlay o = {WHOLE, 21, 13, FULL, PREMULT};
	const struct frame f0 = one_run(0, &o), f1 = one_run(1, &o);

	report(run, "setup", new_engine(1, d_format));
	report(run, "draw-background", draw_one(G, false));
	report(run, "draw-half-background", draw_one(GT, false));
	report(run, "draw-overlay", draw_one(U0, false));
	report(run, "draw-spare", draw_one(D0, false));
	/* The size is checked after the state: D1 was never drawn. */
	report(run, "never-drawn-refused", fill_refused(D1, GT, CE_ERR_BUFFER_NOT_READY, D1));
	report(run, "draw-other-spare", draw_one(D1, false));

	report(run, "size-refused", fill_refused(D0, GT, CE_ERR_BLEND_UNSUPPORTED, NONE));
	report(run, "filled", check_filled(D0, G));
	report(run, "size-refused-when-filled",
	       fill_refused(D0, GT, CE_ERR_BLEND_UNSUPPORTED, NONE));
	/* The refusal left it a fresh frame. */
	check_shown(shown_0, &f0, BIT(0));
	report(run, "submitted-refused", fill_refused(D0, G, CE_ERR_BUFFER_IN_USE, D0));
	report(shown_0, "latch", check_latch(&f0, NULL));
	report(run, "on-screen-refused", fill_refused(D0, G, CE_ERR_BUFFER_IN_USE, D0));

	/* A blender that fails: the spare is spoiled until filled or redrawn. */
	report(run, "blender-fails", fill_failed(D1, G, -7, CE_ERR_BLEND_PLATFORM, -7, NONE));
	report(run, "spoiled-refused", refused(&f1, CE_ERR_ALREADY_BLENDED, D1));
	report(run, "spoiled-size-refused", fill_refused(D1, GT, CE_ERR_BLEND_UNSUPPORTED, NONE));
	report(run, "still-spoiled", refused(&f1, CE_ERR_ALREADY_BLENDED, D1));
	report(run, "filled-again", check_filled(D1, G));
	check_shown(shown_1, &f1, BIT(0));
	report(shown_1, "latch", check_latch(&f1, &f0));

	report(run, "unknown-buffer",
	       fill_failed(D0, G, CE_ERR_BLEND_UNKNOWN_BUFFER, CE_ERR_BLEND_UNKNOWN_BUFFER, 0, D0));
	report(run, "unknown-buffer-spoils", refused(&f0, CE_ERR_ALREADY_BLENDED, D0));
	report(run, "blender-unsupported",
	       fill_failed(D0, G, CE_ERR_BLEND_UNSUPPORTED, CE_ERR_BLEND_UNSUPPORTED, 0, NONE));
	report(run, "unsupported-spoils", refused(&f0, CE_ERR_ALREADY_BLENDED, D0));
	report(run, "redrawn", draw_one(D0, false));
	check_shown(shown_2, &f0, BIT(0));
	report(shown_2, "latch", check_latch(&f0, &f1));
}

/* ---- a blend that fails in a frame of two compositions ----------------------- */

/* Blender call 1 + failing fails: the compositions below it are complete, its
 * own destination is half blended, those above it are untouched. */
static const char *check_blend_failed(const struct frame *f, uint32_t failing)
{
	uint32_t ran = BIT_MASK(failing + 1u);

	for (uint32_t c = 0; c < failing; c++) {
		expect_composition(f, c);
	}
	expect_half(f, failing);
	be.fail_at = failing + 1u;
	be.fail_code = -5;

	ce_status rc = present(f);

	be.fail_at = 0;
	PROPAGATE(check_info(rc, CE_ERR_BLEND_PLATFORM, NONE));
	REQUIRE_EQ(res.info.platform, -5, "info-platform");
	PROPAGATE(results_untouched());
	PROPAGATE(check_calls(f, ran));
	REQUIRE_EQ(be.commits, 0, "commits");
	for (uint32_t c = 0; c < f->compositions; c++) {
		REQUIRE_EQ(ce_buffer_state(engine, f->layers[f->comp[c].into].buffer),
			   CE_BUFFER_READY, "state");
	}
	PROPAGATE(check_pixels());
	/* The overlay of a blend that did not run is not released. */
	return check_released(f, ran);
}

static void run_blend_failure(void)
{
	const struct frame f = two_runs(0, &low_a, U1, &high_a);
	const struct frame moved = two_runs(0, &low_b, U1, &high_a);

	report("second-blend-fails", "setup", new_engine_for_two());
	report("second-blend-fails", "draw", draw_two(0, true, false));
	report("second-blend-fails", "draw-background", draw_one(GT, false));
	report("second-blend-fails", "stops", check_blend_failed(&f, 1));
	report("second-blend-fails", "retry-refused", refused(&f, CE_ERR_ALREADY_BLENDED, T0));
	report("second-blend-fails", "refilled", check_filled(T0, GT));
	/* D0 still holds the frame that failed, and only that one. */
	report("second-blend-fails", "other-frame-refused",
	       refused(&moved, CE_ERR_ALREADY_BLENDED, D0));
	check_shown("second-blend-retry", &f, BIT(1));
	report("second-blend-retry", "latch", check_latch(&f, NULL));

	report("first-blend-fails", "setup", new_engine_for_two());
	report("first-blend-fails", "draw", draw_two(0, true, false));
	report("first-blend-fails", "stops", check_blend_failed(&f, 0));
	report("first-blend-fails", "retry-refused", refused(&f, CE_ERR_ALREADY_BLENDED, D0));
	report("first-blend-fails", "redrawn", draw_one(D0, false));
	check_shown("first-blend-retry", &f, BIT(0) | BIT(1));
	report("first-blend-retry", "latch", check_latch(&f, NULL));
}

/* ---- device loss --------------------------------------------------------------- */

/* The events of a loss while `f` is pending, `shown` (NULL for none) on screen,
 * in the order of the header, and every buffer CE_BUFFER_READY after them. */
static const char *check_loss_events(uint64_t submission, const struct frame *f,
				     const struct frame *shown)
{
	struct expected list[2 + 2 * CE_MAX_COMPOSITIONS] = {{0, CE_EVENT_DROPPED, submission}};
	size_t n = 1;

	for (uint32_t c = 0; c < f->compositions; c++) {
		list[n++] = (struct expected)RELEASED(
			1, buffer_of_id(f->layers[f->comp[c].into].buffer));
	}
	for (uint32_t c = 0; shown != NULL && c < shown->compositions; c++) {
		list[n++] = (struct expected)RELEASED(
			2, buffer_of_id(shown->layers[shown->comp[c].into].buffer));
	}
	list[n++] = (struct expected){3, CE_EVENT_DEVICE_LOST, 0};
	PROPAGATE(check_events(list, n));
	for (uint32_t b = 0; b < BUFFERS; b++) {
		REQUIRE_EQ(state_of(b), CE_BUFFER_READY, "state");
	}
	return check_pixels();
}

static const char *draw_all(void)
{
	for (uint32_t b = 0; b < BUFFERS; b++) {
		PROPAGATE(draw_one(b, b == U0));
	}
	return NULL;
}

/* The loss is found by the present of f while the frame before is pending. */
static const char *check_loss_at_present(const struct frame *f)
{
	backend_event(CE_BACKEND_DEVICE_LOST);
	PROPAGATE(check_info(present(f), CE_ERR_DEVICE_LOST, NONE));
	PROPAGATE(results_untouched());
	REQUIRE_EQ(be.blends, 0, "blender-calls");
	REQUIRE_EQ(be.commits, 0, "commits");
	return check_pixels();
}

static void run_device_loss(void)
{
	const struct frame a = two_runs(0, &low_a, U1, &high_a);
	const struct frame b = two_runs(1, &low_a, U1, &high_a);
	const struct frame moved = two_runs(1, &low_b, U1, &high_a);
	uint64_t lost;

	report("loss", "setup", new_engine_for_two());
	report("loss", "draw", draw_all());
	check_shown("loss-on-screen", &a, BIT(0) | BIT(1));
	report("loss-on-screen", "latch", check_latch(&a, NULL));
	check_shown("loss-pending", &b, BIT(0) | BIT(1));

	backend_event(CE_BACKEND_DEVICE_LOST);
	report("loss", "events-and-states", check_loss_events(be.committed, &b, &a));
	report("loss", "reported-once", check_events(NULL, 0));
	/* D1 and T1 were not redrawn: they hold the frame that was dropped, may
	 * not take another one, and are not blended again for the same one. */
	report("loss", "other-frame-refused", refused(&moved, CE_ERR_ALREADY_BLENDED, D1));
	check_shown("loss-same-frame-again", &b, 0);
	report("loss-same-frame-again", "latch", check_latch(&b, NULL));

	report("loss-at-present", "setup", new_engine_for_two());
	report("loss-at-present", "draw", draw_all());
	check_shown("loss-at-present-pending", &a, BIT(0) | BIT(1));
	lost = be.committed;
	report("loss-at-present", "refused", check_loss_at_present(&b));
	report("loss-at-present", "events-and-states", check_loss_events(lost, &a, NULL));
	/* The refused frame's destinations were not touched. */
	check_shown("loss-at-present-again", &b, BIT(0) | BIT(1));
	report("loss-at-present-again", "latch", check_latch(&b, NULL));
}

/* ---- latch timeout ------------------------------------------------------------- */

#define TIMEOUT 10u
#define SUBMITTED_AT 100u

static const char *check_time(uint64_t now, bool overdue)
{
	const struct expected timeout = {0, CE_EVENT_LATCH_TIMEOUT, be.committed};

	REQUIRE_EQ(ce_advance_time(engine, now), CE_OK, "ce_advance_time");
	PROPAGATE(check_events(&timeout, overdue ? 1 : 0));
	REQUIRE_EQ(state_of(D0), CE_BUFFER_SUBMITTED, "state");
	REQUIRE_EQ(state_of(U0), CE_BUFFER_READY, "overlay-state");
	return check_pixels();
}

static const char *check_not_writable(uint32_t b)
{
	int32_t state = state_of(b);

	REQUIRE_EQ(ce_begin_write(engine, buffers[b].id), CE_ERR_BUFFER_IN_USE, "ce_begin_write");
	REQUIRE_EQ(state_of(b), state, "state-changed");
	return NULL;
}

/* A composed frame pending on an engine with a timeout, up to its report. */
static void check_until_timeout(const char *name, const char *shown, const struct frame *f)
{
	report(name, "setup", new_engine(1, CE_FORMAT_XRGB8888));
	report(name, "draw", draw_all());
	report(name, "set", status_is(ce_set_latch_timeout(engine, TIMEOUT), CE_OK));
	report(name, "clock", status_is(ce_advance_time(engine, SUBMITTED_AT), CE_OK));
	check_shown(shown, f, BIT(0));
	report(name, "not-yet", check_time(SUBMITTED_AT + TIMEOUT - 1u, false));
	report(name, "reported", check_time(SUBMITTED_AT + TIMEOUT, true));
	report(name, "reported-once", check_time(SUBMITTED_AT + 5u * TIMEOUT, false));
}

static void run_timeout(void)
{
	const struct overlay o = {WHOLE, 21, 13, FULL, COVERAGE};
	const struct frame f0 = one_run(0, &o), f1 = one_run(1, &o);

	check_until_timeout("timeout", "timeout-pending", &f0);
	/* The frame stays pending and its destination in use. */
	report("timeout", "next-frame-refused", refused(&f1, CE_ERR_BUSY, NONE));
	report("timeout", "destination-not-writable", check_not_writable(D0));
	report("timeout", "fill-refused", fill_refused(D0, G, CE_ERR_BUFFER_IN_USE, D0));
	/* The overlay was free since the blend: a new one changes nothing. */
	report("timeout", "overlay-redrawn", draw_one(U0, true));
	report("timeout", "pixels-kept", check_pixels());
	report("timeout", "late-latch", check_latch(&f0, NULL));
	check_shown("timeout-next", &f1, BIT(0));
	report("timeout-next", "latch", check_latch(&f1, &f0));

	/* The caller gives up: the device is reported lost after the timeout. */
	check_until_timeout("timeout-then-loss", "timeout-then-loss-pending", &f0);
	backend_event(CE_BACKEND_DEVICE_LOST);
	report("timeout-then-loss", "events-and-states",
	       check_loss_events(be.committed, &f0, NULL));
}

/* ---- main ---------------------------------------------------------------------- */

static const char *check_stack(void)
{
	size_t unused = 0;

	REQUIRE_EQ(k_thread_stack_space_get(k_current_get(), &unused), 0,
		   "k_thread_stack_space_get");
	printk("ENGINE-CHECK2-INFO main_stack_size=%d main_stack_unused=%u\n",
	       CONFIG_MAIN_STACK_SIZE, (unsigned int)unused);
	REQUIRE(unused > 0, "stack-used-up");
	return NULL;
}

int main(void)
{
	bool abi = CE_ABI_CHECK();
	bool abi_precompose = CE_ABI_CHECK_PRECOMPOSE();
	bool abi_blend = CE_ABI_CHECK_BLEND();

	printk("ENGINE-CHECK2 v1 app=mps2_an500_engine_check2 board=%s output=%ux%u "
	       "wrong_pixel=%d\n",
	       CONFIG_BOARD_TARGET, OUT_W, OUT_H, IS_ENABLED(CONFIG_ENGINE_CHECK2_WRONG_PIXEL));
	why_got = 0;
	why_want = 1;
	report("abi", "engine", abi ? NULL : "CE_ABI_CHECK");
	report("abi", "precompose", abi_precompose ? NULL : "CE_ABI_CHECK_PRECOMPOSE");
	report("abi", "blend", abi_blend ? NULL : "CE_ABI_CHECK_BLEND");
	/* If the structures differ, the library must not be called. */
	if (failed == 0) {
		run_scenes("argb", CE_FORMAT_ARGB8888, argb_scenes, ARRAY_SIZE(argb_scenes),
			   IS_ENABLED(CONFIG_ENGINE_CHECK2_WRONG_PIXEL));
		run_scenes("xrgb", CE_FORMAT_XRGB8888, xrgb_scenes, ARRAY_SIZE(xrgb_scenes), false);
		run_two_compositions();
		run_fill("fill-xrgb", "fill-xrgb-first", "fill-xrgb-refilled", "fill-xrgb-redrawn",
			 CE_FORMAT_XRGB8888);
		run_fill("fill-argb", "fill-argb-first", "fill-argb-refilled", "fill-argb-redrawn",
			 CE_FORMAT_ARGB8888);
		run_blend_failure();
		run_device_loss();
		run_timeout();
	}
	report("main", "stack", check_stack());
	printk("ENGINE-CHECK2-DONE status=%s checks=%u failed=%u\n", failed == 0 ? "ok" : "fail",
	       checks, failed);
	return 0;
}
