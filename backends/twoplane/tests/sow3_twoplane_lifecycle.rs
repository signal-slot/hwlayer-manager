//! SoW §3.3 (device loss, reconfiguration, timeout/cancellation, Plan
//! bound to the validated configuration), on the two-plane backend.
//! Evidence "read from source":
//!
//! * the backend reports only `CE_BACKEND_LATCHED`: `twoplane_poll_event`,
//!   backends/twoplane/ce_twoplane.c:233-250; its capabilities are fixed,
//!   `twoplane_capabilities`, ce_twoplane.c:73-100;
//! * the engine does not remember a loss: only the events collected during a
//!   commit make it fail, `Engine::commit`, crates/composition-core/src/
//!   engine.rs:421-458; a later commit is refused by the backend, so the
//!   double answers `CE_ERR_DEVICE_LOST` from `check` and `commit` after the
//!   loss (the real backend does not: ce_twoplane.c:158-203 never looks at
//!   the device again);
//! * the backend refuses a frame without a safety-plane layer:
//!   `twoplane_check`, ce_twoplane.c:114-124, so every frame here has one;
//! * event kinds and their order on loss: composition_engine.h:212-215 and
//!   :263-287; latch timeout: :364-368;
//! * the contract file it extends: tests/sow1_twoplane_contract.rs.
//!
//! **Host evidence only.** Not milestone evidence, nothing ran on a board
//! (issue #12).
//!
//! Method: the C backend is built with the system C compiler and driven
//! through the engine's C API, as in `sow1_twoplane_contract.rs`. Because the
//! backend itself never reports a device loss or a capability change, the
//! program puts a small test double between the engine and the real
//! `ce_twoplane_ops`: it forwards every call and can additionally inject a
//! `CE_BACKEND_DEVICE_LOST` / `CE_BACKEND_CAPABILITIES_CHANGED` event and
//! drop the safety plane from the reported capabilities, and fail every later
//! `check` and `commit` with `CE_ERR_DEVICE_LOST` once it has lost the device. So these tests
//! show what the engine does to this backend's commits and buffers, not that
//! the backend detects the conditions, or fails commits after a loss.
//!
//! Tests:
//!
//! * `latch_timeout`: a commit the backend never latches yields exactly one
//!   `CE_EVENT_LATCH_TIMEOUT`, stays pending, and a late latch is presented;
//! * `device_loss_drops_pending`: pending submission dropped, buffers
//!   released, `DEVICE_LOST` last, later commits `CE_ERR_DEVICE_LOST`;
//! * `device_loss_when_idle`: only `DEVICE_LOST`, then the same failure;
//! * `capability_change_replans`: a pending submission survives, later
//!   frames are planned against the new capabilities;
//! * `plane_events_never_come_from_the_backend` (ignored, gap): the backend
//!   has no source for these events;
//! * `old_plan_rejected_as_stale` (ignored, gap): the C ABI has no Plan
//!   object (`ce_present` plans and commits in one call), so "an old Plan is
//!   rejected" cannot be stated here; the Rust-level test is in
//!   crates/composition-core/tests.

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


/* A test double around the real backend: every call goes to ce_twoplane_ops.
 * Two additions the real backend lacks (see the file head): it can inject
 * a device-lost or a capabilities-changed event, and it can drop the safety
 * plane from the capabilities it reports. */
static bool inject_lost, inject_caps, drop_safety_plane, device_gone;
static void shim_caps(void *c, ce_capabilities *o)
{
	ce_twoplane_ops.capabilities(c, o);
	if (drop_safety_plane) o->plane_count = 1;
}
static ce_status shim_check(void *c, const ce_frame *f, const ce_assignment *a, size_t n)
{ return device_gone ? CE_ERR_DEVICE_LOST : ce_twoplane_ops.check(c, f, a, n); }
static ce_status shim_commit(void *c, uint64_t s, const ce_frame *f, const ce_assignment *a, size_t n)
{ return device_gone ? CE_ERR_DEVICE_LOST : ce_twoplane_ops.commit(c, s, f, a, n); }
static bool shim_poll(void *c, ce_backend_event *o)
{
	if (inject_lost) { inject_lost = false; device_gone = true; *o = (ce_backend_event){.kind = CE_BACKEND_DEVICE_LOST}; return true; }
	if (inject_caps) { inject_caps = false; *o = (ce_backend_event){.kind = CE_BACKEND_CAPABILITIES_CHANGED}; return true; }
	return ce_twoplane_ops.poll_event(c, o);
}
static const ce_backend_ops shim_ops = {shim_caps, shim_check, shim_commit, shim_poll};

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
	engine = ce_engine_init(storage, sizeof(storage), &shim_ops, &backend);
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


/* the real backend alone: device loss and capability change are not events
 * it ever reports */
static int backend_silent(void)
{
	ce_layer l[2] = {app(APP_A), safe(SAFE_0)};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	CHECK(ce_present(engine, &fr, NULL, NULL) == CE_OK);
	frame_start();
	drain();
	CHECK(strchr(seen, '?') == NULL);
	return 0;
}

static int device_loss(void)
{
	ce_layer l1[2] = {app(APP_A), safe(SAFE_0)};
	ce_layer l2[2] = {app(APP_B), safe(SAFE_1)};
	ce_frame f1 = {.layers = l1, .layer_count = 2, .output = 0};
	ce_frame f2 = {.layers = l2, .layer_count = 2, .output = 0};
	uint64_t s1, s2;
	char want[96];

	CHECK(ce_present(engine, &f1, &s1, NULL) == CE_OK);
	frame_start();
	drain(); /* f1 on screen */
	CHECK(ce_present(engine, &f2, &s2, NULL) == CE_OK); /* pending, never latched */
	inject_lost = true;
	drain();
	/* DROPPED pending, its buffers, then the one on screen, then DEVICE_LOST */
	snprintf(want, sizeof want, "?1 R%u R%u R%u R%u ?3 ", APP_B, SAFE_1, APP_A, SAFE_0);
	if (strcmp(seen, want) != 0) fprintf(stderr, "events: %s\n", seen);
	CHECK(strcmp(seen, want) == 0);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_READY && ce_buffer_state(engine, APP_B) == CE_BUFFER_READY);
	CHECK(ce_buffer_state(engine, SAFE_0) == CE_BUFFER_READY && ce_buffer_state(engine, SAFE_1) == CE_BUFFER_READY);
	/* later commits fail clearly, and write nothing */
	{
		uint32_t before = fake.writes;
		ce_error_info info;
		memset(&info, 0, sizeof info);
		CHECK(ce_present(engine, &f1, NULL, &info) == CE_ERR_DEVICE_LOST);
		CHECK(info.status == CE_ERR_DEVICE_LOST);
		CHECK(fake.writes == before);
		CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_READY);
	}
	return 0;
}

static int device_loss_idle(void)
{
	ce_layer l1[2] = {app(APP_A), safe(SAFE_0)};
	ce_frame f1 = {.layers = l1, .layer_count = 2, .output = 0};
	inject_lost = true;
	drain();
	CHECK(strcmp(seen, "?3 ") == 0); /* nothing pending: only DEVICE_LOST */
	CHECK(ce_present(engine, &f1, NULL, NULL) == CE_ERR_DEVICE_LOST);
	return 0;
}

static int caps_change(void)
{
	ce_layer l1[2] = {app(APP_A), safe(SAFE_0)};
	ce_layer l2[2] = {app(APP_B), safe(SAFE_1)};
	ce_frame f1 = {.layers = l1, .layer_count = 2, .output = 0};
	ce_frame f2 = {.layers = l2, .layer_count = 2, .output = 0};
	uint64_t s1, s2;
	char want[64];

	CHECK(ce_present(engine, &f1, &s1, NULL) == CE_OK); /* pending */
	/* the safety plane goes away; the backend says so */
	drop_safety_plane = true;
	inject_caps = true;
	drain();
	/* the pending submission stays valid and is not dropped */
	CHECK(strcmp(seen, "?4 ") == 0);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_SUBMITTED);
	frame_start();
	drain();
	snprintf(want, sizeof want, "P%llu ", (unsigned long long)s1);
	CHECK(strcmp(seen, want) == 0);
	/* later frames are planned against the new capabilities: no plane for
	 * the safety layer, refused, nothing written */
	{
		uint32_t before = fake.writes;
		ce_error_info info;
		memset(&info, 0, sizeof info);
		CHECK(ce_present(engine, &f2, &s2, &info) != CE_OK);
		CHECK(info.status != CE_OK);
		CHECK(fake.writes == before);
		CHECK(ce_buffer_state(engine, APP_B) == CE_BUFFER_READY);
	}
	/* capabilities restored: the same frame is accepted again */
	drop_safety_plane = false;
	inject_caps = true;
	drain();
	CHECK(strcmp(seen, "?4 ") == 0);
	CHECK(ce_present(engine, &f2, &s2, NULL) == CE_OK);
	return 0;
}

static int latch_timeout(void)
{
	ce_layer l1[2] = {app(APP_A), safe(SAFE_0)};
	ce_frame f1 = {.layers = l1, .layer_count = 2, .output = 0};
	uint64_t s1;
	char want[64];

	CHECK(ce_set_latch_timeout(engine, 10) == CE_OK);
	CHECK(ce_advance_time(engine, 100) == CE_OK);
	CHECK(ce_present(engine, &f1, &s1, NULL) == CE_OK);
	/* the backend never latches (no frame_start) */
	CHECK(ce_advance_time(engine, 109) == CE_OK);
	drain();
	CHECK(seen[0] == 0);
	CHECK(ce_advance_time(engine, 110) == CE_OK);
	drain();
	snprintf(want, sizeof want, "?5 ");
	CHECK(strcmp(seen, want) == 0);
	{
		ce_event e;
		/* reported once */
		CHECK(ce_advance_time(engine, 500) == CE_OK);
		CHECK(ce_poll_event(engine, &e) == 0);
	}
	/* the submission stays pending and its buffers stay in use */
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_SUBMITTED);
	CHECK(ce_begin_write(engine, APP_A) == CE_ERR_BUFFER_IN_USE);
	/* a late latch is still reported as presented */
	frame_start();
	drain();
	snprintf(want, sizeof want, "P%llu ", (unsigned long long)s1);
	CHECK(strcmp(seen, want) == 0);
	CHECK(ce_buffer_state(engine, APP_A) == CE_BUFFER_SCANNING);
	return 0;
}

int main(int argc, char **argv)
{
	if (argc != 2) return 2;
	start();
	if (build() != 0) return 3;
	if (!strcmp(argv[1], "backend_silent")) return backend_silent();
	if (!strcmp(argv[1], "device_loss")) return device_loss();
	if (!strcmp(argv[1], "device_loss_idle")) return device_loss_idle();
	if (!strcmp(argv[1], "caps_change")) return caps_change();
	if (!strcmp(argv[1], "latch_timeout")) return latch_timeout();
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
        let source = dir.join("sow3_twoplane_lifecycle.c");
        std::fs::write(&source, PROGRAM).unwrap();
        let exe = dir.join("sow3_twoplane_lifecycle");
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
fn latch_timeout() {
    scenario("latch_timeout");
}

#[test]
fn device_loss_drops_pending() {
    scenario("device_loss");
}

#[test]
fn device_loss_when_idle() {
    scenario("device_loss_idle");
}

#[test]
fn capability_change_replans() {
    scenario("caps_change");
}

#[test]
#[ignore = "gap: ce_twoplane.c's poll_event reports only CE_BACKEND_LATCHED and its capabilities are fixed; device loss and capability change need a source change (e.g. a device_ready re-check in poll_event and commit)"]
fn plane_events_never_come_from_the_backend() {
    // documents what scenario "backend_silent" shows today: the real backend
    // emits no DEVICE_LOST / CAPABILITIES_CHANGED; this should pass the day
    // the backend reports them, after which the ignore goes.
    scenario("backend_silent");
    panic!("gap: the backend cannot report device loss");
}

#[test]
#[ignore = "gap: the C ABI has no Plan object; staleness is only observable in Rust (composition-core)"]
fn old_plan_rejected_as_stale() {
    panic!("gap: not expressible through the C ABI");
}
