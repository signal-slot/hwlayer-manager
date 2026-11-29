//! Commits, latches and releases of the two-plane backend across the wrap of
//! the hardware's 32-bit commit and latched counts (host test, fake ticks).
//!
//! Like `tests/idle_vsync.rs`, the test builds a C program (a fake panel with
//! register writes counted, the backend and the engine's C API, with the
//! system C compiler) and runs it with the counters starting at a value
//! given on the command line; the fake panel's commit and latched counts
//! are seeded without any change to `src/`. The program prints counts as
//! differences from the start, so the lines do not depend on the start. The
//! vsyncs are fake ticks: nothing here says anything about timing or
//! hardware. Every start is checked against the observable results:
//!
//! * a commit made just before the wrap is latched by the first vsync after
//!   it, once, and not reported before it;
//! * a run of commit+vsync pairs spanning the wrap ends with commits equal
//!   to latched, every pair presented, and every superseded submission
//!   released exactly once;
//! * two commits in one interval across the wrap: the earlier is dropped,
//!   the later latched;
//! * the safety plane's buffer alternates at every commit of that run (the
//!   flip is a register write like the others) and the run keeps working;
//! * the whole trace equals the one with the counters starting at zero.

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

	/* case 1: one commit, latched by the first vsync after it */
	if (present(APP_A, SAFETY_1) != 0) return 6;
	state("c1-committed", base);
	drain("c1-before-vsync");
	vsync();
	state("c1-vsync", base);
	drain("c1-after-vsync");
	vsync();
	drain("c1-second-vsync");
	state("c1-second-vsync", base);

	/* case 2: n commit+vsync pairs, the app buffer and the safety buffer
	 * alternating (the safety plane flips at every commit) */
	for (unsigned i = 0; i < n; i++) {
		uint32_t app = (i % 2 == 0) ? APP_B : APP_A;
		uint32_t safety = (i % 2 == 0) ? SAFETY_0 : SAFETY_1;
		if (present(app, safety) != 0) return 7;
		drain("c2-before-vsync");
		vsync();
		drain("c2-after-vsync");
		state("c2-pair", base);
	}

	/* case 3: two commits in one interval, then one vsync */
	{
		uint32_t before = fake.writes;
		/* the case 2 run ended on APP_A/SAFETY_1 (n is even) */
		if (present(APP_B, SAFETY_0) != 0) return 8;
		state("c3-first", base);
		if (present(APP_A, SAFETY_1) != 0) return 9;
		state("c3-second", base);
		printf("c3 writes=%u\n", fake.writes - before);
		drain("c3-before-vsync");
		vsync();
		state("c3-vsync", base);
		drain("c3-after-vsync");
	}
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
        let source = dir.join("counter_wrap_min_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("counter_wrap_min_runner");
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

fn trace(start: u32, pairs: u32) -> String {
    let output = run(
        Command::new(runner())
            .arg(start.to_string())
            .arg(pairs.to_string()),
        "the wrap runner",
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

/// Counters just below the wrap, on it, and away from it.
const STARTS: [u32; 6] = [
    0,
    u32::MAX - 20,
    u32::MAX - 2,
    u32::MAX - 1,
    u32::MAX,
    0x7FFF_FFFF,
];

const PAIRS: u32 = 12;

fn sum(t: &str, label: &str, idx: usize) -> u32 {
    all_events(t, label).iter().map(|e| e[idx]).sum()
}

#[test]
fn commit_before_the_wrap_latches_on_the_first_vsync_after_it() {
    for start in STARTS {
        let t = trace(start, PAIRS);
        let writes = field(&t, "c1-committed", "writes");
        assert!(writes >= 1, "start {start:#x}");
        assert_eq!(
            field(&t, "c1-committed", "pending"),
            writes,
            "start {start:#x}"
        );
        assert_eq!(field(&t, "c1-committed", "latched"), 0, "start {start:#x}");
        assert_eq!(
            all_events(&t, "c1-before-vsync"),
            vec![[0, 0, 0, 0]],
            "start {start:#x}"
        );
        assert_eq!(field(&t, "c1-vsync", "pending"), 0, "start {start:#x}");
        assert_eq!(field(&t, "c1-vsync", "latched"), writes, "start {start:#x}");
        assert_eq!(
            all_events(&t, "c1-after-vsync"),
            vec![[1, 0, 0, 0]],
            "start {start:#x}"
        );
        // exactly once: the next vsync reports and writes nothing more
        assert_eq!(
            all_events(&t, "c1-second-vsync"),
            vec![[0, 0, 0, 0]],
            "start {start:#x}"
        );
        assert_eq!(
            field(&t, "c1-second-vsync", "latched"),
            writes,
            "start {start:#x}"
        );
        assert_eq!(
            field(&t, "c1-second-vsync", "writes"),
            writes,
            "start {start:#x}"
        );
    }
}

#[test]
fn commit_vsync_pairs_across_the_wrap_latch_every_commit_and_release_once() {
    for start in STARTS {
        let t = trace(start, PAIRS);
        assert_eq!(field(&t, "c2-pair", "pending"), 0, "start {start:#x}");
        assert_eq!(
            field(&t, "c2-pair", "commits"),
            field(&t, "c2-pair", "latched"),
            "start {start:#x}: commits != latched"
        );
        assert_eq!(sum(&t, "c2-before-vsync", 0), 0, "start {start:#x}");
        assert_eq!(sum(&t, "c2-before-vsync", 2), 0, "start {start:#x}");
        assert_eq!(
            sum(&t, "c2-after-vsync", 0),
            PAIRS,
            "start {start:#x}: presented"
        );
        assert_eq!(sum(&t, "c2-after-vsync", 1), 0, "start {start:#x}: dropped");
        assert_eq!(sum(&t, "c2-after-vsync", 3), 0, "start {start:#x}: other");
        // the first pair supersedes case 1's submission, each later pair
        // the one before it: two releases per pair (its app buffer and its
        // safety buffer), none twice
        assert_eq!(
            sum(&t, "c2-after-vsync", 2),
            2 * PAIRS,
            "start {start:#x}: releases"
        );
    }
}

#[test]
fn two_commits_in_one_interval_across_the_wrap_drop_the_earlier() {
    for start in STARTS {
        let t = trace(start, PAIRS);
        assert!(field(&t, "c3-first", "pending") >= 1, "start {start:#x}");
        assert!(
            field(&t, "c3-second", "pending") > field(&t, "c3-first", "pending"),
            "start {start:#x}"
        );
        // the earlier submission is superseded at the second commit: dropped,
        // and its app and safety buffers released, before any vsync
        assert_eq!(
            all_events(&t, "c3-before-vsync"),
            vec![[0, 1, 2, 0]],
            "start {start:#x}"
        );
        assert_eq!(field(&t, "c3-vsync", "pending"), 0, "start {start:#x}");
        assert_eq!(
            field(&t, "c3-vsync", "commits"),
            field(&t, "c3-vsync", "latched"),
            "start {start:#x}"
        );
        let after = all_events(&t, "c3-after-vsync");
        assert_eq!(after.len(), 1, "start {start:#x}");
        // the later one is presented by the vsync; nothing more is dropped
        // or released
        assert_eq!(after[0], [1, 0, 0, 0], "start {start:#x}");
    }
}

#[test]
fn the_wrap_gives_the_same_trace_as_the_run_away_from_it() {
    // the counts are printed as differences, so the whole trace is the same
    let reference = trace(0, PAIRS);
    for start in STARTS {
        assert_eq!(trace(start, PAIRS), reference, "start {start:#x}");
    }
}
