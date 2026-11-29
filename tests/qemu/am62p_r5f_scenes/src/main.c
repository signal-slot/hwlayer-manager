/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * The AM62P board test's scene sequence (tests/board/am62p_r5f/src/scenes.c)
 * in an upstream Zephyr image for qemu_cortex_r5: the engine's C API and
 * the two-plane backend, on a fake driver and a fake panel (hw_qemu.c),
 * with Zephyr as the port. See README.md.
 *
 * This is QEMU emulation. It is not an AM62P observation.
 *
 * Console: the lines of scenes.c (BEGIN, SETUP, SCENE, RESULT), one PANEL
 * line per scene, and a last line "QEMU-R5-APP PASS" or "QEMU-R5-APP FAIL
 * ...". The run then ends QEMU through semihosting: exit status 0 on PASS,
 * 1 on FAIL.
 */
#include <zephyr/arch/common/semihost.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#include "hw_qemu.h"
#include "scenes.h"

/* How long each scene is held. Nobody photographs a fake panel, so this is
 * the host run's value, not the board's 5000 ms.
 */
#define HOLD_MS 100u

/* Given at every simulated vsync (port wake), taken by the main thread. */
static K_SEM_DEFINE(vsync_sem, 0, 1);

/* The application frames, RGB565 at the fake panel's size. */
static uint16_t app_mem[2][HW_QEMU_WIDTH * HW_QEMU_HEIGHT];

static unsigned held, panel_failures, wakes, flushes;

static unsigned int port_irq_lock(void)
{
	return irq_lock();
}

static void port_irq_unlock(unsigned int key)
{
	irq_unlock(key);
}

/* Runs in the timer interrupt. */
static void port_wake(void *arg)
{
	wakes++;
	k_sem_give(arg);
}

static void env_wait_wake(uint32_t ms)
{
	(void)k_sem_take(&vsync_sem, K_MSEC(ms));
}

static void env_hold(uint32_t ms, unsigned scene)
{
	k_msleep(ms);
	held++;
	if (!hw_qemu_panel_check(scene)) {
		panel_failures++;
	}
}

/* The fake panel reads the same memory the CPU wrote: nothing to flush. */
static void env_flush(void *p, size_t len)
{
	ARG_UNUSED(p);
	ARG_UNUSED(len);
	flushes++;
}

static void finish(bool pass)
{
	/* Semihosting SYS_EXIT. ADP_Stopped_ApplicationExit (0x20026) makes
	 * QEMU exit with status 0; any other reason makes it exit with 1.
	 */
	const enum semihost_instr sys_exit = (enum semihost_instr)0x18;

	semihost_exec(sys_exit, (void *)(uintptr_t)(pass ? 0x20026 : 0x20023));
}

int main(void)
{
	const struct scenes_env env = {
		.hw = &hw_qemu,
		.dev = hw_qemu_dev(),
		.irq_lock = port_irq_lock,
		.irq_unlock = port_irq_unlock,
		.wake = port_wake,
		.wake_arg = &vsync_sem,
		.device_ready = hw_qemu_ready,
		.wait_wake = env_wait_wake,
		.hold = env_hold,
		.flush = env_flush,
		.log = printk,
		.app_mem = {app_mem[0], app_mem[1]},
		.app_size = sizeof(app_mem[0]),
		.hold_ms = HOLD_MS,
	};

	hw_qemu_start();

	bool pass = scenes_run(&env);

	printk("QEMU-R5-APP: simulated vsyncs %u (period %u ms), latches %u, wakes %u, "
	       "flushes %u, scenes held %u, panel failures %u\n",
	       hw_qemu_vsyncs(), (unsigned)HW_QEMU_VSYNC_MS, hw_qemu_latches(), wakes, flushes,
	       held, panel_failures);
	pass = pass && held == 8 && panel_failures == 0 && wakes > 0 && flushes > 0;
	printk("QEMU-R5-APP %s\n", pass ? "PASS" : "FAIL");
	finish(pass);

	/* Reached only without semihosting. */
	for (;;) {
		k_sleep(K_FOREVER);
	}
	return 0;
}
