/* SPDX-License-Identifier: Apache-2.0 */
/*
 * HOST ONLY: the R5F side of the ring variant's ring phase (src/ring_probe.c,
 * the same source the image runs) on a Linux host, over a shared memory file
 * in place of .m3_shared. The A53 producer
 * (../../am62p_r5f_m3_03_a53/producer/m3_a53_ring_producer.c, built with cc)
 * maps the same file with --mem FILE and address 0. Run by
 * backends/twoplane/tests/m3_03_a53_producer.rs.
 *
 *   ring_host FILE [--samples N] [--hello-ms MS]
 *
 * The cycle counter is CLOCK_MONOTONIC in nanoseconds (1000000 per ms) and
 * the vsync is every 16 ms of that clock. Two host processes share one
 * coherent memory, so nothing here says anything about caches, barriers or
 * the latency between the A53 and the R5F (design open questions 3, 4, 6):
 * every LAT figure it prints is a host figure. It touches no display
 * register and is not a board, display or M3 result.
 *
 * It writes FILE.tmp, sizes it, then renames it to FILE, so that a producer
 * never maps a short file.
 */
#define _POSIX_C_SOURCE 200809L

#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>

#include "ring_probe.h"

#define FRAME_NS 16000000u

static uint64_t t_start;

static uint64_t now_ns(void)
{
	struct timespec t;

	clock_gettime(CLOCK_MONOTONIC, &t);
	return (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}

static uint32_t hook_cycles(void)
{
	return (uint32_t)now_ns();
}

static uint32_t hook_vsyncs(void)
{
	return (uint32_t)((now_ns() - t_start) / FRAME_NS);
}

static uint32_t hook_ms(void)
{
	return (uint32_t)((now_ns() - t_start) / 1000000u);
}

static void hook_log(const char *fmt, ...)
{
	va_list ap;

	va_start(ap, fmt);
	vprintf(fmt, ap);
	va_end(ap);
	fflush(stdout);
}

int main(int argc, char **argv)
{
	uint32_t samples = M3_RP_SAMPLES, hello_ms = 20000u;
	struct rp_result res;
	char tmp[4096];
	const char *path = NULL;
	void *map;
	int fd, pass;

	for (int k = 1; k < argc; k++) {
		if (strcmp(argv[k], "--samples") == 0 && k + 1 < argc) {
			samples = (uint32_t)strtoul(argv[++k], NULL, 0);
		} else if (strcmp(argv[k], "--hello-ms") == 0 && k + 1 < argc) {
			hello_ms = (uint32_t)strtoul(argv[++k], NULL, 0);
		} else if (argv[k][0] != '-' && path == NULL) {
			path = argv[k];
		} else {
			fprintf(stderr, "usage: ring_host FILE [--samples N] [--hello-ms MS]\n");
			return 2;
		}
	}
	if (path == NULL || strlen(path) + 5u > sizeof(tmp)) {
		fprintf(stderr, "usage: ring_host FILE [--samples N] [--hello-ms MS]\n");
		return 2;
	}
	snprintf(tmp, sizeof(tmp), "%s.tmp", path);
	fd = open(tmp, O_RDWR | O_CREAT | O_TRUNC, 0600);
	if (fd < 0 || ftruncate(fd, (off_t)M3_RP_SIZE) != 0) {
		fprintf(stderr, "ring_host: %s: %s\n", tmp, strerror(errno));
		return 1;
	}
	map = mmap(NULL, M3_RP_SIZE, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
	if (map == MAP_FAILED) {
		fprintf(stderr, "ring_host: mmap: %s\n", strerror(errno));
		return 1;
	}
	t_start = now_ns();
	printf("m3-03 link probe, ring variant, HOST ONLY: shared memory file, fake vsync every 16 ms; "
	       "not a board, display or M3 result\n");
	rp_section_init((volatile struct m3_shared *)map);
	printf("SHARED off=0x0 size=%u attr=host-file\n", (unsigned)M3_RP_SIZE);
	fflush(stdout);
	if (rename(tmp, path) != 0) {
		fprintf(stderr, "ring_host: rename: %s\n", strerror(errno));
		return 1;
	}

	const struct rp_hooks hooks = {
		.cycles = hook_cycles,
		.vsyncs = hook_vsyncs,
		.ms = hook_ms,
		.log = hook_log,
		.cycles_per_ms = 1000000u,
		.hello_timeout_ms = hello_ms,
		.msg_timeout_ms = 5000u,
		.samples = samples,
	};

	rp_run(&hooks, (volatile struct m3_shared *)map, &res);
	pass = res.hello && res.bye && res.lat[0] == samples && res.lat[1] == samples &&
	       res.lat[2] == samples && res.lat[3] == samples && res.pixels_ok == 2u &&
	       res.pixels_bad == 0u && res.badcmds == 0u;
	printf("RESULT %s (host ring phase only, not a board result)\n", pass ? "PASS" : "FAIL");
	munmap(map, M3_RP_SIZE);
	close(fd);
	return pass ? 0 : 1;
}
