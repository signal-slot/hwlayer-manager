/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The R5F side of the ring phase (ring_probe.h; protocol in
 * m3_ring_probe.h). Freestanding C: <stdint.h>, <stdbool.h>, <stddef.h> and
 * the hooks only, so that it builds in the Zephyr image and on the host.
 *
 * Every latency sample is a round trip on the R5F's cycle counter: it starts
 * just after a ring entry of the R5F was published (head stored, then a
 * DSB) and ends at the cycle count read just before the poll of the command
 * ring that found the A53's answer. The A53's and the R5F's clocks are
 * unrelated; nothing here is a one-way time.
 *
 * The probe touches no display register.
 */
#include <stddef.h>

#include "ring_probe.h"

#define U(x) ((unsigned)(x))

enum { G_A2R_BUSY, G_R2A_BUSY, G_A2R_VSYNC, G_R2A_VSYNC };

struct cmd {
	uint32_t op, buf, seq, arg;
};

struct ctx {
	const struct rp_hooks *h;
	volatile struct m3_shared *s;
	struct rp_result *out;
	uint32_t mode;     /* M3_RP_MODE_* */
	uint32_t last_vs;  /* vsync count of the last drain (mode vsync) */
	uint32_t snap;     /* cmd_head seen at that drain */
	bool session;
	uint32_t last_seq;
	uint32_t epoch;
	uint32_t sample[M3_RP_SAMPLES_MAX];
	uint32_t nsample;
};

void rp_section_init(volatile struct m3_shared *s)
{
	volatile uint32_t *w = (volatile uint32_t *)s;
	const uint32_t app = M3_SHARED_ALIGN_UP(M3_RP_APP_BYTES, M3_SHARED_APP_ALIGN);

	s->hdr.magic = 0u;
	M3_SHARED_BARRIER_PUBLISH();
	for (size_t k = 1; k < sizeof(struct m3_shared) / 4u; k++) {
		w[k] = 0u;
	}
	s->hdr.version = M3_SHARED_VERSION;
	s->hdr.build_id = M3_SHARED_BUILD_ID;
	s->hdr.size = M3_RP_SIZE;
	s->hdr.cmd_off = M3_SHARED_CMD_OFF;
	s->hdr.cmd_entries = M3_SHARED_CMD_ENTRIES;
	s->hdr.evt_off = M3_SHARED_EVT_OFF;
	s->hdr.evt_entries = M3_SHARED_EVT_ENTRIES;
	s->hdr.app_off[0] = M3_SHARED_APP_OFF0;
	s->hdr.app_off[1] = M3_SHARED_APP_OFF0 + app;
	s->hdr.app_width = M3_RP_APP_WIDTH;
	s->hdr.app_height = M3_RP_APP_HEIGHT;
	s->hdr.app_stride = M3_RP_APP_STRIDE;
	s->hdr.app_format = M3_RP_FORMAT_RGB565;
	s->hdr.epoch = 0u;
	M3_SHARED_BARRIER_PUBLISH();
	s->hdr.magic = M3_SHARED_MAGIC;
	M3_SHARED_BARRIER_PUBLISH();
}

static const char *mode_name(uint32_t mode)
{
	return mode == M3_RP_MODE_VSYNC ? "vsync" : "busy";
}

static void publish_vsyncs(struct ctx *c, uint32_t v)
{
	c->s->r5f_vsyncs.value = v;
}

/* Posts one event, then a DSB so that head does not sit in a write buffer,
 * and returns the cycle count after both. 0 in *ok when the ring is full.
 */
static uint32_t post(struct ctx *c, uint32_t op, uint32_t buf, uint32_t seq, uint32_t arg, bool *ok)
{
	int put = m3_shared_put(m3_shared_evt_ring(c->s), op, buf, seq, arg);

	M3_SHARED_BARRIER_PUBLISH();
	if (ok != NULL) {
		*ok = put != 0;
	}
	if (!put) {
		c->h->log("RING event ring full: op 0x%x seq %u\n", U(op), U(seq));
	}
	return c->h->cycles();
}

/* Waits until the vsync count moves; false on timeout. */
static bool wait_vsync(struct ctx *c, uint32_t timeout_ms)
{
	const uint32_t t0 = c->h->ms();

	for (;;) {
		uint32_t v = c->h->vsyncs();

		if (v != c->last_vs) {
			c->last_vs = v;
			publish_vsyncs(c, v);
			return true;
		}
		if (c->h->ms() - t0 >= timeout_ms) {
			return false;
		}
	}
}

/* The next command. Mode busy: polls continuously. Mode vsync: at each new
 * vsync it notes cmd_head and takes only the entries published before that
 * moment, then waits for the next vsync. *seen: the cycle count read just
 * before the poll that found the entry. False on timeout.
 */
static bool take(struct ctx *c, struct cmd *out, uint32_t timeout_ms, uint32_t *seen)
{
	const struct m3_shared_ring r = m3_shared_cmd_ring(c->s);
	const uint32_t t0 = c->h->ms();

	for (uint32_t iter = 0;; iter++) {
		uint32_t now;

		if (c->mode == M3_RP_MODE_VSYNC) {
			if (*r.tail == c->snap) {
				uint32_t v = c->h->vsyncs();

				if (v == c->last_vs) {
					if (c->h->ms() - t0 >= timeout_ms) {
						return false;
					}
					continue;
				}
				c->last_vs = v;
				publish_vsyncs(c, v);
				c->snap = *r.head;
				M3_SHARED_BARRIER_CONSUME();
				continue;
			}
		} else if ((iter & 1023u) == 0u) {
			publish_vsyncs(c, c->h->vsyncs());
			if (iter != 0u && c->h->ms() - t0 >= timeout_ms) {
				return false;
			}
		}
		now = c->h->cycles();
		if (m3_shared_get(r, &out->op, &out->buf, &out->seq, &out->arg)) {
			*seen = now;
			return true;
		}
	}
}

static void print_group(struct ctx *c, const char *dir, uint32_t mode, int group)
{
	for (uint32_t k = 0; k < c->nsample; k++) {
		uint32_t cyc = c->sample[k];
		uint64_t ns = (uint64_t)cyc * 1000000u / c->h->cycles_per_ms;

		c->h->log("LAT dir=%s mode=%s basis=rt i=%u cyc=%u us=%u.%03u\n", dir, mode_name(mode),
			  U(k + 1u), U(cyc), U(ns / 1000u), U(ns % 1000u));
	}
	c->out->lat[group] += c->nsample;
	c->nsample = 0;
}

static bool bad(struct ctx *c, const struct cmd *k, const char *why)
{
	c->out->badcmds++;
	c->h->log("BADCMD: op %u buf %u seq %u arg 0x%x: %s, ignored\n", U(k->op), U(k->buf),
		  U(k->seq), U(k->arg), why);
	return false;
}

/* A known op, buf in range, seq increasing within the session. */
static bool valid(struct ctx *c, const struct cmd *k)
{
	switch (k->op) {
	case M3_CMD_HELLO:
		return k->buf == M3_SHARED_BUF_NONE && k->seq != 0u ? true : bad(c, k, "bad HELLO");
	case M3_CMD_BYE:
	case M3_CMD_PING:
	case M3_CMD_PONG:
		if (k->buf != M3_SHARED_BUF_NONE) {
			return bad(c, k, "buf with a non-buffer op");
		}
		break;
	case M3_CMD_ACQUIRE:
	case M3_CMD_DONE:
		if (k->buf != M3_SHARED_APP_1 && k->buf != M3_SHARED_APP_2) {
			return bad(c, k, "buf out of range");
		}
		break;
	default:
		return bad(c, k, "op not in the ring phase");
	}
	if (!c->session) {
		return bad(c, k, "no session (HELLO first)");
	}
	if (k->seq <= c->last_seq) {
		return bad(c, k, "seq not increasing");
	}
	return true;
}

static void set_mode(struct ctx *c, uint32_t mode)
{
	const struct m3_shared_ring r = m3_shared_cmd_ring(c->s);

	c->mode = mode;
	c->last_vs = c->h->vsyncs();
	c->snap = *r.tail; /* nothing taken until the next vsync */
}

/* The R5F leads: N EVT_PINGs, each answered by a CMD_PONG. */
static bool r2a(struct ctx *c, uint32_t mode)
{
	const uint32_t n = c->h->samples;
	const int group = mode == M3_RP_MODE_VSYNC ? G_R2A_VSYNC : G_R2A_BUSY;

	for (uint32_t i = 1; i <= n; i++) {
		const uint32_t arg = M3_RP_ARG(mode, i, i == n);
		uint32_t c0;
		bool ok;

		if (mode == M3_RP_MODE_VSYNC && !wait_vsync(c, c->h->msg_timeout_ms)) {
			c->h->log("RING timeout: no vsync\n");
			return false;
		}
		if (mode == M3_RP_MODE_VSYNC) {
			/* Drained from the next vsync on. */
			c->snap = *m3_shared_cmd_ring(c->s).head;
		}
		c0 = post(c, M3_EVT_PING, M3_SHARED_BUF_NONE, 0u, arg, &ok);
		if (!ok) {
			return false;
		}
		for (;;) {
			struct cmd k;
			uint32_t seen;

			if (!take(c, &k, c->h->msg_timeout_ms, &seen)) {
				c->h->log("RING timeout: no PONG for r2a %s i=%u\n", mode_name(mode), U(i));
				return false;
			}
			if (!valid(c, &k)) {
				continue;
			}
			c->last_seq = k.seq;
			if (k.op == M3_CMD_PONG && k.arg == arg) {
				c->sample[c->nsample++] = seen - c0;
				break;
			}
			bad(c, &k, "not the PONG expected");
		}
	}
	print_group(c, "r2a", mode, group);
	return true;
}

static void pixels(struct ctx *c, const struct cmd *k)
{
	const volatile uint32_t *p =
		(const volatile uint32_t *)((volatile uint8_t *)c->s + c->s->hdr.app_off[k->buf - 1u]);
	const uint32_t t0 = c->h->cycles();
	const uint32_t r5f = m3_rp_sum_words(p, M3_RP_APP_BYTES / 4u);
	const uint32_t t1 = c->h->cycles();
	const bool same = r5f == k->arg;

	c->h->log("PIXELS app=%u a53=0x%08x r5f=0x%08x %s\n", U(k->buf), U(k->arg), U(r5f),
		  same ? "ok" : "FAIL");
	c->h->log("RING pixels app=%u: %u bytes read with 32-bit loads in %u cycles\n", U(k->buf),
		  U(M3_RP_APP_BYTES), U(t1 - t0));
	if (same) {
		c->out->pixels_ok++;
	} else {
		c->out->pixels_bad++;
	}
	(void)post(c, M3_EVT_RELEASED, k->buf, k->seq, r5f, NULL);
}

void rp_run(const struct rp_hooks *h, volatile struct m3_shared *s, struct rp_result *out)
{
	static struct ctx c;
	struct cmd k;
	uint32_t seen;
	uint32_t prev_pub = 0, prev_idx = 0;
	bool prev = false;

	c = (struct ctx){.h = h, .s = s, .out = out};
	*out = (struct rp_result){0};
	set_mode(&c, M3_RP_MODE_BUSY);
	if (h->samples == 0u || h->samples > M3_RP_SAMPLES_MAX || h->samples > M3_RP_INDEX_MAX) {
		h->log("RING bad sample count %u\n", U(h->samples));
		goto end;
	}
	h->log("RING waiting for HELLO (%u ms), %u samples per group\n", U(h->hello_timeout_ms),
	       U(h->samples));
	for (;;) {
		if (!take(&c, &k, h->hello_timeout_ms, &seen)) {
			h->log("RING timeout: no HELLO in %u ms, ring phase skipped\n",
			       U(h->hello_timeout_ms));
			goto end;
		}
		if (k.op == M3_CMD_HELLO && valid(&c, &k)) {
			break;
		}
		if (k.op != M3_CMD_HELLO) {
			bad(&c, &k, "no session (HELLO first)");
		}
	}
	for (;;) {
		/* k is a valid HELLO here. */
		c.session = true;
		c.last_seq = k.seq;
		c.epoch++;
		s->hdr.epoch = c.epoch;
		out->hello = true;
		(void)post(&c, M3_EVT_RESET, M3_SHARED_BUF_NONE, k.seq, c.epoch, NULL);
		h->log("RING HELLO seq %u: epoch %u\n", U(k.seq), U(c.epoch));
		prev = false;
		c.nsample = 0;
		for (;;) {
			if (!take(&c, &k, h->msg_timeout_ms, &seen)) {
				h->log("RING timeout: the A53 was silent for %u ms\n", U(h->msg_timeout_ms));
				goto end;
			}
			if (!valid(&c, &k)) {
				continue;
			}
			c.last_seq = k.seq;
			if (k.op == M3_CMD_HELLO) {
				break; /* a new session */
			}
			if (k.op == M3_CMD_BYE) {
				out->bye = true;
				goto end;
			}
			if (k.op == M3_CMD_ACQUIRE) {
				(void)post(&c, M3_EVT_GRANT, k.buf, k.seq, 0u, NULL);
				continue;
			}
			if (k.op == M3_CMD_DONE) {
				pixels(&c, &k);
				continue;
			}
			if (k.op == M3_CMD_PONG) {
				bad(&c, &k, "PONG outside r2a");
				continue;
			}
			/* PING: the A53 leads. */
			{
				const uint32_t mode = M3_RP_ARG_MODE(k.arg);
				const uint32_t i = M3_RP_ARG_INDEX(k.arg);
				const int group = mode == M3_RP_MODE_VSYNC ? G_A2R_VSYNC : G_A2R_BUSY;

				if (mode != M3_RP_MODE_BUSY && mode != M3_RP_MODE_VSYNC) {
					bad(&c, &k, "unknown mode");
					continue;
				}
				if (mode != c.mode) {
					set_mode(&c, mode);
					prev = false;
					c.nsample = 0;
				}
				if (prev && i == prev_idx + 1u && c.nsample < M3_RP_SAMPLES_MAX) {
					c.sample[c.nsample++] = seen - prev_pub;
				}
				prev_pub = post(&c, M3_EVT_PONG, M3_SHARED_BUF_NONE, k.seq, k.arg, &prev);
				prev_idx = i;
				if (M3_RP_ARG_LAST(k.arg)) {
					prev = false;
					print_group(&c, "a2r", mode, group);
					if (!r2a(&c, mode)) {
						goto end;
					}
				}
			}
		}
	}
end:
	s->hdr.magic = 0u;
	M3_SHARED_BARRIER_PUBLISH();
	h->log("RING done: hello %s, bye %s, lat a2r busy %u r2a busy %u a2r vsync %u r2a vsync %u, "
	       "pixels ok %u FAIL %u, badcmd %u, epoch %u\n",
	       out->hello ? "yes" : "no", out->bye ? "yes" : "no", U(out->lat[G_A2R_BUSY]),
	       U(out->lat[G_R2A_BUSY]), U(out->lat[G_A2R_VSYNC]), U(out->lat[G_R2A_VSYNC]),
	       U(out->pixels_ok), U(out->pixels_bad), U(out->badcmds), U(c.epoch));
}
