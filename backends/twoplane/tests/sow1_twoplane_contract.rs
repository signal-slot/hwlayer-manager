//! SoW §1 Objectives 7 and 8, on the host: the two-plane backend, an
//! MCU-style backend written in C, honours the contract the core's other
//! backends honour, seen only through the engine.
//!
//! **Host evidence only.** Nothing here ran on a board or under Zephyr; the
//! panel is the fake of `tests/c/twoplane_test.c` in miniature. It is not
//! milestone evidence for the AM62P work (issue #12).
//!
//! The backend is C and this crate forbids unsafe code, so (like
//! `latch_props.rs`) the test builds a C program with the system C compiler:
//! the backend, a fake panel and the engine's C API (`composition_engine.h`,
//! the C face of `composition_core::Engine` and `DisplayBackend`). After
//! construction the program calls only that API. The exceptions are the fake
//! panel's `frame_start`, which simulates the hardware latch like the
//! existing host tests do, and a direct call of `ce_twoplane_ops.capabilities`
//! and `.check`, because the C ABI has no entry that returns the engine's
//! capabilities: `ce_advise` takes them as arguments.
//!
//! One test per scenario; the program takes the scenario's name:
//!
//! * `capabilities`: one output, two planes (primary, overlay), formats,
//!   `replace_pending`;
//! * `validate_first`: `ce_advise` with the backend's `check` accepts a
//!   frame and writes nothing (no panel write, no state change, no event);
//!   the following `ce_present` is what commits;
//! * `reject_three_layers`: a third layer has no plane, nothing is written;
//! * `reject_format`: a format the panel's planes do not take is refused
//!   with `CE_REJECT_FORMAT`, nothing is written;
//! * `lifecycle`: commit, then latch, then release, in that order, and
//!   every submission is presented once;
//! * `no_reuse`: a buffer is not writable from commit until its release
//!   event.

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const PROGRAM: &str = r#"
#include "ce_twoplane.h"
#include "composition_engine.h"
#include <stdio.h>
#include <string.h>

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "%d: check failed: %s\n", __LINE__, #c); return 1; } } while (0)

enum { W = 64, H = 32 };
enum { APP_A = 1, APP_B = 2, XRGB = 3, VIDEO = 4, SAFE_0 = 10, SAFE_1 = 11 };

static struct {
	bool app_on; unsigned safety;
	bool a_on; unsigned a_safety;
	uint32_t commits, latched, writes;
	ce_twoplane_vsync_cb_t cb; void *cb_user;
	bool xrgb_ok;
	uint32_t safety_mem[2][4], app_mem[3][4];
} fake;

static void frame_start(void) /* the simulated hardware latch */
{
	if (fake.latched != fake.commits) { fake.a_on = fake.app_on; fake.a_safety = fake.safety; fake.latched = fake.commits; }
	if (fake.cb) fake.cb(&fake, fake.cb_user);
}
static void wrote(void) { fake.commits++; fake.writes++; }
static bool hw_fmt(uint32_t f) { return f == CE_FORMAT_RGB565 || f == CE_FORMAT_ARGB8888 || (f == CE_FORMAT_XRGB8888 && fake.xrgb_ok); }
static int hw_set(const void *d, const struct ce_twoplane_buf *b) { (void)d; (void)b; wrote(); return 0; }
static int hw_en(const void *d, bool e) { (void)d; fake.app_on = e; wrote(); return 0; }
static int hw_flip(const void *d) { (void)d; fake.safety ^= 1u; wrote(); return 0; }
static void *hw_sbuf(const void *d, uint32_t *w, uint32_t *h, uint32_t *s) { (void)d; *w = W; *h = H; *s = W * 4; return fake.safety_mem[fake.safety ^ 1u]; }
static void *hw_sfront(const void *d) { (void)d; return fake.safety_mem[fake.a_safety]; }
static int hw_pm(const void *d, bool on) { (void)d; (void)on; return 0; }
static uint32_t hw_cc(const void *d) { (void)d; return fake.commits; }
static uint32_t hw_lc(const void *d) { (void)d; return fake.latched; }
static void hw_cb(const void *d, ce_twoplane_vsync_cb_t cb, void *u) { (void)d; fake.cb = cb; fake.cb_user = u; }
static const struct ce_twoplane_hw hw = {hw_fmt, hw_set, hw_en, hw_flip, hw_sbuf, hw_sfront, hw_pm, hw_cc, hw_lc, hw_cb};

static struct ce_twoplane_record table[8];
static size_t table_len;
static unsigned int p_lock(void) { return 0; }
static void p_unlock(unsigned k) { (void)k; }
static void p_wake(void *a) { (void)a; }
static const struct ce_twoplane_record *p_lookup(void *a, uint32_t id)
{
	(void)a;
	for (size_t i = 0; i < table_len; i++) if (table[i].id == id) return &table[i];
	return NULL;
}
static bool p_ready(const void *d) { (void)d; return true; }
static const struct ce_twoplane_port port = {p_lock, p_unlock, p_wake, NULL, p_lookup, NULL, p_ready};

static struct ce_twoplane backend;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;

static void add(uint32_t id, uintptr_t pa, uint32_t fmt)
{
	table[table_len++] = (struct ce_twoplane_record){.id = id, .seq = 1, .pa = pa, .width = W, .height = H,
		.stride_bytes = W * (fmt == CE_FORMAT_RGB565 ? 2 : 4), .format = fmt};
}
static int reg(uint32_t id, uint32_t fmt)
{
	const ce_buffer_info info = {CE_MODIFIER_LINEAR, W, H, fmt};
	if (ce_register_buffer(engine, id, &info) != CE_OK) return 1;
	return ce_finish_write(engine, id) != CE_OK;
}
static void start(void)
{
	fake.xrgb_ok = true;
	add(APP_A, (uintptr_t)fake.app_mem[0], CE_FORMAT_RGB565);
	add(APP_B, (uintptr_t)fake.app_mem[1], CE_FORMAT_RGB565);
	add(SAFE_0, (uintptr_t)fake.safety_mem[0], CE_FORMAT_ARGB8888);
	add(SAFE_1, (uintptr_t)fake.safety_mem[1], CE_FORMAT_ARGB8888);
}
static int build(void)
{
	if (ce_twoplane_init(&backend, &hw, &port, &fake) != 0) return 1;
	if (!CE_ABI_CHECK()) return 1;
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	if (engine == NULL) return 1;
	if (reg(APP_A, CE_FORMAT_RGB565) || reg(APP_B, CE_FORMAT_RGB565) ||
	    reg(SAFE_0, CE_FORMAT_ARGB8888) || reg(SAFE_1, CE_FORMAT_ARGB8888)) return 1;
	return 0;
}
static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){.buffer = buffer, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
		.z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend, .transform = CE_TRANSFORM_NORMAL};
}
static ce_layer app(uint32_t b) { return layer(b, 0, CE_BLEND_OPAQUE); }
static ce_layer safe(uint32_t b) { return layer(b, 10, CE_BLEND_PREMULTIPLIED); }

/* The events taken, in order, as text: P<submission> presented, R<buffer>
 * released, ?<kind> other. */
static char seen[256];
static void drain(void)
{
	ce_event e;
	seen[0] = 0;
	while (ce_poll_event(engine, &e) == 1) {
		char t[32];
		if (e.kind == CE_EVENT_PRESENTED) snprintf(t, sizeof t, "P%llu ", (unsigned long long)e.submission);
		else if (e.kind == CE_EVENT_RELEASED) snprintf(t, sizeof t, "R%u ", e.buffer);
		else snprintf(t, sizeof t, "?%u ", e.kind);
		strncat(seen, t, sizeof seen - strlen(seen) - 1);
	}
}

static int capabilities(void)
{
	static ce_capabilities caps;
	memset(&caps, 0, sizeof caps);
	ce_twoplane_ops.capabilities(&backend, &caps);
	CHECK(caps.output_count == 1 && caps.outputs[0].width == W && caps.outputs[0].height == H);
	CHECK(caps.plane_count == 2);
	CHECK(caps.planes[0].kind == CE_PLANE_PRIMARY && caps.planes[1].kind == CE_PLANE_OVERLAY);
	CHECK(caps.planes[0].zpos_max < caps.planes[1].zpos_min);
	CHECK(caps.planes[0].format_count == 3 && caps.planes[1].format_count == 1);
	CHECK(caps.planes[1].formats[0].format == CE_FORMAT_ARGB8888);
	CHECK(caps.planes[0].blend_modes == (1u << CE_BLEND_OPAQUE));
	CHECK(caps.planes[1].blend_modes == (1u << CE_BLEND_PREMULTIPLIED));
	CHECK(caps.planes[0].outputs == 1u && caps.planes[1].outputs == 1u);
	CHECK(caps.replace_pending != 0);
	CHECK(caps.plane_count <= CE_MAX_PLANES && caps.output_count <= CE_MAX_OUTPUTS);
	return 0;
}

static ce_status backend_check(void *ctx, const ce_frame *f, const ce_assignment *a, size_t n)
{
	return ce_twoplane_ops.check(ctx, f, a, n);
}

static int validate_first(void)
{
	static ce_capabilities caps;
	ce_layer l[2] = {app(APP_A), safe(SAFE_0)};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	ce_buffer_entry bufs[4] = {
		{APP_A, {CE_MODIFIER_LINEAR, W, H, CE_FORMAT_RGB565}},
		{APP_B, {CE_MODIFIER_LINEAR, W, H, CE_FORMAT_RGB565}},
		{SAFE_0, {CE_MODIFIER_LINEAR, W, H, CE_FORMAT_ARGB8888}},
		{SAFE_1, {CE_MODIFIER_LINEAR, W, H, CE_FORMAT_ARGB8888}},
	};
	ce_advise_options opt;
	static ce_advice adv;
	ce_error_info info;
	uint64_t sub = 0;

	memset(&caps, 0, sizeof caps);
	memset(&opt, 0, sizeof opt);
	ce_twoplane_ops.capabilities(&backend, &caps);
	CHECK(CE_ABI_CHECK_ADVISE());
	CHECK(ce_advise(&caps, bufs, 4, &fr, &opt, backend_check, &backend, &adv, &info) == CE_OK);
	CHECK(adv.layer_count == 2 && !adv.has_compose);
	CHECK(adv.layers[0].placement == CE_PLACE_PLANE && adv.layers[1].placement == CE_PLACE_PLANE);
	CHECK(adv.layers[0].assignment.plane == CE_TWOPLANE_PLANE_APP);
	CHECK(adv.layers[1].assignment.plane == CE_TWOPLANE_PLANE_SAFETY);
	CHECK(fake.writes == 0 && fake.commits == 0 && !fake.app_on);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_READY && ce_buffer_state(engine, SAFE_0) == CE_BUFFER_READY);
	drain();
	CHECK(seen[0] == 0);
	/* a frame the backend's check refuses (an application buffer on the
	 * safety plane): never placed on the planes, and still nothing written */
	ce_layer bad[2] = {app(APP_A), safe(APP_B)};
	ce_frame bf = {.layers = bad, .layer_count = 2, .output = 0};
	ce_status rc = ce_advise(&caps, bufs, 4, &bf, &opt, backend_check, &backend, &adv, &info);
	CHECK(rc != CE_OK || adv.layers[1].placement != CE_PLACE_PLANE);
	CHECK(fake.writes == 0);
	/* only the present commits */
	CHECK(ce_present(engine, &fr, &sub, NULL) == CE_OK);
	CHECK(fake.writes > 0 && fake.commits > 0);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_SUBMITTED);
	return 0;
}

static int reject_three_layers(void)
{
	ce_layer l[3] = {app(APP_A), safe(SAFE_0), layer(APP_B, 5, CE_BLEND_OPAQUE)};
	ce_frame fr = {.layers = l, .layer_count = 3, .output = 0};
	ce_error_info info;
	uint64_t sub = 0;

	memset(&info, 0, sizeof info);
	ce_status rc = ce_present(engine, &fr, &sub, &info);
	CHECK(rc != CE_OK);
	CHECK(rc == CE_ERR_NO_PLANE || rc == CE_ERR_TOO_MANY_LAYERS);
	CHECK(info.status == rc);
	CHECK(fake.writes == 0 && fake.commits == 0);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_READY);
	CHECK(ce_buffer_state(engine, APP_B) == CE_BUFFER_READY);
	CHECK(ce_buffer_state(engine, SAFE_0) == CE_BUFFER_READY);
	drain();
	CHECK(seen[0] == 0);
	/* the two-layer frame is still accepted: the refusal left no state behind */
	ce_frame two = {.layers = l, .layer_count = 2, .output = 0};
	CHECK(ce_present(engine, &two, &sub, NULL) == CE_OK);
	return 0;
}

static int reject_format(void)
{
	ce_error_info info;
	ce_layer v[2] = {app(VIDEO), safe(SAFE_0)};
	ce_frame fv = {.layers = v, .layer_count = 2, .output = 0};
	ce_layer x[2] = {app(XRGB), safe(SAFE_0)};
	ce_frame fx = {.layers = x, .layer_count = 2, .output = 0};

	/* NV12: no plane of the panel takes it */
	CHECK(reg(VIDEO, CE_FORMAT_NV12) == 0);
	memset(&info, 0, sizeof info);
	CHECK(ce_present(engine, &fv, NULL, &info) == CE_ERR_NO_PLANE);
	CHECK(info.reasons & CE_REJECT_FORMAT);
	/* XRGB8888 where the driver says the plane does not take it */
	CHECK(reg(XRGB, CE_FORMAT_XRGB8888) == 0);
	memset(&info, 0, sizeof info);
	CHECK(ce_present(engine, &fx, NULL, &info) == CE_ERR_NO_PLANE);
	CHECK(info.reasons & CE_REJECT_FORMAT);
	CHECK(fake.writes == 0 && fake.commits == 0);
	CHECK(ce_buffer_state(engine, VIDEO) == CE_BUFFER_READY && ce_buffer_state(engine, XRGB) == CE_BUFFER_READY);
	return 0;
}

static int lifecycle(void)
{
	ce_layer l1[2] = {app(APP_A), safe(SAFE_0)};
	ce_layer l2[2] = {app(APP_A), safe(SAFE_1)};
	ce_layer l3[2] = {app(APP_B), safe(SAFE_1)};
	ce_frame f1 = {.layers = l1, .layer_count = 2, .output = 0};
	ce_frame f2 = {.layers = l2, .layer_count = 2, .output = 0};
	ce_frame f3 = {.layers = l3, .layer_count = 2, .output = 0};
	uint64_t s1, s2, s3;
	char want[64];

	CHECK(ce_present(engine, &f1, &s1, NULL) == CE_OK);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_SUBMITTED && ce_buffer_state(engine, SAFE_0) == CE_BUFFER_SUBMITTED);
	drain();
	CHECK(seen[0] == 0); /* accepted is not shown: no event before the latch */
	frame_start();
	drain();
	snprintf(want, sizeof want, "P%llu ", (unsigned long long)s1);
	CHECK(strcmp(seen, want) == 0); /* presented, nothing released yet */
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_SCANNING && ce_buffer_state(engine, SAFE_0) == CE_BUFFER_SCANNING);

	CHECK(ce_present(engine, &f2, &s2, NULL) == CE_OK);
	frame_start();
	drain();
	snprintf(want, sizeof want, "P%llu R%u ", (unsigned long long)s2, SAFE_0);
	CHECK(strcmp(seen, want) == 0); /* the latch is reported before the release it causes */
	CHECK(ce_buffer_state(engine, SAFE_0) == CE_BUFFER_READY);

	CHECK(ce_present(engine, &f3, &s3, NULL) == CE_OK);
	frame_start();
	drain();
	snprintf(want, sizeof want, "P%llu R%u ", (unsigned long long)s3, APP_A);
	CHECK(strcmp(seen, want) == 0);
	CHECK(s1 < s2 && s2 < s3);
	frame_start(); /* nothing committed: nothing reported */
	drain();
	CHECK(seen[0] == 0);
	return 0;
}

static int no_reuse(void)
{
	ce_layer l1[2] = {app(APP_A), safe(SAFE_0)};
	ce_layer l2[2] = {app(APP_B), safe(SAFE_1)};
	ce_frame f1 = {.layers = l1, .layer_count = 2, .output = 0};
	ce_frame f2 = {.layers = l2, .layer_count = 2, .output = 0};

	CHECK(ce_present(engine, &f1, NULL, NULL) == CE_OK);
	CHECK(ce_begin_write(engine, APP_A) == CE_ERR_BUFFER_IN_USE); /* submitted */
	frame_start();
	drain();
	CHECK(ce_begin_write(engine, APP_A) == CE_ERR_BUFFER_IN_USE); /* on screen */
	CHECK(ce_unregister_buffer(engine, SAFE_0) != CE_OK);
	CHECK(ce_present(engine, &f2, NULL, NULL) == CE_OK);
	/* committed, not latched: the first frame's buffers are still on screen */
	CHECK(ce_begin_write(engine, APP_A) == CE_ERR_BUFFER_IN_USE);
	CHECK(ce_begin_write(engine, SAFE_0) == CE_ERR_BUFFER_IN_USE);
	frame_start();
	/* latched, release event not taken yet: still not reusable */
	CHECK(ce_begin_write(engine, APP_A) == CE_ERR_BUFFER_IN_USE);
	drain();
	CHECK(strstr(seen, "R1 ") != NULL && strstr(seen, "R10 ") != NULL);
	CHECK(ce_begin_write(engine, APP_A) == CE_OK);
	CHECK(ce_begin_write(engine, SAFE_0) == CE_OK);
	/* the second frame's buffers stay locked */
	CHECK(ce_begin_write(engine, APP_B) == CE_ERR_BUFFER_IN_USE);
	CHECK(ce_begin_write(engine, SAFE_1) == CE_ERR_BUFFER_IN_USE);
	return 0;
}

int main(int argc, char **argv)
{
	if (argc != 2) return 2;
	start();
	if (strcmp(argv[1], "reject_format") == 0) fake.xrgb_ok = false;
	if (build() != 0) return 3;
	if (!strcmp(argv[1], "capabilities")) return capabilities();
	if (!strcmp(argv[1], "validate_first")) return validate_first();
	if (!strcmp(argv[1], "reject_three_layers")) return reject_three_layers();
	if (!strcmp(argv[1], "reject_format")) {
		add(VIDEO, (uintptr_t)fake.app_mem[2], CE_FORMAT_NV12);
		add(XRGB, (uintptr_t)fake.app_mem[2], CE_FORMAT_XRGB8888);
		return reject_format();
	}
	if (!strcmp(argv[1], "lifecycle")) return lifecycle();
	if (!strcmp(argv[1], "no_reuse")) return no_reuse();
	return 4;
}
"#;

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(command: &mut Command, what: &str) -> std::process::Output {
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

/// The engine's static library, from a nested cargo (see `tests/twoplane.rs`).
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
    let name = "libcomposition_engine.a";
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .find_map(|line| {
            let end = line.find(name)? + name.len();
            let start = line[..end].rfind('"')? + 1;
            Some(PathBuf::from(&line[start..end]))
        })
        .unwrap_or_else(|| panic!("cargo reported no {name}:\n{messages}"));
    assert!(
        library.exists(),
        "no static library at {}",
        library.display()
    );
    library
}

fn program() -> &'static PathBuf {
    static PATH: OnceLock<PathBuf> = OnceLock::new();
    PATH.get_or_init(|| {
        let library = build_static_library();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let source = dir.join("sow1_twoplane_contract.c");
        std::fs::write(&source, PROGRAM).unwrap();
        let exe = dir.join("sow1_twoplane_contract");
        run(
            Command::new(std::env::var("CC").unwrap_or_else(|_| "cc".into()))
                .args(["-std=c11", "-Wall", "-Wextra", "-Werror"])
                .arg("-I")
                .arg(backend_dir().join("../../crates/composition-ffi/include"))
                .arg("-I")
                .arg(backend_dir())
                .arg(&source)
                .arg(backend_dir().join("ce_twoplane.c"))
                .arg(&library)
                .args(["-lpthread", "-ldl", "-lm"])
                .arg("-o")
                .arg(&exe),
            "the C compiler",
        );
        exe
    })
}

fn scenario(name: &str) {
    run(Command::new(program()).arg(name), name);
}

#[test]
fn capabilities() {
    scenario("capabilities");
}

#[test]
fn validate_before_commit() {
    scenario("validate_first");
}

#[test]
fn three_layers_rejected() {
    scenario("reject_three_layers");
}

#[test]
fn unsupported_format_rejected() {
    scenario("reject_format");
}

#[test]
fn commit_latch_release_in_order() {
    scenario("lifecycle");
}

#[test]
fn no_buffer_reuse_before_release() {
    scenario("no_reuse");
}
