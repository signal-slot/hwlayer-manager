/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Host reproducer for the link probe (../README.md, "Burst release count"):
 * scenes 9 to 12 (../../am62p_r5f_m3_03/src/m3_03_scenes.c) on the two-plane
 * backend with the probe's own stub hardware layer (../src/hw_stub.c,
 * included), instead of the fake panel that check-am62p-m3-03-c.sh uses.
 *
 * The clock is a fake one in microseconds, as in
 * ../../am62p_r5f_m3_03/host/m3_03_host.c: a frame start every FRAME_US,
 * which calls hw_stub_vsync() as the probe's k_timer does on the board.
 * The stub's writes take no time. host_fake is false, as in the probe's
 * main.c, so scene 12b runs (nothing here can see a cache).
 *
 * NOT a board result. Exit status 0 when the sequence prints RESULT PASS.
 */
#include <stdarg.h>
#include <stdio.h>

#include "hw_stub.c"
#include "m3_03.h"

enum { FRAME_US = 16000 };

static const int stub_dev;
static uint64_t now_us, next_frame_us = FRAME_US;

/* Time passes; every frame start on the way runs the stub's vsync. */
static void advance(uint64_t us)
{
	uint64_t to = now_us + us;

	while (next_frame_us <= to) {
		now_us = next_frame_us;
		next_frame_us += FRAME_US;
		hw_stub_vsync(&stub_dev);
	}
	now_us = to;
}

static unsigned int port_irq_lock(void)
{
	return 0;
}

static void port_irq_unlock(unsigned int key)
{
	(void)key;
}

static void port_wake(void *arg)
{
	(void)arg;
}

static bool port_device_ready(const void *dev)
{
	return dev == &stub_dev;
}

static void env_wait_wake(uint32_t ms)
{
	(void)ms;
	advance(next_frame_us - now_us);
}

static uint64_t env_now_us(void)
{
	return now_us;
}

static void env_delay_us(uint32_t us)
{
	advance(us);
}

static void env_hold(uint32_t ms, unsigned scene, const struct m3_view *expect)
{
	(void)scene;
	(void)expect;
	advance((uint64_t)ms * 1000u);
}

static int env_flush(void *p, size_t len)
{
	(void)p;
	(void)len;
	return 0;
}

static void env_log(const char *fmt, ...)
{
	va_list ap;

	va_start(ap, fmt);
	vprintf(fmt, ap);
	va_end(ap);
}

/* The application frames, as in the probe's main.c. */
static _Alignas(64) uint16_t app_mem[2][1280 * 800];

int main(void)
{
	const struct m3_env env = {
		.hw = &ce_twoplane_hw_stub,
		.dev = &stub_dev,
		.irq_lock = port_irq_lock,
		.irq_unlock = port_irq_unlock,
		.wake = port_wake,
		.wake_arg = NULL,
		.device_ready = port_device_ready,
		.wait_wake = env_wait_wake,
		.now_us = env_now_us,
		.delay_us = env_delay_us,
		.hold = env_hold,
		.flush = env_flush,
		.log = env_log,
		.app_mem = {app_mem[0], app_mem[1]},
		.app_size = sizeof(app_mem[0]),
		.hold_ms = 100,
		.host_fake = false,
	};

	return m3_03_run(&env) ? 0 : 1;
}
