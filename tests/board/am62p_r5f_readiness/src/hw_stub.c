/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * The readiness app's stub two-plane driver (README.md). It touches no
 * register: an application plane and a safety plane kept as shadow and
 * active copies in RAM. Every call that writes the planes is one commit.
 * hw_stub_vsync, run from the app's 16 ms k_timer interrupt, copies the
 * shadow copy to the active one when a commit waits (the latched count
 * reaches the commit count) and then calls the backend's vsync callback,
 * as a display controller latches its shadow registers at a frame start.
 * This is the fake driver of the QEMU readiness scenario
 * (tests/zephyr/qemu_engine/src/twoplane_ready.c) without its prints, plus
 * a cycle-counter stamp of the application-plane write.
 */
#include <zephyr/kernel.h>

#include "ccnt.h"
#include "hw_stub.h"

struct hw_stub hw_stub;
uint32_t hw_stub_app_mem[2][16];
uint32_t hw_stub_safety_mem[2][16];

void hw_stub_vsync(void)
{
	hw_stub.vsyncs++;
	if (hw_stub.latched != hw_stub.commits) {
		hw_stub.active = hw_stub.shadow;
		hw_stub.latched = hw_stub.commits;
	}
	if (hw_stub.cb != NULL) {
		hw_stub.cb(&hw_stub, hw_stub.cb_user);
	}
}

/* One write of the planes: one commit. Called with interrupts locked. */
static void wrote(void)
{
	hw_stub.commits++;
	hw_stub.writes++;
	if (k_is_in_isr()) {
		hw_stub.isr_writes++;
	}
}

static bool stub_app_format_ok(uint32_t format)
{
	return format == CE_FORMAT_XRGB8888 || format == CE_FORMAT_ARGB8888;
}

static int stub_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	hw_stub.last_app_write_ccnt = ccnt_read();
	hw_stub.last_app_write_tb = k_cycle_get_32();
	hw_stub.shadow.app = *buf;
	wrote();
	irq_unlock(key);
	return 0;
}

static int stub_enable_app_plane(const void *dev, bool enable)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	hw_stub.shadow.app_on = enable;
	wrote();
	irq_unlock(key);
	return 0;
}

static int stub_safety_flip(const void *dev)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	hw_stub.shadow.safety ^= 1u;
	wrote();
	irq_unlock(key);
	return 0;
}

static void *stub_safety_buffer(const void *dev, uint32_t *width, uint32_t *height,
				uint32_t *stride_bytes)
{
	ARG_UNUSED(dev);
	*width = HW_STUB_WIDTH;
	*height = HW_STUB_HEIGHT;
	*stride_bytes = HW_STUB_WIDTH * 4u;
	return hw_stub_safety_mem[hw_stub.shadow.safety ^ 1u];
}

static void *stub_safety_front(const void *dev)
{
	ARG_UNUSED(dev);
	return hw_stub_safety_mem[hw_stub.active.safety];
}

static int stub_safety_premultiplied(const void *dev, bool on)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(on);
	return 0;
}

static uint32_t stub_commit_count(const void *dev)
{
	ARG_UNUSED(dev);
	return hw_stub.commits;
}

static uint32_t stub_latched_count(const void *dev)
{
	ARG_UNUSED(dev);
	return hw_stub.latched;
}

static void stub_set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	hw_stub.cb = cb;
	hw_stub.cb_user = user;
	irq_unlock(key);
}

const struct ce_twoplane_hw hw_stub_ops = {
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
