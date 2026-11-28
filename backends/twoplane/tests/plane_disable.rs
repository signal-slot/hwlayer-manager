//! The two-plane backend when one plane is switched off and on again.
//!
//! The backend is C (`ce_twoplane.c`) and this crate forbids unsafe code, so
//! the test builds a C program with the system C compiler (a fake panel with
//! shadow and active registers, the backend, the engine's C API; as
//! `tests/latch_props.rs` does), runs it, and reads its trace.
//!
//! The scene: both planes on (application layer on buffer 1, safety layer on
//! buffer 10), then a frame with the application layer removed, then a frame
//! with it back. Each frame is followed by a frame start (VSYNC) and the
//! events taken. The test pins today's behaviour:
//!
//! * removing the application layer writes one thing, `enable_app_plane(off)`,
//!   and the shadow and active registers show the plane off; the safety plane
//!   has no write and its registers are unchanged;
//! * adding it back writes the buffer and enables the plane (two commits);
//! * commits advance with each write, the latched count follows at the frame
//!   start and equals the commit count then (`docs/twoplane-backend.md`:
//!   `latched_count` reaches `commit_count` once a commit's writes are on the
//!   panel), and each frame is reported as presented once;
//! * the removed layer's buffer is reported released once, when the frame
//!   without it is latched, and not again when it is added back.
//!
//! The safety layer cannot be removed: the backend refuses a frame without it
//! (`CE_ERR_BACKEND_REJECTED`). That is checked last, as it is also part of
//! today's behaviour; `docs/twoplane-backend.md` does not say it.
//!
//! Nothing here is a hardware result.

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

static void frame_start(void)
{
	if (fake.latched != fake.commits) {
		fake.active = fake.shadow;
		fake.latched = fake.commits;
	}
	if (fake.cb != NULL) fake.cb(&fake, fake.cb_user);
}
static void wrote(const char *what, unsigned arg)
{
	fake.commits++;
	printf("WRITE %s %u\n", what, arg);
}
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b)
{
	(void)d;
	fake.shadow.app_pa = (uint32_t)b->pa;
	wrote("set_app_buffer", 1);
	return 0;
}
static int hw_enable_app_plane(const void *d, bool e)
{
	(void)d;
	fake.shadow.app_on = e;
	wrote("enable_app_plane", e);
	return 0;
}
static int hw_safety_flip(const void *d)
{
	(void)d;
	fake.shadow.safety ^= 1u;
	wrote("safety_flip", 0);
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
static void state(const char *tag)
{
	printf("%s commits=%u latched=%u shadow=%d,%u active=%d,%u buf1=%d buf10=%d\n", tag,
	       fake.commits, fake.latched, fake.shadow.app_on, fake.shadow.safety,
	       fake.active.app_on, fake.active.safety, ce_buffer_state(engine, 1),
	       ce_buffer_state(engine, 10));
}
static void drain(void)
{
	ce_event e;
	while (ce_poll_event(engine, &e) == 1) {
		static const char k[] = "PDR";
		printf("EVENT %c %llu\n", k[e.kind],
		       (unsigned long long)(e.kind == CE_EVENT_RELEASED ? e.buffer : e.submission));
	}
}
/* a frame of the application buffer (0: none) and the safety buffer (0: none) */
static void frame(const char *tag, uint32_t app, uint32_t safety)
{
	ce_layer l[2];
	size_t n = 0;
	uint64_t sub = 0;
	if (safety) l[n++] = layer(safety, 10, CE_BLEND_PREMULTIPLIED);
	if (app) l[n++] = layer(app, 0, CE_BLEND_OPAQUE);
	ce_frame fr = {.layers = l, .layer_count = n, .output = 0};
	int rc = ce_present(engine, &fr, &sub, NULL);
	printf("PRESENT %s rc=%d sub=%llu\n", tag, rc, rc == 0 ? (unsigned long long)sub : 0ull);
	state("AFTER_PRESENT");
	frame_start();
	state("AFTER_VSYNC");
	drain();
	printf("END_FRAME\n");
}

int main(void)
{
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
	state("START");
	printf("END_FRAME\n");
	frame("both", 1, 10);
	frame("no_app", 0, 10);
	frame("app_back", 1, 10);
	frame("no_safety", 1, 0);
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

/// The runner's trace, one `Vec` of lines per frame; `[0]` is the start.
/// Built and run once for all tests.
fn trace() -> &'static [Vec<String>] {
    static TRACE: OnceLock<Vec<Vec<String>>> = OnceLock::new();
    TRACE.get_or_init(build_trace)
}

fn build_trace() -> Vec<Vec<String>> {
    let library = build_static_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join("plane_disable_runner.c");
    std::fs::write(&source, RUNNER).unwrap();
    let program = dir.join("plane_disable_runner");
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
    let output = run(&mut Command::new(&program), "the plane_disable runner");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut frames = vec![Vec::new()];
    for line in text.lines() {
        if line == "END_FRAME" {
            frames.push(Vec::new());
        } else {
            frames.last_mut().unwrap().push(line.to_string());
        }
    }
    // the first END_FRAME closed the start; one more frame list follows each
    frames.pop();
    frames
}

fn has(frame: &[String], line: &str) -> bool {
    frame.iter().any(|l| l == line)
}

fn count(frame: &[String], prefix: &str) -> usize {
    frame.iter().filter(|l| l.starts_with(prefix)).count()
}

/// The first line that starts with `prefix`.
fn line<'a>(frame: &'a [String], prefix: &str) -> &'a str {
    frame
        .iter()
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line {prefix:?} in {frame:#?}"))
}

#[test]
fn removing_a_layer_disables_its_plane_and_only_that() {
    let t = trace();
    let (both, removed) = (&t[1], &t[2]);

    // both planes on: the application buffer and the plane switched on
    // (2 commits); the safety plane already scans buffer 10: no write
    assert_eq!(count(both, "WRITE"), 2, "{both:#?}");
    assert!(has(both, "WRITE set_app_buffer 1"));
    assert!(has(both, "WRITE enable_app_plane 1"));
    assert_eq!(count(both, "WRITE safety_flip"), 0);
    assert!(
        line(both, "AFTER_VSYNC").contains("active=1,0"),
        "{both:#?}"
    );

    // the layer removed: one write, the plane switched off, nothing else
    assert_eq!(count(removed, "WRITE"), 1, "{removed:#?}");
    assert!(has(removed, "WRITE enable_app_plane 0"));
    let pending = line(removed, "AFTER_PRESENT");
    assert!(
        pending.contains("shadow=0,0") && pending.contains("active=1,0"),
        "off in the shadow registers, still on the panel before the frame start: {pending}"
    );
    let latched = line(removed, "AFTER_VSYNC");
    assert!(
        latched.contains("shadow=0,0") && latched.contains("active=0,0"),
        "off on the panel after the frame start: {latched}"
    );
    // the other plane: same buffer, no flip, no write
    assert_eq!(count(removed, "WRITE safety_flip"), 0);
    assert_eq!(count(removed, "WRITE set_app_buffer"), 0);
}

#[test]
fn adding_the_layer_back_enables_the_plane_again() {
    let t = trace();
    let back = &t[3];

    // the buffer is written again, and the plane switched on: two commits
    assert_eq!(count(back, "WRITE"), 2, "{back:#?}");
    assert!(has(back, "WRITE set_app_buffer 1"));
    assert!(has(back, "WRITE enable_app_plane 1"));
    assert_eq!(count(back, "WRITE safety_flip"), 0);
    assert!(
        line(back, "AFTER_VSYNC").contains("shadow=1,0 active=1,0"),
        "{back:#?}"
    );
}

#[test]
fn commits_and_latched_counts_follow_the_go_bit_model() {
    let t = trace();
    let counts = |frame: &[String], tag: &str| -> (u32, u32) {
        let l = line(frame, tag);
        let field = |name: &str| -> u32 {
            let rest = &l[l.find(name).unwrap() + name.len()..];
            rest.split_whitespace().next().unwrap().parse().unwrap()
        };
        (field("commits="), field("latched="))
    };
    assert_eq!(counts(&t[0], "START"), (0, 0));
    // commits move with the writes, the latched count only at a frame start,
    // when it reaches the commit count
    let writes = [2u32, 1, 2];
    let mut before = 0;
    for (i, &w) in writes.iter().enumerate() {
        let frame = &t[i + 1];
        let (pc, pl) = counts(frame, "AFTER_PRESENT");
        assert_eq!(pc, before + w, "frame {}: commits after the writes", i + 1);
        assert_eq!(pl, before, "frame {}: nothing latched before VSYNC", i + 1);
        assert_eq!(counts(frame, "AFTER_VSYNC"), (before + w, before + w));
        before += w;
    }
}

#[test]
fn each_frame_is_presented_once_and_the_removed_buffer_released_once() {
    let t = trace();
    let released: Vec<&String> = t
        .iter()
        .flatten()
        .filter(|l| l.starts_with("EVENT R"))
        .collect();
    // buffer 1 leaves the panel with the frame that does not use it; adding
    // it back releases nothing, and the safety buffer is never released
    assert_eq!(released, ["EVENT R 1"], "{t:#?}");
    assert!(
        has(&t[2], "EVENT R 1"),
        "released with the frame without it"
    );
    assert_eq!(count(&t[1], "EVENT R"), 0);
    assert_eq!(count(&t[3], "EVENT R"), 0);
    // one latch event per frame, no drops
    for frame in &t[1..=3] {
        assert_eq!(count(frame, "EVENT P"), 1, "{frame:#?}");
        assert_eq!(count(frame, "EVENT D"), 0, "{frame:#?}");
    }
}

#[test]
fn the_safety_layer_cannot_be_removed() {
    let t = trace();
    let refused = &t[4];
    assert!(
        line(refused, "PRESENT no_safety").contains("rc=-"),
        "{refused:#?}"
    );
    // nothing written, nothing latched, nothing released
    assert_eq!(count(refused, "WRITE"), 0);
    assert_eq!(count(refused, "EVENT"), 0);
    let state = line(refused, "AFTER_PRESENT");
    assert!(state.contains("commits=5 latched=5"), "{state}");
}
