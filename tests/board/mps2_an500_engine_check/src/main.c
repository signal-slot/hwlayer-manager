/*
 * Check of the engine's composed present on a Cortex-M7 build: a frame of one
 * more layer than the display has planes, driven through the public C API of
 * crates/composition-ffi/include/composition_engine.h with a backend that has
 * no hardware. Functional evidence only, no timing.
 *
 * The blender of this app calls ce_blend on buffers in RAM. The expected
 * pixels are worked out here from the blend's definition, without the library.
 * The expected status codes are those of the header and of
 * docs/precomposition-design.md; README.md lists what is checked.
 *
 * Output (printk, console UART):
 *   ENGINE-CHECK v1 ...   one header line
 *   CHECK name=<name> result=<ok|fail> [why=<text> got=<n> want=<n>]
 *   ENGINE-CHECK-INFO main_stack_size=<bytes> main_stack_unused=<bytes>
 *   ENGINE-CHECK-DONE status=<ok|fail> checks=<n> failed=<n>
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
#define PLANE_ID 10u

/* Sizes in pixels. The strides are larger than the widths, and guard words lie
 * before and after each surface: all of them are compared too. */
#define OUT_W 96u
#define OUT_H 64u
#define DST_STRIDE 104u
#define OVER_W 40u
#define OVER_H 24u
#define OVER_STRIDE 44u
#define GUARD 64u
#define DST_WORDS (GUARD + DST_STRIDE * OUT_H + GUARD)
#define OVER_WORDS (GUARD + OVER_STRIDE * OVER_H + GUARD)

/* Two buffers of each kind: destinations 100, 101 and overlays 200, 201. */
#define SETS 2u
#define DST_ID(i) (100u + (i))
#define OVER_ID(i) (200u + (i))
#define NO_BUFFER 0u

#define MAX_OVERLAYS 2u
#define MAX_LAYERS_USED (1u + MAX_OVERLAYS)

struct memory {
	uint32_t dst[SETS][DST_WORDS];
	uint32_t over[SETS][OVER_WORDS];
};

static struct memory mem;
static struct memory snapshot;
/* What the destination in use must hold after the blend, and by how much each
 * colour channel of a word may differ from that. */
static uint32_t want_px[DST_WORDS];
static uint8_t tolerance[DST_WORDS];

static uint8_t engine_storage[CE_ENGINE_SIZE] __aligned(CE_ENGINE_ALIGN);
static ce_engine *engine;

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

/* ---- pixels --------------------------------------------------------------- */

/* xorshift32. */
static uint32_t rng = 0x1170b1e5u;

static uint32_t next(void)
{
	rng ^= rng << 13;
	rng ^= rng >> 17;
	rng ^= rng << 5;
	return rng;
}

/* A top byte of 0: every pixel the blend writes gets 0xFF there. */
static void draw_destination(uint32_t set)
{
	for (size_t i = 0; i < DST_WORDS; i++) {
		mem.dst[set][i] = next() & 0x00FFFFFFu;
	}
}

/* Premultiplied pixels (no colour above alpha), a quarter each transparent
 * and opaque; the first 16 columns of odd rows are transparent, so that the
 * coverage map has clear runs. */
static void draw_overlay(uint32_t set)
{
	for (size_t i = 0; i < OVER_WORDS; i++) {
		size_t at = i - GUARD; /* wraps in the guard, which is never read */
		uint32_t kind = next() % 4u;
		uint32_t a = kind == 0 ? 0u : kind == 1 ? 255u : 1u + next() % 254u;

		if (at / OVER_STRIDE % 2u == 1 && at % OVER_STRIDE < 16u) {
			a = 0;
		}
		mem.over[set][i] = a << 24 | (next() % (a + 1u)) << 16 |
				   (next() % (a + 1u)) << 8 | next() % (a + 1u);
	}
}

/* One pixel of s over d by the definition, in exact fractions of 255 * 65535,
 * rounded once: s * p + d * (1 - sa * p), p the plane alpha, sa the source's
 * (1 if opaque). An alpha of 0 leaves d as it is. */
static uint32_t over_px(uint32_t s, uint32_t d, uint8_t blend, uint16_t plane)
{
	const uint64_t one = 255ull * 65535ull;
	uint64_t sa = blend == CE_BLEND_OPAQUE ? 255u : s >> 24;
	uint32_t out = 0xFF000000u;

	if (sa == 0) {
		return d;
	}
	for (uint32_t shift = 0; shift < 24u; shift += 8u) {
		uint64_t sc = s >> shift & 0xFFu, dc = d >> shift & 0xFFu;
		uint64_t num = sc * plane * 255u + dc * (one - sa * plane);

		out |= (uint32_t)((2u * num + one) / (2u * one)) << shift;
	}
	return out;
}

/* Whether every channel of a is within tol of b's; the top byte exactly. */
static bool close_px(uint32_t a, uint32_t b, uint8_t tol)
{
	if (a >> 24 != b >> 24) {
		return false;
	}
	for (uint32_t shift = 0; shift < 24u; shift += 8u) {
		int32_t diff = (int32_t)(a >> shift & 0xFFu) - (int32_t)(b >> shift & 0xFFu);

		if (diff > tol || diff < -(int32_t)tol) {
			return false;
		}
	}
	return true;
}

/* The first word of the destination that is not as expected, or DST_WORDS. */
static size_t first_wrong(uint32_t set)
{
	for (size_t i = 0; i < DST_WORDS; i++) {
		if (!close_px(mem.dst[set][i], want_px[i], tolerance[i])) {
			return i;
		}
	}
	return DST_WORDS;
}

/* ---- scenes --------------------------------------------------------------- */

/* An overlay: a window of the overlay buffer, unscaled, at (x, y) of the
 * output. */
struct overlay {
	uint32_t src_x, src_y, w, h;
	int32_t x, y;
	uint16_t alpha;
	uint8_t blend;
};

struct scene {
	const char *name;
	uint32_t count;
	struct overlay over[MAX_OVERLAYS]; /* bottom first; overlay i shows OVER_ID(i) */
};

#define FULL CE_ALPHA_OPAQUE
#define PREMULT CE_BLEND_PREMULTIPLIED

/* Source window x y w h, position x y, plane alpha, blend. */
static const struct scene scenes[] = {
	{"premultiplied", 1, {{0, 0, OVER_W, OVER_H, 21, 13, FULL, PREMULT}}},
	{"opaque", 1, {{0, 0, OVER_W, OVER_H, 30, 7, FULL, CE_BLEND_OPAQUE}}},
	{"source-window", 1, {{5, 3, 29, 17, 11, 40, FULL, PREMULT}}},
	{"clip-left-top", 1, {{0, 0, OVER_W, OVER_H, -13, -5, FULL, PREMULT}}},
	{"clip-right-bottom", 1, {{0, 0, OVER_W, OVER_H, 75, 51, FULL, PREMULT}}},
	{"clip-window-opaque", 1, {{3, 2, 30, 20, -7, 50, FULL, CE_BLEND_OPAQUE}}},
	{"plane-alpha", 1, {{0, 0, OVER_W, OVER_H, 40, 20, 0x9C41, PREMULT}}},
	{"two-overlays",
	 2,
	 {{0, 0, OVER_W, OVER_H, 20, 10, FULL, PREMULT},
	  {0, 0, OVER_W, OVER_H, 37, 21, FULL, PREMULT}}},
};

/* The part of an overlay on the output, in both buffers' pixels. */
static void clip_overlay(const struct overlay *o, ce_rect *src, ce_rect *dst)
{
	int32_t x0 = MAX(o->x, 0), y0 = MAX(o->y, 0);
	int32_t x1 = MIN(o->x + (int32_t)o->w, (int32_t)OUT_W);
	int32_t y1 = MIN(o->y + (int32_t)o->h, (int32_t)OUT_H);

	*dst = (ce_rect){x0, y0, (uint32_t)(x1 - x0), (uint32_t)(y1 - y0)};
	*src = (ce_rect){(int32_t)o->src_x + x0 - o->x, (int32_t)o->src_y + y0 - o->y,
			 dst->width, dst->height};
}

/* Fills want_px and tolerance from the destination as drawn, before it is
 * blended. Every output pixel is looked up in every overlay. */
static void expect_pixels(const struct scene *sc, uint32_t set)
{
	memcpy(want_px, mem.dst[set], sizeof(want_px));
	memset(tolerance, 0, sizeof(tolerance));
	for (uint32_t i = 0; i < sc->count; i++) {
		const struct overlay *o = &sc->over[i];

		for (int32_t y = 0; y < (int32_t)OUT_H; y++) {
			for (int32_t x = 0; x < (int32_t)OUT_W; x++) {
				int32_t ox = x - o->x, oy = y - o->y;

				if (ox < 0 || oy < 0 || ox >= (int32_t)o->w ||
				    oy >= (int32_t)o->h) {
					continue;
				}
				size_t d = GUARD + (size_t)y * DST_STRIDE + (size_t)x;
				size_t s = GUARD + (o->src_y + (size_t)oy) * OVER_STRIDE +
					   o->src_x + (size_t)ox;

				want_px[d] = over_px(mem.over[i][s], want_px[d], o->blend,
						     o->alpha);
				/* The header allows 1 LSB. Without plane alpha the
				 * result is the exact value rounded to nearest. */
				tolerance[d] = o->alpha == CE_ALPHA_OPAQUE ? 0 : 1;
			}
		}
	}
}

/* ---- the backend and the blender ------------------------------------------ */

static struct {
	/* Written by the callbacks, cleared by forget_calls(). */
	uint32_t blends, blend_dst, blend_ops;
	ce_blend_op ops[MAX_OVERLAYS];
	uint32_t commits, commit_count, commit_layers, commit_output;
	uint64_t committed;
	ce_assignment assignment;
	uint32_t commit_buffer;
	size_t wrong_at_commit;
	/* Set by the scenes. */
	uint32_t set; /* the destination want_px is for */
	ce_status commit_status;
	bool latched;
	uint64_t latched_submission;
} be;

static void forget_calls(void)
{
	be.blends = 0;
	be.commits = 0;
}

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	ce_plane_caps *p = &out->planes[0];

	ARG_UNUSED(ctx);
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){
		.id = OUTPUT_ID, .width = OUT_W, .height = OUT_H, .refresh_mhz = 60000};
	out->plane_count = 1;
	p->id = PLANE_ID;
	p->kind = CE_PLANE_PRIMARY;
	p->outputs = BIT(0);
	p->formats[0] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888};
	p->formats[1] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888};
	p->format_count = 2;
	p->blend_modes = BIT(CE_BLEND_OPAQUE) | BIT(CE_BLEND_PREMULTIPLIED);
	p->transforms = BIT(CE_TRANSFORM_NORMAL);
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			  size_t count)
{
	ARG_UNUSED(ctx);
	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	return count <= 1 ? CE_OK : CE_ERR_BACKEND_REJECTED;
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
	if (count > 0) {
		be.assignment = assignments[0];
		be.commit_buffer = frame->layers[assignments[0].layer].buffer;
	}
	/* The blend must be complete by now. */
	be.wrong_at_commit = first_wrong(be.set);
	return be.commit_status;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	ARG_UNUSED(ctx);
	if (!be.latched) {
		return false;
	}
	be.latched = false;
	*out = (ce_backend_event){.kind = CE_BACKEND_LATCHED,
				  .output = OUTPUT_ID,
				  .submission = be.latched_submission};
	return true;
}

static int64_t be_blend(void *user, uint32_t dst, const ce_blend_op *ops, size_t op_count)
{
	static uint32_t map[OVER_H * DIV_ROUND_UP(OVER_W, 16u * 32u)];
	int64_t written = 0;

	ARG_UNUSED(user);
	be.blends++;
	be.blend_dst = dst;
	be.blend_ops = op_count;
	if (dst - DST_ID(0) >= SETS) {
		return CE_ERR_BLEND_UNKNOWN_BUFFER;
	}
	for (size_t i = 0; i < op_count; i++) {
		const ce_blend_op *op = &ops[i];

		if (i < MAX_OVERLAYS) {
			be.ops[i] = *op;
		}
		if (op->src - OVER_ID(0) >= SETS) {
			return CE_ERR_BLEND_UNKNOWN_BUFFER;
		}

		const ce_blend_surface to = {
			.pixels = &mem.dst[dst - DST_ID(0)][GUARD],
			.len = DST_STRIDE * OUT_H,
			.width = OUT_W,
			.height = OUT_H,
			.stride = DST_STRIDE,
		};
		const ce_blend_surface from = {
			.pixels = &mem.over[op->src - OVER_ID(0)][GUARD],
			.len = OVER_STRIDE * OVER_H,
			.width = OVER_W,
			.height = OVER_H,
			.stride = OVER_STRIDE,
		};
		const ce_blend_params params = {
			.dst_format = CE_FORMAT_XRGB8888,
			.src_x = (uint32_t)op->src_rect.x,
			.src_y = (uint32_t)op->src_rect.y,
			.src_width = op->src_rect.width,
			.src_height = op->src_rect.height,
			.dst_x = (uint32_t)op->dst_rect.x,
			.dst_y = (uint32_t)op->dst_rect.y,
			.alpha = op->alpha,
			.blend = op->blend,
		};
		int64_t n = ce_blend(&to, &from, &params, map, ARRAY_SIZE(map));

		if (n < 0) {
			return n;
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

/* ---- steps ---------------------------------------------------------------- */

/* A new engine with every buffer registered, none drawn yet. */
static const char *new_engine(void)
{
	const ce_blender blender = {.user = NULL, .blend = be_blend};
	const ce_buffer_info dst = {CE_MODIFIER_LINEAR, OUT_W, OUT_H, CE_FORMAT_XRGB8888};
	const ce_buffer_info over = {CE_MODIFIER_LINEAR, OVER_W, OVER_H, CE_FORMAT_ARGB8888};

	memset(&be, 0, sizeof(be));
	engine = ce_engine_init(engine_storage, sizeof(engine_storage), &backend_ops, &be);
	REQUIRE(engine != NULL, "ce_engine_init");
	REQUIRE_EQ(CE_SET_BLENDER(engine, &blender), CE_OK, "ce_set_blender");
	for (uint32_t i = 0; i < SETS; i++) {
		REQUIRE_EQ(ce_register_buffer_flags(engine, DST_ID(i), &dst,
						    CE_BUFFER_FLAG_ENGINE_WRITABLE),
			   CE_OK, "register-destination");
		REQUIRE_EQ(ce_register_buffer(engine, OVER_ID(i), &over), CE_OK,
			   "register-overlay");
		REQUIRE_EQ(ce_buffer_state(engine, DST_ID(i)), CE_BUFFER_WRITABLE,
			   "state-after-register");
	}
	return NULL;
}

/* The producers draw a whole new frame, and what it must become is noted. */
static const char *draw(const struct scene *sc, uint32_t set)
{
	REQUIRE_EQ(ce_begin_write(engine, DST_ID(set)), CE_OK, "ce_begin_write-destination");
	draw_destination(set);
	REQUIRE_EQ(ce_finish_write(engine, DST_ID(set)), CE_OK, "ce_finish_write-destination");
	for (uint32_t i = 0; i < sc->count; i++) {
		REQUIRE_EQ(ce_begin_write(engine, OVER_ID(i)), CE_OK, "ce_begin_write-overlay");
		draw_overlay(i);
		REQUIRE_EQ(ce_finish_write(engine, OVER_ID(i)), CE_OK, "ce_finish_write-overlay");
	}
	expect_pixels(sc, set);
	be.set = set;
	return NULL;
}

/* The frame of a scene: the destination over the whole output, the overlays
 * above it. */
static ce_frame frame_of(const struct scene *sc, uint32_t set, ce_layer *layers)
{
	layers[0] = (ce_layer){
		.buffer = DST_ID(set),
		.source = {0, 0, OUT_W, OUT_H},
		.destination = {0, 0, OUT_W, OUT_H},
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
	};
	for (uint32_t i = 0; i < sc->count; i++) {
		const struct overlay *o = &sc->over[i];

		layers[1 + i] = (ce_layer){
			.buffer = OVER_ID(i),
			.source = {(int32_t)o->src_x, (int32_t)o->src_y, o->w, o->h},
			.destination = {o->x, o->y, o->w, o->h},
			.z_order = 1 + (int32_t)i,
			.alpha = o->alpha,
			.blend = o->blend,
		};
	}
	return (ce_frame){.layers = layers, .layer_count = 1 + sc->count, .output = OUTPUT_ID};
}

/* The results of a present, filled with a pattern beforehand. */
static struct {
	uint64_t submission;
	ce_composition comp;
	uint32_t written;
	ce_error_info info;
} res;

#define PATTERN 0xA5

static ce_status present(const struct scene *sc, uint32_t set, uint32_t mask)
{
	ce_layer layers[MAX_LAYERS_USED];
	ce_frame frame = frame_of(sc, set, layers);

	forget_calls();
	memset(&res, PATTERN, sizeof(res));
	return ce_present_multi(engine, &frame, mask, &res.submission, &res.comp, 1, &res.written,
				&res.info);
}

/* A failed present writes only *info. */
static const char *results_untouched(void)
{
	const uint8_t *comp = (const uint8_t *)&res.comp;

	REQUIRE(res.submission == 0xA5A5A5A5A5A5A5A5ull, "submission-written-on-failure");
	REQUIRE_EQ(res.written, 0xA5A5A5A5u, "written-written-on-failure");
	for (size_t i = 0; i < sizeof(res.comp); i++) {
		REQUIRE_EQ(comp[i], PATTERN, "composition-written-on-failure");
	}
	return NULL;
}

static bool same_rect(const ce_rect *a, const ce_rect *b)
{
	return a->x == b->x && a->y == b->y && a->width == b->width && a->height == b->height;
}

/* ---- what is checked after a present that succeeded ------------------------ */

/* The composition reported, and the blender's one call. */
static const char *check_plan(const struct scene *sc, uint32_t set)
{
	REQUIRE_EQ(res.written, 1, "compositions-written");
	REQUIRE_EQ(res.comp.has_composition, 1, "has_composition");
	REQUIRE_EQ(res.comp.destination_layer, 0, "destination_layer");
	REQUIRE_EQ(res.comp.source_count, sc->count, "source_count");
	REQUIRE_EQ(res.comp.blended, BIT_MASK(sc->count) << 1, "blended-mask");
	REQUIRE_EQ(be.blends, 1, "blender-calls");
	REQUIRE_EQ(be.blend_dst, DST_ID(set), "blender-destination");
	REQUIRE_EQ(be.blend_ops, sc->count, "blender-ops");
	for (uint32_t i = 0; i < sc->count; i++) {
		const ce_blend_source *s = &res.comp.sources[i];
		const ce_blend_op *op = &be.ops[i];
		ce_rect src, dst;

		clip_overlay(&sc->over[i], &src, &dst);
		REQUIRE_EQ(s->layer, 1 + i, "source-layer");
		REQUIRE(same_rect(&s->source, &src), "source-rectangle");
		REQUIRE(same_rect(&s->destination, &dst), "destination-rectangle");
		REQUIRE_EQ(op->src, OVER_ID(i), "op-buffer");
		REQUIRE(same_rect(&op->src_rect, &src), "op-source-rectangle");
		REQUIRE(same_rect(&op->dst_rect, &dst), "op-destination-rectangle");
		REQUIRE_EQ(op->alpha, sc->over[i].alpha, "op-alpha");
		REQUIRE_EQ(op->blend, sc->over[i].blend, "op-blend");
	}
	return NULL;
}

/* Every word of the destination, padding and guards included. The number of a
 * wrong one counts from the first guard word. */
static const char *check_pixels(uint32_t set)
{
	size_t at = first_wrong(set);

	if (at < DST_WORDS) {
		printk("PIXEL word=%u x=%d y=%d got=0x%08x want=0x%08x tolerance=%u\n",
		       (unsigned int)at,
		       at < GUARD ? -1 : (int)((at - GUARD) % DST_STRIDE),
		       at < GUARD ? -1 : (int)((at - GUARD) / DST_STRIDE), mem.dst[set][at],
		       want_px[at], tolerance[at]);
	}
	REQUIRE_EQ(at, DST_WORDS, "first-wrong-word");
	return NULL;
}

/* One commit, of the blended destination on the only plane. */
static const char *check_commit(const struct scene *sc, uint32_t set)
{
	const ce_rect full = {0, 0, OUT_W, OUT_H};

	REQUIRE_EQ(be.commits, 1, "commits");
	REQUIRE_EQ(be.commit_count, 1, "planes-committed");
	REQUIRE_EQ(be.commit_layers, 1 + sc->count, "layers-in-frame");
	REQUIRE_EQ(be.commit_output, OUTPUT_ID, "output");
	REQUIRE_EQ(be.committed, res.submission, "submission");
	REQUIRE_EQ(be.assignment.layer, 0, "assigned-layer");
	REQUIRE_EQ(be.commit_buffer, DST_ID(set), "buffer-on-the-plane");
	REQUIRE_EQ(be.assignment.plane, PLANE_ID, "plane");
	REQUIRE_EQ(be.assignment.plane_index, 0, "plane-index");
	REQUIRE(same_rect(&be.assignment.source, &full), "assigned-source");
	REQUIRE(same_rect(&be.assignment.destination, &full), "assigned-destination");
	REQUIRE_EQ(be.wrong_at_commit, DST_WORDS, "wrong-word-at-the-commit");
	REQUIRE_EQ(ce_buffer_state(engine, DST_ID(set)), CE_BUFFER_SUBMITTED, "state");
	return NULL;
}

/* Takes every event: each of `released` (NO_BUFFER for none) released once,
 * and `submission` presented if `presented`; nothing else. */
static const char *check_events(bool presented, uint64_t submission, const uint32_t *released,
				size_t count)
{
	uint32_t seen = 0, want = 0;
	bool shown = false;

	for (size_t i = 0; i < count; i++) {
		want |= released[i] == NO_BUFFER ? 0 : BIT(i);
	}
	for (;;) {
		ce_event ev;
		int32_t rc = ce_poll_event(engine, &ev);
		uint32_t bit = 0;

		if (rc == 0) {
			break;
		}
		REQUIRE_EQ(rc, 1, "ce_poll_event");
		if (ev.kind == CE_EVENT_PRESENTED) {
			REQUIRE(presented && !shown, "presented-not-expected");
			REQUIRE_EQ(ev.output, OUTPUT_ID, "presented-output");
			REQUIRE_EQ(ev.submission, submission, "presented-submission");
			shown = true;
			continue;
		}
		REQUIRE_EQ(ev.kind, CE_EVENT_RELEASED, "event-kind");
		for (size_t i = 0; i < count; i++) {
			bit |= ev.buffer == released[i] ? BIT(i) : 0;
		}
		REQUIRE((bit & want & ~seen) != 0, "release-not-expected");
		seen |= bit;
	}
	REQUIRE_EQ(shown, presented, "presented");
	REQUIRE_EQ(seen, want, "releases");
	return NULL;
}

/* The overlays are free once blended, before the latch, and nothing is said to
 * be on screen. */
static const char *check_released_overlays(const struct scene *sc)
{
	uint32_t ids[MAX_OVERLAYS] = {OVER_ID(0), sc->count > 1 ? OVER_ID(1) : NO_BUFFER};

	PROPAGATE(check_events(false, 0, ids, ARRAY_SIZE(ids)));
	for (uint32_t i = 0; i < sc->count; i++) {
		REQUIRE_EQ(ce_buffer_state(engine, OVER_ID(i)), CE_BUFFER_READY, "overlay-state");
	}
	return NULL;
}

/* The display latches the submission: it is on screen, and the destination
 * shown before (NO_BUFFER for none) is released. */
static const char *check_latch(uint32_t set, uint32_t previous)
{
	be.latched_submission = be.committed;
	be.latched = true;
	PROPAGATE(check_events(true, be.committed, &previous, 1));
	REQUIRE_EQ(ce_buffer_state(engine, DST_ID(set)), CE_BUFFER_SCANNING, "state");
	if (previous != NO_BUFFER) {
		REQUIRE_EQ(ce_buffer_state(engine, previous), CE_BUFFER_READY, "previous-state");
	}
	return NULL;
}

/* A present that must succeed, up to the latch. */
static void check_shown(const char *name, const struct scene *sc, uint32_t set)
{
	ce_status rc = present(sc, set, CE_COMPOSE_MASK_ALL);

	why_got = rc;
	why_want = CE_OK;
	report(name, "present", rc == CE_OK ? NULL : "ce_present_multi");
	report(name, "plan", check_plan(sc, set));
	report(name, "pixels", check_pixels(set));
	report(name, "commit", check_commit(sc, set));
	report(name, "overlays-released", check_released_overlays(sc));
}

/* A present that must be refused with `status` before anything happens. */
static const char *refused(const struct scene *sc, uint32_t set, uint32_t mask, ce_status status,
			   uint32_t info_buffer)
{
	int32_t states[2 * SETS];

	memcpy(&snapshot, &mem, sizeof(mem));
	for (uint32_t i = 0; i < SETS; i++) {
		states[2 * i] = ce_buffer_state(engine, DST_ID(i));
		states[2 * i + 1] = ce_buffer_state(engine, OVER_ID(i));
	}
	REQUIRE_EQ(present(sc, set, mask), status, "ce_present_multi");
	REQUIRE_EQ(res.info.status, status, "info-status");
	if (info_buffer != NO_BUFFER) {
		REQUIRE_EQ(res.info.buffer, info_buffer, "info-buffer");
	}
	REQUIRE_EQ(be.blends, 0, "blender-calls");
	REQUIRE_EQ(be.commits, 0, "commits");
	REQUIRE(memcmp(&snapshot, &mem, sizeof(mem)) == 0, "a-pixel-changed");
	PROPAGATE(results_untouched());
	for (uint32_t i = 0; i < SETS; i++) {
		REQUIRE_EQ(ce_buffer_state(engine, DST_ID(i)), states[2 * i],
			   "destination-state-changed");
		REQUIRE_EQ(ce_buffer_state(engine, OVER_ID(i)), states[2 * i + 1],
			   "overlay-state-changed");
	}
	return NULL;
}

/* ---- the runs ------------------------------------------------------------- */

/* Every scene in turn on one engine, the two destinations used alternately. */
static void run_scenes(void)
{
	report("scenes", "setup", new_engine());
	for (size_t i = 0; i < ARRAY_SIZE(scenes); i++) {
		const struct scene *sc = &scenes[i];
		uint32_t set = i % SETS;

		report(sc->name, "draw", draw(sc, set));
		if (IS_ENABLED(CONFIG_ENGINE_CHECK_WRONG_PIXEL) && i == 0) {
			size_t at = 0;

			/* The first pixel the blend writes: its top byte is set. */
			while (want_px[at] >> 24 == 0) {
				at++;
			}
			want_px[at] ^= 1u;
		}
		check_shown(sc->name, sc, set);
		report(sc->name, "latch",
		       check_latch(set, i == 0 ? NO_BUFFER : DST_ID((set + 1) % SETS)));
	}
}

/* A present while the one before it has not latched, then after the latch. */
static void run_pending(void)
{
	const struct scene *sc = &scenes[0];

	report("pending", "setup", new_engine());
	report("pending", "draw-first", draw(sc, 0));
	check_shown("pending-first", sc, 0);

	report("pending", "draw-second", draw(sc, 1));
	report("pending", "second-refused",
	       refused(sc, 1, CE_COMPOSE_MASK_ALL, CE_ERR_BUSY, NO_BUFFER));
	/* The destination that is waiting for its latch. */
	report("pending", "same-destination-refused",
	       refused(sc, 0, CE_COMPOSE_MASK_ALL, CE_ERR_BUSY, NO_BUFFER));
	report("pending", "no-event", check_events(false, 0, NULL, 0));

	/* forget_calls keeps be.committed: still the first frame's. */
	report("pending", "latch", check_latch(0, NO_BUFFER));
	check_shown("after-latch", sc, 1);
	report("after-latch", "latch", check_latch(1, DST_ID(0)));
}

/* Buffers still being drawn, or waiting for a readiness token. */
static void run_not_ready(void)
{
	const struct scene *sc = &scenes[0];
	const uint64_t token = 7;

	report("not-ready", "setup", new_engine());
	report("not-ready", "draw", draw(sc, 0));

	why_got = ce_begin_write(engine, OVER_ID(0));
	why_want = CE_OK;
	report("not-ready", "overlay-reopened", why_got == CE_OK ? NULL : "ce_begin_write");
	report("not-ready", "overlay-being-drawn",
	       refused(sc, 0, CE_COMPOSE_MASK_ALL, CE_ERR_BUFFER_NOT_READY, OVER_ID(0)));

	why_got = ce_finish_write_ready(engine, OVER_ID(0), token);
	report("not-ready", "overlay-given-token",
	       why_got == CE_OK ? NULL : "ce_finish_write_ready");
	report("not-ready", "overlay-token-pending",
	       refused(sc, 0, CE_COMPOSE_MASK_ALL, CE_ERR_BUFFER_NOT_READY, OVER_ID(0)));

	why_got = ce_readiness_signalled(engine, token);
	why_want = 1;
	report("not-ready", "overlay-signalled", why_got == 1 ? NULL : "ce_readiness_signalled");

	/* DST_ID(1) was registered and never drawn. */
	report("not-ready", "destination-never-drawn",
	       refused(sc, 1, CE_COMPOSE_MASK_ALL, CE_ERR_BUFFER_NOT_READY, DST_ID(1)));

	/* The refusals cost nothing: the first frame, now complete, is shown. */
	check_shown("ready", sc, 0);
	report("ready", "latch", check_latch(0, NO_BUFFER));
}

/* The overlay is not in the compose mask: no plane is left for it. */
static void run_no_mask(void)
{
	report("no-mask", "setup", new_engine());
	report("no-mask", "draw", draw(&scenes[0], 0));
	report("no-mask", "refused", refused(&scenes[0], 0, 0, CE_ERR_NO_PLANE, NO_BUFFER));
}

static const char *check_commit_failed(uint32_t set)
{
	be.commit_status = CE_ERR_BACKEND_BUSY;

	ce_status rc = present(&scenes[0], set, CE_COMPOSE_MASK_ALL);

	be.commit_status = CE_OK;
	REQUIRE_EQ(rc, CE_ERR_BACKEND_BUSY, "ce_present_multi");
	REQUIRE_EQ(res.info.status, CE_ERR_BACKEND_BUSY, "info-status");
	REQUIRE_EQ(be.blends, 1, "blender-calls");
	REQUIRE_EQ(be.commits, 1, "commits");
	PROPAGATE(results_untouched());
	REQUIRE_EQ(ce_buffer_state(engine, DST_ID(set)), CE_BUFFER_READY, "state");
	return check_pixels(set);
}

static const char *check_retry(uint32_t set)
{
	REQUIRE_EQ(present(&scenes[0], set, CE_COMPOSE_MASK_ALL), CE_OK, "ce_present_multi");
	REQUIRE_EQ(be.blends, 0, "blender-calls");
	REQUIRE_EQ(res.written, 1, "compositions-written");
	PROPAGATE(check_pixels(set));
	return check_commit(&scenes[0], set);
}

/* The backend refuses a commit after the blend: a retry must not blend twice,
 * and another frame must not blend over the result. */
static void run_commit_failure(void)
{
	report("commit-failure", "setup", new_engine());
	report("commit-failure", "draw", draw(&scenes[0], 0));
	report("commit-failure", "blended-once", check_commit_failed(0));
	report("commit-failure", "other-frame-refused",
	       refused(&scenes[1], 0, CE_COMPOSE_MASK_ALL, CE_ERR_ALREADY_BLENDED, DST_ID(0)));
	report("commit-failure", "retry-not-blended-again", check_retry(0));
	report("commit-failure", "overlays-released", check_released_overlays(&scenes[0]));
	report("commit-failure", "latch", check_latch(0, NO_BUFFER));
}

static const char *check_stack(void)
{
	size_t unused = 0;

	REQUIRE_EQ(k_thread_stack_space_get(k_current_get(), &unused), 0,
		   "k_thread_stack_space_get");
	printk("ENGINE-CHECK-INFO main_stack_size=%d main_stack_unused=%u\n",
	       CONFIG_MAIN_STACK_SIZE, (unsigned int)unused);
	REQUIRE(unused > 0, "stack-used-up");
	return NULL;
}

int main(void)
{
	bool abi = CE_ABI_CHECK();
	bool abi_precompose = CE_ABI_CHECK_PRECOMPOSE();
	bool abi_blend = CE_ABI_CHECK_BLEND();

	printk("ENGINE-CHECK v1 app=mps2_an500_engine_check board=%s output=%ux%u wrong_pixel=%d\n",
	       CONFIG_BOARD_TARGET, OUT_W, OUT_H, IS_ENABLED(CONFIG_ENGINE_CHECK_WRONG_PIXEL));
	why_got = 0;
	why_want = 1;
	report("abi", "engine", abi ? NULL : "CE_ABI_CHECK");
	report("abi", "precompose", abi_precompose ? NULL : "CE_ABI_CHECK_PRECOMPOSE");
	report("abi", "blend", abi_blend ? NULL : "CE_ABI_CHECK_BLEND");
	/* If the structures differ, the library must not be called. */
	if (failed == 0) {
		run_scenes();
		run_pending();
		run_not_ready();
		run_no_mask();
		run_commit_failure();
	}
	report("main", "stack", check_stack());
	printk("ENGINE-CHECK-DONE status=%s checks=%u failed=%u\n", failed == 0 ? "ok" : "fail",
	       checks, failed);
	return 0;
}
