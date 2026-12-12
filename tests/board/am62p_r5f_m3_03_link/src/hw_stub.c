/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Link probe (README.md): a stub struct ce_twoplane_hw in place of the DSS
 * driver binding (tests/board/am62p_r5f/src/hw_am62p.c). It touches no
 * register: the application plane only remembers its buffer, the safety
 * layer is two buffers in RAM, and the commits written so far count as
 * latched at the next vsync (hw_stub_vsync), as the DSS latches its shadow
 * registers at the next frame start. Until 2026-12-12 every commit counted
 * as latched at once, which made scene 11's burst fail (README.md, "Burst
 * release count").
 * It exists so that the scenes, the backend and the engine link for the R5F
 * without yakogl's display drivers. Never flashed; not a board result.
 */
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "ce_twoplane.h"

/* The stub panel. Small, so that the safety layer's two ARGB8888 buffers
 * stay small next to the application buffers of main.c (the real driver's
 * safety buffers are its own, at the panel's size). The probe only links.
 */
#define HW_STUB_WIDTH  64u
#define HW_STUB_HEIGHT 40u

/* main.c: the image's table and the vsync entry point (never called on a
 * board: the image is never flashed).
 */
extern const struct ce_twoplane_hw ce_twoplane_hw_stub;
void hw_stub_vsync(const void *dev);

/* The safety layer, ARGB8888 at the stub panel's size. */
static uint32_t safety_mem[2][HW_STUB_WIDTH * HW_STUB_HEIGHT] __attribute__((aligned(64)));

static struct {
	struct ce_twoplane_buf app;
	bool app_on;
	unsigned int back; /* index of the buffer safety_buffer() hands out */
	bool premultiplied;
	uint32_t commits;
	uint32_t latched; /* commits taken at the last vsync */
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
} stub;

static bool stub_app_format_ok(uint32_t format)
{
	return format == CE_FORMAT_RGB565;
}

static int stub_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	(void)dev;
	stub.app = *buf;
	stub.commits++;
	return 0;
}

static int stub_enable_app_plane(const void *dev, bool enable)
{
	(void)dev;
	stub.app_on = enable;
	stub.commits++;
	return 0;
}

static int stub_safety_flip(const void *dev)
{
	(void)dev;
	stub.back ^= 1u;
	stub.commits++;
	return 0;
}

static void *stub_safety_buffer(const void *dev, uint32_t *width, uint32_t *height,
				uint32_t *stride_bytes)
{
	(void)dev;
	*width = HW_STUB_WIDTH;
	*height = HW_STUB_HEIGHT;
	*stride_bytes = HW_STUB_WIDTH * 4u;
	return safety_mem[stub.back];
}

static void *stub_safety_front(const void *dev)
{
	(void)dev;
	return safety_mem[stub.back ^ 1u];
}

static int stub_safety_premultiplied(const void *dev, bool on)
{
	(void)dev;
	stub.premultiplied = on;
	return 0;
}

static uint32_t stub_commit_count(const void *dev)
{
	(void)dev;
	return stub.commits;
}

static uint32_t stub_latched_count(const void *dev)
{
	(void)dev;
	return stub.latched;
}

static void stub_set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	(void)dev;
	stub.cb = cb;
	stub.cb_user = user;
}

/* The frame start, in the vsync timer's interrupt: everything committed so
 * far is latched, then the backend's callback runs (as the DSS's GO bit
 * clears at the frame start before the driver's VP interrupt).
 */
void hw_stub_vsync(const void *dev)
{
	stub.latched = stub.commits;
	if (stub.cb != NULL) {
		stub.cb(dev, stub.cb_user);
	}
}

const struct ce_twoplane_hw ce_twoplane_hw_stub = {
	.app_format_ok = stub_app_format_ok,
	.set_app_buffer = stub_set_app_buffer,
	.enable_app_plane = stub_enable_app_plane,
	.safety_flip = stub_safety_flip,
	.safety_buffer = stub_safety_buffer,
	.safety_front = stub_safety_front,
	.safety_premultiplied = stub_safety_premultiplied,
	.commit_count = stub_commit_count,
	.latched_count = stub_latched_count,
	.set_vsync_callback = stub_set_vsync_callback,
};
