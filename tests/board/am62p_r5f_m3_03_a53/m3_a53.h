/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The R5F side of M3-03 with the producer on the A53 (m3_a53_r5f.c): scene
 * 9d (the producer killed at three points and restarted) and scene 10-free
 * (the producer submits at its own times), driven through the rings of
 * m3_shared.h (docs/m3-03-a53-producer-design.md §3.2, §6, §10 step 1).
 *
 * HOST SIMULATION: only the host program in host/ runs it. It shows the
 * protocol and the scene logic and claims nothing about caches, memory
 * ordering or timing.
 *
 * Like m3_03_scenes.c, which it includes, it uses no operating system and no
 * C library beyond <stdbool.h>, <stddef.h> and <stdint.h>: the system comes
 * through struct m3_env (m3_03.h) and struct m3a_hooks below.
 */
#ifndef M3_A53_H_
#define M3_A53_H_

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "m3_03.h"
#include "m3_shared.h"

struct m3a_hooks {
	/* The section. env->app_mem[0] and [1] must lie inside it, 4 KiB
	 * aligned; m3a_run writes the header from them.
	 */
	struct m3_shared *shared;
	uint32_t size;
	/* The other side is working: waits a little without the R5F's clock
	 * moving. n counts the empty polls in a row (0 on the first). Returns
	 * false when the wait has gone on too long (a dead or stuck producer).
	 */
	bool (*spin)(uint32_t n);
	/* The producer's own clock reached ticks (the arg of a SUBMIT): on the
	 * host, the fake clock follows it; may be NULL.
	 */
	void (*follow)(uint32_t ticks);
	/* The session tool's part (on the board: the host tool over ssh). Starts a
	 * producer process with the named script; kills it with SIGKILL once it
	 * says it reached stop_point; waits for it to exit by itself after BYE.
	 * Each returns false on any error.
	 */
	bool (*producer_start)(const char *script);
	bool (*producer_kill)(const char *stop_point);
	bool (*producer_end)(void);
};

/* Runs scenes a53-9d and a53-10-free once, prints SCENE lines and one RESULT
 * line, and returns true for RESULT PASS.
 */
bool m3a_run(const struct m3_env *env, const struct m3a_hooks *hooks);

#endif /* M3_A53_H_ */
