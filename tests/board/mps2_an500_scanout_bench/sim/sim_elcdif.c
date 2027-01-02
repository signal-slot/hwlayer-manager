/*
 * A simulated eLCDIF that can be started and stopped, its Zephyr display driver
 * and a panel node, for ../rt1170_scanout_bench/src/main.c under QEMU. It shows
 * nothing and reads its frame buffer only at 16 places, so it slows nothing down.
 * Adapted from ../../mps2_an500_latch_probe/sim/sim_elcdif.c.
 *
 * THE BEHAVIOUR IS AN INPUT OF THIS FILE, not knowledge about the hardware:
 * - A start (RUN and DOTCLK_MODE set) begins a frame. Each frame takes the
 *   period of the devicetree timing at EMU_LCDIF_HZ. At its end CRC_STAT gets a
 *   checksum of the buffer in CUR_BUF, CUR_BUF takes NEXT_BUF and the frame-done
 *   flag sets. The VSYNC flag follows after the vertical front porch.
 * - A stop (DOTCLK_MODE cleared) lets the frame in progress end as usual. Then
 *   RUN clears and no further frame begins.
 * - CONFIG_EMU_SCANOUT_FAULT_* breaks one of these rules;
 *   CONFIG_EMU_SCANOUT_UNDERFLOW_EVERY sets the underflow flag in some frames.
 *
 * The app keeps the controller's interrupt off in the NVIC and polls the flags,
 * so there is no handler here.
 */
#include <errno.h>
#include <string.h>

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/display.h>
#include <zephyr/irq.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <fsl_clock.h>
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
#define LINES_US(n) DIV_ROUND_CLOSEST((uint64_t)(n) * HTOTAL * USEC_PER_SEC, EMU_LCDIF_HZ)

#define REGS   ((LCDIF_Type *)DT_REG_ADDR(LCDIF_NODE))
#define ACTIVE (LCDIF_CTRL_RUN_MASK | LCDIF_CTRL_DOTCLK_MODE_MASK)

/* What happened, apart from what the app sees. */
static uint32_t starts, stops, frames, underflows;

/* ---- The controller ---- */

static void change(volatile uint32_t *reg, uint32_t clear, uint32_t set)
{
	unsigned int key = irq_lock();

	*reg = (*reg & ~clear) | set;
	irq_unlock(key);
}

void ELCDIF_EnableInterrupts(LCDIF_Type *base, uint32_t mask)
{
	change(&base->CTRL1, 0, mask);
}

void ELCDIF_ClearInterruptStatus(LCDIF_Type *base, uint32_t mask)
{
	change(&base->CTRL1, mask, 0);
}

/* Acts on a store to CTRL_CLR. It starts again if the store has not come yet. */
static void ctrl_clr_expiry(struct k_timer *timer)
{
	uint32_t mask = REGS->ctrl_clr_ram[0];

	if (mask == 0) {
		k_timer_start(timer, K_USEC(1), K_NO_WAIT);
		return;
	}
	REGS->ctrl_clr_ram[0] = 0;
	change(&REGS->CTRL, mask, 0);
}
static K_TIMER_DEFINE(ctrl_clr_timer, ctrl_clr_expiry, NULL);

uint32_t emu_ctrl_clr_touched(void)
{
	k_timer_start(&ctrl_clr_timer, K_USEC(1), K_NO_WAIT);
	return 0;
}

/* Of 16 pixels on the diagonal: little emulated time. Not the hardware's CRC. */
static uint32_t frame_checksum(uint32_t addr)
{
	const volatile uint8_t *bytes = (const volatile uint8_t *)(uintptr_t)addr;
	uint32_t px_bytes = IS_ENABLED(CONFIG_SCANOUT_BENCH_SCAN_XRGB8888) ? 4u : 2u;
	uint32_t sum = 2166136261u;

	for (uint32_t i = 0; i < 16u; i++) {
		uint32_t at = (i * PANEL_H / 16u * PANEL_W + i * PANEL_W / 16u) * px_bytes;

		sum = (sum ^ (bytes[at] | bytes[at + 1u] << 8)) * 16777619u;
	}
	return sum;
}

static void vsync_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	change(&REGS->CTRL1, 0, kELCDIF_VsyncEdge);
}
static K_TIMER_DEFINE(vsync_timer, vsync_expiry, NULL);

static void underflow_expiry(struct k_timer *timer)
{
	ARG_UNUSED(timer);
	underflows++;
	change(&REGS->CTRL1, 0, kELCDIF_TxFifoUnderflow);
}
static K_TIMER_DEFINE(underflow_timer, underflow_expiry, NULL);

static void begin_frame(void)
{
	if (CONFIG_EMU_SCANOUT_UNDERFLOW_EVERY != 0 &&
	    (frames + 1u) % MAX(CONFIG_EMU_SCANOUT_UNDERFLOW_EVERY, 1) == 0) {
		k_timer_start(&underflow_timer, K_USEC(LINES_US(VTOTAL / 2)), K_NO_WAIT);
	}
}

static void frame_expiry(struct k_timer *timer)
{
	if (IS_ENABLED(CONFIG_EMU_SCANOUT_FAULT_NO_FRAMES)) {
		return;
	}
	frames++;
	REGS->CRC_STAT = frame_checksum(REGS->CUR_BUF);
	REGS->CUR_BUF = REGS->NEXT_BUF;
	if ((REGS->CTRL & ACTIVE) == LCDIF_CTRL_RUN_MASK &&
	    !IS_ENABLED(CONFIG_EMU_SCANOUT_FAULT_NEVER_STOPS)) {
		stops++;
		change(&REGS->CTRL, LCDIF_CTRL_RUN_MASK, 0);
		if (!IS_ENABLED(CONFIG_EMU_SCANOUT_FAULT_FRAMES_AFTER_STOP)) {
			k_timer_stop(timer);
		}
	} else {
		begin_frame();
	}
	k_timer_start(&vsync_timer, K_USEC(LINES_US(DT_PROP(TIMING_NODE, vfront_porch))),
		      K_NO_WAIT);
	change(&REGS->CTRL1, 0, kELCDIF_CurFrameDone);
}
static K_TIMER_DEFINE(frame_timer, frame_expiry, NULL);

void ELCDIF_RgbModeStart(LCDIF_Type *base)
{
	starts++;
	change(&base->CTRL, 0, ACTIVE);
	begin_frame();
	k_timer_start(&frame_timer, K_USEC(LINES_US(VTOTAL)), K_USEC(LINES_US(VTOTAL)));
}

/* ---- The display driver, as far as the app uses it ---- */

static enum display_pixel_format format = PIXEL_FORMAT_RGB_565; /* the overlay's */

static int sim_set_pixel_format(const struct device *dev, const enum display_pixel_format wanted)
{
	ARG_UNUSED(dev);
	if (wanted != PIXEL_FORMAT_RGB_565 && wanted != PIXEL_FORMAT_XRGB_8888) {
		return -ENOTSUP;
	}
	format = wanted;
	return 0;
}

/* The real driver switches the backlight here; there is none. */
static int sim_blanking(const struct device *dev)
{
	ARG_UNUSED(dev);
	return 0;
}

/* The app must not call it: the real one would wait for a frame for ever. */
static int sim_write(const struct device *dev, const uint16_t x, const uint16_t y,
		     const struct display_buffer_descriptor *desc, const void *buf)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(x);
	ARG_UNUSED(y);
	ARG_UNUSED(desc);
	ARG_UNUSED(buf);
	return -ENOTSUP;
}

static void sim_get_capabilities(const struct device *dev, struct display_capabilities *caps)
{
	ARG_UNUSED(dev);
	memset(caps, 0, sizeof(*caps));
	caps->x_resolution = PANEL_W;
	caps->y_resolution = PANEL_H;
	caps->supported_pixel_formats = PIXEL_FORMAT_RGB_565 | PIXEL_FORMAT_XRGB_8888;
	caps->current_pixel_format = format;
	caps->current_orientation = DISPLAY_ORIENTATION_NORMAL;
}

static DEVICE_API(display, sim_api) = {
	.blanking_on = sim_blanking,
	.blanking_off = sim_blanking,
	.write = sim_write,
	.get_capabilities = sim_get_capabilities,
	.set_pixel_format = sim_set_pixel_format,
};

static int sim_init(const struct device *dev)
{
	ARG_UNUSED(dev);
	memset(REGS, 0, sizeof(*REGS));
	REGS->CTRL2 = 0xEEEE0007u; /* fake, like the SEMC values of shim/fsl_clock.h */
	printk("EMU-SCANOUT fault=%s underflow_every=%d frame_us=%u\n",
	       IS_ENABLED(CONFIG_EMU_SCANOUT_FAULT_NEVER_STOPS)         ? "never_stops"
	       : IS_ENABLED(CONFIG_EMU_SCANOUT_FAULT_FRAMES_AFTER_STOP) ? "frames_after_stop"
	       : IS_ENABLED(CONFIG_EMU_SCANOUT_FAULT_NO_FRAMES)         ? "no_frames"
									: "none",
	       CONFIG_EMU_SCANOUT_UNDERFLOW_EVERY, (uint32_t)LINES_US(VTOTAL));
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
	printk("EMU-SCANOUT-TRUTH starts=%u stops=%u frames=%u underflows=%u\n", starts, stops,
	       frames, underflows);
}
K_THREAD_DEFINE(print_truth_thread, 1024, print_truth, NULL, NULL, NULL,
		K_LOWEST_APPLICATION_THREAD_PRIO, 0, 0);
