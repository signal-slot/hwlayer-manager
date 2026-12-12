/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The stub two-plane driver of the readiness app (hw_stub.c): a struct
 * ce_twoplane_hw that touches no register. See hw_stub.c.
 */
#ifndef AM62P_R5F_READINESS_HW_STUB_H_
#define AM62P_R5F_READINESS_HW_STUB_H_

#include <stdbool.h>
#include <stdint.h>

#include "ce_twoplane.h"

/* The stub panel: what safety_buffer() reports. The buffers behind it are
 * stand-ins whose addresses only are used (nothing scans them).
 */
#define HW_STUB_WIDTH  800u
#define HW_STUB_HEIGHT 480u

struct hw_stub_regs {
	struct ce_twoplane_buf app;
	bool app_on;
	unsigned int safety; /* index into hw_stub_safety_mem */
};

struct hw_stub {
	struct hw_stub_regs shadow;
	struct hw_stub_regs active;
	/* Commits written and latched; the vsync interrupt reads both. */
	volatile uint32_t commits;
	volatile uint32_t latched;
	volatile uint32_t vsyncs;
	/* Calls that wrote the planes, and those made in an interrupt. */
	volatile uint32_t writes;
	volatile uint32_t isr_writes;
	/* PMCCNTR at the last set_app_buffer. */
	volatile uint32_t last_app_write_ccnt;
	/* k_cycle_get_32 (25 MHz) just after it. */
	volatile uint32_t last_app_write_tb;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
};

extern struct hw_stub hw_stub;
extern const struct ce_twoplane_hw hw_stub_ops;
/* Stand-in memory: two application and two safety buffers. */
extern uint32_t hw_stub_app_mem[2][16];
extern uint32_t hw_stub_safety_mem[2][16];

/* The frame start, from the vsync k_timer's interrupt (main.c). */
void hw_stub_vsync(void);

#endif /* AM62P_R5F_READINESS_HW_STUB_H_ */
