/* SPDX-License-Identifier: Apache-2.0 */
/* SPDX-FileCopyrightText: 2026 Signal Slot, Inc. */
/*
 * am62p_display.h -- the C view of the am62p-display crate (../../rust/),
 * for the Zephyr shims in ../../drivers/.
 *
 * Hand-written. Every struct here has a #[repr(C)] twin in rust/src/env.rs
 * or rust/src/ffi.rs; the _Static_asserts at the end pin the layout the Rust
 * side asserts too (core::mem::offset_of!), so either side moving a field
 * stops the build. The structs that hold pointers have one set of numbers
 * for LP64 and one for ILP32 (the MCU R5F).
 *
 * Conventions: `cfg` points into dev->config (devicetree values), `data` into
 * dev->data (all mutable state; the Rust code has no statics), `env` at the
 * shim's struct yd_env. Errors are negative errno. Calls on one instance must
 * be serialised by the shim. Only integers and pointers cross: the Rust code
 * runs at PRE_KERNEL_1 and in ISRs.
 *
 * The AM62P sections of yakogl's driver/rust/include/yakogl_drivers.h at
 * 9975f36e754c; changes: ../../README.md.
 */
#ifndef HWLAYER_AM62P_DISPLAY_H
#define HWLAYER_AM62P_DISPLAY_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The OS services a driver borrows. `bus` / `line` are indices the shim
 * defines for its own device. A service the device does not have is a stub
 * returning -ENOTSUP. Log levels are Zephyr's (1 ERR .. 4 DBG); `buf` is not
 * NUL-terminated. */
struct yd_env {
	void *ctx;
	void (*busy_wait_us)(void *ctx, uint32_t us);
	void (*sleep_ms)(void *ctx, uint32_t ms);
	void (*log)(void *ctx, uint32_t level, const uint8_t *buf, size_t len);
	int (*i2c_write)(void *ctx, uint32_t bus, const uint8_t *buf, size_t len);
	int (*i2c_write_read)(void *ctx, uint32_t bus, const uint8_t *wbuf, size_t wlen,
			      uint8_t *rbuf, size_t rlen);
	int (*gpio_set)(void *ctx, uint32_t line, uint32_t value);
};

/* ---- TI SN65DSI83/84 (ip::sn65dsi8x; hwlayer,sn65dsi8x) ------------------
 * I2C bus 0 of the env is the bridge; GPIO line 0 its EN pin, line 1 the
 * display adapter's reset (logical, 1 = asserted). */

#define YD_SN65DSI8X_LVDS_24BPP   (1u << 0) /* CHA_24BPP_MODE */
#define YD_SN65DSI8X_FORMAT1      (1u << 1) /* CHA_24BPP_FORMAT1 ("JEIDA") */
#define YD_SN65DSI8X_TERM_100_OHM (1u << 2) /* CHA_LVDS_TERM = 0 */
#define YD_SN65DSI8X_HS_NEG       (1u << 3) /* LVDS-side polarities */
#define YD_SN65DSI8X_VS_NEG       (1u << 4)
#define YD_SN65DSI8X_DE_NEG       (1u << 5)
#define YD_SN65DSI8X_HAS_EN       (1u << 6) /* env line 0 exists */
#define YD_SN65DSI8X_HAS_RESET    (1u << 7) /* env line 1 exists */

/* yd_sn65dsi8x_health() bits, read from the part. */
#define YD_SN65DSI8X_HEALTH_ANSWERS     (1u << 0) /* the ID reads "58ISD   " */
#define YD_SN65DSI8X_HEALTH_PLL_EN_STAT (1u << 1) /* 0x0A.7 */
#define YD_SN65DSI8X_HEALTH_LINK_CLEAN  (1u << 2) /* 0xE5 reads 0 */
#define YD_SN65DSI8X_HEALTH_SINGLE_LINK (1u << 3) /* 0x18.4 reads 1 */

struct yd_sn65dsi8x_config {
	uint32_t flags;      /* YD_SN65DSI8X_* */
	uint32_t lanes;      /* DSI data lanes, 1..4 */
};

struct yd_sn65dsi8x_mode {
	uint32_t pixel_clock_hz;
	uint16_t hactive, vactive, hsync, vsync, hbp, vbp, hfp, vfp;
};

struct yd_sn65dsi8x_data {
	uint8_t id[9];          /* CSR 0x00..0x08 */
	uint8_t lvds_clk_range; /* 0x0A bits 3:1 */
	uint8_t dsi_clk_range;  /* 0x12 */
	uint8_t dsi_clk_div;    /* 0x0B bits 7:3 (divide - 1) */
	uint8_t lvds_fmt;       /* 0x18, the bits the driver owns */
	uint8_t irq_stat;       /* 0xE5 after the last link check */
	uint8_t started;
	uint8_t id_tries;
	uint32_t dsi_clk_khz;
	uint32_t lvds_clk_khz;
};

/* Data sheet Init seq 3-7 (EN cycle, ID, CSRs, PLL, soft reset), with the
 * host's DSI clock lane already in HS. lane_rate_hz: DSI bits/s per lane, 0
 * = pixel clock * 24 / lanes. */
int yd_sn65dsi8x_start(const struct yd_sn65dsi8x_config *cfg, struct yd_sn65dsi8x_data *data,
		       const struct yd_env *env, const struct yd_sn65dsi8x_mode *mode,
		       uint32_t lane_rate_hz);
/* Once video flows: 5 ms, IRQ_STAT <- 0xFF, 1 ms, read. Returns IRQ_STAT
 * (0 = clean) or a negative errno. */
int yd_sn65dsi8x_check_link(struct yd_sn65dsi8x_data *data, const struct yd_env *env);
/* EN low for the reset time. */
int yd_sn65dsi8x_stop(const struct yd_sn65dsi8x_config *cfg, struct yd_sn65dsi8x_data *data,
		      const struct yd_env *env);
/* Reads only. */
uint32_t yd_sn65dsi8x_health(const struct yd_env *env);
/* IRQ_STAT (0xE5) as it stands, read only: 0..255, or a negative errno. */
int yd_sn65dsi8x_irq_stat(const struct yd_env *env);

/* ---- TI AM62P DSS1 (soc::am62p::dss over ip::ti_dss7; hwlayer,am62p-dss) --
 * One video port, the application plane (VID, layer 0) under the safety
 * layer (VIDL1, layer 1). The ISR and the thread share `data` without a
 * lock: every mutable field is read and written atomically on the Rust side
 * (C reads them as plain 32-bit loads). */

#define YD_AM62P_DSS_HSYNC_LOW      (1u << 0)
#define YD_AM62P_DSS_VSYNC_LOW      (1u << 1)
#define YD_AM62P_DSS_DE_LOW         (1u << 2)
#define YD_AM62P_DSS_PIXCLK_NEGEDGE (1u << 3)
#define YD_AM62P_DSS_HAS_IRQ        (1u << 4)

/* yd_am62p_dss_isr() result bits */
#define YD_AM62P_DSS_EV_VSYNC       (1u << 0)
#define YD_AM62P_DSS_EV_SYNC_LOST   (1u << 1)
#define YD_AM62P_DSS_EV_UNDERFLOW   (1u << 2)

struct yd_am62p_dss_config {
	uint32_t pixel_clock_hz;
	uint16_t hactive, hfp, hsync, hbp;
	uint16_t vactive, vfp, vsync, vbp;
	uint32_t flags;          /* YD_AM62P_DSS_* */
	uint32_t vp_index;       /* 0 = VP1 */
	uint32_t safety_width;   /* the safety layer (devicetree width/height) */
	uint32_t safety_height;
};

struct yd_am62p_dss_stats {
	uint32_t vsyncs;
	uint32_t app_frames;
	uint32_t underflows;
	uint32_t sync_lost;
	uint32_t go_timeouts;
	uint32_t go_waits;
	uint32_t safety_flips;
};

struct yd_am62p_dss_data {
	uintptr_t common;        /* device_map() of the regions (the shim) */
	uintptr_t vid;
	uintptr_t vidl1;
	uintptr_t ovr;           /* the overlay and port of vp_index */
	uintptr_t vp;
	uint64_t safety_buf[2];  /* the safety layer's buffers (the shim) */
	uint64_t app_addr;       /* the rest is the Rust side's */
	uint32_t app_width;
	uint32_t app_height;
	uint32_t app_stride;
	uint32_t app_format;
	uint32_t app_seq_pending;
	uint32_t app_seq_shown;
	uint32_t app_commit_pending;
	uint32_t safety_flip_pending;
	uint32_t safety_front;
	uint32_t app_enabled;
	uint32_t output_enabled;
	struct yd_am62p_dss_stats stats;
	/* what the plane may scan (yd_am62p_dss_app_busy), the setting
	 * thread's only */
	uint64_t app_addr_pending;
	uint64_t app_addr_shown;
	uint64_t app_addr_unsure;
	uint32_t go_enter;       /* GO writes begun / ended, every writer */
	uint32_t go_exit;
	uint32_t app_go_mark;
	uint32_t app_go_clean;
	uint32_t app_busy_all;
};

struct yd_am62p_dss_plane {
	uint32_t seq;
	uint32_t format;         /* AM62P_DSS_FMT_* */
	uint64_t addr;
	uint32_t width;
	uint32_t height;
	uint32_t stride_bytes;
	uint32_t reserved;
};

int yd_am62p_dss_init(const struct yd_am62p_dss_config *cfg, const struct yd_am62p_dss_data *data,
		      const struct yd_env *env);
int yd_am62p_dss_set_app_buffer(const struct yd_am62p_dss_data *data,
				const struct yd_am62p_dss_plane *plane);
int yd_am62p_dss_enable_app_plane(const struct yd_am62p_dss_data *data, bool on);
/* bit k: the application plane may still scan addrs[k] (n <= 32); from the
 * thread that sets the application buffer */
uint32_t yd_am62p_dss_app_busy(const struct yd_am62p_dss_data *data, const uint64_t *addrs, size_t n);
void yd_am62p_dss_safety_premultiplied(const struct yd_am62p_dss_data *data, bool on);
void yd_am62p_dss_safety_flip(const struct yd_am62p_dss_data *data);
uint64_t yd_am62p_dss_safety_back(const struct yd_am62p_dss_data *data);
uint64_t yd_am62p_dss_safety_front(const struct yd_am62p_dss_data *data);
void yd_am62p_dss_output_enable(const struct yd_am62p_dss_data *data, bool on);
uint32_t yd_am62p_dss_isr(const struct yd_am62p_dss_config *cfg, const struct yd_am62p_dss_data *data);
bool yd_am62p_dss_poll_vsync(const struct yd_am62p_dss_config *cfg,
			     const struct yd_am62p_dss_data *data);

/* ---- Cadence DSI host + D-PHY TX (ip::cdns_dsi, ip::cdns_dphy;
 * hwlayer,cdns-dsi-j721e) ------------------------------------------------- */

#define YD_CDNS_DSI_SYNC_PULSE (1u << 0) /* non-burst with sync pulses (else events) */
#define YD_CDNS_DSI_EOT        (1u << 1) /* HOST_EOT_GEN */

struct yd_cdns_dsi_data {
	uintptr_t dsi;           /* device_map() of the regions (the shim) */
	uintptr_t wrap;
	uintptr_t dphy;
	uint32_t wiz;            /* the D-PHY's WIZ registers' offset (init) */
	uint32_t link_up;
	uint64_t rate;           /* lane rate of the running link, bit/s */
	uint32_t ipdiv, opdiv, fbdiv, band;
	uint32_t line_bytes;
	uint32_t reserved;
};

struct yd_cdns_dsi_request {
	uint32_t pixel_clock_hz;
	uint16_t hactive, hfp, hsync, hbp;
	uint16_t vactive, vfp, vsync, vbp;
	uint32_t bpp;            /* 16 or 24 */
	uint32_t lanes;
	uint32_t flags;          /* YD_CDNS_DSI_* */
	uint32_t datatype;       /* MIPI DSI data type of the pixel packets */
	uint32_t pll_ref_hz;
	uint32_t psm_hz;
};

int yd_cdns_dsi_init(struct yd_cdns_dsi_data *data, const struct yd_env *env);
int yd_cdns_dsi_attach(struct yd_cdns_dsi_data *data, const struct yd_env *env,
		       const struct yd_cdns_dsi_request *req);
/* One direct write command; the bytes sent or a negative errno. */
int yd_cdns_dsi_transfer(struct yd_cdns_dsi_data *data, const struct yd_env *env, uint8_t channel,
			 uint8_t datatype, bool lp, const uint8_t *buf, size_t len);
void yd_cdns_dsi_detach(struct yd_cdns_dsi_data *data);

/* ---- layout pins (the Rust side asserts the same numbers) --------------- */
_Static_assert(sizeof(struct yd_sn65dsi8x_config) == 8, "struct yd_sn65dsi8x_config");
_Static_assert(offsetof(struct yd_sn65dsi8x_config, flags) == 0, "yd_sn65dsi8x_config.flags");
_Static_assert(offsetof(struct yd_sn65dsi8x_config, lanes) == 4, "yd_sn65dsi8x_config.lanes");
_Static_assert(sizeof(struct yd_sn65dsi8x_mode) == 20, "struct yd_sn65dsi8x_mode");
_Static_assert(offsetof(struct yd_sn65dsi8x_mode, hactive) == 4, "yd_sn65dsi8x_mode.hactive");
_Static_assert(offsetof(struct yd_sn65dsi8x_mode, vfp) == 18, "yd_sn65dsi8x_mode.vfp");
_Static_assert(sizeof(struct yd_sn65dsi8x_data) == 24, "struct yd_sn65dsi8x_data");
_Static_assert(offsetof(struct yd_sn65dsi8x_data, lvds_clk_range) == 9, "yd_sn65dsi8x_data.lvds_clk_range");
_Static_assert(offsetof(struct yd_sn65dsi8x_data, irq_stat) == 13, "yd_sn65dsi8x_data.irq_stat");
_Static_assert(offsetof(struct yd_sn65dsi8x_data, id_tries) == 15, "yd_sn65dsi8x_data.id_tries");
_Static_assert(offsetof(struct yd_sn65dsi8x_data, dsi_clk_khz) == 16, "yd_sn65dsi8x_data.dsi_clk_khz");
_Static_assert(offsetof(struct yd_sn65dsi8x_data, lvds_clk_khz) == 20, "yd_sn65dsi8x_data.lvds_clk_khz");
_Static_assert(sizeof(struct yd_am62p_dss_config) == 36, "struct yd_am62p_dss_config");
_Static_assert(offsetof(struct yd_am62p_dss_config, hactive) == 4, "yd_am62p_dss_config.hactive");
_Static_assert(offsetof(struct yd_am62p_dss_config, vbp) == 18, "yd_am62p_dss_config.vbp");
_Static_assert(offsetof(struct yd_am62p_dss_config, flags) == 20, "yd_am62p_dss_config.flags");
_Static_assert(offsetof(struct yd_am62p_dss_config, vp_index) == 24, "yd_am62p_dss_config.vp_index");
_Static_assert(offsetof(struct yd_am62p_dss_config, safety_height) == 32, "yd_am62p_dss_config.safety_height");
_Static_assert(sizeof(struct yd_am62p_dss_stats) == 28, "struct yd_am62p_dss_stats");
_Static_assert(sizeof(struct yd_am62p_dss_plane) == 32, "struct yd_am62p_dss_plane");
_Static_assert(offsetof(struct yd_am62p_dss_plane, addr) == 8, "yd_am62p_dss_plane.addr");
_Static_assert(offsetof(struct yd_am62p_dss_plane, stride_bytes) == 24, "yd_am62p_dss_plane.stride_bytes");
_Static_assert(sizeof(struct yd_cdns_dsi_request) == 44, "struct yd_cdns_dsi_request");
_Static_assert(offsetof(struct yd_cdns_dsi_request, vbp) == 18, "yd_cdns_dsi_request.vbp");
_Static_assert(offsetof(struct yd_cdns_dsi_request, bpp) == 20, "yd_cdns_dsi_request.bpp");
_Static_assert(offsetof(struct yd_cdns_dsi_request, psm_hz) == 40, "yd_cdns_dsi_request.psm_hz");

/* The structs that hold pointers (uintptr_t, function pointers). */
#if defined(__LP64__)
_Static_assert(sizeof(struct yd_env) == 56, "struct yd_env");
_Static_assert(offsetof(struct yd_env, ctx) == 0, "yd_env.ctx");
_Static_assert(offsetof(struct yd_env, busy_wait_us) == 8, "yd_env.busy_wait_us");
_Static_assert(offsetof(struct yd_env, sleep_ms) == 16, "yd_env.sleep_ms");
_Static_assert(offsetof(struct yd_env, log) == 24, "yd_env.log");
_Static_assert(offsetof(struct yd_env, i2c_write) == 32, "yd_env.i2c_write");
_Static_assert(offsetof(struct yd_env, i2c_write_read) == 40, "yd_env.i2c_write_read");
_Static_assert(offsetof(struct yd_env, gpio_set) == 48, "yd_env.gpio_set");
_Static_assert(sizeof(struct yd_am62p_dss_data) == 184, "struct yd_am62p_dss_data");
_Static_assert(offsetof(struct yd_am62p_dss_data, vp) == 32, "yd_am62p_dss_data.vp");
_Static_assert(offsetof(struct yd_am62p_dss_data, safety_buf) == 40, "yd_am62p_dss_data.safety_buf");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr) == 56, "yd_am62p_dss_data.app_addr");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_format) == 76, "yd_am62p_dss_data.app_format");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_seq_pending) == 80, "yd_am62p_dss_data.app_seq_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_seq_shown) == 84, "yd_am62p_dss_data.app_seq_shown");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_commit_pending) == 88, "yd_am62p_dss_data.app_commit_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, safety_flip_pending) == 92, "yd_am62p_dss_data.safety_flip_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, safety_front) == 96, "yd_am62p_dss_data.safety_front");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_enabled) == 100, "yd_am62p_dss_data.app_enabled");
_Static_assert(offsetof(struct yd_am62p_dss_data, output_enabled) == 104, "yd_am62p_dss_data.output_enabled");
_Static_assert(offsetof(struct yd_am62p_dss_data, stats) == 108, "yd_am62p_dss_data.stats");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr_pending) == 136, "yd_am62p_dss_data.app_addr_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr_shown) == 144, "yd_am62p_dss_data.app_addr_shown");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr_unsure) == 152, "yd_am62p_dss_data.app_addr_unsure");
_Static_assert(offsetof(struct yd_am62p_dss_data, go_enter) == 160, "yd_am62p_dss_data.go_enter");
_Static_assert(offsetof(struct yd_am62p_dss_data, go_exit) == 164, "yd_am62p_dss_data.go_exit");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_go_mark) == 168, "yd_am62p_dss_data.app_go_mark");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_go_clean) == 172, "yd_am62p_dss_data.app_go_clean");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_busy_all) == 176, "yd_am62p_dss_data.app_busy_all");
_Static_assert(sizeof(struct yd_cdns_dsi_data) == 64, "struct yd_cdns_dsi_data");
_Static_assert(offsetof(struct yd_cdns_dsi_data, wiz) == 24, "yd_cdns_dsi_data.wiz");
_Static_assert(offsetof(struct yd_cdns_dsi_data, rate) == 32, "yd_cdns_dsi_data.rate");
_Static_assert(offsetof(struct yd_cdns_dsi_data, band) == 52, "yd_cdns_dsi_data.band");
_Static_assert(offsetof(struct yd_cdns_dsi_data, line_bytes) == 56, "yd_cdns_dsi_data.line_bytes");
#elif __SIZEOF_POINTER__ == 4
_Static_assert(sizeof(struct yd_env) == 28, "struct yd_env");
_Static_assert(offsetof(struct yd_env, ctx) == 0, "yd_env.ctx");
_Static_assert(offsetof(struct yd_env, busy_wait_us) == 4, "yd_env.busy_wait_us");
_Static_assert(offsetof(struct yd_env, sleep_ms) == 8, "yd_env.sleep_ms");
_Static_assert(offsetof(struct yd_env, log) == 12, "yd_env.log");
_Static_assert(offsetof(struct yd_env, i2c_write) == 16, "yd_env.i2c_write");
_Static_assert(offsetof(struct yd_env, i2c_write_read) == 20, "yd_env.i2c_write_read");
_Static_assert(offsetof(struct yd_env, gpio_set) == 24, "yd_env.gpio_set");
_Static_assert(sizeof(struct yd_am62p_dss_data) == 168, "struct yd_am62p_dss_data");
_Static_assert(offsetof(struct yd_am62p_dss_data, vp) == 16, "yd_am62p_dss_data.vp");
_Static_assert(offsetof(struct yd_am62p_dss_data, safety_buf) == 24, "yd_am62p_dss_data.safety_buf");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr) == 40, "yd_am62p_dss_data.app_addr");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_format) == 60, "yd_am62p_dss_data.app_format");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_seq_pending) == 64, "yd_am62p_dss_data.app_seq_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_seq_shown) == 68, "yd_am62p_dss_data.app_seq_shown");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_commit_pending) == 72, "yd_am62p_dss_data.app_commit_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, safety_flip_pending) == 76, "yd_am62p_dss_data.safety_flip_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, safety_front) == 80, "yd_am62p_dss_data.safety_front");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_enabled) == 84, "yd_am62p_dss_data.app_enabled");
_Static_assert(offsetof(struct yd_am62p_dss_data, output_enabled) == 88, "yd_am62p_dss_data.output_enabled");
_Static_assert(offsetof(struct yd_am62p_dss_data, stats) == 92, "yd_am62p_dss_data.stats");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr_pending) == 120, "yd_am62p_dss_data.app_addr_pending");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr_shown) == 128, "yd_am62p_dss_data.app_addr_shown");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_addr_unsure) == 136, "yd_am62p_dss_data.app_addr_unsure");
_Static_assert(offsetof(struct yd_am62p_dss_data, go_enter) == 144, "yd_am62p_dss_data.go_enter");
_Static_assert(offsetof(struct yd_am62p_dss_data, go_exit) == 148, "yd_am62p_dss_data.go_exit");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_go_mark) == 152, "yd_am62p_dss_data.app_go_mark");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_go_clean) == 156, "yd_am62p_dss_data.app_go_clean");
_Static_assert(offsetof(struct yd_am62p_dss_data, app_busy_all) == 160, "yd_am62p_dss_data.app_busy_all");
_Static_assert(sizeof(struct yd_cdns_dsi_data) == 56, "struct yd_cdns_dsi_data");
_Static_assert(offsetof(struct yd_cdns_dsi_data, wiz) == 12, "yd_cdns_dsi_data.wiz");
_Static_assert(offsetof(struct yd_cdns_dsi_data, rate) == 24, "yd_cdns_dsi_data.rate");
_Static_assert(offsetof(struct yd_cdns_dsi_data, band) == 44, "yd_cdns_dsi_data.band");
_Static_assert(offsetof(struct yd_cdns_dsi_data, line_bytes) == 48, "yd_cdns_dsi_data.line_bytes");
#else
#error "am62p_display.h: LP64 and ILP32 only"
#endif

#ifdef __cplusplus
}
#endif

#endif /* HWLAYER_AM62P_DISPLAY_H */
