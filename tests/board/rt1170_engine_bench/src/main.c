/*
 * The composition engine's own time on the i.MX RT1170 Cortex-M7 under Zephyr.
 *
 * Times ce_validate_multi, ce_present_multi and ce_poll_event of
 * crates/composition-ffi/include/composition_engine.h with the DWT cycle
 * counter. The backend and the blender are C callbacks in this file that touch
 * no hardware and no pixels, so that only the engine is timed: the terms e
 * (planning and checks before the blend) and c (from the blend's return to the
 * backend's commit) of docs/precomposition-latch-budget.md, without the part of
 * c that a real backend adds.
 *
 * Portability and timing evidence only: never part of M1 to M3, and not the
 * M3-06 choice. These are not blend timings, so no PRECOMPOSE-BENCH line.
 *
 * Output (printk, console UART); README.md has the formats:
 *   ENGINE-INFO ...      board, build and placement facts, uptime, stack
 *   CLOCK, CACHE, DWT    as tests/board/rt1170_blend_bench
 *   ENGINE-BENCH v1 ...  header
 *   ENGINE-SCENE ...     what the next cases present
 *   ENGINE-CASE ...      one timed call: min, median, max in cycles and ns
 *                        (-cold: the caches were emptied before every call)
 *   ENGINE-SPAN ...      a part of the composed present
 *   ENGINE-ERROR ...     something went wrong; ENGINE-DONE then says fail
 *   ENGINE-DONE status=<ok|fail> cases=<n> errors=<n>
 */
#include <zephyr/cache.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <cmsis_core.h>
#include <fsl_clock.h>

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "composition_engine.h"

#define ITERATIONS CONFIG_ENGINE_BENCH_ITERATIONS
/* Untimed frames first: one per buffer set. From the second on, every latch
 * takes an earlier frame off the screen, as in all timed frames. */
#define WARMUP 2

/* The EVK's RK055 panel, and the half-width, half-height overlay of rows A1-A6
 * (docs/board-scenarios.md). Only numbers to the engine: no pixels exist. */
#define OUT_W 720u
#define OUT_H 1280u
#define OVER_W (OUT_W / 2u)
#define OVER_H (OUT_H / 2u)

#define OUTPUT_ID 1u
#define PLANE_ID(i) (10u + (i))
#define MAX_LAYERS_USED 2u
#define SETS 2u /* buffers per layer, used in turn */
#define BUFFER_ID(layer, set) (100u + 10u * (layer) + (set))

/* A scene: how many layers, on how many planes, and which may be blended. */
struct scene {
	const char *name;
	uint32_t planes;
	uint32_t layers;
	uint32_t compose_mask;
	uint32_t blended; /* layers the plan must blend */
};

static const struct scene scenes[] = {
	{"one-plane", 1, 1, 0, 0},
	{"two-planes", 2, 2, 0, 0},
	/* Two layers and one plane: layer 1 is blended into layer 0's buffer. */
	{"composed", 1, 2, BIT(1), 1},
};

/* The display model behind the callbacks. */
struct backend {
	uint32_t planes;
	/* Written by the callbacks during one present. */
	uint32_t blend_in, blend_out, commit_in; /* CYCCNT */
	uint32_t blends, blend_dst, blend_ops;
	uint32_t commits, commit_count;
	uint64_t committed;
	/* A latch the engine has not taken yet. */
	bool latched;
	uint64_t latched_submission;
};

static struct backend backend;
static uint8_t engine_storage[CE_ENGINE_SIZE] __aligned(CE_ENGINE_ALIGN);

enum call { CALL_VALIDATE, CALL_PRESENT, CALL_POLL, CALLS };
static const char *const call_name[CALLS] = {"validate", "present", "poll"};

/* The parts of a composed present; they add up to it in every iteration. */
enum span { SPAN_BEFORE_BLEND, SPAN_BLENDER, SPAN_BLEND_TO_COMMIT, SPAN_REST, SPANS };
static const char *const span_name[SPANS] = {"before_blend", "blender", "blend_to_commit", "rest"};

static uint32_t samples[CALLS][ITERATIONS];
static uint32_t span_samples[SPANS][ITERATIONS];
static uint32_t core_hz;
/* The vendor prefix of soc= in the header line. Only an RT11xx build has one:
 * its line reads nxp,mimxrt1176, and another SoC (the emulated board that
 * builds this source) is not called NXP's. */
#define SOC_VENDOR (IS_ENABLED(CONFIG_SOC_SERIES_IMXRT11XX) ? "nxp," : "")

static unsigned int errors;
static unsigned int case_lines;

#if defined(DCB)
#define DEMCR_REG DCB->DEMCR
#define DEMCR_TRCENA DCB_DEMCR_TRCENA_Msk
#else
#define DEMCR_REG CoreDebug->DEMCR
#define DEMCR_TRCENA CoreDebug_DEMCR_TRCENA_Msk
#endif

/* ---- the backend and the blender: no hardware, no pixels ------------------ */

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	const struct backend *be = ctx;

	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){
		.id = OUTPUT_ID, .width = OUT_W, .height = OUT_H, .refresh_mhz = 60000};
	out->plane_count = be->planes;
	for (uint32_t i = 0; i < be->planes; i++) {
		ce_plane_caps *p = &out->planes[i];

		p->id = PLANE_ID(i);
		p->kind = i == 0 ? CE_PLANE_PRIMARY : CE_PLANE_OVERLAY;
		p->outputs = BIT(0);
		p->formats[0] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888};
		p->formats[1] = (ce_format){CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888};
		p->format_count = 2;
		p->zpos_min = (int32_t)i;
		p->zpos_max = (int32_t)i;
		p->blend_modes = BIT(CE_BLEND_OPAQUE) | BIT(CE_BLEND_PREMULTIPLIED);
		p->transforms = BIT(CE_TRANSFORM_NORMAL);
	}
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			  size_t count)
{
	const struct backend *be = ctx;

	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	return count <= be->planes ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *assignments, size_t count)
{
	struct backend *be = ctx;

	be->commit_in = DWT->CYCCNT;
	ARG_UNUSED(frame);
	ARG_UNUSED(assignments);
	be->commits++;
	be->commit_count = count;
	be->committed = submission;
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	struct backend *be = ctx;

	if (!be->latched) {
		return false;
	}
	be->latched = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUTPUT_ID;
	out->submission = be->latched_submission;
	return true;
}

/* Returns at once: 0 pixels written. */
static int64_t be_blend(void *user, uint32_t dst, const ce_blend_op *ops, size_t op_count)
{
	struct backend *be = user;

	be->blend_in = DWT->CYCCNT;
	ARG_UNUSED(ops);
	be->blends++;
	be->blend_dst = dst;
	be->blend_ops = op_count;
	be->blend_out = DWT->CYCCNT;
	return 0;
}

static const ce_backend_ops backend_ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

/* ---- cycle counter, clock and cache: as tests/board/rt1170_blend_bench ---- */

/* Enables the DWT cycle counter (docs/cortex-m7-dwt-timing-source.md:
 * TRCENA, the M7 lock, CYCCNT = 0, CYCCNTENA) and checks that it counts. */
static bool dwt_init(void)
{
	DEMCR_REG |= DEMCR_TRCENA;
	uint32_t lsr = DWT->LSR;
	bool unlocked = false;

	if ((lsr & ITM_LSR_PRESENT_Msk) && (lsr & ITM_LSR_ACCESS_Msk)) {
		DWT->LAR = 0xC5ACCE55u;
		unlocked = true;
	}
	if (DWT->CTRL & DWT_CTRL_NOCYCCNT_Msk) {
		printk("ENGINE-ERROR DWT has no cycle counter (CTRL=0x%08x)\n", DWT->CTRL);
		errors++;
		return false;
	}
	DWT->CYCCNT = 0;
	DWT->CTRL |= DWT_CTRL_CYCCNTENA_Msk;

	uint32_t a = DWT->CYCCNT;
	volatile uint32_t spin = 0;

	for (int i = 0; i < 1000; i++) {
		spin++;
	}
	uint32_t b = DWT->CYCCNT;
	uint32_t c0 = DWT->CYCCNT;
	uint32_t c1 = DWT->CYCCNT;

	printk("DWT lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u read_overhead_cycles=%u\n",
	       lsr, unlocked ? 1 : 0, DWT->CTRL, b - a, c1 - c0);
	if (b == a) {
		printk("ENGINE-ERROR DWT CYCCNT does not count\n");
		errors++;
		return false;
	}
	return true;
}

/* Longest sample accepted: CYCCNT is 32 bits, about 4.3 s at 996 MHz. */
#define SAMPLE_MAX_MS 4000u

/* Allowed difference between CYCCNT and the uptime over one sample. Both
 * uptime reads round down to a whole ms, so their difference is off by less
 * than 1 ms either way. The other 1 ms is for the code between an uptime read
 * and its CYCCNT read, a tick interrupt included. */
#define UPTIME_SLACK_MS 2u
BUILD_ASSERT(CONFIG_SYS_CLOCK_TICKS_PER_SEC >= 1000, "UPTIME_SLACK_MS assumes ticks of at most 1 ms");

/* Checks one sample against the uptime around it: too long for CYCCNT, or a
 * counter that stopped or was rewritten in mid-sample. The uptime comes from
 * SysTick, which counts the same processor clock, so the build-time rate is
 * the right one here whatever the real clock is. A sample of up to
 * UPTIME_SLACK_MS has no lower bound: counter_ok covers those. */
static bool sample_ok(const char *name, int i, uint32_t cycles, uint32_t ms)
{
	if (ms >= SAMPLE_MAX_MS) {
		printk("ENGINE-ERROR case=%s iteration %d took %u ms, CYCCNT may wrap\n", name, i,
		       ms);
		errors++;
		return false;
	}

	uint64_t per_ms = sys_clock_hw_cycles_per_sec() / 1000u;
	uint64_t least = ms > UPTIME_SLACK_MS ? (ms - UPTIME_SLACK_MS) * per_ms : 0u;
	uint64_t most = (ms + UPTIME_SLACK_MS) * per_ms;

	if (cycles < least || cycles > most) {
		printk("ENGINE-ERROR case=%s iteration %d counted %u cycles in %u ms of uptime, "
		       "the cycle counter stopped or was changed\n",
		       name, i, cycles, ms);
		errors++;
		return false;
	}
	return true;
}

/* After a scene's loop: the counter is still enabled and no sample is 0. A
 * debugger that disconnects can clear DEMCR.TRCENA at any time. */
static bool counter_ok(const char *name, const uint32_t *v)
{
	uint32_t demcr = DEMCR_REG;
	uint32_t ctrl = DWT->CTRL;
	uint32_t least = UINT32_MAX;

	for (int i = 0; i < ITERATIONS; i++) {
		least = MIN(least, v[i]);
	}
	if ((demcr & DEMCR_TRCENA) && (ctrl & DWT_CTRL_CYCCNTENA_Msk) && least != 0) {
		return true;
	}
	printk("ENGINE-ERROR case=%s cycle counter stopped: DEMCR=0x%08x CTRL=0x%08x min=%u\n",
	       name, demcr, ctrl, least);
	errors++;
	return false;
}

static void print_clock(void)
{
	uint32_t m7 = CLOCK_GetRootClockFreq(kCLOCK_Root_M7);
	uint32_t hw = (uint32_t)sys_clock_hw_cycles_per_sec();

	/* SystemCoreClock is printed only to show it is not used: the hal's
	 * value is a stale default on this part (docs/cortex-m7-dwt-timing-source.md). */
	printk("CLOCK m7_root_hz=%u sys_clock_hw_cycles_per_sec=%u SystemCoreClock=%u (unused)\n",
	       m7, hw, (unsigned int)SystemCoreClock);
	if (m7 != 0) {
		core_hz = m7;
		printk("CLOCK ns_from=m7_root hz=%u\n", core_hz);
	} else {
		core_hz = hw;
		printk("CLOCK ns_from=sys_clock_hw_cycles_per_sec hz=%u (m7 root read 0)\n",
		       core_hz);
	}
}

static void print_cache(void)
{
	uint32_t ccr = SCB->CCR;

	printk("CACHE dcache=%s icache=%s ccr=0x%08x (board default, not changed by the app)\n",
	       (ccr & SCB_CCR_DC_Msk) ? "on" : "off", (ccr & SCB_CCR_IC_Msk) ? "on" : "off",
	       ccr);
}

/* ---- results -------------------------------------------------------------- */

static void sort_u32(uint32_t *v, size_t n)
{
	/* Insertion sort: n is at most 1000, outside the timing. */
	for (size_t i = 1; i < n; i++) {
		uint32_t x = v[i];
		size_t j = i;

		while (j > 0 && v[j - 1] > x) {
			v[j] = v[j - 1];
			j--;
		}
		v[j] = x;
	}
}

static uint64_t cycles_to_ns(uint32_t cycles)
{
	return ((uint64_t)cycles * 1000000000ull + core_hz / 2u) / core_hz;
}

/* Sorts v and prints the rest of a line; the median is the lower middle one. */
static void print_stats(uint32_t *v)
{
	sort_u32(v, ITERATIONS);
	uint32_t cmin = v[0], cmed = v[(ITERATIONS - 1) / 2], cmax = v[ITERATIONS - 1];

	printk(" cycles_min=%u cycles_median=%u cycles_max=%u ns_min=%" PRIu64
	       " ns_median=%" PRIu64 " ns_max=%" PRIu64 "\n",
	       cmin, cmed, cmax, cycles_to_ns(cmin), cycles_to_ns(cmed), cycles_to_ns(cmax));
}

/* ---- one scene ------------------------------------------------------------ */

/* An engine call returned something else than it must. */
static bool status_ok(const char *scene, int i, const char *what, int32_t got, int32_t want)
{
	if (got == want) {
		return true;
	}
	printk("ENGINE-ERROR scene=%s frame %d %s returned %d, expected %d\n", scene, i, what, got,
	       want);
	errors++;
	return false;
}

/* A result or a callback record is not what the scene must give. */
static bool expect(const char *scene, int i, const char *what, bool ok)
{
	if (!ok) {
		printk("ENGINE-ERROR scene=%s frame %d unexpected: %s\n", scene, i, what);
		errors++;
	}
	return ok;
}

static bool plan_ok(const struct scene *sc, uint32_t written, const ce_composition *comp)
{
	if (sc->blended == 0) {
		return written == 0 && comp->has_composition == 0;
	}
	return written == 1 && comp->has_composition == 1 && comp->destination_layer == 0 &&
	       comp->source_count == sc->blended && comp->blended == sc->compose_mask;
}

/* Takes every queued event, untimed. Each must be the release of a buffer of
 * the set `set`, of layers first to first + count - 1, once. */
static bool drain_releases(ce_engine *engine, const struct scene *sc, int i, uint32_t set,
			   uint32_t first, uint32_t count)
{
	uint32_t want = 0, seen = 0;

	for (uint32_t l = first; l < first + count; l++) {
		want |= BIT(l);
	}
	for (;;) {
		ce_event ev;
		int32_t rc = ce_poll_event(engine, &ev);

		if (rc == 0) {
			break;
		}
		if (!status_ok(sc->name, i, "ce_poll_event (drain)", rc, 1)) {
			return false;
		}
		uint32_t bit = 0;

		for (uint32_t l = 0; l < sc->layers; l++) {
			if (ev.kind == CE_EVENT_RELEASED && ev.buffer == BUFFER_ID(l, set)) {
				bit = BIT(l);
			}
		}
		if (!expect(sc->name, i, "event while draining", (bit & want & ~seen) != 0)) {
			return false;
		}
		seen |= bit;
	}
	return expect(sc->name, i, "a buffer was not released", seen == want);
}

static ce_engine *scene_engine(const struct scene *sc)
{
	backend = (struct backend){.planes = sc->planes};

	ce_engine *engine =
		ce_engine_init(engine_storage, sizeof(engine_storage), &backend_ops, &backend);

	if (!expect(sc->name, -1, "ce_engine_init returned NULL", engine != NULL)) {
		return NULL;
	}

	const ce_blender blender = {.user = &backend, .blend = be_blend};

	if (!status_ok(sc->name, -1, "ce_set_blender", CE_SET_BLENDER(engine, &blender), CE_OK)) {
		return NULL;
	}
	for (uint32_t l = 0; l < sc->layers; l++) {
		const ce_buffer_info info = {
			.modifier = CE_MODIFIER_LINEAR,
			.width = l == 0 ? OUT_W : OVER_W,
			.height = l == 0 ? OUT_H : OVER_H,
			.format = l == 0 ? CE_FORMAT_XRGB8888 : CE_FORMAT_ARGB8888,
		};
		/* Only the destination of a composition is engine-writable. */
		uint32_t flags =
			l == 0 && sc->blended != 0 ? CE_BUFFER_FLAG_ENGINE_WRITABLE : 0u;

		for (uint32_t s = 0; s < SETS; s++) {
			uint32_t id = BUFFER_ID(l, s);

			if (!status_ok(sc->name, -1, "ce_register_buffer_flags",
				       ce_register_buffer_flags(engine, id, &info, flags), CE_OK) ||
			    !status_ok(sc->name, -1, "ce_finish_write",
				       ce_finish_write(engine, id), CE_OK)) {
				return NULL;
			}
		}
	}
	return engine;
}

/* Whether a pass over a scene has a case for this call. The warm pass has all
 * three, the cold one validate and the composed present. */
static bool has_case(const struct scene *sc, enum call c, bool cold)
{
	return !cold || c == CALL_VALIDATE || (c == CALL_PRESENT && sc->blended != 0);
}

static void case_name(char *buf, size_t size, const struct scene *sc, enum call c, bool cold)
{
	snprintk(buf, size, "%s-%s%s", sc->name, call_name[c], cold ? "-cold" : "");
}

/* Before a timed call, outside its span. For a cold case: writes back and
 * empties the whole D-cache and empties the I-cache. Dirty lines go to memory
 * first, so the live stack is safe, and each call ends with DSB and ISB
 * (README, "Cold cases"). Does nothing for the other calls. */
static bool prepare_caches(const struct scene *sc, int i, enum call c, bool cold)
{
	if (!cold || !has_case(sc, c, cold)) {
		return true;
	}

	int rc_data = sys_cache_data_flush_and_invd_all();
	int rc_instr = sys_cache_instr_invd_all();

	return status_ok(sc->name, i, "sys_cache_data_flush_and_invd_all", rc_data, 0) &&
	       status_ok(sc->name, i, "sys_cache_instr_invd_all", rc_instr, 0);
}

/* One frame: the producer's redraw (bookkeeping only), validate, present, the
 * latch, poll. n is the sample index, or negative for a warm-up frame. */
static bool run_frame(ce_engine *engine, const struct scene *sc, bool cold, int frame_no, int n)
{
	uint32_t set = (uint32_t)frame_no % SETS;
	ce_layer layers[MAX_LAYERS_USED];
	ce_composition comp;
	ce_error_info info;
	uint32_t written, t0, t1, c0, c1;
	uint32_t cycles[CALLS], ms[CALLS];
	uint64_t submission = 0;
	ce_status rc;

	for (uint32_t l = 0; l < sc->layers; l++) {
		uint32_t id = BUFFER_ID(l, set);
		uint32_t w = l == 0 ? OUT_W : OVER_W, h = l == 0 ? OUT_H : OVER_H;

		if (!status_ok(sc->name, frame_no, "ce_begin_write", ce_begin_write(engine, id),
			       CE_OK) ||
		    !status_ok(sc->name, frame_no, "ce_finish_write", ce_finish_write(engine, id),
			       CE_OK)) {
			return false;
		}
		layers[l] = (ce_layer){
			.buffer = id,
			.source = {0, 0, w, h},
			.destination = {(int32_t)(OUT_W - w) / 2, (int32_t)(OUT_H - h) / 2, w, h},
			.z_order = (int32_t)l,
			.alpha = CE_ALPHA_OPAQUE,
			.blend = l == 0 ? CE_BLEND_OPAQUE : CE_BLEND_PREMULTIPLIED,
			.transform = CE_TRANSFORM_NORMAL,
		};
	}
	const ce_frame frame = {.layers = layers, .layer_count = sc->layers, .output = OUTPUT_ID};

	/* validate */
	backend.blends = 0;
	backend.commits = 0;
	written = UINT32_MAX;
	if (!prepare_caches(sc, frame_no, CALL_VALIDATE, cold)) {
		return false;
	}
	t0 = k_uptime_get_32();
	c0 = DWT->CYCCNT;
	rc = ce_validate_multi(engine, &frame, sc->compose_mask, &comp, 1, &written, &info);
	c1 = DWT->CYCCNT;
	t1 = k_uptime_get_32();
	cycles[CALL_VALIDATE] = c1 - c0;
	ms[CALL_VALIDATE] = t1 - t0;
	if (!status_ok(sc->name, frame_no, "ce_validate_multi", rc, CE_OK) ||
	    !expect(sc->name, frame_no, "plan of ce_validate_multi", plan_ok(sc, written, &comp)) ||
	    !expect(sc->name, frame_no, "ce_validate_multi blended or committed",
		    backend.blends == 0 && backend.commits == 0)) {
		return false;
	}

	/* present */
	written = UINT32_MAX;
	if (!prepare_caches(sc, frame_no, CALL_PRESENT, cold)) {
		return false;
	}
	t0 = k_uptime_get_32();
	c0 = DWT->CYCCNT;
	rc = ce_present_multi(engine, &frame, sc->compose_mask, &submission, &comp, 1, &written,
			      &info);
	c1 = DWT->CYCCNT;
	t1 = k_uptime_get_32();
	cycles[CALL_PRESENT] = c1 - c0;
	ms[CALL_PRESENT] = t1 - t0;
	if (!status_ok(sc->name, frame_no, "ce_present_multi", rc, CE_OK) ||
	    !expect(sc->name, frame_no, "plan of ce_present_multi", plan_ok(sc, written, &comp)) ||
	    !expect(sc->name, frame_no, "backend commit",
		    backend.commits == 1 && backend.commit_count == sc->planes &&
			    backend.committed == submission) ||
	    !expect(sc->name, frame_no, "blender call",
		    sc->blended == 0 ? backend.blends == 0
				     : backend.blends == 1 && backend.blend_ops == sc->blended &&
					       backend.blend_dst == BUFFER_ID(0, set))) {
		return false;
	}

	uint32_t span[SPANS] = {0};

	if (sc->blended != 0) {
		span[SPAN_BEFORE_BLEND] = backend.blend_in - c0;
		span[SPAN_BLENDER] = backend.blend_out - backend.blend_in;
		span[SPAN_BLEND_TO_COMMIT] = backend.commit_in - backend.blend_out;
		span[SPAN_REST] = c1 - backend.commit_in;

		/* In 64 bits: equal only if the five reads are in order, that is
		 * if nothing rewrote the counter between them. */
		uint64_t sum = 0;

		for (int s = 0; s < SPANS; s++) {
			sum += span[s];
		}
		if (!expect(sc->name, frame_no, "the spans do not add up to the present",
			    sum == cycles[CALL_PRESENT])) {
			return false;
		}
	}

	/* The blended layers' buffers are released by the blend, before the
	 * latch: taken here, so that the timed poll below meets the latch. */
	if (!drain_releases(engine, sc, frame_no, set, 1, sc->blended)) {
		return false;
	}

	/* The latch, and the poll that learns of it. */
	backend.latched_submission = submission;
	backend.latched = true;

	ce_event ev = {.kind = UINT8_MAX};
	int32_t got;

	t0 = k_uptime_get_32();
	c0 = DWT->CYCCNT;
	got = ce_poll_event(engine, &ev);
	c1 = DWT->CYCCNT;
	t1 = k_uptime_get_32();
	cycles[CALL_POLL] = c1 - c0;
	ms[CALL_POLL] = t1 - t0;
	if (!status_ok(sc->name, frame_no, "ce_poll_event", got, 1) ||
	    !expect(sc->name, frame_no, "event of the latch",
		    ev.kind == CE_EVENT_PRESENTED && ev.output == OUTPUT_ID &&
			    ev.submission == submission) ||
	    /* The frame before this one, if any, went off the screen. */
	    !drain_releases(engine, sc, frame_no, (set + 1) % SETS, 0,
			    frame_no == 0 ? 0 : sc->planes)) {
		return false;
	}

	if (n < 0) {
		return true;
	}
	for (int c = 0; c < CALLS; c++) {
		char name[32];

		if (!has_case(sc, c, cold)) {
			continue;
		}
		case_name(name, sizeof(name), sc, c, cold);
		if (!sample_ok(name, n, cycles[c], ms[c])) {
			return false;
		}
		samples[c][n] = cycles[c];
	}
	for (int s = 0; s < SPANS; s++) {
		span_samples[s][n] = span[s];
	}
	return true;
}

/* All frames of a scene on a fresh engine, then the results of its cases. */
static bool run_pass(const struct scene *sc, bool cold)
{
	ce_engine *engine = scene_engine(sc);

	if (engine == NULL) {
		return false;
	}
	for (int f = 0; f < WARMUP + ITERATIONS; f++) {
		if (!run_frame(engine, sc, cold, f, f - WARMUP)) {
			return false;
		}
	}
	for (int c = 0; c < CALLS; c++) {
		char name[32];

		if (!has_case(sc, c, cold)) {
			continue;
		}
		case_name(name, sizeof(name), sc, c, cold);
		if (!counter_ok(name, samples[c])) {
			continue;
		}
		printk("ENGINE-CASE case=%s", name);
		print_stats(samples[c]);
		case_lines++;
		if (c != CALL_PRESENT || sc->blended == 0) {
			continue;
		}
		for (int s = 0; s < SPANS; s++) {
			printk("ENGINE-SPAN case=%s span=%s", name, span_name[s]);
			print_stats(span_samples[s]);
		}
	}
	return true;
}

static void run_scene(const struct scene *sc)
{
	printk("ENGINE-SCENE scene=%s planes=%u layers=%u compose_mask=0x%x blended=%u\n", sc->name,
	       sc->planes, sc->layers, sc->compose_mask, sc->blended);

	if (run_pass(sc, false)) {
		run_pass(sc, true);
	}
}

/* Waits until CONFIG_BOOT_DELAY ms after boot. Zephyr's own wait for that
 * option (lib/os/boot_banner.c, before main) is one k_busy_wait, which counts
 * in 32-bit cycles: at 996 MHz it wraps every 4.3 s, and 45000 ms lasts only
 * about 1.9 s. The uptime is 64 bits. Busy, as Zephyr's: no WFI. */
static void wait_boot_delay(void)
{
	while (k_uptime_get() < CONFIG_BOOT_DELAY) {
		k_busy_wait(1000);
	}
}

int main(void)
{
	wait_boot_delay();

	printk("ENGINE-INFO app=rt1170_engine_bench board=%s iterations=%d warmup=%d\n",
	       CONFIG_BOARD_TARGET, ITERATIONS, WARMUP);
	/* Bit 0 of a function pointer is the Thumb bit. */
	printk("ENGINE-INFO placement ce_present_multi=%p engine=%p main_stack=%p\n",
	       (void *)((uintptr_t)ce_present_multi & ~(uintptr_t)1), (void *)engine_storage,
	       __builtin_frame_address(0));

	bool abi = CE_ABI_CHECK() && CE_ABI_CHECK_PRECOMPOSE();

	printk("ENGINE-INFO abi_check=%d\n", abi ? 1 : 0);
	print_clock();
	print_cache();
	if (!abi || core_hz == 0 || !dwt_init()) {
		printk("ENGINE-ERROR start-up failed (abi=%d hz=%u)\n", abi ? 1 : 0, core_hz);
		errors++;
		printk("ENGINE-DONE status=fail cases=0 errors=%u\n", errors);
		return 0;
	}

	/* This uptime and the one at the end let a host that timestamps the
	 * lines check the clock (README, "Clock and cycles"). */
	printk("ENGINE-INFO at=header uptime_ms=%" PRId64 "\n", k_uptime_get());
	printk("ENGINE-BENCH v1 soc=%s%s output=%ux%u overlay=%ux%u iterations=%d\n",
	       SOC_VENDOR, CONFIG_SOC, OUT_W, OUT_H, OVER_W, OVER_H, ITERATIONS);
	for (size_t s = 0; s < ARRAY_SIZE(scenes); s++) {
		run_scene(&scenes[s]);
	}

	size_t unused = 0;

	if (k_thread_stack_space_get(k_current_get(), &unused) != 0) {
		printk("ENGINE-ERROR the unused stack could not be read\n");
		errors++;
	}
	printk("ENGINE-INFO at=end uptime_ms=%" PRId64 " main_stack_size=%d main_stack_unused=%zu\n",
	       k_uptime_get(), CONFIG_MAIN_STACK_SIZE, unused);
	printk("ENGINE-DONE status=%s cases=%u errors=%u\n", errors == 0 ? "ok" : "fail",
	       case_lines, errors);
	return 0;
}
