/*
 * Zephyr's timing functions for the emulated board, in place of those that
 * read DWT->CYCCNT, which QEMU does not have. The counter is the system timer
 * (SysTick), and stands still until timing_start(), as CYCCNT does.
 *
 * NOTHING READ THROUGH THIS FILE IS A MEASUREMENT.
 */
#include <zephyr/kernel.h>
#include <zephyr/timing/timing.h>

static bool running;
static uint32_t stopped_at;

void board_timing_init(void)
{
}

void board_timing_start(void)
{
	running = true;
}

void board_timing_stop(void)
{
	stopped_at = k_cycle_get_32();
	running = false;
}

timing_t board_timing_counter_get(void)
{
	return running ? k_cycle_get_32() : stopped_at;
}

uint64_t board_timing_cycles_get(volatile timing_t *const start, volatile timing_t *const end)
{
	return (uint32_t)*end - (uint32_t)*start;
}

uint64_t board_timing_freq_get(void)
{
	return sys_clock_hw_cycles_per_sec();
}

uint64_t board_timing_cycles_to_ns(uint64_t cycles)
{
	return cycles * NSEC_PER_SEC / board_timing_freq_get();
}

uint64_t board_timing_cycles_to_ns_avg(uint64_t cycles, uint32_t count)
{
	return board_timing_cycles_to_ns(cycles) / count;
}

uint32_t board_timing_freq_get_mhz(void)
{
	return (uint32_t)(board_timing_freq_get() / 1000000u);
}
