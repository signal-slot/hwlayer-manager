/*
 * The readiness scenario: the two-plane backend (backends/twoplane) behind a
 * fake two-plane driver, with its readiness hooks. See twoplane_ready.c.
 */
#ifndef TWOPLANE_READY_H_
#define TWOPLANE_READY_H_

#include <stdbool.h>

/* Runs the cases ready, failed and timeout in this order. Prints one
 * "ce: readiness ..." line per step and "FAIL <line> <condition>" on the
 * first check that fails. Returns whether every check passed.
 */
bool twoplane_ready_run(void);

#endif /* TWOPLANE_READY_H_ */
