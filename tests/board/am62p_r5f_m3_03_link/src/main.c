/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Link probe (README.md): the Zephyr port of tests/board/am62p_r5f_m3_03
 * (its src/main.c, as far as it does not need yakogl), with the stub
 * hardware layer of hw_stub.c in place of the DSS driver binding. It calls
 * the M3-03 sequence once, so that the scenes, the two-plane backend and
 * the engine are all in the link. A k_timer stands in for the driver's vsync
 * interrupt.
 *
 * NOT a board image: never flashed, never run. Nothing it would print is a
 * hardware result.
 */
#include <zephyr/cache.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#include "m3_03.h"

#ifndef TEST_APP_MAX_WIDTH
#define TEST_APP_MAX_WIDTH 1280
#endif
#ifndef TEST_APP_MAX_HEIGHT
#define TEST_APP_MAX_HEIGHT 800
#endif
#ifndef TEST_HOLD_MS
#define TEST_HOLD_MS 5000
#endif

/* hw_stub.c */
extern const struct ce_twoplane_hw ce_twoplane_hw_stub;
void hw_stub_vsync(const void *dev);

#ifdef M3_A53_RINGS
/* rings_main.c: the ring variant only (README.md, "Ring variant"). */
void m3_rings_vsync(void);
void m3_rings_phase(void);
#endif

/* The stub has no device: the backend only hands this pointer back. */
static const int stub_dev;

static K_SEM_DEFINE(vsync_sem, 0, 1);

/* The application frames, as in the M3-03 app: same size, same alignment. */
static uint16_t app_mem[2][TEST_APP_MAX_WIDTH * TEST_APP_MAX_HEIGHT] __aligned(64);

static void vsync_tick(struct k_timer *t)
{
	(void)t;
	hw_stub_vsync(&stub_dev);
#ifdef M3_A53_RINGS
	m3_rings_vsync();
#endif
}

static K_TIMER_DEFINE(vsync_timer, vsync_tick, NULL);

static unsigned int port_irq_lock(void)
{
	return irq_lock();
}

static void port_irq_unlock(unsigned int key)
{
	irq_unlock(key);
}

static void port_wake(void *arg)
{
	k_sem_give(arg);
}

static bool port_device_ready(const void *dev)
{
	return dev == &stub_dev;
}

static void env_wait_wake(uint32_t ms)
{
	(void)k_sem_take(&vsync_sem, K_MSEC(ms));
}

static uint64_t env_now_us(void)
{
	return k_ticks_to_us_floor64((uint64_t)k_uptime_ticks());
}

static void env_delay_us(uint32_t us)
{
	k_busy_wait(us);
}

static void env_hold(uint32_t ms, unsigned scene, const struct m3_view *expect)
{
	(void)scene;
	(void)expect;
	k_msleep(ms);
}

static int env_flush(void *p, size_t len)
{
	return sys_cache_data_flush_range(p, len);
}

int main(void)
{
	const struct m3_env env = {
		.hw = &ce_twoplane_hw_stub,
		.dev = &stub_dev,
		.irq_lock = port_irq_lock,
		.irq_unlock = port_irq_unlock,
		.wake = port_wake,
		.wake_arg = &vsync_sem,
		.device_ready = port_device_ready,
		.wait_wake = env_wait_wake,
		.now_us = env_now_us,
		.delay_us = env_delay_us,
		.hold = env_hold,
		.flush = env_flush,
		.log = printk,
		.app_mem = {app_mem[0], app_mem[1]},
		.app_size = sizeof(app_mem[0]),
		.hold_ms = TEST_HOLD_MS,
		.host_fake = false,
	};

	printk("m3-03 link probe: stub hardware layer, not a board result\n");
	k_timer_start(&vsync_timer, K_MSEC(16), K_MSEC(16));
#ifdef M3_A53_RINGS
	m3_rings_phase();
#endif

	(void)m3_03_run(&env);

	for (;;) {
		k_sleep(K_FOREVER);
	}
	return 0;
}
