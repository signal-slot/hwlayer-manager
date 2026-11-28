//! Refusal-reason mapping of the two-plane backend (`ce_twoplane.c`) behind
//! a fake driver, through the engine's C API.
//!
//! One case for each way a frame is refused: too many layers, a format the
//! plane or the driver does not take, geometry the planes cannot show, and
//! each refusal of the backend's own `check` and `commit` (no safety layer,
//! a buffer the integrator's table does not know, an address of zero, a
//! safety buffer that is not the driver's, a commit while a latch is
//! unreported). Every case asserts the status (and, where the engine gives
//! them, the `CE_REJECT_*` reasons) and that nothing reached the hardware: no
//! register write, no commit counted, nothing latched, no event, no
//! submission, and every buffer still ready.
//!
//! Only the mapping of a refusal to its reason is tested. The driver's own
//! refused writes (`set_app_buffer`, `enable_app_plane`, `safety_flip`) are
//! `write_failure.rs`, and pixel formats and bounds in depth are `formats.rs`
//! and `geometry_bounds.rs`. This is a host test with a fake driver, not a
//! hardware result.
//!
//! The C program is the constant [`C_SOURCE`]; it is written next to the
//! other test programs and compiled with `ce_twoplane.c` and the engine's
//! static library, like `adversarial.rs` does.

use std::path::PathBuf;
use std::process::{Command, Output};

const FLAGS: [&str; 5] = ["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"];

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn engine_include() -> PathBuf {
    backend_dir().join("../../crates/composition-ffi/include")
}

/// Where this test writes the programs and objects it builds.
fn scratch_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

/// The JSON strings of a list that starts right after its `[`.
fn json_strings(list: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut chars = list.chars();
    while let Some(c) = chars.next() {
        match c {
            ']' => break,
            '"' => {
                let mut string = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => string.push('\n'),
                            Some('t') => string.push('\t'),
                            Some('r') => string.push('\r'),
                            Some('u') => {
                                let hex: String = chars.by_ref().take(4).collect();
                                let code = u32::from_str_radix(&hex, 16).unwrap();
                                string.push(char::from_u32(code).unwrap());
                            }
                            Some(other) => string.push(other),
                            None => break,
                        },
                        _ => string.push(c),
                    }
                }
                strings.push(string);
            }
            _ => {}
        }
    }
    strings
}

/// Builds the static library of the engine and returns its path, as Cargo
/// reports it.
///
/// Cargo builds only the rlibs of the workspace for tests, so the static
/// library is built by a nested cargo, in the same profile. Its path comes
/// from Cargo's JSON messages: the layout of the target and build
/// directories is not a stable interface (Cargo 1.100 changed it).
fn build_static_library() -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--lib", "-p", "composition-ffi-staticlib"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(backend_dir());
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let output = run(&mut build, "cargo build of the static library");
    let messages = String::from_utf8_lossy(&output.stdout);
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter_map(|line| line.split_once("\"filenames\":[").map(|(_, rest)| rest))
        .flat_map(json_strings)
        .map(PathBuf::from)
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "libcomposition_engine.a")
        });
    let library =
        library.unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "static library not found at {}",
        library.display()
    );
    library
}

fn compiler() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".into())
}

fn run(command: &mut Command, what: &str) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("cannot run {what}: {e}"));
    assert!(
        output.status.success(),
        "{what} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// Compiles `ce_twoplane.c` with the test program and the static library of
/// the engine, runs it, and prints what it says.
#[test]
fn refusal_reasons() {
    let library = build_static_library();
    let source = scratch_dir().join("composition_twoplane_refusal_reasons.c");
    std::fs::write(&source, C_SOURCE).expect("cannot write the C test");
    let program = scratch_dir().join("composition_twoplane_refusal_reasons");
    run(
        Command::new(compiler())
            .args(FLAGS)
            .arg("-I")
            .arg(engine_include())
            .arg("-I")
            .arg(backend_dir())
            .arg(backend_dir().join("ce_twoplane.c"))
            .arg(&source)
            .arg(&library)
            // What the Rust standard library needs on Linux.
            .args(["-lpthread", "-ldl", "-lm"])
            .arg("-o")
            .arg(&program),
        "the C compiler",
    );
    let output = Command::new(&program)
        .output()
        .unwrap_or_else(|e| panic!("cannot run the C test: {e}"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the C test failed ({}):\n{stdout}{stderr}",
        output.status,
    );
    print!("{stdout}");
}

const C_SOURCE: &str = r####"/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Refusal-reason test of the two-plane backend (ce_twoplane.c) behind a
 * fake driver. Every case builds a frame the backend or the engine must
 * refuse and checks the status, the reasons, and that nothing reached the
 * hardware. Exit status 0 means every case passed.
 */
#include "ce_twoplane.h"
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

enum { WIDTH = 800, HEIGHT = 480 };

enum {
	APP_A = 1,
	APP_B = 2,
	APP_NO_PA = 3,
	APP_UNLISTED = 4,   /* registered with the engine, not in the table */
	APP_XRGB = 5,
	APP_NV12 = 6,
	SAFETY_0 = 10,
	SAFETY_1 = 11,
	SAFETY_OTHER = 12,  /* ARGB8888, but not the driver's */
	SAFETY_UNLISTED = 13,
	SAFETY_565 = 14,    /* RGB565 where the safety plane wants ARGB8888 */
};

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); \
			return 1; \
		} \
	} while (0)

/* ---- The fake driver: counts every call that could reach the hardware ---- */

static struct fake {
	bool xrgb_ok;
	uint32_t commits;
	uint32_t latched;
	unsigned writes; /* every call that would write a register */
	unsigned set_app_calls;
	unsigned enable_calls;
	unsigned flip_calls;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][16];
	uint32_t other_mem[16];
	uint32_t app_mem[4][16];
} fake;

static bool hw_app_format_ok(uint32_t format)
{
	switch (format) {
	case CE_FORMAT_RGB565:
	case CE_FORMAT_ARGB8888:
		return true;
	case CE_FORMAT_XRGB8888:
		return fake.xrgb_ok;
	default:
		return false;
	}
}

static int hw_set_app_buffer(const void *dev, const struct ce_twoplane_buf *buf)
{
	(void)dev;
	(void)buf;
	fake.set_app_calls++;
	fake.writes++;
	fake.commits++;
	return 0;
}

static int hw_enable_app_plane(const void *dev, bool enable)
{
	(void)dev;
	(void)enable;
	fake.enable_calls++;
	fake.writes++;
	fake.commits++;
	return 0;
}

static int hw_safety_flip(const void *dev)
{
	(void)dev;
	fake.flip_calls++;
	fake.writes++;
	fake.commits++;
	return 0;
}

static void *hw_safety_buffer(const void *dev, uint32_t *width, uint32_t *height,
			      uint32_t *stride_bytes)
{
	(void)dev;
	*width = WIDTH;
	*height = HEIGHT;
	*stride_bytes = WIDTH * 4;
	return fake.safety_mem[1]; /* the back buffer: the front is [0] */
}

static void *hw_safety_front(const void *dev)
{
	(void)dev;
	return fake.safety_mem[0];
}

static int hw_safety_premultiplied(const void *dev, bool on)
{
	(void)dev;
	(void)on;
	return 0;
}

static uint32_t hw_commit_count(const void *dev)
{
	(void)dev;
	return fake.commits;
}

static uint32_t hw_latched_count(const void *dev)
{
	(void)dev;
	return fake.latched;
}

static void hw_set_vsync_callback(const void *dev, ce_twoplane_vsync_cb_t cb, void *user)
{
	(void)dev;
	fake.cb = cb;
	fake.cb_user = user;
}

static const struct ce_twoplane_hw hw = {
	.app_format_ok = hw_app_format_ok,
	.set_app_buffer = hw_set_app_buffer,
	.enable_app_plane = hw_enable_app_plane,
	.safety_flip = hw_safety_flip,
	.safety_buffer = hw_safety_buffer,
	.safety_front = hw_safety_front,
	.safety_premultiplied = hw_safety_premultiplied,
	.commit_count = hw_commit_count,
	.latched_count = hw_latched_count,
	.set_vsync_callback = hw_set_vsync_callback,
};

/* ---- The port and the integrator's table ---- */

static struct ce_twoplane_record table[16];
static size_t table_len;

static unsigned int port_irq_lock(void)
{
	return 0;
}

static void port_irq_unlock(unsigned int key)
{
	(void)key;
}

static void port_wake(void *arg)
{
	(void)arg;
}

static const struct ce_twoplane_record *port_lookup(void *arg, uint32_t id)
{
	(void)arg;
	for (size_t i = 0; i < table_len; i++) {
		if (table[i].id == id) {
			return &table[i];
		}
	}
	return NULL;
}

static bool port_device_ready(const void *dev)
{
	(void)dev;
	return true;
}

static const struct ce_twoplane_port port = {
	.irq_lock = port_irq_lock,
	.irq_unlock = port_irq_unlock,
	.wake = port_wake,
	.lookup = port_lookup,
	.device_ready = port_device_ready,
};

static void add_record(uint32_t id, uintptr_t pa, uint32_t format)
{
	table[table_len++] = (struct ce_twoplane_record){
		.id = id,
		.seq = 1,
		.pa = pa,
		.width = WIDTH,
		.height = HEIGHT,
		.stride_bytes = WIDTH * (format == CE_FORMAT_RGB565 ? 2 : 4),
		.format = format,
	};
}

/* ---- The engine ---- */

static struct ce_twoplane backend;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;

static const struct {
	uint32_t id;
	uint32_t format;
} buffers[] = {
	{APP_A, CE_FORMAT_RGB565},       {APP_B, CE_FORMAT_RGB565},
	{APP_NO_PA, CE_FORMAT_RGB565},   {APP_UNLISTED, CE_FORMAT_RGB565},
	{APP_XRGB, CE_FORMAT_XRGB8888},  {APP_NV12, CE_FORMAT_NV12},
	{SAFETY_0, CE_FORMAT_ARGB8888},  {SAFETY_1, CE_FORMAT_ARGB8888},
	{SAFETY_OTHER, CE_FORMAT_ARGB8888}, {SAFETY_UNLISTED, CE_FORMAT_ARGB8888},
	{SAFETY_565, CE_FORMAT_RGB565},
};

static bool xrgb_at_init = true;

static int start(void)
{
	memset(&fake, 0, sizeof(fake));
	fake.xrgb_ok = xrgb_at_init;
	table_len = 0;
	add_record(APP_A, (uintptr_t)fake.app_mem[0], CE_FORMAT_RGB565);
	add_record(APP_B, (uintptr_t)fake.app_mem[1], CE_FORMAT_RGB565);
	add_record(APP_NO_PA, 0, CE_FORMAT_RGB565);
	add_record(APP_XRGB, (uintptr_t)fake.app_mem[2], CE_FORMAT_XRGB8888);
	add_record(APP_NV12, (uintptr_t)fake.app_mem[3], CE_FORMAT_NV12);
	add_record(SAFETY_0, (uintptr_t)fake.safety_mem[0], CE_FORMAT_ARGB8888);
	add_record(SAFETY_1, (uintptr_t)fake.safety_mem[1], CE_FORMAT_ARGB8888);
	add_record(SAFETY_OTHER, (uintptr_t)fake.other_mem, CE_FORMAT_ARGB8888);
	add_record(SAFETY_565, (uintptr_t)fake.other_mem, CE_FORMAT_RGB565);

	CHECK(ce_twoplane_init(&backend, &hw, &port, &fake) == 0);
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	CHECK(engine != NULL);
	for (size_t i = 0; i < sizeof(buffers) / sizeof(buffers[0]); i++) {
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, WIDTH, HEIGHT, buffers[i].format};

		CHECK(ce_register_buffer(engine, buffers[i].id, &info) == CE_OK);
		CHECK(ce_finish_write(engine, buffers[i].id) == CE_OK);
	}
	return 0;
}

static ce_layer app_layer(uint32_t buffer)
{
	return (ce_layer){
		.buffer = buffer,
		.source = {0, 0, WIDTH, HEIGHT},
		.destination = {0, 0, WIDTH, HEIGHT},
		.z_order = 0,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static ce_layer safety_layer(uint32_t buffer)
{
	ce_layer l = app_layer(buffer);

	l.z_order = 10;
	l.blend = CE_BLEND_PREMULTIPLIED;
	return l;
}

/* Nothing reached the hardware, the engine or the buffers. */
static int untouched(void)
{
	ce_event e;

	CHECK(fake.writes == 0 && fake.set_app_calls == 0 && fake.enable_calls == 0 &&
	      fake.flip_calls == 0);
	CHECK(fake.commits == 0 && fake.latched == 0);
	CHECK(ce_poll_event(engine, &e) == 0);
	for (size_t i = 0; i < sizeof(buffers) / sizeof(buffers[0]); i++) {
		CHECK(ce_buffer_state(engine, buffers[i].id) == CE_BUFFER_READY);
	}
	return 0;
}

/* Presents `layers`: it must fail with `status`; if `reasons` is not 0 the
 * error info must carry all those CE_REJECT_* bits; if `layer` is not -1 it
 * must name that layer.
 */
static int expect_refused(const char *name, const ce_layer *layers, size_t count,
			  ce_status status, uint32_t reasons, int layer)
{
	ce_frame frame = {.layers = layers, .layer_count = count, .output = 0};
	ce_error_info info;
	uint64_t submission = 0xdeadbeef;
	ce_status rc;

	memset(&info, 0, sizeof(info));
	rc = ce_present(engine, &frame, &submission, &info);
	if (rc != status || info.status != status) {
		fprintf(stderr, "%s: expected status %d, got %d (info %d)\n", name, status, rc,
			info.status);
		return 1;
	}
	if ((info.reasons & reasons) != reasons || (reasons == 0 && info.reasons != 0)) {
		fprintf(stderr, "%s: expected reasons %#x, got %#x\n", name, reasons, info.reasons);
		return 1;
	}
	if (layer >= 0 && info.layer != (uint32_t)layer) {
		fprintf(stderr, "%s: expected layer %d, got %u\n", name, layer, info.layer);
		return 1;
	}
	if (submission != 0xdeadbeef) {
		fprintf(stderr, "%s: a submission %llu was handed out\n", name,
			(unsigned long long)submission);
		return 1;
	}
	if (untouched() != 0) {
		fprintf(stderr, "%s: something reached the hardware or the engine\n", name);
		return 1;
	}
	printf("ok %s\n", name);
	return 0;
}

#define CASE(name, expr) \
	do { \
		if (start() != 0 || (expr) != 0) { \
			fprintf(stderr, "FAILED %s\n", name); \
			failed++; \
		} \
	} while (0)

/* ---- The cases ---- */

/* Too many layers. */
static int too_many_layers(void)
{
	ce_layer l[3] = {safety_layer(SAFETY_0), app_layer(APP_A), app_layer(APP_B)};

	l[2].z_order = 5;
	return expect_refused("three_layers_on_two_planes", l, 3, CE_ERR_NO_PLANE, CE_REJECT_IN_USE,
			      -1);
}

static int layer_limit(void)
{
	ce_layer l[CE_MAX_LAYERS + 1];

	for (size_t i = 0; i < CE_MAX_LAYERS + 1; i++) {
		l[i] = app_layer(APP_A);
		l[i].z_order = (int32_t)i;
	}
	return expect_refused("more_layers_than_the_engine_takes", l, CE_MAX_LAYERS + 1,
			      CE_ERR_TOO_MANY_LAYERS, 0, -1);
}

/* Unsupported formats. */
static int format_nv12(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_NV12)};

	return expect_refused("app_layer_nv12", l, 2, CE_ERR_NO_PLANE, CE_REJECT_FORMAT, 1);
}

static int format_refused_by_driver(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_XRGB)};

	/* the capabilities were read at start-up with XRGB8888 listed; the
	 * driver now says no, and the backend's own check refuses */
	fake.xrgb_ok = false;
	return expect_refused("app_layer_xrgb_driver_stops_accepting", l, 2,
			      CE_ERR_BACKEND_REJECTED, 0, -1);
}

/* The driver does not take XRGB8888 from the start: the plane never lists it. */
static int format_not_listed(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_XRGB)};

	return expect_refused("app_layer_xrgb_not_listed", l, 2, CE_ERR_NO_PLANE,
			      CE_REJECT_FORMAT, 1);
}

static int format_safety_rgb565(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_565), app_layer(APP_A)};

	return expect_refused("safety_layer_rgb565", l, 2, CE_ERR_NO_PLANE, CE_REJECT_FORMAT, 0);
}

/* Geometry. */
static int bounds_offset(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_A)};

	l[1].destination.x = 10;
	return expect_refused("app_destination_offset", l, 2, CE_ERR_NO_PLANE,
			      CE_REJECT_FULL_OUTPUT, 1);
}

static int bounds_smaller(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_A)};

	l[1].destination.width = WIDTH / 2;
	l[1].source.width = WIDTH / 2;
	return expect_refused("app_destination_half_width", l, 2, CE_ERR_NO_PLANE,
			      CE_REJECT_FULL_OUTPUT, 1);
}

static int bounds_source_outside(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_A)};

	l[1].source.width = WIDTH + 1;
	return expect_refused("app_source_beyond_buffer", l, 2, CE_ERR_INVALID_SOURCE, 0, 1);
}

static int bounds_empty_destination(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_A)};

	l[1].destination.width = 0;
	return expect_refused("app_destination_empty", l, 2, CE_ERR_INVALID_DESTINATION, 0, 1);
}

/* The backend's own check. */
static int no_safety_layer(void)
{
	ce_layer l[1] = {app_layer(APP_A)};

	return expect_refused("frame_without_safety_layer", l, 1, CE_ERR_BACKEND_REJECTED, 0, -1);
}

static int safety_unknown_to_table(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_UNLISTED), app_layer(APP_A)};

	return expect_refused("safety_buffer_not_in_table", l, 2, CE_ERR_BACKEND_UNKNOWN_BUFFER, 0,
			      -1);
}

static int app_unknown_to_table(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_UNLISTED)};

	return expect_refused("app_buffer_not_in_table", l, 2, CE_ERR_BACKEND_UNKNOWN_BUFFER, 0,
			      -1);
}

static int app_without_address(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_NO_PA)};

	return expect_refused("app_buffer_address_zero", l, 2, CE_ERR_BACKEND_REJECTED, 0, -1);
}

static int safety_foreign_buffer(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_OTHER), app_layer(APP_A)};

	return expect_refused("safety_buffer_not_the_drivers", l, 2, CE_ERR_BACKEND_REJECTED, 0, -1);
}

/* A commit while a latch is unreported: the engine never does it, so the
 * backend's ops are called directly.
 */
static int backend_busy(void)
{
	ce_layer l[2] = {safety_layer(SAFETY_0), app_layer(APP_A)};
	ce_frame frame = {.layers = l, .layer_count = 2, .output = 0};
	ce_assignment a[2] = {
		{.layer = 0, .plane = CE_TWOPLANE_PLANE_SAFETY, .plane_index = 1,
		 .source = l[0].source, .destination = l[0].destination},
		{.layer = 1, .plane = CE_TWOPLANE_PLANE_APP, .plane_index = 0,
		 .source = l[1].source, .destination = l[1].destination},
	};
	ce_backend_event ev;

	/* one pending commit, latched at a frame start, its report not taken */
	backend.pending = true;
	backend.pending_sub = 1;
	backend.pending_count = 0;
	fake.cb(&fake, fake.cb_user);
	CHECK(backend.latched);
	CHECK(ce_twoplane_ops.check(&backend, &frame, a, 2) == CE_OK);
	CHECK(ce_twoplane_ops.commit(&backend, 2, &frame, a, 2) == CE_ERR_BACKEND_BUSY);
	CHECK(fake.writes == 0 && fake.commits == 0);
	CHECK(backend.latched && backend.latched_sub == 1);
	/* the unreported latch is still there to take */
	CHECK(ce_twoplane_ops.poll_event(&backend, &ev) && ev.submission == 1);
	printf("ok commit_with_unreported_latch\n");
	return 0;
}

int main(void)
{
	int failed = 0;

	CASE("three_layers_on_two_planes", too_many_layers());
	CASE("more_layers_than_the_engine_takes", layer_limit());
	CASE("app_layer_nv12", format_nv12());
	CASE("app_layer_xrgb_driver_stops_accepting", format_refused_by_driver());
	xrgb_at_init = false;
	CASE("app_layer_xrgb_not_listed", format_not_listed());
	xrgb_at_init = true;
	CASE("safety_layer_rgb565", format_safety_rgb565());
	CASE("app_destination_offset", bounds_offset());
	CASE("app_destination_half_width", bounds_smaller());
	CASE("app_source_beyond_buffer", bounds_source_outside());
	CASE("app_destination_empty", bounds_empty_destination());
	CASE("frame_without_safety_layer", no_safety_layer());
	CASE("safety_buffer_not_in_table", safety_unknown_to_table());
	CASE("app_buffer_not_in_table", app_unknown_to_table());
	CASE("app_buffer_address_zero", app_without_address());
	CASE("safety_buffer_not_the_drivers", safety_foreign_buffer());
	CASE("commit_with_unreported_latch", backend_busy());
	return failed != 0;
}
"####;
