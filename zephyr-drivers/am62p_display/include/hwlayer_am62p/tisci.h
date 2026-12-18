/*
 * SPDX-License-Identifier: Apache-2.0
 * SPDX-FileCopyrightText: 2026 Signal Slot, Inc.
 *
 * The power and clock requests of the DSS and DSI drivers, implemented on
 * Zephyr's TISCI driver (ti,k2g-sci) by drivers/tisci_zephyr.c when
 * CONFIG_HWLAYER_AM62P_DISPLAY_TISCI is set.
 *
 * On the MCU R5F, Zephyr's TISCI driver works only with a secure proxy
 * driver that polls the response thread, which has no interrupt on that
 * core: Zephyr v4.5.0 has none (README.md, "TISCI").
 *
 * Copied from yakogl driver/include/yakogl_drv/tisci_poll.h at 9975f36e754c; changes: ../../README.md.
 */
#ifndef HWLAYER_AM62P_TISCI_H_
#define HWLAYER_AM62P_TISCI_H_

#include <zephyr/device.h>
#include <stdint.h>
#include <stdbool.h>

int hwlayer_am62p_tisci_version(const struct device *dev, char desc[32], uint16_t *revision,
			 uint8_t *abi_major, uint8_t *abi_minor);
int hwlayer_am62p_tisci_device_on(const struct device *dev, uint32_t dev_id, bool exclusive);
/* power on unless another host already holds it on (no request in that case) */
int hwlayer_am62p_tisci_device_ensure_on(const struct device *dev, uint32_t dev_id);
int hwlayer_am62p_tisci_device_off(const struct device *dev, uint32_t dev_id);
int hwlayer_am62p_tisci_device_is_on(const struct device *dev, uint32_t dev_id, bool *on);
int hwlayer_am62p_tisci_clock_set_state(const struct device *dev, uint32_t dev_id, uint8_t clk_id,
				 bool on);
int hwlayer_am62p_tisci_clock_set_parent(const struct device *dev, uint32_t dev_id, uint8_t clk_id,
				  uint8_t parent_id);
int hwlayer_am62p_tisci_clock_set_freq(const struct device *dev, uint32_t dev_id, uint8_t clk_id,
				uint64_t min_hz, uint64_t target_hz, uint64_t max_hz);
int hwlayer_am62p_tisci_clock_get_freq(const struct device *dev, uint32_t dev_id, uint8_t clk_id,
				uint64_t *hz);

#endif
