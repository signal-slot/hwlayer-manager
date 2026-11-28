//! The two-plane backend's commits against the panel's GO-bit writes and
//! latches.
//!
//! The backend is C and this crate forbids unsafe code, so the test builds a
//! C program (a fake panel, the backend and the engine's C API, with the
//! system C compiler like `tests/counter_wrap.rs`) that runs a script of
//! commits (`C`) and frame starts (`V`, with the interrupt) given on the
//! command line. The fake counts, on its own, the GO-bit sets (every write
//! of a commit) and the latches (frame starts that loaded shadow registers),
//! and the program prints them after every step with the commit and latched
//! counts the backend reads from the driver and the engine's events.
//!
//! The model in this file, not the runner, says what must hold:
//!
//! * the driver's commit count equals the GO-bit sets, and its latched count
//!   equals the sets made before the last latch;
//! * a frame start latches everything written so far: one PRESENTED for the
//!   last commit before it, DROPPED (superseded) for each earlier one that
//!   no frame start had taken;
//! * after the last frame start every submission is presented or dropped,
//!   and the presented ones are as many as the latches.
//!
//! Cases: one commit per frame start, two commits before one, a commit
//! right after a latch, and longer mixes. Idle frame starts are not covered
//! here.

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

struct regs { bool app_on; unsigned safety; };
static struct {
	struct regs shadow, active;
	uint32_t commits, latched, start_commits;
	unsigned go_sets, latches, go_at_latch;
	unsigned writes, lock_depth, max_depth;
	bool deferred, bad_unlock;
	unsigned start_after_write, start_at_format_ok;
	bool start_isr;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][4];
	uint32_t app_mem[2][4];
} fake;

static void run_isr(void)
{
	if (fake.cb == NULL) return;
	if (fake.lock_depth > 0) { fake.deferred = true; return; }
	fake.cb(&fake, fake.cb_user);
}
static void frame_start(bool isr)
{
	if (fake.latched != fake.commits) {
		fake.active = fake.shadow;
		fake.latched = fake.commits;
		fake.latches++;
		fake.go_at_latch = fake.go_sets;
	}
	if (isr) run_isr();
}
static void wrote(void)
{
	fake.commits++;
	fake.go_sets++;
	fake.writes++;
	if (fake.start_after_write > 0 && --fake.start_after_write == 0) frame_start(fake.start_isr);
}
static bool hw_app_format_ok(uint32_t f)
{
	if (fake.start_at_format_ok > 0 && --fake.start_at_format_ok == 0) frame_start(fake.start_isr);
	return f == CE_FORMAT_RGB565 || f == CE_FORMAT_ARGB8888;
}
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b) { (void)d; (void)b; wrote(); return 0; }
static int hw_enable_app_plane(const void *d, bool e) { (void)d; fake.shadow.app_on = e; wrote(); return 0; }
static int hw_safety_flip(const void *d) { (void)d; fake.shadow.safety ^= 1u; wrote(); return 0; }
static void *hw_safety_buffer(const void *d, uint32_t *w, uint32_t *h, uint32_t *s)
{
	(void)d; *w = W; *h = H; *s = W * 4;
	return fake.safety_mem[fake.shadow.safety ^ 1u];
}
static void *hw_safety_front(const void *d) { (void)d; return fake.safety_mem[fake.active.safety]; }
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
static unsigned int port_irq_lock(void)
{
	unsigned key = fake.lock_depth++;
	if (fake.lock_depth > fake.max_depth) fake.max_depth = fake.lock_depth;
	return key;
}
static void port_irq_unlock(unsigned key)
{
	if (fake.lock_depth == 0 || key != fake.lock_depth - 1) { fake.bad_unlock = true; return; }
	fake.lock_depth = key;
	if (fake.lock_depth == 0 && fake.deferred) { fake.deferred = false; run_isr(); }
}
static void port_wake(void *a) { (void)a; }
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
static uint64_t first_sub;

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){.buffer = buffer, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
			  .transform = CE_TRANSFORM_NORMAL};
}
static unsigned submissions, presented, dropped;
static void drain(const char *what)
{
	ce_event e;
	while (ce_poll_event(engine, &e) == 1) {
		unsigned long long sub = (unsigned long long)(e.submission - first_sub + 1);
		if (e.kind == CE_EVENT_PRESENTED) { presented++; printf("EV %s PRESENTED %llu\n", what, sub); }
		else if (e.kind == CE_EVENT_DROPPED) { dropped++; printf("EV %s DROPPED %llu\n", what, sub); }
	}
}
static void step(char op, int rc)
{
	printf("STEP %c rc=%d subs=%u go=%u latches=%u hwc=%u hwl=%u at_latch=%u pres=%u drop=%u\n",
	       op, rc, submissions, fake.go_sets, fake.latches, hw_commit_count(NULL),
	       hw_latched_count(NULL), fake.go_at_latch, presented, dropped);
}
static int commit(unsigned n)
{
	ce_error_info info = {0};
	ce_layer l[2] = {layer(n % 2 ? SAFETY_1 : SAFETY_0, 10, CE_BLEND_PREMULTIPLIED),
			 layer(n % 2 ? APP_B : APP_A, 0, CE_BLEND_OPAQUE)};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	uint64_t s = 0;
	int rc = ce_present(engine, &fr, &s, &info);
	if (rc == 0) {
		if (first_sub == 0) first_sub = s;
		submissions++;
	}
	return rc;
}

int main(int argc, char **argv)
{
	if (argc != 2) return 2;
	add_record(APP_A, (uintptr_t)fake.app_mem[0], CE_FORMAT_RGB565);
	add_record(APP_B, (uintptr_t)fake.app_mem[1], CE_FORMAT_RGB565);
	add_record(SAFETY_0, (uintptr_t)fake.safety_mem[0], CE_FORMAT_ARGB8888);
	add_record(SAFETY_1, (uintptr_t)fake.safety_mem[1], CE_FORMAT_ARGB8888);
	if (ce_twoplane_init(&backend, &hw, &port, &fake) != 0) return 3;
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	if (engine == NULL) return 4;
	static const uint32_t ids[4] = {APP_A, APP_B, SAFETY_0, SAFETY_1};
	for (int n = 0; n < 4; n++) {
		const ce_buffer_info bi = {CE_MODIFIER_LINEAR, W, H,
					   ids[n] >= 10 ? CE_FORMAT_ARGB8888 : CE_FORMAT_RGB565};
		if (ce_register_buffer(engine, ids[n], &bi) != CE_OK ||
		    ce_finish_write(engine, ids[n]) != CE_OK) return 5;
	}
	unsigned n = 0;
	for (const char *c = argv[1]; *c; c++) {
		int rc = 0;
		if (*c == 'C') rc = commit(n++);
		else if (*c == 'V') frame_start(true);
		else return 6;
		drain(*c == 'C' ? "commit" : "vsync");
		step(*c, rc);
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
        let source = dir.join("latched_accounting_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("latched_accounting_runner");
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

#[derive(Debug, Default, Clone)]
struct Step {
    op: char,
    subs: u32,
    go: u32,
    latches: u32,
    hwc: u32,
    hwl: u32,
    at_latch: u32,
    pres: u32,
    drop: u32,
}

/// The program's steps and its events (`PRESENTED`/`DROPPED`, submission).
fn trace(script: &str) -> (Vec<Step>, Vec<(String, u32)>) {
    let output = run(Command::new(runner()).arg(script), "the accounting runner");
    let text = String::from_utf8(output.stdout).unwrap();
    let (mut steps, mut events) = (Vec::new(), Vec::new());
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f[0] == "EV" {
            events.push((f[2].to_string(), f[3].parse().unwrap()));
        } else {
            let get = |k: &str| -> u32 {
                let prefix = format!("{k}=");
                f.iter()
                    .find_map(|w| w.strip_prefix(prefix.as_str()))
                    .unwrap_or_else(|| panic!("no {k} in {line}"))
                    .parse()
                    .unwrap()
            };
            steps.push(Step {
                op: f[1].chars().next().unwrap(),
                subs: get("subs"),
                go: get("go"),
                latches: get("latches"),
                hwc: get("hwc"),
                hwl: get("hwl"),
                at_latch: get("at_latch"),
                pres: get("pres"),
                drop: get("drop"),
            });
        }
    }
    assert_eq!(steps.len(), script.len(), "{text}");
    (steps, events)
}

/// Runs a script (no frame start without a pending commit) and checks the
/// accounting after every step against a model kept here.
fn check(script: &str) {
    let (steps, events) = trace(script);
    // the model: submissions written since the last frame start
    let mut waiting: Vec<u32> = Vec::new();
    let (mut next, mut latches) = (1u32, 0u32);
    let (mut want_pres, mut want_drop) = (Vec::new(), Vec::new());
    let mut prev_go = 0;
    for (i, s) in steps.iter().enumerate() {
        match s.op {
            'C' => {
                // a pending submission is superseded by this commit
                if let Some(old) = waiting.pop() {
                    want_drop.push(old);
                }
                waiting.push(next);
                next += 1;
                assert!(s.go > prev_go, "{script}: commit {i} set no GO bit");
            }
            _ => {
                assert!(!waiting.is_empty(), "{script}: idle frame start at {i}");
                latches += 1;
                want_pres.push(*waiting.last().unwrap());
                waiting.clear();
            }
        }
        prev_go = s.go;
        // the driver's counts are the fake's own tallies
        assert_eq!(s.hwc, s.go, "{script}: step {i}: commit count vs GO sets");
        assert_eq!(s.hwl, s.at_latch, "{script}: step {i}: latched count");
        assert_eq!(s.latches, latches, "{script}: step {i}: latches");
        assert!(s.hwl <= s.hwc, "{script}: step {i}");
        if s.op == 'V' {
            assert_eq!(
                s.hwl, s.hwc,
                "{script}: step {i}: all latched at a frame start"
            );
        }
        // a superseded submission is dropped when its replacement is
        // committed, so at most the newest one is still pending
        assert_eq!(s.subs, next - 1);
        assert_eq!(
            s.pres + s.drop + u32::from(!waiting.is_empty()),
            s.subs,
            "{script}: step {i}: presented + dropped + pending vs submissions"
        );
        assert_eq!(s.pres, latches, "{script}: step {i}: presented vs latches");
    }
    let presented: Vec<u32> = events
        .iter()
        .filter(|e| e.0 == "PRESENTED")
        .map(|e| e.1)
        .collect();
    let mut dropped: Vec<u32> = events
        .iter()
        .filter(|e| e.0 == "DROPPED")
        .map(|e| e.1)
        .collect();
    assert_eq!(presented, want_pres, "{script}: presented submissions");
    dropped.sort_unstable();
    want_drop.sort_unstable();
    assert_eq!(dropped, want_drop, "{script}: superseded submissions");
}

#[test]
fn one_commit_per_vsync() {
    check("CV");
    check("CVCVCVCV");
    let (steps, events) = trace("CVCVCV");
    let last = steps.last().unwrap();
    assert_eq!(
        (last.subs, last.latches, last.pres, last.drop),
        (3, 3, 3, 0)
    );
    assert!(events.iter().all(|e| e.0 == "PRESENTED"));
    // every commit latched alone: the count at each latch is that commit's
    let at: Vec<u32> = steps
        .iter()
        .filter(|s| s.op == 'V')
        .map(|s| s.at_latch)
        .collect();
    assert_eq!(at, [steps[0].go, steps[2].go, steps[4].go]);
}

#[test]
fn two_commits_before_a_vsync() {
    check("CCV");
    let (steps, events) = trace("CCV");
    let last = steps.last().unwrap();
    // one latch for two commits: the first is superseded, the second shown
    assert_eq!(
        (last.subs, last.latches, last.pres, last.drop),
        (2, 1, 1, 1)
    );
    assert_eq!(
        last.hwl, steps[1].go,
        "the latch covers both commits' writes"
    );
    assert_eq!(
        events,
        [("DROPPED".to_string(), 1), ("PRESENTED".to_string(), 2)]
    );
    check("CCCV");
    check("CCVCCV");
    let (steps, _) = trace("CCCV");
    let last = steps.last().unwrap();
    assert_eq!((last.latches, last.pres, last.drop), (1, 1, 2));
}

#[test]
fn a_commit_right_after_a_latch() {
    check("CVC");
    check("CVCV");
    check("CVCCV");
    let (steps, _) = trace("CVC");
    // the commit after the latch is pending: counted, not latched, not
    // reported yet
    let last = steps.last().unwrap();
    assert!(last.hwc > last.hwl);
    assert_eq!(
        (last.subs, last.latches, last.pres, last.drop),
        (2, 1, 1, 0)
    );
    assert_eq!(last.hwl, steps[0].go);
}

#[test]
fn mixed_sequences() {
    for script in [
        "CCVCVCCCVCV",
        "CVCCVCVCCCCV",
        "CCCCCCV",
        "CVCVCCVCCVCV",
        "CCVCVCVCCV",
    ] {
        check(script);
    }
    // every script of up to six steps that has no idle frame start
    for len in 1..=6u32 {
        for bits in 0..(1u32 << len) {
            let script: String = (0..len)
                .map(|i| if bits >> i & 1 == 1 { 'V' } else { 'C' })
                .collect();
            let mut pending = false;
            let valid = script.chars().all(|c| {
                if c == 'C' {
                    pending = true;
                    true
                } else {
                    std::mem::replace(&mut pending, false)
                }
            });
            if valid {
                check(&script);
            }
        }
    }
}
