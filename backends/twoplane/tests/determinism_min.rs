//! Determinism of the two-plane backend, minimal.
//!
//! The same fixed sequence of three commits (flip the safety plane, enable
//! the application plane, switch the application plane to another buffer),
//! with one frame start after each, is run twice and what is observable
//! afterwards is compared: the two runs must print the same text.
//!
//! The fake panel exposes no register-write log as of this commit (the
//! backend writes through the `ce_twoplane_hw` table; the fake only keeps
//! counters), and none is added here. What is compared per step is: the
//! submission number, the panel's commit and latched counts, the write
//! counters (application buffer sets, enables, safety flips), the plane
//! registers the fake holds (shadow and active), the backend's own state
//! (pending, latched, vsyncs, app plane, buffer and frame number), the
//! engine's events (presented, dropped, released, others) and each buffer's
//! state. No address is printed.
//!
//! Test 1 runs the sequence on two fresh backends and panels in one process.
//! Test 2 runs it twice on one backend struct, torn down in the only way the
//! code offers (a new panel and `ce_twoplane_init` again, see `reinit.rs`).
//! The C is built with the system C compiler like `tests/twoplane.rs`.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const RUNNER: &str = r#"
#include "ce_twoplane.h"
#include "composition_engine.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { W = 64, H = 32 };
enum { APP1 = 1, APP2 = 2, SAFE0 = 10, SAFE1 = 11 };

struct regs { bool app_on; unsigned safety; };
static struct {
	struct regs shadow, active;
	uint32_t commits, latched;
	unsigned writes, enable_on, set_app, flips, wakes;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][4];
	uint32_t app_mem[2][4];
} fake;

static void frame_start(void)
{
	if (fake.latched != fake.commits) {
		fake.active = fake.shadow;
		fake.latched = fake.commits;
	}
	if (fake.cb) fake.cb(&fake, fake.cb_user);
}
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b)
{ (void)d; (void)b; fake.set_app++; fake.commits++; fake.writes++; return 0; }
static int hw_enable_app_plane(const void *d, bool e)
{
	(void)d; fake.shadow.app_on = e; if (e) fake.enable_on++;
	fake.commits++; fake.writes++; return 0;
}
static int hw_safety_flip(const void *d)
{ (void)d; fake.shadow.safety ^= 1u; fake.flips++; fake.commits++; fake.writes++; return 0; }
static void *hw_safety_buffer(const void *d, uint32_t *w, uint32_t *h, uint32_t *s)
{ (void)d; *w = W; *h = H; *s = W * 4; return fake.safety_mem[fake.shadow.safety ^ 1u]; }
static void *hw_safety_front(const void *d) { (void)d; return fake.safety_mem[fake.active.safety]; }
static int hw_safety_premultiplied(const void *d, bool on) { (void)d; (void)on; return 0; }
static uint32_t hw_commit_count(const void *d) { (void)d; return fake.commits; }
static uint32_t hw_latched_count(const void *d) { (void)d; return fake.latched; }
static void hw_set_vsync_callback(const void *d, ce_twoplane_vsync_cb_t cb, void *u)
{ (void)d; fake.cb = cb; fake.cb_user = u; }
static const struct ce_twoplane_hw hw = {
	hw_app_format_ok, hw_set_app_buffer, hw_enable_app_plane, hw_safety_flip,
	hw_safety_buffer, hw_safety_front, hw_safety_premultiplied, hw_commit_count,
	hw_latched_count, hw_set_vsync_callback,
};

static struct ce_twoplane_record table[4];
static unsigned int port_irq_lock(void) { return 0; }
static void port_irq_unlock(unsigned key) { (void)key; }
static void port_wake(void *a) { (void)a; fake.wakes++; }
static const struct ce_twoplane_record *port_lookup(void *a, uint32_t id)
{
	(void)a;
	for (size_t i = 0; i < 4; i++) if (table[i].id == id) return &table[i];
	return NULL;
}
static bool port_ready(const void *d) { (void)d; return true; }
static const struct ce_twoplane_port port = {
	port_irq_lock, port_irq_unlock, port_wake, NULL, port_lookup, NULL, port_ready,
};

static struct ce_twoplane backend_a, backend_b;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;
static const uint32_t ids[4] = {APP1, APP2, SAFE0, SAFE1};

static void fresh_panel(void)
{
	memset(&fake, 0, sizeof(fake));
	table[0] = (struct ce_twoplane_record){APP1, 1, (uintptr_t)fake.app_mem[0], W, H, W * 2,
					       CE_FORMAT_RGB565};
	table[1] = (struct ce_twoplane_record){APP2, 1, (uintptr_t)fake.app_mem[1], W, H, W * 2,
					       CE_FORMAT_RGB565};
	table[2] = (struct ce_twoplane_record){SAFE0, 0, (uintptr_t)fake.safety_mem[0], W, H, W * 4,
					       CE_FORMAT_ARGB8888};
	table[3] = (struct ce_twoplane_record){SAFE1, 0, (uintptr_t)fake.safety_mem[1], W, H, W * 4,
					       CE_FORMAT_ARGB8888};
}

static void register_buffers(void)
{
	for (int i = 0; i < 4; i++) {
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, W, H,
					     ids[i] >= 10 ? CE_FORMAT_ARGB8888 : CE_FORMAT_RGB565};
		if (ce_register_buffer(engine, ids[i], &info) != CE_OK ||
		    ce_finish_write(engine, ids[i]) != CE_OK) exit(5);
	}
}

/* Backend b on the panel, and a new engine in the same storage; the
 * buffers are registered and ready when `buffers` is set. */
static void start(struct ce_twoplane *b, bool buffers)
{
	if (ce_twoplane_init(b, &hw, &port, &fake) != 0) exit(3);
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, b);
	if (engine == NULL) exit(4);
	if (buffers) register_buffers();
}

static int present(uint32_t app, uint32_t safety, uint64_t *sub)
{
	ce_layer l[2];
	unsigned n = 0;
	l[n++] = (ce_layer){.buffer = safety, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			    .z_order = 10, .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_PREMULTIPLIED,
			    .transform = CE_TRANSFORM_NORMAL};
	if (app != 0)
		l[n++] = (ce_layer){.buffer = app, .source = {0, 0, W, H},
				    .destination = {0, 0, W, H}, .z_order = 0,
				    .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_OPAQUE,
				    .transform = CE_TRANSFORM_NORMAL};
	ce_frame fr = {.layers = l, .layer_count = n, .output = 0};
	return ce_present(engine, &fr, sub, NULL);
}

/* One line with everything observable at a step. No addresses. */
static void observe(const char *tag, int step, int rc, uint64_t sub, struct ce_twoplane *b)
{
	ce_event e;
	unsigned p = 0, d = 0, r = 0, o = 0;
	while (ce_poll_event(engine, &e) == 1) {
		if (e.kind == CE_EVENT_PRESENTED) p++;
		else if (e.kind == CE_EVENT_DROPPED) d++;
		else if (e.kind == CE_EVENT_RELEASED) r++;
		else o++;
	}
	printf("%s step=%d rc=%d sub=%llu commits=%u latched=%u set_app=%u enable_on=%u flips=%u "
	       "writes=%u shadow=%d/%u active=%d/%u pending=%d b_latched=%d vsyncs=%u app_on=%d "
	       "app_id=%u app_seq=%u pending_count=%u events=%u/%u/%u/%u bufs=%d,%d,%d,%d\n",
	       tag, step, rc, (unsigned long long)sub, fake.commits, fake.latched, fake.set_app,
	       fake.enable_on, fake.flips, fake.writes, fake.shadow.app_on, fake.shadow.safety,
	       fake.active.app_on, fake.active.safety, b->pending, b->latched, b->vsyncs, b->app_on,
	       b->app_id, b->app_seq, b->pending_count, p, d, r, o, ce_buffer_state(engine, APP1),
	       ce_buffer_state(engine, APP2), ce_buffer_state(engine, SAFE0),
	       ce_buffer_state(engine, SAFE1));
}

/* The fixed sequence: three commits, a frame start after each. */
static void sequence(const char *tag, struct ce_twoplane *b)
{
	uint64_t s = 0;
	int rc;

	rc = present(0, SAFE1, &s);
	observe(tag, 1, rc, s, b);
	frame_start();
	observe(tag, 2, 0, s, b);
	rc = present(APP1, SAFE1, &s);
	observe(tag, 3, rc, s, b);
	frame_start();
	observe(tag, 4, 0, s, b);
	rc = present(APP2, SAFE1, &s);
	observe(tag, 5, rc, s, b);
	frame_start();
	observe(tag, 6, 0, s, b);
}

int main(int argc, char **argv)
{
	if (argc != 2) return 2;
	if (strcmp(argv[1], "two_backends") == 0) {
		fresh_panel();
		start(&backend_a, true);
		sequence("A", &backend_a);
		fresh_panel();
		memset(&backend_b, 0xA5, sizeof(backend_b));
		start(&backend_b, true);
		sequence("B", &backend_b);
	} else if (strcmp(argv[1], "reinit") == 0) {
		fresh_panel();
		start(&backend_a, true);
		sequence("A", &backend_a);
		fresh_panel();
		memset(&backend_a, 0xA5, sizeof(backend_a));
		start(&backend_a, true);
		sequence("B", &backend_a);
	} else {
		return 2;
	}
	return 0;
}
"#;

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn engine_include() -> PathBuf {
    backend_dir().join("../../crates/composition-ffi/include")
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

/// The engine's static library, built by a nested cargo (see
/// `tests/twoplane.rs`); its path is the one Cargo reports.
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
        .find_map(|line| {
            let end = line.find("libcomposition_engine.a")? + "libcomposition_engine.a".len();
            let start = line[..end].rfind('"')? + 1;
            Some(PathBuf::from(&line[start..end]))
        });
    let library =
        library.unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "no static library at {}",
        library.display()
    );
    library
}

fn runner() -> &'static PathBuf {
    static RUNNER_PATH: OnceLock<PathBuf> = OnceLock::new();
    RUNNER_PATH.get_or_init(|| {
        let library = build_static_library();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let source = dir.join("determinism_min_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("determinism_min_runner");
        run(
            Command::new(std::env::var("CC").unwrap_or_else(|_| "cc".into()))
                .args(["-std=c11", "-Wall", "-Wextra", "-Werror"])
                .arg("-I")
                .arg(engine_include())
                .arg("-I")
                .arg(backend_dir())
                .arg(&source)
                .arg(backend_dir().join("ce_twoplane.c"))
                .arg(&library)
                .args(["-lpthread", "-ldl", "-lm"])
                .arg("-o")
                .arg(&program),
            "the C compiler",
        );
        program
    })
}

/// What the program printed for a scenario: the lines of run A and run B with
/// the tag removed.
fn runs(scenario: &str) -> (Vec<String>, Vec<String>) {
    let output = run(Command::new(runner()).arg(scenario), scenario);
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    print!("{text}");
    let strip = |tag: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix(tag))
            .map(str::to_string)
            .collect()
    };
    (strip("A "), strip("B "))
}

/// Two fresh backends on two fresh panels give the same output.
#[test]
fn same_sequence_on_two_fresh_backends_is_identical() {
    let (a, b) = runs("two_backends");
    assert_eq!(a.len(), 6, "six observations per run");
    assert!(
        a[5].contains("commits=4 latched=4"),
        "every commit latched: {}",
        a[5]
    );
    assert_eq!(a, b);
}

/// The sequence run again on one backend struct after teardown and re-init
/// equals the first run.
#[test]
fn same_sequence_after_reinit_is_identical() {
    let (a, b) = runs("reinit");
    assert_eq!(a.len(), 6, "six observations per run");
    assert_eq!(a, b);
}
