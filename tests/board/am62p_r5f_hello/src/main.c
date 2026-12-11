/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Hello for the Verdin AM62P's MCU R5F: one line at start, then one line a
 * second with the uptime, so the console and the system timer both show.
 * Host build only; not run on any board.
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#ifndef HELLO_TICKS
#define HELLO_TICKS 10
#endif

int main(void)
{
	printk("R5F: hello from %s\n", CONFIG_BOARD_TARGET);
	for (int i = 1; i <= HELLO_TICKS; i++) {
		k_msleep(1000);
		printk("R5F: tick %d uptime %lld ms\n", i, (long long)k_uptime_get());
	}
	printk("R5F: done\n");
	return 0;
}
