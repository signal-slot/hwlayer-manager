/*
 * libliftoff side of the cross-check (docs/libliftoff-crosscheck.md
 * sections 6 and 8).
 *
 * Reads one xcheck v1 file, installs its topology into the fake libdrm and,
 * for every frame, runs liftoff_output_apply on a fresh device, output and
 * layer set. TEST_ONLY commits are answered over a pipe (PROTOCOL.md) or by a
 * built-in responder. One "result" line is printed per frame. A file with
 * "liftoff-composition-layer on" also gets a composition layer per frame
 * (PROTOCOL.md, "Composition-layer opt-in"); with
 * "liftoff-composition-modifier <hex>" its framebuffers carry that modifier
 * (PROTOCOL.md, "Composition modifier").
 *
 * Usage: liftoff-xcheck-driver [--accept-all | --reject-all]
 *            [--request-fd N] [--answer-fd N] [--timeout-ns N] [--verbose]
 *            FILE.xcheck
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <limits.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include <drm_fourcc.h>
#include <drm_mode.h>
#include <libliftoff.h>
#include <xf86drm.h>
#include <xf86drmMode.h>

#include "xcheck_fake.h"

/* --- parsed file ---------------------------------------------------------- */

enum transform_bits {
	T_ROT0 = DRM_MODE_ROTATE_0,
	T_ROT90 = DRM_MODE_ROTATE_90,
	T_ROT180 = DRM_MODE_ROTATE_180,
	T_ROT270 = DRM_MODE_ROTATE_270,
	T_FLIP_H = DRM_MODE_REFLECT_X,
	T_FLIP_V = DRM_MODE_REFLECT_Y,
};

struct layer {
	uint32_t buffer;
	int64_t src[4];
	int64_t dst[4];
	int32_t z;
	uint32_t alpha;
	enum xc_blend blend;
	uint32_t rotation;
};

struct frame {
	char *name;
	uint32_t output;
	size_t n_layers;
	struct layer *layers;
	int line;
};

struct file {
	char *origin;
	struct xc_topology topo;
	/* Buffers of the file; topo.buffers holds them first, then (with the
	 * composition directive) one composition framebuffer per output. */
	size_t n_file_buffers;
	/* "liftoff-composition-layer on" (PROTOCOL.md): an extra libliftoff
	 * layer per frame, set as the output's composition layer. */
	bool composition;
	/* "liftoff-composition-modifier <hex>" (PROTOCOL.md): the modifier of
	 * the composition framebuffers (0: linear, the default). */
	uint64_t comp_modifier;
	bool has_comp_modifier;
	size_t n_frames;
	struct frame *frames;
};

static const char *path;
static int lineno;

static void die(const char *fmt, ...)
{
	va_list ap;
	va_start(ap, fmt);
	fprintf(stderr, "liftoff-xcheck-driver: %s:%d: ", path, lineno);
	vfprintf(stderr, fmt, ap);
	fputc('\n', stderr);
	va_end(ap);
	exit(1);
}

static void *grow(void *array, size_t n, size_t size)
{
	/* Grows by one element; arrays are small. */
	void *p = realloc(array, (n + 1) * size);
	if (!p)
		die("out of memory");
	memset((char *)p + n * size, 0, size);
	return p;
}

static uint64_t parse_u64(const char *s, const char *what)
{
	char *end;
	errno = 0;
	unsigned long long v = strtoull(s, &end, 0);
	if (errno || end == s || *end || *s == '-')
		die("bad %s '%s'", what, s);
	return v;
}

static int64_t parse_i64(const char *s, const char *what)
{
	char *end;
	errno = 0;
	long long v = strtoll(s, &end, 10);
	if (errno || end == s || *end)
		die("bad %s '%s'", what, s);
	return v;
}

static uint32_t parse_u32(const char *s, const char *what)
{
	uint64_t v = parse_u64(s, what);
	if (v > UINT32_MAX)
		die("%s '%s' out of range", what, s);
	return (uint32_t)v;
}

/* DRM fourcc string as the probe prints it ("XR24", "NV12"; shorter codes
 * are space padded, as in drm_fourcc.h). */
static uint32_t parse_fourcc(const char *s)
{
	size_t n = strlen(s);
	if (n == 0 || n > 4)
		die("bad fourcc '%s'", s);
	char c[4] = { ' ', ' ', ' ', ' ' };
	memcpy(c, s, n);
	return fourcc_code(c[0], c[1], c[2], c[3]);
}

static void parse_rect(const char *s, int64_t r[4], const char *what)
{
	long long v[4];
	int used = 0;
	if (sscanf(s, "%lld,%lld,%lld,%lld%n", &v[0], &v[1], &v[2], &v[3], &used) != 4 ||
	    s[used] != '\0')
		die("bad %s rectangle '%s'", what, s);
	if (v[2] < 0 || v[3] < 0)
		die("negative size in %s rectangle '%s'", what, s);
	for (int i = 0; i < 4; i++)
		r[i] = v[i];
}

static int parse_blend(const char *s)
{
	if (!strcmp(s, "opaque"))
		return XC_BLEND_NONE;
	if (!strcmp(s, "premul"))
		return XC_BLEND_PREMULTI;
	if (!strcmp(s, "coverage"))
		return XC_BLEND_COVERAGE;
	die("bad blend mode '%s'", s);
	return -1;
}

static uint32_t parse_transform_name(const char *s)
{
	static const struct {
		const char *name;
		uint32_t bits;
	} names[] = {
		{ "normal", T_ROT0 },   { "rot90", T_ROT90 },   { "rot180", T_ROT180 },
		{ "rot270", T_ROT270 }, { "flip_h", T_FLIP_H }, { "flip_v", T_FLIP_V },
	};
	for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); i++)
		if (!strcmp(s, names[i].name))
			return names[i].bits;
	die("bad transform '%s'", s);
	return 0;
}

/* A layer transform: one name, or names joined by '+' (rot90+flip_h). A
 * reflection alone means rotate-0 plus that reflection, as DRM requires one
 * rotation bit. */
static uint32_t parse_layer_transform(char *s)
{
	uint32_t bits = 0;
	char *save;
	for (char *t = strtok_r(s, "+", &save); t; t = strtok_r(NULL, "+", &save))
		bits |= parse_transform_name(t);
	if (!(bits & DRM_MODE_ROTATE_MASK))
		bits |= T_ROT0;
	return bits;
}

/* Splits "key=value"; returns value or NULL when the token has no '='. */
static char *kv(char *tok, char **key)
{
	char *eq = strchr(tok, '=');
	if (!eq)
		return NULL;
	*eq = '\0';
	*key = tok;
	return eq + 1;
}

static void parse_plane(struct file *f, char **tok, int n)
{
	struct xc_topology *t = &f->topo;
	if (n < 2)
		die("plane needs an id");
	t->planes = grow(t->planes, t->n_planes, sizeof(*t->planes));
	struct xc_plane *pl = &t->planes[t->n_planes++];
	pl->id = parse_u32(tok[1], "plane id");
	for (size_t i = 0; i + 1 < t->n_planes; i++)
		if (t->planes[i].id == pl->id)
			die("duplicate plane %u", pl->id);
	bool have_kind = false, have_zpos = false, have_now = false;
	for (int i = 2; i < n; i++) {
		char *key, *val = kv(tok[i], &key);
		if (!val)
			die("bad plane field '%s'", tok[i]);
		if (!strcmp(key, "kind")) {
			have_kind = true;
			if (!strcmp(val, "primary"))
				pl->kind = XC_KIND_PRIMARY;
			else if (!strcmp(val, "overlay"))
				pl->kind = XC_KIND_OVERLAY;
			else if (!strcmp(val, "cursor"))
				pl->kind = XC_KIND_CURSOR;
			else
				die("bad plane kind '%s'", val);
		} else if (!strcmp(key, "outputs")) {
			pl->possible_crtcs = parse_u32(val, "outputs mask");
		} else if (!strcmp(key, "zpos")) {
			long long a, b;
			int used = 0;
			have_zpos = true;
			if (!strncmp(val, "fixed:", 6)) {
				pl->zpos_fixed = 1;
				pl->zpos_min = pl->zpos_max = parse_i64(val + 6, "zpos");
			} else if (sscanf(val, "%lld..%lld%n", &a, &b, &used) == 2 &&
				   val[used] == '\0' && a <= b) {
				pl->zpos_min = a;
				pl->zpos_max = b;
			} else {
				die("bad zpos '%s'", val);
			}
		} else if (!strcmp(key, "zpos_now")) {
			have_now = true;
			pl->zpos_now = parse_i64(val, "zpos_now");
		} else if (!strcmp(key, "alpha")) {
			pl->has_alpha = (int)parse_u32(val, "alpha flag") != 0;
		} else if (!strcmp(key, "blend")) {
			if (strcmp(val, "-")) {
				char *save;
				for (char *b = strtok_r(val, ",", &save); b; b = strtok_r(NULL, ",", &save))
					pl->blend_mask |= 1u << parse_blend(b);
			}
		} else if (!strcmp(key, "transforms")) {
			if (strcmp(val, "-")) {
				char *save;
				for (char *b = strtok_r(val, ",", &save); b; b = strtok_r(NULL, ",", &save))
					pl->rotation_mask |= parse_transform_name(b);
				pl->rotation_mask |= T_ROT0;
			}
		} else if (!strcmp(key, "scaling") || !strcmp(key, "max_source") ||
			   !strcmp(key, "full_output")) {
			/* Constraints of the test-commit model; the answering side
			 * applies them. */
		} else {
			fprintf(stderr, "liftoff-xcheck-driver: %s:%d: ignoring plane field '%s'\n",
				path, lineno, key);
		}
	}
	if (!have_kind || !have_zpos)
		die("plane %u needs kind= and zpos=", pl->id);
	if (!pl->zpos_fixed && !have_now)
		die("plane %u has a zpos range and no zpos_now=", pl->id);
	if (!pl->zpos_fixed && (pl->zpos_now < pl->zpos_min || pl->zpos_now > pl->zpos_max))
		die("plane %u zpos_now outside its range", pl->id);
}

static void parse_layer(struct frame *fr, char **tok, int n)
{
	fr->layers = grow(fr->layers, fr->n_layers, sizeof(*fr->layers));
	struct layer *l = &fr->layers[fr->n_layers++];
	l->alpha = 0xFFFF;
	l->blend = XC_BLEND_PREMULTI;
	l->rotation = T_ROT0;
	bool have_buf = false, have_src = false, have_dst = false, have_z = false;
	for (int i = 1; i < n; i++) {
		char *key, *val = kv(tok[i], &key);
		if (!val)
			die("bad layer field '%s'", tok[i]);
		if (!strcmp(key, "buffer")) {
			have_buf = true;
			l->buffer = parse_u32(val, "buffer id");
		} else if (!strcmp(key, "src")) {
			have_src = true;
			parse_rect(val, l->src, "src");
			if (l->src[0] < 0 || l->src[1] < 0)
				die("negative src origin");
		} else if (!strcmp(key, "dst")) {
			have_dst = true;
			parse_rect(val, l->dst, "dst");
		} else if (!strcmp(key, "z")) {
			have_z = true;
			int64_t z = parse_i64(val, "z");
			if (z < INT32_MIN || z > INT32_MAX)
				die("z out of range");
			l->z = (int32_t)z;
		} else if (!strcmp(key, "alpha")) {
			uint32_t a = parse_u32(val, "alpha");
			if (a > 0xFFFF)
				die("alpha above 65535");
			l->alpha = a;
		} else if (!strcmp(key, "blend")) {
			l->blend = parse_blend(val);
		} else if (!strcmp(key, "transform")) {
			l->rotation = parse_layer_transform(val);
		} else {
			fprintf(stderr, "liftoff-xcheck-driver: %s:%d: ignoring layer field '%s'\n",
				path, lineno, key);
		}
	}
	if (!have_buf || !have_src || !have_dst || !have_z)
		die("layer needs buffer=, src=, dst= and z=");
}

/* "0x" and 1-16 hex digits; anything else is refused (as driver_real.c). */
static bool parse_hex_modifier(const char *s, uint64_t *out)
{
	if (s[0] != '0' || s[1] != 'x')
		return false;
	size_t n = strlen(s + 2);
	if (n < 1 || n > 16 || strspn(s + 2, "0123456789abcdefABCDEF") != n)
		return false;
	*out = strtoull(s + 2, NULL, 16);
	return true;
}

/* The composition modifiers driver_real.c can lay out: linear, or Arm AFBC
 * (vendor 0x08, type 0) with block size 16x16 or 32x8 and no TILED bit; other
 * flag bits pass. The fake makes no buffer, but takes the same set so that a
 * frame file means the same to both drivers. */
static bool comp_modifier_supported(uint64_t m)
{
	if (m == DRM_FORMAT_MOD_LINEAR)
		return true;
	if ((m >> 56) != 0x08 || ((m >> 52) & 0xf) != 0 || (m & (1u << 8)))
		return false;
	return (m & 0xf) == 1 || (m & 0xf) == 2;
}

#define MAX_TOKENS 64

static void parse_file(struct file *f, FILE *in)
{
	char *line = NULL;
	size_t cap = 0;
	bool header = false, have_composition = false;
	int comp_modifier_line = 0;
	struct frame *cur = NULL;
	memset(f, 0, sizeof(*f));
	lineno = 0;

	while (getline(&line, &cap, in) >= 0) {
		lineno++;
		char *hash = strchr(line, '#');
		if (hash)
			*hash = '\0';
		line[strcspn(line, "\r\n")] = '\0';

		/* origin keeps its free text verbatim, so it is split by hand. */
		char *p = line + strspn(line, " \t");
		if (!strncmp(p, "origin", 6) && (p[6] == ' ' || p[6] == '\t')) {
			if (!header)
				die("origin before the xcheck header");
			if (f->origin)
				die("second origin line");
			char *text = p + 6 + strspn(p + 6, " \t");
			size_t len = strlen(text);
			while (len && (text[len - 1] == ' ' || text[len - 1] == '\t'))
				text[--len] = '\0';
			char kind[16];
			if (sscanf(text, "%15s", kind) != 1 ||
			    (strcmp(kind, "observed") && strcmp(kind, "source") &&
			     strcmp(kind, "synthetic")))
				die("origin must start with observed, source or synthetic");
			f->origin = strdup(text);
			continue;
		}

		char *tok[MAX_TOKENS];
		int n = 0;
		char *save;
		for (char *t = strtok_r(line, " \t", &save); t; t = strtok_r(NULL, " \t", &save)) {
			if (n == MAX_TOKENS)
				die("too many fields");
			tok[n++] = t;
		}
		if (n == 0)
			continue;

		if (!header) {
			if (n != 2 || strcmp(tok[0], "xcheck") || strcmp(tok[1], "1"))
				die("first line must be 'xcheck 1'");
			header = true;
			continue;
		}
		if (!f->origin)
			die("origin must follow the xcheck header");

		struct xc_topology *t = &f->topo;
		if (!strcmp(tok[0], "profile") || !strcmp(tok[0], "group")) {
			/* Constraints of the test-commit model, not KMS properties. */
		} else if (!strcmp(tok[0], "output")) {
			if (n != 5)
				die("output needs <id> <w> <h> <refresh_mhz>");
			if (t->n_outputs == 32)
				die("more than 32 outputs");
			t->outputs = grow(t->outputs, t->n_outputs, sizeof(*t->outputs));
			struct xc_output *o = &t->outputs[t->n_outputs++];
			o->id = parse_u32(tok[1], "output id");
			o->width = parse_u32(tok[2], "width");
			o->height = parse_u32(tok[3], "height");
			o->refresh_mhz = parse_u32(tok[4], "refresh");
		} else if (!strcmp(tok[0], "plane")) {
			cur = NULL;
			parse_plane(f, tok, n);
		} else if (!strcmp(tok[0], "format")) {
			if (cur || !t->n_planes)
				die("format outside a plane");
			if (n != 3)
				die("format needs <fourcc> <modifier>");
			struct xc_plane *pl = &t->planes[t->n_planes - 1];
			pl->formats = grow(pl->formats, pl->n_formats, sizeof(*pl->formats));
			pl->formats[pl->n_formats].fourcc = parse_fourcc(tok[1]);
			pl->formats[pl->n_formats].modifier = parse_u64(tok[2], "modifier");
			pl->n_formats++;
		} else if (!strcmp(tok[0], "buffer")) {
			if (n != 6)
				die("buffer needs <id> <w> <h> <fourcc> <modifier>");
			t->buffers = grow(t->buffers, t->n_buffers, sizeof(*t->buffers));
			struct xc_buffer *b = &t->buffers[t->n_buffers++];
			b->id = parse_u32(tok[1], "buffer id");
			b->width = parse_u32(tok[2], "width");
			b->height = parse_u32(tok[3], "height");
			b->fourcc = parse_fourcc(tok[4]);
			b->modifier = parse_u64(tok[5], "modifier");
			if (b->id == 0)
				die("buffer id 0 means 'no framebuffer'");
		} else if (!strcmp(tok[0], "liftoff-composition-layer")) {
			/* Opt-in directive of the C drivers (PROTOCOL.md). */
			if (n != 2 || (strcmp(tok[1], "on") && strcmp(tok[1], "off")))
				die("liftoff-composition-layer needs on or off");
			if (have_composition)
				die("second liftoff-composition-layer line");
			if (cur || f->n_frames)
				die("liftoff-composition-layer after a frame");
			have_composition = true;
			f->composition = !strcmp(tok[1], "on");
		} else if (!strcmp(tok[0], "liftoff-composition-modifier")) {
			/* Opt-in directive of the C drivers (PROTOCOL.md). */
			uint64_t m = 0;
			if (n != 2 || !parse_hex_modifier(tok[1], &m))
				die("liftoff-composition-modifier needs 0x and 1-16 hex digits");
			if (f->has_comp_modifier)
				die("second liftoff-composition-modifier line");
			if (cur || f->n_frames)
				die("liftoff-composition-modifier after a frame");
			if (!comp_modifier_supported(m))
				die("unsupported composition modifier 0x%016" PRIx64, m);
			comp_modifier_line = lineno;
			f->comp_modifier = m;
			f->has_comp_modifier = true;
		} else if (!strcmp(tok[0], "frame")) {
			if (n != 3 || strncmp(tok[2], "output=", 7))
				die("frame needs <name> output=<id>");
			f->frames = grow(f->frames, f->n_frames, sizeof(*f->frames));
			cur = &f->frames[f->n_frames++];
			cur->name = strdup(tok[1]);
			cur->output = parse_u32(tok[2] + 7, "frame output");
			cur->line = lineno;
		} else if (!strcmp(tok[0], "layer")) {
			if (!cur)
				die("layer outside a frame");
			parse_layer(cur, tok, n);
		} else if (!strcmp(tok[0], "end")) {
			cur = NULL;
		} else {
			die("unknown record '%s'", tok[0]);
		}
	}
	free(line);
	if (!header)
		die("empty file");
	if (!f->origin)
		die("no origin line");
	if (f->has_comp_modifier && !f->composition) {
		lineno = comp_modifier_line;
		die("liftoff-composition-modifier without liftoff-composition-layer on");
	}
	f->n_file_buffers = f->topo.n_buffers;
}

/* With the composition directive: one framebuffer per output, XR24 with the
 * composition modifier (linear by default), of the output's size, with ids above every object id of the file. They are
 * appended to the topology, so the fake serves them with drmModeGetFB2, and
 * no frame can name them (find_buffer looks at the file's buffers only). */
static void add_composition_buffers(struct file *f)
{
	struct xc_topology *t = &f->topo;
	uint32_t max_id = 0;
	for (size_t i = 0; i < t->n_outputs; i++)
		if (t->outputs[i].id > max_id)
			max_id = t->outputs[i].id;
	for (size_t i = 0; i < t->n_planes; i++)
		if (t->planes[i].id > max_id)
			max_id = t->planes[i].id;
	for (size_t i = 0; i < t->n_buffers; i++)
		if (t->buffers[i].id > max_id)
			max_id = t->buffers[i].id;
	for (size_t i = 0; i < t->n_outputs; i++) {
		if (max_id >= UINT32_MAX / 2)
			die("object ids too large for a composition framebuffer");
		t->buffers = grow(t->buffers, t->n_buffers, sizeof(*t->buffers));
		struct xc_buffer *b = &t->buffers[t->n_buffers++];
		b->id = ++max_id;
		b->width = t->outputs[i].width;
		b->height = t->outputs[i].height;
		b->fourcc = DRM_FORMAT_XRGB8888;
		b->modifier = f->comp_modifier;
	}
}

/* The composition framebuffer of an output (add_composition_buffers). */
static uint32_t composition_fb(const struct file *f, uint32_t output)
{
	for (size_t i = 0; i < f->topo.n_outputs; i++)
		if (f->topo.outputs[i].id == output)
			return f->topo.buffers[f->n_file_buffers + i].id;
	return 0;
}

/* --- TEST_ONLY responder --------------------------------------------------- */

enum mode { MODE_PIPE, MODE_ACCEPT_ALL, MODE_REJECT_ALL };

struct responder {
	enum mode mode;
	FILE *requests;
	FILE *answers;
	const char *frame;
	unsigned long seq; /* test commits in this frame */
};

static const char *blend_word(int blend)
{
	switch (blend) {
	case XC_BLEND_NONE: return "opaque";
	case XC_BLEND_PREMULTI: return "premul";
	case XC_BLEND_COVERAGE: return "coverage";
	default: return "-";
	}
}

static int answer_commit(const struct xc_plane_state *st, size_t n, uint32_t flags, void *data)
{
	struct responder *r = data;
	FILE *o = r->requests;
	r->seq++;
	fprintf(o, "test frame=%s seq=%lu flags=0x%" PRIx32 " planes=%zu", r->frame, r->seq,
		flags, n);
	for (size_t i = 0; i < n; i++) {
		const struct xc_plane_state *s = &st[i];
		fprintf(o,
			" plane=%" PRIu32 " fb=%" PRIu64 " crtc=%" PRIu64
			" src16=%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
			" dst=%" PRId64 ",%" PRId64 ",%" PRIu64 ",%" PRIu64
			" alpha=%" PRIu64 " blend=%s rotation=0x%" PRIx64 " zpos=%" PRId64,
			s->plane_id, s->fb_id, s->crtc_id, s->src_x, s->src_y, s->src_w, s->src_h,
			s->crtc_x, s->crtc_y, s->crtc_w, s->crtc_h, s->alpha, blend_word(s->blend),
			s->rotation, s->zpos);
	}
	fputc('\n', o);
	fflush(o);

	switch (r->mode) {
	case MODE_ACCEPT_ALL:
		return 0;
	case MODE_REJECT_ALL:
		return -EINVAL;
	case MODE_PIPE:
		break;
	}

	char buf[256];
	if (!fgets(buf, sizeof(buf), r->answers)) {
		fprintf(stderr, "liftoff-xcheck-driver: no answer to test seq=%lu of frame %s\n",
			r->seq, r->frame);
		exit(3);
	}
	char word[16] = "";
	if (sscanf(buf, "%15s", word) != 1)
		word[0] = '\0';
	if (!strcmp(word, "ok"))
		return 0;
	if (!strcmp(word, "einval"))
		return -EINVAL;
	if (!strcmp(word, "erange"))
		return -ERANGE;
	if (!strcmp(word, "enospc"))
		return -ENOSPC;
	fprintf(stderr, "liftoff-xcheck-driver: bad answer '%s' to test seq=%lu of frame %s\n",
		word, r->seq, r->frame);
	exit(3);
}

/* --- libliftoff run -------------------------------------------------------- */

static bool verbose;
static bool deadline_logged;

static void log_handler(enum liftoff_log_priority priority, const char *fmt, va_list args)
{
	char msg[512];
	vsnprintf(msg, sizeof(msg), fmt, args);
	if (strcasestr(msg, "deadline"))
		deadline_logged = true;
	if (verbose || priority == LIFTOFF_ERROR)
		fprintf(stderr, "libliftoff: %s\n", msg);
}

static int64_t now_ns(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return (int64_t)ts.tv_sec * 1000000000 + ts.tv_nsec;
}

static const struct xc_buffer *find_buffer(const struct file *f, uint32_t id)
{
	for (size_t i = 0; i < f->n_file_buffers; i++)
		if (f->topo.buffers[i].id == id)
			return &f->topo.buffers[i];
	return NULL;
}

static void run_frame(const struct file *f, const struct frame *fr, struct responder *r,
		      int64_t timeout_ns)
{
	size_t n = fr->n_layers;
	r->frame = fr->name;
	r->seq = 0;
	deadline_logged = false;
	lineno = fr->line;

	/* Frames that name objects the file lacks are not run: core refuses
	 * them before planning too (design section 6, "skipped"). */
	const char *skip = "unknown-output";
	for (size_t i = 0; i < f->topo.n_outputs; i++)
		if (f->topo.outputs[i].id == fr->output)
			skip = NULL;
	for (size_t i = 0; !skip && i < n; i++)
		if (!find_buffer(f, fr->layers[i].buffer))
			skip = "unknown-buffer";
	if (skip) {
		printf("result frame=%s output=%" PRIu32 " layers=%zu apply=skipped:%s placed=0"
		       " planes=-%s deadline=0 tests=0 origin=%s\n",
		       fr->name, fr->output, n, skip, f->composition ? " comp=-" : "", f->origin);
		fflush(stdout);
		return;
	}

	/* Layer zpos = rank of a stable sort by z: equal z keeps frame order,
	 * later on top, as composition-core stacks ties. */
	size_t *rank = calloc(n ? n : 1, sizeof(*rank));
	for (size_t i = 0; i < n; i++)
		for (size_t j = 0; j < n; j++)
			if (fr->layers[j].z < fr->layers[i].z ||
			    (fr->layers[j].z == fr->layers[i].z && j < i))
				rank[i]++;
	/* With the composition layer at zpos 0 (below every frame layer, as in
	 * libliftoff's example/compositor.c), the frame layers start at 1. */
	size_t zbase = f->composition ? 1 : 0;

	int fd = open("/dev/null", O_RDWR | O_CLOEXEC);
	if (fd < 0)
		die("open /dev/null: %s", strerror(errno));
	struct liftoff_device *dev = liftoff_device_create(fd);
	close(fd);
	if (!dev)
		die("liftoff_device_create failed");
	if (liftoff_device_register_all_planes(dev) != 0)
		die("liftoff_device_register_all_planes failed");
	struct liftoff_output *out = liftoff_output_create(dev, fr->output);
	if (!out)
		die("liftoff_output_create failed for output %u", fr->output);

	struct liftoff_layer **layers = calloc(n ? n : 1, sizeof(*layers));
	for (size_t i = 0; i < n; i++) {
		const struct layer *l = &fr->layers[i];
		struct liftoff_layer *ll = liftoff_layer_create(out);
		if (!ll)
			die("liftoff_layer_create failed");
		layers[i] = ll;
		int ret = 0;
		ret |= liftoff_layer_set_property(ll, "FB_ID", l->buffer);
		ret |= liftoff_layer_set_property(ll, "SRC_X", (uint64_t)l->src[0] << 16);
		ret |= liftoff_layer_set_property(ll, "SRC_Y", (uint64_t)l->src[1] << 16);
		ret |= liftoff_layer_set_property(ll, "SRC_W", (uint64_t)l->src[2] << 16);
		ret |= liftoff_layer_set_property(ll, "SRC_H", (uint64_t)l->src[3] << 16);
		ret |= liftoff_layer_set_property(ll, "CRTC_X", (uint64_t)l->dst[0]);
		ret |= liftoff_layer_set_property(ll, "CRTC_Y", (uint64_t)l->dst[1]);
		ret |= liftoff_layer_set_property(ll, "CRTC_W", (uint64_t)l->dst[2]);
		ret |= liftoff_layer_set_property(ll, "CRTC_H", (uint64_t)l->dst[3]);
		ret |= liftoff_layer_set_property(ll, "zpos", zbase + rank[i]);
		ret |= liftoff_layer_set_property(ll, "alpha", l->alpha);
		ret |= liftoff_layer_set_property(ll, "pixel blend mode", (uint64_t)l->blend);
		ret |= liftoff_layer_set_property(ll, "rotation", l->rotation);
		if (ret)
			die("liftoff_layer_set_property failed");
	}

	/* The composition layer: the whole output from an XR24 framebuffer of
	 * its size. alpha, blend mode and rotation stay unset (plane defaults);
	 * the format has no alpha channel, so the layer is opaque. */
	struct liftoff_layer *comp = NULL;
	if (f->composition) {
		const struct xc_output *o = NULL;
		for (size_t i = 0; i < f->topo.n_outputs; i++)
			if (f->topo.outputs[i].id == fr->output)
				o = &f->topo.outputs[i];
		comp = liftoff_layer_create(out);
		if (!comp)
			die("liftoff_layer_create failed");
		int ret = 0;
		ret |= liftoff_layer_set_property(comp, "FB_ID", composition_fb(f, fr->output));
		ret |= liftoff_layer_set_property(comp, "SRC_X", 0);
		ret |= liftoff_layer_set_property(comp, "SRC_Y", 0);
		ret |= liftoff_layer_set_property(comp, "SRC_W", (uint64_t)o->width << 16);
		ret |= liftoff_layer_set_property(comp, "SRC_H", (uint64_t)o->height << 16);
		ret |= liftoff_layer_set_property(comp, "CRTC_X", 0);
		ret |= liftoff_layer_set_property(comp, "CRTC_Y", 0);
		ret |= liftoff_layer_set_property(comp, "CRTC_W", o->width);
		ret |= liftoff_layer_set_property(comp, "CRTC_H", o->height);
		ret |= liftoff_layer_set_property(comp, "zpos", 0);
		if (ret)
			die("liftoff_layer_set_property failed");
		liftoff_output_set_composition_layer(out, comp);
	}

	drmModeAtomicReq *req = drmModeAtomicAlloc();
	struct liftoff_output_apply_options opts = { 0 };
	opts.timeout_ns = timeout_ns;
	int64_t t0 = now_ns();
	int ret = liftoff_output_apply(out, req, 0, &opts);
	int64_t elapsed = now_ns() - t0;
	bool deadline = deadline_logged || elapsed >= timeout_ns;

	size_t placed = 0;
	printf("result frame=%s output=%" PRIu32 " layers=%zu", fr->name, fr->output, n);
	char *list = NULL;
	size_t list_len = 0;
	FILE *ls = open_memstream(&list, &list_len);
	for (size_t i = 0; i < n; i++) {
		struct liftoff_plane *pl = ret == 0 ? liftoff_layer_get_plane(layers[i]) : NULL;
		if (i)
			fputc(',', ls);
		if (pl) {
			placed++;
			fprintf(ls, "%" PRIu32, liftoff_plane_get_id(pl));
		} else if (ret != 0 || liftoff_layer_needs_composition(layers[i])) {
			fputs("composition", ls);
		} else {
			fputs("none", ls); /* invisible: alpha 0 */
		}
	}
	fclose(ls);
	if (ret == 0)
		printf(" apply=ok");
	else
		printf(" apply=error:%d", ret < 0 ? -ret : ret);
	printf(" placed=%zu planes=%s", placed, n ? list : "-");
	if (comp) {
		struct liftoff_plane *cp = ret == 0 ? liftoff_layer_get_plane(comp) : NULL;
		if (cp)
			printf(" comp=%" PRIu32, liftoff_plane_get_id(cp));
		else
			printf(" comp=-");
	}
	printf(" deadline=%d tests=%lu origin=%s\n", deadline ? 1 : 0, r->seq, f->origin);
	fflush(stdout);
	free(list);

	drmModeAtomicFree(req);
	for (size_t i = 0; i < n; i++)
		liftoff_layer_destroy(layers[i]);
	if (comp)
		liftoff_layer_destroy(comp);
	free(layers);
	free(rank);
	liftoff_output_destroy(out);
	liftoff_device_destroy(dev);
}

static void usage(void)
{
	fprintf(stderr,
		"usage: liftoff-xcheck-driver [--accept-all | --reject-all] [--request-fd N]\n"
		"           [--answer-fd N] [--timeout-ns N] [--verbose] FILE.xcheck\n");
	exit(2);
}

static int parse_fd(const char *s)
{
	char *end;
	long v = strtol(s, &end, 10);
	if (end == s || *end || v < 0 || v > INT_MAX)
		usage();
	return (int)v;
}

int main(int argc, char **argv)
{
	struct responder r = { .mode = MODE_PIPE };
	int request_fd = STDOUT_FILENO, answer_fd = STDIN_FILENO;
	/* Far beyond the 1 ms default, so the search runs to its end. */
	int64_t timeout_ns = INT64_C(60000000000);
	const char *file = NULL;

	for (int i = 1; i < argc; i++) {
		const char *a = argv[i];
		if (!strcmp(a, "--accept-all")) {
			r.mode = MODE_ACCEPT_ALL;
		} else if (!strcmp(a, "--reject-all")) {
			r.mode = MODE_REJECT_ALL;
		} else if (!strcmp(a, "--request-fd") && i + 1 < argc) {
			request_fd = parse_fd(argv[++i]);
		} else if (!strcmp(a, "--answer-fd") && i + 1 < argc) {
			answer_fd = parse_fd(argv[++i]);
		} else if (!strcmp(a, "--timeout-ns") && i + 1 < argc) {
			char *end;
			long long v = strtoll(argv[++i], &end, 10);
			if (*end || v <= 0)
				usage();
			timeout_ns = v;
		} else if (!strcmp(a, "--verbose")) {
			verbose = true;
		} else if (a[0] == '-' || file) {
			usage();
		} else {
			file = a;
		}
	}
	if (!file)
		usage();

	path = file;
	FILE *in = fopen(file, "r");
	if (!in) {
		fprintf(stderr, "liftoff-xcheck-driver: %s: %s\n", file, strerror(errno));
		return 1;
	}
	struct file f;
	parse_file(&f, in);
	fclose(in);
	if (f.composition)
		add_composition_buffers(&f);

	if (request_fd == STDOUT_FILENO) {
		r.requests = stdout;
	} else if (!(r.requests = fdopen(request_fd, "w"))) {
		fprintf(stderr, "liftoff-xcheck-driver: request fd %d: %s\n", request_fd,
			strerror(errno));
		return 2;
	}
	if (r.mode == MODE_PIPE) {
		if (answer_fd == STDIN_FILENO)
			r.answers = stdin;
		else if (!(r.answers = fdopen(answer_fd, "r"))) {
			fprintf(stderr, "liftoff-xcheck-driver: answer fd %d: %s\n", answer_fd,
				strerror(errno));
			return 2;
		}
	}

	if (xc_fake_install(&f.topo) != 0) {
		fprintf(stderr, "liftoff-xcheck-driver: object ids too large\n");
		return 1;
	}
	xc_fake_set_commit_handler(answer_commit, &r);
	liftoff_log_set_priority(LIFTOFF_DEBUG);
	liftoff_log_set_handler(log_handler);

	for (size_t i = 0; i < f.n_frames; i++)
		run_frame(&f, &f.frames[i], &r, timeout_ns);
	return 0;
}
