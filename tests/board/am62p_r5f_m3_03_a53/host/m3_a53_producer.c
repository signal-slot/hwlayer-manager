/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * HOST SIMULATION of the A53 producer of M3-03 (docs/m3-03-a53-producer-
 * design.md §3.2, §6 scene 9d and 10-free): a separate process that maps the
 * shared section file, draws the application buffers inside it and drives
 * the protocol of ../m3_shared.h. Started and killed by m3_a53_host (the
 * session tool's role). It claims nothing about caches, memory ordering or
 * timing; on the host the "section" is an ordinary file.
 *
 * Usage: m3_a53_producer SECTION_FILE SCRIPT NOTIFY_FD
 *
 * SCRIPT is one of:
 *   p0    HELLO, a frame in blue, then ACQUIRE and half the buffer in
 *         magenta: stops after GRANT, while drawing
 *   p1    HELLO, a frame in green, then a whole buffer in yellow and DONE:
 *         stops after DONE, before SUBMIT
 *   p2    HELLO, a frame in blue: stops after PRESENTED
 *   p3    HELLO, frames in green and yellow, three bad entries, BYE
 *   free  HELLO, FREE_FRAMES frames submitted at the producer's own times
 *         (without waiting for PRESENTED), BYE
 * At a stop point it writes "STOP <point>" to NOTIFY_FD and waits to be
 * killed. Its log goes to stdout, one line per command and event:
 * "PROD <us> <op> buf <buf> seq <seq> arg <arg>" (design §8).
 *
 * Pixels are written as aligned 32-bit words, two pixels each (design open
 * question 2: no unaligned store until the A53 mapping's type is known).
 */
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif

#include "m3_shared.h"

#include <fcntl.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

/* RGB565, the values of tests/board/am62p_r5f/src/scenes.h and
 * tests/board/am62p_r5f_m3_03/src/m3_03.h.
 */
enum {
	BLUE = 0x001F,
	GREEN = 0x07E0,
	YELLOW = 0xFFE0,
	MAGENTA = 0xF81F,
};

enum { FREE_FRAMES = 64, FREE_TICKS_MAX = 600, LIMIT_S = 20, PENDING_MAX = 8 };

static struct m3_shared *sh;
static uint8_t *base;
static struct m3_shared_ring cmdr, evtr;
static uint32_t seq, epoch, ticks, releases;
static uint32_t pending[PENDING_MAX];
static unsigned npending;
static int notify_fd;
static struct timespec t0;

struct evt {
	uint32_t op, buf, seq, arg;
};

static double since(const struct timespec *t)
{
	struct timespec now;

	clock_gettime(CLOCK_MONOTONIC, &now);
	return (double)(now.tv_sec - t->tv_sec) + (double)(now.tv_nsec - t->tv_nsec) / 1e9;
}

static const char *op_name(uint32_t op)
{
	switch (op) {
	case M3_CMD_HELLO:
		return "HELLO";
	case M3_CMD_ACQUIRE:
		return "ACQUIRE";
	case M3_CMD_DONE:
		return "DONE";
	case M3_CMD_SUBMIT:
		return "SUBMIT";
	case M3_CMD_BYE:
		return "BYE";
	case M3_EVT_GRANT:
		return "GRANT";
	case M3_EVT_REFUSE:
		return "REFUSE";
	case M3_EVT_PRESENTED:
		return "PRESENTED";
	case M3_EVT_DROPPED:
		return "DROPPED";
	case M3_EVT_RELEASED:
		return "RELEASED";
	case M3_EVT_RESET:
		return "RESET";
	case M3_EVT_LATCH_TIMEOUT:
		return "LATCH_TIMEOUT";
	default:
		return "BAD";
	}
}

static void say(uint32_t op, uint32_t buf, uint32_t s, uint32_t arg)
{
	printf("PROD %.0f %s buf %u seq %u arg %u\n", since(&t0) * 1e6, op_name(op), (unsigned)buf,
	       (unsigned)s, (unsigned)arg);
}

static void die(const char *why)
{
	printf("PROD error: %s\n", why);
	exit(3);
}

static void pause_a_little(void)
{
	const struct timespec p = {0, 20000};

	nanosleep(&p, NULL);
}

static void beat(void)
{
	sh->a53_beat.value = sh->a53_beat.value + 1u;
}

static void send_raw(uint32_t op, uint32_t buf, uint32_t s, uint32_t arg)
{
	struct timespec t;

	clock_gettime(CLOCK_MONOTONIC, &t);
	beat();
	while (!m3_shared_put(cmdr, op, buf, s, arg)) {
		if (since(&t) > LIMIT_S) {
			die("the command ring stays full");
		}
		pause_a_little();
	}
	say(op, buf, s, arg);
}

static uint32_t send(uint32_t op, uint32_t buf, uint32_t arg)
{
	send_raw(op, buf, ++seq, arg);
	return seq;
}

static void drop_pending(uint32_t s)
{
	for (unsigned i = 0; i < npending; i++) {
		if (pending[i] == s) {
			pending[i] = pending[--npending];
			return;
		}
	}
}

/* The next event; keeps count of releases and ends of submissions. */
static void next_event(struct evt *e)
{
	struct timespec t;

	clock_gettime(CLOCK_MONOTONIC, &t);
	while (!m3_shared_get(evtr, &e->op, &e->buf, &e->seq, &e->arg)) {
		if (since(&t) > LIMIT_S) {
			die("no event from the R5F");
		}
		pause_a_little();
	}
	say(e->op, e->buf, e->seq, e->arg);
	if (e->op == M3_EVT_RELEASED) {
		releases++;
	}
	if (e->op == M3_EVT_PRESENTED || e->op == M3_EVT_DROPPED || e->op == M3_EVT_REFUSE) {
		drop_pending(e->seq);
	}
}

static void hello(void)
{
	struct evt e;
	uint32_t s;

	/* Events left for a dead producer are not ours. */
	*evtr.tail = *evtr.head;
	s = send(M3_CMD_HELLO, M3_SHARED_BUF_NONE, epoch);
	do {
		next_event(&e);
	} while (!(e.op == M3_EVT_RESET && e.seq == s));
	epoch = e.arg;
}

/* ACQUIRE APP_1, then APP_2; when both are refused, waits for a RELEASED. */
static uint32_t acquire_any(void)
{
	struct evt e;

	for (;;) {
		uint32_t r0 = releases;

		for (uint32_t b = M3_SHARED_APP_1; b <= M3_SHARED_APP_2; b++) {
			uint32_t s = send(M3_CMD_ACQUIRE, b, 0);

			do {
				next_event(&e);
			} while (!((e.op == M3_EVT_GRANT || e.op == M3_EVT_REFUSE) && e.seq == s));
			if (e.op == M3_EVT_GRANT) {
				return b;
			}
		}
		while (releases == r0) {
			next_event(&e);
		}
	}
}

/* Rows [from, to) of buf in colour, as aligned 32-bit stores. */
static void draw(uint32_t buf, uint16_t colour, uint32_t from, uint32_t to)
{
	uint8_t *p = base + sh->hdr.app_off[buf - 1u];
	uint32_t words = sh->hdr.app_width / 2u, stride = sh->hdr.app_stride;
	uint32_t pair = (uint32_t)colour | (uint32_t)colour << 16;

	for (uint32_t y = from; y < to; y++) {
		volatile uint32_t *row = (volatile uint32_t *)(void *)(p + (size_t)y * stride);

		for (uint32_t x = 0; x < words; x++) {
			row[x] = pair;
		}
	}
}

static uint32_t submit(uint32_t buf)
{
	uint32_t s = send(M3_CMD_SUBMIT, buf, ticks);

	if (npending == PENDING_MAX) {
		die("too many submissions in flight");
	}
	pending[npending++] = s;
	return s;
}

static void wait_all_ended(void)
{
	struct evt e;

	while (npending > 0) {
		next_event(&e);
	}
}

/* ACQUIRE, draw it whole, DONE, SUBMIT and wait for its end. */
static void frame(uint16_t colour)
{
	uint32_t b = acquire_any();

	draw(b, colour, 0, sh->hdr.app_height);
	send(M3_CMD_DONE, b, colour);
	submit(b);
	wait_all_ended();
}

static void stop(const char *point)
{
	char line[64];
	int n = snprintf(line, sizeof(line), "STOP %s\n", point);
	struct timespec t;

	printf("PROD %.0f stop point %s: waiting to be killed\n", since(&t0) * 1e6, point);
	fflush(stdout);
	if (n <= 0 || write(notify_fd, line, (size_t)n) != n) {
		die("cannot tell the session tool");
	}
	clock_gettime(CLOCK_MONOTONIC, &t);
	while (since(&t) < LIMIT_S) {
		pause_a_little();
	}
	die("not killed");
}

static void bad_entries(void)
{
	uint32_t last = seq;

	send_raw(0x7Fu, M3_SHARED_BUF_NONE, last + 1u, 0);  /* unknown op */
	send_raw(M3_CMD_ACQUIRE, 9u, last + 2u, 0);         /* buf out of range */
	send_raw(M3_CMD_SUBMIT, M3_SHARED_APP_1, last, 0);  /* seq not increasing */
	seq = last + 2u;
}

static void run_free(void)
{
	uint32_t lcg = 12345u;

	for (unsigned i = 0; i < FREE_FRAMES; i++) {
		uint16_t colour = i % 2u ? GREEN : BLUE;
		uint32_t b = acquire_any();

		draw(b, colour, 0, sh->hdr.app_height);
		send(M3_CMD_DONE, b, colour);
		/* The producer's own time between frames, in ticks of its clock. */
		lcg = lcg * 1103515245u + 12345u;
		ticks += (lcg >> 16) % FREE_TICKS_MAX;
		beat();
		submit(b);
	}
	wait_all_ended();
}

static void map_section(const char *path)
{
	struct stat st;
	int fd = open(path, O_RDWR);
	struct timespec t;

	if (fd < 0 || fstat(fd, &st) != 0 || st.st_size < (off_t)sizeof(struct m3_shared)) {
		die("cannot open the section file");
	}
	base = mmap(NULL, (size_t)st.st_size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
	close(fd);
	if (base == MAP_FAILED) {
		die("cannot map the section file");
	}
	sh = (struct m3_shared *)(void *)base;
	clock_gettime(CLOCK_MONOTONIC, &t);
	while (sh->hdr.magic != M3_SHARED_MAGIC) {
		if (since(&t) > LIMIT_S) {
			die("no header");
		}
		pause_a_little();
	}
	M3_SHARED_BARRIER_CONSUME();
	uint32_t bytes = sh->hdr.app_height * sh->hdr.app_stride;

	if (sh->hdr.version != M3_SHARED_VERSION || sh->hdr.build_id != M3_SHARED_BUILD_ID ||
	    sh->hdr.size > (uint64_t)st.st_size ||
	    sh->hdr.cmd_off != offsetof(struct m3_shared, cmd) ||
	    sh->hdr.cmd_entries != M3_SHARED_CMD_ENTRIES ||
	    sh->hdr.evt_off != offsetof(struct m3_shared, evt) ||
	    sh->hdr.evt_entries != M3_SHARED_EVT_ENTRIES || sh->hdr.app_width % 2u != 0 ||
	    sh->hdr.app_stride < sh->hdr.app_width * 2u ||
	    sh->hdr.app_off[0] > sh->hdr.size - bytes || sh->hdr.app_off[1] > sh->hdr.size - bytes) {
		die("the header does not match this producer's layout");
	}
	cmdr = m3_shared_cmd_ring(sh);
	evtr = m3_shared_evt_ring(sh);
	epoch = 0;
}

int main(int argc, char **argv)
{
	const char *script;

	if (argc != 4) {
		fprintf(stderr, "usage: %s SECTION_FILE SCRIPT NOTIFY_FD\n", argv[0]);
		return 2;
	}
	setvbuf(stdout, NULL, _IOLBF, 0);
	clock_gettime(CLOCK_MONOTONIC, &t0);
	script = argv[2];
	notify_fd = atoi(argv[3]);
	map_section(argv[1]);
	printf("PROD %.0f start: script %s, section epoch %u\n", since(&t0) * 1e6, script,
	       (unsigned)sh->hdr.epoch);
	hello();
	if (strcmp(script, "p0") == 0) {
		frame(BLUE);
		uint32_t b = acquire_any();

		draw(b, MAGENTA, 0, sh->hdr.app_height / 2u);
		stop("grant");
	} else if (strcmp(script, "p1") == 0) {
		frame(GREEN);
		uint32_t b = acquire_any();

		draw(b, YELLOW, 0, sh->hdr.app_height);
		send(M3_CMD_DONE, b, YELLOW);
		stop("done");
	} else if (strcmp(script, "p2") == 0) {
		frame(BLUE);
		stop("presented");
	} else if (strcmp(script, "p3") == 0) {
		frame(GREEN);
		frame(YELLOW);
		bad_entries();
	} else if (strcmp(script, "free") == 0) {
		run_free();
	} else {
		die("unknown script");
	}
	send(M3_CMD_BYE, M3_SHARED_BUF_NONE, 0);
	printf("PROD %.0f end: epoch %u\n", since(&t0) * 1e6, (unsigned)epoch);
	return 0;
}
