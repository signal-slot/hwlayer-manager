/*
 * A simulated LCDIFv2 and a panel node, for
 * ../rt1170_lcdifv2_latch_probe/src/main.c and Zephyr's unmodified
 * drivers/display/display_mcux_lcdifv2.c under QEMU. It shows nothing.
 *
 * WHEN A LAYER UPDATE IS TAKEN AND WHEN A FLAG SETS ARE INPUTS OF THIS FILE
 * (Kconfig), not knowledge about the hardware: the sources leave both open
 * (docs/rt1170-lcdifv2-source.md section 4.1). README.md names the source lines
 * behind each part.
 *
 * The controller, played by timers and an interrupt above the driver's:
 * - Once per frame period of the devicetree timing the vertical blanking
 *   starts; VSYNC follows a vertical front porch later. Neither happens before
 *   the display has been switched on. Options make the moment of the load, or
 *   the length of the frame, alternate between odd and even frames.
 * - A trigger sets SHADOW_LOAD_EN. At the configured point the pending update
 *   is taken: the active address becomes CTRLDESCL4 and the bit clears.
 * - The interrupt line is level-sensitive: raised while an enabled flag is set.
 *
 * It also keeps the true answer: for each display_write of the app, whether its
 * update had been taken when the call returned, and if not, why it returned.
 */
#include <string.h>

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/irq.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <cmsis_core.h>
#include <fsl_lcdifv2.h>

#define LCDIF_NODE  DT_CHOSEN(zephyr_display)
#define TIMING_NODE DT_CHILD(LCDIF_NODE, display_timings)
#define HTOTAL                                                                                     \
	(DT_PROP(LCDIF_NODE, width) + DT_PROP(TIMING_NODE, hsync_len) +                            \
	 DT_PROP(TIMING_NODE, hfront_porch) + DT_PROP(TIMING_NODE, hback_porch))
#define VTOTAL                                                                                     \
	(DT_PROP(LCDIF_NODE, height) + DT_PROP(TIMING_NODE, vsync_len) +                           \
	 DT_PROP(TIMING_NODE, vfront_porch) + DT_PROP(TIMING_NODE, vback_porch))
/* Time of n lines, in microseconds (one tick each, prj.conf), rounded. */
#define LINES_US(n)                                                                                \
	DIV_ROUND_CLOSEST((uint64_t)(n) * HTOTAL * USEC_PER_SEC,                                   \
			  DT_PROP(TIMING_NODE, clock_frequency))
#define VFP_LINES DT_PROP(TIMING_NODE, vfront_porch)

#define REGS      ((LCDIFV2_Type *)DT_REG_ADDR(LCDIF_NODE))
#define LCDIF_IRQ DT_IRQN(LCDIF_NODE)
/* Used by no device of Zephyr's mps2/an500; more urgent than LCDIF_IRQ. */
#define BLANKING_IRQ      30
#define BLANKING_PRIORITY 1

/* ---- The true answer ---- */

enum reason {
	NO_FLAG,             /* no blanking flag since the enable */
	FLAG_BEFORE_ENABLE,  /* case B of the page: a flag was already pending */
	FLAG_BEFORE_TRIGGER, /* case A: it came between the enable and the trigger */
	FLAG_AFTER_TRIGGER,  /* as the driver intends; early only if the load is later */
};

static struct {
	enum reason reason;
	bool triggered, returned, taken;
	uint32_t ret_time, taken_time;
} call;

struct point {
	uint32_t n, early_b, early_a, early_c, never;
	uint32_t after_min, after_max; /* return to load, cycles */
};

/* One per LCDIFV2-POINT line: the app runs its repeats point by point. */
BUILD_ASSERT(CONFIG_LCDIFV2_PROBE_DELAY_REPEATS == CONFIG_LCDIFV2_PROBE_PHASE_REPEATS);
#define REPEATS CONFIG_LCDIFV2_PROBE_DELAY_REPEATS
#define LOCK_CALLS 4 /* as in the app */
static struct point points[18 + 6 + 2 * CONFIG_LCDIFV2_PROBE_PHASE_STEPS + 1];
static uint32_t measured;
static uint32_t since_measured; /* calls after the last measured one */
static uint32_t calls_all, early_all;

static void add_measured(void)
{
	struct point *p = &points[MIN(measured / REPEATS, ARRAY_SIZE(points) - 1)];
	bool early = !call.taken || (int32_t)(call.taken_time - call.ret_time) > 0;

	measured++;
	p->n++;
	if (!early) {
		return;
	}
	p->early_b += call.reason == FLAG_BEFORE_ENABLE;
	p->early_a += call.reason == FLAG_BEFORE_TRIGGER;
	p->early_c += call.reason == FLAG_AFTER_TRIGGER;
	if (!call.taken) {
		p->never++;
		return;
	}
	uint32_t after = call.taken_time - call.ret_time;

	p->after_min = p->after_max == 0 ? after : MIN(p->after_min, after);
	p->after_max = MAX(p->after_max, after);
}

/* Each trial of the app is 4 back-to-back calls (its LOCK_CALLS), 5 in odd
 * repeats, 4 more for each retry, then the measured call, which nothing follows
 * for two periods. The time alone does not tell it: the delay sweep also waits
 * up to four periods after the last back-to-back call. Nor does a count of 5 or
 * more, which that call reaches in odd repeats. The calls of the calibration
 * come before the first trial; their number is a multiple of 4. */
static void end_of_call(void)
{
	uint32_t trial_calls = LOCK_CALLS + (measured % REPEATS) % 2 + 1;

	if (call.returned && since_measured >= trial_calls &&
	    (since_measured - trial_calls) % LOCK_CALLS == 0 &&
	    k_cycle_get_32() - call.ret_time > k_us_to_cyc_ceil32(LINES_US(VTOTAL) * 3 / 2)) {
		add_measured();
		since_measured = 0;
	}
}

void emu_call_enters(void)
{
	end_of_call();

	unsigned int key = irq_lock();

	memset(&call, 0, sizeof(call));
	irq_unlock(key);
}

void emu_call_returned(void)
{
	unsigned int key = irq_lock();

	call.ret_time = k_cycle_get_32();
	call.returned = true;
	since_measured++;
	calls_all++;
	early_all += !call.taken;
	irq_unlock(key);
}

/* Runs when main has returned: until then the app never lets a thread of this
 * priority run. */
static void print_truth(void *p1, void *p2, void *p3)
{
	const uint32_t ns = NSEC_PER_SEC / sys_clock_hw_cycles_per_sec();
	uint32_t a = 0, b = 0, c = 0, never = 0;

	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	end_of_call();
	for (size_t i = 0; i < ARRAY_SIZE(points) && points[i].n != 0; i++) {
		const struct point *p = &points[i];

		printk("EMU-TRUTH point=%u n=%u early=%u early_a=%u early_b=%u early_c=%u "
		       "never_taken=%u",
		       (uint32_t)i + 1, p->n, p->early_a + p->early_b + p->early_c, p->early_a,
		       p->early_b, p->early_c, p->never);
		if (p->after_max != 0) {
			printk(" taken_after_ns_min=%u taken_after_ns_max=%u", p->after_min * ns,
			       p->after_max * ns);
		}
		printk("\n");
		a += p->early_a;
		b += p->early_b;
		c += p->early_c;
		never += p->never;
	}
	printk("EMU-TRUTH measured=%u early=%u early_a=%u early_b=%u early_c=%u never_taken=%u "
	       "all_calls=%u all_early=%u\n",
	       measured, a + b + c, a, b, c, never, calls_all, early_all);
}
K_THREAD_DEFINE(print_truth_thread, 1024, print_truth, NULL, NULL, NULL,
		K_LOWEST_APPLICATION_THREAD_PRIO, 0, 0);

/* ---- The controller ---- */

static uint32_t active_addr; /* what would be scanned; no register shows it */
static uint32_t frame;       /* number of the last blanking start, from 1 */

static bool display_on(void)
{
	return (REGS->DISP_PARA & LCDIFV2_DISP_PARA_DISP_ON_MASK) != 0;
}

/* Raises the interrupt if an enabled flag is set. */
static void update_irq(void)
{
	if ((REGS->INT[0].INT_STATUS & REGS->INT[0].INT_ENABLE) != 0) {
		NVIC_SetPendingIRQ(LCDIF_IRQ);
	}
}

static void set_flag(uint32_t flag)
{
	if (IS_ENABLED(CONFIG_EMU_LCDIFV2_FLAG_WHEN_DISABLED) ||
	    (REGS->INT[0].INT_ENABLE & flag) != 0) {
		REGS->INT[0].INT_STATUS |= flag;
		update_irq();
	}
}

/* Whether the frame that began with the last blanking start takes an update at
 * that start; if not, at its VSYNC (or never). */
static bool load_at_blanking(void)
{
	if (IS_ENABLED(CONFIG_EMU_LCDIFV2_LOAD_ALTERNATES)) {
		return (frame & 1u) != 0;
	}
	return IS_ENABLED(CONFIG_EMU_LCDIFV2_LOAD_AT_BLANKING);
}

static void take_update(void)
{
	if ((REGS->LAYER[0].CTRLDESCL5 & LCDIFV2_CTRLDESCL5_SHADOW_LOAD_EN_MASK) == 0) {
		return;
	}
	active_addr = REGS->LAYER[0].CTRLDESCL4;
	REGS->LAYER[0].CTRLDESCL5 &= ~LCDIFV2_CTRLDESCL5_SHADOW_LOAD_EN_MASK;
	if (call.triggered && !call.taken) {
		call.taken = true;
		call.taken_time = k_cycle_get_32();
	}
}

/* The blanking start. In an interrupt of its own, so that the rest of the timer
 * interrupt does not run between the flag and the driver's handler. */
static void blanking_isr(const void *arg)
{
	ARG_UNUSED(arg);
	if (!display_on()) {
		return;
	}
	if (load_at_blanking()) {
		take_update();
	}
	if (call.reason == NO_FLAG &&
	    (REGS->INT[0].INT_ENABLE & kLCDIFV2_VerticalBlankingInterrupt) != 0) {
		call.reason = call.triggered ? FLAG_AFTER_TRIGGER : FLAG_BEFORE_TRIGGER;
	}
	set_flag(kLCDIFV2_VerticalBlankingInterrupt);
}

static void frame_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	frame++;
	NVIC_SetPendingIRQ(BLANKING_IRQ);
}

static void vsync_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	unsigned int key = irq_lock();

	if (display_on()) {
		if (!load_at_blanking() && !IS_ENABLED(CONFIG_EMU_LCDIFV2_LOAD_NEVER)) {
			take_update();
		}
		set_flag(kLCDIFV2_VsyncEdgeInterrupt);
	}
	irq_unlock(key);
}

/* Odd frames and even frames, if their lengths differ; else only the first. */
static struct k_timer blanking_timers[2], vsync_timers[2];

static void start_frames(void)
{
	const int64_t now = k_ticks_to_us_floor64(k_uptime_ticks());
	const int64_t t = LINES_US(VTOTAL), longer = CONFIG_EMU_LCDIFV2_FRAME_ALTERNATE_US;
	const int kinds = longer != 0 ? 2 : 1;

	for (int i = 0; i < kinds; i++) {
		int64_t first = now + t + i * (t + longer);

		k_timer_init(&blanking_timers[i], frame_expiry, NULL);
		k_timer_init(&vsync_timers[i], vsync_expiry, NULL);
		k_timer_start(&blanking_timers[i], K_TIMEOUT_ABS_US(first), K_USEC(kinds * t));
		k_timer_start(&vsync_timers[i], K_TIMEOUT_ABS_US(first + LINES_US(VFP_LINES)),
			      K_USEC(kinds * t));
	}
}

/* ---- The HAL functions that write registers ---- */

static void update(volatile uint32_t *reg, uint32_t clear, uint32_t set)
{
	unsigned int key = irq_lock();

	*reg = (*reg & ~clear) | set;
	update_irq();
	irq_unlock(key);
}

void LCDIFV2_EnableInterrupts(LCDIFV2_Type *base, uint8_t domain, uint32_t mask)
{
	unsigned int key = irq_lock();

	if (domain == 0 && (base->INT[0].INT_STATUS & mask) != 0) {
		call.reason = FLAG_BEFORE_ENABLE;
	}
	if (CONFIG_EMU_LCDIFV2_WINDOW_US < 0) {
		irq_disable(BLANKING_IRQ); /* until the trigger */
	}
	update(&base->INT[domain].INT_ENABLE, 0, mask);
	irq_unlock(key);
}

void LCDIFV2_DisableInterrupts(LCDIFV2_Type *base, uint8_t domain, uint32_t mask)
{
	update(&base->INT[domain].INT_ENABLE, mask, 0);
}

/* The register clears the bits that are written as 1. */
void LCDIFV2_ClearInterruptStatus(LCDIFV2_Type *base, uint8_t domain, uint32_t mask)
{
	update(&base->INT[domain].INT_STATUS, mask, 0);
}

/* The driver calls this between the interrupt enable and the trigger. */
void LCDIFV2_EnableDisplay(LCDIFV2_Type *base, bool enable)
{
	update(&base->DISP_PARA, enable ? 0 : LCDIFV2_DISP_PARA_DISP_ON_MASK,
	       enable ? LCDIFV2_DISP_PARA_DISP_ON_MASK : 0);
	if (CONFIG_EMU_LCDIFV2_WINDOW_US > 0) {
		uint32_t start = k_cycle_get_32();

		while (k_cycle_get_32() - start <
		       k_us_to_cyc_ceil32(CONFIG_EMU_LCDIFV2_WINDOW_US)) {
		}
	}
}

void LCDIFV2_SetLayerBufferAddr(LCDIFV2_Type *base, uint8_t layer, uint32_t addr)
{
	base->LAYER[layer].CTRLDESCL4 = addr;
}

void LCDIFV2_EnableLayer(LCDIFV2_Type *base, uint8_t layer, bool enable)
{
	update(&base->LAYER[layer].CTRLDESCL5, enable ? 0 : LCDIFV2_CTRLDESCL5_EN_MASK,
	       enable ? LCDIFV2_CTRLDESCL5_EN_MASK : 0);
}

void LCDIFV2_TriggerLayerShadowLoad(LCDIFV2_Type *base, uint8_t layer)
{
	unsigned int key = irq_lock();

	call.triggered = true;
	update(&base->LAYER[layer].CTRLDESCL5, 0, LCDIFV2_CTRLDESCL5_SHADOW_LOAD_EN_MASK);
	irq_enable(BLANKING_IRQ);
	irq_unlock(key);
}

/* The driver calls this once, from its init: reset, and the clock starts. */
void LCDIFV2_Init(LCDIFV2_Type *base)
{
	memset(base, 0, sizeof(*base));
	/* The choice, before the app starts to look for its effects. */
	printk("EMU-MODEL load_at=%s flag_when_disabled=%d window_us=%d clean_us=%d frame_us=%u "
	       "blanking_to_vsync_us=%u frame_alternate_us=%d\n",
	       IS_ENABLED(CONFIG_EMU_LCDIFV2_LOAD_NEVER)        ? "never"
	       : IS_ENABLED(CONFIG_EMU_LCDIFV2_LOAD_ALTERNATES) ? "blanking/vsync"
	       : IS_ENABLED(CONFIG_EMU_LCDIFV2_LOAD_AT_VSYNC)   ? "vsync"
								: "blanking",
	       IS_ENABLED(CONFIG_EMU_LCDIFV2_FLAG_WHEN_DISABLED), CONFIG_EMU_LCDIFV2_WINDOW_US,
	       CONFIG_EMU_LCDIFV2_CLEAN_US, (uint32_t)LINES_US(VTOTAL),
	       (uint32_t)LINES_US(VFP_LINES), CONFIG_EMU_LCDIFV2_FRAME_ALTERNATE_US);
	IRQ_CONNECT(BLANKING_IRQ, BLANKING_PRIORITY, blanking_isr, NULL, 0);
	irq_enable(BLANKING_IRQ);
	start_frames();
}

/* The panel controller: the app only asks whether it is ready. */
DEVICE_DT_DEFINE(DT_COMPAT_GET_ANY_STATUS_OKAY(himax_hx8394), NULL, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, NULL);
