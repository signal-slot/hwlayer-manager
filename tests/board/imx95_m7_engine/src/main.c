/*
 * The composition engine's planner on the i.MX95 Cortex-M7 under Zephyr.
 *
 * Links libcomposition_engine.a (composition-ffi-staticlib, built for
 * thumbv7em-none-eabihf) through crates/composition-ffi/include/
 * composition_engine.h and presents a few fixed scenes to a backend that
 * describes what the stock Zephyr DPU driver (display_socionext_dpu.c)
 * offers: one framebuffer plane, no scaling, no plane alpha, no rotation
 * (docs/platform-capabilities.md, "i.MX95, Zephyr"; read from source, not
 * measured). The backend never touches the display: check accepts every
 * assignment the planner proposes, commit prints the plan and reports the
 * latch at once.
 *
 * Each scene prints its plan or the reason it could not be planned, and the
 * program ends with "RESULT: PASS" if every scene behaved as expected.
 *
 * Log path. Every line goes to the console with printk (the board's console
 * UART) and is also kept in a log buffer. When the image has the Linux
 * remoteproc resource table (CONFIG_OPENAMP_RSC_TABLE, set for the i.MX95 M7
 * in boards/imx95_evk_mimx9596_m7.conf), the program then announces one
 * rpmsg endpoint named "rpmsg-tty" and answers every message from Linux with
 * the whole log. The M7 cannot send first: it learns the Linux address only
 * from the first message. So on Linux, write a line to the rpmsg tty and
 * then read it. The rpmsg set-up is the one of tests/board/imx95_m7, which
 * follows upstream Zephyr's samples/subsys/ipc/openamp_rsc_table/src/
 * main_remote.c (Apache-2.0, Copyright (c) 2020 STMicroelectronics).
 *
 * Verdict lines for candidate B of docs/imx95-m7-reduced-scope.md (section 4):
 *
 *   M7E: engine start ok abi=<n>
 *       after CE_ABI_CHECK() and ce_engine_init() succeeded. The header has
 *       no ABI version number, so <n> is the ce_abi_check() result: 1 means
 *       the header and the library agree on every structure size.
 *   M7E: plan <output> <plane> <buffer> <x> <y> <w> <h>
 *       one per assignment the fake backend commits; x y w h is the
 *       destination rectangle on the output.
 *   M7E: backend=fake events=<n>
 *       at the end; n is the number of backend events the fake reported.
 *       They are all synthetic Latched events: nothing was scanned out.
 *   M7E: verdict B FAIL <reason>
 *       printed by the M7 when it can tell: "no-start" (ABI check, engine
 *       or buffer set-up failed) or "self-check" (a scene did not behave as
 *       this program expects).
 *   M7E: verdict B PASS plan-equal=yes
 *       never printed by the M7. The host writes it after the M7's plan
 *       lines match the host plan of the same scenes (composition-fake).
 *       The other FAIL reasons of the doc ("no log", "plan mismatch") are
 *       host-side as well.
 */
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <inttypes.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifdef CONFIG_OPENAMP_RSC_TABLE
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/ipm.h>
#include <openamp/open_amp.h>
#include <metal/io.h>
#include <metal/sys.h>
#include <addr_translation.h>
#include <resource_table.h>
#endif

#include "composition_engine.h"

#define LOG_TAG "hwlm-imx95-m7-engine"

/*
 * Copy of every line printed, for the rpmsg log. The full run is about
 * 2.5 KiB of text; 8 KiB leaves room. If it still overflows, the copy keeps
 * the start and ends with a truncation note (the console gets every line).
 */
static char log_buf[8192];
static size_t log_len;
static bool log_truncated;

static const char log_trunc_note[] = LOG_TAG ": log truncated\n";

static void log_keep(const char *text, size_t len)
{
	const size_t room = sizeof(log_buf) - sizeof(log_trunc_note) - log_len;

	if (log_truncated) {
		return;
	}
	if (len > room) {
		memcpy(&log_buf[log_len], log_trunc_note, sizeof(log_trunc_note) - 1);
		log_len += sizeof(log_trunc_note) - 1;
		log_truncated = true;
		return;
	}
	memcpy(&log_buf[log_len], text, len);
	log_len += len;
}

/* printk to the console, and a copy into the log buffer. */
static void out(const char *fmt, ...)
{
	char line[256];
	va_list ap;
	int n;

	va_start(ap, fmt);
	n = vsnprintf(line, sizeof(line), fmt, ap);
	va_end(ap);
	if (n < 0) {
		return;
	}
	printk("%s", line);
	/* vsnprintf returns the untruncated length; keep what was stored. */
	log_keep(line, MIN((size_t)n, sizeof(line) - 1));
}

/* Not in the header: DRM's RGB888 (packed 24 bit). */
#define APP_FORMAT_RGB888 CE_FOURCC('R', 'G', '2', '4')

/*
 * The output size is the Toradex 10.1" LVDS panel of the Verdin iMX95
 * setup (1280x800). Nothing here depends on it except the scenes.
 */
enum { OUT_ID = 0, OUT_W = 1280, OUT_H = 800 };
enum { PLANE_FB = 0 };
enum { BUF_UI = 1, BUF_VIDEO = 2, BUF_SMALL = 3 };

struct fb_backend {
	bool latched;
	uint64_t latched_submission;
	unsigned int checks;
	unsigned int commits;
	unsigned int events;
	size_t last_count;
};

static void fb_capabilities(void *ctx, ce_capabilities *out_caps)
{
	(void)ctx;
	out_caps->output_count = 1;
	out_caps->outputs[0] = (ce_output_caps){
		.id = OUT_ID, .width = OUT_W, .height = OUT_H, .refresh_mhz = 0,
	};
	out_caps->plane_count = 1;
	out_caps->planes[0] = (ce_plane_caps){
		.id = PLANE_FB,
		.kind = CE_PLANE_PRIMARY,
		.outputs = 1u << 0,
		.format_count = 3,
		.can_scale = 0,
		.plane_alpha = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
		.transforms = 1u << CE_TRANSFORM_NORMAL,
		.zpos_min = 0,
		.zpos_max = 0,
		.zpos_mutable = 0,
		/* The framebuffer is the whole panel (inferred from the driver). */
		.full_output_only = 1,
	};
	out_caps->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_RGB565 };
	out_caps->planes[0].formats[1] = (ce_format){ CE_MODIFIER_LINEAR, APP_FORMAT_RGB888 };
	out_caps->planes[0].formats[2] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
	/* No shadow-register replacement is claimed. */
	out_caps->replace_pending = 0;
}

static ce_status fb_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			  size_t count)
{
	struct fb_backend *be = ctx;

	be->checks++;
	for (size_t i = 0; i < count; i++) {
		if (assignments[i].plane_index != 0 || assignments[i].layer >= frame->layer_count) {
			return CE_ERR_BACKEND_REJECTED;
		}
	}
	return CE_OK;
}

static ce_status fb_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *assignments, size_t count)
{
	struct fb_backend *be = ctx;

	be->commits++;
	be->last_count = count;
	out("  plan: submission %u, %u assignment(s) for %u layer(s)\n",
	    (unsigned int)submission, (unsigned int)count, (unsigned int)frame->layer_count);
	for (size_t i = 0; i < count; i++) {
		const ce_assignment *a = &assignments[i];

		out("    layer %" PRIu32 " (buffer %" PRIu32 ") -> plane %" PRIu32
		    " (index %" PRIu32 ") zpos %" PRId32 " src %" PRId32 ",%" PRId32
		    " %" PRIu32 "x%" PRIu32 " dst %" PRId32 ",%" PRId32 " %" PRIu32
		    "x%" PRIu32 "\n",
		    a->layer, frame->layers[a->layer].buffer, a->plane, a->plane_index,
		    a->zpos, a->source.x, a->source.y, a->source.width, a->source.height,
		    a->destination.x, a->destination.y, a->destination.width,
		    a->destination.height);
		out("M7E: plan %" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRId32 " %" PRId32
		    " %" PRIu32 " %" PRIu32 "\n",
		    frame->output, a->plane, frame->layers[a->layer].buffer, a->destination.x,
		    a->destination.y, a->destination.width, a->destination.height);
	}
	/* Nothing is programmed, so the "latch" is immediate. */
	be->latched = true;
	be->latched_submission = submission;
	return CE_OK;
}

static bool fb_poll_event(void *ctx, ce_backend_event *ev)
{
	struct fb_backend *be = ctx;

	if (!be->latched) {
		return false;
	}
	be->latched = false;
	be->events++;
	ev->kind = CE_BACKEND_LATCHED;
	ev->output = OUT_ID;
	ev->submission = be->latched_submission;
	return true;
}

static const char *status_name(ce_status s)
{
	switch (s) {
	case CE_OK: return "CE_OK";
	case CE_ERR_INVALID_ARGUMENT: return "CE_ERR_INVALID_ARGUMENT";
	case CE_ERR_TOO_MANY_LAYERS: return "CE_ERR_TOO_MANY_LAYERS";
	case CE_ERR_UNKNOWN_BUFFER: return "CE_ERR_UNKNOWN_BUFFER";
	case CE_ERR_INVALID_SOURCE: return "CE_ERR_INVALID_SOURCE";
	case CE_ERR_INVALID_DESTINATION: return "CE_ERR_INVALID_DESTINATION";
	case CE_ERR_NO_PLANE: return "CE_ERR_NO_PLANE";
	case CE_ERR_BACKEND_REJECTED: return "CE_ERR_BACKEND_REJECTED";
	case CE_ERR_SEARCH_LIMIT: return "CE_ERR_SEARCH_LIMIT";
	case CE_ERR_CANNOT_CLIP: return "CE_ERR_CANNOT_CLIP";
	case CE_ERR_BUFFER_NOT_READY: return "CE_ERR_BUFFER_NOT_READY";
	case CE_ERR_BUSY: return "CE_ERR_BUSY";
	default: return "other";
	}
}

static void print_reasons(uint32_t r)
{
	static const struct {
		uint32_t bit;
		const char *name;
	} names[] = {
		{ CE_REJECT_OUTPUT, "output" },
		{ CE_REJECT_FORMAT, "format" },
		{ CE_REJECT_SCALING, "scaling" },
		{ CE_REJECT_SOURCE_SIZE, "source-size" },
		{ CE_REJECT_ALPHA, "alpha" },
		{ CE_REJECT_BLEND, "blend" },
		{ CE_REJECT_TRANSFORM, "transform" },
		{ CE_REJECT_FULL_OUTPUT, "full-output" },
		{ CE_REJECT_Z_ORDER, "z-order" },
		{ CE_REJECT_RESOURCE, "resource" },
		{ CE_REJECT_IN_USE, "in-use" },
	};
	char line[160];
	int len = snprintf(line, sizeof(line), "    reasons 0x%" PRIx32 ":", r);

	/* One out() call per line, so the log copy keeps whole lines. */
	for (size_t i = 0; i < ARRAY_SIZE(names) && len > 0 && (size_t)len < sizeof(line); i++) {
		if (r & names[i].bit) {
			len += snprintf(&line[len], sizeof(line) - (size_t)len, " %s",
					names[i].name);
		}
	}
	out("%s\n", line);
}

static ce_layer layer(uint32_t buffer, ce_rect src, ce_rect dst, int32_t z, uint16_t alpha,
		      uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer,
		.source = src,
		.destination = dst,
		.z_order = z,
		.alpha = alpha,
		.blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

/* Drains the engine's events; returns the number of PRESENTED events. */
static int drain(ce_engine *engine)
{
	static const char *const kinds[] = {
		"presented", "dropped", "released", "device-lost", "capabilities-changed",
		"latch-timeout",
	};
	ce_event ev;
	int presented = 0;
	int32_t r;

	while ((r = ce_poll_event(engine, &ev)) == 1) {
		out("  event: %s submission %u buffer %" PRIu32 "\n",
		    ev.kind < ARRAY_SIZE(kinds) ? kinds[ev.kind] : "?",
		    (unsigned int)ev.submission, ev.buffer);
		if (ev.kind == CE_EVENT_PRESENTED) {
			presented++;
		}
	}
	if (r < 0) {
		out("  ce_poll_event failed: %" PRId32 "\n", r);
		return -1;
	}
	return presented;
}

/*
 * Presents one scene and compares the outcome with what is expected:
 * expect_status, and on success the number of assignments.
 */
static bool scene(ce_engine *engine, struct fb_backend *be, const char *name,
		  const ce_layer *layers, size_t count, ce_status expect_status,
		  size_t expect_assignments)
{
	const ce_frame frame = { .layers = layers, .layer_count = count, .output = OUT_ID };
	ce_error_info info = { 0 };
	uint64_t submission = 0;
	unsigned int commits_before = be->commits;
	ce_status s;
	bool ok;

	out("scene: %s (%u layer(s))\n", name, (unsigned int)count);
	/* Every buffer in the scene is drawn and ready. */
	for (size_t i = 0; i < count; i++) {
		if (ce_buffer_state(engine, layers[i].buffer) == CE_BUFFER_WRITABLE) {
			ce_finish_write(engine, layers[i].buffer);
		}
	}
	s = ce_present(engine, &frame, &submission, &info);
	if (s == CE_OK) {
		int presented = drain(engine);

		ok = expect_status == CE_OK && be->last_count == expect_assignments &&
		     presented == 1;
	} else {
		out("  not planned: %s (%" PRId32 "), layer %" PRIu32 "\n", status_name(s), s,
		    info.layer);
		if (s == CE_ERR_NO_PLANE) {
			print_reasons(info.reasons);
		}
		ok = s == expect_status && be->commits == commits_before;
	}
	out("  -> %s\n", ok ? "as expected" : "UNEXPECTED");
	return ok;
}

static _Alignas(CE_ENGINE_ALIGN) unsigned char engine_storage[CE_ENGINE_SIZE];

/* Set-up failed before the scenes ran. */
static void fail_no_start(void)
{
	out("M7E: verdict B FAIL no-start\n");
	out("RESULT: FAIL\n");
}

/* Runs every scene; all output goes through out(). */
static void run_engine(void)
{
	static const ce_backend_ops ops = {
		.capabilities = fb_capabilities,
		.check = fb_check,
		.commit = fb_commit,
		.poll_event = fb_poll_event,
	};
	static struct fb_backend be;
	const ce_rect full = { 0, 0, OUT_W, OUT_H };
	const ce_rect video_src = { 0, 0, 640, 360 };
	const ce_rect video_dst = { 320, 220, 640, 360 };
	const ce_rect scaled_dst = { 0, 0, 1280, 720 };
	bool pass = true;
	bool abi_ok;

	out("hwlayer-manager composition engine on %s\n", CONFIG_BOARD_TARGET);
	out("capabilities: 1 output %ux%u, 1 primary framebuffer plane"
	    " (RGB565/RGB888/ARGB8888, linear, opaque, no scaling, full output only)\n",
	    OUT_W, OUT_H);

	abi_ok = CE_ABI_CHECK();
	if (!abi_ok) {
		out("ce_abi_check failed: header and library disagree\n");
		fail_no_start();
		return;
	}
	ce_engine *engine = ce_engine_init(engine_storage, sizeof(engine_storage), &ops, &be);
	if (engine == NULL) {
		out("ce_engine_init failed\n");
		fail_no_start();
		return;
	}

	static const struct {
		uint32_t id;
		ce_buffer_info info;
	} buffers[] = {
		{ BUF_UI, { CE_MODIFIER_LINEAR, OUT_W, OUT_H, CE_FORMAT_XRGB8888 } },
		{ BUF_VIDEO, { CE_MODIFIER_LINEAR, 640, 360, CE_FORMAT_RGB565 } },
		{ BUF_SMALL, { CE_MODIFIER_LINEAR, 640, 360, CE_FORMAT_ARGB8888 } },
	};
	for (size_t i = 0; i < ARRAY_SIZE(buffers); i++) {
		ce_status s = ce_register_buffer(engine, buffers[i].id, &buffers[i].info);

		if (s != CE_OK) {
			out("ce_register_buffer(%" PRIu32 ") failed: %" PRId32 "\n", buffers[i].id,
			    s);
			fail_no_start();
			return;
		}
	}

	static const ce_buffer_info fb_info = { CE_MODIFIER_LINEAR, OUT_W, OUT_H,
						CE_FORMAT_ARGB8888 };
	enum { BUF_FB = 4 };
	if (ce_register_buffer(engine, BUF_FB, &fb_info) != CE_OK) {
		out("ce_register_buffer(%d) failed\n", BUF_FB);
		fail_no_start();
		return;
	}
	/* The engine is ready and every buffer is registered. */
	out("M7E: engine start ok abi=%d\n", (int)abi_ok);

	/*
	 * 1. A full-screen UI layer in XRGB8888: the plane lists no XRGB8888,
	 *    so the planner refuses it with a format reason.
	 */
	const ce_layer s1[] = {
		layer(BUF_UI, full, full, 0, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE),
	};
	pass &= scene(engine, &be, "XRGB8888 primary", s1, ARRAY_SIZE(s1), CE_ERR_NO_PLANE, 0);

	/* 2. A full-screen ARGB8888 primary, opaque: one plane, one assignment. */
	const ce_layer s2[] = {
		layer(BUF_FB, full, full, 0, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE),
	};
	pass &= scene(engine, &be, "primary only", s2, ARRAY_SIZE(s2), CE_OK, 1);

	/*
	 * 3. The primary plus one overlay (a 640x360 RGB565 video window): the
	 *    stock driver has one plane, so the frame cannot be mapped onto
	 *    the hardware. The caller would have to compose in software.
	 */
	const ce_layer s3[] = {
		layer(BUF_FB, full, full, 0, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE),
		layer(BUF_VIDEO, video_src, video_dst, 1, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE),
	};
	pass &= scene(engine, &be, "primary + overlay", s3, ARRAY_SIZE(s3), CE_ERR_NO_PLANE, 0);

	/* 4. A single window scaled to 1280x720: no scaling, not full output. */
	const ce_layer s4[] = {
		layer(BUF_SMALL, video_src, scaled_dst, 0, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE),
	};
	pass &= scene(engine, &be, "scaled window", s4, ARRAY_SIZE(s4), CE_ERR_NO_PLANE, 0);

	/* 5. The primary again, from the same buffer: still plannable. */
	pass &= scene(engine, &be, "primary again", s2, ARRAY_SIZE(s2), CE_OK, 1);

	out("checks %u, commits %u\n", be.checks, be.commits);
	out("M7E: backend=fake events=%u\n", be.events);
	if (!pass) {
		out("M7E: verdict B FAIL self-check\n");
	}
	out("RESULT: %s\n", pass ? "PASS" : "FAIL");
}

#ifdef CONFIG_OPENAMP_RSC_TABLE

#if CONFIG_IPM_MAX_DATA_SIZE > 0
#define IPM_SEND(dev, w, id, d, s) ipm_send(dev, w, id, d, s)
#else
#define IPM_SEND(dev, w, id, d, s) ipm_send(dev, w, id, NULL, 0)
#endif

/* Linux rpmsg_tty binds this channel name (the ttyRPMSG* nodes under /dev). */
#define RPMSG_EPT_NAME "rpmsg-tty"

#define SHM_NODE       DT_CHOSEN(zephyr_ipc_shm)
#define SHM_START_ADDR DT_REG_ADDR(SHM_NODE)
#define SHM_SIZE       DT_REG_SIZE(SHM_NODE)

static const struct device *const ipm_handle = DEVICE_DT_GET(DT_CHOSEN(zephyr_ipc));

static metal_phys_addr_t shm_physmap = SHM_START_ADDR;
static metal_phys_addr_t rsc_tab_physmap;
static struct metal_io_region shm_io;
static struct metal_io_region rsc_io;
static struct rpmsg_virtio_device rvdev;
static struct rpmsg_endpoint ept;
static void *rsc_table;
static unsigned int rx_count;

static K_SEM_DEFINE(ipm_sem, 0, 1);

static void ipm_callback(const struct device *dev, void *context, uint32_t id,
			 volatile void *data)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(context);
	ARG_UNUSED(id);
	ARG_UNUSED(data);

	k_sem_give(&ipm_sem);
}

static int mailbox_notify(void *priv, uint32_t id)
{
	ARG_UNUSED(priv);

	IPM_SEND(ipm_handle, 0, id, &id, sizeof(id));
	return 0;
}

static void new_service_cb(struct rpmsg_device *rdev, const char *name, uint32_t src)
{
	ARG_UNUSED(rdev);

	printk(LOG_TAG ": unexpected name service \"%s\" from 0x%x\n", name, src);
}

/*
 * Every message from Linux is answered with the whole log, split into
 * rpmsg-sized chunks. The callback runs in the main thread (from
 * rproc_virtio_notified()), not in an interrupt, so sending here is allowed.
 * Status lines of the rpmsg path go to the console only, so the log that
 * Linux reads is the same on every request.
 */
static int ept_cb(struct rpmsg_endpoint *e, void *data, size_t len, uint32_t src, void *priv)
{
	int chunk = rpmsg_get_tx_buffer_size(e);
	size_t off = 0;

	ARG_UNUSED(data);
	ARG_UNUSED(priv);

	rx_count++;
	printk(LOG_TAG ": rpmsg rx #%u, %u bytes from 0x%x\n", rx_count, (unsigned int)len, src);

	if (chunk <= 0) {
		printk(LOG_TAG ": no rpmsg tx buffer size (%d)\n", chunk);
		return RPMSG_SUCCESS;
	}

	while (off < log_len) {
		size_t n = MIN(log_len - off, (size_t)chunk);
		int ret = rpmsg_send(e, &log_buf[off], (int)n);

		if (ret < 0) {
			printk(LOG_TAG ": rpmsg_send failed: %d\n", ret);
			break;
		}
		off += n;
	}

	return RPMSG_SUCCESS;
}

static int rpmsg_start(void)
{
	struct metal_init_params metal_params = METAL_INIT_DEFAULTS;
	struct fw_rsc_vdev_vring *vring;
	struct virtio_device *vdev;
	struct rpmsg_device *rpdev;
	int rsc_size;
	int ret;

	ret = metal_init(&metal_params);
	if (ret != 0) {
		printk(LOG_TAG ": metal_init failed: %d\n", ret);
		return ret;
	}

	metal_io_init(&shm_io, (void *)SHM_START_ADDR, &shm_physmap, SHM_SIZE, -1, 0,
		      addr_translation_get_ops(shm_physmap));

	rsc_table_get(&rsc_table, &rsc_size);
	rsc_tab_physmap = (uintptr_t)rsc_table;
	metal_io_init(&rsc_io, rsc_table, &rsc_tab_physmap, rsc_size, -1, 0, NULL);

	if (!device_is_ready(ipm_handle)) {
		printk(LOG_TAG ": IPM device not ready\n");
		return -ENODEV;
	}
	ipm_register_callback(ipm_handle, ipm_callback, NULL);
	ret = ipm_set_enabled(ipm_handle, 1);
	if (ret != 0) {
		printk(LOG_TAG ": ipm_set_enabled failed: %d\n", ret);
		return ret;
	}

	vdev = rproc_virtio_create_vdev(VIRTIO_DEV_DEVICE, VDEV_ID, rsc_table_to_vdev(rsc_table),
					&rsc_io, NULL, mailbox_notify, NULL);
	if (vdev == NULL) {
		printk(LOG_TAG ": rproc_virtio_create_vdev failed\n");
		return -ENOMEM;
	}

	printk(LOG_TAG ": waiting for the Linux rpmsg driver\n");
	rproc_virtio_wait_remote_ready(vdev);

	vring = rsc_table_get_vring0(rsc_table);
	ret = rproc_virtio_init_vring(vdev, 0, vring->notifyid, (void *)vring->da, &rsc_io,
				      vring->num, vring->align);
	if (ret == 0) {
		vring = rsc_table_get_vring1(rsc_table);
		ret = rproc_virtio_init_vring(vdev, 1, vring->notifyid, (void *)vring->da,
					      &rsc_io, vring->num, vring->align);
	}
	if (ret == 0) {
		ret = rpmsg_init_vdev(&rvdev, vdev, new_service_cb, &shm_io, NULL);
	}
	if (ret != 0) {
		printk(LOG_TAG ": vring/rpmsg init failed: %d\n", ret);
		rproc_virtio_remove_vdev(vdev);
		return ret;
	}

	rpdev = rpmsg_virtio_get_rpmsg_device(&rvdev);
	ret = rpmsg_create_ept(&ept, rpdev, RPMSG_EPT_NAME, RPMSG_ADDR_ANY, RPMSG_ADDR_ANY,
			       ept_cb, NULL);
	if (ret != 0) {
		printk(LOG_TAG ": rpmsg_create_ept failed: %d\n", ret);
		return ret;
	}

	printk(LOG_TAG ": rpmsg endpoint \"%s\" announced\n", RPMSG_EPT_NAME);
	return 0;
}

static void rpmsg_loop(void)
{
	for (;;) {
		k_sem_take(&ipm_sem, K_FOREVER);
		rproc_virtio_notified(rvdev.vdev, VRING1_ID);
	}
}

#endif /* CONFIG_OPENAMP_RSC_TABLE */

int main(void)
{
	run_engine();

#ifdef CONFIG_OPENAMP_RSC_TABLE
	if (rpmsg_start() == 0) {
		rpmsg_loop();
	}
#else
	printk(LOG_TAG ": rpmsg not built; console only\n");
#endif
	return 0;
}
