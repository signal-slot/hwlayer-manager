/*
 * A simulated eLCDIF, its Zephyr display driver and a panel node, for
 * ../rt1170_latch_probe/src/main.c under QEMU. It shows nothing.
 *
 * THE LATCH RULE IS AN INPUT OF THIS FILE, not knowledge about the hardware:
 * the source of the real driver does not say when the eLCDIF copies NEXT_BUF to
 * CUR_BUF (docs/rt1170-elcdif-latch-source.md section 2.4).
 *
 * The controller, played by timers and an interrupt above the app's:
 * - Once per frame period of the devicetree timing: CRC_STAT gets a checksum of
 *   the buffer in CUR_BUF, then CUR_BUF takes NEXT_BUF, then the frame-done
 *   flag is set. The VSYNC flag follows after the vertical front porch.
 * - A store to NEXT_BUF counts for that copy only if it came before the
 *   deadline, CONFIG_EMU_LATCH_DEADLINE_LINES before the flag. The time of the
 *   store is recorded and compared, so the deadline is exact to a cycle of the
 *   counter and does not depend on when an interrupt handler runs. With a
 *   negative deadline the copy itself happens that long after the flag.
 * - A flag latches whether or not its interrupt is enabled. The interrupt line
 *   is level-sensitive: raised while an enabled flag is set.
 * - Off by default (Kconfig): a deadline that varies from frame to frame,
 *   underflow flags, and frames shown only in part. Each follows from the frame
 *   number alone, so a run repeats exactly.
 *
 * The driver follows Zephyr v4.5.0's drivers/display/display_mcux_elcdif.c as
 * far as the app can see it (mcux_elcdif_write and mcux_elcdif_isr).
 */
#include <errno.h>
#include <string.h>

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/irq.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <cmsis_core.h>
#include <fsl_elcdif.h>

#define LCDIF_NODE  DT_CHOSEN(zephyr_display)
#define TIMING_NODE DT_CHILD(LCDIF_NODE, display_timings)
#define PANEL_W     DT_PROP(LCDIF_NODE, width)
#define PANEL_H     DT_PROP(LCDIF_NODE, height)
#define HTOTAL                                                                                     \
	(PANEL_W + DT_PROP(TIMING_NODE, hsync_len) + DT_PROP(TIMING_NODE, hfront_porch) +          \
	 DT_PROP(TIMING_NODE, hback_porch))
#define VTOTAL                                                                                     \
	(PANEL_H + DT_PROP(TIMING_NODE, vsync_len) + DT_PROP(TIMING_NODE, vfront_porch) +          \
	 DT_PROP(TIMING_NODE, vback_porch))
/* Time of n lines, in microseconds (one tick each, prj.conf), rounded. */
#define LINES_US(n)                                                                                \
	DIV_ROUND_CLOSEST((uint64_t)(n) * HTOTAL * USEC_PER_SEC,                                   \
			  DT_PROP(TIMING_NODE, clock_frequency))

#define REGS       ((LCDIF_Type *)DT_REG_ADDR(LCDIF_NODE))
#define LCDIF_IRQ  DT_IRQN(LCDIF_NODE)
/* Used by no device of Zephyr's mps2/an500; more urgent than LCDIF_IRQ. */
#define BOUNDARY_IRQ      30
#define BOUNDARY_PRIORITY 1
#define ALL_EVENTS (DISPLAY_EVENT_FRAME_DONE | DISPLAY_EVENT_VSYNC | DISPLAY_EVENT_FIFO_UNDERFLOW)

#define DEADLINE_LINES CONFIG_EMU_LATCH_DEADLINE_LINES
#define LATCH_AFTER    (DEADLINE_LINES < 0)

/* The faults. With all of them off none of their code is built, so that the
 * default run keeps its timing. */
#define VARY_NS     CONFIG_EMU_LATCH_VARY_NS
#define VARY_PERIOD CONFIG_EMU_LATCH_VARY_PERIOD
#define FAULTS                                                                                     \
	(VARY_NS != 0 || CONFIG_EMU_LATCH_UNDERFLOW_EVERY != 0 ||                                  \
	 CONFIG_EMU_LATCH_PARTIAL_EVERY != 0)
BUILD_ASSERT(VARY_NS == 0 || !LATCH_AFTER, "A deadline after the flag cannot vary");
BUILD_ASSERT(VARY_NS >= 0 || -VARY_NS <= LINES_US(DEADLINE_LINES) * NSEC_PER_USEC,
	     "The varying deadline must not pass the flag");

/* ---- The controller ---- */

static uint32_t store_time;    /* of the last store to NEXT_BUF */
static uint32_t before_store;  /* what NEXT_BUF held before it, until latched */
static uint32_t boundary_time; /* of the last frame-done flag */
static int32_t deadline;       /* cycles before the frame-done flag */
static int changes;            /* of CUR_BUF */
static uint32_t frame_no;      /* of the frame being sent; only with FAULTS */
static uint32_t underflows, partials; /* how many there were */

/* Raises the interrupt if an enabled flag is set. */
static void update_irq(void)
{
	uint32_t v = REGS->CTRL1;

	if ((v & (v >> EMU_ELCDIF_EN_SHIFT) & EMU_ELCDIF_FLAGS) != 0) {
		NVIC_SetPendingIRQ(LCDIF_IRQ);
	}
}

static void ctrl1_write(uint32_t clear, uint32_t set)
{
	unsigned int key = irq_lock();

	REGS->CTRL1 = (REGS->CTRL1 & ~clear) | set;
	update_irq();
	irq_unlock(key);
}

void ELCDIF_EnableInterrupts(LCDIF_Type *base, uint32_t mask)
{
	ARG_UNUSED(base);
	ctrl1_write(0, mask & EMU_ELCDIF_ENABLES);
}

void ELCDIF_DisableInterrupts(LCDIF_Type *base, uint32_t mask)
{
	ARG_UNUSED(base);
	ctrl1_write(mask & EMU_ELCDIF_ENABLES, 0);
}

void ELCDIF_ClearInterruptStatus(LCDIF_Type *base, uint32_t mask)
{
	ARG_UNUSED(base);
	ctrl1_write(mask & EMU_ELCDIF_FLAGS, 0);
}

/* Remembers one earlier value: enough while stores are a frame or more apart,
 * as the app's are. */
void ELCDIF_SetNextBufferAddr(LCDIF_Type *base, uint32_t addr)
{
	unsigned int key = irq_lock();

	store_time = k_cycle_get_32();
	before_store = base->NEXT_BUF;
	base->NEXT_BUF = addr;
	irq_unlock(key);
}

/* Copies what NEXT_BUF held at the deadline of the last boundary. */
static void latch(void)
{
	bool in_time = (int32_t)(store_time - (boundary_time - (uint32_t)deadline)) <= 0;
	uint32_t addr = in_time ? REGS->NEXT_BUF : before_store;

	if (addr != REGS->CUR_BUF &&
	    (CONFIG_EMU_LATCH_MAX_CHANGES < 0 || changes < CONFIG_EMU_LATCH_MAX_CHANGES)) {
		REGS->CUR_BUF = addr;
		changes++;
	}
	/* Late or not, that store is in time for every later boundary. */
	before_store = REGS->NEXT_BUF;
}

/* Of 16 pixels on the diagonal, read from the buffer: all quadrants, little
 * emulated time. Not the hardware's CRC. */
static uint32_t frame_checksum(uint32_t addr, uint32_t samples)
{
	const volatile uint16_t *px = (const volatile uint16_t *)(uintptr_t)addr;
	uint32_t sum = 2166136261u;

	if (addr == 0) { /* nothing queued yet */
		return 0;
	}
	for (uint32_t i = 0; i < samples; i++) {
		sum = (sum ^ px[(i * PANEL_H / 16) * PANEL_W + i * PANEL_W / 16]) * 16777619u;
	}
	return sum;
}

static uint32_t frame_sum; /* of the frame being sent */

/* The deadline of frame n, in cycles before the flag that ends it. */
static int32_t deadline_of(uint32_t n)
{
	int64_t vary = (int64_t)VARY_NS * sys_clock_hw_cycles_per_sec() / (int64_t)NSEC_PER_SEC;
	int32_t base = (int32_t)(DEADLINE_LINES * ((int64_t)LINES_US(VTOTAL) *
				 sys_clock_hw_cycles_per_sec() / USEC_PER_SEC) / VTOTAL);

	return base + (int32_t)(vary * (n % VARY_PERIOD) / (VARY_PERIOD - 1));
}

/* Is the frame being sent one of every `every`-th ones? */
static bool fault_due(uint32_t every)
{
	return every != 0 && frame_no >= CONFIG_EMU_LATCH_FAULT_FROM &&
	       (frame_no - CONFIG_EMU_LATCH_FAULT_FROM) % every == 0;
}

/* In the middle of the frame, where CUR_BUF cannot change: the time this takes
 * would hide writes if it were spent next to a boundary. */
static void checksum_expiry(struct k_timer *timer)
{
	uint32_t samples = 16;

	ARG_UNUSED(timer);
	if (FAULTS) {
		if (VARY_NS != 0) {
			deadline = deadline_of(frame_no);
		}
		if (fault_due(CONFIG_EMU_LATCH_PARTIAL_EVERY)) {
			samples = 8;
			partials++;
		}
		if (fault_due(CONFIG_EMU_LATCH_UNDERFLOW_EVERY)) {
			underflows++;
			ctrl1_write(0, kELCDIF_TxFifoUnderflow);
		}
		frame_no++;
	}
	frame_sum = frame_checksum(REGS->CUR_BUF, samples);
}
static K_TIMER_DEFINE(checksum_timer, checksum_expiry, NULL);

/* Only with a negative deadline. Waits the last microseconds, if any. */
static void latch_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	while ((int32_t)(k_cycle_get_32() - (boundary_time - (uint32_t)deadline)) < 0) {
	}
	latch();
}
static K_TIMER_DEFINE(latch_timer, latch_expiry, NULL);

static void vsync_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	ctrl1_write(0, kELCDIF_VsyncEdge);
}
static K_TIMER_DEFINE(vsync_timer, vsync_expiry, NULL);

/* The boundary itself. It sets the flag last and in an interrupt of its own:
 * code that ran after the flag, such as the rest of the timer interrupt, would
 * delay the app's handler and its polling alike, which it could not notice. */
static void boundary_isr(const void *arg)
{
	ARG_UNUSED(arg);
	REGS->CRC_STAT = frame_sum;
	boundary_time = k_cycle_get_32();
	if (!LATCH_AFTER) {
		latch();
	}
	ctrl1_write(0, kELCDIF_CurFrameDone);
}

static void frame_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	NVIC_SetPendingIRQ(BOUNDARY_IRQ);
}
static K_TIMER_DEFINE(frame_timer, frame_expiry, NULL);

/* Starts a timer that runs once per frame, n lines after the frame-done flag. */
static void start_timer(struct k_timer *timer, uint32_t n)
{
	k_timer_start(timer, K_USEC(LINES_US(VTOTAL) + LINES_US(n)), K_USEC(LINES_US(VTOTAL)));
}

/* ---- The display driver ---- */

static const void *active_fb;
static display_event_cb_t callback;
static void *callback_data;
static uint32_t callback_mask;

static K_SEM_DEFINE(frame_sem, 0, 1);

/* The true time from the frame-done flag to the callback, for the comparison
 * with the app's irq_latency_ns. Printed when main has returned: until then
 * the app never lets a thread of this priority run. */
static uint32_t delay_min = UINT32_MAX, delay_max;

static void note_delay(uint32_t status)
{
	/* Before the callback, or with a VSYNC flag too, the flag may be old. */
	if (IS_ENABLED(CONFIG_EMU_LATCH_PRINT_DELAY) && callback != NULL &&
	    status == kELCDIF_CurFrameDone) {
		uint32_t d = k_cycle_get_32() - boundary_time;

		if (d < LINES_US(1) * (sys_clock_hw_cycles_per_sec() / USEC_PER_SEC)) {
			delay_min = MIN(delay_min, d);
			delay_max = MAX(delay_max, d);
		}
	}
}

#ifdef CONFIG_EMU_LATCH_PRINT_DELAY
static void print_delay(void *p1, void *p2, void *p3)
{
	const uint32_t ns = NSEC_PER_SEC / sys_clock_hw_cycles_per_sec();

	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	printk("EMU-DELAY flag_to_callback_ns_min=%u ns_max=%u\n", delay_min * ns, delay_max * ns);
}
K_THREAD_DEFINE(print_delay_thread, 1024, print_delay, NULL, NULL, NULL,
		K_LOWEST_APPLICATION_THREAD_PRIO, 0, 0);
#endif

#if FAULTS
/* What the simulation did, to compare with the app's own counts. */
static void print_faults(void *p1, void *p2, void *p3)
{
	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	printk("EMU-FAULTS frames=%u underflows=%u partial_frames=%u\n", frame_no, underflows,
	       partials);
}
K_THREAD_DEFINE(print_faults_thread, 1024, print_faults, NULL, NULL, NULL,
		K_LOWEST_APPLICATION_THREAD_PRIO, 0, 0);
#endif

static void sim_isr(const struct device *dev)
{
	static const struct {
		uint32_t flag, event;
	} order[] = {
		{kELCDIF_CurFrameDone, DISPLAY_EVENT_FRAME_DONE},
		{kELCDIF_VsyncEdge, DISPLAY_EVENT_VSYNC},
		{kELCDIF_TxFifoUnderflow, DISPLAY_EVENT_FIFO_UNDERFLOW},
	};
	uint32_t status = ELCDIF_GetInterruptStatus(REGS);

	ELCDIF_ClearInterruptStatus(REGS, status);
	if ((status & kELCDIF_CurFrameDone) != 0 && REGS->CUR_BUF == (uint32_t)active_fb) {
		ELCDIF_DisableInterrupts(REGS, kELCDIF_CurFrameDoneInterruptEnable);
		k_sem_give(&frame_sem);
	}
	if ((status & kELCDIF_TxFifoUnderflow) != 0) {
		ELCDIF_DisableInterrupts(REGS, kELCDIF_TxFifoUnderflowInterruptEnable);
	}
	if ((status & kELCDIF_VsyncEdge) != 0) {
		ELCDIF_DisableInterrupts(REGS, kELCDIF_VsyncEdgeInterruptEnable);
	}
	note_delay(status);
	for (size_t i = 0; callback != NULL && i < ARRAY_SIZE(order); i++) {
		if ((status & order[i].flag) != 0 && (callback_mask & order[i].event) != 0) {
			callback(dev, order[i].event, NULL, callback_data);
		}
	}
}

static int sim_write(const struct device *dev, const uint16_t x, const uint16_t y,
		     const struct display_buffer_descriptor *desc, const void *buf)
{
	ARG_UNUSED(dev);

	/* The app writes whole frames; the copy of partial ones is not simulated. */
	if (x != 0 || y != 0 || desc->width != PANEL_W || desc->height != PANEL_H ||
	    desc->pitch != PANEL_W || desc->buf_size < PANEL_W * PANEL_H * sizeof(uint16_t)) {
		return -ENOTSUP;
	}
	active_fb = buf;
	ELCDIF_SetNextBufferAddr(REGS, (uint32_t)buf);
	ELCDIF_EnableInterrupts(REGS, kELCDIF_CurFrameDoneInterruptEnable |
					      kELCDIF_VsyncEdgeInterruptEnable |
					      kELCDIF_TxFifoUnderflowInterruptEnable);
	k_sem_take(&frame_sem, K_FOREVER);
	return 0;
}

/* The real driver switches the backlight here; there is none. */
static int sim_blanking(const struct device *dev)
{
	ARG_UNUSED(dev);
	return 0;
}

static void sim_get_capabilities(const struct device *dev, struct display_capabilities *caps)
{
	ARG_UNUSED(dev);
	memset(caps, 0, sizeof(*caps));
	caps->x_resolution = PANEL_W;
	caps->y_resolution = PANEL_H;
	caps->supported_pixel_formats = PIXEL_FORMAT_RGB_565;
	caps->current_pixel_format = PIXEL_FORMAT_RGB_565;
	caps->current_orientation = DISPLAY_ORIENTATION_NORMAL;
	caps->supported_events = ALL_EVENTS;
}

static int sim_register_event_cb(const struct device *dev, display_event_cb_t cb, void *user_data,
				 uint32_t event_mask, bool in_isr, uint32_t *out_reg_handle)
{
	ARG_UNUSED(dev);
	if (out_reg_handle == NULL) {
		return -EINVAL;
	}
	if (callback != NULL) {
		return -EBUSY;
	}
	if (!in_isr) {
		return -ENOTSUP;
	}

	unsigned int key = irq_lock();

	callback = cb;
	callback_data = user_data;
	callback_mask = event_mask;
	irq_unlock(key);
	*out_reg_handle = 1;
	return 0;
}

static DEVICE_API(display, sim_api) = {
	.blanking_on = sim_blanking,
	.blanking_off = sim_blanking,
	.write = sim_write,
	.get_capabilities = sim_get_capabilities,
	.register_event_cb = sim_register_event_cb,
};

static int sim_init(const struct device *dev)
{
	int64_t frame_cycles = (int64_t)LINES_US(VTOTAL) * sys_clock_hw_cycles_per_sec() /
			       USEC_PER_SEC;

	ARG_UNUSED(dev);
	memset(REGS, 0, sizeof(*REGS));
	deadline = (int32_t)(DEADLINE_LINES * frame_cycles / VTOTAL);
	/* The answer, before the app starts to look for it. */
	printk("EMU-DEADLINE lines=%d ns_before_frame_done=%d max_changes=%d\n", DEADLINE_LINES,
	       (int)((int64_t)deadline * NSEC_PER_SEC / sys_clock_hw_cycles_per_sec()),
	       CONFIG_EMU_LATCH_MAX_CHANGES);

	if (VARY_NS != 0) {
		int64_t hz = sys_clock_hw_cycles_per_sec();

		printk("EMU-VARY period_frames=%d ns_before_frame_done=%d to %d\n", VARY_PERIOD,
		       (int)(deadline_of(0) * (int64_t)NSEC_PER_SEC / hz),
		       (int)(deadline_of(VARY_PERIOD - 1) * (int64_t)NSEC_PER_SEC / hz));
	}

	IRQ_CONNECT(LCDIF_IRQ, DT_IRQ(LCDIF_NODE, priority), sim_isr,
		    DEVICE_DT_GET(LCDIF_NODE), 0);
	irq_enable(LCDIF_IRQ);
	IRQ_CONNECT(BOUNDARY_IRQ, BOUNDARY_PRIORITY, boundary_isr, NULL, 0);
	irq_enable(BOUNDARY_IRQ);
	start_timer(&frame_timer, 0);
	start_timer(&vsync_timer, DT_PROP(TIMING_NODE, vfront_porch));
	start_timer(&checksum_timer, VTOTAL * 3 / 4);
	if (LATCH_AFTER) {
		start_timer(&latch_timer, -DEADLINE_LINES);
	}
	return 0;
}

DEVICE_DT_DEFINE(LCDIF_NODE, sim_init, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, &sim_api);

/* The panel controller: the app only asks whether it is ready. */
DEVICE_DT_DEFINE(DT_COMPAT_GET_ANY_STATUS_OKAY(himax_hx8394), NULL, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, NULL);
