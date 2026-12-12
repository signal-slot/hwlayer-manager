/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * The composition engine's backend for a two-plane display driver
 * (ce_twoplane.h).
 *
 * Latches. The driver counts commits (hw->commit_count, read after a
 * commit's writes) and the commits the hardware has latched
 * (hw->latched_count: from the GO bit on the AM62P, from ExtDst0's sync
 * busy bit on the i.MX 95). A submission is latched when
 * the second reaches the first. The check runs at every vsync (the
 * driver's callback, in its interrupt), in poll_event, and at the end of a
 * commit, before the new submission replaces the pending one: a pending
 * submission the hardware latched while the new one was being written is
 * reported, as composition_engine.h asks, and is never counted as dropped
 * while it is on the panel.
 *
 * Readiness (ce_twoplane_readiness_ops, docs/sync-fences.md §3.3). The
 * engine gives each pending buffer's token with set_readiness; a token is
 * an index into b->ready, which ce_twoplane_token_ready sets from the
 * producer's context or its DMA-done interrupt (a flag and port->wake,
 * nothing else). A commit whose buffers wait on an unset flag is validated
 * as any other and then held: what its writes need is copied, no driver
 * call is made. poll_event, on the engine's thread, writes a held frame
 * once every flag it waits on is set or its token was cleared, exactly as
 * commit writes a ready one, and records the pending latch. So only commit
 * and poll_event write the planes, and nothing is written from an
 * interrupt. A newer commit replaces a held frame. readiness_failed drops a
 * held frame waiting on the token unwritten. A frame with tokens is never
 * written over an unlatched one (CE_ERR_BACKEND_BUSY), so that the planes
 * before its writes are what the engine has on screen: should the engine
 * still withdraw it after its writes (its token failed or timed out while
 * poll_event was writing it), its latch is never reported and poll_event
 * writes those planes back. A token's flag is cleared when a frame showing
 * it latches, on clear_readiness (unless another buffer still waits on the
 * token) and on readiness_failed, so that a token used again starts unset.
 *
 * Uses nothing beyond <stdbool.h>, <stddef.h> and <stdint.h>: the system
 * comes through b->port (ce_twoplane.h).
 */

#include "ce_twoplane.h"
#include <stddef.h>

/* The integrator's record of buffer id, or NULL. */
static const struct ce_twoplane_record *record(const struct ce_twoplane *b, uint32_t id)
{
	return b->port->lookup(b->port->lookup_arg, id);
}

static bool reached(uint32_t latched, uint32_t count)
{
	return (int32_t)(latched - count) >= 0;
}

/* Interrupts locked. A latch waits while the previous one is unreported: it
 * stays pending, and is found again at the next check (the hardware's count
 * does not go back).
 */
static void note_latch(struct ce_twoplane *b)
{
	if (!b->pending || !reached(b->hw->latched_count(b->dev), b->pending_count)) {
		return;
	}
	if (b->pending_silent) {
		/* writes of no submission: nothing to report */
		b->pending = false;
		b->pending_silent = false;
	} else if (!b->latched) {
		b->latched = true;
		b->latched_sub = b->pending_sub;
		b->latched_wait[0] = b->pending_wait[0];
		b->latched_wait[1] = b->pending_wait[1];
		b->pending = false;
	}
}

static void vsync_cb(const void *dev, void *user)
{
	struct ce_twoplane *b = user;

	(void)dev;
	b->vsyncs++;
	note_latch(b);
	b->port->wake(b->port->wake_arg);
}

static void plane_caps(ce_plane_caps *p, uint32_t id, uint8_t kind, int32_t zpos, uint8_t blend)
{
	p->id = id;
	p->outputs = 1u << 0;
	p->kind = kind;
	p->zpos_min = zpos;
	p->zpos_max = zpos;
	p->blend_modes = (uint8_t)(1u << blend);
	p->transforms = 1u << CE_TRANSFORM_NORMAL;
	/* the driver programs a plane at the buffer's size from the top left */
	p->full_output_only = 1;
}

static void twoplane_capabilities(void *ctx, ce_capabilities *out)
{
	struct ce_twoplane *b = ctx;
	ce_plane_caps *app = &out->planes[0];
	ce_plane_caps *safety = &out->planes[1];

	out->outputs[0] = (ce_output_caps){.id = 0, .width = b->width, .height = b->height};
	out->output_count = 1;

	plane_caps(app, CE_TWOPLANE_PLANE_APP, CE_PLANE_PRIMARY, 0, CE_BLEND_OPAQUE);
	static const uint32_t app_formats[] = {CE_FORMAT_RGB565, CE_FORMAT_XRGB8888,
					       CE_FORMAT_ARGB8888};

	app->format_count = 0;
	for (size_t i = 0; i < sizeof(app_formats) / sizeof(app_formats[0]); i++) {
		if (b->hw->app_format_ok(app_formats[i])) {
			app->formats[app->format_count++] = (ce_format){.format = app_formats[i]};
		}
	}

	plane_caps(safety, CE_TWOPLANE_PLANE_SAFETY, CE_PLANE_OVERLAY, 1, CE_BLEND_PREMULTIPLIED);
	safety->formats[0] = (ce_format){.format = CE_FORMAT_ARGB8888};
	safety->format_count = 1;

	out->plane_count = 2;
	/* Writes before a latch ride on the pending one: the newer values win. */
	out->replace_pending = 1;
}

/* The assignment's layer on plane `plane`, or NULL. */
static const ce_layer *layer_on(const ce_frame *frame, const ce_assignment *a, size_t n,
				uint32_t plane)
{
	for (size_t i = 0; i < n; i++) {
		if (a[i].plane == plane) {
			return &frame->layers[a[i].layer];
		}
	}
	return NULL;
}

static ce_status twoplane_check(void *ctx, const ce_frame *frame, const ce_assignment *a,
				size_t n)
{
	struct ce_twoplane *b = ctx;
	const ce_layer *app = layer_on(frame, a, n, CE_TWOPLANE_PLANE_APP);
	const ce_layer *safety = layer_on(frame, a, n, CE_TWOPLANE_PLANE_SAFETY);

	/* The safety plane is never switched off: the driver has no call for it. */
	if (safety == NULL) {
		return CE_ERR_BACKEND_REJECTED;
	}
	const struct ce_twoplane_record *s = record(b, safety->buffer);

	if (s == NULL) {
		return CE_ERR_BACKEND_UNKNOWN_BUFFER;
	}
	/* Only the driver's two buffers: the one on the plane, or the other one,
	 * which a flip puts there.
	 */
	if (s->pa != b->safety_pa) {
		uint32_t w, h, stride;
		void *back = b->hw->safety_buffer(b->dev, &w, &h, &stride);

		if (s->pa != (uintptr_t)back) {
			return CE_ERR_BACKEND_REJECTED;
		}
	}
	if (app != NULL) {
		const struct ce_twoplane_record *f = record(b, app->buffer);

		if (f == NULL) {
			return CE_ERR_BACKEND_UNKNOWN_BUFFER;
		}
		if (f->pa == 0 || !b->hw->app_format_ok(f->format)) {
			return CE_ERR_BACKEND_REJECTED;
		}
	}
	return CE_OK;
}

/* ---- Readiness: the flag table and the tokens the engine gave ---- */

/* The flag of a token in the table, shared with any context. */
static volatile uint8_t *flag(struct ce_twoplane *b, uint64_t token)
{
	return (volatile uint8_t *)&b->ready[token];
}

static bool token_in_table(uint64_t token)
{
	return token != 0 && token < CE_TWOPLANE_READY_SLOTS;
}

/* The token set_readiness gave for buffer, or 0. */
static uint64_t token_of(const struct ce_twoplane *b, uint32_t buffer)
{
	for (size_t i = 0; i < CE_TWOPLANE_READY_BUFFERS; i++) {
		if (b->attached[i].token != 0 && b->attached[i].buffer == buffer) {
			return b->attached[i].token;
		}
	}
	return 0;
}

static bool token_attached(const struct ce_twoplane *b, uint64_t token)
{
	for (size_t i = 0; i < CE_TWOPLANE_READY_BUFFERS; i++) {
		if (b->attached[i].token == token) {
			return true;
		}
	}
	return false;
}

/* Engine thread. The flag starts unset for the token's next use. */
static void clear_flag(struct ce_twoplane *b, uint64_t token)
{
	if (!token_in_table(token)) {
		return;
	}
	unsigned int key = b->port->irq_lock();

	*flag(b, token) = 0;
	b->port->irq_unlock(key);
}

static bool waits_on(const struct ce_twoplane_wait w[2], uint64_t token)
{
	return w[0].token == token || w[1].token == token;
}

/* Every token of w has its flag set, or is 0 (none, or cleared). */
static bool flags_set(struct ce_twoplane *b, const struct ce_twoplane_wait w[2])
{
	for (size_t i = 0; i < 2; i++) {
		if (w[i].token != 0 && !(token_in_table(w[i].token) && *flag(b, w[i].token) != 0)) {
			return false;
		}
	}
	return true;
}

/* Engine thread: a frame showing the buffers of w latched, so they no
 * longer wait on their tokens (the engine ends their pending state).
 */
static void release_waits(struct ce_twoplane *b, const struct ce_twoplane_wait w[2])
{
	for (size_t i = 0; i < 2; i++) {
		if (w[i].token == 0) {
			continue;
		}
		for (size_t j = 0; j < CE_TWOPLANE_READY_BUFFERS; j++) {
			if (b->attached[j].token == w[i].token && b->attached[j].buffer == w[i].buffer) {
				b->attached[j].token = 0;
			}
		}
		if (!token_attached(b, w[i].token)) {
			clear_flag(b, w[i].token);
		}
	}
}

static ce_status twoplane_set_readiness(void *ctx, uint32_t buffer, uint64_t token)
{
	struct ce_twoplane *b = ctx;
	struct ce_twoplane_wait *free_slot = NULL;

	/* A token the table cannot hold is refused, never ignored. */
	if (!token_in_table(token)) {
		return CE_ERR_BACKEND_REJECTED;
	}
	for (size_t i = 0; i < CE_TWOPLANE_READY_BUFFERS; i++) {
		struct ce_twoplane_wait *w = &b->attached[i];

		if (w->token != 0 && w->buffer == buffer) {
			w->token = token;
			return CE_OK;
		}
		if (w->token == 0 && free_slot == NULL) {
			free_slot = w;
		}
	}
	if (free_slot == NULL) {
		return CE_ERR_BACKEND_REJECTED;
	}
	*free_slot = (struct ce_twoplane_wait){.buffer = buffer, .token = token};
	return CE_OK;
}

static void forget_buffer(struct ce_twoplane_wait w[2], uint32_t buffer)
{
	for (size_t i = 0; i < 2; i++) {
		if (w[i].token != 0 && w[i].buffer == buffer) {
			w[i].token = 0;
		}
	}
}

static void twoplane_clear_readiness(void *ctx, uint32_t buffer)
{
	struct ce_twoplane *b = ctx;
	uint64_t token = token_of(b, buffer);

	for (size_t i = 0; i < CE_TWOPLANE_READY_BUFFERS; i++) {
		if (b->attached[i].token != 0 && b->attached[i].buffer == buffer) {
			b->attached[i].token = 0;
		}
	}
	/* The buffer no longer waits: a held frame may be written now. */
	forget_buffer(b->held_wait, buffer);
	unsigned int key = b->port->irq_lock();

	forget_buffer(b->pending_wait, buffer);
	forget_buffer(b->latched_wait, buffer);
	b->port->irq_unlock(key);
	if (token != 0 && !token_attached(b, token)) {
		clear_flag(b, token);
	}
}

static void twoplane_readiness_failed(void *ctx, uint64_t token)
{
	struct ce_twoplane *b = ctx;

	/* Never written: dropped as it is. */
	if (b->held && waits_on(b->held_wait, token)) {
		b->held = false;
	}
	/* Written already (its flags were set), and the engine drops it: its
	 * latch is never reported, and the planes go back to what the engine
	 * has on screen.
	 */
	unsigned int key = b->port->irq_lock();

	if (b->pending && !b->pending_silent && waits_on(b->pending_wait, token)) {
		b->pending_silent = true;
		b->restore = true;
	}
	if (b->latched && waits_on(b->latched_wait, token)) {
		b->latched = false;
		b->restore = true;
	}
	b->port->irq_unlock(key);
	for (size_t i = 0; i < CE_TWOPLANE_READY_BUFFERS; i++) {
		if (b->attached[i].token == token) {
			b->attached[i].token = 0;
		}
	}
	clear_flag(b, token);
}

const ce_readiness_ops ce_twoplane_readiness_ops = {
	.set_readiness = twoplane_set_readiness,
	.clear_readiness = twoplane_clear_readiness,
	.readiness_failed = twoplane_readiness_failed,
};

int ce_twoplane_token_ready(struct ce_twoplane *b, uint64_t token)
{
	if (!token_in_table(token)) {
		return -CE_TWOPLANE_EINVAL;
	}
	*flag(b, token) = 1;
	b->port->wake(b->port->wake_arg);
	return 0;
}

/* ---- Writing the planes ---- */

/* What a checked frame writes, and the tokens its buffers wait on. */
static void frame_planes(const struct ce_twoplane *b, const ce_frame *frame,
			 const ce_assignment *a, size_t n, struct ce_twoplane_planes *want,
			 struct ce_twoplane_wait wait[2])
{
	const ce_layer *app = layer_on(frame, a, n, CE_TWOPLANE_PLANE_APP);
	const ce_layer *safety = layer_on(frame, a, n, CE_TWOPLANE_PLANE_SAFETY);

	/* Member by member: no aggregate the compiler would clear with a call
	 * the firmware may not have (scripts/check-am62p-r5f-c.sh).
	 */
	want->app_on = app != NULL;
	want->app_id = 0;
	want->app.seq = 0;
	want->app.pa = 0;
	want->app.width = 0;
	want->app.height = 0;
	want->app.stride_bytes = 0;
	want->app.format = 0;
	wait[0].buffer = 0;
	wait[0].token = 0;
	if (app != NULL) {
		const struct ce_twoplane_record *f = record(b, app->buffer);

		want->app_id = f->id;
		want->app.seq = f->seq;
		want->app.pa = f->pa;
		want->app.width = f->width;
		want->app.height = f->height;
		want->app.stride_bytes = f->stride_bytes;
		want->app.format = f->format;
		wait[0].buffer = app->buffer;
		wait[0].token = token_of(b, app->buffer);
	}
	want->safety_pa = record(b, safety->buffer)->pa;
	wait[1].buffer = safety->buffer;
	wait[1].token = token_of(b, safety->buffer);
}

/* Engine thread. Writes what differs between want and the planes. */
static ce_status write_planes(struct ce_twoplane *b, const struct ce_twoplane_planes *want)
{
	if (want->app_on) {
		/* A new application frame is committed, a buffer drawn again
		 * included: its frame number is what the A53 learns back. A frame
		 * that only redraws the safety layer leaves the plane alone, as
		 * before. One commit per change: the plane is enabled only when off.
		 */
		if (!b->app_on || want->app_id != b->app_id || want->app.seq != b->app_seq) {
			if (b->hw->set_app_buffer(b->dev, &want->app) != 0) {
				return CE_ERR_BACKEND_REJECTED; /* refused before any write */
			}
			b->app_id = want->app_id;
			b->app_seq = want->app.seq;
			b->app_buf = want->app;
		}
		if (!b->app_on) {
			if (b->hw->enable_app_plane(b->dev, true) != 0) {
				return CE_ERR_BACKEND_REJECTED; /* stays off: a later frame retries */
			}
			b->app_on = true;
		}
	} else if (b->app_on) {
		if (b->hw->enable_app_plane(b->dev, false) != 0) {
			return CE_ERR_BACKEND_REJECTED; /* stays on: a later frame retries */
		}
		b->app_on = false;
	}
	if (want->safety_pa != b->safety_pa) {
		if (b->hw->safety_flip(b->dev) != 0) {
			return CE_ERR_BACKEND_REJECTED; /* the plane keeps its buffer */
		}
		b->safety_pa = want->safety_pa;
	}
	return CE_OK;
}

static void current_planes(const struct ce_twoplane *b, struct ce_twoplane_planes *out)
{
	*out = (struct ce_twoplane_planes){.app_on = b->app_on,
					   .app_id = b->app_id,
					   .app = b->app_buf,
					   .safety_pa = b->safety_pa};
	out->app.seq = b->app_seq;
}

/* Writes want for submission and records its pending latch. */
static ce_status write_frame(struct ce_twoplane *b, uint64_t submission, bool silent,
			     const struct ce_twoplane_planes *want,
			     const struct ce_twoplane_wait wait[2])
{
	/* What the engine has on screen, should it withdraw this frame after
	 * its writes. A restore still to be written keeps the one it has.
	 */
	if ((wait[0].token != 0 || wait[1].token != 0) && !b->restore) {
		current_planes(b, &b->before);
	}
	ce_status rc = write_planes(b, want);

	if (rc != CE_OK) {
		return rc;
	}
	if (!silent) {
		b->restore = false; /* these writes replace what it would write */
	}
	unsigned int key = b->port->irq_lock();

	/* The pending submission, if the hardware took it before these writes
	 * were complete, was on the panel: report it rather than replace it.
	 */
	note_latch(b);
	b->pending = true;
	b->pending_silent = silent;
	b->pending_sub = submission;
	b->pending_count = b->hw->commit_count(b->dev);
	b->pending_wait[0] = wait[0];
	b->pending_wait[1] = wait[1];
	b->port->irq_unlock(key);
	return CE_OK;
}

static ce_status twoplane_commit(void *ctx, uint64_t submission, const ce_frame *frame,
				 const ce_assignment *a, size_t n)
{
	struct ce_twoplane *b = ctx;
	ce_status rc = twoplane_check(ctx, frame, a, n);

	if (rc != CE_OK) {
		return rc;
	}
	/* The engine takes every latch before it commits. An unreported one here
	 * would leave no room to report the pending submission's, should it latch
	 * during these writes: refuse before writing anything.
	 */
	unsigned int key = b->port->irq_lock();
	bool slot_full = b->latched;
	bool written = b->pending && !b->pending_silent;

	b->port->irq_unlock(key);
	if (slot_full) {
		return CE_ERR_BACKEND_BUSY;
	}
	struct ce_twoplane_planes want;
	struct ce_twoplane_wait wait[2];

	frame_planes(b, frame, a, n, &want, wait);
	/* A frame with tokens does not ride on an unlatched one, so that what
	 * is on the planes before it is what the engine has on screen.
	 */
	if ((wait[0].token != 0 || wait[1].token != 0) && written) {
		return CE_ERR_BACKEND_BUSY;
	}
	if (!flags_set(b, wait)) {
		/* Held: poll_event writes it once its flags are set. It replaces
		 * a frame held before.
		 */
		b->held = true;
		b->held_sub = submission;
		b->held_planes = want;
		b->held_wait[0] = wait[0];
		b->held_wait[1] = wait[1];
		return CE_OK;
	}
	rc = write_frame(b, submission, false, &want, wait);
	if (rc == CE_OK) {
		b->held = false; /* replaced */
	}
	return rc;
}

/* Engine thread, no latch unreported: writes the planes back (restore) or
 * the held frame whose flags are set. A write the driver refuses is tried
 * again at the next poll_event (the engine's latch timeout reports a frame
 * that never gets through).
 */
static void write_waiting(struct ce_twoplane *b)
{
	unsigned int key = b->port->irq_lock();
	bool written = b->pending && !b->pending_silent;

	b->port->irq_unlock(key);
	if (written) {
		return;
	}
	if (b->restore) {
		static const struct ce_twoplane_wait none[2];

		if (write_frame(b, 0, true, &b->before, none) != CE_OK) {
			return;
		}
		b->restore = false;
	}
	if (b->held && flags_set(b, b->held_wait)) {
		if (write_frame(b, b->held_sub, false, &b->held_planes, b->held_wait) == CE_OK) {
			b->held = false;
		}
	}
}

static bool twoplane_poll_event(void *ctx, ce_backend_event *out)
{
	struct ce_twoplane *b = ctx;

	for (int pass = 0; pass < 2; pass++) {
		struct ce_twoplane_wait done[2];
		unsigned int key = b->port->irq_lock();

		/* the latch already noted first: it is the older one */
		note_latch(b);
		bool have = b->latched;

		if (have) {
			*out = (ce_backend_event){
				.submission = b->latched_sub, .output = 0, .kind = CE_BACKEND_LATCHED};
			b->latched = false;
			done[0] = b->latched_wait[0];
			done[1] = b->latched_wait[1];
			/* the pending submission may have latched behind it */
			note_latch(b);
		}
		b->port->irq_unlock(key);
		if (have) {
			release_waits(b, done);
			return true;
		}
		if (pass == 0 && (b->held || b->restore)) {
			/* nothing to report: a frame that waited may go now, and
			 * may even have latched during its writes */
			write_waiting(b);
			continue;
		}
		break;
	}
	return false;
}

const ce_backend_ops ce_twoplane_ops = {
	.capabilities = twoplane_capabilities,
	.check = twoplane_check,
	.commit = twoplane_commit,
	.poll_event = twoplane_poll_event,
};

int ce_twoplane_init(struct ce_twoplane *b, const struct ce_twoplane_hw *hw,
		     const struct ce_twoplane_port *port, const void *dev)
{
	uint32_t stride;

	if (!port->device_ready(dev)) {
		return -CE_TWOPLANE_ENODEV;
	}
	/* The safety plane already scans the driver's front buffer: a frame that
	 * names it needs no flip.
	 */
	*b = (struct ce_twoplane){.hw = hw,
				  .port = port,
				  .dev = dev,
				  .safety_pa = (uintptr_t)hw->safety_front(dev)};
	(void)hw->safety_buffer(dev, &b->width, &b->height, &stride);
	/* the safety plane's blend mode, as its capabilities say (Slint's
	 * software renderer writes premultiplied pixels) */
	(void)hw->safety_premultiplied(dev, true);
	hw->set_vsync_callback(dev, vsync_cb, b);
	return 0;
}
