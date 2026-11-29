/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * The QEMU hardware binding (hw_qemu.h): the fake driver and fake panel of
 * the host run (tests/board/am62p_r5f/host/fake_panel.c), made for Zephyr.
 *
 * The fake driver writes shadow registers and counts one commit per write.
 * A k_timer expires every HW_QEMU_VSYNC_MS and stands in for the frame
 * start: in the timer interrupt it copies the shadow registers to the
 * active ones, makes the latched count equal the commit count, and runs
 * the backend's vsync callback. The host fake does the same from a plain
 * function call; here it is a real interrupt of the emulated CPU, so the
 * backend's interrupt lock is really used.
 *
 * Nothing here is AM62P hardware. The register model is the host fake's,
 * not the DSS's.
 */
#include "hw_qemu.h"

#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#include "scenes.h"

enum { WIDTH = HW_QEMU_WIDTH, HEIGHT = HW_QEMU_HEIGHT };

struct regs {
	struct ce_twoplane_buf app;
	bool app_on;
	unsigned safety; /* index of the safety buffer the plane scans */
};

/* Written by the thread under irq_lock, latched by the timer interrupt. */
static struct regs shadow, active;
static uint32_t commits, latched;
static unsigned vsyncs, latches;
static ce_twoplane_vsync_cb_t vsync_cb;
static void *vsync_user;

static uint32_t safety_mem[2][WIDTH * HEIGHT];
static const int dev_token;

/* The simulated frame start. Runs in the system timer's interrupt. */
static void frame_start(struct k_timer *timer)
{
	ARG_UNUSED(timer);

	vsyncs++;
	if (latched != commits) {
		active = shadow;
		latched = commits;
		latches++;
	}
	if (vsync_cb != NULL) {
		vsync_cb(&dev_token, vsync_user);
	}
}

static K_TIMER_DEFINE(vsync_timer, frame_start, NULL);

static bool hw_app_format_ok(uint32_t format)
{
	return format == CE_FORMAT_RGB565;
}

/* Every write is one commit. The lock keeps a frame start from seeing the
 * write without its count.
 */
static int hw_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	shadow.app = *buf;
	commits++;
	irq_unlock(key);
	return 0;
}

static int hw_enable_app_plane(const void *dev, bool on)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	shadow.app_on = on;
	commits++;
	irq_unlock(key);
	return 0;
}

static int hw_safety_flip(const void *dev)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	shadow.safety ^= 1u;
	commits++;
	irq_unlock(key);
	return 0;
}

static void *hw_safety_buffer(const void *dev, uint32_t *w, uint32_t *h, uint32_t *stride)
{
	ARG_UNUSED(dev);
	*w = WIDTH;
	*h = HEIGHT;
	*stride = WIDTH * 4;
	return safety_mem[shadow.safety ^ 1u];
}

static void *hw_safety_front(const void *dev)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();
	void *front = safety_mem[active.safety];

	irq_unlock(key);
	return front;
}

static int hw_safety_premultiplied(const void *dev, bool on)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(on);
	return 0;
}

static uint32_t hw_commit_count(const void *dev)
{
	ARG_UNUSED(dev);
	return commits;
}

static uint32_t hw_latched_count(const void *dev)
{
	ARG_UNUSED(dev);
	return latched;
}

static void hw_set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	ARG_UNUSED(dev);
	unsigned int key = irq_lock();

	vsync_cb = cb;
	vsync_user = user;
	irq_unlock(key);
}

const struct ce_twoplane_hw hw_qemu = {
	.app_format_ok = hw_app_format_ok,
	.set_app_buffer = hw_set_app_buffer,
	.enable_app_plane = hw_enable_app_plane,
	.safety_flip = hw_safety_flip,
	.safety_buffer = hw_safety_buffer,
	.safety_front = hw_safety_front,
	.safety_premultiplied = hw_safety_premultiplied,
	.commit_count = hw_commit_count,
	.latched_count = hw_latched_count,
	.set_vsync_callback = hw_set_vsync_callback,
};

const void *hw_qemu_dev(void)
{
	return &dev_token;
}

bool hw_qemu_ready(const void *dev)
{
	return dev == &dev_token;
}

void hw_qemu_start(void)
{
	for (size_t i = 0; i < WIDTH * HEIGHT; i++) {
		safety_mem[0][i] = 0xFF123456u;
	}
	k_timer_start(&vsync_timer, K_MSEC(HW_QEMU_VSYNC_MS), K_MSEC(HW_QEMU_VSYNC_MS));
}

unsigned hw_qemu_vsyncs(void)
{
	return vsyncs;
}

unsigned hw_qemu_latches(void)
{
	return latches;
}

/* ---- The fake panel ---- */

enum colour { BLACK, RED, BLUE, GREEN, OTHER };
static const char *const colour_names[] = {"black", "red", "blue", "green", "other"};

/* What the panel shows at (x, y): the safety pixel, premultiplied, over the
 * application plane (or the controller's black background when it is off).
 */
static enum colour panel_at(const struct regs *r, uint32_t x, uint32_t y)
{
	uint32_t s = safety_mem[r->safety][y * WIDTH + x];

	if (s == SCENES_SAFETY_RED) {
		return RED;
	}
	if (s != SCENES_CLEAR) {
		return OTHER;
	}
	if (!r->app_on) {
		return BLACK;
	}
	const uint16_t *app = (const uint16_t *)r->app.pa;
	uint16_t p = app[y * (r->app.stride_bytes / 2) + x];

	return p == SCENES_APP_BLUE ? BLUE : p == SCENES_APP_GREEN ? GREEN : OTHER;
}

/* corner, left rectangle, right rectangle, by scene (1-based); the same
 * table as host/fake_panel.c.
 */
static const enum colour expected[][3] = {
	{BLACK, BLACK, BLACK}, /* unused */
	{RED, RED, RED},       /* 1 safety-only */
	{BLUE, RED, BLUE},     /* 2 app-under-safety */
	{GREEN, RED, GREEN},   /* 3 app-replaced */
	{GREEN, GREEN, RED},   /* 4 safety-flipped */
	{BLACK, BLACK, RED},   /* 5 app-off */
	{BLACK, BLACK, RED},   /* 6 refused-no-safety: unchanged */
	{BLACK, BLACK, RED},   /* 7 refused-blank: unchanged */
	{BLACK, BLACK, RED},   /* 8 refused-foreign-safety: unchanged */
};
enum { SCENES = ARRAY_SIZE(expected) - 1 };

bool hw_qemu_panel_check(unsigned scene)
{
	/* The active registers as one frame start left them. */
	unsigned int key = irq_lock();
	struct regs now = active;

	irq_unlock(key);

	struct scenes_rect l = scenes_rect(WIDTH, HEIGHT, SCENES_RECT_LEFT);
	struct scenes_rect r = scenes_rect(WIDTH, HEIGHT, SCENES_RECT_RIGHT);
	enum colour seen[3] = {
		panel_at(&now, 0, 0),
		panel_at(&now, l.x + l.width / 2, l.y + l.height / 2),
		panel_at(&now, r.x + r.width / 2, r.y + r.height / 2),
	};
	bool ok = scene >= 1 && scene <= SCENES && seen[0] == expected[scene][0] &&
		  seen[1] == expected[scene][1] && seen[2] == expected[scene][2];

	printk("PANEL %u: corner %s, left %s, right %s%s\n", scene, colour_names[seen[0]],
	       colour_names[seen[1]], colour_names[seen[2]], ok ? "" : ": unexpected");
	return ok;
}
