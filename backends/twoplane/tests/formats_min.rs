//! Host test: pixel format and pitch of the two-plane backend's application
//! plane, behind a fake panel. A caller gives them through the integrator's
//! buffer record (`ce_twoplane_record`: `format`, `stride_bytes`), which the
//! backend hands to the driver's `set_app_buffer`; the fake driver's
//! `app_format_ok` takes RGB565, XRGB8888 and ARGB8888. Each case pins the
//! current behaviour. A host reference only, not a board result.

use std::path::PathBuf;
use std::process::{Command, Output};

const FLAGS: [&str; 5] = ["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"];

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn engine_include() -> PathBuf {
    backend_dir().join("../../crates/composition-ffi/include")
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

/// Builds the engine's static library in a nested cargo (as `twoplane.rs`
/// does) and returns its path from Cargo's JSON messages.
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
    messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter_map(|line| line.split_once("\"filenames\":["))
        .filter_map(|(_, rest)| rest.split_once(']'))
        .flat_map(|(list, _)| list.split('"').skip(1).step_by(2).map(str::to_owned))
        .map(PathBuf::from)
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "libcomposition_engine.a")
        })
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"))
}

fn build_and_run(arg: &str) -> String {
    let library = build_static_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    // One source file per case: the three tests run in parallel, and a shared
    // file could be compiled while another test is rewriting it.
    let source = dir.join(format!("formats_min_test_{arg}.c"));
    let program = dir.join(format!("composition_formats_min_{arg}"));
    std::fs::write(&source, C_PROGRAM).unwrap();
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    run(
        Command::new(cc)
            .args(FLAGS)
            .arg("-I")
            .arg(engine_include())
            .arg("-I")
            .arg(backend_dir())
            .arg(backend_dir().join("ce_twoplane.c"))
            .arg(&source)
            .arg(&library)
            .args(["-lpthread", "-ldl", "-lm"])
            .arg("-o")
            .arg(&program),
        "the C compiler",
    );
    let output = run(Command::new(&program).arg(arg), "the formats C test");
    let console = String::from_utf8_lossy(&output.stdout).into_owned();
    print!("{console}");
    console
}

/// Current behaviour: the formats the board scenes use are accepted and the
/// stride in the fake registers is width times bytes per pixel.
#[test]
fn board_formats_reach_the_registers() {
    build_and_run("formats");
}

/// Current behaviour: NV12 is refused (CE_ERR_NO_PLANE, reason FORMAT).
#[test]
fn unsupported_format() {
    build_and_run("unsupported");
}

/// Current behaviour: a short or odd stride is accepted and passed through.
#[test]
fn short_or_odd_stride() {
    build_and_run("stride");
}

const C_PROGRAM: &str = r##"
#include "ce_twoplane.h"
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "line %d: check failed: %s\n", __LINE__, #cond); \
			return 1; \
		} \
	} while (0)

enum { WIDTH = 800, HEIGHT = 480 };
enum { APP = 1, APP_SMALL = 2, SAFETY_0 = 10, SAFETY_1 = 11 };

struct regs {
	struct ce_twoplane_buf app;
	bool app_on;
	unsigned safety;
};

static struct fake {
	struct regs shadow, active;
	uint32_t commits, latched;
	unsigned writes;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][16];
	uint32_t app_mem[16];
	uint32_t small_mem[16];
} fake;

static void frame_start(void)
{
	if (fake.latched != fake.commits) {
		fake.active = fake.shadow;
		fake.latched = fake.commits;
	}
	if (fake.cb) {
		fake.cb(&fake, fake.cb_user);
	}
}

static void wrote(void)
{
	fake.commits++;
	fake.writes++;
}

static bool hw_format_ok(uint32_t f)
{
	return f == CE_FORMAT_RGB565 || f == CE_FORMAT_XRGB8888 || f == CE_FORMAT_ARGB8888;
}
static int hw_set_app(const void *d, const struct ce_twoplane_buf *b)
{
	(void)d;
	fake.shadow.app = *b;
	wrote();
	return 0;
}
static int hw_enable(const void *d, bool on)
{
	(void)d;
	fake.shadow.app_on = on;
	wrote();
	return 0;
}
static int hw_flip(const void *d)
{
	(void)d;
	fake.shadow.safety ^= 1u;
	wrote();
	return 0;
}
static void *hw_safety_buffer(const void *d, uint32_t *w, uint32_t *h, uint32_t *s)
{
	(void)d;
	*w = WIDTH;
	*h = HEIGHT;
	*s = WIDTH * 4;
	return fake.safety_mem[fake.shadow.safety ^ 1u];
}
static void *hw_safety_front(const void *d)
{
	(void)d;
	return fake.safety_mem[fake.active.safety];
}
static int hw_premul(const void *d, bool on) { (void)d; (void)on; return 0; }
static uint32_t hw_commits(const void *d) { (void)d; return fake.commits; }
static uint32_t hw_latched(const void *d) { (void)d; return fake.latched; }
static void hw_set_cb(const void *d, ce_twoplane_vsync_cb_t cb, void *u)
{
	(void)d;
	fake.cb = cb;
	fake.cb_user = u;
}

static const struct ce_twoplane_hw hw = {
	.app_format_ok = hw_format_ok,
	.set_app_buffer = hw_set_app,
	.enable_app_plane = hw_enable,
	.safety_flip = hw_flip,
	.safety_buffer = hw_safety_buffer,
	.safety_front = hw_safety_front,
	.safety_premultiplied = hw_premul,
	.commit_count = hw_commits,
	.latched_count = hw_latched,
	.set_vsync_callback = hw_set_cb,
};

static struct ce_twoplane_record table[4];

static unsigned int port_lock(void) { return 0; }
static void port_unlock(unsigned int k) { (void)k; }
static void port_wake(void *a) { (void)a; }
static const struct ce_twoplane_record *port_lookup(void *a, uint32_t id)
{
	(void)a;
	for (size_t i = 0; i < sizeof(table) / sizeof(table[0]); i++) {
		if (table[i].id == id) {
			return &table[i];
		}
	}
	return NULL;
}
static bool port_ready(const void *d) { (void)d; return true; }

static const struct ce_twoplane_port port = {
	.irq_lock = port_lock,
	.irq_unlock = port_unlock,
	.wake = port_wake,
	.lookup = port_lookup,
	.device_ready = port_ready,
};

static struct ce_twoplane backend;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;

/* A fresh driver, backend and engine; APP is the panel's size, APP_SMALL
 * is 400x240 (both RGB565, in the integrator's table and the engine's). */
static struct ce_twoplane_record app_rec;

static int start(void)
{
	memset(&fake, 0, sizeof(fake));
	table[0] = (struct ce_twoplane_record){APP, 1, (uintptr_t)fake.app_mem, WIDTH, HEIGHT,
					       WIDTH * 2, CE_FORMAT_RGB565};
	table[1] = (struct ce_twoplane_record){APP_SMALL, 1, (uintptr_t)fake.small_mem, 400, 240,
					       400 * 2, CE_FORMAT_RGB565};
	table[2] = (struct ce_twoplane_record){SAFETY_0, 0, (uintptr_t)fake.safety_mem[0], WIDTH,
					       HEIGHT, WIDTH * 4, CE_FORMAT_ARGB8888};
	table[3] = (struct ce_twoplane_record){SAFETY_1, 0, (uintptr_t)fake.safety_mem[1], WIDTH,
					       HEIGHT, WIDTH * 4, CE_FORMAT_ARGB8888};
	table[0] = app_rec.id ? app_rec : table[0];
	CHECK(ce_twoplane_init(&backend, &hw, &port, &fake) == 0);
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	CHECK(engine != NULL);
	for (size_t i = 0; i < 4; i++) {
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, table[i].width, table[i].height,
					     table[i].format};
		CHECK(ce_register_buffer(engine, table[i].id, &info) == CE_OK);
		CHECK(ce_finish_write(engine, table[i].id) == CE_OK);
	}
	return 0;
}

static ce_layer layer(uint32_t buffer, ce_rect src, ce_rect dst)
{
	return (ce_layer){.buffer = buffer, .source = src, .destination = dst,
			  .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_OPAQUE,
			  .transform = CE_TRANSFORM_NORMAL};
}

static ce_layer safety(void)
{
	ce_layer l = layer(SAFETY_0, (ce_rect){0, 0, WIDTH, HEIGHT},
			   (ce_rect){0, 0, WIDTH, HEIGHT});

	l.z_order = 10;
	l.blend = CE_BLEND_PREMULTIPLIED;
	return l;
}

static const ce_rect FULL = {0, 0, WIDTH, HEIGHT};

static int begin(uint32_t format, uint32_t stride)
{
	/* start() resets the fake, so the record is filled by a first call. */
	memset(&app_rec, 0, sizeof(app_rec));
	app_rec = (struct ce_twoplane_record){APP, 1, (uintptr_t)fake.app_mem, WIDTH, HEIGHT,
					       stride, format};
	CHECK(start() == 0);
	return 0;
}

static ce_status try_format(uint32_t format, uint32_t stride, ce_error_info *info)
{
	ce_layer layers[2];
	ce_frame frame = {.layers = layers, .layer_count = 2, .output = 0};
	uint64_t sub;

	layers[0] = safety();
	layers[1] = layer(APP, FULL, FULL);
	memset(info, 0, sizeof(*info));
	(void)format;
	(void)stride;
	return ce_present(engine, &frame, &sub, info);
}

static int board_formats(void)
{
	ce_error_info info;
	const struct { uint32_t format; uint32_t bpp; } f[] = {
		{CE_FORMAT_RGB565, 2}, {CE_FORMAT_XRGB8888, 4}, {CE_FORMAT_ARGB8888, 4}};

	for (size_t i = 0; i < 3; i++) {
		CHECK(begin(f[i].format, WIDTH * f[i].bpp) == 0);
		CHECK(try_format(f[i].format, 0, &info) == CE_OK);
		frame_start();
		CHECK(fake.latched == fake.commits && fake.shadow.app_on);
		CHECK(fake.active.app.format == f[i].format);
		CHECK(fake.active.app.stride_bytes == WIDTH * f[i].bpp);
	}
	return 0;
}

/* Current behaviour: a format the driver's app_format_ok does not take is
 * not offered by the plane, so the frame is refused by the engine with
 * CE_ERR_NO_PLANE and CE_REJECT_FORMAT among the reasons. Nothing is
 * written and no commit counted. */
static int unsupported_format(void)
{
	ce_error_info info;
	ce_status st;

	CHECK(begin(CE_FORMAT_NV12, WIDTH) == 0);
	st = try_format(0, 0, &info);
	CHECK(st == CE_ERR_NO_PLANE);
	CHECK((info.reasons & CE_REJECT_FORMAT) != 0);
	CHECK(fake.writes == 0 && fake.commits == 0);
	return 0;
}

/* Current behaviour: the backend does not check the stride. A stride below
 * width * bytes per pixel, and an odd one, are accepted and written to the
 * driver as they are; refusing one is the driver's set_app_buffer's job
 * (the i.MX 95 table's check_app_buffer does). Not a defect of the
 * backend's contract, but nothing in the backend stops a short row. */
static int short_stride(void)
{
	const uint32_t strides[] = {WIDTH * 2 - 2, WIDTH * 2 + 1};
	ce_error_info info;

	for (size_t i = 0; i < 2; i++) {
		CHECK(begin(CE_FORMAT_RGB565, strides[i]) == 0);
		CHECK(try_format(0, 0, &info) == CE_OK);
		CHECK(fake.shadow.app.stride_bytes == strides[i]);
		frame_start();
		CHECK(fake.latched == fake.commits && fake.active.app.stride_bytes == strides[i]);
	}
	return 0;
}

int main(int argc, char **argv)
{
	(void)argc;
	if (argv[1][0] == 'f') return board_formats();
	if (argv[1][0] == 'u') return unsupported_format();
	return short_stride();
}
"##;
