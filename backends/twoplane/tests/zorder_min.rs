//! Z-order and alpha of the two-plane backend: case B, they are NOT
//! configurable in the two-plane backend as of this commit.
//!
//! The backend is C (`ce_twoplane.c`); its public API is `ce_twoplane.h`
//! (the `ce_twoplane_hw` hooks, `ce_twoplane_init`) and the engine's
//! `ce_backend_ops`. No hook takes a stacking position or an alpha value:
//! the application plane is plane 0 at zpos 0, opaque; the safety plane is
//! plane 1 at zpos 1, premultiplied ARGB. The only blend call is
//! `safety_premultiplied`, made once at init with `true`. The tests pin that
//! fixed stacking and alpha, and what the backend does with a layer that asks
//! for something else ("current behaviour"). Host test only: no hardware
//! claim. Like the other integration tests, it builds a small C program with
//! the system C compiler against the engine's static library.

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
	unsigned writes, enable_on, set_app, flips, wakes, premult_calls;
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
{ (void)d; (void)b; fake.set_app++; fake.commits++; fake.writes++; return 0; }
static int hw_enable_app_plane(const void *d, bool e)
{
	(void)d; fake.shadow.app_on = e; if (e) fake.enable_on++;
	fake.commits++; fake.writes++; return 0;
}
static int hw_safety_flip(const void *d)
{ (void)d; fake.shadow.safety ^= 1u; fake.flips++; fake.commits++; fake.writes++; return 0; }
static void *hw_safety_buffer(const void *d, uint32_t *w, uint32_t *h, uint32_t *s)
{ (void)d; *w = W; *h = H; *s = W * 4; return fake.safety_mem[fake.shadow.safety ^ 1u]; }
static void *hw_safety_front(const void *d) { (void)d; return fake.safety_mem[fake.active.safety]; }
static int hw_safety_premultiplied(const void *d, bool on)
{ (void)d; fake.premult_calls += on ? 1u : 100u; return 0; }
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
static void port_wake(void *a) { (void)a; fake.wakes++; }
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
	static const uint32_t ids[4] = {APP1, APP2, SAFE0, SAFE1};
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

static void wires(const char *tag)
{
	printf("%s.commits=%u\n%s.writes=%u\n%s.set_app=%u\n%s.enable_on=%u\n%s.flips=%u\n"
	       "%s.premult_calls=%u\n", tag, fake.commits, tag, fake.writes, tag, fake.set_app,
	       tag, fake.enable_on, tag, fake.flips, tag, fake.premult_calls);
}

/* An application layer (APP1) and a safety layer (SAFE0) with the given
 * z_order, alpha and blend; prints the return code and the panel's writes. */
static void present(int32_t app_z, uint16_t app_alpha, int32_t safe_z, uint16_t safe_alpha,
		    uint8_t safe_blend, const char *tag)
{
	ce_layer l[2] = {
		{.buffer = APP1, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
		 .z_order = app_z, .alpha = app_alpha, .blend = CE_BLEND_OPAQUE,
		 .transform = CE_TRANSFORM_NORMAL},
		{.buffer = SAFE0, .source = {0, 0, W, H}, .destination = {0, 0, W, H},
		 .z_order = safe_z, .alpha = safe_alpha, .blend = safe_blend,
		 .transform = CE_TRANSFORM_NORMAL},
	};
	ce_frame fr = {.layers = l, .layer_count = 2, .output = 0};
	uint64_t sub = 0;
	int rc = ce_present(engine, &fr, &sub, NULL);
	printf("%s.rc=%d\n", tag, rc);
	wires(tag);
}

static void caps(void)
{
	static ce_capabilities c;
	ce_twoplane_ops.capabilities(&backend, &c);
	printf("caps.plane_count=%u\n", c.plane_count);
	for (unsigned i = 0; i < c.plane_count; i++) {
		const ce_plane_caps *p = &c.planes[i];
		printf("caps.p%u.id=%u\ncaps.p%u.kind=%u\ncaps.p%u.zpos_min=%d\ncaps.p%u.zpos_max=%d\n"
		       "caps.p%u.zpos_mutable=%u\ncaps.p%u.plane_alpha=%u\ncaps.p%u.blend_modes=%u\n",
		       i, p->id, i, p->kind, i, p->zpos_min, i, p->zpos_max, i, p->zpos_mutable, i,
		       p->plane_alpha, i, p->blend_modes);
	}
}

int main(int argc, char **argv)
{
	if (argc != 2) return 2;
	fresh_panel();
	start();
	if (strcmp(argv[1], "caps") == 0) {
		caps();
		printf("caps.blend_opaque=%u\ncaps.blend_premult=%u\ncaps.kind_primary=%u\n"
		       "caps.kind_overlay=%u\n", 1u << CE_BLEND_OPAQUE, 1u << CE_BLEND_PREMULTIPLIED,
		       CE_PLANE_PRIMARY, CE_PLANE_OVERLAY);
		wires("caps.after_init");
	} else if (strcmp(argv[1], "default") == 0) {
		present(0, CE_ALPHA_OPAQUE, 10, CE_ALPHA_OPAQUE, CE_BLEND_PREMULTIPLIED, "default");
		frame_start();
		wires("default.latched");
		printf("default.latched_count=%u\n", fake.latched);
	} else if (strcmp(argv[1], "changed") == 0) {
		present(20, CE_ALPHA_OPAQUE, 10, CE_ALPHA_OPAQUE, CE_BLEND_PREMULTIPLIED, "app_above");
		present(0, 0x8000, 10, CE_ALPHA_OPAQUE, CE_BLEND_PREMULTIPLIED, "app_alpha");
		present(0, CE_ALPHA_OPAQUE, 10, 0x8000, CE_BLEND_PREMULTIPLIED, "safe_alpha");
		present(0, CE_ALPHA_OPAQUE, 10, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE, "safe_opaque");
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
/// `twoplane.rs`); its path is the one Cargo reports.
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
        let source = dir.join("zorder_min_runner.c");
        std::fs::write(&source, RUNNER).unwrap();
        let program = dir.join("zorder_min_runner");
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

/// The planes' stacking and alpha as the backend reports them: plane 0 (the
/// application) at zpos 0, plane 1 (the safety layer) at zpos 1, neither
/// position mutable, no plane alpha, and the blend each plane takes fixed.
#[test]
fn fixed_stacking_and_alpha_in_capabilities() {
    Out::of("caps").is(&[
        ("caps.plane_count", "2"),
        ("caps.p0.id", "0"),
        ("caps.p0.kind", "0"),
        ("caps.p0.zpos_min", "0"),
        ("caps.p0.zpos_max", "0"),
        ("caps.p0.zpos_mutable", "0"),
        ("caps.p0.plane_alpha", "0"),
        ("caps.p0.blend_modes", "1"),
        ("caps.p1.id", "1"),
        ("caps.p1.kind", "1"),
        ("caps.p1.zpos_min", "1"),
        ("caps.p1.zpos_max", "1"),
        ("caps.p1.zpos_mutable", "0"),
        ("caps.p1.plane_alpha", "0"),
        ("caps.p1.blend_modes", "2"),
        // the only blend call, at init: premultiplied on, nothing else
        ("caps.after_init.premult_calls", "1"),
        ("caps.after_init.writes", "0"),
    ]);
}

/// The default frame (application layer z 0, safety layer z 10, opaque) is
/// accepted: the application plane is set and enabled, the safety plane is
/// not flipped, two commits are written and latched. The hooks carry no
/// zpos or alpha, so the writes are all there is to see of the stacking.
#[test]
fn default_stacking_writes_only_buffers_and_enable() {
    Out::of("default").is(&[
        ("default.rc", "0"),
        ("default.commits", "2"),
        ("default.writes", "2"),
        ("default.set_app", "1"),
        ("default.enable_on", "1"),
        ("default.flips", "0"),
        ("default.premult_calls", "1"),
        ("default.latched_count", "2"),
    ]);
}

/// Current behaviour: a layer that asks for another stacking or alpha is not
/// applied but refused with CE_ERR_NO_PLANE (-15) by the engine, because the
/// planes' zpos is fixed and neither takes plane alpha or the other blend.
/// Nothing is written to the panel for any of them.
#[test]
fn other_z_order_or_alpha_is_refused_without_writes() {
    let out = Out::of("changed");
    for tag in ["app_above", "app_alpha", "safe_alpha", "safe_opaque"] {
        out.is(&[
            (&format!("{tag}.rc"), "-15"),
            (&format!("{tag}.commits"), "0"),
            (&format!("{tag}.writes"), "0"),
            (&format!("{tag}.premult_calls"), "1"),
        ]);
    }
}
