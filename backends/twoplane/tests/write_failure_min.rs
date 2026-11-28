//! A failing two-plane hardware write, through the hooks of `ce_twoplane_hw`.
//!
//! The backend is C and takes its panel as a table of function pointers
//! (`struct ce_twoplane_hw`). `set_app_buffer`, `enable_app_plane` and
//! `safety_flip` return an int, so a test panel can make a write fail: this
//! file's fake has a switch per hook. A failure hook therefore exists and
//! needs no source change. Three cases record what the backend does today.
//! Like `tests/reinit.rs`, each builds a small C program with the system C
//! compiler and checks the `key=value` lines it prints.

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
enum { APP1 = 1, SAFE0 = 10, SAFE1 = 11 };

struct regs { bool app_on; unsigned safety; };
static struct {
	struct regs shadow, active;
	uint32_t commits, latched;
	unsigned writes, enable_on, set_app;
	bool fail_set, fail_enable;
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
	if (fake.cb) fake.cb(&fake, fake.cb_user);
}
static bool hw_app_format_ok(uint32_t f) { return f == CE_FORMAT_RGB565; }
static int hw_set_app_buffer(const void *d, const struct ce_twoplane_buf *b)
{
	(void)d; (void)b;
	if (fake.fail_set) return -1;
	fake.set_app++; fake.commits++; fake.writes++; return 0;
}
static int hw_enable_app_plane(const void *d, bool e)
{
	(void)d;
	if (fake.fail_enable) return -1;
	fake.shadow.app_on = e; if (e) fake.enable_on++;
	fake.commits++; fake.writes++; return 0;
}
static int hw_safety_flip(const void *d)
{ (void)d; fake.shadow.safety ^= 1u; fake.commits++; fake.writes++; return 0; }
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

static void setup(void)
{
	const uint32_t ids[3] = {APP1, SAFE0, SAFE1};
	memset(&fake, 0, sizeof(fake));
	table[0] = (struct ce_twoplane_record){APP1, 1, (uintptr_t)fake.app_mem, W, H, W * 2,
					       CE_FORMAT_RGB565};
	table[1] = (struct ce_twoplane_record){SAFE0, 0, (uintptr_t)fake.safety_mem[0], W, H, W * 4,
					       CE_FORMAT_ARGB8888};
	table[2] = (struct ce_twoplane_record){SAFE1, 0, (uintptr_t)fake.safety_mem[1], W, H, W * 4,
					       CE_FORMAT_ARGB8888};
	if (ce_twoplane_init(&backend, &hw, &port, &fake) != 0) exit(3);
	engine = ce_engine_init(storage, sizeof(storage), &ce_twoplane_ops, &backend);
	if (engine == NULL) exit(4);
	for (int i = 0; i < 3; i++) {
		const ce_buffer_info info = {CE_MODIFIER_LINEAR, W, H,
					     ids[i] >= 10 ? CE_FORMAT_ARGB8888 : CE_FORMAT_RGB565};
		if (ce_register_buffer(engine, ids[i], &info) != CE_OK ||
		    ce_finish_write(engine, ids[i]) != CE_OK) exit(5);
	}
}

static int present(uint32_t safety, uint64_t *sub)
{
	ce_layer l[2];
	l[0] = (ce_layer){.buffer = safety, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = 10, .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_PREMULTIPLIED,
			  .transform = CE_TRANSFORM_NORMAL};
	l[1] = (ce_layer){.buffer = APP1, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
			  .z_order = 0, .alpha = CE_ALPHA_OPAQUE, .blend = CE_BLEND_OPAQUE,
			  .transform = CE_TRANSFORM_NORMAL};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	return ce_present(engine, &fr, sub, NULL);
}

static void state(const char *tag)
{
	printf("%s.pending=%d\n%s.app_on=%d\n%s.app_id=%u\n%s.writes=%u\n%s.set_app=%u\n"
	       "%s.enable_on=%u\n%s.commits=%u\n",
	       tag, backend.pending, tag, backend.app_on, tag, backend.app_id, tag, fake.writes, tag,
	       fake.set_app, tag, fake.enable_on, tag, fake.commits);
}

int main(int argc, char **argv)
{
	uint64_t s = 0;
	int rc;

	if (argc != 2) return 2;
	setup();
	printf("rejected=%d\n", (int)CE_ERR_BACKEND_REJECTED);
	if (strcmp(argv[1], "set_fails") == 0) {
		fake.fail_set = true;
		rc = present(SAFE0, &s);
		printf("rc=%d\n", rc);
		state("after");
	} else if (strcmp(argv[1], "enable_fails") == 0) {
		fake.fail_enable = true;
		rc = present(SAFE0, &s);
		printf("rc=%d\n", rc);
		state("after");
	} else if (strcmp(argv[1], "next_commit") == 0) {
		fake.fail_enable = true;
		rc = present(SAFE0, &s);
		printf("rc1=%d\n", rc);
		fake.fail_enable = false;
		rc = present(SAFE0, &s);
		printf("rc2=%d\nsub2=%llu\n", rc, (unsigned long long)s);
		state("after");
		frame_start();
		printf("active_app_on=%d\nlatched=%u\n", fake.active.app_on, fake.latched);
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
        let source = dir.join("write_failure_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("write_failure_runner");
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

/// A failed `set_app_buffer` during a commit is refused before any write.
#[test]
fn failed_commit_write_is_refused() {
    let out = Out::of("set_fails");
    let rejected = out.0["rejected"].clone();
    out.is(&[
        ("rc", rejected.as_str()),
        ("after.writes", "0"),
        ("after.commits", "0"),
        ("after.pending", "0"),
        ("after.app_on", "0"),
        ("after.app_id", "0"),
    ]);
}

/// A failed plane enable comes back as a refusal.
#[test]
fn failed_plane_enable_is_refused_after_the_buffer_write() {
    let out = Out::of("enable_fails");
    let rejected = out.0["rejected"].clone();
    out.is(&[
        ("rc", rejected.as_str()),
        ("after.pending", "0"),
        ("after.app_on", "0"),
        ("after.enable_on", "0"),
        // current behaviour: the buffer write before the failed enable stays
        // (one commit counted) although the frame was refused and nothing is
        // pending, so the panel can latch a half-built frame
        ("after.set_app", "1"),
        ("after.commits", "1"),
        ("after.app_id", "1"),
    ]);
}

/// The commit after a failure goes through and enables the plane.
#[test]
fn next_commit_after_a_failure_succeeds() {
    let out = Out::of("next_commit");
    let rejected = out.0["rejected"].clone();
    out.is(&[
        ("rc1", rejected.as_str()),
        ("rc2", "0"),
        ("sub2", "1"),
        ("after.pending", "1"),
        ("after.app_on", "1"),
        ("after.enable_on", "1"),
        ("active_app_on", "1"),
        // current behaviour: the plane is still off, so the retry writes the
        // buffer a second time (set_app = 2) before the enable
        ("after.set_app", "2"),
    ]);
}
