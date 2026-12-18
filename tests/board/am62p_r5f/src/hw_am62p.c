/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * struct ce_twoplane_hw for the AM62P DSS driver of
 * zephyr-drivers/am62p_display (<hwlayer_am62p/am62p_dss.h>, copied from
 * yakogl's driver/ module). The backend's
 * device is an opaque pointer and the driver's calls take a const struct
 * device *, so each call goes through a function of the backend's type, and
 * the vsync callback through a trampoline, rather than through a cast of a
 * function pointer.
 *
 * Three things the backend asks for are not in the driver's header; this file
 * gets them from what the header has:
 *
 *   commit_count   counted here: one per successful set_app_buffer,
 *                  enable_app_plane and safety_flip.
 *   latched_count  the highest commit known to be latched. The application
 *                  buffer's commit number is given to the driver as the
 *                  frame's seq, and am62p_dss_app_seq_shown() returns it once
 *                  the hardware latched it (exact). A safety flip is latched
 *                  when am62p_dss_safety_back_free() says so (exact). A
 *                  commit that only switches the application plane has no
 *                  such answer in the header: it is taken as latched at the
 *                  second vsync after its write. That is never early (the
 *                  first vsync callback after the write may belong to a
 *                  frame start before it) and can be one frame late. The
 *                  shadow registers are latched together, so a latched
 *                  commit also latches every commit written before it.
 *   safety_front   the header gives only the back buffer. The first call
 *                  here flips once and waits for the latch: the buffer the
 *                  driver hands out afterwards is the other one. Both are
 *                  clear then, so the panel does not change, and the flip is
 *                  not counted as a commit. NULL if the flip is not latched
 *                  within FRONT_WAIT_MS (the output is off).
 *
 * The commits come from one thread (the engine's); the counts are also read
 * in the driver's interrupt, so they change with interrupts locked.
 *
 * Built for the R5F; run on 2026-12-15, not passed: README.md, "Status".
 */
#include <errno.h>
#include <zephyr/device.h>
#include <zephyr/kernel.h>
#include <hwlayer_am62p/am62p_dss.h>

#include "ce_twoplane.h"

#define FRONT_WAIT_MS 1000

static uint32_t commits;     /* commits written */
static uint32_t latched;     /* the highest commit known to be latched */
static uint32_t flip_commit; /* the last safety flip not yet seen latched, 0: none */
static uint32_t plane_commit; /* the last plane switch not yet seen latched, 0: none */
static uint32_t plane_vsyncs; /* vsync callbacks since plane_commit was written */

/* The driver's two safety buffers, once safety_front() has found both. */
static void *safety_a;
static void *safety_b;

static int dss_format(uint32_t ce)
{
	switch (ce) {
	case CE_FORMAT_RGB565:
		return AM62P_DSS_FMT_RGB565;
	case CE_FORMAT_XRGB8888:
		return AM62P_DSS_FMT_XRGB8888;
	case CE_FORMAT_ARGB8888:
		return AM62P_DSS_FMT_ARGB8888;
	default:
		return -1;
	}
}

static bool app_format_ok(uint32_t format)
{
	return dss_format(format) >= 0;
}

/* Interrupts locked. */
static void latched_to(uint32_t count)
{
	if ((int32_t)(count - latched) > 0) {
		latched = count;
	}
	if (flip_commit != 0 && (int32_t)(latched - flip_commit) >= 0) {
		flip_commit = 0;
	}
	if (plane_commit != 0 && (int32_t)(latched - plane_commit) >= 0) {
		plane_commit = 0;
	}
}

/* Interrupts locked: what the driver says has been latched since. */
static void note_latched(const struct device *dev)
{
	/* 0 before the first application frame; the commit numbers start at 1. */
	uint32_t shown = am62p_dss_app_seq_shown(dev);

	if (shown != 0) {
		latched_to(shown);
	}
	if (flip_commit != 0 && am62p_dss_safety_back_free(dev)) {
		latched_to(flip_commit);
	}
}

static int set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	int format = dss_format(buf->format);

	if (format < 0) {
		return -EINVAL;
	}
	/* The commit's number is the frame's seq: the driver reports it back as
	 * shown when the hardware latched it. buf->seq is not used.
	 */
	const struct am62p_dss_plane_cfg cfg = {
		.seq = commits + 1,
		.pa = buf->pa,
		.width = buf->width,
		.height = buf->height,
		.stride_bytes = buf->stride_bytes,
		.format = (uint32_t)format,
	};
	int rc = am62p_dss_set_app_buffer(dev, &cfg);

	if (rc == 0) {
		unsigned int key = irq_lock();

		commits = cfg.seq;
		irq_unlock(key);
	}
	return rc;
}

static int enable_app_plane(const void *dev, bool enable)
{
	int rc = am62p_dss_enable_app_plane(dev, enable);

	if (rc == 0) {
		unsigned int key = irq_lock();

		plane_commit = ++commits;
		plane_vsyncs = 0;
		irq_unlock(key);
	}
	return rc;
}

static int safety_flip(const void *dev)
{
	int rc = am62p_dss_safety_flip(dev);

	if (rc == 0) {
		unsigned int key = irq_lock();

		flip_commit = ++commits;
		irq_unlock(key);
	}
	return rc;
}

static void *safety_buffer(const void *dev, uint32_t *width, uint32_t *height,
			   uint32_t *stride_bytes)
{
	return am62p_dss_safety_buffer(dev, width, height, stride_bytes);
}

static void *safety_front(const void *dev)
{
	uint32_t w, h, stride;
	void *back = am62p_dss_safety_buffer(dev, &w, &h, &stride);

	if (safety_a == NULL) {
		/* Thread context, before the first commit: ce_twoplane_init(). */
		int64_t end = k_uptime_get() + FRONT_WAIT_MS;

		if (back == NULL || am62p_dss_safety_flip(dev) != 0) {
			return NULL;
		}
		while (!am62p_dss_safety_back_free(dev)) {
			if (k_uptime_get() >= end) {
				return NULL;
			}
			(void)am62p_dss_wait_vsync(dev, K_MSEC(20));
		}
		safety_b = back; /* on the panel now */
		safety_a = am62p_dss_safety_buffer(dev, &w, &h, &stride);
		back = safety_a;
	}
	return back == safety_a ? safety_b : safety_a;
}

static int safety_premultiplied(const void *dev, bool on)
{
	return am62p_dss_safety_premultiplied(dev, on);
}

static uint32_t commit_count(const void *dev)
{
	ARG_UNUSED(dev);
	return commits;
}

static uint32_t latched_count(const void *dev)
{
	unsigned int key = irq_lock();
	uint32_t count;

	note_latched(dev);
	count = latched;
	irq_unlock(key);
	return count;
}

/* The backend's callback, called from the driver's vsync interrupt. It is
 * written once, by set_vsync_callback() from ce_twoplane_init(), before the
 * driver is given the trampoline; there is no teardown call, so it never
 * becomes stale. The guard keeps an interrupt that arrives while it is not
 * set (or with no backend to call) from calling through NULL.
 */
static ce_twoplane_vsync_cb_t vsync_cb;

static void vsync_trampoline(const struct device *dev, void *user)
{
	ce_twoplane_vsync_cb_t cb = vsync_cb;
	unsigned int key = irq_lock();

	note_latched(dev);
	if (plane_commit != 0 && ++plane_vsyncs >= 2) {
		latched_to(plane_commit);
	}
	irq_unlock(key);

	if (cb == NULL || user == NULL) {
		return;
	}
	cb(dev, user);
}

static void set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	vsync_cb = cb;
	/* user is the caller's struct ce_twoplane (scenes.c: static storage). */
	am62p_dss_set_vsync_callback(dev, vsync_trampoline, user);
}

const struct ce_twoplane_hw ce_twoplane_hw_am62p = {
	.app_format_ok = app_format_ok,
	.set_app_buffer = set_app_buffer,
	.enable_app_plane = enable_app_plane,
	.safety_flip = safety_flip,
	.safety_buffer = safety_buffer,
	.safety_front = safety_front,
	.safety_premultiplied = safety_premultiplied,
	.commit_count = commit_count,
	.latched_count = latched_count,
	.set_vsync_callback = set_vsync_callback,
};
