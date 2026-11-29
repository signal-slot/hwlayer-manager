//! SoW §7 bullet 2 through the C ABI of the static library: a buffer that is
//! pending or on screen is not handed back to the producer for reuse until
//! the backend reports it safe. Rust-side counterpart: `sow7_2_*` in
//! `crates/composition-fake/tests/sow7_buffer_reuse.rs`.
//!
//! The driver is a small C program, embedded below, compiled against the
//! header of `composition-ffi` and linked with `libcomposition_engine.a`,
//! like the other tests of this directory. It is the C caller, so this file
//! contains no `unsafe` and needs no SAFETY comment. Each case is one test
//! and one argument of the C `main`. Host test: nothing here is observed on
//! hardware.

use std::path::{Path, PathBuf};
use std::process::Command;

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

/// The C caller. A scripted backend latches only when the case says so.
const C_SOURCE: &str = r##"
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

static int failures;

#define CHECK_EQ(actual, expected) \
	do { \
		long long a_ = (long long)(actual), e_ = (long long)(expected); \
		if (a_ != e_) { \
			fprintf(stderr, "line %d: %s is %lld, expected %lld\n", __LINE__, \
				#actual, a_, e_); \
			failures++; \
		} \
	} while (0)

enum { OUT = 7, PLANE = 31, A = 1, B = 2 };

struct backend {
	int replace_pending;
	int commits;
	uint64_t last_submission;
	int latch_ready; /* the next poll_event reports last_submission latched */
};

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	struct backend *b = ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 1;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .zpos_min = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->replace_pending = (uint8_t)b->replace_pending;
}

static ce_status be_check(void *ctx, const ce_frame *f, const ce_assignment *a, size_t n)
{
	(void)ctx; (void)f; (void)a; (void)n;
	return CE_OK;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *f,
			   const ce_assignment *a, size_t n)
{
	struct backend *b = ctx;
	(void)f; (void)a; (void)n;
	b->commits++;
	b->last_submission = submission;
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	struct backend *b = ctx;
	if (!b->latch_ready) {
		return false;
	}
	b->latch_ready = 0;
	*out = (ce_backend_event){ .submission = b->last_submission, .output = OUT,
				   .kind = CE_BACKEND_LATCHED };
	return true;
}

static const ce_backend_ops ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

static struct backend be;
static ce_engine *engine;

/* Events taken by the last drain(), in order. */
static ce_event events[16];
static int event_count;

static void drain(void)
{
	event_count = 0;
	while (event_count < 16) {
		int32_t r = ce_poll_event(engine, &events[event_count]);
		CHECK_EQ(r >= 0, 1);
		if (r != 1) {
			break;
		}
		event_count++;
	}
}

/* Position of the first event of this kind (and buffer, for RELEASED), or -1. */
static int index_of(uint8_t kind, uint32_t buffer)
{
	for (int i = 0; i < event_count; i++) {
		if (events[i].kind == kind && (kind != CE_EVENT_RELEASED || events[i].buffer == buffer)) {
			return i;
		}
	}
	return -1;
}

static int count_kind(uint8_t kind, uint32_t buffer)
{
	int n = 0;
	for (int i = 0; i < event_count; i++) {
		if (events[i].kind == kind && (kind != CE_EVENT_RELEASED || events[i].buffer == buffer)) {
			n++;
		}
	}
	return n;
}

static ce_status present(uint32_t buffer, uint64_t *submission)
{
	ce_layer layer = {
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
	};
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };
	ce_error_info info;
	memset(&info, 0, sizeof(info));
	return ce_present(engine, &frame, submission, &info);
}

/* The vsync: the backend reports the last commit latched; poll the events. */
static void latch(void)
{
	be.latch_ready = 1;
	drain();
}

static int setup(int replace_pending)
{
	const ce_buffer_info info = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };
	memset(&be, 0, sizeof(be));
	be.replace_pending = replace_pending;
	if (!CE_ABI_CHECK()) {
		fprintf(stderr, "ABI mismatch\n");
		return 0;
	}
	engine = ce_engine_init(storage, sizeof(storage), &ops, &be);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		return 0;
	}
	CHECK_EQ(ce_register_buffer(engine, A, &info), CE_OK);
	CHECK_EQ(ce_register_buffer(engine, B, &info), CE_OK);
	CHECK_EQ(ce_finish_write(engine, A), CE_OK);
	CHECK_EQ(ce_finish_write(engine, B), CE_OK);
	return 1;
}

/* Pending, then on screen: no release, no reuse by the producer. */
static void not_released_before_latch(void)
{
	uint64_t sub = 0;
	if (!setup(0)) { failures++; return; }
	CHECK_EQ(present(A, &sub), CE_OK);
	drain();
	CHECK_EQ(event_count, 0);
	CHECK_EQ(ce_buffer_state(engine, A), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_begin_write(engine, A), CE_ERR_BUFFER_IN_USE);
	CHECK_EQ(ce_unregister_buffer(engine, A), CE_ERR_BUFFER_IN_USE);

	latch();
	CHECK_EQ(count_kind(CE_EVENT_PRESENTED, 0), 1);
	CHECK_EQ(count_kind(CE_EVENT_RELEASED, A), 0);
	CHECK_EQ(ce_buffer_state(engine, A), CE_BUFFER_SCANNING);
	CHECK_EQ(ce_begin_write(engine, A), CE_ERR_BUFFER_IN_USE);
	CHECK_EQ(ce_unregister_buffer(engine, A), CE_ERR_BUFFER_IN_USE);
	drain();
	CHECK_EQ(event_count, 0);
}

/* Released only once the next frame has latched, after its PRESENTED. */
static void released_after_next_latch(void)
{
	uint64_t sa = 0, sb = 0;
	if (!setup(0)) { failures++; return; }
	CHECK_EQ(present(A, &sa), CE_OK);
	latch();
	CHECK_EQ(present(B, &sb), CE_OK);
	drain();
	CHECK_EQ(count_kind(CE_EVENT_RELEASED, A), 0);
	CHECK_EQ(ce_buffer_state(engine, A), CE_BUFFER_SCANNING);
	CHECK_EQ(ce_begin_write(engine, A), CE_ERR_BUFFER_IN_USE);

	latch();
	CHECK_EQ(count_kind(CE_EVENT_PRESENTED, 0), 1);
	CHECK_EQ(count_kind(CE_EVENT_RELEASED, A), 1);
	CHECK_EQ(count_kind(CE_EVENT_RELEASED, B), 0);
	CHECK_EQ(index_of(CE_EVENT_PRESENTED, 0) < index_of(CE_EVENT_RELEASED, A), 1);
	CHECK_EQ(ce_buffer_state(engine, A), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, B), CE_BUFFER_SCANNING);
	/* Only now may the producer take A back; B is still on screen. */
	CHECK_EQ(ce_begin_write(engine, A), CE_OK);
	CHECK_EQ(ce_buffer_state(engine, A), CE_BUFFER_WRITABLE);
	CHECK_EQ(ce_begin_write(engine, B), CE_ERR_BUFFER_IN_USE);
}

/* Without replace-pending a second present is refused and changes nothing. */
static void busy_while_pending(void)
{
	uint64_t sa = 0, sb = 0;
	if (!setup(0)) { failures++; return; }
	CHECK_EQ(present(A, &sa), CE_OK);
	CHECK_EQ(present(B, &sb), CE_ERR_BUSY);
	CHECK_EQ(be.commits, 1);
	CHECK_EQ(be.last_submission, sa);
	CHECK_EQ(ce_buffer_state(engine, A), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_buffer_state(engine, B), CE_BUFFER_READY);
	drain();
	CHECK_EQ(event_count, 0);

	/* The pending frame is intact: it latches as submitted. */
	latch();
	CHECK_EQ(count_kind(CE_EVENT_PRESENTED, 0), 1);
	CHECK_EQ(events[index_of(CE_EVENT_PRESENTED, 0)].submission, sa);
	CHECK_EQ(count_kind(CE_EVENT_DROPPED, 0), 0);
	/* The refused frame may be presented now. */
	CHECK_EQ(present(B, &sb), CE_OK);
}

/*
 * With replace-pending the new frame takes over: the replaced frame is
 * reported dropped, its buffer released after that, and never as presented.
 */
static void replaced_pending_released_after_drop(void)
{
	uint64_t sa = 0, sb = 0;
	if (!setup(1)) { failures++; return; }
	CHECK_EQ(present(A, &sa), CE_OK);
	CHECK_EQ(present(B, &sb), CE_OK);
	drain();
	CHECK_EQ(count_kind(CE_EVENT_DROPPED, 0), 1);
	CHECK_EQ(count_kind(CE_EVENT_PRESENTED, 0), 0);
	CHECK_EQ(count_kind(CE_EVENT_RELEASED, A), 1);
	CHECK_EQ(index_of(CE_EVENT_DROPPED, 0) < index_of(CE_EVENT_RELEASED, A), 1);
	CHECK_EQ(events[index_of(CE_EVENT_DROPPED, 0)].submission, sa);
	CHECK_EQ(ce_buffer_state(engine, B), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_begin_write(engine, B), CE_ERR_BUFFER_IN_USE);
	CHECK_EQ(ce_begin_write(engine, A), CE_OK);
}

int main(int argc, char **argv)
{
	const char *name = argc > 1 ? argv[1] : "";
	if (strcmp(name, "not_released_before_latch") == 0) {
		not_released_before_latch();
	} else if (strcmp(name, "released_after_next_latch") == 0) {
		released_after_next_latch();
	} else if (strcmp(name, "busy_while_pending") == 0) {
		busy_while_pending();
	} else if (strcmp(name, "replaced_pending_released_after_drop") == 0) {
		replaced_pending_released_after_drop();
	} else {
		fprintf(stderr, "unknown case '%s'\n", name);
		return 2;
	}
	if (failures) {
		return 1;
	}
	puts("ok");
	return 0;
}
"##;

/// Builds the C program for `case` and runs it.
fn run_case(case: &str) {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let library = build_static_library(&manifest);

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join(format!("sow7_c_buffer_reuse_{case}.c"));
    std::fs::write(&source, C_SOURCE).expect("cannot write the C source");
    let program = dir.join(format!("composition_ffi_sow7_c_buffer_reuse_{case}"));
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
    let run = Command::new(&program).arg(case).output().unwrap();
    assert!(
        run.status.success(),
        "C case {case} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn sow7_2_c_not_released_before_latch() {
    run_case("not_released_before_latch");
}

#[test]
fn sow7_2_c_released_after_next_latch() {
    run_case("released_after_next_latch");
}

#[test]
fn sow7_2_c_busy_while_pending() {
    run_case("busy_while_pending");
}

#[test]
fn sow7_2_c_replaced_pending_released_after_drop() {
    run_case("replaced_pending_released_after_drop");
}
