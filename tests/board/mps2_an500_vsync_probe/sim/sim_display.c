/*
 * A simulated display behind the eLCDIF and panel nodes of the overlay, for
 * ../rt1170_vsync_probe/src/main.c under QEMU. It shows nothing and reads no
 * pixel. It follows what docs/rt1170-elcdif-latch-source.md section 2 says of
 * Zephyr's drivers/display/display_mcux_elcdif.c, as far as the app can see:
 *
 * - The display runs from its init. Once per frame period of the devicetree
 *   timing it latches the queued buffer and sets the frame-done flag; the
 *   VSYNC flag follows after the vertical front porch. With
 *   CONFIG_EMU_VSYNC_ALTERNATE_US, every second frame is that much longer.
 * - A flag latches whether or not its interrupt is enabled.
 * - display_write queues the buffer, enables the interrupts and blocks until a
 *   frame-done with that buffer latched. The handler turns each interrupt off
 *   again after its event, then calls the callback, in interrupt context.
 *
 * That the buffer is latched exactly at frame-done is a choice made here. The
 * source of the real driver does not say when the hardware does it.
 */
#include <errno.h>
#include <string.h>

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/irq.h>
#include <zephyr/kernel.h>
#include <cmsis_core.h>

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

#define LCDIF_IRQ  DT_IRQN(LCDIF_NODE)
#define ALL_EVENTS (DISPLAY_EVENT_FRAME_DONE | DISPLAY_EVENT_VSYNC | DISPLAY_EVENT_FIFO_UNDERFLOW)

/* For the two faults that begin in the middle of the run. */
#define FAULT_AFTER_FRAMES 100u

static uint32_t flags;           /* events that happened, not yet handled */
static uint32_t enabled;         /* events that raise the interrupt */
static const void *queued;       /* the buffer display_write gave last */
static const void *scanned;      /* the buffer latched at the last boundary */
static uint32_t frames_reported; /* frame-done events given to the callback */

static display_event_cb_t callback;
static void *callback_data;
static uint32_t callback_mask;

static K_SEM_DEFINE(frame_sem, 0, 1);

/* Raises the interrupt if an enabled flag is set. */
static void update_irq(void)
{
	if ((flags & enabled) != 0) {
		NVIC_SetPendingIRQ(LCDIF_IRQ);
	}
}

static void vsync_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	flags |= DISPLAY_EVENT_VSYNC;
	update_irq();
}
static K_TIMER_DEFINE(vsync_timer, vsync_expiry, NULL);

static void frame_expiry(struct k_timer *timer)
{
	if (IS_ENABLED(CONFIG_EMU_VSYNC_FAULT_EVENTS_STOP) &&
	    frames_reported >= FAULT_AFTER_FRAMES) {
		k_timer_stop(timer);
		return;
	}
	if (CONFIG_EMU_VSYNC_ALTERNATE_US > 0) {
		static bool longer;

		longer = !longer;
		k_timer_start(timer,
			      K_USEC(LINES_US(VTOTAL) + (longer ? CONFIG_EMU_VSYNC_ALTERNATE_US : 0)),
			      K_NO_WAIT);
	}
	scanned = queued;
	flags |= DISPLAY_EVENT_FRAME_DONE;
	update_irq();
	k_timer_start(&vsync_timer, K_USEC(LINES_US(DT_PROP(TIMING_NODE, vfront_porch))),
		      K_NO_WAIT);
}
static K_TIMER_DEFINE(frame_timer, frame_expiry, NULL);

static void sim_isr(const struct device *dev)
{
	unsigned int key = irq_lock();
	uint32_t status = flags;

	flags = 0;
	if ((status & DISPLAY_EVENT_FRAME_DONE) != 0 && scanned == queued) {
		enabled &= ~DISPLAY_EVENT_FRAME_DONE;
		k_sem_give(&frame_sem);
	}
	enabled &= ~(status & DISPLAY_EVENT_VSYNC);
	irq_unlock(key);

	if (callback == NULL) {
		return;
	}
	if ((status & callback_mask & DISPLAY_EVENT_FRAME_DONE) != 0) {
		frames_reported++;
		callback(dev, DISPLAY_EVENT_FRAME_DONE, NULL, callback_data);
	}
	if ((status & callback_mask & DISPLAY_EVENT_VSYNC) != 0) {
		callback(dev, DISPLAY_EVENT_VSYNC, NULL, callback_data);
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
	if (IS_ENABLED(CONFIG_EMU_VSYNC_FAULT_WRITE_ERROR) &&
	    frames_reported >= FAULT_AFTER_FRAMES) {
		return -EIO;
	}

	unsigned int key = irq_lock();

	queued = buf;
	enabled = ALL_EVENTS;
	update_irq();
	irq_unlock(key);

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

static int sim_unregister_event_cb(const struct device *dev, uint32_t reg_handle)
{
	ARG_UNUSED(dev);
	if (reg_handle != 1) {
		return -EINVAL;
	}
	if (callback == NULL) {
		return -EPERM;
	}
	callback = NULL;
	return 0;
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
	if (IS_ENABLED(CONFIG_EMU_VSYNC_FAULT_NOT_READY)) {
		return -EIO;
	}
	IRQ_CONNECT(LCDIF_IRQ, DT_IRQ(LCDIF_NODE, priority), sim_isr,
		    DEVICE_DT_GET(LCDIF_NODE), 0);
	irq_enable(LCDIF_IRQ);
	k_timer_start(&frame_timer, K_USEC(LINES_US(VTOTAL)), K_USEC(LINES_US(VTOTAL)));
	return 0;
}

DEVICE_DT_DEFINE(LCDIF_NODE, sim_init, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, &sim_api);

/* The panel controller: the app only asks whether it is ready. */
DEVICE_DT_DEFINE(DT_COMPAT_GET_ANY_STATUS_OKAY(himax_hx8394), NULL, NULL, NULL, NULL, POST_KERNEL,
		 CONFIG_DISPLAY_INIT_PRIORITY, NULL);
