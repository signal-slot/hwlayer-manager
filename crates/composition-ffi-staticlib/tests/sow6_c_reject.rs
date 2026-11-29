//! SoW §6.6 (explicit unmet-constraint report) and §6.7 (never a silently
//! weakened policy) as a C caller sees them through the static library.
//!
//! What the C API at this tip exposes, found by reading
//! `crates/composition-ffi/include/composition_engine.h`:
//!
//! * §6.6: `ce_present` and `ce_advise` return a negative `ce_status`
//!   (`CE_ERR_NO_PLANE`, `CE_ERR_TOO_MANY_LAYERS`, `CE_ERR_UNKNOWN_OUTPUT`,
//!   `CE_ERR_BACKEND_REJECTED`, `CE_ERR_NO_COMPOSE_PLANE`, ...) and fill a
//!   `ce_error_info` with the layer index and the `CE_REJECT_*` bit set.
//!   `ce_explain_layer` gives per-plane reasons without a search.
//! * §6.7: the C API has NO priority or protected flag. `ce_layer` carries
//!   only buffer, rectangles, `z_order`, alpha, blend and transform, and
//!   `ce_advise_options` has no policy field. Priority can only be
//!   expressed as stacking order. These tests therefore check the nearest
//!   observable property: `ce_present` is all-or-nothing (a frame that
//!   cannot be fully mapped is rejected, no layer is dropped, nothing
//!   reaches the backend, buffer states are unchanged) and an accepted
//!   frame keeps the `z_order` ordering in the programmed `zpos`.
//!   `ce_advise` may move a layer to composition, but only when the caller
//!   allows it (`compose.enabled`) and it says so per layer.
//!
//! Found: `max_source_width` / `max_source_height` take effect only when both
//! are nonzero (composition-ffi/src/lib.rs); a half-set limit is silently
//! ignored although the header says "0: unlimited" per field.
//!
//! The C program is embedded below and compiled with the system C compiler
//! against the header and the static library, like the other C tests.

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
#define CHECK(cond) CHECK_EQ(!!(cond), 1)

enum { OUT = 7, PRIMARY = 31, OVERLAY = 41, MAX_OVERLAY_SOURCE = 64 };

struct backend {
	int checks, commits, reject;
	ce_assignment last[CE_MAX_LAYERS];
	size_t last_count;
};

/* 640x480; primary XRGB8888 (no scaling, opaque); overlay ARGB8888 (no
 * scaling, premultiplied, sources up to 64 wide, zpos 1). */
static void fill_caps(ce_capabilities *out)
{
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 2;
	out->planes[0] = (ce_plane_caps){
		.id = PRIMARY, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .zpos_min = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->planes[1] = (ce_plane_caps){
		.id = OVERLAY, .kind = CE_PLANE_OVERLAY, .outputs = 1,
		.format_count = 1, .zpos_min = 1,
		/* The limit applies only if both width and height are nonzero. */
		.max_source_width = MAX_OVERLAY_SOURCE, .max_source_height = MAX_OVERLAY_SOURCE,
		.blend_modes = (1u << CE_BLEND_PREMULTIPLIED) | (1u << CE_BLEND_OPAQUE),
	};
	out->planes[1].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
	out->replace_pending = 1;
}

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	fill_caps(out);
}

static ce_status be_check(void *ctx, const ce_frame *f, const ce_assignment *a, size_t n)
{
	struct backend *b = ctx;
	(void)f;
	(void)a;
	(void)n;
	b->checks++;
	return b->reject ? CE_ERR_BACKEND_REJECTED : CE_OK;
}

static ce_status be_commit(void *ctx, uint64_t s, const ce_frame *f, const ce_assignment *a,
			   size_t n)
{
	struct backend *b = ctx;
	(void)s;
	(void)f;
	b->commits++;
	memcpy(b->last, a, n * sizeof(*a));
	b->last_count = n;
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	(void)ctx;
	(void)out;
	return false;
}

static const ce_backend_ops ops = { be_capabilities, be_check, be_commit, be_poll_event };

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static struct backend be;
static ce_engine *engine;

enum { B_PRIMARY = 1, B_OVERLAY = 2, B_OVERLAY2 = 3, B_NV12 = 4, B_BIG_ARGB = 5 };

static ce_layer layer(uint32_t buffer, uint32_t w, uint32_t h, int32_t z, uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer, .source = { 0, 0, w, h }, .destination = { 0, 0, w, h },
		.z_order = z, .alpha = CE_ALPHA_OPAQUE, .blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static void setup(void)
{
	static const struct { uint32_t id, w, h, format; } bufs[] = {
		{ B_PRIMARY, 640, 480, CE_FORMAT_XRGB8888 },
		{ B_OVERLAY, 32, 32, CE_FORMAT_ARGB8888 },
		{ B_OVERLAY2, 32, 32, CE_FORMAT_ARGB8888 },
		{ B_NV12, 640, 480, CE_FORMAT_NV12 },
		{ B_BIG_ARGB, 100, 100, CE_FORMAT_ARGB8888 },
	};
	memset(&be, 0, sizeof(be));
	CHECK(CE_ABI_CHECK());
	engine = ce_engine_init(storage, sizeof(storage), &ops, &be);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		exit(1);
	}
	for (size_t i = 0; i < sizeof(bufs) / sizeof(bufs[0]); i++) {
		ce_buffer_info info = { CE_MODIFIER_LINEAR, bufs[i].w, bufs[i].h, bufs[i].format };
		CHECK_EQ(ce_register_buffer(engine, bufs[i].id, &info), CE_OK);
		CHECK_EQ(ce_finish_write(engine, bufs[i].id), CE_OK);
	}
}

static ce_status present(const ce_layer *layers, size_t n, uint32_t output, ce_error_info *info)
{
	ce_frame frame = { layers, n, output };
	uint64_t submission = 0;
	memset(info, 0xA5, sizeof(*info));
	return ce_present(engine, &frame, &submission, info);
}

static void expect_nothing_happened(void)
{
	ce_event ev;
	CHECK_EQ(be.commits, 0);
	for (uint32_t b = B_PRIMARY; b <= B_BIG_ARGB; b++) {
		CHECK_EQ(ce_buffer_state(engine, b), CE_BUFFER_READY);
	}
	CHECK_EQ(ce_poll_event(engine, &ev), 0);
}

static void unsupported_format(void)
{
	ce_error_info info;
	ce_layer l[2] = { layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE),
			  layer(B_NV12, 640, 480, 1, CE_BLEND_OPAQUE) };
	CHECK_EQ(present(l, 2, OUT, &info), CE_ERR_NO_PLANE);
	CHECK_EQ(info.status, CE_ERR_NO_PLANE);
	CHECK_EQ(info.layer, 1);
	CHECK(info.reasons & CE_REJECT_FORMAT);
	expect_nothing_happened();
}

static void no_scaling(void)
{
	ce_error_info info;
	ce_layer l = layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE);
	l.source = (ce_rect){ 0, 0, 320, 240 };
	CHECK_EQ(present(&l, 1, OUT, &info), CE_ERR_NO_PLANE);
	CHECK_EQ(info.layer, 0);
	CHECK(info.reasons & CE_REJECT_SCALING);
	expect_nothing_happened();
}

static void source_too_large(void)
{
	ce_error_info info;
	ce_layer l = layer(B_BIG_ARGB, 100, 100, 1, CE_BLEND_PREMULTIPLIED);
	CHECK_EQ(present(&l, 1, OUT, &info), CE_ERR_NO_PLANE);
	CHECK_EQ(info.layer, 0);
	CHECK(info.reasons & CE_REJECT_SOURCE_SIZE);
	expect_nothing_happened();
}

static void too_many_layers(void)
{
	ce_error_info info;
	ce_layer l[CE_MAX_LAYERS + 1];
	for (int i = 0; i < CE_MAX_LAYERS + 1; i++) {
		l[i] = layer(B_OVERLAY, 32, 32, i, CE_BLEND_PREMULTIPLIED);
	}
	CHECK_EQ(present(l, CE_MAX_LAYERS + 1, OUT, &info), CE_ERR_TOO_MANY_LAYERS);
	CHECK_EQ(info.status, CE_ERR_TOO_MANY_LAYERS);
	expect_nothing_happened();
}

/* Three layers, two planes, in-range count: no legal assignment. */
static void more_layers_than_planes(void)
{
	ce_error_info info;
	ce_layer l[3] = { layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE),
			  layer(B_OVERLAY, 32, 32, 1, CE_BLEND_PREMULTIPLIED),
			  layer(B_OVERLAY2, 32, 32, 2, CE_BLEND_PREMULTIPLIED) };
	ce_status st = present(l, 3, OUT, &info);
	CHECK(st < 0);
	CHECK_EQ(info.status, st);
	CHECK_EQ(st, CE_ERR_NO_PLANE);
	CHECK(info.layer < 3);
	CHECK(info.reasons != 0);
	expect_nothing_happened();
}

static void unknown_output(void)
{
	ce_error_info info;
	ce_layer l = layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE);
	CHECK_EQ(present(&l, 1, 99, &info), CE_ERR_UNKNOWN_OUTPUT);
	expect_nothing_happened();
}

static void backend_rejects(void)
{
	ce_error_info info;
	ce_layer l = layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE);
	ce_status st;
	be.reject = 1;
	st = present(&l, 1, OUT, &info);
	CHECK(st < 0);
	CHECK_EQ(info.status, st);
	CHECK(be.checks > 0);
	expect_nothing_happened();
}

/*
 * §6.7 as far as the C API goes: no priority flag exists, so the property
 * is all-or-nothing and z_order is kept. A frame whose top layer cannot be
 * placed is rejected whole (the bottom layer is not shown alone); a legal
 * frame keeps z_order as zpos.
 */
static void reject_not_weaken(void)
{
	ce_error_info info;
	ce_layer bad[2] = { layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE),
			    layer(B_BIG_ARGB, 100, 100, 1, CE_BLEND_PREMULTIPLIED) };
	ce_layer good[2] = { layer(B_OVERLAY, 32, 32, 5, CE_BLEND_PREMULTIPLIED),
			     layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE) };
	int32_t zpos[2] = { -1000, -1000 };
	uint32_t plane[2] = { 0, 0 };

	CHECK(present(bad, 2, OUT, &info) < 0);
	CHECK_EQ(info.layer, 1);
	expect_nothing_happened();

	CHECK_EQ(present(good, 2, OUT, &info), CE_OK);
	CHECK_EQ(be.commits, 1);
	CHECK_EQ(be.last_count, 2);
	for (size_t i = 0; i < be.last_count; i++) {
		CHECK(be.last[i].layer < 2);
		zpos[be.last[i].layer] = be.last[i].zpos;
		plane[be.last[i].layer] = be.last[i].plane;
	}
	/* Layer 0 has the larger z_order and so the larger zpos. */
	CHECK(zpos[0] > zpos[1]);
	CHECK_EQ(plane[0], OVERLAY);
	CHECK_EQ(plane[1], PRIMARY);
	CHECK_EQ(ce_buffer_state(engine, B_OVERLAY), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_buffer_state(engine, B_PRIMARY), CE_BUFFER_SUBMITTED);
}

static const ce_buffer_entry entries[] = {
	{ B_PRIMARY, { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 } },
	{ B_OVERLAY, { CE_MODIFIER_LINEAR, 32, 32, CE_FORMAT_ARGB8888 } },
	{ B_NV12, { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_NV12 } },
	{ B_BIG_ARGB, { CE_MODIFIER_LINEAR, 100, 100, CE_FORMAT_ARGB8888 } },
};

static ce_advise_options advise_options(uint8_t compose)
{
	ce_advise_options o;
	memset(&o, 0, sizeof(o));
	o.compose = (ce_compose_target){ .modifier = CE_MODIFIER_LINEAR,
					 .format = CE_FORMAT_XRGB8888,
					 .blend = CE_BLEND_OPAQUE,
					 .enabled = compose };
	return o;
}

/* Composition not allowed: the layer that fits no plane is reported with
 * its blocker and reasons, not silently dropped or composed away. */
static void advise_reports_blocker(void)
{
	ce_capabilities caps;
	ce_layer l[2] = { layer(B_PRIMARY, 640, 480, 0, CE_BLEND_OPAQUE),
			  layer(B_NV12, 640, 480, 1, CE_BLEND_OPAQUE) };
	ce_frame frame = { l, 2, OUT };
	ce_advise_options o = advise_options(0);
	ce_advice advice;
	ce_error_info info;
	uint32_t reasons[CE_MAX_PLANES];

	memset(&caps, 0, sizeof(caps));
	fill_caps(&caps);
	CHECK_EQ(ce_advise(&caps, entries, 4, &frame, &o, NULL, NULL, &advice, &info), CE_OK);
	CHECK_EQ(advice.layer_count, 2);
	CHECK_EQ(advice.has_compose, 0);
	CHECK_EQ(advice.layers[1].placement, CE_PLACE_COMPOSE);
	CHECK_EQ(advice.layers[1].blocker, CE_BLOCKER_STATIC);
	CHECK(advice.layers[1].reasons & CE_REJECT_FORMAT);

	memset(reasons, 0xFF, sizeof(reasons));
	CHECK_EQ(ce_explain_layer(&caps, OUT, &l[1], &entries[2].info, reasons, &info), CE_OK);
	CHECK(reasons[0] & CE_REJECT_FORMAT);
	CHECK(reasons[1] & CE_REJECT_FORMAT);
	CHECK_EQ(reasons[2], 0);
}

/* Composition allowed but its target fits no plane: explicit error. */
static void advise_no_compose_plane(void)
{
	ce_capabilities caps;
	ce_layer l = layer(B_NV12, 640, 480, 0, CE_BLEND_OPAQUE);
	ce_frame frame = { &l, 1, OUT };
	ce_advise_options o = advise_options(1);
	ce_advice advice;
	ce_error_info info;

	memset(&caps, 0, sizeof(caps));
	fill_caps(&caps);
	o.compose.format = CE_FORMAT_NV12;
	memset(&advice, 0xA5, sizeof(advice));
	memset(&info, 0xA5, sizeof(info));
	CHECK_EQ(ce_advise(&caps, entries, 4, &frame, &o, NULL, NULL, &advice, &info),
		 CE_ERR_NO_COMPOSE_PLANE);
	CHECK_EQ(info.status, CE_ERR_NO_COMPOSE_PLANE);
	CHECK(info.reasons & CE_REJECT_FORMAT);
	CHECK_EQ(advice.layer_count, 0xA5A5A5A5u);
}

int main(int argc, char **argv)
{
	static const struct { const char *name; void (*fn)(void); } cases[] = {
		{ "unsupported_format", unsupported_format },
		{ "no_scaling", no_scaling },
		{ "source_too_large", source_too_large },
		{ "too_many_layers", too_many_layers },
		{ "more_layers_than_planes", more_layers_than_planes },
		{ "unknown_output", unknown_output },
		{ "backend_rejects", backend_rejects },
		{ "reject_not_weaken", reject_not_weaken },
		{ "advise_reports_blocker", advise_reports_blocker },
		{ "advise_no_compose_plane", advise_no_compose_plane },
	};
	if (argc != 2) {
		fprintf(stderr, "usage: %s case\n", argv[0]);
		return 2;
	}
	for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
		if (strcmp(cases[i].name, argv[1]) == 0) {
			setup();
			cases[i].fn();
			if (failures) {
				fprintf(stderr, "%d check(s) failed\n", failures);
				return 1;
			}
			puts("ok");
			return 0;
		}
	}
	fprintf(stderr, "unknown case %s\n", argv[1]);
	return 2;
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

/// Builds the static library with a nested cargo, in the same profile, and
/// returns the path Cargo reports.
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
        let source = dir.join("sow6_c_reject.c");
        std::fs::write(&source, C_SOURCE).unwrap();
        let program = dir.join("sow6_c_reject");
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

fn run_case(case: &str) {
    let run = Command::new(program()).arg(case).output().unwrap();
    assert!(
        run.status.success(),
        "C case {case} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn sow6_c_unsupported_format_names_layer_and_format_reason() {
    run_case("unsupported_format");
}

#[test]
fn sow6_c_unscalable_layer_reports_scaling() {
    run_case("no_scaling");
}

#[test]
fn sow6_c_source_too_large_reports_source_size() {
    run_case("source_too_large");
}

#[test]
fn sow6_c_too_many_layers_is_an_error() {
    run_case("too_many_layers");
}

#[test]
fn sow6_c_more_layers_than_planes_is_rejected_with_reasons() {
    run_case("more_layers_than_planes");
}

#[test]
fn sow6_c_unknown_output_is_an_error() {
    run_case("unknown_output");
}

#[test]
fn sow6_c_backend_rejection_is_an_error_and_commits_nothing() {
    run_case("backend_rejects");
}

#[test]
fn sow6_c_frame_is_rejected_whole_and_z_order_is_kept() {
    run_case("reject_not_weaken");
}

#[test]
fn sow6_c_advise_reports_blocker_and_reasons() {
    run_case("advise_reports_blocker");
}

#[test]
fn sow6_c_advise_reports_no_compose_plane() {
    run_case("advise_no_compose_plane");
}
