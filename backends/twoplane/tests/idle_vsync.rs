//! Idle vsyncs of the two-plane backend: frame starts with no commit pending.
//!
//! The backend is C (`ce_twoplane.c`) and this crate forbids unsafe code, so
//! the test builds a C program (a fake panel with the register writes
//! counted, the backend and the engine's C API, with the system C compiler
//! like `tests/counter_wrap.rs`) and runs it with the hardware's commit and
//! latched counts starting at a value and with a number of idle vsyncs, both
//! given on the command line. It prints what the fake panel saw, as
//! differences from the start. Four things are asserted:
//!
//! * vsyncs with no pending commit change neither count and write no plane
//!   register;
//! * long idle stretches, the counters sitting just below, on and just past
//!   the 32-bit wrap, produce no events at all (no spurious release or
//!   latch), while the engine is still woken at every vsync;
//! * the first commit after a long idle is not reported before a vsync and is
//!   latched by the very next one;
//! * the counters crossing the wrap right after an idle stretch change
//!   nothing in the trace.

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const RUNNER: &str = r#"
#include "ce_twoplane.h"
#include "composition_engine.h"
#include <stdio.h>
#include <stdlib.h>

enum { W = 64, H = 32 };
enum { APP_A = 1, APP_B = 2, SAFETY_0 = 10, SAFETY_1 = 11 };

static struct {
	uint32_t commits, latched;
	unsigned writes, wakes;
	bool safety_back;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][4];
	uint32_t app_mem[2][4];
} fake;

/* A frame start: the hardware latches what was written, then the interrupt. */
static void vsync(void)
{
	fake.latched = fake.commits;
	if (fake.cb != NULL) fake.cb(&fake, fake.cb_user);
}
static void wrote(void) { fake.commits++; fake.writes++; }
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565 || f == CE_FORMAT_ARGB8888; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b) { (void)d; (void)b; wrote(); return 0; }
static int hw_enable_app_plane(const void *d, bool e) { (void)d; (void)e; wrote(); return 0; }
static int hw_safety_flip(const void *d) { (void)d; fake.safety_back = !fake.safety_back; wrote(); return 0; }
static void *hw_safety_buffer(const void *d, uint32_t *w, uint32_t *h, uint32_t *s)
{
	(void)d; *w = W; *h = H; *s = W * 4;
	return fake.safety_mem[fake.safety_back ? 0 : 1];
}
static void *hw_safety_front(const void *d) { (void)d; return fake.safety_mem[fake.safety_back ? 1 : 0]; }
static int hw_safety_premultiplied(const void *d, bool on) { (void)d; (void)on; return 0; }
static uint32_t hw_commit_count(const void *d) { (void)d; return fake.commits; }
static uint32_t hw_latched_count(const void *d) { (void)d; return fake.latched; }
static void hw_set_vsync_callback(const void *d, ce_twoplane_vsync_cb_t cb, void *u)
{
	(void)d; fake.cb = cb; fake.cb_user = u;
}
static const struct ce_twoplane_hw hw = {
	hw_app_format_ok, hw_set_app_buffer, hw_enable_app_plane, hw_safety_flip,
	hw_safety_buffer, hw_safety_front, hw_safety_premultiplied, hw_commit_count,
	hw_latched_count, hw_set_vsync_callback,
};

static struct ce_twoplane_record table[4];
static size_t table_len;
static unsigned int port_irq_lock(void) { return 0; }
static void port_irq_unlock(unsigned key) { (void)key; }
static void port_wake(void *a) { (void)a; fake.wakes++; }
static const struct ce_twoplane_record *port_lookup(void *a, uint32_t id)
{
	(void)a;
	for (size_t i = 0; i < table_len; i++) if (table[i].id == id) return &table[i];
	return NULL;
}
static bool port_ready(const void *d) { (void)d; return true; }
static const struct ce_twoplane_port port = {
	port_irq_lock, port_irq_unlock, port_wake, NULL, port_lookup, NULL, port_ready,
};
static void add_record(uint32_t id, uintptr_t pa, uint32_t format)
{
	table[table_len++] = (struct ce_twoplane_record){
		.id = id, .seq = 1, .pa = pa, .width = W, .height = H,
		.stride_bytes = W * (format == CE_FORMAT_RGB565 ? 2 : 4), .format = format};
}

static struct ce_twoplane backend;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){.buffer = buffer, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
			  .transform = CE_TRANSFORM_NORMAL};
}
/* Differences only, so that the lines do not depend on the start. */
static void state(const char *what, uint32_t base)
{
	printf("%s pending=%u commits=%u latched=%u writes=%u wakes=%u\n", what,
	       (unsigned)(fake.commits - fake.latched), (unsigned)(fake.commits - base),
	       (unsigned)(fake.latched - base), fake.writes, fake.wakes);
}
static void drain(const char *what)
{
	ce_event e;
	unsigned presented = 0, dropped = 0, released = 0, other = 0;
	int32_t rc;
	while ((rc = ce_poll_event(engine, &e)) == 1) {
		if (e.kind == CE_EVENT_PRESENTED) presented++;
		else if (e.kind == CE_EVENT_DROPPED) dropped++;
		else if (e.kind == CE_EVENT_RELEASED) released++;
		else other++;
	}
	printf("%s events presented=%u dropped=%u released=%u other=%u rc=%d\n", what,
	       presented, dropped, released, other, (int)rc);
}
static int present(uint32_t app, uint32_t safety)
{
	ce_layer l[2] = {layer(safety, 10, CE_BLEND_PREMULTIPLIED), layer(app, 0, CE_BLEND_OPAQUE)};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	ce_error_info info = {0};
	uint64_t s = 0;
	return ce_present(engine, &fr, &s, &info);
}
static void idle(unsigned n, const char *what, uint32_t base)
{
	/* polled now and then, as the engine's owner does */
	for (unsigned i = 0; i < n; i++) {
		vsync();
		if (i % 1024 == 0) drain(what);
	}
	drain(what);
	state(what, base);
}

int main(int argc, char **argv)
{
	uint32_t base;
	unsigned n;

	if (argc != 3) return 2;
	base = (uint32_t)strtoul(argv[1], NULL, 0);
	n = (unsigned)strtoul(argv[2], NULL, 0);
	fake.commits = fake.latched = base;
	add_record(APP_A, (uintptr_t)fake.app_mem[0], CE_FORMAT_RGB565);
	add_record(APP_B, (uintptr_t)fake.app_mem[1], CE_FORMAT_RGB565);
	add_record(SAFETY_0, (uintptr_t)fake.safety_mem[0], CE_FORMAT_ARGB8888);
	add_record(SAFETY_1, (uintptr_t)fake.safety_mem[1], CE_FORMAT_ARGB8888);
	if (ce_twoplane_init(&backend, &hw, &port, &fake) != 0) return 3;
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	if (engine == NULL) return 4;
	static const uint32_t ids[4] = {APP_A, APP_B, SAFETY_0, SAFETY_1};
	for (int k = 0; k < 4; k++) {
		const ce_buffer_info bi = {CE_MODIFIER_LINEAR, W, H,
					   ids[k] >= 10 ? CE_FORMAT_ARGB8888 : CE_FORMAT_RGB565};
		if (ce_register_buffer(engine, ids[k], &bi) != CE_OK ||
		    ce_finish_write(engine, ids[k]) != CE_OK) return 5;
	}

	/* A: idle before the first commit */
	state("a0", base);
	idle(n, "a-idle", base);
	/* B: first commit after a long idle, not reported before a vsync */
	if (present(APP_A, SAFETY_1) != 0) return 6;
	state("b-committed", base);
	drain("b-before-vsync");
	vsync();
	state("b-vsync", base);
	drain("b-after-vsync");
	/* C: a second commit with a new buffer (releases the first), latched */
	if (present(APP_B, SAFETY_0) != 0) return 7;
	vsync();
	drain("c-after-vsync");
	state("c-latched", base);
	/* D: a long idle with the commits all latched */
	idle(n, "d-idle", base);
	/* E: the first commit after it, latched by the very next vsync */
	if (present(APP_A, SAFETY_1) != 0) return 8;
	state("e-committed", base);
	drain("e-before-vsync");
	vsync();
	state("e-vsync", base);
	drain("e-after-vsync");
	idle(n, "f-idle", base);
	return 0;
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

/// The static library of the engine, built by a nested cargo (see
/// `tests/twoplane.rs`).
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
        })
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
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
        let source = dir.join("idle_vsync_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("idle_vsync_runner");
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
                .arg(&program),
            "the C compiler",
        );
        program
    })
}

fn trace(start: u32, idle: u32) -> String {
    let output = run(
        Command::new(runner())
            .arg(start.to_string())
            .arg(idle.to_string()),
        "the idle runner",
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The value of `key` on the last line that starts with `label `.
fn field(trace: &str, label: &str, key: &str) -> u32 {
    let prefix = format!("{label} ");
    let line = trace
        .lines()
        .rfind(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no line {label:?} in:\n{trace}"));
    line[prefix.len()..]
        .split_whitespace()
        .filter_map(|f| f.split_once('='))
        .find(|(k, _)| *k == key)
        .unwrap_or_else(|| panic!("no {key} on {label:?}"))
        .1
        .parse()
        .unwrap()
}

/// Every event line with this label, as (presented, dropped, released,
/// other).
fn all_events(trace: &str, label: &str) -> Vec<[u32; 4]> {
    let prefix = format!("{label} events ");
    trace
        .lines()
        .filter(|l| l.starts_with(&prefix))
        .map(|l| {
            let n: Vec<u32> = l[prefix.len()..]
                .split_whitespace()
                .filter(|f| !f.starts_with("rc="))
                .filter_map(|f| f.split_once('=').and_then(|(_, v)| v.parse().ok()))
                .collect();
            assert!(l.ends_with("rc=0"), "poll error on {label}: {l}");
            [n[0], n[1], n[2], n[3]]
        })
        .collect()
}

/// Counters away from the wrap, just below it, on it and around the signed
/// boundary.
const STARTS: [u32; 8] = [
    0,
    1,
    0x7FFF_FFFF,
    0x8000_0000,
    u32::MAX - 6,
    u32::MAX - 1,
    u32::MAX,
    0xFFFF_FF00,
];

const IDLE: u32 = 5000;

#[test]
fn idle_vsyncs_change_no_count_and_write_nothing() {
    for start in STARTS {
        let t = trace(start, IDLE);
        // before the first commit
        for key in ["pending", "commits", "latched", "writes"] {
            assert_eq!(field(&t, "a-idle", key), 0, "start {start:#x}: {key}");
        }
        // after the commits were all latched: as just before the stretch
        for (before, after) in [("c-latched", "d-idle"), ("e-vsync", "f-idle")] {
            for key in ["pending", "commits", "latched", "writes"] {
                assert_eq!(
                    field(&t, after, key),
                    field(&t, before, key),
                    "start {start:#x}: {key} moved over {after}"
                );
            }
            assert_eq!(field(&t, after, "pending"), 0, "start {start:#x}");
        }
        // the engine is still woken at every idle vsync
        assert_eq!(field(&t, "a-idle", "wakes"), IDLE, "start {start:#x}");
        assert_eq!(
            field(&t, "d-idle", "wakes") - field(&t, "c-latched", "wakes"),
            IDLE,
            "start {start:#x}"
        );
        assert_eq!(
            field(&t, "f-idle", "wakes") - field(&t, "e-vsync", "wakes"),
            IDLE,
            "start {start:#x}"
        );
    }
}

#[test]
fn long_idle_stretches_produce_no_events() {
    for start in STARTS {
        let t = trace(start, IDLE);
        for label in ["a-idle", "d-idle", "f-idle"] {
            let polls = all_events(&t, label);
            assert!(polls.len() > 1, "{label} was polled only once");
            // every poll during and after the stretch reports nothing: no
            // latch, drop or release
            for (i, e) in polls.iter().enumerate() {
                assert_eq!(*e, [0, 0, 0, 0], "start {start:#x} {label} poll {i}");
            }
        }
    }
}

#[test]
fn first_commit_after_idle_latches_on_the_next_vsync() {
    for start in STARTS {
        let t = trace(start, IDLE);
        // B: the first commit after the long idle
        // the commit's writes are the counts still to be latched
        assert_eq!(
            field(&t, "b-committed", "pending"),
            field(&t, "b-committed", "writes"),
            "start {start:#x}"
        );
        assert!(
            field(&t, "b-committed", "writes") >= 1,
            "start {start:#x}: a commit wrote nothing"
        );
        assert_eq!(
            all_events(&t, "b-before-vsync"),
            vec![[0, 0, 0, 0]],
            "start {start:#x}: reported before a vsync"
        );
        assert_eq!(field(&t, "b-vsync", "pending"), 0, "start {start:#x}");
        assert_eq!(
            field(&t, "b-vsync", "commits"),
            field(&t, "b-vsync", "latched"),
            "start {start:#x}"
        );
        assert_eq!(
            all_events(&t, "b-after-vsync"),
            vec![[1, 0, 0, 0]],
            "start {start:#x}: not presented by the next vsync"
        );
        // E: the same after the second long idle
        assert_eq!(
            field(&t, "e-committed", "pending"),
            field(&t, "e-committed", "writes") - field(&t, "c-latched", "writes"),
            "start {start:#x}"
        );
        assert!(field(&t, "e-committed", "pending") >= 1);
        assert!(
            field(&t, "e-committed", "writes") > field(&t, "c-latched", "writes"),
            "start {start:#x}: the commit wrote nothing"
        );
        assert_eq!(
            all_events(&t, "e-before-vsync"),
            vec![[0, 0, 0, 0]],
            "start {start:#x}"
        );
        assert_eq!(field(&t, "e-vsync", "pending"), 0, "start {start:#x}");
        let after = all_events(&t, "e-after-vsync");
        assert_eq!(after.len(), 1);
        assert_eq!(after[0][0], 1, "start {start:#x}: not presented");
        assert_eq!(after[0][1], 0, "start {start:#x}: dropped");
    }
}

#[test]
fn idle_then_commit_across_the_wrap_gives_the_trace_away_from_it() {
    // the counters sit on the wrap while the vsyncs pass; the first commit
    // takes them across it and the next vsync latches it
    let reference = trace(0, IDLE);
    for start in [u32::MAX, u32::MAX - 1, u32::MAX - 6] {
        assert_eq!(trace(start, IDLE), reference, "start {start:#x}");
    }
}
