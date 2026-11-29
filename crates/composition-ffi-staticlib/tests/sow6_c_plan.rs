//! SoW §6.1, §6.2 and §6.4 through the C ABI: the frame input limits, direct
//! scanout and the full-hardware plan, as a C caller sees them.
//!
//! The C program is embedded below, written to the target directory, compiled
//! against the header of `composition-ffi` and the static library, and run
//! once per scenario.
//!
//! What the C API cannot express, recorded as found:
//! - `ce_present` returns only a submission id. The plane of each layer is
//!   visible to the caller only inside its own backend's `commit` callback
//!   (the `ce_assignment` array); `ce_advise` is the call that hands the
//!   assignment back.
//! - `ce_present` has no composition path: there is no GPU-composed result
//!   to inspect, so "no layer left for GPU composition" is checked as "every
//!   layer has an assignment in `commit`" and, with `ce_advise`, as
//!   `has_compose == 0` and every layer `CE_PLACE_PLANE`.
//! - The maximum layer count is only the header constant `CE_MAX_LAYERS`; it
//!   cannot be queried at run time.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const C_SOURCE: &str = r#"
#include "composition_engine.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures;

#define CHECK_EQ(actual, expected) \
	do { \
		long long a_ = (long long)(actual), e_ = (long long)(expected); \
		if (a_ != e_) { \
			fprintf(stderr, "%s:%d: %s is %lld, expected %lld\n", __FILE__, __LINE__, \
				#actual, a_, e_); \
			failures++; \
		} \
	} while (0)

enum { OUT = 7, PLANE_BASE = 100, BUF_BASE = 1 };

/* CE_MAX_PLANES planes, one per possible layer; plane i is fixed at zpos i. */
struct dss {
	int checks, commits;
	size_t last_count;
	ce_assignment last[CE_MAX_PLANES];
	uint32_t last_buffers[CE_MAX_PLANES];
	bool latch;
	uint64_t latched;
};

static void caps_fill(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 1024, .height = 768,
					    .refresh_mhz = 60000 };
	out->plane_count = CE_MAX_PLANES;
	for (uint32_t i = 0; i < CE_MAX_PLANES; i++) {
		out->planes[i] = (ce_plane_caps){
			.id = PLANE_BASE + i,
			.kind = i == 0 ? CE_PLANE_PRIMARY : CE_PLANE_OVERLAY,
			.outputs = 1, .format_count = 1,
			.zpos_min = (int32_t)i, .zpos_max = (int32_t)i,
			.blend_modes = 1u << CE_BLEND_OPAQUE,
		};
		out->planes[i].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	}
}

static ce_status do_check(void *ctx, const ce_frame *frame, const ce_assignment *a, size_t n)
{
	struct dss *d = ctx;
	(void)frame; (void)a; (void)n;
	d->checks++;
	return CE_OK;
}

static ce_status do_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *a, size_t n)
{
	struct dss *d = ctx;
	d->commits++;
	d->last_count = n;
	for (size_t i = 0; i < n; i++) {
		d->last[i] = a[i];
		d->last_buffers[i] = frame->layers[a[i].layer].buffer;
	}
	d->latch = true;
	d->latched = submission;
	return CE_OK;
}

static bool do_poll(void *ctx, ce_backend_event *out)
{
	struct dss *d = ctx;
	if (!d->latch) {
		return false;
	}
	d->latch = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUT;
	out->submission = d->latched;
	return true;
}

static ce_layer make_layer(uint32_t i)
{
	return (ce_layer){
		.buffer = BUF_BASE + i,
		.source = { 0, 0, 64, 64 },
		.destination = { (int32_t)(i * 8), (int32_t)(i * 8), 64, 64 },
		.z_order = (int32_t)i,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

/* Presents n layers, each with a distinct ready buffer, and checks the plan. */
static void present_n(uint32_t n)
{
	static const ce_backend_ops ops = { caps_fill, do_check, do_commit, do_poll };
	struct dss d;
	ce_layer layers[CE_MAX_LAYERS + 1];
	ce_error_info info;
	ce_event ev;
	uint64_t sub = 0;
	const ce_buffer_info bi = { CE_MODIFIER_LINEAR, 64, 64, CE_FORMAT_XRGB8888 };

	memset(&d, 0, sizeof(d));
	memset(&info, 0x5A, sizeof(info));
	ce_engine *e = ce_engine_init(storage, sizeof(storage), &ops, &d);
	CHECK_EQ(e != NULL, 1);
	if (!e) {
		return;
	}
	uint32_t total = n < CE_MAX_LAYERS ? CE_MAX_LAYERS : n;
	for (uint32_t i = 0; i < total; i++) {
		CHECK_EQ(ce_register_buffer(e, BUF_BASE + i, &bi), CE_OK);
		CHECK_EQ(ce_finish_write(e, BUF_BASE + i), CE_OK);
	}
	for (uint32_t i = 0; i < n; i++) {
		layers[i] = make_layer(i);
	}
	ce_frame frame = { n ? layers : NULL, n, OUT };

	if (n > CE_MAX_LAYERS) {
		CHECK_EQ(ce_present(e, &frame, &sub, &info), CE_ERR_TOO_MANY_LAYERS);
		CHECK_EQ(info.status, CE_ERR_TOO_MANY_LAYERS);
		/* Explicit error, and nothing changed. */
		CHECK_EQ(d.commits, 0);
		CHECK_EQ(ce_poll_event(e, &ev), 0);
		for (uint32_t i = 0; i < CE_MAX_LAYERS; i++) {
			CHECK_EQ(ce_buffer_state(e, BUF_BASE + i), CE_BUFFER_READY);
		}
		return;
	}

	CHECK_EQ(ce_present(e, &frame, &sub, &info), CE_OK);
	CHECK_EQ(info.status, CE_OK);
	CHECK_EQ(d.commits, 1);
	/* Full hardware: every layer has a plane, none is left over. */
	CHECK_EQ(d.last_count, n);
	for (uint32_t i = 0; i < n; i++) {
		CHECK_EQ(d.last[i].layer, i);
		CHECK_EQ(d.last_buffers[i], BUF_BASE + i);
		CHECK_EQ(d.last[i].plane, PLANE_BASE + d.last[i].plane_index);
		CHECK_EQ(d.last[i].zpos, d.last[i].plane_index);
		for (uint32_t j = 0; j < i; j++) {
			CHECK_EQ(d.last[i].plane != d.last[j].plane, 1);
		}
		/* This backend latches inside commit, so the engine already
		 * knows: the buffer is on screen, its event is still queued. */
		CHECK_EQ(ce_buffer_state(e, BUF_BASE + i), CE_BUFFER_SCANNING);
	}
	CHECK_EQ(ce_poll_event(e, &ev), 1);
	CHECK_EQ(ev.kind, CE_EVENT_PRESENTED);
	CHECK_EQ(ev.submission, sub);
	for (uint32_t i = 0; i < n; i++) {
		CHECK_EQ(ce_buffer_state(e, BUF_BASE + i), CE_BUFFER_SCANNING);
	}
}

static const ce_buffer_entry *advise_buffers(void)
{
	static ce_buffer_entry entries[CE_MAX_LAYERS + 1];
	for (uint32_t i = 0; i < CE_MAX_LAYERS + 1; i++) {
		entries[i] = (ce_buffer_entry){ BUF_BASE + i,
			{ CE_MODIFIER_LINEAR, 64, 64, CE_FORMAT_XRGB8888 } };
	}
	return entries;
}

/* ce_advise on n layers: the caller reads the plane of each, none composed. */
static void advise_n(uint32_t n)
{
	ce_capabilities caps;
	ce_layer layers[CE_MAX_LAYERS + 1];
	ce_advise_options o;
	ce_advice advice;
	ce_error_info info;

	memset(&caps, 0, sizeof(caps));
	caps_fill(NULL, &caps);
	memset(&o, 0, sizeof(o));
	/* Composition allowed: the plan must still not need it. */
	o.compose = (ce_compose_target){ .modifier = CE_MODIFIER_LINEAR,
					 .format = CE_FORMAT_XRGB8888,
					 .blend = CE_BLEND_OPAQUE, .enabled = 1 };
	for (uint32_t i = 0; i < n; i++) {
		layers[i] = make_layer(i);
	}
	ce_frame frame = { n ? layers : NULL, n, OUT };
	const ce_buffer_entry *b = advise_buffers();

	if (n > CE_MAX_LAYERS) {
		memset(&advice, 0xA5, sizeof(advice));
		CHECK_EQ(ce_advise(&caps, b, CE_MAX_LAYERS + 1, &frame, &o, NULL, NULL, &advice, &info),
			 CE_ERR_TOO_MANY_LAYERS);
		CHECK_EQ(advice.layer_count, 0xA5A5A5A5u);
		return;
	}
	CHECK_EQ(ce_advise(&caps, b, CE_MAX_LAYERS + 1, &frame, &o, NULL, NULL, &advice, &info),
		 CE_OK);
	CHECK_EQ(advice.layer_count, n);
	CHECK_EQ(advice.has_compose, 0);
	for (uint32_t i = 0; i < n; i++) {
		CHECK_EQ(advice.layers[i].placement, CE_PLACE_PLANE);
		CHECK_EQ(advice.layers[i].blocker, CE_BLOCKER_NONE);
		CHECK_EQ(advice.layers[i].assignment.layer, i);
		CHECK_EQ(advice.layers[i].assignment.plane,
			 PLANE_BASE + advice.layers[i].assignment.plane_index);
		for (uint32_t j = 0; j < i; j++) {
			CHECK_EQ(advice.layers[i].assignment.plane != advice.layers[j].assignment.plane, 1);
		}
	}
}

/* §6.2: one layer that fits a plane gets that plane; the caller reads it. */
static void direct_scanout(void)
{
	static const ce_backend_ops ops = { caps_fill, do_check, do_commit, do_poll };
	struct dss d;
	ce_layer layer = make_layer(0);
	ce_frame frame = { &layer, 1, OUT };
	ce_error_info info;
	uint64_t sub;
	const ce_buffer_info bi = { CE_MODIFIER_LINEAR, 64, 64, CE_FORMAT_XRGB8888 };

	memset(&d, 0, sizeof(d));
	ce_engine *e = ce_engine_init(storage, sizeof(storage), &ops, &d);
	CHECK_EQ(e != NULL, 1);
	if (!e) {
		return;
	}
	CHECK_EQ(ce_register_buffer(e, BUF_BASE, &bi), CE_OK);
	CHECK_EQ(ce_finish_write(e, BUF_BASE), CE_OK);
	CHECK_EQ(ce_present(e, &frame, &sub, &info), CE_OK);
	CHECK_EQ(d.last_count, 1);
	CHECK_EQ(d.last[0].layer, 0);
	CHECK_EQ(d.last[0].plane >= PLANE_BASE && d.last[0].plane < PLANE_BASE + CE_MAX_PLANES, 1);
	/* Programmed as is: no scaling, no clipping. */
	CHECK_EQ(d.last[0].source.width, 64);
	CHECK_EQ(d.last[0].destination.width, 64);
	CHECK_EQ(d.last[0].destination.x, 0);

	ce_capabilities caps;
	ce_advise_options o;
	ce_advice advice;
	memset(&caps, 0, sizeof(caps));
	caps_fill(NULL, &caps);
	memset(&o, 0, sizeof(o));
	const ce_buffer_entry *b = advise_buffers();
	CHECK_EQ(ce_advise(&caps, b, 1, &frame, &o, NULL, NULL, &advice, &info), CE_OK);
	CHECK_EQ(advice.layers[0].placement, CE_PLACE_PLANE);
	/* The same plane, whichever call asks. */
	CHECK_EQ(advice.layers[0].assignment.plane, d.last[0].plane);
	CHECK_EQ(advice.layers[0].assignment.plane_index, d.last[0].plane_index);
	CHECK_EQ(advice.has_compose, 0);
}

int main(int argc, char **argv)
{
	CHECK_EQ(CE_ABI_CHECK(), 1);
	CHECK_EQ(CE_ABI_CHECK_ADVISE(), 1);
	if (argc != 3) {
		return 2;
	}
	uint32_t n = (uint32_t)atoi(argv[2]);
	if (!strcmp(argv[1], "present")) {
		present_n(n);
	} else if (!strcmp(argv[1], "advise")) {
		advise_n(n);
	} else if (!strcmp(argv[1], "direct")) {
		direct_scanout();
	} else {
		return 2;
	}
	if (failures) {
		fprintf(stderr, "%d check(s) failed\n", failures);
		return 1;
	}
	return 0;
}
"#;

/// The JSON strings of a list that starts right after its `[`.
fn json_strings(list: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut chars = list.chars();
    while let Some(c) = chars.next() {
        match c {
            ']' => break,
            '"' => {
                let mut string = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => string.push('\n'),
                            Some('t') => string.push('\t'),
                            Some('r') => string.push('\r'),
                            Some('u') => {
                                let hex: String = chars.by_ref().take(4).collect();
                                let code = u32::from_str_radix(&hex, 16).unwrap();
                                string.push(char::from_u32(code).unwrap());
                            }
                            Some(other) => string.push(other),
                            None => break,
                        },
                        _ => string.push(c),
                    }
                }
                strings.push(string);
            }
            _ => {}
        }
    }
    strings
}

/// Builds the static library and returns its path, as Cargo reports it.
fn build_static_library(manifest: &Path) -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--lib", "-p", "composition-ffi-staticlib"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(manifest);
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let output = build.output().expect("cannot run cargo");
    assert!(
        output.status.success(),
        "cargo build of the static library failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let messages = String::from_utf8_lossy(&output.stdout);
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter_map(|line| line.split_once("\"filenames\":[").map(|(_, rest)| rest))
        .flat_map(json_strings)
        .map(PathBuf::from)
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "libcomposition_engine.a")
        });
    let library =
        library.unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(library.exists(), "static library not found");
    library
}

/// Compiles the embedded C program once per test binary.
fn program() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let library = build_static_library(&manifest);
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let source = dir.join("sow6_c_plan.c");
        std::fs::write(&source, C_SOURCE).unwrap();
        let program = dir.join("sow6_c_plan");
        let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
        let output = Command::new(&compiler)
            .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"])
            .arg("-I")
            .arg(manifest.join("../composition-ffi/include"))
            .arg(&source)
            .arg(&library)
            .args(["-lpthread", "-ldl", "-lm"])
            .arg("-o")
            .arg(&program)
            .output()
            .unwrap_or_else(|e| panic!("cannot run the C compiler `{compiler}`: {e}"));
        assert!(
            output.status.success(),
            "C compilation failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        program
    })
}

fn run(mode: &str, layers: u32) {
    let run = Command::new(program())
        .args([mode, &layers.to_string()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "C program `{mode} {layers}` failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// `CE_MAX_LAYERS` of the header.
const MAX_LAYERS: u32 = 16;

#[test]
fn sow6_c_plan_zero_layers_accepted() {
    run("present", 0);
    run("advise", 0);
}

#[test]
fn sow6_c_plan_one_layer_accepted() {
    run("present", 1);
    run("advise", 1);
}

#[test]
fn sow6_c_plan_max_layers_accepted() {
    run("present", MAX_LAYERS);
    run("advise", MAX_LAYERS);
}

#[test]
fn sow6_c_plan_one_over_max_is_an_explicit_error() {
    run("present", MAX_LAYERS + 1);
    run("advise", MAX_LAYERS + 1);
}

#[test]
fn sow6_c_plan_fitting_layer_is_direct_scanout_with_a_readable_plane() {
    run("direct", 0);
}

#[test]
fn sow6_c_plan_all_layers_fit_means_full_hardware_plan() {
    run("present", 2);
    run("present", MAX_LAYERS);
    run("advise", 2);
    run("advise", MAX_LAYERS);
}
