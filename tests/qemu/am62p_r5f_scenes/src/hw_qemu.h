/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The QEMU hardware binding of the scene sequence: a fake two-plane display
 * driver and a fake panel, in RAM. It stands where hw_am62p.c and the DSS
 * driver stand in the board test (tests/board/am62p_r5f). There is no
 * display hardware behind it: the vsync is a k_timer.
 */
#ifndef HW_QEMU_H_
#define HW_QEMU_H_

#include <stdbool.h>

#include "ce_twoplane.h"

/* The fake panel's size, the same as the host fake (host/fake_panel.c). */
#define HW_QEMU_WIDTH  96
#define HW_QEMU_HEIGHT 48
/* The period of the simulated vsync, in emulated time: two ticks of the
 * board's system clock (qemu_cortex_r5 sets 100 ticks a second). It is not
 * the refresh period of any panel.
 */
#define HW_QEMU_VSYNC_MS 20

/* The fake driver, as the two-plane backend takes it. */
extern const struct ce_twoplane_hw hw_qemu;

/* The device pointer to give the backend; hw_qemu_ready() accepts only it. */
const void *hw_qemu_dev(void);
bool hw_qemu_ready(const void *dev);

/* Fills the front safety buffer with what a driver may have left there
 * (not red, not clear) and starts the vsync timer.
 */
void hw_qemu_start(void);

/* Looks at the fake panel at three points (a corner, the middle of the left
 * rectangle, the middle of the right one), prints one PANEL line and
 * returns whether the scene (1 to 8) looks as its photograph should.
 */
bool hw_qemu_panel_check(unsigned scene);

/* How many simulated vsyncs ran, and how many of them latched a commit. */
unsigned hw_qemu_vsyncs(void);
unsigned hw_qemu_latches(void);

#endif /* HW_QEMU_H_ */
