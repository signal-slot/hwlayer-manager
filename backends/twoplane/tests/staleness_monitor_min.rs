//! Model of the M3-03 producer staleness monitor, driven together with the
//! real two-plane backend on a fake vsync clock.
//!
//! `docs/m3-03-detection-design.md` (§2.1, §3, §4) designs a monitor outside
//! the engine: `stale_vsyncs` counts vsyncs since the producer's last
//! **successful** `ce_present` (`CE_OK`; `CE_ERR_BACKEND_BUSY` and
//! `CE_ERR_BUFFER_NOT_READY` do not reset it). At `S_warn` it records "late",
//! at `S_fail` it declares the producer stalled and sets a flag; a later
//! successful present clears the flag. Detection never touches the safety
//! plane. The monitor does not exist in the engine or the firmware: the model
//! below lives in this file only, and `S_warn` and `S_fail` are parameters.
//! The test runs several pairs; the design's 6 and 30 are placeholders and
//! this file makes no timing claim (its unit is the vsync count).
//!
//! The backend is C and this crate forbids unsafe code, so the test builds a
//! C runner (a fake panel counting register writes, the backend and the
//! engine's C API, as in `tests/idle_vsync.rs`). Rust sends it a script of
//! commands (`v` vsync, `p A S` present, `w id` begin a write); it prints one line per command with the status, the hardware
//! counts and the cumulative events. Rust then feeds each line to the model
//! in order and checks both.
//!
//! Design rules covered: §2.1 counter reset by a CE_OK present only; `S_warn`
//! and `S_fail` crossings on the exact vsync; the safety plane untouched and
//! latched during the stall (§4 first rule, observed as the panel state and
//! the register-write count); clearing on the next present; commit count is
//! not the signal (safety-only commits do not reset the monitor).
//! Not covered: the optional heartbeat (§2.2); `CE_ERR_BACKEND_BUSY` (the
//! engine takes the latch before committing, so the backend's refusal is not
//! reachable here); the placeholder-frame policy (§4, owner decision);
//! `S_clear` above 1; aliasing with `LatchTimeout` (needs
//! `ce_set_latch_timeout`, not driven here); scenes 10 to 12.
//! Superseded commits: the design is silent. Its rule is stated on the
//! status of `present`, which a superseded present returns as `CE_OK`; the
//! monitor sees no events, so it cannot tell. The model follows the literal
//! rule and a test records that such a present resets the counter.
//! Also silent: the value of `stale_vsyncs` before the first present (the
//! model starts at 0 when the monitor starts). No hook exists to report a
//! stall as an engine event: the model's state is only comparable to the
//! backend through the commands the harness issued and the panel it observes.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const RUNNER: &str = r#"
#include "ce_twoplane.h"
#include "composition_engine.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { W = 64, H = 32 };
enum { APP_A = 1, APP_B = 2, SAFETY_0 = 10, SAFETY_1 = 11 };

static struct {
	uint32_t commits, latched;
	unsigned writes;
	bool safety_back;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][4];
	uint32_t app_mem[2][4];
} fake;
static int app_pa_one, app_on;

/* A frame start: the hardware latches what was written, then the interrupt. */
static void vsync(void)
{
	fake.latched = fake.commits;
	if (fake.cb != NULL) fake.cb(&fake, fake.cb_user);
}
static void wrote(void) { fake.commits++; fake.writes++; }
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565 || f == CE_FORMAT_ARGB8888; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b)
{
	(void)d; app_pa_one = b->pa == (uintptr_t)fake.app_mem[1]; wrote(); return 0;
}
static int hw_enable_app_plane(const void *d, bool e) { (void)d; app_on = e; wrote(); return 0; }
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

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){.buffer = buffer, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
			  .transform = CE_TRANSFORM_NORMAL};
}

/* One line per command, cumulative events, panel state. */
static unsigned ev_pres, ev_drop, ev_rel, ev_other;
static void report(const char *cmd, int rc)
{
	ce_event e;
	while (ce_poll_event(engine, &e) == 1) {
		if (e.kind == CE_EVENT_PRESENTED) ev_pres++;
		else if (e.kind == CE_EVENT_DROPPED) ev_drop++;
		else if (e.kind == CE_EVENT_RELEASED) ev_rel++;
		else ev_other++;
	}
	printf("%s | rc=%d commits=%u latched=%u writes=%u pres=%u drop=%u rel=%u other=%u "
	       "safety=%d appbuf=%d appon=%d\n", cmd, rc, (unsigned)fake.commits,
	       (unsigned)fake.latched, fake.writes, ev_pres, ev_drop, ev_rel, ev_other,
	       fake.safety_back ? 1 : 0, app_pa_one, app_on);
}
static int present(uint32_t app, uint32_t safety)
{
	ce_layer l[2] = {layer(safety, 10, CE_BLEND_PREMULTIPLIED), layer(app, 0, CE_BLEND_OPAQUE)};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	ce_error_info info = {0};
	uint64_t s = 0;
	return ce_present(engine, &fr, &s, &info);
}

int main(void)
{
	char line[64];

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
	while (fgets(line, sizeof line, stdin) != NULL) {
		unsigned a = 0, s = 0;
		int rc = 0;
		line[strcspn(line, "\n")] = 0;
		switch (line[0]) {
		case 'v': vsync(); break;
		case 'p':
			if (sscanf(line + 1, "%u %u", &a, &s) != 2) return 6;
			rc = present(a, s);
			break;
		case 'w': rc = ce_begin_write(engine, (uint32_t)atoi(line + 1)); break;
		case 'f': rc = ce_finish_write(engine, (uint32_t)atoi(line + 1)); break;
		default: return 7;
		}
		report(line, rc);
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
        let source = dir.join("staleness_monitor_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("staleness_monitor_runner");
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

/// One step of the harness script.
#[derive(Clone, Copy)]
enum Step {
    Vsync,
    /// `ce_present` of an application buffer (0 = A, 1 = B) and a safety
    /// buffer (0 or 1). `producer` says whether the harness counts it as the
    /// application producer's present (the monitor's input) or as a safety
    /// update by someone else.
    Present {
        app: u32,
        safety: u32,
        producer: bool,
    },
    BeginWrite(u32),
}

/// What the runner printed after one command.
#[derive(Debug, Clone)]
struct Obs {
    rc: i32,
    commits: u32,
    latched: u32,
    writes: u32,
    pres: u32,
    drop: u32,
    other: u32,
    safety: i32,
    appbuf: i32,
    appon: i32,
}

fn parse(line: &str) -> Obs {
    let fields = line.split_once(" | ").expect("separator").1;
    let get = |k: &str| -> i64 {
        fields
            .split_whitespace()
            .filter_map(|f| f.split_once('='))
            .find(|(key, _)| *key == k)
            .unwrap_or_else(|| panic!("no {k} in {line}"))
            .1
            .parse()
            .unwrap()
    };
    Obs {
        rc: get("rc") as i32,
        commits: get("commits") as u32,
        latched: get("latched") as u32,
        writes: get("writes") as u32,
        pres: get("pres") as u32,
        drop: get("drop") as u32,
        other: get("other") as u32,
        safety: get("safety") as i32,
        appbuf: get("appbuf") as i32,
        appon: get("appon") as i32,
    }
}

/// The monitor of the design, §2.1 and §3: `S_warn` and `S_fail` are
/// parameters, `S_clear` is 1 (the present itself).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Ok,
    Late,
    Stalled,
}

struct Monitor {
    s_warn: u32,
    s_fail: u32,
    stale_vsyncs: u32,
    state: State,
    /// Vsyncs the last stall lasted when it was cleared.
    recovered_after: Option<u32>,
}

impl Monitor {
    fn new(s_warn: u32, s_fail: u32) -> Self {
        assert!(0 < s_warn && s_warn <= s_fail);
        Monitor {
            s_warn,
            s_fail,
            stale_vsyncs: 0,
            state: State::Ok,
            recovered_after: None,
        }
    }

    /// The vsync callback.
    fn vsync(&mut self) {
        self.stale_vsyncs += 1;
        if self.stale_vsyncs >= self.s_fail {
            self.state = State::Stalled;
        } else if self.stale_vsyncs >= self.s_warn {
            self.state = State::Late;
        }
    }

    /// A `ce_present` by the producer returned `rc`. Only `CE_OK` counts.
    fn present(&mut self, rc: i32) {
        if rc != 0 {
            return;
        }
        if self.state == State::Stalled {
            self.recovered_after = Some(self.stale_vsyncs);
        }
        self.stale_vsyncs = 0;
        self.state = State::Ok;
    }
}

/// The whole run: for every step the model state and what the backend
/// showed.
struct Run {
    steps: Vec<(Step, Obs, State, u32)>,
    monitor: Monitor,
}

fn script_of(steps: &[Step]) -> String {
    let mut s = String::new();
    for step in steps {
        match *step {
            Step::Vsync => s.push_str("v\n"),
            Step::Present { app, safety, .. } => s.push_str(&format!(
                "p {} {}\n",
                [1, 2][app as usize],
                [10, 11][safety as usize]
            )),
            Step::BeginWrite(id) => s.push_str(&format!("w {id}\n")),
        }
    }
    s
}

fn drive(s_warn: u32, s_fail: u32, steps: &[Step]) -> Run {
    let mut child = Command::new(runner())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("cannot start the runner");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script_of(steps).as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "runner failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), steps.len(), "one line per step:\n{text}");
    let mut monitor = Monitor::new(s_warn, s_fail);
    let mut out = Vec::new();
    for (step, line) in steps.iter().zip(lines) {
        let obs = parse(line);
        match *step {
            Step::Vsync => monitor.vsync(),
            Step::Present { producer: true, .. } => monitor.present(obs.rc),
            _ => {}
        }
        out.push((*step, obs, monitor.state, monitor.stale_vsyncs));
    }
    Run {
        steps: out,
        monitor,
    }
}

fn present(app: u32, safety: u32) -> Step {
    Step::Present {
        app,
        safety,
        producer: true,
    }
}

/// Threshold pairs. The design's 6 and 30 are among them only as one
/// parameter choice; nothing depends on them.
const PAIRS: [(u32, u32); 5] = [(6, 30), (2, 5), (3, 4), (1, 2), (10, 11)];

/// A producer presents every `gap` vsyncs, alternating buffers, `n` times.
fn producer(gap: u32, n: u32) -> Vec<Step> {
    let mut v = Vec::new();
    for i in 0..n {
        v.push(present(i % 2, 1));
        for _ in 0..gap {
            v.push(Step::Vsync);
        }
    }
    v
}

#[test]
fn a_steady_producer_never_trips() {
    for (warn, fail) in PAIRS {
        // the slowest producer that stays under S_warn presents every
        // S_warn - 1 vsyncs (a gap of 0 vsyncs is not a producer)
        for gap in 1..warn {
            let run = drive(warn, fail, &producer(gap, 40));
            for (_, obs, state, stale) in &run.steps {
                assert_eq!(*state, State::Ok, "({warn},{fail}) gap {gap}");
                assert!(*stale < warn);
                assert_eq!(obs.other, 0);
                // after every vsync nothing is pending, but a present
                // leaves its commits pending until the next one
                assert!(obs.latched <= obs.commits);
            }
            let last = &run.steps.last().unwrap().1;
            assert_eq!(last.latched, last.commits, "({warn},{fail}) gap {gap}");
            assert_eq!(run.monitor.recovered_after, None);
        }
        // a producer exactly at S_warn does trip "late": the boundary is
        // exclusive below and inclusive at S_warn
        let run = drive(warn, fail, &producer(warn, 3));
        if warn < fail {
            assert!(run.steps.iter().any(|s| s.2 == State::Late));
        }
    }
}

#[test]
fn a_producer_that_stops_trips_at_each_threshold_on_the_exact_vsync() {
    for (warn, fail) in PAIRS {
        let extra = 12;
        let mut steps = vec![present(0, 1), Step::Vsync];
        // the vsync above is vsync 1 of the stall counter
        let last_present = 0usize;
        for _ in 1..(fail + extra) {
            steps.push(Step::Vsync);
        }
        let run = drive(warn, fail, &steps);
        let vsync_no = |i: usize| -> u32 { (i - last_present) as u32 };
        let first = |st: State| {
            run.steps
                .iter()
                .enumerate()
                .find(|(_, s)| s.2 == st)
                .map(|(i, _)| vsync_no(i))
        };
        if warn < fail {
            assert_eq!(first(State::Late), Some(warn), "({warn},{fail}) warn");
        }
        assert_eq!(first(State::Stalled), Some(fail), "({warn},{fail}) fail");
        // never early: every earlier vsync stays below the threshold's state
        for (i, s) in run.steps.iter().enumerate().skip(1) {
            let n = vsync_no(i);
            let want = if n >= fail {
                State::Stalled
            } else if n >= warn {
                State::Late
            } else {
                State::Ok
            };
            assert_eq!(s.2, want, "({warn},{fail}) vsync {n}");
        }
        // the safety plane is latched and showing, and nothing was written,
        // from the present to the end of the stall
        let latched = &run.steps[1].1;
        assert_eq!(latched.latched, latched.commits);
        assert!(latched.commits >= 1, "the present committed");
        for (_, obs, _, _) in &run.steps[1..] {
            assert_eq!(obs.commits, latched.commits);
            assert_eq!(obs.latched, latched.commits, "still latched");
            assert_eq!(obs.writes, latched.writes, "no register write");
            assert_eq!(obs.safety, latched.safety, "safety plane untouched");
            assert_eq!(obs.appbuf, latched.appbuf);
            assert_eq!(obs.appon, 1, "application plane stays on");
            assert_eq!(obs.pres, 1, "no further events");
            assert_eq!((obs.drop, obs.other), (0, 0));
        }
    }
}

#[test]
fn a_producer_that_resumes_clears_the_state() {
    for (warn, fail) in PAIRS {
        // resume while late (only where there is a Late window), and after
        // the stall
        let mut stops = vec![fail + 3];
        if warn < fail {
            stops.push(warn);
        }
        for stop in stops {
            let mut steps = vec![present(0, 1), Step::Vsync];
            for _ in 1..stop {
                steps.push(Step::Vsync);
            }
            let resume_at = steps.len();
            steps.push(present(1, 1));
            steps.push(Step::Vsync);
            let run = drive(warn, fail, &steps);
            let before = &run.steps[resume_at - 1];
            assert_ne!(before.2, State::Ok, "({warn},{fail}) stop {stop}");
            let after = &run.steps[resume_at];
            assert_eq!(after.1.rc, 0);
            assert_eq!((after.2, after.3), (State::Ok, 0), "cleared by the present");
            // the new frame is a real commit and the next vsync latches it
            assert_eq!(after.1.commits, before.1.commits + 1, "one buffer change");
            let end = &run.steps[resume_at + 1];
            assert_eq!(end.1.latched, end.1.commits);
            // one vsync after the present is stale count 1
            let one = if fail <= 1 {
                State::Stalled
            } else if warn <= 1 {
                State::Late
            } else {
                State::Ok
            };
            assert_eq!(end.2, one, "({warn},{fail})");
            assert_eq!(end.1.appbuf, 1);
            // recovery is recorded only for a real stall
            assert_eq!(
                run.monitor.recovered_after,
                (stop >= fail).then_some(stop),
                "({warn},{fail}) stop {stop}"
            );
        }
        // after recovery the same stop trips at the same exact vsync again
        let mut steps = vec![present(0, 1)];
        steps.extend(std::iter::repeat_n(Step::Vsync, fail as usize));
        steps.push(present(1, 1));
        steps.extend(std::iter::repeat_n(Step::Vsync, fail as usize));
        let run = drive(warn, fail, &steps);
        let n = fail as usize;
        assert_eq!(run.steps[n].2, State::Stalled);
        assert_eq!(run.steps[n + 1].2, State::Ok);
        assert_eq!(run.steps[2 * n + 1].2, State::Stalled);
    }
}

#[test]
fn refused_and_superseded_presents_against_the_rule() {
    for (warn, fail) in PAIRS {
        // (a) a producer that keeps trying but is refused (a buffer still
        // being written, CE_ERR_BUFFER_NOT_READY) is stale: the monitor
        // trips at the same vsync as for a silent one
        let mut steps = vec![present(0, 1), Step::Vsync, Step::BeginWrite(2)];
        for _ in 1..(fail + 2) {
            steps.push(present(1, 1));
            steps.push(Step::Vsync);
        }
        let run = drive(warn, fail, &steps);
        let refused: Vec<_> = run
            .steps
            .iter()
            .filter(|s| matches!(s.0, Step::Present { .. }))
            .skip(1)
            .collect();
        assert!(refused.iter().all(|s| s.1.rc == -33), "({warn},{fail})");
        let first_stall = run
            .steps
            .iter()
            .position(|s| s.2 == State::Stalled)
            .unwrap();
        // present, then `fail` vsyncs; the BeginWrite and refused presents
        // in between are not vsyncs
        let vsyncs_before = run.steps[..=first_stall]
            .iter()
            .filter(|s| matches!(s.0, Step::Vsync))
            .count();
        assert_eq!(vsyncs_before as u32, fail, "({warn},{fail})");
        let last = &run.steps.last().unwrap().1;
        assert_eq!(last.latched, last.commits);

        // (b) two successful presents before one vsync: the first is
        // superseded (DROPPED). The design is silent; by its literal rule
        // (status of the call) both reset the counter.
        let steps = vec![
            present(0, 1),
            Step::Vsync,
            present(1, 1),
            present(0, 1),
            Step::Vsync,
        ];
        let run = drive(warn, fail, &steps);
        assert_eq!(run.steps[2].1.rc, 0);
        assert_eq!(run.steps[3].1.rc, 0);
        assert_eq!((run.steps[2].2, run.steps[2].3), (State::Ok, 0));
        assert_eq!((run.steps[3].2, run.steps[3].3), (State::Ok, 0));
        let end = &run.steps[4].1;
        assert_eq!(end.drop, 1, "the first of the pair was superseded");
        assert_eq!(end.pres, 2);
    }
}

#[test]
fn safety_only_commits_are_not_the_producers_liveness() {
    for (warn, fail) in PAIRS {
        // after the producer's last present, someone else keeps flipping the
        // safety buffer (commit count keeps rising); the monitor, fed by the
        // producer's presents only, still trips at `fail`
        let mut steps = vec![present(0, 1), Step::Vsync];
        for i in 1..(fail + 4) {
            steps.push(Step::Present {
                app: 0,
                safety: i % 2,
                producer: false,
            });
            steps.push(Step::Vsync);
        }
        let run = drive(warn, fail, &steps);
        let first_stall = run
            .steps
            .iter()
            .position(|s| s.2 == State::Stalled)
            .unwrap();
        let vsyncs = run.steps[..=first_stall]
            .iter()
            .filter(|s| matches!(s.0, Step::Vsync))
            .count();
        assert_eq!(vsyncs as u32, fail, "({warn},{fail})");
        let first = &run.steps[1].1;
        let last = &run.steps.last().unwrap().1;
        assert!(last.commits > first.commits, "commit count kept rising");
        assert_eq!(last.latched, last.commits);
        assert!(last.writes > first.writes, "the safety plane was written");
        assert_eq!(last.other, 0);
    }
}
