//! The two-plane backend's application plane disabled and enabled again
//! while the safety plane keeps updating (M3-03 host input).
//!
//! The backend has no separate "disable the application plane" call. A frame
//! without a layer for plane 0 is the disable: the backend then calls
//! `ce_twoplane_hw.enable_app_plane(false)` (one commit); a frame with the
//! layer is the enable (`set_app_buffer`, then `enable_app_plane(true)`).
//! The tests drive that through the C API (`ce_present`) over a fake panel with
//! shadow and active registers; a vsync is a fake tick (`frame_start`) that
//! copies shadow to active when commits are ahead of latched. Like
//! `tests/plane_disable.rs`, each scenario builds a small C program with the
//! system C compiler and reads the lines it prints. Nothing here is a timing
//! or hardware result.
//!
//! Scenario ops: `A` present app+safety, `N` present safety only (app plane
//! disabled), `F` flip the safety buffer and present, `V` fake vsync plus
//! draining events, `T` print totals. Spaces are ignored.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const RUNNER: &str = r#"
#include "ce_twoplane.h"
#include "composition_engine.h"
#include <stdio.h>

enum { W = 64, H = 32 };

struct regs { bool app_on; uint32_t app_pa; unsigned safety; };
static struct {
	struct regs shadow, active;
	uint32_t commits, latched;
	ce_twoplane_vsync_cb_t cb;
	void *cb_user;
	uint32_t safety_mem[2][4];
	uint32_t app_mem[4];
} fake;

static unsigned n_set, n_enable_on, n_enable_off, n_flip;

static void frame_start(void)
{
	if (fake.latched != fake.commits) {
		fake.active = fake.shadow;
		fake.latched = fake.commits;
	}
	if (fake.cb != NULL) fake.cb(&fake, fake.cb_user);
}
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b)
{
	(void)d;
	fake.shadow.app_pa = (uint32_t)b->pa;
	n_set++; fake.commits++;
	return 0;
}
static int hw_enable_app_plane(const void *d, bool e)
{
	(void)d;
	fake.shadow.app_on = e;
	if (e) n_enable_on++; else n_enable_off++;
	fake.commits++;
	return 0;
}
static int hw_safety_flip(const void *d)
{
	(void)d;
	fake.shadow.safety ^= 1u;
	n_flip++; fake.commits++;
	return 0;
}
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

static struct ce_twoplane_record table[3];
static unsigned int port_irq_lock(void) { return 0; }
static void port_irq_unlock(unsigned key) { (void)key; }
static void port_wake(void *a) { (void)a; }
static const struct ce_twoplane_record *port_lookup(void *a, uint32_t id)
{
	(void)a;
	for (size_t i = 0; i < 3; i++) if (table[i].id == id) return &table[i];
	return NULL;
}
static bool port_ready(const void *d) { (void)d; return true; }
static const struct ce_twoplane_port port = {
	port_irq_lock, port_irq_unlock, port_wake, NULL, port_lookup, NULL, port_ready,
};

static struct ce_twoplane backend;
static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static ce_engine *engine;

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){.buffer = buffer, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
			  .transform = CE_TRANSFORM_NORMAL};
}
static unsigned presented, dropped, released, rel_app, refused;
static void drain(void)
{
	ce_event e;
	while (ce_poll_event(engine, &e) == 1) {
		if (e.kind == CE_EVENT_RELEASED) {
			released++;
			if (e.buffer == 1) rel_app++;
			printf("EVENT released %llu\n", (unsigned long long)e.buffer);
		} else {
			if (e.kind == CE_EVENT_DROPPED) dropped++; else presented++;
			printf("EVENT kind%d %llu\n", (int)e.kind, (unsigned long long)e.submission);
		}
	}
}
static void frame(uint32_t app, uint32_t safety)
{
	ce_layer l[2];
	size_t n = 0;
	uint64_t sub = 0;
	l[n++] = layer(safety, 10, CE_BLEND_PREMULTIPLIED);
	if (app) l[n++] = layer(app, 0, CE_BLEND_OPAQUE);
	ce_frame fr = {.layers = l, .layer_count = n, .output = 0};
	int rc = ce_present(engine, &fr, &sub, NULL);
	if (rc != 0) refused++;
	printf("PRESENT app=%u safety=%u rc=%d\n", app, safety, rc);
}
static void totals(void)
{
	printf("T commits=%u latched=%u presented=%u dropped=%u released=%u rel_app=%u refused=%u set_app=%u en_on=%u "
	       "en_off=%u flips=%u shadow_app=%d active_app=%d active_safety=%u app_on=%d\n",
	       fake.commits, fake.latched, presented, dropped, released, rel_app, refused, n_set, n_enable_on,
	       n_enable_off, n_flip, fake.shadow.app_on, fake.active.app_on, fake.active.safety,
	       backend.app_on);
}

int main(int argc, char **argv)
{
	uint32_t safety = 10;
	bool app = false;
	if (argc != 2) return 2;
	table[0] = (struct ce_twoplane_record){.id = 1, .seq = 1, .pa = (uintptr_t)fake.app_mem,
		.width = W, .height = H, .stride_bytes = W * 2, .format = CE_FORMAT_RGB565};
	table[1] = (struct ce_twoplane_record){.id = 10, .seq = 1, .pa = (uintptr_t)fake.safety_mem[0],
		.width = W, .height = H, .stride_bytes = W * 4, .format = CE_FORMAT_ARGB8888};
	table[2] = (struct ce_twoplane_record){.id = 11, .seq = 1, .pa = (uintptr_t)fake.safety_mem[1],
		.width = W, .height = H, .stride_bytes = W * 4, .format = CE_FORMAT_ARGB8888};
	if (ce_twoplane_init(&backend, &hw, &port, &fake) != 0) return 3;
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	if (engine == NULL) return 4;
	for (int i = 0; i < 3; i++) {
		uint32_t id = table[i].id;
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, W, H, table[i].format};
		if (ce_register_buffer(engine, id, &info) != CE_OK ||
		    ce_finish_write(engine, id) != CE_OK) return 5;
	}
	for (const char *p = argv[1]; *p; p++) {
		switch (*p) {
		case 'A': app = true; frame(1, safety); break;
		case 'N': app = false; frame(0, safety); break;
		case 'F': safety = safety == 10 ? 11 : 10; frame(app ? 1 : 0, safety); break;
		case 'V': frame_start(); drain(); break;
		case 'T': totals(); break;
		case ' ': break;
		default: return 2;
		}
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
        let source = dir.join("app_disable_min_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("app_disable_min_runner");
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

/// What a scenario printed: the lines, and the last `T` totals as a map.
struct Out {
    lines: Vec<String>,
    totals: BTreeMap<String, i64>,
}

impl Out {
    fn of(script: &str) -> Out {
        let output = run(Command::new(runner()).arg(script), script);
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        let totals = lines
            .iter()
            .rev()
            .find(|l| l.starts_with("T "))
            .map(|l| {
                l.split_whitespace()
                    .skip(1)
                    .filter_map(|kv| kv.split_once('='))
                    .map(|(k, v)| (k.to_string(), v.parse().unwrap()))
                    .collect()
            })
            .unwrap_or_default();
        Out { lines, totals }
    }

    fn t(&self, key: &str) -> i64 {
        *self
            .totals
            .get(key)
            .unwrap_or_else(|| panic!("no {key} in {:#?}", self.lines))
    }
}

/// (1) Disabling with a commit pending. Today's behaviour is recorded here
/// from a run: the disable goes through (`enable_app_plane(false)` is
/// called, one more commit) and takes the place of the pending submission
/// (`replace_pending`: writes before a latch ride on the pending one), so
/// the earlier submission is reported dropped (never presented). The one latch at
/// the vsync carries the disable, the plane is off on the panel, and buffer
/// 1 is released once.
#[test]
fn disable_with_a_commit_pending() {
    let o = Out::of("AN VT");
    // commits: set_app, enable on, enable off
    assert_eq!(o.t("commits"), 3);
    assert_eq!(o.t("set_app"), 1);
    assert_eq!(o.t("en_on"), 1);
    assert_eq!(o.t("en_off"), 1, "hook called for the disable");
    assert_eq!(o.t("refused"), 0);
    assert_eq!(o.t("latched"), 3);
    assert_eq!(
        o.t("presented"),
        1,
        "only the disable is reported presented"
    );
    assert_eq!(
        o.t("dropped"),
        1,
        "the superseded submission is reported dropped"
    );
    assert_eq!(o.t("shadow_app"), 0);
    assert_eq!(o.t("active_app"), 0);
    assert_eq!(o.t("rel_app"), 1, "{:#?}", o.lines);
}

/// (2) While the app plane is disabled, safety flips and vsyncs go on: each
/// flip is one commit that latches at the next vsync and is reported once;
/// idle vsyncs latch nothing; no app write, latch or release appears.
#[test]
fn safety_updates_while_app_disabled() {
    let base = Out::of("AVNV T");
    let o = Out::of("AVNV FV FV V FV T");
    assert_eq!(o.t("app_on"), 0);
    assert_eq!(
        o.t("set_app") + o.t("en_on"),
        2,
        "no app write while disabled"
    );
    assert_eq!(o.t("en_off"), 1);
    assert_eq!(o.t("flips") - base.t("flips"), 3);
    assert_eq!(o.t("commits") - base.t("commits"), 3);
    assert_eq!(o.t("latched"), o.t("commits"));
    assert_eq!(o.t("presented") - base.t("presented"), 3, "one per flip");
    // only the old safety buffers come back (one per flip); buffer 1 not again
    assert_eq!(o.t("rel_app"), base.t("rel_app"), "no app release invented");
    assert_eq!(o.t("released") - base.t("released"), 3);
    assert_eq!(o.t("dropped"), 0);
    assert_eq!(o.t("active_app"), 0);
    assert_eq!(o.t("refused"), 0);
}

/// (3) Re-enabling and committing: the first commit latches at the next
/// vsync exactly once; later vsyncs do not report it again.
#[test]
fn reenable_latches_once() {
    let before = Out::of("AVNV FV T");
    let o = Out::of("AVNV FV AV V V T");
    assert_eq!(o.t("set_app") - before.t("set_app"), 1);
    assert_eq!(o.t("en_on") - before.t("en_on"), 1);
    assert_eq!(o.t("commits") - before.t("commits"), 2);
    assert_eq!(o.t("presented") - before.t("presented"), 1);
    assert_eq!(o.t("latched"), o.t("commits"));
    assert_eq!(o.t("active_app"), 1);
    assert_eq!(o.t("app_on"), 1);
    // buffer 1 released once (when the disable latched), not again
    assert_eq!(o.t("rel_app"), 1, "{:#?}", o.lines);
}

/// (4) Fifty disable/enable cycles, each step followed by a fake vsync:
/// commits, latched, presented and releases stay consistent.
#[test]
fn fifty_cycles_stay_consistent() {
    let o = Out::of(&format!("{}T", "AV FV NV FV ".repeat(50)));
    // per cycle: set_app + enable on, flip, enable off, flip = 5 commits
    assert_eq!(o.t("commits"), 50 * 5);
    assert_eq!(o.t("latched"), o.t("commits"));
    assert_eq!(o.t("presented"), 50 * 4, "one report per presented frame");
    assert_eq!(o.t("set_app"), 50);
    assert_eq!(o.t("en_on"), 50);
    assert_eq!(o.t("en_off"), 50);
    assert_eq!(o.t("flips"), 100);
    assert_eq!(o.t("rel_app"), 50, "buffer 1 released once per disable");
    assert_eq!(o.t("dropped"), 0);
    assert_eq!(o.t("refused"), 0);
    assert_eq!(o.t("app_on"), 0);
    assert_eq!(o.t("active_app"), 0);
}

/// (5) The gap: no API call or hook disables the app plane on its own. The
/// only path is a frame without the app layer (which must still carry the
/// safety layer; without it the frame is refused, see
/// `tests/plane_disable.rs`). The tests above use that path. A repeated
/// disable writes nothing.
#[test]
fn disable_has_no_call_of_its_own() {
    let h = std::fs::read_to_string(backend_dir().join("ce_twoplane.h")).unwrap();
    assert!(h.contains("int (*enable_app_plane)(const void *dev, bool enable);"));
    assert!(!h.contains("disable_app"));
    let o = Out::of("AVNV NV T");
    assert_eq!(o.t("en_off"), 1);
}
