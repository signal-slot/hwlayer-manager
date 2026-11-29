//! SoW §6 item 7 through the C ABI: a protected or priority layer is kept,
//! or the frame is rejected; the policy is never silently weakened.
//!
//! Like the other tests of this crate, the scenarios are a C program (its
//! source is embedded below, so this stays one file) compiled with `cc`
//! against `composition_engine.h` and the static library, then run once per
//! scenario. Host test: it claims nothing about hardware.
//!
//! ABI gap: `ce_layer` has no field that marks a layer protected, mandatory
//! or high priority. The only ordering input is `z_order`, which says where
//! a layer sits, not that it must survive (docs/priority-vs-ownership.md).
//! So these tests pin the behaviour as found, which is all-or-nothing: every
//! layer of a frame gets a plane, or `ce_present` fails and nothing reaches
//! the backend. Which layer a failing frame reports is decided by search
//! order, not by priority, and the ABI cannot ask for "keep this one, drop
//! that one", so the "keep the high layer, drop the low one" outcome cannot
//! be requested or observed.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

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
        })
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "static library not found at {}",
        library.display()
    );
    library
}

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
			fprintf(stderr, "line %d: %s is %lld, expected %lld\n", __LINE__, #actual, a_, \
				e_); \
			failures++; \
		} \
	} while (0)

enum { OUT = 7, PRIMARY = 31, OVERLAY = 41, MAXC = 4 };

/* 640x480 output; an XRGB primary (zpos 0), then an ARGB overlay (zpos 1). */
static int planes;

struct backend {
	int commits;
	size_t count;
	ce_assignment last[MAXC];
};

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = (uint32_t)planes;
	out->planes[0] = (ce_plane_caps){
		.id = PRIMARY, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .zpos_min = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	if (planes > 1) {
		out->planes[1] = (ce_plane_caps){
			.id = OVERLAY, .kind = CE_PLANE_OVERLAY, .outputs = 1,
			.format_count = 1, .zpos_min = 1,
			.blend_modes = (1u << CE_BLEND_PREMULTIPLIED) | (1u << CE_BLEND_OPAQUE),
		};
		out->planes[1].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
	}
	out->replace_pending = 1;
}

static ce_status be_check(void *ctx, const ce_frame *f, const ce_assignment *a, size_t n)
{
	(void)ctx; (void)f; (void)a; (void)n;
	return CE_OK;
}

static ce_status be_commit(void *ctx, uint64_t s, const ce_frame *f, const ce_assignment *a,
			   size_t n)
{
	struct backend *b = ctx;
	(void)s; (void)f;
	b->commits++;
	b->count = n;
	memcpy(b->last, a, n * sizeof(*a));
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	(void)ctx; (void)out;
	return false;
}

static const ce_backend_ops ops = {
	.capabilities = be_capabilities, .check = be_check,
	.commit = be_commit, .poll_event = be_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

static ce_layer layer(uint32_t buffer, uint32_t w, uint32_t h, int32_t z, uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer, .source = { 0, 0, w, h }, .destination = { 0, 0, w, h },
		.z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

/* Buffer 1: background. Buffers 2 and 3: small ARGB layers. */
static ce_layer low(void) { return layer(1, 640, 480, 0, CE_BLEND_OPAQUE); }
static ce_layer high(void) { return layer(2, 100, 100, 9, CE_BLEND_PREMULTIPLIED); }
static ce_layer third(void) { return layer(3, 100, 100, 5, CE_BLEND_PREMULTIPLIED); }

static ce_engine *start(struct backend *be, int plane_count, int buffer_count)
{
	const ce_buffer_info bg = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };
	const ce_buffer_info small = { CE_MODIFIER_LINEAR, 100, 100, CE_FORMAT_ARGB8888 };
	memset(be, 0, sizeof(*be));
	planes = plane_count;
	ce_engine *e = ce_engine_init(storage, sizeof(storage), &ops, be);
	if (e == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		exit(1);
	}
	for (uint32_t id = 1; id <= (uint32_t)buffer_count; id++) {
		CHECK_EQ(ce_register_buffer(e, id, id == 1 ? &bg : &small), CE_OK);
		CHECK_EQ(ce_finish_write(e, id), CE_OK);
	}
	return e;
}

static ce_status present(ce_engine *e, const ce_layer *layers, size_t n, ce_error_info *info)
{
	ce_frame frame = { .layers = layers, .layer_count = n, .output = OUT };
	uint64_t submission = 0;
	memset(info, 0, sizeof(*info));
	return ce_present(e, &frame, &submission, info);
}

/* A rejected frame leaves the buffers READY, queues no event, commits nothing. */
static void check_untouched(ce_engine *e, struct backend *be, int buffers)
{
	ce_event ev;
	CHECK_EQ(be->commits, 0);
	for (uint32_t id = 1; id <= (uint32_t)buffers; id++)
		CHECK_EQ(ce_buffer_state(e, id), CE_BUFFER_READY);
	CHECK_EQ(ce_poll_event(e, &ev), 0);
}

int main(int argc, char **argv)
{
	struct backend be;
	ce_error_info info;
	const char *scenario = argc > 1 ? argv[1] : "";

	if (!CE_ABI_CHECK()) {
		fprintf(stderr, "ABI mismatch\n");
		return 1;
	}
	if (strcmp(scenario, "fits") == 0) {
		ce_layer l[2] = { low(), high() };
		ce_engine *e = start(&be, 2, 2);
		int seen[2] = { 0, 0 };
		int32_t zpos[2] = { 0, 0 };
		CHECK_EQ(present(e, l, 2, &info), CE_OK);
		CHECK_EQ(be.commits, 1);
		CHECK_EQ(be.count, 2);
		/* Every layer got an assignment, and the higher z has the higher zpos. */
		for (size_t i = 0; i < be.count; i++) {
			CHECK_EQ(be.last[i].layer < 2, 1);
			if (be.last[i].layer < 2) {
				seen[be.last[i].layer]++;
				zpos[be.last[i].layer] = be.last[i].zpos;
			}
		}
		CHECK_EQ(seen[0], 1);
		CHECK_EQ(seen[1], 1);
		CHECK_EQ(zpos[1] > zpos[0], 1);
		CHECK_EQ(ce_buffer_state(e, 1), CE_BUFFER_SUBMITTED);
		CHECK_EQ(ce_buffer_state(e, 2), CE_BUFFER_SUBMITTED);
	} else if (strcmp(scenario, "high_last_no_plane") == 0) {
		ce_layer l[2] = { low(), high() };
		ce_engine *e = start(&be, 1, 2);
		CHECK_EQ(present(e, l, 2, &info), CE_ERR_NO_PLANE);
		CHECK_EQ(info.status, CE_ERR_NO_PLANE);
		CHECK_EQ(info.reasons != 0, 1);
		check_untouched(e, &be, 2);
	} else if (strcmp(scenario, "high_first_no_plane") == 0) {
		/* The same layers in the other frame order: still rejected whole. */
		ce_layer l[2] = { high(), low() };
		ce_engine *e = start(&be, 1, 2);
		CHECK_EQ(present(e, l, 2, &info), CE_ERR_NO_PLANE);
		check_untouched(e, &be, 2);
	} else if (strcmp(scenario, "three_on_two") == 0) {
		ce_layer l[3] = { low(), third(), high() };
		ce_engine *e = start(&be, 2, 3);
		CHECK_EQ(present(e, l, 3, &info), CE_ERR_NO_PLANE);
		check_untouched(e, &be, 3);
	} else if (strcmp(scenario, "reject_then_explicit_subset") == 0) {
		ce_layer both[2] = { low(), high() };
		ce_layer only_low[1] = { low() };
		ce_engine *e = start(&be, 1, 2);
		CHECK_EQ(present(e, both, 2, &info), CE_ERR_NO_PLANE);
		check_untouched(e, &be, 2);
		/* Only the caller's own, explicit smaller frame is committed, and it
		 * holds exactly the layers the caller named. */
		CHECK_EQ(present(e, only_low, 1, &info), CE_OK);
		CHECK_EQ(be.commits, 1);
		CHECK_EQ(be.count, 1);
		CHECK_EQ(be.last[0].layer, 0);
		CHECK_EQ(ce_buffer_state(e, 1), CE_BUFFER_SUBMITTED);
		CHECK_EQ(ce_buffer_state(e, 2), CE_BUFFER_READY);
	} else {
		fprintf(stderr, "unknown scenario %s\n", scenario);
		return 2;
	}
	if (failures)
		return 1;
	puts("ok");
	return 0;
}
"#;

/// Compiles the C program once and returns its path.
fn program() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let library = build_static_library(&manifest);
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let source = dir.join("composition_ffi_sow6_c_noweaken.c");
        std::fs::write(&source, C_SOURCE).unwrap();
        let program = dir.join("composition_ffi_sow6_c_noweaken");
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

fn run(scenario: &str) {
    let run = Command::new(program()).arg(scenario).output().unwrap();
    assert!(
        run.status.success(),
        "scenario {scenario} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn a_frame_that_fits_keeps_every_layer() {
    run("fits");
}

#[test]
fn high_layer_without_a_plane_rejects_the_frame() {
    run("high_last_no_plane");
}

#[test]
fn frame_order_does_not_pick_a_surviving_layer() {
    run("high_first_no_plane");
}

#[test]
fn too_many_layers_reject_instead_of_dropping_one() {
    run("three_on_two");
}

#[test]
fn rejected_frame_leaves_buffers_and_only_explicit_subset_commits() {
    run("reject_then_explicit_subset");
}
