/*
 * A simulated eLCDIF, its Zephyr display driver and a panel node, for
 * ../rt1170_elcdif_underflow_probe/src/main.c under QEMU. It shows nothing.
 * Adapted from ../../mps2_an500_latch_probe/sim/sim_elcdif.c.
 *
 * THE BEHAVIOUR IS AN INPUT OF THIS FILE (../Kconfig), not knowledge about the
 * hardware: the source of the real driver does not settle it
 * (docs/rt1170-elcdif-latch-source.md section 6).
 *
 * The controller, played by timers and an interrupt above the driver's:
 * - It starts at the first display_write, as with CONFIG_MCUX_ELCDIF_FB_NUM=0.
 * - Once per frame period of the devicetree timing CUR_BUF takes NEXT_BUF, then
 *   the frame-done flag is set; if its interrupt is off, only with
 *   CONFIG_EMU_UF_FLAG_WHILE_OFF. The VSYNC flag follows after the vertical
 *   front porch.
 * - The underflow flag is set at the configured frames, and by the app's store
 *   to CTRL1_SET as CONFIG_EMU_UF_INJECTION_* says.
 * - The interrupt line is level-sensitive: raised while an enabled flag is set.
 *
 * The driver follows Zephyr v4.5.0's drivers/display/display_mcux_elcdif.c
 * (mcux_elcdif_write and mcux_elcdif_isr) in the order of its register accesses,
 * and calls an event callback where that handler does, after them. Only the
 * underflow event is simulated.
 *
 * What really happened is recorded here, apart from what the app can see, and
 * printed as EMU-UF lines after the app has ended.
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
#include <fsl_cache.h>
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

#define REGS      ((LCDIF_Type *)DT_REG_ADDR(LCDIF_NODE))
#define LCDIF_IRQ DT_IRQN(LCDIF_NODE)
/* Used by no device of Zephyr's mps2/an500; more urgent than LCDIF_IRQ. */
#define BOUNDARY_IRQ      30
#define BOUNDARY_PRIORITY 1

#define VS     LCDIF_CTRL1_VSYNC_EDGE_IRQ_MASK
#define FD     LCDIF_CTRL1_CUR_FRAME_DONE_IRQ_MASK
#define UF     LCDIF_CTRL1_UNDERFLOW_IRQ_MASK
#define FLAGS  (VS | FD | UF)
#define EN(f)  ((f) << 4) /* from a flag to its enable bit */

/* ---- The record of what happened ---- */

enum where { OUTSIDE, IN_CLEAN, IN_WAIT };
static const char *const where_name[] = {"between_writes", "in_clean", "in_wait"};

static enum where where; /* of the caller, in or out of display_write */
static uint32_t frame;   /* frame-done events so far */
static uint32_t writes;  /* display_write calls entered */

/* One natural underflow. */
static struct {
	uint32_t frame, write;
	enum where where;
	bool fd, old_give;
} events[MAX(CONFIG_EMU_UF_NATURAL_COUNT, 1)];
static uint32_t events_n;
static bool natural_flag; /* the underflow flag now set is events[events_n - 1] */

/* Writes that took a count given before their take, as runs of write numbers. */
static struct {
	uint32_t first, last;
} old_runs[128];
static uint32_t old_runs_n, old_n, injections, injections_given;

static void note_old_count(void)
{
	old_n++;
	if (old_runs_n > 0 && old_runs[old_runs_n - 1].last + 1 == writes) {
		old_runs[old_runs_n - 1].last = writes;
	} else if (old_runs_n < ARRAY_SIZE(old_runs)) {
		old_runs[old_runs_n].first = old_runs[old_runs_n].last = writes;
		old_runs_n++;
	}
}

/* ---- The controller ---- */

/* Flags that are set but raise no interrupt (..._INJECTION_FLAG_ONLY). */
static uint32_t silent;

static void ctrl1_write(uint32_t clear, uint32_t set)
{
	unsigned int key = irq_lock();
	uint32_t v = (REGS->ctrl1_ram[0] & ~clear) | set;

	REGS->ctrl1_ram[0] = v;
	silent &= v;
	if ((EN(v & FLAGS & ~silent) & v) != 0) {
		NVIC_SetPendingIRQ(LCDIF_IRQ);
	}
	irq_unlock(key);
	/* A raised interrupt is taken before the caller goes on. */
	__DSB();
	__ISB();
}

uint32_t emu_ctrl1_sync(void)
{
	unsigned int key = irq_lock();
	uint32_t set = REGS->CTRL1_SET & UF; /* the only bit the app stores */

	REGS->CTRL1_SET = 0;
	irq_unlock(key);
	if (set != 0) {
		injections++;
		if (IS_ENABLED(CONFIG_EMU_UF_INJECTION_IRQ)) {
			ctrl1_write(0, UF);
		} else if (IS_ENABLED(CONFIG_EMU_UF_INJECTION_FLAG_ONLY)) {
			key = irq_lock();
			silent |= UF;
			ctrl1_write(0, UF);
			irq_unlock(key);
		}
	}
	return 0;
}

static void underflow_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	events[events_n].frame = frame;
	events[events_n].write = writes;
	events[events_n].where = where;
	events[events_n].fd = (REGS->ctrl1_ram[0] & FD) != 0;
	events_n++;
	natural_flag = true;
	silent &= ~UF;
	ctrl1_write(0, UF);
}
static K_TIMER_DEFINE(underflow_timer, underflow_expiry, NULL);

static void vsync_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	ctrl1_write(0, VS);
}
static K_TIMER_DEFINE(vsync_timer, vsync_expiry, NULL);

/* The boundary itself. It sets the flag last and in an interrupt of its own:
 * code that ran after the flag, such as the rest of the timer interrupt, would
 * delay the driver's handler. */
static void boundary_isr(const void *arg)
{
	ARG_UNUSED(arg);
	REGS->CUR_BUF = REGS->NEXT_BUF;
	if (IS_ENABLED(CONFIG_EMU_UF_FLAG_WHILE_OFF) || (REGS->ctrl1_ram[0] & EN(FD)) != 0) {
		ctrl1_write(0, FD);
	}
}

static void frame_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	frame++;
	if (events_n < CONFIG_EMU_UF_NATURAL_COUNT &&
	    frame == CONFIG_EMU_UF_NATURAL_FIRST + events_n * CONFIG_EMU_UF_NATURAL_EVERY) {
		k_timer_start(&underflow_timer, K_USEC(CONFIG_EMU_UF_NATURAL_US), K_NO_WAIT);
	}
	NVIC_SetPendingIRQ(BOUNDARY_IRQ);
}
static K_TIMER_DEFINE(frame_timer, frame_expiry, NULL);

static void start_controller(void)
{
	const k_timeout_t period = K_USEC(LINES_US(VTOTAL));

	k_timer_start(&frame_timer, period, period);
	k_timer_start(&vsync_timer,
		      K_USEC(LINES_US(VTOTAL) + LINES_US(DT_PROP(TIMING_NODE, vfront_porch))),
		      period);
}

/* ---- The display driver ---- */

static const void *active_fb;
static bool running;
static K_SEM_DEFINE(frame_sem, 0, 1);
static K_SEM_DEFINE(cb_sem, 1, 1);
static display_event_cb_t event_cb;
static void *event_user_data;

/* Spends the time only. Interrupts stay on, as during the real loop. */
void DCACHE_CleanByRange(uint32_t address, uint32_t size_byte)
{
	uint32_t start = k_cycle_get_32();
	uint32_t length = CONFIG_EMU_UF_CLEAN_US *
			  (sys_clock_hw_cycles_per_sec() / USEC_PER_SEC);

	ARG_UNUSED(address);
	ARG_UNUSED(size_byte);
	while (k_cycle_get_32() - start < length) {
	}
}

static void sim_isr(const void *arg)
{
	uint32_t status = REGS->ctrl1_ram[0] & FLAGS;

	ARG_UNUSED(arg);
	ctrl1_write(status, 0);
	if ((status & FD) != 0 && REGS->CUR_BUF == (uint32_t)active_fb) {
		ctrl1_write(EN(FD), 0);
		if ((status & UF) != 0 && where != IN_WAIT) {
			if (natural_flag) {
				events[events_n - 1].old_give = true;
			} else {
				injections_given++;
			}
		}
		k_sem_give(&frame_sem);
	}
	if ((status & UF) != 0) {
		natural_flag = false;
		ctrl1_write(EN(UF), 0);
	}
	if ((status & VS) != 0) {
		ctrl1_write(EN(VS), 0);
	}
	/* As the driver: no callback while one is being registered or removed. */
	if (k_sem_take(&cb_sem, K_NO_WAIT) == 0) {
		if (event_cb != NULL && (status & UF) != 0) {
			event_cb(DEVICE_DT_GET(LCDIF_NODE), DISPLAY_EVENT_FIFO_UNDERFLOW, NULL,
				 event_user_data);
		}
		k_sem_give(&cb_sem);
	}
}

static int sim_register_event_cb(const struct device *dev, display_event_cb_t cb, void *user_data,
				 uint32_t event_mask, bool in_isr, uint32_t *out_reg_handle)
{
	int rc = 0;

	ARG_UNUSED(dev);
	ARG_UNUSED(event_mask); /* display.h lets only the supported event through */
	k_sem_take(&cb_sem, K_FOREVER);
	if (out_reg_handle == NULL) {
		rc = -EINVAL;
	} else if (event_cb != NULL) {
		rc = -EBUSY;
	} else if (!in_isr) {
		rc = -ENOTSUP;
	} else {
		*out_reg_handle = 1;
		event_user_data = user_data;
		event_cb = cb;
	}
	k_sem_give(&cb_sem);
	return rc;
}

static int sim_unregister_event_cb(const struct device *dev, uint32_t reg_handle)
{
	int rc = 0;

	ARG_UNUSED(dev);
	k_sem_take(&cb_sem, K_FOREVER);
	if (reg_handle != 1) {
		rc = -EINVAL;
	} else if (event_cb == NULL) {
		rc = -EPERM;
	} else {
		event_cb = NULL;
	}
	k_sem_give(&cb_sem);
	return rc;
}

static int sim_write(const struct device *dev, const uint16_t x, const uint16_t y,
		     const struct display_buffer_descriptor *desc, const void *buf)
{
	ARG_UNUSED(dev);

	/* As the driver without buffers of its own: whole frames only. */
	if (x != 0 || y != 0 || desc->width != PANEL_W || desc->height != PANEL_H ||
	    desc->pitch != PANEL_W) {
		return -ENOTSUP;
	}
	writes++;
	where = IN_CLEAN;
	active_fb = buf;
	DCACHE_CleanByRange((uint32_t)buf, desc->buf_size);
	REGS->NEXT_BUF = (uint32_t)buf;
	if (!running) {
		start_controller();
		running = true;
	}
	if (k_sem_count_get(&frame_sem) != 0) {
		note_old_count();
	}
	where = IN_WAIT;
	ctrl1_write(0, EN(FD) | EN(VS) | EN(UF));
	k_sem_take(&frame_sem, K_FOREVER);
	where = OUTSIDE;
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
	caps->supported_events = DISPLAY_EVENT_FIFO_UNDERFLOW;
}

static DEVICE_API(display, sim_api) = {
	.blanking_on = sim_blanking,
	.blanking_off = sim_blanking,
	.write = sim_write,
	.get_capabilities = sim_get_capabilities,
	.register_event_cb = sim_register_event_cb,
	.unregister_event_cb = sim_unregister_event_cb,
};

static int sim_init(const struct device *dev)
{
	ARG_UNUSED(dev);
	memset(REGS, 0, sizeof(*REGS));
	/* The settings, before the app starts to look for them. */
	printk("EMU-UF-SETUP flag_while_off=%d injection=%s natural_count=%d natural_first=%d "
	       "natural_every=%d natural_us=%d clean_us=%d\n",
	       IS_ENABLED(CONFIG_EMU_UF_FLAG_WHILE_OFF),
	       IS_ENABLED(CONFIG_EMU_UF_INJECTION_IRQ)         ? "irq"
	       : IS_ENABLED(CONFIG_EMU_UF_INJECTION_FLAG_ONLY) ? "flag_only"
							       : "ignored",
	       CONFIG_EMU_UF_NATURAL_COUNT, CONFIG_EMU_UF_NATURAL_FIRST,
	       CONFIG_EMU_UF_NATURAL_EVERY, CONFIG_EMU_UF_NATURAL_US, CONFIG_EMU_UF_CLEAN_US);

	IRQ_CONNECT(LCDIF_IRQ, DT_IRQ(LCDIF_NODE, priority), sim_isr, NULL, 0);
	irq_enable(LCDIF_IRQ);
	IRQ_CONNECT(BOUNDARY_IRQ, BOUNDARY_PRIORITY, boundary_isr, NULL, 0);
	irq_enable(BOUNDARY_IRQ);
	return 0;
}

DEVICE_DT_DEFINE(LCDIF_NODE, sim_init, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, &sim_api);

/* The panel controller: the app only asks whether it is ready. */
DEVICE_DT_DEFINE(DT_COMPAT_GET_ANY_STATUS_OKAY(himax_hx8394), NULL, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, NULL);

/* Runs when main has returned: until then the app never lets a thread of this
 * priority run. */
static void print_truth(void *p1, void *p2, void *p3)
{
	ARG_UNUSED(p1);
	ARG_UNUSED(p2);
	ARG_UNUSED(p3);
	printk("EMU-UF-TRUTH frames=%u writes=%u old_count_writes=%u injections=%u "
	       "injections_that_left_a_count=%u natural=%u\n",
	       frame, writes, old_n, injections, injections_given, events_n);
	for (uint32_t i = 0; i < events_n; i++) {
		printk("EMU-UF-EVENT frame=%u write=%u %s frame_done_pending=%d left_a_count=%d\n",
		       events[i].frame, events[i].write, where_name[events[i].where], events[i].fd,
		       events[i].old_give);
	}
	for (uint32_t i = 0; i < old_runs_n; i++) {
		printk("EMU-UF-OLD-COUNT writes=%u..%u\n", old_runs[i].first, old_runs[i].last);
	}
	printk("EMU-UF-END\n");
}
K_THREAD_DEFINE(print_truth_thread, 1024, print_truth, NULL, NULL, NULL,
		K_LOWEST_APPLICATION_THREAD_PRIO, 0, 0);
