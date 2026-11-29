//! SoW §7.3/§7.4 as a C caller sees them through the static library.
//!
//! Each `sow7_c_*` test compiles the C program embedded below (a scripted C
//! backend, like `tests/c/event_order.c`) against the header of
//! `composition-ffi` and `libcomposition_engine.a`, and runs one named case.
//!
//! | test | SoW point |
//! |------|-----------|
//! | `sow7_c_accepted_presented_released_are_distinct_events` | §7.3: the id returned by `ce_present` (accepted), `CE_EVENT_PRESENTED` (latched) and `CE_EVENT_RELEASED` are three separate observations, in that order |
//! | `sow7_c_replaced_pending_frame_reports_dropped` | §7.4: a pending frame replaced before its latch yields `CE_EVENT_DROPPED` for its submission, so not every accepted submission reaches the screen |
//! | `sow7_c_replaced_same_buffer_drops_without_release` | §7.4/§7.3: the drop of a submission whose buffer the replacement reuses is reported, with no release |
//! | `sow7_c_no_release_while_scanning` | §7.3: a buffer on screen is never reported released, nor writable, while it scans, even when presented again |
//! | `sow7_c_busy_commit_refuses_instead_of_dropping` | §7.4: without `replace_pending` the second frame is refused with `CE_ERR_BUSY` and nothing is dropped |
//! | `sow7_c_latch_timeout_is_not_a_drop` | §7.4: an overdue latch is `CE_EVENT_LATCH_TIMEOUT`, not a drop; the submission stays pending and its buffer in use |
//! | `sow7_c_device_loss_events` | §7.4: what the C caller sees for in-flight submissions on device loss |
//!
//! Found: the C API can provoke every case above. A drop needs a backend
//! that reports `replace_pending`; the timeout needs `ce_set_latch_timeout`
//! and `ce_advance_time`. Nothing here runs on hardware.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
///
/// Cargo builds only the rlib of this crate for its tests, so the static
/// library is built by a nested cargo, in the same profile. Its path comes
/// from Cargo's JSON messages.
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
    assert!(
        library.exists(),
        "static library not found at {}",
        library.display()
    );
    library
}

/// Compiles the embedded C program and runs the case `name`.
fn run_case(name: &str) -> Output {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let library = build_static_library(&manifest);

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join(format!("composition_ffi_sow7_{name}.c"));
    std::fs::write(&source, C_SOURCE).unwrap();
    let program = dir.join(format!("composition_ffi_sow7_{name}"));
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let output = Command::new(&compiler)
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("../composition-ffi/include"))
        .arg(&source)
        .arg(&library)
        // What the Rust standard library needs on Linux.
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
    Command::new(&program).arg(name).output().unwrap()
}

fn assert_case(name: &str) {
    let run = run_case(name);
    assert!(
        run.status.success(),
        "C case {name} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn sow7_c_accepted_presented_released_are_distinct_events() {
    assert_case("accepted_presented_released");
}

#[test]
fn sow7_c_replaced_pending_frame_reports_dropped() {
    assert_case("replaced_pending_dropped");
}

#[test]
fn sow7_c_replaced_same_buffer_drops_without_release() {
    assert_case("replaced_same_buffer");
}

#[test]
fn sow7_c_no_release_while_scanning() {
    assert_case("no_release_while_scanning");
}

#[test]
fn sow7_c_busy_commit_refuses_instead_of_dropping() {
    assert_case("busy_refuses");
}

#[test]
fn sow7_c_latch_timeout_is_not_a_drop() {
    assert_case("latch_timeout");
}

#[test]
fn sow7_c_device_loss_events() {
    assert_case("device_loss");
}

const C_SOURCE: &str = r####"
#include "composition_engine.h"

#include <stdio.h>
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

enum { OUT = 7, PLANE = 31 };
enum { BUF_A = 1, BUF_B = 2 };
enum { QUEUE = 64 };

struct script {
	ce_backend_event queue[QUEUE];
	size_t head, tail;
	uint8_t replace_pending;
};

static void push(struct script *s, uint8_t kind, uint32_t output, uint64_t submission)
{
	s->queue[s->tail++ % QUEUE] =
		(ce_backend_event){ .submission = submission, .output = output, .kind = kind };
}

static void script_capabilities(void *ctx, ce_capabilities *out)
{
	struct script *s = ctx;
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
	out->replace_pending = s->replace_pending;
}

static ce_status script_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			      size_t count)
{
	(void)ctx;
	(void)frame;
	(void)assignments;
	(void)count;
	return CE_OK;
}

static ce_status script_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			       const ce_assignment *assignments, size_t count)
{
	(void)ctx;
	(void)submission;
	(void)frame;
	(void)assignments;
	(void)count;
	return CE_OK;
}

static bool script_poll_event(void *ctx, ce_backend_event *out)
{
	struct script *s = ctx;
	if (s->head == s->tail) {
		return false;
	}
	*out = s->queue[s->head++ % QUEUE];
	return true;
}

static const ce_backend_ops ops = {
	.capabilities = script_capabilities,
	.check = script_check,
	.commit = script_commit,
	.poll_event = script_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];
static const ce_buffer_info xrgb = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };

/* A fresh engine with two ready buffers, A and B. */
static ce_engine *fresh(struct script *s, uint8_t replace_pending)
{
	memset(s, 0, sizeof(*s));
	s->replace_pending = replace_pending;
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, s);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		failures++;
		return NULL;
	}
	CHECK_EQ(ce_register_buffer(engine, BUF_A, &xrgb), CE_OK);
	CHECK_EQ(ce_register_buffer(engine, BUF_B, &xrgb), CE_OK);
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(ce_finish_write(engine, BUF_B), CE_OK);
	return engine;
}

static ce_status present_one(ce_engine *engine, uint32_t buffer, uint64_t *submission)
{
	ce_layer l = {
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
	ce_frame frame = { .layers = &l, .layer_count = 1, .output = OUT };
	return ce_present(engine, &frame, submission, NULL);
}

/* Poll once; returns the poll result and fills *event. */
static int32_t poll(ce_engine *engine, ce_event *event)
{
	memset(event, 0xEE, sizeof(*event));
	return ce_poll_event(engine, event);
}

/* Poll once and expect an event of `kind`. */
static void expect(ce_engine *engine, uint8_t kind, uint64_t submission, uint32_t buffer)
{
	ce_event event;
	CHECK_EQ(poll(engine, &event), 1);
	CHECK_EQ(event.kind, kind);
	if (kind == CE_EVENT_RELEASED) {
		CHECK_EQ(event.buffer, buffer);
	} else {
		CHECK_EQ(event.submission, submission);
	}
}

static void expect_none(ce_engine *engine)
{
	ce_event event;
	CHECK_EQ(poll(engine, &event), 0);
}

/* §7.3: accepted, presented and released are three observations, in order. */
static void case_accepted_presented_released(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	/* Accepted: a status and an id, nothing on the event queue, not on screen. */
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	CHECK_EQ(first != 0, 1);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SUBMITTED);
	expect_none(engine);
	/* Presented: only the latch says so. */
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	expect(engine, CE_EVENT_PRESENTED, first, 0);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	/* A buffer that is on screen is not released. */
	expect_none(engine);
	/* The next frame is accepted; A is still scanned out and not released. */
	CHECK_EQ(present_one(engine, BUF_B, &second), CE_OK);
	CHECK_EQ(second != first, 1);
	expect_none(engine);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	/* Its latch: presented first, released after, in that order. */
	push(&s, CE_BACKEND_LATCHED, OUT, second);
	expect(engine, CE_EVENT_PRESENTED, second, 0);
	expect(engine, CE_EVENT_RELEASED, 0, BUF_A);
	expect_none(engine);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_SCANNING);
}

/* §7.4: a replaced pending frame is reported dropped; it never was presented. */
static void case_replaced_pending_dropped(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	CHECK_EQ(present_one(engine, BUF_B, &second), CE_OK);
	/* Both submissions were accepted; the first is reported never shown. */
	expect(engine, CE_EVENT_DROPPED, first, 0);
	expect(engine, CE_EVENT_RELEASED, 0, BUF_A);
	expect_none(engine);
	/* Only the second reaches the screen: 2 accepted, 1 presented, 1 dropped. */
	push(&s, CE_BACKEND_LATCHED, OUT, second);
	expect(engine, CE_EVENT_PRESENTED, second, 0);
	expect_none(engine);
}

/* §7.4: the replacement reuses the buffer: dropped, but not released. */
static void case_replaced_same_buffer(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	CHECK_EQ(present_one(engine, BUF_A, &second), CE_OK);
	expect(engine, CE_EVENT_DROPPED, first, 0);
	expect_none(engine);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_ERR_BUFFER_IN_USE);
	push(&s, CE_BACKEND_LATCHED, OUT, second);
	expect(engine, CE_EVENT_PRESENTED, second, 0);
	expect_none(engine);
}

/* §7.3: no release while the buffer scans, even if presented again. */
static void case_no_release_while_scanning(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0, again = 0, other = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	expect(engine, CE_EVENT_PRESENTED, first, 0);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_ERR_BUFFER_IN_USE);
	CHECK_EQ(ce_unregister_buffer(engine, BUF_A), CE_ERR_BUFFER_IN_USE);
	/* Presented again while on screen, then the repeat latches. */
	CHECK_EQ(present_one(engine, BUF_A, &again), CE_OK);
	expect_none(engine);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_ERR_BUFFER_IN_USE);
	push(&s, CE_BACKEND_LATCHED, OUT, again);
	expect(engine, CE_EVENT_PRESENTED, again, 0);
	/* The old scan-out of the same buffer is no release. */
	expect_none(engine);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	/* Replacing the scanned frame with a drop of the pending one releases nothing of A. */
	CHECK_EQ(present_one(engine, BUF_B, &other), CE_OK);
	CHECK_EQ(present_one(engine, BUF_B, &other), CE_OK);
	expect(engine, CE_EVENT_DROPPED, other - 1, 0);
	expect_none(engine);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
}

/* §7.4: without replace_pending the caller is refused, nothing is dropped. */
static void case_busy_refuses(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 0);
	uint64_t first = 0, second = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	CHECK_EQ(present_one(engine, BUF_B, &second), CE_ERR_BUSY);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
	expect_none(engine);
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	expect(engine, CE_EVENT_PRESENTED, first, 0);
	expect_none(engine);
}

/* §7.4: an overdue latch is a timeout event, not a drop. */
static void case_latch_timeout(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	uint64_t first = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(ce_set_latch_timeout(engine, 10), CE_OK);
	CHECK_EQ(ce_advance_time(engine, 100), CE_OK);
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	CHECK_EQ(ce_advance_time(engine, 200), CE_OK);
	expect(engine, CE_EVENT_LATCH_TIMEOUT, first, 0);
	/* Reported once; still pending, buffer in use, no drop or release. */
	CHECK_EQ(ce_advance_time(engine, 1000), CE_OK);
	expect_none(engine);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SUBMITTED);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_ERR_BUFFER_IN_USE);
	/* A late latch still presents it. */
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	expect(engine, CE_EVENT_PRESENTED, first, 0);
}

/* §7.4: device loss with a pending and a scanned frame, as found. */
static void case_device_loss(void)
{
	struct script s;
	ce_engine *engine = fresh(&s, 1);
	ce_event event;
	uint64_t first = 0, second = 0;
	int lost = 0, presented = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(present_one(engine, BUF_A, &first), CE_OK);
	push(&s, CE_BACKEND_LATCHED, OUT, first);
	expect(engine, CE_EVENT_PRESENTED, first, 0);
	CHECK_EQ(present_one(engine, BUF_B, &second), CE_OK);
	push(&s, CE_BACKEND_DEVICE_LOST, 0, 0);
	for (int guard = 0; guard < 16; guard++) {
		if (poll(engine, &event) != 1) {
			break;
		}
		lost += event.kind == CE_EVENT_DEVICE_LOST;
		presented += event.kind == CE_EVENT_PRESENTED;
	}
	/* The pending frame is never reported presented, and the loss is reported once. */
	CHECK_EQ(lost, 1);
	CHECK_EQ(presented, 0);
	/* Both buffers are back with the caller. */
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_READY);
}

struct test_case {
	const char *name;
	void (*run)(void);
};

static const struct test_case cases[] = {
	{ "accepted_presented_released", case_accepted_presented_released },
	{ "replaced_pending_dropped", case_replaced_pending_dropped },
	{ "replaced_same_buffer", case_replaced_same_buffer },
	{ "no_release_while_scanning", case_no_release_while_scanning },
	{ "busy_refuses", case_busy_refuses },
	{ "latch_timeout", case_latch_timeout },
	{ "device_loss", case_device_loss },
};

int main(int argc, char **argv)
{
	if (argc != 2 || !CE_ABI_CHECK()) {
		return 2;
	}
	for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
		if (strcmp(argv[1], cases[i].name) == 0) {
			cases[i].run();
			if (failures) {
				fprintf(stderr, "FAIL %s\n", cases[i].name);
				return 1;
			}
			puts("ok");
			return 0;
		}
	}
	fprintf(stderr, "unknown case %s\n", argv[1]);
	return 2;
}
"####;
