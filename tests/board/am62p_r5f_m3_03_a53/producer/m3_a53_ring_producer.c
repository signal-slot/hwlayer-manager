/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The A53 producer of the link probe's ring phase (README.md here; protocol
 * in ../m3_ring_probe.h, layout in ../m3_shared.h). On the board it is a
 * static aarch64 Linux program, built with scripts/am62p-aarch64-cc.sh,
 * copied to /tmp and run as root over ssh while the ring variant of
 * tests/board/am62p_r5f_m3_03_link runs on the MCU R5F. On the host the same
 * source is built with cc and run by
 * backends/twoplane/tests/m3_03_a53_producer.rs against the host R5F side
 * (tests/board/am62p_r5f_m3_03_link/host/ring_host.c) over a file.
 *
 *   m3_a53_ring_producer ADDR [--mem PATH] [--samples N] [--seed X]
 *                        [--wait-ms MS] [--timeout-ms MS]
 *
 * ADDR is the physical address of .m3_shared (the addr field of
 * scripts/am62p-m3-shared-addr.py), page aligned; it is the offset of the
 * mapping in PATH (default /dev/mem, opened O_RDWR | O_SYNC).
 *
 * It uses no DRM and opens nothing but PATH; it writes only to stdout and
 * stderr, and into the mapping. Every access to the mapping is an aligned
 * 32-bit load or store through a volatile pointer: the /dev/mem mapping of
 * the carve-out is Device memory (docs/am62p-r5f-a53-producer-run-report-
 * 2026-12-13.md, open question 2), where an unaligned access faults. No
 * memcpy or memset touches it.
 *
 * The probe touches no display register. Nothing it prints is a display
 * result or an M3 pass.
 */
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>

/* Barriers (docs/am62p-a53-barrier-source.md, "Recommendation"):
 * a53_wmb() = DSB ST after pixels and entries and again after head,
 * a53_rmb() = DMB LD after reading the R5F's head. The ring helpers of
 * m3_shared.h use PUBLISH both before a writer's head store and before a
 * reader's tail store; the second orders the entry loads before the tail
 * store, which DSB ST alone does not, so PUBLISH is DMB LD then DSB ST.
 * On any other target (the host test) they fall back to C11 fences: no
 * claim about the A53.
 */
#if defined(__aarch64__)
static inline void a53_wmb(void)
{
	__asm__ volatile("dsb st" ::: "memory");
}
static inline void a53_rmb(void)
{
	__asm__ volatile("dmb ld" ::: "memory");
}
#define M3_SHARED_BARRIER_PUBLISH() __asm__ volatile("dmb ld\n\tdsb st" ::: "memory")
#define M3_SHARED_BARRIER_CONSUME() a53_rmb()
#define BARRIERS                    "aarch64 dsb-st/dmb-ld"
#else
#include <stdatomic.h>
static inline void a53_wmb(void)
{
	atomic_thread_fence(memory_order_seq_cst);
}
#define BARRIERS "host c11 fences"
#endif

#include "m3_ring_probe.h"
#include "m3_shared.h"

#define MAX_RECS 8192u

struct rec {
	uint64_t ns;
	const char *op;
	uint32_t buf, seq, sum;
	int has_sum;
};

static struct rec recs[MAX_RECS];
static uint32_t nrecs, dropped_recs;
static uint64_t t_start;
static volatile struct m3_shared *s;
static uint32_t seq, beat, sent, recv;
static int failed;
static uint32_t timeout_ms = 5000u;
static uint64_t last_beat_ns;

static uint64_t now_ns(void)
{
	struct timespec t;

	clock_gettime(CLOCK_MONOTONIC, &t);
	return (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}

static void record(const char *op, uint32_t buf, uint32_t sq, int has_sum, uint32_t sum)
{
	if (nrecs == MAX_RECS) {
		dropped_recs++;
		return;
	}
	recs[nrecs++] = (struct rec){now_ns(), op, buf, sq, sum, has_sum};
}

static void fail(const char *msg)
{
	failed = 1;
	fprintf(stderr, "m3_a53_ring_producer: %s\n", msg);
}

static void bump_beat(void)
{
	beat++;
	s->a53_beat.value = beat;
	last_beat_ns = now_ns();
}

static const char *cmd_name(uint32_t op)
{
	switch (op) {
	case M3_CMD_HELLO:
		return "hello";
	case M3_CMD_ACQUIRE:
		return "acquire";
	case M3_CMD_DONE:
		return "done";
	case M3_CMD_BYE:
		return "bye";
	case M3_CMD_PING:
		return "ping";
	case M3_CMD_PONG:
		return "pong";
	default:
		return "cmd";
	}
}

/* One command: beat, entry, DSB ST, head, DSB ST. Returns its seq, 0 if the
 * ring stayed full.
 */
static uint32_t send(uint32_t op, uint32_t buf, uint32_t arg)
{
	const struct m3_shared_ring r = m3_shared_cmd_ring(s);
	const uint64_t t0 = now_ns();
	const uint32_t sq = seq + 1u;

	bump_beat();
	while (!m3_shared_put(r, op, buf, sq, arg)) {
		if (now_ns() - t0 > (uint64_t)timeout_ms * 1000000u) {
			fail("command ring full");
			return 0;
		}
	}
	a53_wmb();
	seq = sq;
	sent++;
	record(cmd_name(op), buf, sq, 0, 0);
	return sq;
}

struct evt {
	uint32_t op, buf, seq, arg;
};

/* The next event; 0 on timeout. Beats every 10 ms while it waits. */
static int wait_evt(struct evt *e)
{
	const struct m3_shared_ring r = m3_shared_evt_ring(s);
	const uint64_t t0 = now_ns();

	for (uint32_t iter = 0;; iter++) {
		if (m3_shared_get(r, &e->op, &e->buf, &e->seq, &e->arg)) {
			recv++;
			record("evt", e->buf, e->seq, 0, 0);
			return 1;
		}
		if ((iter & 255u) == 255u) {
			uint64_t t = now_ns();

			if (t - last_beat_ns > 10000000u) {
				bump_beat();
			}
			if (t - t0 > (uint64_t)timeout_ms * 1000000u) {
				return 0;
			}
		}
	}
}

/* Waits for the event op answering seq (any seq if want_seq is 0); other
 * events are reported and make the run FAIL.
 */
static int expect(uint32_t op, uint32_t want_seq, struct evt *e, const char *what)
{
	for (;;) {
		if (!wait_evt(e)) {
			char msg[96];

			snprintf(msg, sizeof(msg), "timeout waiting for %s", what);
			fail(msg);
			return 0;
		}
		if (e->op == op && (want_seq == 0u || e->seq == want_seq)) {
			return 1;
		}
		fprintf(stderr, "m3_a53_ring_producer: unexpected event op 0x%x buf %u seq %u while waiting for %s\n",
			(unsigned)e->op, (unsigned)e->buf, (unsigned)e->seq, what);
		failed = 1;
	}
}

static int cmp_u64(const void *a, const void *b)
{
	uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;

	return x < y ? -1 : x > y;
}

static void print_stats(const char *what, const char *mode, uint64_t *v, uint32_t n)
{
	if (n == 0u) {
		printf("A53 %s mode=%s n=0\n", what, mode);
		return;
	}
	for (uint32_t k = 0; k < n; k++) {
		printf("A53 %s mode=%s i=%u ns=%" PRIu64 "\n", what, mode, (unsigned)(k + 1u), v[k]);
	}
	qsort(v, n, sizeof(v[0]), cmp_u64);
	printf("A53 %s mode=%s n=%u min_ns=%" PRIu64 " median_ns=%" PRIu64 " max_ns=%" PRIu64 "\n",
	       what, mode, (unsigned)n, v[0], v[n / 2u], v[n - 1u]);
}

/* Header checks against this build's layout. */
static int header_ok(void)
{
	const uint32_t app = M3_SHARED_ALIGN_UP(M3_RP_APP_BYTES, M3_SHARED_APP_ALIGN);
	const struct {
		const char *name;
		uint32_t got, want;
	} f[] = {
		{"version", s->hdr.version, M3_SHARED_VERSION},
		{"build_id", s->hdr.build_id, M3_SHARED_BUILD_ID},
		{"size", s->hdr.size, M3_RP_SIZE},
		{"cmd_off", s->hdr.cmd_off, M3_SHARED_CMD_OFF},
		{"cmd_entries", s->hdr.cmd_entries, M3_SHARED_CMD_ENTRIES},
		{"evt_off", s->hdr.evt_off, M3_SHARED_EVT_OFF},
		{"evt_entries", s->hdr.evt_entries, M3_SHARED_EVT_ENTRIES},
		{"app_off[0]", s->hdr.app_off[0], M3_SHARED_APP_OFF0},
		{"app_off[1]", s->hdr.app_off[1], M3_SHARED_APP_OFF0 + app},
		{"app_width", s->hdr.app_width, M3_RP_APP_WIDTH},
		{"app_height", s->hdr.app_height, M3_RP_APP_HEIGHT},
		{"app_stride", s->hdr.app_stride, M3_RP_APP_STRIDE},
		{"app_format", s->hdr.app_format, M3_RP_FORMAT_RGB565},
	};
	int ok = 1;

	for (size_t k = 0; k < sizeof(f) / sizeof(f[0]); k++) {
		if (f[k].got != f[k].want) {
			fprintf(stderr, "m3_a53_ring_producer: header %s 0x%x, expected 0x%x\n", f[k].name,
				(unsigned)f[k].got, (unsigned)f[k].want);
			ok = 0;
		}
	}
	return ok;
}

/* Waits for magic and for r5f_vsyncs to go up twice with magic still in
 * place, so that a header left in memory by an earlier run is not taken
 * for a live R5F.
 */
static int wait_live(uint32_t wait_ms)
{
	const uint64_t t0 = now_ns();
	uint32_t ups = 0, v = 0;
	int have = 0;

	for (;;) {
		if (s->hdr.magic == M3_SHARED_MAGIC) {
			uint32_t now = s->r5f_vsyncs.value;

			if (!have) {
				v = now;
				have = 1;
			} else if (now == v + 1u || (now > v && now - v < 4u)) {
				ups++;
				v = now;
			} else if (now != v) {
				ups = 0;
				v = now;
			}
			if (ups >= 2u && s->hdr.magic == M3_SHARED_MAGIC) {
				return 1;
			}
		} else {
			have = 0;
			ups = 0;
		}
		if (now_ns() - t0 > (uint64_t)wait_ms * 1000000u) {
			fprintf(stderr, "m3_a53_ring_producer: no live R5F in %u ms (magic 0x%08x, vsyncs %u)\n",
				(unsigned)wait_ms, (unsigned)s->hdr.magic, (unsigned)s->r5f_vsyncs.value);
			return 0;
		}
		nanosleep(&(struct timespec){0, 1000000}, NULL);
	}
}

static int usage(void)
{
	fprintf(stderr, "usage: m3_a53_ring_producer ADDR [--mem PATH] [--samples N] [--seed X] "
			"[--wait-ms MS] [--timeout-ms MS]\n");
	return 2;
}

static int number(const char *t, unsigned long long *out)
{
	char *end;

	errno = 0;
	*out = strtoull(t, &end, 0);
	return errno == 0 && end != t && *end == '\0';
}

int main(int argc, char **argv)
{
	const char *mem = "/dev/mem";
	unsigned long long addr = 0, v;
	int have_addr = 0;
	uint32_t samples = M3_RP_SAMPLES, seed = 0x20261213u, wait_ms = 30000u;
	static uint64_t rtt[2][M3_RP_SAMPLES_MAX + 1u], turn[2][M3_RP_SAMPLES_MAX];
	uint32_t nrtt[2] = {0, 0}, nturn[2] = {0, 0};
	struct evt e;
	long page;
	int fd;
	void *map;

	for (int k = 1; k < argc; k++) {
		const char *a = argv[k];

		if (strcmp(a, "--mem") == 0 && k + 1 < argc) {
			mem = argv[++k];
		} else if (strcmp(a, "--samples") == 0 && k + 1 < argc) {
			if (!number(argv[++k], &v) || v == 0u || v > M3_RP_SAMPLES_MAX) {
				return usage();
			}
			samples = (uint32_t)v;
		} else if (strcmp(a, "--seed") == 0 && k + 1 < argc) {
			if (!number(argv[++k], &v) || v > 0xffffffffu) {
				return usage();
			}
			seed = (uint32_t)v;
		} else if (strcmp(a, "--wait-ms") == 0 && k + 1 < argc) {
			if (!number(argv[++k], &v) || v > 600000u) {
				return usage();
			}
			wait_ms = (uint32_t)v;
		} else if (strcmp(a, "--timeout-ms") == 0 && k + 1 < argc) {
			if (!number(argv[++k], &v) || v == 0u || v > 600000u) {
				return usage();
			}
			timeout_ms = (uint32_t)v;
		} else if (a[0] != '-' && !have_addr && number(a, &addr)) {
			have_addr = 1;
		} else {
			return usage();
		}
	}
	page = sysconf(_SC_PAGESIZE);
	if (!have_addr || page <= 0 || addr % (unsigned long long)page != 0u) {
		fprintf(stderr, "m3_a53_ring_producer: ADDR must be given and page aligned\n");
		return usage();
	}

	t_start = now_ns();
	printf("A53 producer: ring probe, %s, samples %u, seed 0x%08x; no DRM, touches no display "
	       "register, not a display result, not an M3 pass\n",
	       BARRIERS, (unsigned)samples, (unsigned)seed);
	fd = open(mem, O_RDWR | O_SYNC);
	if (fd < 0) {
		fprintf(stderr, "m3_a53_ring_producer: open %s: %s\n", mem, strerror(errno));
		return 1;
	}
	map = mmap(NULL, M3_RP_SIZE, PROT_READ | PROT_WRITE, MAP_SHARED, fd, (off_t)addr);
	if (map == MAP_FAILED) {
		fprintf(stderr, "m3_a53_ring_producer: mmap %u bytes: %s\n", (unsigned)M3_RP_SIZE,
			strerror(errno));
		close(fd);
		return 1;
	}
	s = (volatile struct m3_shared *)map;

	if (!wait_live(wait_ms)) {
		failed = 1;
		goto out;
	}
	if (!header_ok()) {
		fail("header does not match this build");
		goto out;
	}
	printf("A53 header ok: magic 0x%08x version %u build_id 0x%08x size %u\n",
	       (unsigned)s->hdr.magic, (unsigned)s->hdr.version, (unsigned)s->hdr.build_id,
	       (unsigned)s->hdr.size);

	/* Events left for an earlier producer are skipped. */
	s->evt_tail.value = s->evt_head.value;
	a53_wmb();

	{
		uint32_t h = send(M3_CMD_HELLO, M3_SHARED_BUF_NONE, 0u);

		if (h == 0u || !expect(M3_EVT_RESET, h, &e, "RESET")) {
			goto bye;
		}
	}

	for (uint32_t m = 0; m < 2u; m++) {
		const uint32_t mode = m == 0u ? M3_RP_MODE_BUSY : M3_RP_MODE_VSYNC;

		/* a2r: the A53 leads, N + 1 PINGs, the next as soon as the PONG
		 * is seen.
		 */
		for (uint32_t i = 0; i <= samples; i++) {
			const uint32_t arg = M3_RP_ARG(mode, i, i == samples);
			const uint64_t t0 = now_ns();
			uint32_t p = send(M3_CMD_PING, M3_SHARED_BUF_NONE, arg);

			if (p == 0u || !expect(M3_EVT_PONG, p, &e, "PONG")) {
				goto bye;
			}
			if (e.arg != arg) {
				fail("PONG with another arg");
			}
			if (i > 0u) {
				rtt[m][nrtt[m]++] = now_ns() - t0;
			}
		}
		/* r2a: the R5F leads; answer each EVT_PING at once. */
		for (;;) {
			uint64_t t0;

			if (!expect(M3_EVT_PING, 0u, &e, "EVT_PING")) {
				goto bye;
			}
			t0 = now_ns();
			if (M3_RP_ARG_MODE(e.arg) != mode) {
				fail("EVT_PING in another mode");
			}
			if (send(M3_CMD_PONG, M3_SHARED_BUF_NONE, e.arg) == 0u) {
				goto bye;
			}
			if (nturn[m] < M3_RP_SAMPLES_MAX) {
				turn[m][nturn[m]++] = now_ns() - t0;
			}
			if (M3_RP_ARG_LAST(e.arg)) {
				break;
			}
		}
	}

	/* Pixels: APP_1 and APP_2, seeded pattern, aligned 32-bit stores. */
	for (uint32_t b = M3_SHARED_APP_1; b <= M3_SHARED_APP_2; b++) {
		volatile uint32_t *px =
			(volatile uint32_t *)((volatile uint8_t *)s + s->hdr.app_off[b - 1u]);
		uint32_t x = m3_rp_seed(seed, b), sum = M3_RP_SUM_INIT, q;

		q = send(M3_CMD_ACQUIRE, b, 0u);
		if (q == 0u || !expect(M3_EVT_GRANT, q, &e, "GRANT")) {
			goto bye;
		}
		for (uint32_t k = 0; k < M3_RP_APP_BYTES / 4u; k++) {
			uint32_t w = m3_rp_next(&x);

			px[k] = w;
			sum = m3_rp_sum(sum, w);
		}
		a53_wmb();
		record("pixsum", b, seq + 1u, 1, sum);
		q = send(M3_CMD_DONE, b, sum);
		if (q == 0u || !expect(M3_EVT_RELEASED, q, &e, "RELEASED")) {
			goto bye;
		}
		printf("A53 pixels app=%u a53=0x%08x r5f=0x%08x %s\n", (unsigned)b, (unsigned)sum,
		       (unsigned)e.arg, e.arg == sum ? "ok" : "FAIL");
		if (e.arg != sum) {
			failed = 1;
		}
	}

bye:
	(void)send(M3_CMD_BYE, M3_SHARED_BUF_NONE, 0u);
out:
	for (uint32_t k = 0; k < nrecs; k++) {
		printf("PROD %" PRIu64 " %s %u %u", (recs[k].ns - t_start) / 1000u, recs[k].op,
		       (unsigned)recs[k].buf, (unsigned)recs[k].seq);
		if (recs[k].has_sum) {
			printf(" sum=0x%08x", (unsigned)recs[k].sum);
		}
		printf("\n");
	}
	if (dropped_recs != 0u) {
		printf("A53 log: %u PROD records not kept\n", (unsigned)dropped_recs);
	}
	print_stats("a2r-rtt", "busy", rtt[0], nrtt[0]);
	print_stats("a2r-rtt", "vsync", rtt[1], nrtt[1]);
	print_stats("r2a-turnaround", "busy", turn[0], nturn[0]);
	print_stats("r2a-turnaround", "vsync", turn[1], nturn[1]);
	if (nrtt[0] != samples || nrtt[1] != samples || nturn[0] == 0u || nturn[1] == 0u) {
		failed = 1;
	}
	printf("PROD summary sent=%u recv=%u beat=%u status=%s\n", (unsigned)sent, (unsigned)recv,
	       (unsigned)beat, failed ? "FAIL" : "ok");
	fflush(stdout);
	munmap(map, M3_RP_SIZE);
	close(fd);
	return failed ? 1 : 0;
}
