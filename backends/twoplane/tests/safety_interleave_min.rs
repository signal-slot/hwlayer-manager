//! Safety-plane flips mixed with app-plane commits and vsyncs (M3-03 host
//! input), through the hooks of `ce_twoplane_hw`.
//!
//! The backend is C and this crate forbids unsafe code, so, like
//! `tests/latched_accounting.rs`, the test builds a C program (fake panel,
//! backend, engine C API) with the system C compiler and feeds it a script:
//!
//! * `A` commits a new app buffer (A and B alternate), the safety buffer as it
//!   is;
//! * `S` commits the safety buffer the flip puts on the plane, the app buffer
//!   as it is (the only hardware write is `safety_flip`);
//! * `F` is `A` plus a flip, with the fake's `safety_flip` returning nonzero;
//! * `V` is a frame start: the fake loads its shadow registers if commits
//!   were written since the last one, then the vsync callback runs.
//!
//! There is no separate "flip the safety plane" call: the backend flips only
//! inside a commit whose frame names the other safety buffer, so a "safety
//! flip" here is a commit and counts as one (it sets the GO bit once). After
//! every step the program prints the fake's counters and the engine's events.
//! Vsyncs are fake ticks: no timing and no hardware is claimed.

#![forbid(unsafe_code)]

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
	uint32_t commits, latched;
	unsigned flips, latches;
	bool fail_flip;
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
		fake.latches++;
	}
	if (fake.cb) fake.cb(&fake, fake.cb_user);
}
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b)
{ (void)d; (void)b; fake.commits++; return 0; }
static int hw_enable_app_plane(const void *d, bool e)
{ (void)d; fake.shadow.app_on = e; fake.commits++; return 0; }
static int hw_safety_flip(const void *d)
{
	(void)d;
	if (fake.fail_flip) return -1;
	fake.shadow.safety ^= 1u; fake.flips++; fake.commits++; return 0;
}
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
static size_t table_len;
static unsigned int port_irq_lock(void) { return 0; }
static void port_irq_unlock(unsigned key) { (void)key; }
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
static unsigned presented, dropped, released[12];
static uint32_t app_id = APP_A, safety_id = SAFETY_0;
static unsigned app_next;

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){.buffer = buffer, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
			  .transform = CE_TRANSFORM_NORMAL};
}
static void drain(void)
{
	ce_event e;
	while (ce_poll_event(engine, &e) == 1) {
		if (e.kind == CE_EVENT_PRESENTED) presented++;
		else if (e.kind == CE_EVENT_DROPPED) dropped++;
		else if (e.kind == CE_EVENT_RELEASED && e.buffer < 12) released[e.buffer]++;
	}
}
static int commit(bool new_app, bool flip)
{
	uint32_t app = app_id, safety = safety_id;
	if (new_app) app = (app_next++ % 2) ? APP_A : APP_B;
	if (flip) safety = safety_id == SAFETY_0 ? SAFETY_1 : SAFETY_0;
	ce_layer l[2] = {layer(safety, 10, CE_BLEND_PREMULTIPLIED), layer(app, 0, CE_BLEND_OPAQUE)};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	uint64_t s = 0;
	int rc = ce_present(engine, &fr, &s, NULL);
	if (rc == 0) { app_id = app; safety_id = safety; }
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
	printf("rejected=%d\n", (int)CE_ERR_BACKEND_REJECTED);
	for (const char *c = argv[1]; *c; c++) {
		int rc = 0;
		if (*c == 'A') rc = commit(true, false);
		else if (*c == 'S') rc = commit(false, true);
		else if (*c == 'F') { fake.fail_flip = true; rc = commit(true, true); fake.fail_flip = false; }
		else if (*c == 'V') frame_start();
		else return 6;
		drain();
		printf("STEP %c rc=%d commits=%u latched=%u pending=%d flips=%u latches=%u "
		       "shown=%u pres=%u drop=%u relA=%u relB=%u rel0=%u rel1=%u app_on=%d\n",
		       *c, rc, fake.commits, fake.latched, backend.pending, fake.flips, fake.latches,
		       fake.active.safety, presented, dropped, released[APP_A], released[APP_B],
		       released[SAFETY_0], released[SAFETY_1], fake.active.app_on);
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

/// The engine's static library, built by a nested cargo (see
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
        let source = dir.join("safety_interleave_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("safety_interleave_runner");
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

/// The counters printed after one step.
#[derive(Debug, Clone)]
struct Step {
    rc: i32,
    commits: u32,
    latched: u32,
    pending: u32,
    flips: u32,
    latches: u32,
    shown: u32,
    pres: u32,
    drop: u32,
    rel_app: u32,
    rel_safety: u32,
    app_on: u32,
}

struct Trace {
    rejected: i32,
    steps: Vec<Step>,
}

impl Trace {
    fn last(&self) -> &Step {
        self.steps.last().unwrap()
    }
}

fn trace(script: &str) -> Trace {
    let output = run(Command::new(runner()).arg(script), "the interleave runner");
    let text = String::from_utf8(output.stdout).unwrap();
    println!("{script}\n{text}");
    let mut rejected = 0;
    let mut steps = Vec::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("rejected=") {
            rejected = v.parse().unwrap();
            continue;
        }
        let get = |k: &str| -> u32 {
            let prefix = format!("{k}=");
            line.split_whitespace()
                .find_map(|w| w.strip_prefix(prefix.as_str()))
                .unwrap_or_else(|| panic!("no {k} in {line}"))
                .parse()
                .unwrap()
        };
        steps.push(Step {
            rc: line
                .split_whitespace()
                .find_map(|w| w.strip_prefix("rc="))
                .unwrap()
                .parse()
                .unwrap(),
            commits: get("commits"),
            latched: get("latched"),
            pending: get("pending"),
            flips: get("flips"),
            latches: get("latches"),
            shown: get("shown"),
            pres: get("pres"),
            drop: get("drop"),
            rel_app: get("relA") + get("relB"),
            rel_safety: get("rel0") + get("rel1"),
            app_on: get("app_on"),
        });
    }
    assert_eq!(steps.len(), script.len(), "{text}");
    Trace { rejected, steps }
}

/// (1) A flip between an app commit and the next vsync: both writes ride on
/// one latch. The flip's commit supersedes the app one, so the engine reports
/// the app submission dropped and the flip's commit presented; the panel shows
/// the new safety buffer.
#[test]
fn flip_between_app_commit_and_vsync_latches_once() {
    let t = trace("AV"); // baseline: app commit alone
    assert_eq!((t.last().pres, t.last().drop, t.last().shown), (1, 0, 0));

    let t = trace("ASV");
    let (a, s, v) = (&t.steps[0], &t.steps[1], &t.steps[2]);
    assert_eq!((a.rc, s.rc), (0, 0));
    assert_eq!(s.flips, 1);
    assert_eq!(s.shown, 0, "the flip is not on the panel before the vsync");
    assert!(s.commits > a.commits, "the flip counts as a commit");
    assert_eq!(v.latches, 1, "one latch takes both writes");
    assert_eq!(v.latched, v.commits);
    assert_eq!(v.shown, 1, "the safety plane shows the new buffer");
    assert_eq!((v.pres, v.drop), (1, 1));
    assert_eq!(v.pending, 0);
    // a second vsync latches nothing more
    let t = trace("ASVV");
    assert_eq!(t.last().latches, 1);
    assert_eq!(t.last().pres, 1);
}

/// (2) Several flips per vsync interval while app commits continue: the
/// counts stay consistent and each superseded app buffer is released once.
#[test]
fn several_flips_per_interval_keep_counts_consistent() {
    // three intervals, each: an app commit, two flips, a vsync
    let t = trace("ASSVASSVASSV");
    let mut prev_rel = 0;
    for (i, s) in t.steps.iter().enumerate() {
        assert_eq!(s.rc, 0, "step {i}");
        assert!(s.latched <= s.commits, "step {i}: latched <= commits");
        assert!(s.rel_app >= prev_rel, "releases never go back");
        prev_rel = s.rel_app;
    }
    let end = t.last();
    assert_eq!(end.latches, 3, "one latch per interval");
    assert_eq!(end.latched, end.commits);
    assert_eq!(end.flips, 6);
    assert_eq!(end.pres, 3, "one presented per latch");
    assert_eq!(end.pres + end.drop, 9, "every submission ends once");
    // the app buffers of intervals 1 and 2 left the panel; the last is shown
    assert_eq!(end.rel_app, 2);
    // two flips per interval: the plane is back on its first buffer
    assert_eq!(end.shown, 0);
}

/// (3) The app producer stalls: only flips and vsyncs for N intervals. The
/// safety plane keeps updating; no app latch or release is invented.
#[test]
fn stalled_app_producer_does_not_stop_the_safety_plane() {
    const N: usize = 100;
    let t = trace(&format!("AV{}", "SV".repeat(N)));
    let base = t.steps[1].clone();
    assert_eq!((base.pres, base.rel_app, base.rel_safety), (1, 0, 0));
    for k in 0..N {
        let flip = &t.steps[2 + 2 * k];
        let vsync = &t.steps[3 + 2 * k];
        assert_eq!(flip.rc, 0);
        assert_eq!(
            vsync.shown,
            (k as u32 + 1) % 2,
            "flip {k} reaches the panel"
        );
        assert_eq!(vsync.latches, base.latches + k as u32 + 1);
        assert_eq!(vsync.app_on, 1);
        assert_eq!(vsync.rel_app, 0, "no app release is invented");
        assert_eq!(vsync.latched, vsync.commits);
    }
    let end = t.last();
    assert_eq!(end.flips as usize, N);
    // each flip's commit is its own submission, presented once
    assert_eq!(end.pres as usize, 1 + N);
    assert_eq!(end.drop, 0);
    assert!(end.rel_safety as usize <= N);
}

/// (4) The app producer resumes: its first commit latches at the next vsync
/// and the previous app buffer is released then.
#[test]
fn resumed_app_producer_latches_at_the_next_vsync() {
    let t = trace(&format!("AV{}AV", "SV".repeat(10)));
    let n = t.steps.len();
    let (before, commit, after) = (&t.steps[n - 3], &t.steps[n - 2], &t.steps[n - 1]);
    assert_eq!(commit.rc, 0);
    assert_eq!(
        commit.latches, before.latches,
        "nothing latches before the vsync"
    );
    assert_eq!(after.latches, before.latches + 1);
    assert_eq!(after.pres, before.pres + 1);
    assert_eq!(
        after.rel_app,
        before.rel_app + 1,
        "the old app buffer is released"
    );
    assert_eq!(after.latched, after.commits);
}

/// (5) A flip the hook rejects while an app commit is pending. Current
/// behaviour, recorded: `commit` writes the app buffer first, then the flip
/// fails, so the refused frame returns CE_ERR_BACKEND_REJECTED but its app
/// write stays in the shadow registers (one GO-bit commit counted). The
/// earlier pending submission stays pending, and the backend's `app_id`
/// moves on although the frame was refused. At the next vsync the fake panel
/// latches that half-built frame and the safety plane does not change. Same
/// gap as the failed-enable case in `write_failure_min.rs`; this file records
/// it and fixes nothing.
#[test]
fn rejected_flip_with_a_pending_app_commit() {
    let t = trace("AFV");
    let (a, f, v) = (&t.steps[0], &t.steps[1], &t.steps[2]);
    assert_eq!(a.rc, 0);
    assert_eq!(f.rc, t.rejected);
    assert_eq!(f.flips, 0, "the flip hook did not take effect");
    assert_eq!(f.pending, 1, "the earlier app submission is still pending");
    assert_eq!(
        f.commits,
        a.commits + 1,
        "the refused app write was counted"
    );
    assert_eq!(f.pres + f.drop, 0, "no event for the refused frame");
    assert_eq!(v.shown, 0, "the safety plane keeps its buffer");
    assert_eq!(v.latches, 1);
    assert_eq!(v.pending, 0);
    // the next flip goes through
    let t = trace("AFVSV");
    assert_eq!(t.last().rc, 0);
    assert_eq!(t.last().flips, 1);
    assert_eq!(t.last().shown, 1);
}
