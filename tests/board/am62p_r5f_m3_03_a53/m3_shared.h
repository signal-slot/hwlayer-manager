/* SPDX-License-Identifier: Apache-2.0 */
/*
 * The .m3_shared section of M3-03 with the producer on the A53
 * (docs/m3-03-a53-producer-design.md §2.2 layout, §3.2 rings and messages).
 * This header is the single definition of that layout: the host simulation
 * (host/), the R5F side (m3_a53_r5f.c) and a later board image and aarch64
 * producer all include it.
 *
 * It needs <stdint.h> only (and <stdatomic.h> on a hosted compiler, for the
 * default barriers), so it compiles freestanding for the Cortex-R5 (armv7r,
 * thumb) and for aarch64 Linux. Every field is a 32-bit word, so the layout
 * is the same on both.
 *
 * Section, in this order (offsets from the section's start):
 *
 *   line 0   header           written by the R5F only
 *   line 1   a53_beat         written by the A53 only (heartbeat)
 *   line 2   r5f_vsyncs       written by the R5F only (backend.vsyncs)
 *   line 3   cmd_head         A53 -> R5F ring, written by the A53
 *   line 4   cmd_tail         A53 -> R5F ring, written by the R5F
 *   line 5   evt_head         R5F -> A53 ring, written by the R5F
 *   line 6   evt_tail         R5F -> A53 ring, written by the A53
 *   cmd[M3_SHARED_CMD_ENTRIES]  entries written by the A53
 *   evt[M3_SHARED_EVT_ENTRIES]  entries written by the R5F
 *   APP_1, APP_2  each height * stride bytes, at 4 KiB aligned offsets that
 *            the header gives (written by the A53 only)
 *
 * Each control word sits alone in its own 64-byte line, so that no line holds
 * words that both cores write. Whether that is enough on the hardware (cache
 * attributes, which barrier orders what) is the design's open questions 2 to
 * 4 and is not decided here.
 *
 * Barriers. M3_SHARED_BARRIER_PUBLISH() orders every earlier load and store
 * before the next store (the writer: entry, then head; the reader: entry
 * read, then tail). M3_SHARED_BARRIER_CONSUME() orders the load before it
 * before every later load and store (after reading head or tail). On a
 * hosted compiler they default to C11 atomic fences; a target defines both
 * before including this header to choose its own (for example DSB ST or
 * DMB OSHST on the A53, design §4). Without a hosted compiler, GCC's and
 * Clang's __atomic_thread_fence builtin is the default. No default here is a
 * claim that it is enough between two cores on non-cacheable memory.
 */
#ifndef M3_SHARED_H_
#define M3_SHARED_H_

#include <stdint.h>

#if !defined(M3_SHARED_BARRIER_PUBLISH) || !defined(M3_SHARED_BARRIER_CONSUME)
#if defined(__STDC_HOSTED__) && __STDC_HOSTED__ == 1 && !defined(__STDC_NO_ATOMICS__)
#include <stdatomic.h>
#ifndef M3_SHARED_BARRIER_PUBLISH
#define M3_SHARED_BARRIER_PUBLISH() atomic_thread_fence(memory_order_release)
#endif
#ifndef M3_SHARED_BARRIER_CONSUME
#define M3_SHARED_BARRIER_CONSUME() atomic_thread_fence(memory_order_acquire)
#endif
#elif defined(__GNUC__)
#ifndef M3_SHARED_BARRIER_PUBLISH
#define M3_SHARED_BARRIER_PUBLISH() __atomic_thread_fence(__ATOMIC_RELEASE)
#endif
#ifndef M3_SHARED_BARRIER_CONSUME
#define M3_SHARED_BARRIER_CONSUME() __atomic_thread_fence(__ATOMIC_ACQUIRE)
#endif
#else
#error "define M3_SHARED_BARRIER_PUBLISH() and M3_SHARED_BARRIER_CONSUME() for this target"
#endif
#endif

/* "M3SH" */
#define M3_SHARED_MAGIC   0x4853334Du
#define M3_SHARED_VERSION 1u
/* The image's build id; both sides are built with the same value, and the
 * producer refuses to start on another.
 */
#ifndef M3_SHARED_BUILD_ID
#define M3_SHARED_BUILD_ID 0x20261213u
#endif

/* Bytes of one control line: a multiple of the R5F's 32-byte and the A53's
 * 64-byte data cache line (design §2.2).
 */
#define M3_SHARED_LINE 64u
/* Alignment of the section (on the board) and of each application buffer. */
#define M3_SHARED_SECTION_ALIGN 65536u
#define M3_SHARED_APP_ALIGN     4096u

/* Ring sizes: powers of two. The command ring holds the plan's longest
 * burst (64 SUBMITs, design §6 scene 11) and the ACQUIRE/DONE traffic.
 */
#define M3_SHARED_CMD_ENTRIES 128u
#define M3_SHARED_EVT_ENTRIES 256u

/* Application buffers, by the number used in buf (the engine's buffer ids
 * of tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c). 0 is "no buffer".
 */
#define M3_SHARED_BUF_NONE 0u
#define M3_SHARED_APP_1    1u
#define M3_SHARED_APP_2    2u
#define M3_SHARED_APPS     2u

/* Commands, A53 -> R5F (design §3.2). seq increases with every command of
 * one session; a session starts at HELLO.
 */
enum m3_shared_cmd {
	M3_CMD_HELLO = 1,   /* arg: the epoch the producer last knew (0: none) */
	M3_CMD_ACQUIRE = 2, /* buf: the buffer to draw into */
	M3_CMD_DONE = 3,    /* buf; arg: the colour drawn (RGB565 in bits 0-15) */
	M3_CMD_SUBMIT = 4,  /* buf; arg: the producer's own clock, in ticks */
	M3_CMD_BYE = 5,
	/* The link probe's ring phase only (tests/board/am62p_r5f_m3_03_link,
	 * ring variant; m3_ring_probe.h): latency samples, arg as there.
	 */
	M3_CMD_PING = 6, /* arg: mode and sample index; answered by M3_EVT_PONG */
	M3_CMD_PONG = 7, /* arg: that of the M3_EVT_PING it answers */
};

/* Events, R5F -> A53. seq is the seq of the command they answer (0 for
 * RELEASED); arg as noted.
 */
enum m3_shared_evt {
	M3_EVT_GRANT = 0x81,         /* buf: ACQUIRE accepted (ce_begin_write) */
	M3_EVT_REFUSE = 0x82,        /* buf; arg: the engine's ce_status */
	M3_EVT_PRESENTED = 0x83,     /* buf; seq: the SUBMIT's; arg: r5f vsyncs */
	M3_EVT_DROPPED = 0x84,       /* buf; seq: the SUBMIT's; arg: r5f vsyncs */
	M3_EVT_RELEASED = 0x85,      /* buf: the producer may ACQUIRE it again */
	M3_EVT_RESET = 0x86,         /* seq: the HELLO's; arg: the new epoch */
	M3_EVT_LATCH_TIMEOUT = 0x87, /* seq: the SUBMIT's */
	/* The link probe's ring phase only, as M3_CMD_PING and M3_CMD_PONG. */
	M3_EVT_PONG = 0x88, /* seq: the PING's; arg: that of the PING */
	M3_EVT_PING = 0x89, /* seq: 0; arg: mode and sample index */
};

/* One ring entry: 16 bytes. */
struct m3_shared_entry {
	volatile uint32_t op;
	volatile uint32_t buf;
	volatile uint32_t seq;
	volatile uint32_t arg;
};

/* One control word alone in its line. */
struct m3_shared_line {
	_Alignas(M3_SHARED_LINE) volatile uint32_t value;
	uint32_t reserved[M3_SHARED_LINE / 4u - 1u];
};

/* The header line. The R5F writes every field before it maps a buffer into
 * a plane, magic last; later it only increments epoch (at every RESET).
 */
struct m3_shared_header {
	_Alignas(M3_SHARED_LINE) volatile uint32_t magic;
	volatile uint32_t version;
	volatile uint32_t build_id;
	volatile uint32_t size; /* bytes of the whole section */
	volatile uint32_t cmd_off;
	volatile uint32_t cmd_entries;
	volatile uint32_t evt_off;
	volatile uint32_t evt_entries;
	volatile uint32_t app_off[M3_SHARED_APPS];
	volatile uint32_t app_width;
	volatile uint32_t app_height;
	volatile uint32_t app_stride; /* bytes per row */
	volatile uint32_t app_format; /* CE_FORMAT_* */
	volatile uint32_t epoch;
	uint32_t reserved;
};

struct m3_shared {
	struct m3_shared_header hdr;
	struct m3_shared_line a53_beat;
	struct m3_shared_line r5f_vsyncs;
	struct m3_shared_line cmd_head;
	struct m3_shared_line cmd_tail;
	struct m3_shared_line evt_head;
	struct m3_shared_line evt_tail;
	struct m3_shared_entry cmd[M3_SHARED_CMD_ENTRIES];
	struct m3_shared_entry evt[M3_SHARED_EVT_ENTRIES];
};

_Static_assert(sizeof(struct m3_shared_entry) == 16u, "16-byte entries");
_Static_assert(sizeof(struct m3_shared_line) == M3_SHARED_LINE, "one line");
_Static_assert(sizeof(struct m3_shared_header) == M3_SHARED_LINE, "one header line");
_Static_assert((M3_SHARED_CMD_ENTRIES & (M3_SHARED_CMD_ENTRIES - 1u)) == 0u, "power of two");
_Static_assert((M3_SHARED_EVT_ENTRIES & (M3_SHARED_EVT_ENTRIES - 1u)) == 0u, "power of two");
_Static_assert(sizeof(struct m3_shared) % M3_SHARED_LINE == 0u, "whole lines");

/* Offsets of the parts, as the header carries them. */
#define M3_SHARED_CMD_OFF (7u * M3_SHARED_LINE)
#define M3_SHARED_EVT_OFF (M3_SHARED_CMD_OFF + 16u * M3_SHARED_CMD_ENTRIES)
/* The first application buffer's offset: after the control part. */
#define M3_SHARED_ALIGN_UP(x, a) (((x) + (a) - 1u) / (a) * (a))
#define M3_SHARED_APP_OFF0       M3_SHARED_ALIGN_UP((uint32_t)sizeof(struct m3_shared), M3_SHARED_APP_ALIGN)
/* Bytes of the section for two buffers of height * stride bytes each. */
#define M3_SHARED_SIZE(height, stride)                                                            \
	(M3_SHARED_APP_OFF0 +                                                                     \
	 2u * M3_SHARED_ALIGN_UP((uint32_t)(height) * (uint32_t)(stride), M3_SHARED_APP_ALIGN))

/* One ring as one side sees it: entries, count, head and tail. */
struct m3_shared_ring {
	volatile struct m3_shared_entry *e;
	uint32_t n;
	volatile uint32_t *head;
	volatile uint32_t *tail;
};

static inline struct m3_shared_ring m3_shared_cmd_ring(volatile struct m3_shared *s)
{
	struct m3_shared_ring r = {s->cmd, M3_SHARED_CMD_ENTRIES, &s->cmd_head.value,
				   &s->cmd_tail.value};

	return r;
}

static inline struct m3_shared_ring m3_shared_evt_ring(volatile struct m3_shared *s)
{
	struct m3_shared_ring r = {s->evt, M3_SHARED_EVT_ENTRIES, &s->evt_head.value,
				   &s->evt_tail.value};

	return r;
}

/* The writer's side: fills the next entry, then publishes head. head and
 * tail are free-running counters. Returns 1, or 0 when the ring is full.
 */
static inline int m3_shared_put(struct m3_shared_ring r, uint32_t op, uint32_t buf, uint32_t seq,
				uint32_t arg)
{
	uint32_t h = *r.head;
	uint32_t t = *r.tail;
	volatile struct m3_shared_entry *d;

	M3_SHARED_BARRIER_CONSUME();
	if (h - t >= r.n) {
		return 0;
	}
	d = &r.e[h & (r.n - 1u)];
	d->op = op;
	d->buf = buf;
	d->seq = seq;
	d->arg = arg;
	M3_SHARED_BARRIER_PUBLISH();
	*r.head = h + 1u;
	return 1;
}

/* The reader's side: reads head, then the entry, then publishes tail.
 * Returns 1 with *out filled, or 0 when the ring is empty.
 */
static inline int m3_shared_get(struct m3_shared_ring r, uint32_t *op, uint32_t *buf,
				uint32_t *seq, uint32_t *arg)
{
	uint32_t t = *r.tail;
	uint32_t h = *r.head;
	volatile const struct m3_shared_entry *s;

	if (h == t) {
		return 0;
	}
	M3_SHARED_BARRIER_CONSUME();
	s = &r.e[t & (r.n - 1u)];
	*op = s->op;
	*buf = s->buf;
	*seq = s->seq;
	*arg = s->arg;
	M3_SHARED_BARRIER_PUBLISH();
	*r.tail = t + 1u;
	return 1;
}

/* Entries waiting in the ring. */
static inline uint32_t m3_shared_pending(struct m3_shared_ring r)
{
	return *r.head - *r.tail;
}

#endif /* M3_SHARED_H_ */
