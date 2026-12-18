/*
 * Real-device side of the libliftoff cross-check (docs/wp5-04-crosscheck-plan.md
 * section 5, items 2-4; protocol in PROTOCOL-real.md).
 *
 * Reads the frames of one xcheck v1 file (plane and format records are
 * ignored: the planes come from the real device), opens a DRM card, takes DRM
 * master and, for every frame, creates dumb buffers of each layer's size and
 * format, runs liftoff_output_apply (whose own TEST_ONLY commits go to the
 * kernel through real libdrm) and then one final TEST_ONLY commit of
 * libliftoff's request. One "frame" line is printed per frame, then "done".
 * A file with "liftoff-composition-layer on" also gets a composition layer
 * per frame (PROTOCOL-real.md, "Composition-layer opt-in"). A file with
 * "liftoff-modeset on" tests a frame whose CRTC is off with a TEST_ONLY
 * modeset to the preferred mode of a connector of that CRTC instead of
 * skipping it (PROTOCOL-real.md, "Modeset opt-in"). A file with
 * "liftoff-composition-modifier <hex>" (and the composition layer on) makes
 * the composition framebuffer with that modifier, linear or Arm AFBC
 * (PROTOCOL-real.md, "Composition modifier"). A file with
 * "liftoff-apply-repeat <N>" applies every tested frame N more times, each on
 * fresh libliftoff objects so that each runs the full search, and appends the
 * median and spread of those N apply times to the frame line
 * (PROTOCOL-real.md, "Apply-repeat opt-in"). A file with
 * "liftoff-afbc-layers on" makes a frame-layer buffer whose modifier is Arm
 * AFBC as an AFBC-layout dumb buffer, as the composition buffer is made, in
 * place of skipping it (PROTOCOL-real.md, "AFBC frame-layer opt-in").
 *
 * The driver never makes a commit without DRM_MODE_ATOMIC_TEST_ONLY and frees
 * every buffer, framebuffer, mode blob and libliftoff object at the end of
 * each frame.
 *
 * Standalone: shares no code with driver.c / fake_drm.c (the fake path).
 *
 * Usage: liftoff-real-driver (--device /dev/dri/cardN | --dry-run)
 *            [--register crtc|all] [--timeout-ns N] [--verbose] FILE.xcheck
 *        liftoff-real-driver --composition-layout WxH MODIFIER
 *        liftoff-real-driver --apply-stats NS...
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
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>

#include <drm_fourcc.h>
#include <drm_mode.h>
#include <libliftoff.h>
#include <xf86drm.h>
#include <xf86drmMode.h>

#define PROG "liftoff-real-driver"

/* --- parsed file ---------------------------------------------------------- */

enum blend { BLEND_OPAQUE, BLEND_PREMUL, BLEND_COVERAGE, BLEND_COUNT };

struct buffer {
	uint32_t id, width, height, fourcc;
	uint64_t modifier;
};

struct layer {
	uint32_t buffer;
	int64_t src[4];
	int64_t dst[4];
	int32_t z;
	uint32_t alpha;
	enum blend blend;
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
	size_t n_buffers;
	struct buffer *buffers;
	size_t n_frames;
	struct frame *frames;
	/* "liftoff-composition-layer on" (PROTOCOL-real.md): an extra
	 * libliftoff layer per frame, set as the output's composition layer. */
	bool composition;
	/* "liftoff-modeset on" (PROTOCOL-real.md): a frame whose CRTC is off
	 * is tested with a TEST_ONLY modeset instead of skipped:crtc-inactive. */
	bool modeset;
	/* "liftoff-composition-modifier <hex>" (PROTOCOL-real.md): the
	 * modifier of the composition framebuffer (0: linear, the default). */
	uint64_t comp_modifier;
	bool has_comp_modifier; /* the directive is in the file */
	/* "liftoff-apply-repeat <N>" (PROTOCOL-real.md): 0 without the
	 * directive, else N (1..APPLY_REPEAT_MAX) timed repeats per frame. */
	unsigned apply_repeat;
	/* "liftoff-afbc-layers on" (PROTOCOL-real.md): a frame-layer buffer
	 * with an Arm AFBC modifier is made with the AFBC layout instead of
	 * skipped:unsupported-modifier. */
	bool afbc_layers;
};

#define APPLY_REPEAT_MAX 1000

static const char *path = "-";
static int lineno;

static void die(const char *fmt, ...)
{
	va_list ap;
	va_start(ap, fmt);
	fprintf(stderr, PROG ": %s:%d: ", path, lineno);
	vfprintf(stderr, fmt, ap);
	fputc('\n', stderr);
	va_end(ap);
	exit(1);
}

static void fatal(const char *fmt, ...)
{
	va_list ap;
	va_start(ap, fmt);
	fputs(PROG ": ", stderr);
	vfprintf(stderr, fmt, ap);
	fputc('\n', stderr);
	va_end(ap);
	exit(1);
}

static void *grow(void *array, size_t n, size_t size)
{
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

static enum blend parse_blend(const char *s)
{
	if (!strcmp(s, "opaque"))
		return BLEND_OPAQUE;
	if (!strcmp(s, "premul"))
		return BLEND_PREMUL;
	if (!strcmp(s, "coverage"))
		return BLEND_COVERAGE;
	die("bad blend mode '%s'", s);
	return BLEND_PREMUL;
}

static uint32_t parse_transform_name(const char *s)
{
	static const struct {
		const char *name;
		uint32_t bits;
	} names[] = {
		{ "normal", DRM_MODE_ROTATE_0 },     { "rot90", DRM_MODE_ROTATE_90 },
		{ "rot180", DRM_MODE_ROTATE_180 },   { "rot270", DRM_MODE_ROTATE_270 },
		{ "flip_h", DRM_MODE_REFLECT_X },    { "flip_v", DRM_MODE_REFLECT_Y },
	};
	for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); i++)
		if (!strcmp(s, names[i].name))
			return names[i].bits;
	die("bad transform '%s'", s);
	return 0;
}

static uint32_t parse_layer_transform(char *s)
{
	uint32_t bits = 0;
	char *save;
	for (char *t = strtok_r(s, "+", &save); t; t = strtok_r(NULL, "+", &save))
		bits |= parse_transform_name(t);
	if (!(bits & DRM_MODE_ROTATE_MASK))
		bits |= DRM_MODE_ROTATE_0;
	return bits;
}

static char *kv(char *tok, char **key)
{
	char *eq = strchr(tok, '=');
	if (!eq)
		return NULL;
	*eq = '\0';
	*key = tok;
	return eq + 1;
}

static void parse_layer(struct frame *fr, char **tok, int n)
{
	fr->layers = grow(fr->layers, fr->n_layers, sizeof(*fr->layers));
	struct layer *l = &fr->layers[fr->n_layers++];
	l->alpha = 0xFFFF;
	l->blend = BLEND_PREMUL;
	l->rotation = DRM_MODE_ROTATE_0;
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
			fprintf(stderr, PROG ": %s:%d: ignoring layer field '%s'\n", path, lineno, key);
		}
	}
	if (!have_buf || !have_src || !have_dst || !have_z)
		die("layer needs buffer=, src=, dst= and z=");
}

/* --- composition modifier ------------------------------------------------- */

#define AFBC_VENDOR_ARM 0x08u
#define AFBC_TYPE_SHIFT 52
#define AFBC_TYPE_MASK 0xfu
#define AFBC_BLOCK_MASK 0xfu
#define AFBC_TILED (1u << 8)

/* "0x" and 1-16 hex digits; anything else is refused. */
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

/* Block width and height of an Arm AFBC modifier the driver can lay out
 * (16x16 or 32x8, not TILED); false for any other modifier. Other flag bits
 * are passed through (PROTOCOL-real.md, "Composition modifier"). */
static bool afbc_block(uint64_t m, uint32_t *bw, uint32_t *bh)
{
	if ((m >> 56) != AFBC_VENDOR_ARM || ((m >> AFBC_TYPE_SHIFT) & AFBC_TYPE_MASK) != 0)
		return false;
	if (m & AFBC_TILED)
		return false;
	switch (m & AFBC_BLOCK_MASK) {
	case 1:
		*bw = 16, *bh = 16;
		return true;
	case 2:
		*bw = 32, *bh = 8;
		return true;
	default:
		return false;
	}
}

/* Linear, or an Arm AFBC modifier afbc_block takes. */
static bool comp_modifier_supported(uint64_t m)
{
	uint32_t bw, bh;
	return m == DRM_FORMAT_MOD_LINEAR || afbc_block(m, &bw, &bh);
}

/* Layout of a 32 bpp (XR24 and the like) AFBC buffer of W x H (design page
 * docs/liftoff-afbc-composition-buffer-design.md section 6.2; the kernel's
 * size rule, drm_gem_afbc_min_size in drm_gem_framebuffer_helper.c, with
 * cpp 4): the header (16 bytes per
 * superblock, 64-aligned), then one 1024-byte body per superblock. The dumb
 * buffer is aligned_w wide, as many rows as hold afbc_size. */
struct afbc_layout {
	uint32_t aligned_w, aligned_h;
	uint64_t n, afbc_size;
	uint32_t pitch, dumb_w, dumb_h;
};

static bool afbc_layout(uint32_t w, uint32_t h, uint64_t m, struct afbc_layout *l)
{
	uint32_t bw, bh;
	if (!afbc_block(m, &bw, &bh) || w == 0 || h == 0 || w > 65536 || h > 65536)
		return false;
	l->aligned_w = (w + bw - 1) / bw * bw;
	l->aligned_h = (h + bh - 1) / bh * bh;
	l->n = (uint64_t)l->aligned_w * l->aligned_h / 256;
	uint64_t body = (32 * 256 / 8 + 127) / 128 * 128; /* 1024 */
	l->afbc_size = (l->n * 16 + 63) / 64 * 64 + l->n * body;
	l->pitch = l->aligned_w * 4;
	l->dumb_w = l->aligned_w;
	uint64_t rows = (l->afbc_size + l->pitch - 1) / l->pitch;
	if (rows > UINT32_MAX)
		return false;
	l->dumb_h = (uint32_t)rows;
	return true;
}

#define MAX_TOKENS 64

static void parse_file(struct file *f, FILE *in)
{
	char *line = NULL;
	size_t cap = 0;
	bool header = false, have_composition = false, have_modeset = false;
	bool have_afbc_layers = false;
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

		if (!strcmp(tok[0], "profile") || !strcmp(tok[0], "group") ||
		    !strcmp(tok[0], "output") || !strcmp(tok[0], "plane")) {
			/* The real device is the topology: its CRTCs and planes
			 * are used, these records are not. */
			cur = NULL;
		} else if (!strcmp(tok[0], "format")) {
			if (cur)
				die("format inside a frame");
		} else if (!strcmp(tok[0], "buffer")) {
			if (n != 6)
				die("buffer needs <id> <w> <h> <fourcc> <modifier>");
			f->buffers = grow(f->buffers, f->n_buffers, sizeof(*f->buffers));
			struct buffer *b = &f->buffers[f->n_buffers++];
			b->id = parse_u32(tok[1], "buffer id");
			b->width = parse_u32(tok[2], "width");
			b->height = parse_u32(tok[3], "height");
			b->fourcc = parse_fourcc(tok[4]);
			b->modifier = parse_u64(tok[5], "modifier");
			if (b->id == 0)
				die("buffer id 0 means 'no framebuffer'");
			for (size_t i = 0; i + 1 < f->n_buffers; i++)
				if (f->buffers[i].id == b->id)
					die("duplicate buffer %u", b->id);
		} else if (!strcmp(tok[0], "liftoff-composition-layer")) {
			/* Opt-in directive of the C drivers (PROTOCOL-real.md). */
			if (n != 2 || (strcmp(tok[1], "on") && strcmp(tok[1], "off")))
				die("liftoff-composition-layer needs on or off");
			if (have_composition)
				die("second liftoff-composition-layer line");
			if (cur || f->n_frames)
				die("liftoff-composition-layer after a frame");
			have_composition = true;
			f->composition = !strcmp(tok[1], "on");
		} else if (!strcmp(tok[0], "liftoff-modeset")) {
			/* Opt-in directive of driver_real (PROTOCOL-real.md). */
			if (n != 2 || (strcmp(tok[1], "on") && strcmp(tok[1], "off")))
				die("liftoff-modeset needs on or off");
			if (have_modeset)
				die("second liftoff-modeset line");
			if (cur || f->n_frames)
				die("liftoff-modeset after a frame");
			have_modeset = true;
			f->modeset = !strcmp(tok[1], "on");
		} else if (!strcmp(tok[0], "liftoff-apply-repeat")) {
			/* Opt-in directive of driver_real (PROTOCOL-real.md):
			 * decimal 1..1000, no sign, no leading zero. */
			const char *v = n == 2 ? tok[1] : "";
			size_t len = strlen(v);
			if (n != 2 || len < 1 || len > 4 || strspn(v, "0123456789") != len ||
			    v[0] == '0' || strtoul(v, NULL, 10) > APPLY_REPEAT_MAX)
				die("liftoff-apply-repeat needs a count from 1 to 1000");
			if (f->apply_repeat)
				die("second liftoff-apply-repeat line");
			if (cur || f->n_frames)
				die("liftoff-apply-repeat after a frame");
			f->apply_repeat = (unsigned)strtoul(v, NULL, 10);
		} else if (!strcmp(tok[0], "liftoff-afbc-layers")) {
			/* Opt-in directive of driver_real (PROTOCOL-real.md). */
			if (n != 2 || (strcmp(tok[1], "on") && strcmp(tok[1], "off")))
				die("liftoff-afbc-layers needs on or off");
			if (have_afbc_layers)
				die("second liftoff-afbc-layers line");
			if (cur || f->n_frames)
				die("liftoff-afbc-layers after a frame");
			have_afbc_layers = true;
			f->afbc_layers = !strcmp(tok[1], "on");
		} else if (!strcmp(tok[0], "liftoff-composition-modifier")) {
			/* Opt-in directive of the C drivers (PROTOCOL-real.md). */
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
}

/* --- helpers --------------------------------------------------------------- */

static const char *errno_name(int e)
{
	static char buf[24];
	switch (e) {
	case EPERM: return "EPERM";
	case ENOENT: return "ENOENT";
	case EIO: return "EIO";
	case E2BIG: return "E2BIG";
	case EBADF: return "EBADF";
	case EAGAIN: return "EAGAIN";
	case ENOMEM: return "ENOMEM";
	case EACCES: return "EACCES";
	case EFAULT: return "EFAULT";
	case EBUSY: return "EBUSY";
	case EEXIST: return "EEXIST";
	case ENODEV: return "ENODEV";
	case EINVAL: return "EINVAL";
	case ENOTTY: return "ENOTTY";
	case ENOSPC: return "ENOSPC";
	case ERANGE: return "ERANGE";
	case EDEADLK: return "EDEADLK";
	case ENOSYS: return "ENOSYS";
	case EOVERFLOW: return "EOVERFLOW";
	case EOPNOTSUPP: return "EOPNOTSUPP";
	case ETIMEDOUT: return "ETIMEDOUT";
	case EINTR: return "EINTR";
	default:
		snprintf(buf, sizeof(buf), "E%d", e);
		return buf;
	}
}

static int64_t now_ns(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return (int64_t)ts.tv_sec * 1000000000 + ts.tv_nsec;
}

static const struct buffer *find_buffer(const struct file *f, uint32_t id)
{
	for (size_t i = 0; i < f->n_buffers; i++)
		if (f->buffers[i].id == id)
			return &f->buffers[i];
	return NULL;
}

/* Memory layout of a dumb buffer per format. Two-plane formats are one dumb
 * allocation of 8 bpp: the Y plane, then the interleaved chroma plane. */
struct fmt_layout {
	uint32_t fourcc;
	uint32_t bpp;     /* plane 0 */
	int two_plane;    /* 1: Y + interleaved CbCr */
	uint32_t vsub;    /* chroma rows divisor (2 for 4:2:0, 1 for 4:2:2) */
};

static const struct fmt_layout *find_layout(uint32_t fourcc)
{
	static const struct fmt_layout table[] = {
		{ DRM_FORMAT_XRGB8888, 32, 0, 0 }, { DRM_FORMAT_ARGB8888, 32, 0, 0 },
		{ DRM_FORMAT_XBGR8888, 32, 0, 0 }, { DRM_FORMAT_ABGR8888, 32, 0, 0 },
		{ DRM_FORMAT_RGBX8888, 32, 0, 0 }, { DRM_FORMAT_RGBA8888, 32, 0, 0 },
		{ DRM_FORMAT_BGRX8888, 32, 0, 0 }, { DRM_FORMAT_BGRA8888, 32, 0, 0 },
		{ DRM_FORMAT_XRGB2101010, 32, 0, 0 }, { DRM_FORMAT_ARGB2101010, 32, 0, 0 },
		{ DRM_FORMAT_XBGR2101010, 32, 0, 0 }, { DRM_FORMAT_ABGR2101010, 32, 0, 0 },
		{ DRM_FORMAT_RGB888, 24, 0, 0 },      { DRM_FORMAT_BGR888, 24, 0, 0 },
		{ DRM_FORMAT_RGB565, 16, 0, 0 },      { DRM_FORMAT_BGR565, 16, 0, 0 },
		{ DRM_FORMAT_XRGB1555, 16, 0, 0 },    { DRM_FORMAT_ARGB1555, 16, 0, 0 },
		{ DRM_FORMAT_XRGB4444, 16, 0, 0 },    { DRM_FORMAT_ARGB4444, 16, 0, 0 },
		{ DRM_FORMAT_YUYV, 16, 0, 0 },        { DRM_FORMAT_YVYU, 16, 0, 0 },
		{ DRM_FORMAT_UYVY, 16, 0, 0 },        { DRM_FORMAT_VYUY, 16, 0, 0 },
		{ DRM_FORMAT_C8, 8, 0, 0 },           { DRM_FORMAT_R8, 8, 0, 0 },
		{ DRM_FORMAT_NV12, 8, 1, 2 },         { DRM_FORMAT_NV21, 8, 1, 2 },
		{ DRM_FORMAT_NV16, 8, 1, 1 },         { DRM_FORMAT_NV61, 8, 1, 1 },
	};
	for (size_t i = 0; i < sizeof(table) / sizeof(table[0]); i++)
		if (table[i].fourcc == fourcc)
			return &table[i];
	return NULL;
}

/* True when the frame-layer buffer B is made with the AFBC layout: the
 * AFBC frame-layer opt-in is on and B's modifier is one afbc_block takes
 * (the composition modifier's rule, without linear). */
static bool buffer_is_afbc(const struct file *f, const struct buffer *b)
{
	uint32_t bw, bh;
	return f->afbc_layers && afbc_block(b->modifier, &bw, &bh);
}

/* Skip reason of a buffer that cannot be made on any device, or NULL. Only
 * linear (0) and implicit (DRM_FORMAT_MOD_INVALID) modifiers can be dumb;
 * with the AFBC frame-layer opt-in on, an AFBC modifier too, for a 32 bpp
 * single-plane format whose size has an AFBC layout. */
static const char *buffer_unsupported(const struct file *f, const struct buffer *b)
{
	const struct fmt_layout *lay = find_layout(b->fourcc);
	if (!lay)
		return "unsupported-format";
	bool afbc = buffer_is_afbc(f, b);
	if (!afbc && b->modifier != DRM_FORMAT_MOD_LINEAR &&
	    b->modifier != DRM_FORMAT_MOD_INVALID)
		return "unsupported-modifier";
	if (b->width == 0 || b->height == 0)
		return "empty-buffer";
	struct afbc_layout l;
	if (afbc && (lay->bpp != 32 || lay->two_plane ||
		     !afbc_layout(b->width, b->height, b->modifier, &l)))
		return "afbc-layer-layout";
	return NULL;
}

/* --- device ---------------------------------------------------------------- */

struct device {
	int fd;
	drmModeRes *res;
	uint64_t blend_value[BLEND_COUNT];
	bool blend_from_device;
};

/* Kernel enum values of "pixel blend mode" (include/drm/drm_blend.h:
 * DRM_MODE_BLEND_PREMULTI 0, DRM_MODE_BLEND_COVERAGE 1,
 * DRM_MODE_BLEND_PIXEL_NONE 2), used when no plane of the device exposes the
 * property; otherwise the values are taken from the property's enum names. */
static void read_blend_values(struct device *d)
{
	d->blend_value[BLEND_PREMUL] = 0;
	d->blend_value[BLEND_COVERAGE] = 1;
	d->blend_value[BLEND_OPAQUE] = 2;
	drmModePlaneRes *pr = drmModeGetPlaneResources(d->fd);
	if (!pr)
		return;
	for (uint32_t i = 0; i < pr->count_planes && !d->blend_from_device; i++) {
		drmModeObjectProperties *props =
			drmModeObjectGetProperties(d->fd, pr->planes[i], DRM_MODE_OBJECT_PLANE);
		if (!props)
			continue;
		for (uint32_t j = 0; j < props->count_props && !d->blend_from_device; j++) {
			drmModePropertyRes *p = drmModeGetProperty(d->fd, props->props[j]);
			if (!p)
				continue;
			if (!strcmp(p->name, "pixel blend mode") && (p->flags & DRM_MODE_PROP_ENUM)) {
				for (int k = 0; k < p->count_enums; k++) {
					const char *n = p->enums[k].name;
					uint64_t v = p->enums[k].value;
					if (!strcmp(n, "None"))
						d->blend_value[BLEND_OPAQUE] = v;
					else if (!strcmp(n, "Pre-multiplied"))
						d->blend_value[BLEND_PREMUL] = v;
					else if (!strcmp(n, "Coverage"))
						d->blend_value[BLEND_COVERAGE] = v;
				}
				d->blend_from_device = true;
			}
			drmModeFreeProperty(p);
		}
		drmModeFreeObjectProperties(props);
	}
	drmModeFreePlaneResources(pr);
}

static void open_device(struct device *d, const char *node)
{
	memset(d, 0, sizeof(*d));
	d->fd = open(node, O_RDWR | O_CLOEXEC);
	if (d->fd < 0)
		fatal("%s: %s", node, strerror(errno));
	drmVersion *v = drmGetVersion(d->fd);
	if (!v)
		fatal("%s: not a DRM device (%s)", node, strerror(errno));
	fprintf(stderr, PROG ": %s: driver %s %d.%d.%d\n", node, v->name, v->version_major,
		v->version_minor, v->version_patchlevel);
	drmFreeVersion(v);
	/* The first opener is master already; otherwise ask (fails while a
	 * compositor holds master). */
	if (drmIsMaster(d->fd) == 0 && drmSetMaster(d->fd) != 0)
		fatal("%s: cannot become DRM master: %s (stop the compositor first)", node,
		      strerror(errno));
	if (drmSetClientCap(d->fd, DRM_CLIENT_CAP_UNIVERSAL_PLANES, 1) != 0)
		fatal("%s: DRM_CLIENT_CAP_UNIVERSAL_PLANES: %s", node, strerror(errno));
	if (drmSetClientCap(d->fd, DRM_CLIENT_CAP_ATOMIC, 1) != 0)
		fatal("%s: DRM_CLIENT_CAP_ATOMIC: %s", node, strerror(errno));
	uint64_t dumb = 0;
	if (drmGetCap(d->fd, DRM_CAP_DUMB_BUFFER, &dumb) != 0 || !dumb)
		fatal("%s: no dumb buffer support", node);
	d->res = drmModeGetResources(d->fd);
	if (!d->res)
		fatal("%s: drmModeGetResources: %s", node, strerror(errno));
	read_blend_values(d);
}

static int crtc_index(const struct device *d, uint32_t crtc_id)
{
	for (int i = 0; i < d->res->count_crtcs; i++)
		if (d->res->crtcs[i] == crtc_id)
			return i;
	return -1;
}

/* A dumb buffer and its framebuffer, made for one frame. */
struct real_fb {
	uint32_t file_id; /* buffer id in the xcheck file */
	uint32_t handle;
	uint32_t fb_id;
};

static void destroy_fb(int fd, struct real_fb *fb)
{
	if (fb->fb_id)
		drmModeRmFB(fd, fb->fb_id);
	if (fb->handle) {
		struct drm_mode_destroy_dumb dd = { .handle = fb->handle };
		drmIoctl(fd, DRM_IOCTL_MODE_DESTROY_DUMB, &dd);
	}
	fb->fb_id = fb->handle = 0;
}

/* Returns NULL, or a skip reason (static string, or written to buf). */
static const char *create_fb(int fd, const struct buffer *b, struct real_fb *fb, char *buf,
			     size_t buflen)
{
	const struct fmt_layout *lay = find_layout(b->fourcc);
	struct drm_mode_create_dumb cd = { 0 };
	cd.width = b->width;
	cd.height = b->height;
	cd.bpp = lay->bpp;
	if (lay->two_plane)
		cd.height = b->height + (b->height + lay->vsub - 1) / lay->vsub;
	if (drmIoctl(fd, DRM_IOCTL_MODE_CREATE_DUMB, &cd) != 0) {
		snprintf(buf, buflen, "dumb-%s", errno_name(errno));
		return buf;
	}
	fb->handle = cd.handle;
	uint32_t handles[4] = { cd.handle }, pitches[4] = { cd.pitch }, offsets[4] = { 0 };
	if (lay->two_plane) {
		handles[1] = cd.handle;
		pitches[1] = cd.pitch;
		offsets[1] = cd.pitch * b->height;
	}
	if (drmModeAddFB2(fd, b->width, b->height, b->fourcc, handles, pitches, offsets,
			  &fb->fb_id, 0) != 0) {
		fb->fb_id = 0;
		snprintf(buf, buflen, "addfb-%s", errno_name(errno));
		destroy_fb(fd, fb);
		return buf;
	}
	return NULL;
}

/* An AFBC framebuffer of W x H, FOURCC (32 bpp), modifier M: the layout of
 * afbc_layout in one dumb buffer, added with drmModeAddFB2WithModifiers and
 * DRM_MODE_FB_MODIFIERS. Never mapped or written: a dumb buffer is
 * zero-filled and TEST_ONLY reads no pixel. Shared by the composition
 * buffer and the AFBC frame-layer buffers. Returns NULL, or a skip reason:
 * LAYOUT_STEP when there is no layout or the dumb buffer does not match it,
 * dumb-<ERRNO>, addfb-<ERRNO>; a failure also writes one stderr line
 * "<WHAT> modifier=... fb=... dumb=... pitch=... size=... afbc_size=...:
 * <reason>". */
static const char *create_afbc_fb(int fd, uint32_t w, uint32_t h, uint32_t fourcc, uint64_t m,
				  const char *layout_step, const char *what, struct real_fb *fb,
				  char *buf, size_t buflen)
{
	struct afbc_layout l;
	struct drm_mode_create_dumb cd = { 0 };
	const char *step = NULL;
	int err = 0;
	if (!afbc_layout(w, h, m, &l)) {
		memset(&l, 0, sizeof(l));
		step = layout_step;
	} else {
		cd.width = l.dumb_w;
		cd.height = l.dumb_h;
		cd.bpp = 32;
		if (drmIoctl(fd, DRM_IOCTL_MODE_CREATE_DUMB, &cd) != 0) {
			err = errno;
			step = "dumb";
		} else {
			fb->handle = cd.handle;
			if (cd.pitch != l.pitch || cd.size < l.afbc_size) {
				step = layout_step;
			} else {
				uint32_t handles[4] = { cd.handle }, pitches[4] = { cd.pitch };
				uint32_t offsets[4] = { 0 };
				uint64_t mods[4] = { m };
				if (drmModeAddFB2WithModifiers(fd, w, h, fourcc, handles, pitches,
							       offsets, mods, &fb->fb_id,
							       DRM_MODE_FB_MODIFIERS) != 0) {
					err = errno;
					fb->fb_id = 0;
					step = "addfb";
				}
			}
		}
	}
	if (!step)
		return NULL;
	if (err)
		snprintf(buf, buflen, "%s-%s", step, errno_name(err));
	else
		snprintf(buf, buflen, "%s", step);
	fprintf(stderr, "%s modifier=0x%016" PRIx64 " fb=%" PRIu32 "x%" PRIu32
		" dumb=%" PRIu32 "x%" PRIu32 " pitch=%" PRIu32 " size=%" PRIu64
		" afbc_size=%" PRIu64 ": %s\n",
		what, m, w, h, l.dumb_w, l.dumb_h, (uint32_t)cd.pitch, (uint64_t)cd.size, l.afbc_size,
		buf);
	destroy_fb(fd, fb);
	return buf;
}

/* The composition framebuffer of W x H, XR24, with modifier M: linear as
 * create_fb, or an AFBC layout (create_afbc_fb, skip reason comp-layout,
 * stderr line "composition-fb:"). */
static const char *create_comp_fb(int fd, uint32_t w, uint32_t h, uint64_t m, struct real_fb *fb,
				  char *buf, size_t buflen)
{
	if (m == DRM_FORMAT_MOD_LINEAR) {
		const struct buffer cb = { .width = w, .height = h,
					   .fourcc = DRM_FORMAT_XRGB8888,
					   .modifier = DRM_FORMAT_MOD_LINEAR };
		return create_fb(fd, &cb, fb, buf, buflen);
	}
	return create_afbc_fb(fd, w, h, DRM_FORMAT_XRGB8888, m, "comp-layout", "composition-fb:",
			      fb, buf, buflen);
}

/* A frame-layer framebuffer: create_fb, or with the AFBC frame-layer opt-in
 * and an AFBC modifier create_afbc_fb (skip reason afbc-layer-layout, stderr
 * line "afbc-layer-fb: buffer=<id>"). */
static const char *create_layer_fb(int fd, const struct file *f, const struct buffer *b,
				   struct real_fb *fb, char *buf, size_t buflen)
{
	if (!buffer_is_afbc(f, b))
		return create_fb(fd, b, fb, buf, buflen);
	char what[48];
	snprintf(what, sizeof(what), "afbc-layer-fb: buffer=%" PRIu32, b->id);
	return create_afbc_fb(fd, b->width, b->height, b->fourcc, b->modifier,
			      "afbc-layer-layout", what, fb, buf, buflen);
}

/* --- modeset opt-in -------------------------------------------------------- */

/* Id of the property NAME of object OBJ, or 0. */
static uint32_t find_prop(int fd, uint32_t obj, uint32_t type, const char *name)
{
	uint32_t id = 0;
	drmModeObjectProperties *props = drmModeObjectGetProperties(fd, obj, type);
	if (!props)
		return 0;
	for (uint32_t i = 0; i < props->count_props && !id; i++) {
		drmModePropertyRes *p = drmModeGetProperty(fd, props->props[i]);
		if (!p)
			continue;
		if (!strcmp(p->name, name))
			id = p->prop_id;
		drmModeFreeProperty(p);
	}
	drmModeFreeObjectProperties(props);
	return id;
}

/* The mode of a TEST_ONLY modeset of an inactive CRTC. */
struct modeset {
	uint32_t connector;
	drmModeModeInfo mode;
	uint32_t blob; /* MODE_ID blob, destroyed after the frame */
};

/* True if connector C is bound (through its current encoder) to a CRTC other
 * than CRTC_ID that has a mode set: a modeset to it would take that CRTC's
 * output away, so its reject would not be a plane answer. */
static bool on_other_active_crtc(int fd, const drmModeConnector *c, uint32_t crtc_id)
{
	if (!c->encoder_id)
		return false;
	drmModeEncoder *enc = drmModeGetEncoder(fd, c->encoder_id);
	if (!enc)
		return false;
	uint32_t other = enc->crtc_id;
	drmModeFreeEncoder(enc);
	if (!other || other == crtc_id)
		return false;
	drmModeCrtc *oc = drmModeGetCrtc(fd, other);
	bool active = oc && oc->mode_valid;
	drmModeFreeCrtc(oc);
	return active;
}

/* The first connector in resource order that is connected, has an encoder
 * whose possible_crtcs include the CRTC (id CRTC_ID, index CIDX) and is not
 * bound to a different active CRTC, with its preferred mode
 * (DRM_MODE_TYPE_PREFERRED, else its first mode). Returns 1 if found, 0 if no
 * connector could drive the CRTC at all, -1 if some could but every one drives
 * another active CRTC. */
static int find_modeset(const struct device *d, int cidx, uint32_t crtc_id,
			struct modeset *ms)
{
	int fd = d->fd;
	bool busy = false;
	for (int i = 0; i < d->res->count_connectors; i++) {
		drmModeConnector *c = drmModeGetConnector(fd, d->res->connectors[i]);
		if (!c)
			continue;
		bool usable = false;
		if (c->connection == DRM_MODE_CONNECTED && c->count_modes > 0) {
			for (int e = 0; e < c->count_encoders && !usable; e++) {
				drmModeEncoder *enc = drmModeGetEncoder(fd, c->encoders[e]);
				if (!enc)
					continue;
				usable = (enc->possible_crtcs & (1u << cidx)) != 0;
				drmModeFreeEncoder(enc);
			}
		}
		if (usable && on_other_active_crtc(fd, c, crtc_id)) {
			busy = true;
			usable = false;
		}
		if (usable) {
			int m = 0;
			for (int k = 0; k < c->count_modes; k++)
				if (c->modes[k].type & DRM_MODE_TYPE_PREFERRED) {
					m = k;
					break;
				}
			ms->connector = c->connector_id;
			ms->mode = c->modes[m];
			drmModeFreeConnector(c);
			return 1;
		}
		drmModeFreeConnector(c);
	}
	return busy ? -1 : 0;
}

/* Adds the connector's CRTC_ID, the CRTC's MODE_ID (a new blob the first
 * time, MS->blob after that) and ACTIVE=1
 * to REQ. Returns NULL, or a skip reason (static string, or written to buf). */
static const char *add_modeset(int fd, uint32_t crtc_id, struct modeset *ms,
			       drmModeAtomicReq *req, char *buf, size_t buflen)
{
	uint32_t conn_crtc = find_prop(fd, ms->connector, DRM_MODE_OBJECT_CONNECTOR, "CRTC_ID");
	uint32_t mode_id = find_prop(fd, crtc_id, DRM_MODE_OBJECT_CRTC, "MODE_ID");
	uint32_t active = find_prop(fd, crtc_id, DRM_MODE_OBJECT_CRTC, "ACTIVE");
	if (!conn_crtc || !mode_id || !active)
		return "modeset-property";
	/* The apply-repeat opt-in calls this once per request of the frame:
	 * the blob made for the first one is used again. */
	if (!ms->blob) {
		int ret = drmModeCreatePropertyBlob(fd, &ms->mode, sizeof(ms->mode), &ms->blob);
		if (ret != 0) {
			ms->blob = 0;
			snprintf(buf, buflen, "modeset-blob-%s",
				 errno_name(ret < 0 ? -ret : errno));
			return buf;
		}
	}
	if (drmModeAtomicAddProperty(req, ms->connector, conn_crtc, crtc_id) < 0 ||
	    drmModeAtomicAddProperty(req, crtc_id, mode_id, ms->blob) < 0 ||
	    drmModeAtomicAddProperty(req, crtc_id, active, 1) < 0)
		return "modeset-property";
	return NULL;
}

/* --- apply-repeat opt-in --------------------------------------------------- */

/* Statistics of the repeat apply times (PROTOCOL-real.md, "Apply-repeat
 * opt-in"): the median (for an even count, the floor of the mean of the two
 * middle values) and nearest-rank percentiles. */
struct apply_stats {
	int64_t med, min, max, p10, p90;
};

static int cmp_i64(const void *a, const void *b)
{
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

/* 1-based nearest rank of percentile P (1..100) of N >= 1 sorted values:
 * ceil(P * N / 100). */
static size_t nearest_rank(unsigned p, size_t n)
{
	size_t k = (p * n + 99) / 100;
	return k ? k : 1;
}

/* Sorts V (N >= 1 values, none negative) in place and fills S. */
static void apply_stats(int64_t *v, size_t n, struct apply_stats *s)
{
	qsort(v, n, sizeof(*v), cmp_i64);
	s->min = v[0];
	s->max = v[n - 1];
	if (n % 2)
		s->med = v[n / 2];
	else
		s->med = v[n / 2 - 1] + (v[n / 2] - v[n / 2 - 1]) / 2;
	s->p10 = v[nearest_rank(10, n) - 1];
	s->p90 = v[nearest_rank(90, n) - 1];
}

/* The trailing fields of a frame line with the opt-in on, each after one
 * space (the first after LEAD): "apply_n=0", or the count and statistics of
 * the N timed values in V (sorted in place). */
static void print_apply_fields(FILE *out, const char *lead, int64_t *v, size_t n)
{
	if (!n) {
		fprintf(out, "%sapply_n=0", lead);
		return;
	}
	struct apply_stats s;
	apply_stats(v, n, &s);
	fprintf(out,
		"%sapply_n=%zu apply_med_ns=%" PRId64 " apply_min_ns=%" PRId64
		" apply_max_ns=%" PRId64 " apply_p10_ns=%" PRId64 " apply_p90_ns=%" PRId64,
		lead, n, s.med, s.min, s.max, s.p10, s.p90);
}

/* --- per-frame run --------------------------------------------------------- */

static bool verbose;

static void log_handler(enum liftoff_log_priority priority, const char *fmt, va_list args)
{
	if (!verbose && priority != LIFTOFF_ERROR)
		return;
	fputs("libliftoff: ", stderr);
	vfprintf(stderr, fmt, args);
	fputc('\n', stderr);
}

enum reg_mode { REG_CRTC, REG_ALL };

struct run {
	const struct file *f;
	/* f->composition: every frame line ends with " comp=<plane-id|->". */
	struct device *dev; /* NULL in --dry-run */
	enum reg_mode reg;
	int64_t timeout_ns;
};

static void print_skipped(const struct run *r, size_t index, const struct frame *fr,
			  const char *reason)
{
	printf("frame %zu %s liftoff verdict=skipped:%s placed=0/%zu planes=", index, fr->name,
	       reason, fr->n_layers);
	if (!fr->n_layers)
		putchar('-');
	for (size_t i = 0; i < fr->n_layers; i++)
		printf("%s%zu:-", i ? "," : "", i);
	printf(" composed=- apply_ns=0 test_ns=0%s", r->f->composition ? " comp=-" : "");
	/* Apply-repeat opt-in: a skipped frame had no apply to repeat. */
	if (r->f->apply_repeat)
		fputs(" apply_n=0", stdout);
	putchar('\n');
	fflush(stdout);
}

/* Registers the planes libliftoff may use for this CRTC. REG_CRTC: only the
 * planes whose possible_crtcs include it, so that libliftoff does not disable
 * planes of other CRTCs in its requests. REG_ALL: every plane, as
 * liftoff_device_register_all_planes does. */
static int register_planes(struct liftoff_device *ld, int fd, int crtc_idx, enum reg_mode reg)
{
	if (reg == REG_ALL)
		return liftoff_device_register_all_planes(ld);
	drmModePlaneRes *pr = drmModeGetPlaneResources(fd);
	if (!pr)
		return -errno;
	int ret = 0;
	for (uint32_t i = 0; i < pr->count_planes && ret == 0; i++) {
		drmModePlane *p = drmModeGetPlane(fd, pr->planes[i]);
		if (!p) {
			ret = -errno;
			break;
		}
		if (p->possible_crtcs & (1u << crtc_idx)) {
			if (!liftoff_plane_create(ld, p->plane_id))
				ret = -EINVAL;
		}
		drmModeFreePlane(p);
	}
	drmModeFreePlaneResources(pr);
	return ret;
}

/* What a frame's libliftoff objects are made of: the frame, its CRTC index,
 * its framebuffers, the zpos ranks of its layers and the composition
 * framebuffer and size (composition layer on). */
struct lo_input {
	const struct run *r;
	const struct frame *fr;
	int cidx;
	const uint32_t *layer_fb;
	const size_t *rank;
	uint32_t comp_fb_id;
	uint32_t mode_w, mode_h;
};

/* A frame's libliftoff objects. LAYERS has room for the frame's layers and
 * is owned by the caller. */
struct lo {
	struct liftoff_device *ld;
	struct liftoff_output *out;
	struct liftoff_layer **layers;
	struct liftoff_layer *comp;
};

/* Creates the liftoff device, registers the planes, creates the output, the
 * frame's layers and (composition layer on) the composition layer. Returns
 * NULL, or a skip reason; what was made is in O either way (lo_destroy). */
static const char *lo_create(const struct lo_input *in, struct lo *o)
{
	const struct run *r = in->r;
	const struct frame *fr = in->fr;
	const struct device *d = r->dev;
	int fd = d->fd;
	size_t n = fr->n_layers;
	/* With the composition layer at zpos 0 (below every frame layer, as in
	 * libliftoff's example/compositor.c), the frame layers start at 1. */
	size_t zbase = r->f->composition ? 1 : 0;

	o->ld = liftoff_device_create(fd);
	if (!o->ld)
		return "liftoff-device";
	if (register_planes(o->ld, fd, in->cidx, r->reg) != 0)
		return "liftoff-planes";
	o->out = liftoff_output_create(o->ld, fr->output);
	if (!o->out)
		return "liftoff-output";
	for (size_t i = 0; i < n; i++) {
		const struct layer *l = &fr->layers[i];
		struct liftoff_layer *ll = liftoff_layer_create(o->out);
		if (!ll)
			return "liftoff-layer";
		o->layers[i] = ll;
		int ret = 0;
		ret |= liftoff_layer_set_property(ll, "FB_ID", in->layer_fb[i]);
		ret |= liftoff_layer_set_property(ll, "SRC_X", (uint64_t)l->src[0] << 16);
		ret |= liftoff_layer_set_property(ll, "SRC_Y", (uint64_t)l->src[1] << 16);
		ret |= liftoff_layer_set_property(ll, "SRC_W", (uint64_t)l->src[2] << 16);
		ret |= liftoff_layer_set_property(ll, "SRC_H", (uint64_t)l->src[3] << 16);
		ret |= liftoff_layer_set_property(ll, "CRTC_X", (uint64_t)l->dst[0]);
		ret |= liftoff_layer_set_property(ll, "CRTC_Y", (uint64_t)l->dst[1]);
		ret |= liftoff_layer_set_property(ll, "CRTC_W", (uint64_t)l->dst[2]);
		ret |= liftoff_layer_set_property(ll, "CRTC_H", (uint64_t)l->dst[3]);
		ret |= liftoff_layer_set_property(ll, "zpos", zbase + in->rank[i]);
		ret |= liftoff_layer_set_property(ll, "alpha", l->alpha);
		ret |= liftoff_layer_set_property(ll, "pixel blend mode",
						  d->blend_value[l->blend]);
		ret |= liftoff_layer_set_property(ll, "rotation", l->rotation);
		if (ret)
			return "liftoff-property";
	}
	if (r->f->composition) {
		/* The whole mode from the composition framebuffer. alpha, blend
		 * mode and rotation stay unset (plane defaults); XR24 has no
		 * alpha channel, so the layer is opaque. */
		o->comp = liftoff_layer_create(o->out);
		if (!o->comp)
			return "liftoff-layer";
		int ret = 0;
		ret |= liftoff_layer_set_property(o->comp, "FB_ID", in->comp_fb_id);
		ret |= liftoff_layer_set_property(o->comp, "SRC_X", 0);
		ret |= liftoff_layer_set_property(o->comp, "SRC_Y", 0);
		ret |= liftoff_layer_set_property(o->comp, "SRC_W", (uint64_t)in->mode_w << 16);
		ret |= liftoff_layer_set_property(o->comp, "SRC_H", (uint64_t)in->mode_h << 16);
		ret |= liftoff_layer_set_property(o->comp, "CRTC_X", 0);
		ret |= liftoff_layer_set_property(o->comp, "CRTC_Y", 0);
		ret |= liftoff_layer_set_property(o->comp, "CRTC_W", in->mode_w);
		ret |= liftoff_layer_set_property(o->comp, "CRTC_H", in->mode_h);
		ret |= liftoff_layer_set_property(o->comp, "zpos", 0);
		if (ret)
			return "liftoff-property";
		liftoff_output_set_composition_layer(o->out, o->comp);
	}
	return NULL;
}

/* Frees what lo_create made (not O->layers itself) and clears O's entries. */
static void lo_destroy(struct lo *o, size_t n)
{
	for (size_t i = 0; i < n; i++) {
		if (o->layers[i])
			liftoff_layer_destroy(o->layers[i]);
		o->layers[i] = NULL;
	}
	if (o->comp)
		liftoff_layer_destroy(o->comp);
	if (o->out)
		liftoff_output_destroy(o->out);
	if (o->ld)
		liftoff_device_destroy(o->ld);
	o->comp = NULL;
	o->out = NULL;
	o->ld = NULL;
}

/* The apply-repeat opt-in (PROTOCOL-real.md): r->f->apply_repeat more
 * liftoff_output_apply calls of a frame whose first apply returned 0. Each
 * repeat makes a new liftoff device, planes, output and layers (lo_create)
 * and a new request, so that libliftoff has no previous allocation to reuse
 * and runs its full search, as in the first apply; MS (modeset frames) puts
 * the same modeset properties, with the same mode blob, in each request.
 * Only liftoff_output_apply is timed; there is no final TEST_ONLY commit.
 * The flags are the first apply's: TEST_ONLY trials, never a real commit.
 * Writes the times to NS and returns how many there are: all of them, or
 * those before the first repeat that failed (one stderr line). */
static unsigned run_repeats(const struct lo_input *in, size_t index, struct modeset *ms,
			    uint32_t flags, int64_t *ns)
{
	const struct run *r = in->r;
	size_t n = in->fr->n_layers;
	unsigned want = r->f->apply_repeat, done = 0;
	struct lo o = { .layers = calloc(n ? n : 1, sizeof(*o.layers)) };
	if (!o.layers) {
		fprintf(stderr, PROG ": frame %zu: apply repeats: out of memory\n", index);
		return 0;
	}
	for (unsigned k = 0; k < want; k++) {
		char reason[64];
		const char *skip = lo_create(in, &o);
		drmModeAtomicReq *req = NULL;
		if (!skip) {
			req = drmModeAtomicAlloc();
			if (!req)
				skip = "atomic-alloc";
		}
		if (!skip && ms)
			skip = add_modeset(r->dev->fd, in->fr->output, ms, req, reason,
					   sizeof(reason));
		if (!skip) {
			struct liftoff_output_apply_options opts = { .timeout_ns = r->timeout_ns };
			int64_t t0 = now_ns();
			int ret = liftoff_output_apply(o.out, req, flags, &opts);
			int64_t t = now_ns() - t0;
			if (ret == 0) {
				ns[done++] = t;
			} else {
				snprintf(reason, sizeof(reason), "apply-%s",
					 errno_name(ret < 0 ? -ret : ret));
				skip = reason;
			}
		}
		if (req)
			drmModeAtomicFree(req);
		lo_destroy(&o, n);
		if (skip) {
			fprintf(stderr, PROG ": frame %zu: apply repeat %u of %u: %s; %u timed\n",
				index, k + 1, want, skip, done);
			break;
		}
	}
	free(o.layers);
	return done;
}

static void run_frame(struct run *r, size_t index, const struct frame *fr)
{
	size_t n = fr->n_layers;
	char reason[64];
	lineno = fr->line;

	for (size_t i = 0; i < n; i++) {
		const struct buffer *b = find_buffer(r->f, fr->layers[i].buffer);
		if (!b) {
			print_skipped(r, index, fr, "unknown-buffer");
			return;
		}
		const char *why = buffer_unsupported(r->f, b);
		if (why) {
			print_skipped(r, index, fr, why);
			return;
		}
	}
	if (!r->dev) {
		print_skipped(r, index, fr, "dry-run");
		return;
	}
	struct device *d = r->dev;
	int fd = d->fd;
	int cidx = crtc_index(d, fr->output);
	if (cidx < 0) {
		print_skipped(r, index, fr, "unknown-output");
		return;
	}
	drmModeCrtc *crtc = drmModeGetCrtc(fd, fr->output);
	bool active = crtc && crtc->mode_valid;
	/* The composition layer covers the CRTC's mode. */
	uint32_t mode_w = active ? crtc->mode.hdisplay : 0;
	uint32_t mode_h = active ? crtc->mode.vdisplay : 0;
	drmModeFreeCrtc(crtc);
	/* With "liftoff-modeset on", an inactive CRTC is tested with a
	 * TEST_ONLY modeset to a connector's preferred mode (modeset.blob is
	 * made once the request exists). */
	bool do_modeset = false;
	struct modeset modeset = { 0 };
	if (!active) {
		if (!r->f->modeset) {
			print_skipped(r, index, fr, "crtc-inactive");
			return;
		}
		int found = find_modeset(d, cidx, fr->output, &modeset);
		if (found <= 0) {
			print_skipped(r, index, fr,
				      found ? "modeset-no-free-connector" : "no-mode");
			return;
		}
		do_modeset = true;
		mode_w = modeset.mode.hdisplay;
		mode_h = modeset.mode.vdisplay;
		fprintf(stderr, PROG ": frame %zu: TEST_ONLY modeset of CRTC %" PRIu32
			" to connector %" PRIu32 " mode %s (%ux%u)\n",
			index, fr->output, modeset.connector, modeset.mode.name, mode_w, mode_h);
	}

	/* Framebuffers, one per distinct buffer id of the frame. */
	struct real_fb *fbs = calloc(n ? n : 1, sizeof(*fbs));
	uint32_t *layer_fb = calloc(n ? n : 1, sizeof(*layer_fb));
	size_t n_fbs = 0;
	const char *skip = NULL;
	for (size_t i = 0; i < n && !skip; i++) {
		uint32_t id = fr->layers[i].buffer;
		size_t k;
		for (k = 0; k < n_fbs; k++)
			if (fbs[k].file_id == id)
				break;
		if (k == n_fbs) {
			fbs[k].file_id = id;
			skip = create_layer_fb(fd, r->f, find_buffer(r->f, id), &fbs[k], reason,
					       sizeof(reason));
			if (skip)
				break;
			n_fbs++;
		}
		layer_fb[i] = fbs[k].fb_id;
	}
	/* The composition framebuffer: XR24 of the mode's size (mode_w x
	 * mode_h, the one source of the composition size), linear or with the
	 * file's composition modifier, made and freed like the layers'
	 * framebuffers. */
	struct real_fb comp_fb = { 0 };
	if (!skip && r->f->composition)
		skip = create_comp_fb(fd, mode_w, mode_h, r->f->comp_modifier, &comp_fb, reason,
				      sizeof(reason));

	size_t *rank = calloc(n ? n : 1, sizeof(*rank));
	/* Layer zpos = rank of a stable sort by z (equal z: later on top), as
	 * in driver.c. */
	for (size_t i = 0; i < n; i++)
		for (size_t j = 0; j < n; j++)
			if (fr->layers[j].z < fr->layers[i].z ||
			    (fr->layers[j].z == fr->layers[i].z && j < i))
				rank[i]++;
	const struct lo_input in = {
		.r = r,
		.fr = fr,
		.cidx = cidx,
		.layer_fb = layer_fb,
		.rank = rank,
		.comp_fb_id = comp_fb.fb_id,
		.mode_w = mode_w,
		.mode_h = mode_h,
	};
	struct lo o = { .layers = calloc(n ? n : 1, sizeof(*o.layers)) };
	drmModeAtomicReq *req = NULL;

	if (!skip)
		skip = lo_create(&in, &o);
	if (!skip) {
		req = drmModeAtomicAlloc();
		if (!req)
			skip = "atomic-alloc";
	}
	/* libliftoff keeps what the request holds before liftoff_output_apply
	 * and adds its planes after it. */
	if (!skip && do_modeset)
		skip = add_modeset(fd, fr->output, &modeset, req, reason, sizeof(reason));
	/* Modeset frames: libliftoff's own test commits and the final one
	 * carry ALLOW_MODESET; every commit stays TEST_ONLY. */
	uint32_t flags = do_modeset ? DRM_MODE_ATOMIC_ALLOW_MODESET : 0;

	if (skip) {
		print_skipped(r, index, fr, skip);
	} else {
		struct liftoff_output_apply_options opts = { .timeout_ns = r->timeout_ns };
		int64_t t0 = now_ns();
		int ret = liftoff_output_apply(o.out, req, flags, &opts);
		int64_t apply_ns = now_ns() - t0;
		if (ret != 0) {
			snprintf(reason, sizeof(reason), "apply-%s", errno_name(ret < 0 ? -ret : ret));
			print_skipped(r, index, fr, reason);
		} else {
			int64_t t1 = now_ns();
			int tret = drmModeAtomicCommit(fd, req, DRM_MODE_ATOMIC_TEST_ONLY | flags, NULL);
			/* libdrm returns -errno. */
			int terr = tret < 0 ? -tret : (tret ? EINVAL : 0);
			int64_t test_ns = now_ns() - t1;

			size_t placed = 0;
			char *pl = NULL, *co = NULL;
			size_t pl_len = 0, co_len = 0;
			FILE *ps = open_memstream(&pl, &pl_len);
			FILE *cs = open_memstream(&co, &co_len);
			bool any_composed = false;
			for (size_t i = 0; i < n; i++) {
				struct liftoff_plane *p = liftoff_layer_get_plane(o.layers[i]);
				if (p) {
					placed++;
					fprintf(ps, "%s%zu:%" PRIu32, i ? "," : "", i,
						liftoff_plane_get_id(p));
				} else {
					fprintf(ps, "%s%zu:-", i ? "," : "", i);
				}
				if (liftoff_layer_needs_composition(o.layers[i])) {
					fprintf(cs, "%s%zu", any_composed ? "," : "", i);
					any_composed = true;
				}
			}
			fclose(ps);
			fclose(cs);
			/* The apply-repeat opt-in: N more applies, each on fresh
			 * libliftoff objects and a fresh request. The line above
			 * (verdict, planes, apply_ns, test_ns) is the first
			 * apply's only. */
			int64_t *rep_ns = NULL;
			unsigned rep_done = 0;
			if (r->f->apply_repeat) {
				rep_ns = calloc(r->f->apply_repeat, sizeof(*rep_ns));
				if (rep_ns)
					rep_done = run_repeats(&in, index, do_modeset ? &modeset : NULL,
							       flags, rep_ns);
				else
					fprintf(stderr, PROG ": frame %zu: apply repeats: out of memory\n",
						index);
			}
			printf("frame %zu %s liftoff verdict=", index, fr->name);
			if (tret == 0)
				printf("accept");
			else
				printf("reject:%s", errno_name(terr));
			printf(" placed=%zu/%zu planes=%s composed=%s apply_ns=%" PRId64
			       " test_ns=%" PRId64,
			       placed, n, n ? pl : "-", any_composed ? co : "-", apply_ns, test_ns);
			if (o.comp) {
				struct liftoff_plane *cp = liftoff_layer_get_plane(o.comp);
				if (cp)
					printf(" comp=%" PRIu32, liftoff_plane_get_id(cp));
				else
					printf(" comp=-");
			}
			if (r->f->apply_repeat)
				print_apply_fields(stdout, " ", rep_ns, rep_done);
			putchar('\n');
			fflush(stdout);
			free(rep_ns);
			free(pl);
			free(co);
		}
	}

	if (req)
		drmModeAtomicFree(req);
	if (modeset.blob)
		drmModeDestroyPropertyBlob(fd, modeset.blob);
	lo_destroy(&o, n);
	for (size_t k = 0; k < n; k++)
		if (fbs[k].handle || fbs[k].fb_id)
			destroy_fb(fd, &fbs[k]);
	if (comp_fb.handle || comp_fb.fb_id)
		destroy_fb(fd, &comp_fb);
	free(rank);
	free(o.layers);
	free(layer_fb);
	free(fbs);
}

/* --- main ------------------------------------------------------------------ */

static void __attribute__((noreturn)) usage(void)
{
	fprintf(stderr,
		"usage: " PROG " (--device /dev/dri/cardN | --dry-run) [--register crtc|all]\n"
		"           [--timeout-ns N] [--verbose] FILE.xcheck\n"
		"       " PROG " --composition-layout WxH MODIFIER\n"
		"       " PROG " --apply-stats NS...\n");
	exit(2);
}

int main(int argc, char **argv)
{
	const char *device = NULL, *file = NULL;
	bool dry_run = false;
	struct run r = { .reg = REG_CRTC, .timeout_ns = INT64_C(60000000000) };

	/* The AFBC layout arithmetic alone, without a file or a device. */
	if (argc >= 2 && !strcmp(argv[1], "--composition-layout")) {
		unsigned w, h;
		int used = 0;
		uint64_t m;
		struct afbc_layout l;
		if (argc != 4 || sscanf(argv[2], "%ux%u%n", &w, &h, &used) != 2 ||
		    argv[2][used] != '\0' || argv[2][0] == '-' || !parse_hex_modifier(argv[3], &m))
			usage();
		if (!afbc_layout(w, h, m, &l))
			fatal("no AFBC layout for %s %s", argv[2], argv[3]);
		printf("aligned=%" PRIu32 "x%" PRIu32 " n=%" PRIu64 " afbc_size=%" PRIu64
		       " pitch=%" PRIu32 " dumb=%" PRIu32 "x%" PRIu32 "\n",
		       l.aligned_w, l.aligned_h, l.n, l.afbc_size, l.pitch, l.dumb_w, l.dumb_h);
		return 0;
	}

	/* The apply-repeat statistics alone (self-test): 1 to 1000 times in
	 * ns, decimal digits only. */
	if (argc >= 2 && !strcmp(argv[1], "--apply-stats")) {
		size_t n = (size_t)argc - 2;
		if (n < 1 || n > APPLY_REPEAT_MAX)
			usage();
		int64_t *v = calloc(n, sizeof(*v));
		if (!v)
			fatal("out of memory");
		for (size_t i = 0; i < n; i++) {
			const char *a = argv[i + 2];
			size_t len = strlen(a);
			char *end;
			errno = 0;
			long long x = strtoll(a, &end, 10);
			if (len < 1 || strspn(a, "0123456789") != len || errno || *end)
				usage();
			v[i] = x;
		}
		print_apply_fields(stdout, "", v, n);
		putchar('\n');
		free(v);
		return 0;
	}

	for (int i = 1; i < argc; i++) {
		const char *a = argv[i];
		if (!strcmp(a, "--device") && i + 1 < argc) {
			if (device)
				usage();
			device = argv[++i];
		} else if (!strcmp(a, "--dry-run")) {
			dry_run = true;
		} else if (!strcmp(a, "--register") && i + 1 < argc) {
			const char *v = argv[++i];
			if (!strcmp(v, "crtc"))
				r.reg = REG_CRTC;
			else if (!strcmp(v, "all"))
				r.reg = REG_ALL;
			else
				usage();
		} else if (!strcmp(a, "--timeout-ns") && i + 1 < argc) {
			char *end;
			errno = 0;
			long long v = strtoll(argv[++i], &end, 10);
			if (errno || *end || v <= 0)
				usage();
			r.timeout_ns = v;
		} else if (!strcmp(a, "--verbose")) {
			verbose = true;
		} else if (a[0] == '-' || file) {
			usage();
		} else {
			file = a;
		}
	}
	if (!file || (dry_run == (device != NULL)))
		usage();

	path = file;
	FILE *in = fopen(file, "r");
	if (!in)
		fatal("%s: %s", file, strerror(errno));
	struct file f;
	parse_file(&f, in);
	fclose(in);
	r.f = &f;
	/* Header echo of the directive (once; absent without it). */
	if (f.has_comp_modifier) {
		if (f.comp_modifier == DRM_FORMAT_MOD_LINEAR)
			fputs("composition-modifier: linear\n", stderr);
		else
			fprintf(stderr, "composition-modifier: 0x%016" PRIx64 "\n", f.comp_modifier);
	}
	if (f.afbc_layers)
		fputs("afbc-layers: on\n", stderr);

	struct device dev;
	if (device) {
		open_device(&dev, device);
		r.dev = &dev;
		fprintf(stderr, PROG ": pixel blend mode values %s: opaque=%" PRIu64
			" premul=%" PRIu64 " coverage=%" PRIu64 "\n",
			dev.blend_from_device ? "from the device" : "kernel defaults",
			dev.blend_value[BLEND_OPAQUE], dev.blend_value[BLEND_PREMUL],
			dev.blend_value[BLEND_COVERAGE]);
	}
	liftoff_log_set_priority(verbose ? LIFTOFF_DEBUG : LIFTOFF_ERROR);
	liftoff_log_set_handler(log_handler);

	for (size_t i = 0; i < f.n_frames; i++)
		run_frame(&r, i, &f.frames[i]);
	printf("done frames=%zu\n", f.n_frames);
	fflush(stdout);

	if (r.dev) {
		drmModeFreeResources(dev.res);
		close(dev.fd);
	}
	return 0;
}
