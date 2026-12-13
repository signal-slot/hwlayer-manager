/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * The R5F side of M3-03 with the producer on the A53 (m3_a53.h,
 * docs/m3-03-a53-producer-design.md §3.2, §6 scene 9d and 10-free, §10 step
 * 1). The engine, the backend and the safety layer stay here; the producer
 * is another process that draws the application buffers inside the shared
 * section (m3_shared.h) and talks to this side through the two rings.
 *
 * HOST SIMULATION: run behind the fake panel only (host/m3_a53_host.c). It
 * shows the protocol and the scene logic. It claims nothing about caches,
 * memory ordering or timing: the clock is the fake panel's, and the two
 * processes share a file on the host.
 *
 * The scenes of tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c are included,
 * not copied or changed, so that the setup, the engine helpers, the SCENE and
 * HOLD lines and the judgement of a frame are the ones that ran on the board
 * on 2026-12-12 (its scenes 9 to 12 are compiled in but not run here). This
 * file adds:
 *
 *   - the command ring's reader: every entry is checked (a known op, buf in
 *     range, seq increasing within a session started by HELLO); a bad entry
 *     is logged as BADCMD and nothing goes to the engine;
 *   - ACQUIRE -> ce_begin_write -> GRANT or REFUSE, DONE -> ce_finish_write,
 *     SUBMIT -> ce_present with the safety buffer the scene chooses, and
 *     every engine event as an event entry (PRESENTED, DROPPED, RELEASED,
 *     LATCH_TIMEOUT); HELLO -> RESET(epoch + 1);
 *   - a staleness monitor on a53_beat, counted in vsyncs, that prints STALE.
 *     On the host it counts only the vsyncs during which this side waits
 *     with nothing to do but watch the producer (the stop phases of 9d and
 *     the waits of 10-free): the fake clock does not relate to the
 *     producer's wall time, so a hold or this side's own present is not
 *     counted against it;
 *   - scene a53-9d: the producer killed with SIGKILL after GRANT while
 *     drawing, after DONE before SUBMIT, and after PRESENTED, each followed by
 *     a new producer process that sends HELLO;
 *   - scene a53-10-free: the producer submits at its own times, the R5F
 *     presents as soon as it drains the ring and bins the phase of each
 *     present against the backend's vsyncs; it flips the safety layer every
 *     M3A_FLIP_FRAMES vsyncs on top of whatever application commit is in
 *     flight. Coverage is a result: an empty bin is INCONCLUSIVE, not FAIL.
 *
 * This side draws no application pixel: every application colour the fake
 * panel judges comes from the producer.
 */

#include "m3_03_scenes.c"

#include "m3_a53.h"

#include <stddef.h>

/* ---- Parameters (placeholders, overridable with -D, host values) ---- */

/* vsyncs without a change of a53_beat before STALE (the detection design's
 * S_warn placeholder).
 */
#ifndef M3A_STALE_VSYNCS
#define M3A_STALE_VSYNCS 6u
#endif
/* vsyncs a stop phase of 9d lasts beyond the threshold. */
#ifndef M3A_STALE_EXTRA
#define M3A_STALE_EXTRA 4u
#endif
/* 10-free: bins of one frame period for the phase of a present. */
#ifndef M3A_FREE_BINS
#define M3A_FREE_BINS 8u
#endif
/* 10-free: the R5F flips the safety layer every this many vsyncs. */
#ifndef M3A_FLIP_FRAMES
#define M3A_FLIP_FRAMES 2u
#endif

_Static_assert(offsetof(struct m3_shared, cmd) == M3_SHARED_CMD_OFF, "command ring offset");
_Static_assert(offsetof(struct m3_shared, evt) == M3_SHARED_EVT_OFF, "event ring offset");
_Static_assert(APP_1 == M3_SHARED_APP_1 && APP_2 == M3_SHARED_APP_2, "buffer numbers");
_Static_assert(M3A_FREE_BINS > 0u && M3A_FLIP_FRAMES > 0u, "at least one");

static const struct m3a_hooks *hk;
static struct m3_shared_ring cmdr, evtr;

/* The session with the producer. */
static uint32_t epoch, last_seq;
static bool session, stale;
/* The epoch in which each application buffer was last granted (0: never). */
static uint32_t grant_epoch[2];
/* Presented by a SUBMIT and not yet released: the R5F's. */
static bool r5f_owned[2];
static unsigned refusals[2];
static unsigned badcmds, regrants, stales, evt_full, grants_while_owned;
static ce_status last_status;
static bool gave_up;

/* The staleness monitor. */
static uint32_t mon_beat, mon_v, mon_since, stale_since;

struct cmd {
	uint32_t op, buf, seq, arg;
};

static bool is_app(uint32_t buf)
{
	return buf == APP_1 || buf == APP_2;
}

static void post(const struct m3_env *env, uint32_t op, uint32_t buf, uint32_t seq, uint32_t arg)
{
	if (!m3_shared_put(evtr, op, buf, seq, arg)) {
		/* Kept in the engine's log by the scene; a full ring is a failure. */
		evt_full++;
		env->log("EVTFULL: event %x buf %u seq %u not posted\n", (unsigned)op, (unsigned)buf,
			 (unsigned)seq);
	}
}

/* Reads a53_beat and publishes r5f_vsyncs. counting: the vsyncs since the
 * last call count against the producer.
 */
static void monitor(const struct m3_env *env, bool counting)
{
	uint32_t v = vsyncs();
	uint32_t beat = hk->shared->a53_beat.value;

	hk->shared->r5f_vsyncs.value = v;
	if (beat != mon_beat) {
		mon_beat = beat;
		mon_since = 0;
	} else if (counting) {
		mon_since += v - mon_v;
	}
	mon_v = v;
	if (counting && session && !stale && mon_since >= M3A_STALE_VSYNCS) {
		stale = true;
		stales++;
		stale_since = mon_since;
		env->log("STALE: a53_beat %u unchanged for %u vsyncs (threshold %u), epoch %u\n",
			 (unsigned)beat, (unsigned)mon_since, (unsigned)M3A_STALE_VSYNCS,
			 (unsigned)epoch);
	}
}

/* A known op, buf in range, seq increasing within the session. */
static bool valid(const struct m3_env *env, const struct cmd *c)
{
	const char *why = NULL;

	switch (c->op) {
	case M3_CMD_HELLO:
		why = c->buf != M3_SHARED_BUF_NONE ? "buf with HELLO" : c->seq == 0 ? "seq 0" : NULL;
		break;
	case M3_CMD_BYE:
		why = c->buf != M3_SHARED_BUF_NONE ? "buf with BYE" : NULL;
		break;
	case M3_CMD_ACQUIRE:
	case M3_CMD_DONE:
	case M3_CMD_SUBMIT:
		why = is_app(c->buf) ? NULL : "buf out of range";
		break;
	default:
		why = "unknown op";
		break;
	}
	if (why == NULL && c->op != M3_CMD_HELLO) {
		why = !session ? "no session (HELLO first)"
		      : c->seq <= last_seq ? "seq not increasing"
					   : NULL;
	}
	if (why != NULL) {
		badcmds++;
		env->log("BADCMD: op %u buf %u seq %u: %s, ignored\n", (unsigned)c->op,
			 (unsigned)c->buf, (unsigned)c->seq, why);
		return false;
	}
	last_seq = c->seq;
	return true;
}

static void hello(const struct m3_env *env, const struct cmd *c)
{
	bool after_stale = stale;

	epoch++;
	hk->shared->hdr.epoch = epoch;
	session = true;
	stale = false;
	mon_since = 0;
	post(env, M3_EVT_RESET, M3_SHARED_BUF_NONE, c->seq, epoch);
	env->log("RESET: epoch %u at HELLO seq %u (the producer knew %u)%s\n", (unsigned)epoch,
		 (unsigned)c->seq, (unsigned)c->arg,
		 after_stale ? ", after STALE" : epoch == 1u ? ", first producer" : "");
}

static void acquire(const struct m3_env *env, const struct cmd *c)
{
	unsigned i = app_index(c->buf);
	int32_t before = ce_buffer_state(engine, c->buf);

	last_status = ce_begin_write(engine, c->buf);
	if (last_status != CE_OK) {
		refusals[i]++;
		post(env, M3_EVT_REFUSE, c->buf, c->seq, (uint32_t)last_status);
		return;
	}
	grants_while_owned += r5f_owned[i];
	if (before == CE_BUFFER_WRITABLE && grant_epoch[i] != 0 && grant_epoch[i] != epoch) {
		regrants++;
		env->log("REGRANT: buffer %u left WRITABLE by epoch %u, granted again in epoch %u\n",
			 (unsigned)c->buf, (unsigned)grant_epoch[i], (unsigned)epoch);
	}
	grant_epoch[i] = epoch;
	post(env, M3_EVT_GRANT, c->buf, c->seq, 0);
}

static void done(const struct m3_env *env, const struct cmd *c)
{
	last_status = ce_finish_write(engine, c->buf);
	if (last_status == CE_OK) {
		/* What the producer says it drew: the fake panel checks it. */
		app_colour[app_index(c->buf)] = (uint16_t)c->arg;
	} else {
		post(env, M3_EVT_REFUSE, c->buf, c->seq, (uint32_t)last_status);
	}
}

/* Serves HELLO, ACQUIRE, DONE and BYE; SUBMIT is the scene's. */
static void serve(const struct m3_env *env, const struct cmd *c)
{
	switch (c->op) {
	case M3_CMD_HELLO:
		hello(env, c);
		break;
	case M3_CMD_ACQUIRE:
		acquire(env, c);
		break;
	case M3_CMD_DONE:
		done(env, c);
		break;
	case M3_CMD_BYE:
		session = false;
		env->log("BYE: seq %u, epoch %u\n", (unsigned)c->seq, (unsigned)epoch);
		break;
	default:
		break;
	}
}

/* The next valid command, or false when the ring stays empty for good. The
 * R5F's clock does not move while it waits here.
 */
static bool take(const struct m3_env *env, struct cmd *c)
{
	for (uint32_t n = 0;; n++) {
		monitor(env, false);
		if (m3_shared_get(cmdr, &c->op, &c->buf, &c->seq, &c->arg)) {
			if (valid(env, c)) {
				serve(env, c);
				return true;
			}
			continue;
		}
		if (!hk->spin(n)) {
			gave_up = true;
			env->log("WAIT: no command from the producer, giving up\n");
			return false;
		}
	}
}

/* Takes commands until one with op (and buf, unless 0) has been served. A
 * SUBMIT on the way is a failure: the scene expected something else.
 */
static bool await(const struct m3_env *env, uint32_t op, uint32_t buf, struct cmd *c)
{
	while (take(env, c)) {
		if (c->op == op && (buf == 0 || c->buf == buf)) {
			return true;
		}
		if (c->op == M3_CMD_SUBMIT) {
			env->log("WAIT: SUBMIT of buffer %u while waiting for op %u\n", (unsigned)c->buf,
				 (unsigned)op);
			return false;
		}
	}
	return false;
}

/* Forwards the step's engine events. a53: the step was the SUBMIT seq of
 * buffer buf; otherwise only application releases go to the producer.
 */
static void forward(const struct m3_env *env, bool a53, uint32_t seq, uint32_t buf)
{
	for (unsigned i = 0; i < nev; i++) {
		const struct ev *e = &evlog[i];

		switch (e->kind) {
		case CE_EVENT_PRESENTED:
		case CE_EVENT_DROPPED:
			if (a53) {
				post(env,
				     e->kind == CE_EVENT_PRESENTED ? M3_EVT_PRESENTED : M3_EVT_DROPPED,
				     buf, seq, vsyncs());
			}
			break;
		case CE_EVENT_RELEASED:
			if (is_app(e->buffer)) {
				r5f_owned[app_index(e->buffer)] = false;
				post(env, M3_EVT_RELEASED, e->buffer, 0, vsyncs());
			}
			break;
		case CE_EVENT_LATCH_TIMEOUT:
			if (a53) {
				post(env, M3_EVT_LATCH_TIMEOUT, buf, seq, 0);
			}
			break;
		default:
			break;
		}
	}
}

static bool start(const struct m3_env *env, const char *script)
{
	bool ok = hk->producer_start(script);

	env->log("SESSION: producer started with script %s: %s\n", script, ok ? "ok" : "FAIL");
	return ok;
}

static bool kill_at(const struct m3_env *env, const char *point)
{
	bool ok = hk->producer_kill(point);

	env->log("SESSION: producer killed with SIGKILL at %s: %s\n", point, ok ? "ok" : "FAIL");
	return ok;
}

/* ---- Scene a53-9d: the producer killed and restarted ---- */

/* A new producer's HELLO: RESET with the next epoch. */
static bool expect_hello(const struct m3_env *env, const char *name, bool expect_stale)
{
	struct cmd c;
	bool was_stale = stale;
	uint32_t e0 = epoch;
	bool ok = await(env, M3_CMD_HELLO, 0, &c) && epoch == e0 + 1u &&
		  hk->shared->hdr.epoch == epoch && was_stale == expect_stale;

	env->log("SCENE 9 %s: HELLO, RESET epoch %u (expected %u), after STALE %s: %s\n", name,
		 (unsigned)epoch, (unsigned)(e0 + 1u), was_stale ? "yes" : "no", ok ? "ok" : "FAIL");
	return ok;
}

/* The producer's next SUBMIT, which must name buf drawn in colour; presented
 * with safety, judged as frame_step judges, its events forwarded.
 */
static bool submit_frame(const struct m3_env *env, const char *name, uint32_t buf,
			 uint16_t colour, uint32_t safety, uint32_t commits, unsigned released)
{
	struct cmd c;

	if (!await(env, M3_CMD_SUBMIT, 0, &c) || c.buf != buf ||
	    app_colour[app_index(buf)] != colour || ce_buffer_state(engine, buf) != CE_BUFFER_READY) {
		env->log("SCENE 9 %s: SUBMIT of buffer %u in %s (expected %u in %s): FAIL\n", name,
			 (unsigned)c.buf, colour_name(app_colour[app_index(buf)]), (unsigned)buf,
			 colour_name(colour));
		return false;
	}
	bool ok = frame_step(env, 9, name, safety, buf, commits, released);

	r5f_owned[app_index(buf)] = true;
	forward(env, true, c.seq, buf);
	return ok;
}

/* The producer is gone: vsyncs pass with nothing from it. The monitor must
 * say STALE once, on the threshold's vsync; nothing is committed or
 * reported, and watch stays in expect_state.
 */
static bool gone(const struct m3_env *env, const char *name, uint32_t watch, int32_t expect_state)
{
	const struct ce_twoplane_hw *hw = env->hw;
	bool ok = settle(env, 9, name);
	uint32_t commits = hw->commit_count(env->dev);
	uint32_t v = vsyncs();
	unsigned s0 = stales;
	bool timely = true;

	monitor(env, false);
	for (uint32_t i = 0; i < M3A_STALE_VSYNCS + M3A_STALE_EXTRA && timely; i++) {
		timely = wait_vsync(env);
		poll_all(env);
		monitor(env, true);
	}
	uint32_t after = hw->commit_count(env->dev);
	uint32_t latched = hw->latched_count(env->dev);
	int32_t state = ce_buffer_state(engine, watch);

	ok = ok && timely && after == commits && latched == after && nev == 0 && !ev_overflow &&
	     !ev_error && state == expect_state && stales == s0 + 1u &&
	     stale_since == M3A_STALE_VSYNCS;
	env->log("SCENE 9 %s: producer gone for %u vsyncs, STALE %s after %u vsyncs (threshold "
		 "%u), commits %u latched %u (+%u, expected +0), events %u (expected 0), buffer %u "
		 "state %d (expected %d): %s\n",
		 name, (unsigned)(vsyncs() - v), stales == s0 + 1u ? "once" : "NOT once",
		 (unsigned)stale_since, (unsigned)M3A_STALE_VSYNCS, (unsigned)after,
		 (unsigned)latched, (unsigned)(after - commits), nev, (unsigned)watch, (int)state,
		 (int)expect_state, ok ? "ok" : "FAIL");
	return ok;
}

/* Without the producer the R5F still drives the safety layer: a flip over
 * the last application frame, held.
 */
static bool safety_kept(const struct m3_env *env, const char *name, const char *note)
{
	bool ok = frame_step(env, 9, name, other_safety(on_safety), on_app, 1, 1);

	forward(env, false, 0, 0);
	return hold(env, 9, name, note) && ok;
}

static bool verdict(const struct m3_env *env, const char *name, const char *what, bool ok)
{
	env->log("SCENE 9 %s: %s: %s\n", name, what, ok ? "ok" : "FAIL");
	return ok;
}

/* Kill point 1: after GRANT, while the producer draws. */
static bool kill_after_grant(const struct m3_env *env)
{
	const struct ce_twoplane_hw *hw = env->hw;
	struct cmd c;
	bool ok;

	refusals[0] = refusals[1] = 0;
	/* The producer asks for APP_1 (on the panel: refused), then APP_2. */
	do {
		ok = await(env, M3_CMD_ACQUIRE, 0, &c);
	} while (ok && !(c.buf == APP_2 && last_status == CE_OK));
	ok = ok && refusals[0] == 1u;
	ok = kill_at(env, "grant") && ok;
	{
		uint32_t commits = hw->commit_count(env->dev);
		uint64_t sub = 0;
		unsigned retries = 0;
		ce_status st = present(env, on_safety, APP_2, &sub, &retries);
		bool refused = st == CE_ERR_BUFFER_NOT_READY && hw->commit_count(env->dev) == commits;

		env->log("SCENE 9 a53-9d-grant-present: the half-drawn buffer %u: status %d "
			 "(expected %d), commits +%u (expected +0): %s\n",
			 (unsigned)APP_2, (int)st, (int)CE_ERR_BUFFER_NOT_READY,
			 (unsigned)(hw->commit_count(env->dev) - commits), refused ? "ok" : "FAIL");
		ok = ok && refused;
	}
	ok = gone(env, "a53-9d-grant-stale", APP_2, CE_BUFFER_WRITABLE) && ok;
	ok = safety_kept(env, "a53-9d-grant-safety",
			 "the magenta half-drawn frame must not appear") &&
	     ok;

	unsigned r0 = regrants;

	ok = start(env, "p1") && ok;
	ok = expect_hello(env, "a53-9d-grant-hello", true) && ok;
	ok = submit_frame(env, "a53-9d-grant-restart", APP_2, SCENES_APP_GREEN, on_safety, 1, 1) &&
	     ok;
	ok = ok && regrants == r0 + 1u;
	ok = hold(env, 9, "a53-9d-grant-restart", "all green: the half-drawn magenta never shown") &&
	     ok;
	return verdict(env, "a53-9d-grant",
		       "killed after GRANT while drawing; safety layer and last frame kept, the "
		       "WRITABLE buffer granted again and presented only whole",
		       ok);
}

/* Kill point 2: after DONE, before SUBMIT. */
static bool kill_after_done(const struct m3_env *env)
{
	struct cmd c;
	bool ok = await(env, M3_CMD_DONE, APP_1, &c) && last_status == CE_OK &&
		  ce_buffer_state(engine, APP_1) == CE_BUFFER_READY &&
		  app_colour[app_index(APP_1)] == M3_APP_YELLOW;

	ok = kill_at(env, "done") && ok;
	ok = gone(env, "a53-9d-done-stale", APP_1, CE_BUFFER_READY) && ok;
	ok = safety_kept(env, "a53-9d-done-safety", "the yellow frame must not appear") && ok;
	ok = start(env, "p2") && ok;
	ok = expect_hello(env, "a53-9d-done-hello", true) && ok;
	ok = submit_frame(env, "a53-9d-done-restart", APP_1, SCENES_APP_BLUE, on_safety, 1, 1) && ok;
	ok = hold(env, 9, "a53-9d-done-restart", "all blue: the unsubmitted yellow never shown") &&
	     ok;
	return verdict(env, "a53-9d-done",
		       "killed after DONE before SUBMIT; nothing presented without a SUBMIT, the "
		       "READY buffer granted to the new producer",
		       ok);
}

/* Kill point 3: after PRESENTED (the producer of kill point 2's restart
 * stops once its frame is presented).
 */
static bool kill_after_presented(const struct m3_env *env)
{
	bool ok = kill_at(env, "presented");

	ok = gone(env, "a53-9d-presented-stale", APP_1, CE_BUFFER_SCANNING) && ok;
	ok = safety_kept(env, "a53-9d-presented-safety", NULL) && ok;
	refusals[0] = refusals[1] = 0;
	grants_while_owned = 0;
	ok = start(env, "p3") && ok;
	ok = expect_hello(env, "a53-9d-presented-hello", true) && ok;
	/* APP_1 is on the panel: refused until its RELEASED; APP_2 is free. */
	ok = submit_frame(env, "a53-9d-presented-restart", APP_2, SCENES_APP_GREEN, on_safety, 1,
			  1) &&
	     ok;
	ok = ok && refusals[0] >= 1u;
	/* After RELEASED(APP_1) the new producer gets it. */
	ok = submit_frame(env, "a53-9d-presented-released", APP_1, M3_APP_YELLOW, on_safety, 1, 1) &&
	     ok;
	ok = ok && grants_while_owned == 0;
	ok = hold(env, 9, "a53-9d-presented-released", NULL) && ok;
	return verdict(env, "a53-9d-presented",
		       "killed after PRESENTED; the SCANNING buffer stayed the R5F's until "
		       "RELEASED (refused before, granted after)",
		       ok);
}

/* The last producer sends three bad entries, then BYE. */
static bool bad_entries(const struct m3_env *env)
{
	const struct ce_twoplane_hw *hw = env->hw;
	struct cmd c;
	unsigned b0 = badcmds;
	uint32_t commits = hw->commit_count(env->dev);
	bool ok = await(env, M3_CMD_BYE, 0, &c) && badcmds == b0 + 3u &&
		  hw->commit_count(env->dev) == commits;

	env->log("SCENE 9 a53-9d-badcmd: unknown op, buf out of range, seq not increasing: BADCMD "
		 "%u (expected 3), commits +%u (expected +0): %s\n",
		 badcmds - b0, (unsigned)(hw->commit_count(env->dev) - commits), ok ? "ok" : "FAIL");
	ok = hk->producer_end() && ok;
	return ok;
}

static unsigned scene9d(const struct m3_env *env)
{
	unsigned failed = 0;

	failed += !draw_safety(env, SAFETY_A);
	failed += !draw_safety(env, SAFETY_B);
	failed += !start(env, "p0");
	failed += !expect_hello(env, "a53-9d-start-hello", false);
	failed += !submit_frame(env, "a53-9d-start", APP_1, SCENES_APP_BLUE, SAFETY_A, 2, 0);
	failed += !hold(env, 9, "a53-9d-start", NULL);
	failed += !kill_after_grant(env);
	failed += !kill_after_done(env);
	failed += !kill_after_presented(env);
	failed += !bad_entries(env);
	return failed;
}

/* ---- Scene a53-10-free: the producer submits at its own times ---- */

enum { INFLIGHT = 8 };

struct inflight {
	uint64_t sub;
	uint32_t seq, buf, c1;
	bool live, a53, mid;
};

struct free_count {
	unsigned submits, accepted, busy, other, presented, dropped, before, mid, flips,
		flip_refused, stray, odd_events;
	unsigned bins[M3A_FREE_BINS];
};

static struct inflight fly[INFLIGHT];

static unsigned live_count(void)
{
	unsigned n = 0;

	for (unsigned i = 0; i < INFLIGHT; i++) {
		n += fly[i].live;
	}
	return n;
}

static struct inflight *slot_for(uint64_t sub)
{
	for (unsigned i = 0; i < INFLIGHT; i++) {
		if (fly[i].live && fly[i].sub == sub) {
			return &fly[i];
		}
	}
	return NULL;
}

static struct inflight *free_slot(void)
{
	for (unsigned i = 0; i < INFLIGHT; i++) {
		if (!fly[i].live) {
			return &fly[i];
		}
	}
	return NULL;
}

/* Takes the engine's events, ends the submissions and posts what the
 * producer is owed.
 */
static void free_events(const struct m3_env *env, struct free_count *n)
{
	poll_all(env);
	n->odd_events += ev_overflow || ev_error;
	for (unsigned i = 0; i < nev; i++) {
		const struct ev *e = &evlog[i];
		struct inflight *f;

		switch (e->kind) {
		case CE_EVENT_PRESENTED:
		case CE_EVENT_DROPPED:
			f = slot_for(e->submission);
			if (f == NULL) {
				n->stray++;
				break;
			}
			f->live = false;
			if (!f->a53) {
				break;
			}
			if (e->kind == CE_EVENT_DROPPED) {
				n->dropped++;
			} else {
				n->presented++;
				n->mid += f->mid;
				n->before += !f->mid;
			}
			post(env, e->kind == CE_EVENT_PRESENTED ? M3_EVT_PRESENTED : M3_EVT_DROPPED,
			     f->buf, f->seq, vsyncs());
			break;
		case CE_EVENT_RELEASED:
			if (is_app(e->buffer)) {
				r5f_owned[app_index(e->buffer)] = false;
				post(env, M3_EVT_RELEASED, e->buffer, 0, vsyncs());
			}
			break;
		default:
			n->odd_events++;
			break;
		}
	}
	clear_log();
}

static void free_submit(const struct m3_env *env, const struct cmd *c, uint64_t t_ref,
			uint32_t period, struct free_count *n)
{
	const struct ce_twoplane_hw *hw = env->hw;
	struct inflight *f = free_slot();
	uint64_t sub = 0;
	unsigned retries = 0;

	n->submits++;
	if (hk->follow != NULL) {
		hk->follow(c->arg);
	}
	uint32_t phase = (uint32_t)((env->now_us() - t_ref) % period);
	ce_status st = f != NULL ? present(env, on_safety, c->buf, &sub, &retries)
				 : CE_ERR_BACKEND_BUSY;

	if (st != CE_OK) {
		n->busy += st == CE_ERR_BACKEND_BUSY;
		n->other += st != CE_ERR_BACKEND_BUSY;
		post(env, M3_EVT_REFUSE, c->buf, c->seq, (uint32_t)st);
		return;
	}
	n->accepted++;
	n->bins[(uint64_t)phase * M3A_FREE_BINS / period]++;
	*f = (struct inflight){sub, c->seq, c->buf, hw->commit_count(env->dev), true, true, false};
	r5f_owned[app_index(c->buf)] = true;
	on_app = c->buf;
}

/* The R5F's own safety flip over the newest application frame. A frame of
 * the producer's still committed and not latched when it begins is the
 * mid-write case of scene 10.
 */
static void free_flip(const struct m3_env *env, struct free_count *n)
{
	const struct ce_twoplane_hw *hw = env->hw;
	uint32_t l0 = hw->latched_count(env->dev);
	struct inflight *f = free_slot();
	uint64_t sub = 0;
	unsigned retries = 0;

	for (unsigned i = 0; i < INFLIGHT; i++) {
		if (fly[i].live && fly[i].a53 && !reached(l0, fly[i].c1)) {
			fly[i].mid = true;
		}
	}
	ce_status st = f != NULL ? present(env, other_safety(on_safety), on_app, &sub, &retries)
				 : CE_ERR_BACKEND_BUSY;

	if (st == CE_OK) {
		*f = (struct inflight){sub, 0, on_app, hw->commit_count(env->dev), true, false, false};
		on_safety = other_safety(on_safety);
		n->flips++;
	} else {
		n->flip_refused++;
	}
}

static unsigned scene10free(const struct m3_env *env, bool *inconclusive)
{
	const struct ce_twoplane_hw *hw = env->hw;
	struct free_count n = {0};
	bool ok = settle(env, 10, "a53-10-free") && wait_vsync(env);
	uint64_t t0 = env->now_us();
	uint32_t period, last_flip;
	unsigned s0 = stales, empty = 0;
	bool bye = false;

	for (uint32_t i = 0; i < M3_PERIOD_FRAMES && ok; i++) {
		ok = wait_vsync(env);
	}
	period = (uint32_t)((env->now_us() - t0) / M3_PERIOD_FRAMES);
	if (!ok || period == 0) {
		env->log("SCENE 10 a53-10-free: no usable frame period: FAIL\n");
		return 1;
	}
	uint64_t t_ref = env->now_us();

	last_flip = vsyncs();
	ok = start(env, "free");
	for (uint32_t spins = 0; ok && (!bye || live_count() > 0);) {
		struct cmd c;

		if (!bye && m3_shared_get(cmdr, &c.op, &c.buf, &c.seq, &c.arg)) {
			spins = 0;
			if (valid(env, &c)) {
				if (c.op == M3_CMD_SUBMIT) {
					free_submit(env, &c, t_ref, period, &n);
				} else {
					serve(env, &c);
					bye = c.op == M3_CMD_BYE;
				}
			}
		} else if (live_count() > 0) {
			env->wait_wake(M3_POLL_MS);
			monitor(env, true);
		} else if (!hk->spin(spins++)) {
			gave_up = true;
			env->log("WAIT: no command from the producer, giving up\n");
			ok = false;
		} else {
			monitor(env, true);
		}
		free_events(env, &n);
		if (!bye && vsyncs() - last_flip >= M3A_FLIP_FRAMES) {
			free_flip(env, &n);
			last_flip = vsyncs();
		}
	}
	ok = hk->producer_end() && ok;
	for (unsigned b = 0; b < M3A_FREE_BINS; b++) {
		env->log("FREE 10 bin %u [%u, %u) us: %u presents%s\n", b,
			 (unsigned)(period * b / M3A_FREE_BINS),
			 (unsigned)(period * (b + 1u) / M3A_FREE_BINS), n.bins[b],
			 n.bins[b] == 0 ? " INCONCLUSIVE" : "");
		empty += n.bins[b] == 0;
	}
	uint32_t commits = hw->commit_count(env->dev);
	uint32_t latched = hw->latched_count(env->dev);

	ok = ok && n.accepted > 0 && n.other == 0 && n.stray == 0 && n.odd_events == 0 &&
	     n.flip_refused == 0 && n.presented + n.dropped == n.accepted && commits == latched &&
	     stales == s0 && evt_full == 0 && ce_buffer_state(engine, on_app) == CE_BUFFER_SCANNING &&
	     ce_buffer_state(engine, on_safety) == CE_BUFFER_SCANNING;
	*inconclusive = ok && empty > 0;
	env->log("SCENE 10 a53-10-free: period %u us, submits %u accepted %u refused busy %u other "
		 "%u (expected 0), presented %u dropped %u, R5F safety flips %u, before %u "
		 "mid-write %u, empty bins %u of %u, commits %u latched %u: %s\n",
		 (unsigned)period, n.submits, n.accepted, n.busy, n.other, n.presented, n.dropped,
		 n.flips, n.before, n.mid, empty, (unsigned)M3A_FREE_BINS, (unsigned)commits,
		 (unsigned)latched,
		 !ok ? "FAIL" : empty > 0 ? "INCONCLUSIVE (an empty bin is not shown)" : "ok");
	unsigned failed = !ok;

	failed += !hold(env, 10, "a53-10-free", NULL);
	return failed;
}

/* ---- The run ---- */

/* The header, magic last, before any buffer is in a plane. */
static bool write_header(const struct m3_env *env)
{
	struct m3_shared *s = hk->shared;
	const struct ce_twoplane_record *a = record(APP_1);
	uint32_t off[2];
	uint32_t bytes = a->height * a->stride_bytes;

	for (unsigned i = 0; i < 2; i++) {
		uintptr_t p = (uintptr_t)env->app_mem[i], base = (uintptr_t)s;

		if (p < base || p - base > hk->size || (p - base) % M3_SHARED_APP_ALIGN != 0 ||
		    hk->size - (p - base) < bytes) {
			env->log("SHARED: application buffer %u is not inside the section\n", i + 1u);
			return false;
		}
		off[i] = (uint32_t)(p - base);
	}
	s->hdr.magic = 0;
	s->a53_beat.value = 0;
	s->r5f_vsyncs.value = vsyncs();
	s->cmd_head.value = 0;
	s->cmd_tail.value = 0;
	s->evt_head.value = 0;
	s->evt_tail.value = 0;
	s->hdr.version = M3_SHARED_VERSION;
	s->hdr.build_id = M3_SHARED_BUILD_ID;
	s->hdr.size = hk->size;
	s->hdr.cmd_off = (uint32_t)offsetof(struct m3_shared, cmd);
	s->hdr.cmd_entries = M3_SHARED_CMD_ENTRIES;
	s->hdr.evt_off = (uint32_t)offsetof(struct m3_shared, evt);
	s->hdr.evt_entries = M3_SHARED_EVT_ENTRIES;
	s->hdr.app_off[0] = off[0];
	s->hdr.app_off[1] = off[1];
	s->hdr.app_width = a->width;
	s->hdr.app_height = a->height;
	s->hdr.app_stride = a->stride_bytes;
	s->hdr.app_format = a->format;
	s->hdr.epoch = 0;
	M3_SHARED_BARRIER_PUBLISH();
	s->hdr.magic = M3_SHARED_MAGIC;
	cmdr = m3_shared_cmd_ring(s);
	evtr = m3_shared_evt_ring(s);
	env->log("SHARED: %u bytes, commands at %u (%u entries), events at %u (%u entries), APP_1 "
		 "at %u, APP_2 at %u, %ux%u stride %u, region attribute: none (host file)\n",
		 (unsigned)hk->size, (unsigned)s->hdr.cmd_off, (unsigned)M3_SHARED_CMD_ENTRIES,
		 (unsigned)s->hdr.evt_off, (unsigned)M3_SHARED_EVT_ENTRIES, (unsigned)off[0],
		 (unsigned)off[1], (unsigned)a->width, (unsigned)a->height,
		 (unsigned)a->stride_bytes);
	return true;
}

bool m3a_run(const struct m3_env *env, const struct m3a_hooks *hooks)
{
	unsigned failed = 0;
	bool inconclusive = false;

	hk = hooks;
	env->log("BEGIN hwlayer-manager host simulation am62p_r5f_m3_03_a53 (scenes a53-9d, "
		 "a53-10-free; not a board result)\n");
	if (!setup(env) || !write_header(env)) {
		env->log("RESULT FAIL (setup)\n");
		return false;
	}
	failed += scene9d(env);
	failed += scene10free(env, &inconclusive);
	failed += evt_full != 0 || gave_up;
	if (failed == 0) {
		env->log("RESULT PASS (a53-9d at 3 kill points, a53-10-free %s, BADCMD %u, STALE %u, "
			 "epoch %u, vsyncs %u; host simulation)\n",
			 inconclusive ? "INCONCLUSIVE (an empty bin)" : "every bin reached", badcmds,
			 stales, (unsigned)epoch, (unsigned)vsyncs());
	} else {
		env->log("RESULT FAIL (%u checks failed, events not posted %u, BADCMD %u, STALE %u, "
			 "vsyncs %u)\n",
			 failed, evt_full, badcmds, stales, (unsigned)vsyncs());
	}
	return failed == 0;
}
