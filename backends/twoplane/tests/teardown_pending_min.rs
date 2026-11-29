//! A submission pending at teardown never leaks into the next session.
//!
//! The backend drops a committed but not yet latched submission silently when
//! it is torn down (there is no destroy call; the backend struct and the
//! engine storage are initialised again). Whether that is a defect is
//! undecided, so this file does NOT assert what happens to the dropped
//! submission at teardown (release, event or neither). It asserts only what
//! holds both ways, in the session that follows on a fresh panel:
//!
//! - a vsync before any new commit latches nothing, reports no event (so no
//!   release or latch for the old submission's id) and writes no register;
//! - a new commit then latches and releases normally, and the panel's commit,
//!   latched and write counts start from zero.
//!
//! Two cases: a frame pending on the application plane, and a safety-plane
//! flip pending alone. Not expressible with the existing API: a teardown
//! while the panel keeps its counters (the old pending commit would latch
//! into the new session's panel; `tests/reinit.rs` `pending_dropped` records
//! that), so only a fresh panel is covered. Like `tests/reinit.rs` each case
//! builds a small C program and checks the `key=value` lines it prints.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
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
	unsigned writes, set_app, flips;
	uintptr_t last_app_pa;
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
{
	(void)d;
	fake.last_app_pa = b->pa; fake.set_app++; fake.commits++; fake.writes++; return 0;
}
static int hw_enable_app_plane(const void *d, bool e)
{ (void)d; fake.shadow.app_on = e; fake.commits++; fake.writes++; return 0; }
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
static void port_wake(void *a) { (void)a; }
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

static struct ce_twoplane backend;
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

static void start(void)
{
	if (ce_twoplane_init(&backend, &hw, &port, &fake) != 0) exit(3);
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	if (engine == NULL) exit(4);
	for (int i = 0; i < 4; i++) {
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, W, H,
					     ids[i] >= 10 ? CE_FORMAT_ARGB8888 : CE_FORMAT_RGB565};
		if (ce_register_buffer(engine, ids[i], &info) != CE_OK ||
		    ce_finish_write(engine, ids[i]) != CE_OK) exit(5);
	}
}

static uint64_t present(uint32_t app, uint32_t safety)
{
	ce_layer l[2];
	uint64_t sub = 0;
	for (int i = 0; i < 2; i++) {
		uint32_t id = i ? app : safety;
		l[i] = (ce_layer){.buffer = id, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
				  .z_order = i ? 0 : 10, .alpha = CE_ALPHA_OPAQUE,
				  .blend = i ? CE_BLEND_OPAQUE : CE_BLEND_PREMULTIPLIED,
				  .transform = CE_TRANSFORM_NORMAL};
	}
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	if (ce_present(engine, &fr, &sub, NULL) != 0) exit(6);
	return sub;
}

/* Takes every event; prints counts and the submission id of the last
 * presented one. */
static void drain(const char *tag)
{
	ce_event e;
	unsigned p = 0, d = 0, r = 0, o = 0;
	unsigned long long last = 0;
	while (ce_poll_event(engine, &e) == 1) {
		if (e.kind == CE_EVENT_PRESENTED) { p++; last = e.submission; }
		else if (e.kind == CE_EVENT_DROPPED) d++;
		else if (e.kind == CE_EVENT_RELEASED) r++;
		else o++;
	}
	printf("%s.presented=%u\n%s.dropped=%u\n%s.released=%u\n%s.other=%u\n%s.last_sub=%llu\n",
	       tag, p, tag, d, tag, r, tag, o, tag, last);
}

static void panel(const char *tag)
{
	printf("%s.commits=%u\n%s.latched=%u\n%s.writes=%u\n%s.set_app=%u\n%s.flips=%u\n"
	       "%s.pending=%d\n",
	       tag, fake.commits, tag, fake.latched, tag, fake.writes, tag, fake.set_app, tag,
	       fake.flips, tag, backend.pending);
}

int main(int argc, char **argv)
{
	uint64_t s;

	if (argc != 2) return 2;
	fresh_panel();
	start();
	/* session 1: two latched frames, then one that stays pending */
	present(APP1, SAFE0);
	frame_start();
	if (strcmp(argv[1], "app") == 0) {
		s = present(APP2, SAFE0); /* app buffer and plane enable pending */
	} else if (strcmp(argv[1], "safety") == 0) {
		frame_start();
		s = present(APP1, SAFE1); /* only a safety flip pending */
	} else {
		return 2;
	}
	printf("old.sub=%llu\nold.pending=%d\n", (unsigned long long)s, backend.pending);
	/* teardown before any vsync: new panel, old backend struct overwritten,
	 * engine storage initialised again; nothing is drained here */
	fresh_panel();
	memset(&backend, 0xA5, sizeof(backend));
	start();
	panel("init");
	/* session 2: a vsync with no commit */
	frame_start();
	panel("idle");
	drain("idle.events");
	/* a first commit, latched at the next vsync */
	s = present(APP2, SAFE1);
	printf("new.sub=%llu\n", (unsigned long long)s);
	panel("commit");
	frame_start();
	panel("latch");
	printf("latch.app_pa_is_new=%d\nlatch.safety_is_new=%d\n",
	       fake.last_app_pa == (uintptr_t)fake.app_mem[1], fake.active.safety == 1u);
	drain("latch.events");
	/* a second commit, latched, releases the first one's buffers */
	present(APP1, SAFE0);
	frame_start();
	panel("second");
	drain("second.events");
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
        let source = dir.join("teardown_pending_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("teardown_pending_runner");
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

/// What a scenario printed.
struct Out(BTreeMap<String, String>);

impl Out {
    fn of(scenario: &str) -> Out {
        let output = run(Command::new(runner()).arg(scenario), scenario);
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        print!("{text}");
        Out(text
            .lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect())
    }

    /// Asserts that every `key` has the given value.
    fn is(&self, expected: &[(&str, &str)]) {
        for (key, want) in expected {
            let got = self.0.get(*key).unwrap_or_else(|| panic!("no {key}"));
            assert_eq!(got, want, "{key}");
        }
    }
}

/// What must hold in the second session, whatever became of the old pending
/// submission (not asserted).
fn second_session_is_clean(out: &Out) {
    out.is(&[
        // a fresh start: counters at zero, nothing pending
        ("init.commits", "0"),
        ("init.latched", "0"),
        ("init.writes", "0"),
        ("init.pending", "0"),
        // a vsync with no commit: nothing latched, no write, no event at all
        ("idle.commits", "0"),
        ("idle.latched", "0"),
        ("idle.writes", "0"),
        ("idle.set_app", "0"),
        ("idle.flips", "0"),
        ("idle.events.presented", "0"),
        ("idle.events.dropped", "0"),
        ("idle.events.released", "0"),
        ("idle.events.other", "0"),
        // the first commit of the session is submission 1 and latches
        ("new.sub", "1"),
        ("commit.latched", "0"),
        ("latch.commits", out.0["commit.commits"].as_str()),
        ("latch.latched", out.0["commit.commits"].as_str()),
        ("latch.pending", "0"),
        ("latch.app_pa_is_new", "1"),
        ("latch.safety_is_new", "1"),
        ("latch.events.presented", "1"),
        ("latch.events.last_sub", "1"),
        ("latch.events.dropped", "0"),
        // the second commit latches too; the first frame's buffers come back
        ("second.latched", out.0["second.commits"].as_str()),
        ("second.events.presented", "1"),
        ("second.events.last_sub", "2"),
        ("second.events.dropped", "0"),
    ]);
    let released: u32 = out.0["second.events.released"].parse().unwrap();
    assert!(released >= 1, "no release after the second latch");
    let commits: u32 = out.0["latch.commits"].parse().unwrap();
    assert!(commits >= 1, "the first commit wrote nothing");
}

/// A frame pending on the application plane at teardown.
#[test]
fn pending_app_frame_does_not_leak_into_the_next_session() {
    let out = Out::of("app");
    out.is(&[("old.pending", "1")]);
    second_session_is_clean(&out);
}

/// A safety-plane flip pending alone at teardown.
#[test]
fn pending_safety_flip_does_not_leak_into_the_next_session() {
    let out = Out::of("safety");
    out.is(&[("old.pending", "1")]);
    second_session_is_clean(&out);
}
