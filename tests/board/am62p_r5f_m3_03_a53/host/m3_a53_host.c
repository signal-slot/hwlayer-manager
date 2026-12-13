/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * HOST SIMULATION of the R5F side of M3-03 with the producer on the A53
 * (../m3_a53_r5f.c) behind the fake driver and panel of
 * tests/board/am62p_r5f/host/fake_panel.c, with a fake clock. Nothing here
 * touches an AM62P, a DSS, an R5F or an A53, and nothing here says anything
 * about caches, memory ordering or timing.
 *
 * Usage: m3_a53_host WORK_DIR PRODUCER
 *
 * The shared section is a file, WORK_DIR/m3_shared.bin, mapped MAP_SHARED
 * here and in each producer process (host/m3_a53_producer.c, the program
 * PRODUCER), which this program starts with fork and exec and kills with
 * SIGKILL in the role of the session tool. The application buffers lie in
 * that file; this side never writes them, so every application pixel the
 * fake panel judges was drawn by a producer.
 *
 * fake_panel.c is included, not copied, as in
 * tests/board/am62p_r5f_m3_03/host/m3_03_host.c; its main() and scene table
 * are compiled in but not called. The fake clock and the whole-panel judge
 * below follow m3_03_host.c (written again here, because that file has its
 * own main()):
 *   - a frame start every FRAME_US, every write to the driver takes WRITE_US;
 *   - every hold compares every pixel with the expected view;
 *   - a cache clean must cover one whole safety buffer (the R5F has no
 *     application buffer to clean: it draws none);
 *   - while the R5F waits for the producer the fake clock stands still; in
 *     10-free it follows the producer's own clock (TICK_US per tick of the
 *     SUBMIT's arg), the one place where the producer sets the pace.
 *
 * Exit status 0: RESULT PASS, every hold as expected, every clean a whole
 * safety buffer, no producer left behind.
 */
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif

#define main am62p_r5f_fake_panel_main
#include "fake_panel.c"
#undef main

#include "m3_a53.h"

#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

enum { FRAME_US = 16000, WRITE_US = 50, TICK_US = 37 };
/* Wall-clock limits of the host run, seconds: a producer that never answers. */
enum { SPIN_LIMIT_S = 20, STOP_LIMIT_S = 20 };

static uint64_t m3h_now, m3h_next_frame = FRAME_US;
static unsigned m3h_holds, m3h_panel_failures, m3h_bad_flushes, m3h_flushes;
static uint16_t *m3h_app[2];

/* Time passes; every frame start on the way latches and runs the interrupt. */
static void m3h_advance(uint64_t us)
{
	uint64_t to = m3h_now + us;

	while (m3h_next_frame <= to) {
		m3h_now = m3h_next_frame;
		m3h_next_frame += FRAME_US;
		frame_start();
	}
	m3h_now = to;
}

/* ---- The fake driver's writes, timed ---- */

static int m3h_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	int rc = hw.set_app_buffer(dev, buf);

	m3h_advance(WRITE_US);
	return rc;
}

static int m3h_enable_app_plane(const void *dev, bool on)
{
	int rc = hw.enable_app_plane(dev, on);

	m3h_advance(WRITE_US);
	return rc;
}

static int m3h_safety_flip(const void *dev)
{
	int rc = hw.safety_flip(dev);

	m3h_advance(WRITE_US);
	return rc;
}

/* ---- struct m3_env ---- */

static void m3h_wait_wake(uint32_t ms)
{
	(void)ms;
	m3h_advance(m3h_next_frame - m3h_now);
}

static uint64_t m3h_now_us(void)
{
	return m3h_now;
}

static void m3h_delay_us(uint32_t us)
{
	m3h_advance(us);
}

static int m3h_flush(void *p, size_t len)
{
	bool safety = (p == safety_mem[0] || p == safety_mem[1]) && len == sizeof(safety_mem[0]);

	m3h_flushes++;
	if (!safety) {
		m3h_bad_flushes++;
		printf("FLUSH: %u bytes, not one whole safety buffer\n", (unsigned)len);
	}
	return 0;
}

enum { M3H_RED = 0x10000, M3H_BLACK = 0x20000, M3H_OTHER = 0x30000 };

static uint32_t m3h_seen(uint32_t x, uint32_t y)
{
	uint32_t s = safety_mem[active.safety][y * WIDTH + x];

	if (s == SCENES_SAFETY_RED) {
		return M3H_RED;
	}
	if (s != SCENES_CLEAR) {
		return M3H_OTHER;
	}
	if (!active.app_on) {
		return M3H_BLACK;
	}
	const volatile uint16_t *a = (const volatile uint16_t *)active.app.pa;

	return a[y * (active.app.stride_bytes / 2) + x];
}

static uint32_t m3h_expected(const struct m3_view *v, uint32_t x, uint32_t y)
{
	struct scenes_rect r = scenes_rect(WIDTH, HEIGHT, v->safety_side);

	if (x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height) {
		return M3H_RED;
	}
	return v->app_on ? v->app_colour : M3H_BLACK;
}

static void m3h_hold(uint32_t ms, unsigned scene, const struct m3_view *v)
{
	unsigned wrong = 0;
	uint32_t fx = 0, fy = 0, fseen = 0, fwant = 0;

	m3h_advance((uint64_t)ms * 1000u);
	m3h_holds++;
	for (uint32_t y = 0; y < HEIGHT; y++) {
		for (uint32_t x = 0; x < WIDTH; x++) {
			uint32_t seen = m3h_seen(x, y), want = m3h_expected(v, x, y);

			if (seen != want && wrong++ == 0) {
				fx = x;
				fy = y;
				fseen = seen;
				fwant = want;
			}
		}
	}
	if (wrong != 0) {
		m3h_panel_failures++;
		printf("PANEL %u %s: %u pixels wrong, first at %u,%u: %x, expected %x\n", scene,
		       v->name, wrong, fx, fy, fseen, fwant);
	} else {
		printf("PANEL %u %s: every pixel as expected\n", scene, v->name);
	}
}

/* ---- struct m3a_hooks: the producer process and the session tool ---- */

static const char *m3h_producer, *m3h_file;
static pid_t m3h_child = -1;
static int m3h_notify = -1;
static struct timespec m3h_spin_start;
static uint32_t m3h_ticks;

static double m3h_seconds_since(const struct timespec *t)
{
	struct timespec now;

	clock_gettime(CLOCK_MONOTONIC, &now);
	return (double)(now.tv_sec - t->tv_sec) + (double)(now.tv_nsec - t->tv_nsec) / 1e9;
}

static bool m3h_spin(uint32_t n)
{
	const struct timespec pause = {0, 20000};

	if (n == 0) {
		clock_gettime(CLOCK_MONOTONIC, &m3h_spin_start);
	}
	nanosleep(&pause, NULL);
	return m3h_seconds_since(&m3h_spin_start) < SPIN_LIMIT_S;
}

static void m3h_follow(uint32_t ticks)
{
	uint32_t delta = ticks - m3h_ticks;

	m3h_ticks = ticks;
	m3h_advance((uint64_t)delta * TICK_US);
}

static bool m3h_producer_start(const char *script)
{
	int fds[2];
	char fd[16];
	pid_t pid;

	if (m3h_child > 0 || pipe(fds) != 0) {
		return false;
	}
	snprintf(fd, sizeof(fd), "%d", fds[1]);
	fflush(stdout);
	pid = fork();
	if (pid == 0) {
		close(fds[0]);
		execl(m3h_producer, m3h_producer, m3h_file, script, fd, (char *)NULL);
		_exit(127);
	}
	close(fds[1]);
	if (pid < 0) {
		close(fds[0]);
		return false;
	}
	m3h_child = pid;
	m3h_notify = fds[0];
	return true;
}

static void m3h_forget_child(void)
{
	if (m3h_notify >= 0) {
		close(m3h_notify);
	}
	m3h_notify = -1;
	m3h_child = -1;
}

/* Reads the producer's "STOP <point>" line, then SIGKILL. */
static bool m3h_producer_kill(const char *point)
{
	char line[64];
	size_t len = 0;
	struct timespec t0;
	int status = 0;
	bool said = false;

	if (m3h_child <= 0) {
		return false;
	}
	clock_gettime(CLOCK_MONOTONIC, &t0);
	while (len + 1 < sizeof(line) && m3h_seconds_since(&t0) < STOP_LIMIT_S) {
		struct pollfd p = {m3h_notify, POLLIN, 0};
		char ch;

		if (poll(&p, 1, 100) <= 0) {
			continue;
		}
		if (read(m3h_notify, &ch, 1) != 1) {
			break;
		}
		if (ch == '\n') {
			line[len] = '\0';
			said = strncmp(line, "STOP ", 5) == 0 && strcmp(line + 5, point) == 0;
			break;
		}
		line[len++] = ch;
	}
	kill(m3h_child, SIGKILL);
	while (waitpid(m3h_child, &status, 0) < 0 && errno == EINTR) {
	}
	m3h_forget_child();
	if (!said) {
		printf("SESSION: the producer did not say STOP %s\n", point);
	}
	return said && WIFSIGNALED(status) && WTERMSIG(status) == SIGKILL;
}

static bool m3h_producer_end(void)
{
	int status = 0;
	pid_t r;

	if (m3h_child <= 0) {
		return false;
	}
	while ((r = waitpid(m3h_child, &status, 0)) < 0 && errno == EINTR) {
	}
	m3h_forget_child();
	return r > 0 && WIFEXITED(status) && WEXITSTATUS(status) == 0;
}

int main(int argc, char **argv)
{
	static struct ce_twoplane_hw timed;
	static char path[4096];
	const uint32_t stride = WIDTH * 2u;
	const uint32_t size = M3_SHARED_SIZE(HEIGHT, stride);
	int fd;
	void *map;

	if (argc != 3) {
		fprintf(stderr, "usage: %s WORK_DIR PRODUCER\n", argv[0]);
		return 2;
	}
	setvbuf(stdout, NULL, _IOLBF, 0);
	m3h_producer = argv[2];
	snprintf(path, sizeof(path), "%s/m3_shared.bin", argv[1]);
	m3h_file = path;
	fd = open(path, O_RDWR | O_CREAT | O_TRUNC, 0600);
	if (fd < 0 || ftruncate(fd, (off_t)size) != 0) {
		fprintf(stderr, "cannot create %s\n", path);
		return 2;
	}
	map = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
	close(fd);
	if (map == MAP_FAILED) {
		fprintf(stderr, "cannot map %s\n", path);
		return 2;
	}
	m3h_app[0] = (uint16_t *)((uint8_t *)map + M3_SHARED_APP_OFF0);
	m3h_app[1] = (uint16_t *)((uint8_t *)map + M3_SHARED_APP_OFF0 +
				  M3_SHARED_ALIGN_UP(HEIGHT * stride, M3_SHARED_APP_ALIGN));

	/* What the driver's front buffer held before the test: not red, not clear. */
	for (size_t i = 0; i < WIDTH * HEIGHT; i++) {
		safety_mem[0][i] = 0xFF123456u;
	}
	timed = hw;
	timed.set_app_buffer = m3h_set_app_buffer;
	timed.enable_app_plane = m3h_enable_app_plane;
	timed.safety_flip = m3h_safety_flip;

	const struct m3_env env = {
		.hw = &timed,
		.dev = &dev_token,
		.irq_lock = port_irq_lock,
		.irq_unlock = port_irq_unlock,
		.wake = port_wake,
		.wake_arg = NULL,
		.device_ready = port_device_ready,
		.wait_wake = m3h_wait_wake,
		.now_us = m3h_now_us,
		.delay_us = m3h_delay_us,
		.hold = m3h_hold,
		.flush = m3h_flush,
		.log = env_log,
		.app_mem = {m3h_app[0], m3h_app[1]},
		.app_size = (size_t)HEIGHT * stride,
		.hold_ms = 100,
		.host_fake = true,
	};
	const struct m3a_hooks hooks = {
		.shared = map,
		.size = size,
		.spin = m3h_spin,
		.follow = m3h_follow,
		.producer_start = m3h_producer_start,
		.producer_kill = m3h_producer_kill,
		.producer_end = m3h_producer_end,
	};
	bool pass = m3a_run(&env, &hooks);
	bool orphan = m3h_child > 0;

	if (orphan) {
		kill(m3h_child, SIGKILL);
		waitpid(m3h_child, NULL, 0);
	}
	munmap(map, size);
	unlink(path);
	printf("HOST: holds %u (panel wrong %u), cache cleans %u (not a whole safety buffer %u), "
	       "wakes %u, lock depth %u, producer left running %s\n",
	       m3h_holds, m3h_panel_failures, m3h_flushes, m3h_bad_flushes, wakes, lock_depth,
	       orphan ? "yes" : "no");
	return pass && m3h_holds > 0 && m3h_panel_failures == 0 && m3h_bad_flushes == 0 &&
			       m3h_flushes > 0 && wakes > 0 && lock_depth == 0 && !orphan
		       ? 0
		       : 1;
}
