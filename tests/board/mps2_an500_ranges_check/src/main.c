/*
 * Check of ce_blend_touched_ranges (crates/composition-ffi/include/
 * composition_engine.h) against what ce_blend does, on a Cortex-M7 build.
 * Functional evidence only, no timing.
 *
 * Each case blends over a destination with a coverage map (one case without),
 * asks for the ranges with the same arguments and map words, and checks:
 *   - ce_blend's count is the number of pixels the header's rules select
 *     (the clipped rectangle; with a map, its source runs of 16 pixels that
 *     hold a non-zero alpha), and exactly the selected pixels with a non-zero
 *     alpha (all of them, if opaque) changed, no other word of the buffer;
 *   - every changed byte lies in a reported range;
 *   - every range stays in the clipped rectangle's rows and columns;
 *   - the ranges are exactly the maximal byte spans of the selected pixels:
 *     ascending, apart (adjacent spans merged), this many;
 *   - for every smaller capacity, the same ranges with the last one widened
 *     to the end of the last span; for capacity 0, a refusal, or 0 if the
 *     rectangle is clipped to nothing; for a larger one, the same ranges;
 *   - entries beyond the returned number and the destination are not written
 *     by ce_blend_touched_ranges;
 *   - ranges asked without the map cover the blend made with it.
 *
 * Output (printk, console UART):
 *   RANGES-CHECK v1 ...   one header line
 *   CASE name=<name> written=<pixels> changed=<bytes> ranges=<n>
 *        capacities=<n> result=<ok|fail> [why=<text> at=<number>]
 *   RANGES-DONE status=<ok|fail> cases=<n> failed=<n>
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "composition_engine.h"

/* Words of each buffer: the largest surface used, and guard words after it. */
#define BUF_WORDS 4096u
#define MAP_WORDS 64u
/* More than any case's number of ranges. */
#define MAX_RANGES 64u
#define UNSET_OFFSET ((size_t)-1)
#define UNSET_LENGTH ((size_t)0x5a5a)

static uint32_t dst_buf[BUF_WORDS];
static uint32_t before_buf[BUF_WORDS];
/* The destination as ce_blend left it. */
static uint32_t blended_buf[BUF_WORDS];
static uint32_t src_buf[BUF_WORDS];
static uint32_t map_buf[MAP_WORDS];
/* Per destination word: whether ce_blend is to write it, and whether that
 * changes it (a transparent pixel of a covered run keeps its value). */
static uint8_t selected[BUF_WORDS];
#define WRITTEN 1u
#define CHANGES 2u

enum source_fill {
	FILL_DENSE,  /* every pixel has a non-zero alpha */
	FILL_SPARSE, /* most runs of 16 transparent, some with a single pixel */
	FILL_CLEAR,  /* every alpha 0 */
};

struct check_case {
	const char *name;
	uint32_t dst_w, dst_h, dst_stride;
	uint32_t src_w, src_h, src_stride;
	uint32_t src_x, src_y, src_width, src_height;
	uint32_t dst_x, dst_y;
	uint8_t blend;
	uint8_t fill;
	bool use_map;
};

#define OPAQUE CE_BLEND_OPAQUE
#define PREMULT CE_BLEND_PREMULTIPLIED
#define MAX32 UINT32_MAX

/* name, dst w h stride, src w h stride, source rect x y w h, dst x y,
 * blend, fill, map */
static const struct check_case cases[] = {
	/* Full rows without padding: the rows merge into one range. */
	{"opaque-full", 64, 8, 64, 64, 8, 64, 0, 0, 64, 8, 0, 0, OPAQUE, FILL_DENSE, true},
	{"opaque-inner", 96, 12, 96, 64, 8, 64, 0, 0, 64, 8, 5, 2, OPAQUE, FILL_CLEAR, true},
	{"premult-sparse", 160, 8, 160, 160, 8, 160, 0, 0, 160, 8, 0, 0, PREMULT, FILL_SPARSE,
	 true},
	{"coverage-sparse", 180, 10, 180, 160, 8, 160, 0, 0, 160, 8, 7, 1, CE_BLEND_COVERAGE,
	 FILL_SPARSE, true},
	{"no-coverage", 80, 8, 80, 80, 8, 80, 0, 0, 80, 8, 0, 0, PREMULT, FILL_CLEAR, true},
	{"null-map", 96, 8, 100, 80, 6, 80, 0, 0, 80, 6, 9, 1, PREMULT, FILL_SPARSE, false},
	/* Coordinates are unsigned: at the left and top edges a rectangle can
	 * only be flush, with the source window starting inside a run. */
	{"edge-left-flush", 100, 8, 100, 96, 8, 96, 21, 0, 75, 8, 0, 0, PREMULT, FILL_SPARSE,
	 true},
	{"edge-top-flush", 100, 8, 100, 96, 10, 96, 0, 3, 96, 7, 0, 0, PREMULT, FILL_SPARSE, true},
	{"clip-dst-right", 100, 8, 100, 96, 4, 96, 0, 0, 96, 4, 53, 2, PREMULT, FILL_SPARSE, true},
	{"clip-dst-bottom", 100, 8, 100, 64, 6, 64, 0, 0, 64, 6, 11, 5, PREMULT, FILL_SPARSE,
	 true},
	{"clip-src-right", 160, 8, 160, 90, 4, 96, 40, 0, 100, 4, 3, 1, PREMULT, FILL_SPARSE,
	 true},
	{"clip-src-bottom", 100, 16, 100, 64, 6, 64, 0, 4, 64, 100, 2, 3, PREMULT, FILL_SPARSE,
	 true},
	{"clip-all-huge-size", 70, 6, 73, 90, 9, 91, 5, 2, MAX32, MAX32, 6, 1, PREMULT,
	 FILL_SPARSE, true},
	{"outside-dst-right", 64, 8, 64, 48, 4, 48, 0, 0, 48, 4, 64, 0, PREMULT, FILL_DENSE, true},
	{"outside-dst-bottom", 64, 8, 64, 48, 4, 48, 0, 0, 48, 4, 0, 8, PREMULT, FILL_DENSE, true},
	{"outside-dst-max", 64, 8, 64, 48, 4, 48, 0, 0, 48, 4, MAX32, MAX32, PREMULT, FILL_DENSE,
	 true},
	{"outside-src-right", 64, 8, 64, 48, 4, 48, 48, 0, 48, 4, 0, 0, PREMULT, FILL_DENSE, true},
	{"outside-src-bottom", 64, 8, 64, 48, 4, 48, 0, 4, 48, 4, 0, 0, PREMULT, FILL_DENSE, true},
	{"outside-src-max", 64, 8, 64, 48, 4, 48, MAX32, MAX32, MAX32, MAX32, 0, 0, PREMULT,
	 FILL_DENSE, true},
	{"empty-rect", 64, 8, 64, 48, 4, 48, 0, 0, 0, 4, 0, 0, PREMULT, FILL_DENSE, true},
	{"width-45", 45, 7, 45, 45, 7, 45, 0, 0, 45, 7, 0, 0, PREMULT, FILL_SPARSE, true},
	{"width-17-opaque", 40, 6, 40, 17, 5, 17, 0, 0, 17, 5, 13, 1, OPAQUE, FILL_DENSE, true},
	{"stride-larger", 64, 8, 79, 64, 8, 71, 0, 0, 64, 8, 0, 0, PREMULT, FILL_SPARSE, true},
	{"stride-larger-opaque", 64, 8, 79, 64, 8, 71, 0, 0, 64, 8, 0, 0, OPAQUE, FILL_DENSE,
	 true},
	/* A source window narrower than the source, blended without a map. */
	{"window-null-map", 100, 8, 100, 96, 8, 96, 10, 1, 50, 5, 7, 2, PREMULT, FILL_SPARSE,
	 false},
	{"window-opaque", 100, 8, 100, 96, 8, 96, 10, 1, 50, 5, 7, 2, OPAQUE, FILL_DENSE, true},
	/* Over 512 pixels: the map has a second word per row. */
	{"two-map-words", 600, 4, 600, 600, 4, 600, 0, 0, 600, 4, 0, 0, PREMULT, FILL_SPARSE,
	 true},
};

/* xorshift32. */
static uint32_t next(uint32_t *state)
{
	uint32_t x = *state;

	x ^= x << 13;
	x ^= x >> 17;
	x ^= x << 5;
	*state = x;
	return x;
}

/* Fills the whole buffer, padding included. Sparse: by the run of 16 pixels
 * of a row, one in four dense, one in four with one pixel of non-zero alpha,
 * half transparent (with colour bits set). */
static void fill_source(const struct check_case *c, uint32_t *state)
{
	uint32_t run = 0, only = 0;

	for (size_t i = 0; i < BUF_WORDS; i++) {
		uint32_t x = (uint32_t)(i % c->src_stride);
		uint32_t v = next(state) & 0x00FFFFFFu;

		if (x % 16u == 0) {
			run = next(state) % 4u;
			only = next(state) % 16u;
		}
		if (c->fill == FILL_DENSE || (c->fill == FILL_SPARSE &&
					      (run == 0 || (run == 1 && x % 16u == only)))) {
			v |= (1u + next(state) % 255u) << 24;
		}
		src_buf[i] = v;
	}
}

/* The clipped rectangle in destination pixels; empty if x1 <= x0 or y1 <= y0. */
struct window {
	uint64_t x0, y0, x1, y1;
};

static struct window clip(const struct check_case *c)
{
	uint64_t right = MIN((uint64_t)c->src_x + c->src_width, c->src_w);
	uint64_t bottom = MIN((uint64_t)c->src_y + c->src_height, c->src_h);
	uint64_t w = right > c->src_x ? right - c->src_x : 0;
	uint64_t h = bottom > c->src_y ? bottom - c->src_y : 0;
	struct window win = {
		.x0 = c->dst_x,
		.y0 = c->dst_y,
		.x1 = MIN((uint64_t)c->dst_x + w, c->dst_w),
		.y1 = MIN((uint64_t)c->dst_y + h, c->dst_h),
	};

	if (win.x1 <= win.x0 || win.y1 <= win.y0) {
		win = (struct window){0};
	}
	return win;
}

/* Whether the run of 16 source pixels holding (x, y) has a non-zero alpha. */
static bool run_covered(const struct check_case *c, uint32_t x, uint32_t y)
{
	uint32_t x0 = x - x % 16u;

	for (uint32_t i = x0; i < x0 + 16u && i < c->src_w; i++) {
		if (src_buf[(size_t)y * c->src_stride + i] >> 24 != 0) {
			return true;
		}
	}
	return false;
}

/* Marks the pixels to be written; returns their number. */
static int64_t select_pixels(const struct check_case *c, struct window win, bool mapped)
{
	int64_t n = 0;

	memset(selected, 0, sizeof(selected));
	for (uint64_t y = win.y0; y < win.y1; y++) {
		for (uint64_t x = win.x0; x < win.x1; x++) {
			uint32_t sx = (uint32_t)(x - c->dst_x + c->src_x);
			uint32_t sy = (uint32_t)(y - c->dst_y + c->src_y);

			if (!mapped || run_covered(c, sx, sy)) {
				bool changes = c->blend == CE_BLEND_OPAQUE ||
					       src_buf[(size_t)sy * c->src_stride + sx] >> 24 != 0;

				selected[(size_t)y * c->dst_stride + (size_t)x] =
					WRITTEN | (changes ? CHANGES : 0u);
				n++;
			}
		}
	}
	return n;
}

/* The maximal spans of selected words, as byte ranges; their number, or
 * MAX_RANGES + 1 if there are more than out holds. */
static size_t expected_ranges(ce_blend_range *out)
{
	size_t n = 0;

	for (size_t i = 0; i < BUF_WORDS; i++) {
		if (!selected[i]) {
			continue;
		}
		if (n > 0 && out[n - 1].offset + out[n - 1].length == i * 4) {
			out[n - 1].length += 4;
		} else if (n < MAX_RANGES) {
			out[n++] = (ce_blend_range){.offset = i * 4, .length = 4};
		} else {
			return MAX_RANGES + 1;
		}
	}
	return n;
}

static const char *why;
static size_t where;

static bool fail(const char *text, size_t at)
{
	why = text;
	where = at;
	return false;
}

static bool in_ranges(const ce_blend_range *r, size_t n, size_t byte)
{
	for (size_t i = 0; i < n; i++) {
		if (byte >= r[i].offset && byte - r[i].offset < r[i].length) {
			return true;
		}
	}
	return false;
}

/* Every changed byte of the buffer lies in one of the ranges. */
static bool changes_covered(const ce_blend_range *r, size_t n)
{
	const uint8_t *now = (const uint8_t *)blended_buf;
	const uint8_t *was = (const uint8_t *)before_buf;

	for (size_t i = 0; i < sizeof(blended_buf); i++) {
		if (now[i] != was[i] && !in_ranges(r, n, i)) {
			return fail("changed-byte-in-no-range", i);
		}
	}
	return true;
}

/* Every byte of the ranges is a pixel of the clipped rectangle. */
static bool in_window(const struct check_case *c, struct window win, const ce_blend_range *r,
		      size_t n)
{
	for (size_t i = 0; i < n; i++) {
		if (r[i].length == 0 || r[i].offset % 4 != 0 || r[i].length % 4 != 0) {
			return fail("range-not-whole-pixels", i);
		}
		for (size_t b = r[i].offset; b < r[i].offset + r[i].length; b += 4) {
			uint64_t x = b / 4 % c->dst_stride;
			uint64_t y = b / 4 / c->dst_stride;

			if (x < win.x0 || x >= win.x1 || y < win.y0 || y >= win.y1) {
				return fail("range-outside-rectangle", b);
			}
		}
	}
	return true;
}

/* A widened range may cover other columns, but it starts and ends on a pixel
 * of the rectangle, so it stays within its rows. */
static bool ends_in_window(const struct check_case *c, struct window win,
			   const ce_blend_range *r)
{
	size_t ends[2] = {r->offset / 4, (r->offset + r->length) / 4 - 1};

	for (size_t i = 0; i < 2; i++) {
		uint64_t x = ends[i] % c->dst_stride;
		uint64_t y = ends[i] / c->dst_stride;

		if (x < win.x0 || x >= win.x1 || y < win.y0 || y >= win.y1) {
			return fail("widened-range-leaves-rows", ends[i]);
		}
	}
	return true;
}

struct result {
	int64_t written;
	size_t changed;
	size_t ranges;
	size_t capacities;
};

static bool run_case(const struct check_case *c, uint32_t seed, struct result *res)
{
	static ce_blend_range want[MAX_RANGES];
	static ce_blend_range got[MAX_RANGES];
	uint32_t state = seed;
	size_t dst_words = (size_t)(c->dst_h - 1) * c->dst_stride + c->dst_w;
	size_t src_words = (size_t)(c->src_h - 1) * c->src_stride + c->src_w;
	size_t map_words = c->use_map ? ce_blend_map_words(c->src_w, c->src_h) : 0;
	uint32_t *map = c->use_map ? map_buf : NULL;

	if (dst_words > BUF_WORDS || src_words > BUF_WORDS || map_words > MAP_WORDS) {
		return fail("case-too-large", dst_words);
	}

	fill_source(c, &state);
	for (size_t i = 0; i < BUF_WORDS; i++) {
		/* A top byte of 0: a written XRGB8888 pixel always changes. */
		dst_buf[i] = next(&state) & 0x00FFFFFFu;
	}
	memcpy(before_buf, dst_buf, sizeof(dst_buf));
	/* Stale bits for ce_blend to overwrite. */
	memset(map_buf, 0xA5, sizeof(map_buf));

	ce_blend_surface dst = {
		.pixels = dst_buf,
		.len = dst_words,
		.width = c->dst_w,
		.height = c->dst_h,
		.stride = c->dst_stride,
	};
	ce_blend_surface src = {
		.pixels = src_buf,
		.len = src_words,
		.width = c->src_w,
		.height = c->src_h,
		.stride = c->src_stride,
	};
	ce_blend_params params = {
		.dst_format = CE_FORMAT_XRGB8888,
		.src_x = c->src_x,
		.src_y = c->src_y,
		.src_width = c->src_width,
		.src_height = c->src_height,
		.dst_x = c->dst_x,
		.dst_y = c->dst_y,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = c->blend,
	};
	struct window win = clip(c);
	bool mapped = c->use_map && c->blend != CE_BLEND_OPAQUE;
	int64_t pixels = select_pixels(c, win, mapped);
	size_t n = expected_ranges(want);

	if (n > MAX_RANGES) {
		return fail("too-many-ranges-for-the-check", n);
	}

	res->written = ce_blend(&dst, &src, &params, map, map_words);
	if (res->written != pixels) {
		return fail("count-of-ce_blend", (size_t)pixels);
	}
	memcpy(blended_buf, dst_buf, sizeof(dst_buf));
	for (size_t i = 0; i < sizeof(dst_buf); i++) {
		res->changed += ((uint8_t *)dst_buf)[i] != ((uint8_t *)before_buf)[i];
	}
	/* A pixel with a non-zero alpha (any, if opaque) changes, its top byte
	 * at least; no other word does. */
	for (size_t i = 0; i < BUF_WORDS; i++) {
		if ((dst_buf[i] != before_buf[i]) != ((selected[i] & CHANGES) != 0)) {
			return fail("changed-words-not-the-expected", i);
		}
	}

	/* Every capacity from 0 to one more than needed, and MAX_RANGES. */
	for (size_t k = 0; k <= MIN(n + 2, MAX_RANGES); k++) {
		size_t cap = k == n + 2 ? MAX_RANGES : k;
		bool empty = win.x1 <= win.x0;

		for (size_t i = 0; i < MAX_RANGES; i++) {
			got[i] = (ce_blend_range){UNSET_OFFSET, UNSET_LENGTH};
		}

		int64_t r = ce_blend_touched_ranges(&dst, &src, &params, map, map_words, got, cap);
		size_t used = MIN(n, cap);
		int64_t expected = cap == 0 && !empty ? CE_ERR_INVALID_ARGUMENT : (int64_t)used;

		res->capacities++;
		if (r != expected) {
			return fail("return-value-at-capacity", cap);
		}
		if (cap == MAX_RANGES) {
			res->ranges = (size_t)r;
		}
		for (size_t i = used; i < MAX_RANGES; i++) {
			if (got[i].offset != UNSET_OFFSET || got[i].length != UNSET_LENGTH) {
				return fail("entry-written-beyond-count", i);
			}
		}
		if (used == 0) {
			continue;
		}
		bool widened = used < n;
		size_t exact = widened ? used - 1 : used;

		for (size_t i = 0; i < exact; i++) {
			if (got[i].offset != want[i].offset || got[i].length != want[i].length) {
				return fail("range-differs-at-capacity", cap);
			}
		}
		if (!in_window(c, win, got, exact)) {
			return false;
		}
		if (widened) {
			size_t end = want[n - 1].offset + want[n - 1].length;

			if (got[exact].offset != want[exact].offset ||
			    got[exact].offset + got[exact].length != end) {
				return fail("widened-range-differs-at-capacity", cap);
			}
			if (!ends_in_window(c, win, &got[exact])) {
				return false;
			}
		}
		for (size_t i = 1; i < used; i++) {
			if (got[i].offset <= got[i - 1].offset + got[i - 1].length) {
				return fail("ranges-not-ascending-and-apart", i);
			}
		}
		if (!changes_covered(got, used)) {
			return false;
		}
	}
	if (memcmp(dst_buf, blended_buf, sizeof(dst_buf)) != 0) {
		return fail("destination-written-by-ranges-call", 0);
	}

	/* Without the map: the whole rectangle, which covers the mapped blend. */
	int64_t r = ce_blend_touched_ranges(&dst, &src, &params, NULL, 0, got, MAX_RANGES);

	if (r < 0 || !in_window(c, win, got, (size_t)r)) {
		return fail("ranges-without-map", (size_t)r);
	}
	for (size_t i = 0; i < BUF_WORDS; i++) {
		if (selected[i] && !in_ranges(got, (size_t)r, i * 4)) {
			return fail("ranges-without-map-miss-a-pixel", i);
		}
	}
	if (!changes_covered(got, (size_t)r)) {
		return false;
	}
	if (memcmp(dst_buf, blended_buf, sizeof(dst_buf)) != 0) {
		return fail("destination-written-by-ranges-call", 1);
	}
	return true;
}

int main(void)
{
	bool abi = CE_ABI_CHECK_BLEND();
	bool abi_range = CE_ABI_CHECK_BLEND_RANGE();
	unsigned int ran = 0;
	unsigned int failed = 0;

	printk("RANGES-CHECK v1 app=mps2_an500_ranges_check board=%s table=%u abi_check_blend=%d "
	       "abi_check_blend_range=%d\n",
	       CONFIG_BOARD_TARGET, (unsigned int)ARRAY_SIZE(cases), abi ? 1 : 0,
	       abi_range ? 1 : 0);
	if (!abi || !abi_range) {
		/* The structures differ: the library must not be called. */
		printk("RANGES-DONE status=fail cases=0 failed=0\n");
		return 0;
	}

	for (size_t i = 0; i < ARRAY_SIZE(cases); i++) {
		struct result res = {0};
		bool ok = run_case(&cases[i], 0x1170b1e5u + (uint32_t)i, &res);

		ran++;
		printk("CASE name=%s written=%" PRId64 " changed=%u ranges=%u capacities=%u "
		       "result=%s",
		       cases[i].name, res.written, (unsigned int)res.changed,
		       (unsigned int)res.ranges, (unsigned int)res.capacities, ok ? "ok" : "fail");
		if (!ok) {
			failed++;
			printk(" why=%s at=%u", why, (unsigned int)where);
		}
		printk("\n");
	}
	printk("RANGES-DONE status=%s cases=%u failed=%u\n", failed == 0 ? "ok" : "fail", ran,
	       failed);
	return 0;
}
