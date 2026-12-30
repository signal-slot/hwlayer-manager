/*
 * Cases and expected results of the RT1170 blend check.
 *
 * crates/composition-ffi/tests/blend_check_vectors.rs parses this file,
 * recomputes every row with the same PRNG through composition-blend and
 * compares count and CRC. Keep each row one brace group of the fields of
 * struct blend_check_case in their order; the parser knows no macros other
 * than the CE_FORMAT_* and CE_BLEND_* names used here.
 *
 * Include composition_engine.h first.
 */
#ifndef RT1170_BLEND_CHECK_VECTORS_H
#define RT1170_BLEND_CHECK_VECTORS_H

#include <stdint.h>

/* Seed of the xorshift32 that fills every case's source, then destination. */
#define BLEND_CHECK_SEED 0x1170B1E5u

/* No surface of a case is larger than this, in pixels and words per row. */
#define BLEND_CHECK_MAX_SIDE 64u
#define BLEND_CHECK_MAX_STRIDE 80u

struct blend_check_case {
	const char *name;
	uint32_t dst_format;
	uint8_t blend;
	uint16_t alpha;                /* plane alpha */
	uint8_t use_map;               /* pass a coverage map to ce_blend */
	uint8_t subset;                /* also run in DTCM and OCRAM */
	uint32_t dst_w, dst_h, dst_stride;
	uint32_t src_w, src_h, src_stride;
	uint32_t src_x, src_y, src_width, src_height;
	uint32_t dst_x, dst_y;
	uint32_t count;                /* expected return of ce_blend */
	uint32_t crc;                  /* expected CRC-32 of dst_h * dst_stride words */
};

/* name, format, blend, alpha, use_map, subset, dst w h stride, src w h stride,
 * src rect x y w h, dst x y, count, crc */
static const struct blend_check_case blend_check_cases[] = {
	{"op-xr-a100", CE_FORMAT_XRGB8888, CE_BLEND_OPAQUE, 0xFFFF, 0, 1, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0xDDC172E5},
	{"op-xr-a50", CE_FORMAT_XRGB8888, CE_BLEND_OPAQUE, 0x8000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x520E7FDC},
	{"op-xr-a0", CE_FORMAT_XRGB8888, CE_BLEND_OPAQUE, 0x0000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x0D2CE569},
	{"op-ar-a100", CE_FORMAT_ARGB8888, CE_BLEND_OPAQUE, 0xFFFF, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0xDDC172E5},
	{"op-ar-a50", CE_FORMAT_ARGB8888, CE_BLEND_OPAQUE, 0x8000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x40FD49D0},
	{"op-ar-a0", CE_FORMAT_ARGB8888, CE_BLEND_OPAQUE, 0x0000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x6341408C},
	{"pm-xr-a100", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x9D053697},
	{"pm-xr-a50", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0x8000, 1, 1, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0xDF9C6C33},
	{"pm-xr-a0", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0x0000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x49DC15A9},
	{"pm-ar-a100", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 1, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0x690FD791},
	{"pm-ar-a50", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0x8000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0xA44AE897},
	{"pm-ar-a0", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0x0000, 1, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0x6341408C},
	{"cv-xr-a100", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0xFFFF, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x7A063273},
	{"cv-xr-a50", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0x8000, 1, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0xC6E221C1},
	{"cv-xr-a0", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0x0000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x49DC15A9},
	{"cv-ar-a100", CE_FORMAT_ARGB8888, CE_BLEND_COVERAGE, 0xFFFF, 1, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0x8E0CD375},
	{"cv-ar-a50", CE_FORMAT_ARGB8888, CE_BLEND_COVERAGE, 0x8000, 0, 1, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0xBD34A565},
	{"cv-ar-a0", CE_FORMAT_ARGB8888, CE_BLEND_COVERAGE, 0x0000, 1, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0x6341408C},
	{"pm-xr-a100-map", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 1, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0x9D053697},
	{"cv-xr-a100-map", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0xFFFF, 1, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1152, 0x7A063273},
	{"pm-xr-a50-nomap", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0x8000, 0, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0xDF9C6C33},
	{"op-ar-a50-map", CE_FORMAT_ARGB8888, CE_BLEND_OPAQUE, 0x8000, 1, 0, 64, 48, 64, 48, 32, 48, 0, 0, 48, 32, 8, 6, 1536, 0x40FD49D0},
	{"pm-ar-64x64-map", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 0, 64, 64, 64, 64, 64, 64, 0, 0, 64, 64, 0, 0, 3168, 0x901B6778},
	{"stride-op-xr", CE_FORMAT_XRGB8888, CE_BLEND_OPAQUE, 0xFFFF, 0, 0, 48, 32, 64, 32, 24, 40, 0, 0, 32, 24, 5, 3, 768, 0x15B79527},
	{"stride-pm-ar-map", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0x8000, 1, 1, 61, 40, 80, 45, 30, 57, 0, 0, 45, 30, 9, 7, 990, 0x0C2A0A96},
	{"stride-cv-xr", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0xFFFF, 0, 0, 33, 20, 47, 31, 18, 39, 0, 0, 31, 18, 1, 1, 558, 0xB7991C36},
	{"inner-pm-xr-map", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 0, 64, 48, 72, 64, 48, 70, 7, 5, 41, 29, 11, 9, 824, 0x997A9466},
	{"clip-dst-right", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 0, 48, 48, 56, 40, 24, 40, 0, 0, 40, 24, 29, 5, 352, 0x19452D12},
	{"clip-dst-bottom", CE_FORMAT_ARGB8888, CE_BLEND_COVERAGE, 0xFFFF, 0, 0, 48, 32, 52, 32, 30, 32, 0, 0, 32, 30, 6, 19, 416, 0xD30B6C66},
	{"clip-dst-corner", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0x8000, 1, 1, 40, 30, 44, 48, 40, 50, 0, 0, 48, 40, 23, 17, 152, 0xF9C9F4D9},
	{"clip-src-right", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0x8000, 1, 0, 64, 40, 64, 40, 24, 48, 27, 0, 64, 24, 3, 4, 202, 0x606D4BD8},
	{"clip-src-bottom", CE_FORMAT_ARGB8888, CE_BLEND_OPAQUE, 0xFFFF, 0, 0, 48, 48, 48, 32, 28, 36, 0, 17, 32, 64, 4, 2, 352, 0x11582B89},
	{"clip-src-corner", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 0, 0, 48, 48, 50, 36, 36, 38, 21, 19, 64, 64, 10, 12, 255, 0xD66A5796},
	{"edge-left-top", CE_FORMAT_ARGB8888, CE_BLEND_COVERAGE, 0xFFFF, 1, 0, 32, 32, 40, 48, 48, 52, 13, 11, 30, 28, 0, 0, 691, 0x1121C0E6},
	{"clip-dst-all", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 1, 31, 23, 37, 64, 64, 64, 3, 2, 61, 62, 0, 0, 567, 0xDD07A783},
	{"empty-right-of-dst", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 0, 32, 32, 40, 16, 16, 16, 0, 0, 16, 16, 32, 4, 0, 0x71BBE2C3},
	{"empty-below-dst", CE_FORMAT_XRGB8888, CE_BLEND_OPAQUE, 0xFFFF, 0, 0, 32, 32, 32, 16, 16, 16, 0, 0, 16, 16, 4, 32, 0, 0xE4EC3B94},
	{"empty-outside-src", CE_FORMAT_ARGB8888, CE_BLEND_COVERAGE, 0xFFFF, 1, 0, 32, 32, 32, 16, 16, 16, 16, 0, 8, 8, 4, 4, 0, 0xE4EC3B94},
	{"empty-rect", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 0, 0, 32, 32, 32, 16, 16, 16, 3, 3, 0, 5, 4, 4, 0, 0xE4EC3B94},
	{"run-1x1", CE_FORMAT_ARGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 0, 8, 4, 8, 1, 1, 1, 0, 0, 1, 1, 3, 2, 1, 0x5A7C966F},
	{"run-17x3-map", CE_FORMAT_XRGB8888, CE_BLEND_COVERAGE, 0xFFFF, 1, 0, 24, 8, 24, 17, 3, 17, 0, 0, 17, 3, 4, 2, 50, 0x599A71A9},
	{"run-33x5-map", CE_FORMAT_XRGB8888, CE_BLEND_PREMULTIPLIED, 0xFFFF, 1, 0, 40, 8, 40, 33, 5, 33, 0, 0, 33, 5, 5, 1, 116, 0xA59CAED2},
};

#endif
