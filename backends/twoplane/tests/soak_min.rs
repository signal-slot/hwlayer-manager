//! A long, bounded soak of the two-plane backend: commits, latches and
//! releases stay consistent over 10000 mixed steps.
//!
//! Host reference only, not a board result. Like `tests/latched_accounting.rs`
//! the test builds a C program (a fake panel with per-plane GO-bit counters,
//! the backend and the engine's C API) and runs one script on it. The script
//! comes from a fixed-seed xorshift generator written below (no dependency):
//!
//! * `a` commit a new application buffer (the app plane is enabled if off),
//! * `s` commit a safety-buffer flip (the application layer stays as it is),
//! * `b` both, `d` disable the application plane (safety-only frame),
//! * `V` a frame start (vsync) with the interrupt; one with nothing pending
//!   is idle and must change nothing.
//!
//! After every step the model kept here checks, as `latched_accounting.rs`
//! defines them:
//!
//! * per plane, the writes (GO-bit sets) the model expects equal the fake's,
//!   and the writes loaded at the last latch are those made before it;
//! * the driver's commit count equals the GO-bit sets and its latched count
//!   the sets made before the last latch;
//! * latched (presented) + dropped (superseded, never latched) + pending
//!   equals the committed submissions, and presented equals the latches;
//! * a frame start latches everything written so far, an idle one nothing;
//! * a buffer is released only after it left use (the frame on the panel and
//!   the pending one) and once per time it entered use; after each step's
//!   drain the releases are exactly those due.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const SEED: u64 = 0x5EED_50A4_2026_1129;
const STEPS: usize = 10_000;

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
	unsigned app_go, saf_go, app_at_latch, saf_at_latch;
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
		fake.app_at_latch = fake.app_go;
		fake.saf_at_latch = fake.saf_go;
	}
	if (isr) run_isr();
}
static void wrote(bool app)
{
	if (app) fake.app_go++; else fake.saf_go++;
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
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b) { (void)d; (void)b; wrote(true); return 0; }
static int hw_enable_app_plane(const void *d, bool e) { (void)d; fake.shadow.app_on = e; wrote(true); return 0; }
static int hw_safety_flip(const void *d) { (void)d; fake.shadow.safety ^= 1u; wrote(false); return 0; }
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
static void drain(void)
{
	ce_event e;
	while (ce_poll_event(engine, &e) == 1) {
		unsigned long long sub = (unsigned long long)(e.submission - first_sub + 1);
		if (e.kind == CE_EVENT_PRESENTED) { presented++; printf("EV P %llu\n", sub); }
		else if (e.kind == CE_EVENT_DROPPED) { dropped++; printf("EV D %llu\n", sub); }
		else if (e.kind == CE_EVENT_RELEASED) printf("EV R %llu\n", (unsigned long long)e.buffer);
	}
}
static void step(char op, int rc)
{
	printf("STEP %c rc=%d subs=%u go=%u latches=%u hwc=%u hwl=%u at_latch=%u pres=%u drop=%u"
	       " app_go=%u saf_go=%u app_lat=%u saf_lat=%u\n",
	       op, rc, submissions, fake.go_sets, fake.latches, hw_commit_count(NULL),
	       hw_latched_count(NULL), fake.go_at_latch, presented, dropped,
	       fake.app_go, fake.saf_go, fake.app_at_latch, fake.saf_at_latch);
}
/* a: new app buffer, s: safety flip, b: both, d: app plane off */
static int app_idx = 1, saf_idx;
static bool app_on;
static int commit(char op)
{
	ce_error_info info = {0};
	ce_layer l[2];
	size_t n = 0;
	if (op == 'a' || op == 'b') { app_idx ^= 1; app_on = true; }
	if (op == 's' || op == 'b') saf_idx ^= 1;
	if (op == 'd') app_on = false;
	l[n++] = layer(SAFETY_0 + (uint32_t)saf_idx, 10, CE_BLEND_PREMULTIPLIED);
	if (app_on) l[n++] = layer(APP_A + (uint32_t)app_idx, 0, CE_BLEND_OPAQUE);
	ce_frame fr = {.layers = l, .layer_count = n, .output = 0};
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
	for (const char *c = argv[1]; *c; c++) {
		int rc = 0;
		if (*c == 'V') frame_start(true);
		else if (*c == 'a' || *c == 'b' || *c == 's' || *c == 'd') rc = commit(*c);
		else return 6;
		drain();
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
        let source = dir.join("soak_min_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("soak_min_runner");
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

/// xorshift64*: the fixed-seed generator.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 11) % n
    }
}

/// The script: 40 % frame starts (many idle), the rest commits that
/// supersede each other when no frame start separates them.
fn script(seed: u64) -> String {
    let mut rng = Rng(seed);
    let mut app_on = false;
    let mut s = String::with_capacity(STEPS);
    for _ in 0..STEPS {
        let op = match rng.below(100) {
            0..=39 => 'V',
            40..=59 => 'a',
            60..=74 => 's',
            75..=84 => 'b',
            _ if app_on => 'd',
            _ => 's',
        };
        match op {
            'a' | 'b' => app_on = true,
            'd' => app_on = false,
            _ => {}
        }
        s.push(op);
    }
    s
}

#[derive(Debug, Default, Clone)]
struct Step {
    subs: u32,
    go: u32,
    latches: u32,
    hwc: u32,
    hwl: u32,
    at_latch: u32,
    pres: u32,
    drop: u32,
    app_go: u32,
    saf_go: u32,
    app_lat: u32,
    saf_lat: u32,
    rc: i32,
}

type Events = Vec<(char, u32)>;

/// One step: its counters and its events (kind, id).
fn trace(script: &str) -> Vec<(Step, Events)> {
    let output = run(Command::new(runner()).arg(script), "the soak runner");
    let text = String::from_utf8(output.stdout).unwrap();
    let mut out = Vec::new();
    let mut events = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f[0] == "EV" {
            events.push((f[1].chars().next().unwrap(), f[2].parse().unwrap()));
            continue;
        }
        let get = |k: &str| -> i64 {
            let prefix = format!("{k}=");
            f.iter()
                .find_map(|w| w.strip_prefix(prefix.as_str()))
                .unwrap_or_else(|| panic!("no {k} in {line}"))
                .parse()
                .unwrap()
        };
        let u = |k: &str| u32::try_from(get(k)).unwrap();
        let step = Step {
            subs: u("subs"),
            go: u("go"),
            latches: u("latches"),
            hwc: u("hwc"),
            hwl: u("hwl"),
            at_latch: u("at_latch"),
            pres: u("pres"),
            drop: u("drop"),
            app_go: u("app_go"),
            saf_go: u("saf_go"),
            app_lat: u("app_lat"),
            saf_lat: u("saf_lat"),
            rc: i32::try_from(get("rc")).unwrap(),
        };
        out.push((step, std::mem::take(&mut events)));
    }
    assert_eq!(out.len(), script.len(), "the runner stopped early:\n{text}");
    out
}

/// The buffers a frame uses: its safety buffer and, if on, the app one.
fn frame(app_on: bool, app_idx: u32, saf_idx: u32) -> BTreeSet<u32> {
    let mut set = BTreeSet::from([10 + saf_idx]);
    if app_on {
        set.insert(1 + app_idx);
    }
    set
}

#[test]
fn soak_commits_latches_and_releases_stay_consistent() {
    let script = script(SEED);
    let steps = trace(&script);
    let ctx = |i: usize| {
        format!(
            "seed {SEED:#x}, step {i} ('{}')",
            script.as_bytes()[i] as char
        )
    };

    // the model
    let (mut app_idx, mut saf_idx, mut app_on) = (1u32, 0u32, false);
    let (mut app_w, mut saf_w) = (0u32, 0u32); // all writes
    let (mut app_l, mut saf_l) = (0u32, 0u32); // writes at the last latch
    let (mut subs, mut latches, mut dropped) = (0u32, 0u32, 0u32);
    let mut pending = false;
    let mut go_at_latch = 0u32;
    // buffers on the panel / pending; the safety buffer 10 is on the plane
    // from the start
    let mut panel: BTreeSet<u32> = frame(false, 0, 0);
    let mut pend: BTreeSet<u32> = BTreeSet::new();
    let mut entered = [0u32; 12];
    let mut released = [0u32; 12];
    entered[10] = 1;
    let (mut idle, mut superseded) = (0u32, 0u32);

    for (i, (s, events)) in steps.iter().enumerate() {
        let op = script.as_bytes()[i] as char;
        let before: BTreeSet<u32> = panel.union(&pend).copied().collect();
        let (prev_go, prev_hwl, prev_latches) = if i == 0 {
            (0, 0, 0)
        } else {
            (steps[i - 1].0.go, steps[i - 1].0.hwl, latches)
        };
        if op == 'V' {
            if pending {
                latches += 1;
                app_l = app_w;
                saf_l = saf_w;
                go_at_latch = prev_go;
                panel = std::mem::take(&mut pend);
                pending = false;
            } else {
                idle += 1;
                assert!(
                    events.is_empty() && s.go == prev_go && s.hwl == prev_hwl,
                    "{}: an idle frame start changed something",
                    ctx(i)
                );
            }
        } else {
            assert_eq!(s.rc, 0, "{}: the commit was refused", ctx(i));
            if pending {
                dropped += 1;
                superseded += 1;
            }
            subs += 1;
            pending = true;
            if op == 'a' || op == 'b' {
                app_idx ^= 1;
                app_w += if app_on { 1 } else { 2 };
                app_on = true;
            }
            if op == 's' || op == 'b' {
                saf_idx ^= 1;
                saf_w += 1;
            }
            if op == 'd' {
                assert!(app_on, "generator: disable with the plane off");
                app_on = false;
                app_w += 1;
            }
            pend = frame(app_on, app_idx, saf_idx);
            assert!(s.go > prev_go, "{}: the commit set no GO bit", ctx(i));
        }
        let after: BTreeSet<u32> = panel.union(&pend).copied().collect();
        for b in after.difference(&before) {
            entered[*b as usize] += 1;
        }
        for (kind, id) in events {
            if *kind == 'R' {
                released[*id as usize] += 1;
            }
        }

        // per plane, and the driver's counts
        assert_eq!(
            (s.app_go, s.saf_go),
            (app_w, saf_w),
            "{}: GO-bit writes per plane",
            ctx(i)
        );
        assert_eq!(
            (s.app_lat, s.saf_lat),
            (app_l, saf_l),
            "{}: writes loaded per plane",
            ctx(i)
        );
        assert_eq!(s.go, app_w + saf_w, "{}: GO sets vs plane writes", ctx(i));
        assert_eq!(s.hwc, s.go, "{}: commit count vs GO sets", ctx(i));
        assert_eq!(s.hwl, go_at_latch, "{}: latched count", ctx(i));
        assert_eq!(s.at_latch, go_at_latch, "{}: sets at the latch", ctx(i));
        assert_eq!(s.latches, latches, "{}: latches", ctx(i));
        assert!(
            latches - prev_latches <= 1,
            "{}: two latches in one step",
            ctx(i)
        );
        assert!(s.hwl <= s.hwc, "{}", ctx(i));
        if !pending {
            assert_eq!(s.hwl, s.hwc, "{}: all latched, none pending", ctx(i));
        }
        // submissions: latched + dropped + pending
        assert_eq!(s.subs, subs, "{}: submissions", ctx(i));
        assert_eq!(s.drop, dropped, "{}: dropped", ctx(i));
        assert_eq!(s.pres, latches, "{}: presented vs latches", ctx(i));
        assert_eq!(
            s.pres + s.drop + u32::from(pending),
            s.subs,
            "{}: presented + dropped + pending vs committed",
            ctx(i)
        );
        // releases: each buffer once per time it left use
        let in_use: BTreeSet<u32> = panel.union(&pend).copied().collect();
        for b in [1u32, 2, 10, 11] {
            let due = entered[b as usize] - u32::from(in_use.contains(&b));
            assert_eq!(
                released[b as usize],
                due,
                "{}: buffer {b} released {} times, {due} due",
                ctx(i),
                released[b as usize]
            );
        }
    }
    // the script exercised what it claims to
    assert!(idle > 500, "only {idle} idle frame starts");
    assert!(superseded > 500, "only {superseded} supersedes");
    assert!(latches > 1000, "only {latches} latches");
    assert!(app_w > 1000 && saf_w > 1000, "plane writes {app_w}/{saf_w}");
}
