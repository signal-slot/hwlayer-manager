//! SoW §7.1 and §7.8 as a C caller sees them through the static library: a
//! buffer that is not marked ready is never scanned out, and when a producer
//! fails (it never calls `ce_finish_write`) or a latch is overdue, the engine
//! falls back deterministically.
//!
//! The C program is embedded below and compiled against the header of
//! `composition-ffi` and the static library, like `not_ready.rs` does. Cases
//! of that file (one buffer refused, then accepted) are not repeated.
//!
//! Recorded as found, at this tip:
//! - The header has no readiness token or fence: a "readiness token that
//!   times out" cannot be expressed. The nearest signal is
//!   `CE_EVENT_LATCH_TIMEOUT`, which is about a latch, not a producer.
//! - A frame with an unready buffer is refused synchronously with
//!   `CE_ERR_BUFFER_NOT_READY`. There is no waiting frame, so no
//!   `CE_EVENT_DROPPED` is raised for it: nothing was accepted, nothing
//!   changed, and the previous frame stays pending or on screen.
//! - When two layers are unready, `info.buffer` names the first of them in
//!   frame order.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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

/// Compiles the embedded C program once per test binary.
fn program() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let library = build_static_library(&manifest);
        let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let source = tmp.join("composition_ffi_sow7_c_readiness.c");
        std::fs::write(&source, C_SOURCE).unwrap();
        let program = tmp.join("composition_ffi_sow7_c_readiness");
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
        program
    })
}

fn run_case(name: &str) -> Output {
    let run = Command::new(program()).arg(name).output().unwrap();
    assert!(
        run.status.success(),
        "C case {name} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    run
}

#[test]
fn sow7_c_ready_unready_layer_blocks_whole_frame() {
    run_case("unready_layer_blocks_frame");
}

#[test]
fn sow7_c_ready_revoked_readiness_is_refused() {
    run_case("revoked_readiness");
}

#[test]
fn sow7_c_ready_failed_producer_keeps_scanning_frame() {
    run_case("producer_fails_scanning_stays");
}

#[test]
fn sow7_c_ready_failed_producer_keeps_pending_frame() {
    run_case("producer_fails_pending_stays");
}

/// The failing sequence: a latch that is overdue, a producer that never
/// finishes, a late latch, then recovery. The C program runs it twice in
/// fresh engines and compares the logs; here two processes are compared too
/// and the log is pinned.
#[test]
fn sow7_c_ready_failure_sequence_is_deterministic() {
    let first = run_case("failure_sequence");
    let second = run_case("failure_sequence");
    assert_eq!(first.stdout, second.stdout, "two processes disagree");
    let log = String::from_utf8(first.stdout).unwrap();
    assert_eq!(log, EXPECTED_LOG);
}

/// Event kinds: 0 presented, 2 released, 5 latch timeout; states: 0 writable,
/// 1 ready, 2 submitted, 3 scanning; -33 is `CE_ERR_BUFFER_NOT_READY`.
const EXPECTED_LOG: &str = "\
present A: 0
poll=0
poll event=5 sub=S1 buf=0
poll=0
present B: -33 buf=2
poll=0
state A=2 B=0 commits=1
poll event=0 sub=S1 buf=0
present B: -33 buf=2
poll=0
state A=3 B=0 commits=1
present B: 0
poll event=0 sub=S2 buf=0
poll event=2 sub=? buf=1
poll=0
state A=1 B=3 commits=2
";

const C_SOURCE: &str = r####"
#include "composition_engine.h"

#include <stdarg.h>
#include <stdio.h>
#include <string.h>

static int failures;

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); \
			failures++; \
		} \
	} while (0)

#define CHECK_EQ(actual, expected) \
	do { \
		long long a_ = (long long)(actual), e_ = (long long)(expected); \
		if (a_ != e_) { \
			fprintf(stderr, "%s:%d: %s is %lld, expected %lld\n", __FILE__, __LINE__, \
				#actual, a_, e_); \
			failures++; \
		} \
	} while (0)

enum { OUT = 7, PLANE_A = 31, PLANE_B = 41 };
enum { BUF_A = 1, BUF_B = 2, BUF_C = 3, BUF_D = 4 };
enum { QUEUE = 16, LOG = 4096 };

struct script {
	ce_backend_event queue[QUEUE];
	size_t head, tail;
	int commits;
};

static void push(struct script *s, uint8_t kind, uint32_t output, uint64_t submission)
{
	s->queue[s->tail++ % QUEUE] =
		(ce_backend_event){ .submission = submission, .output = output, .kind = kind };
}

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 2;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE_A, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .zpos_min = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->planes[1] = (ce_plane_caps){
		.id = PLANE_B, .kind = CE_PLANE_OVERLAY, .outputs = 1,
		.format_count = 1, .zpos_min = 1,
		.blend_modes = (1u << CE_BLEND_PREMULTIPLIED) | (1u << CE_BLEND_OPAQUE),
	};
	out->planes[1].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
	out->replace_pending = 1;
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *a, size_t n)
{
	(void)ctx;
	(void)frame;
	(void)a;
	(void)n;
	return CE_OK;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *a, size_t n)
{
	struct script *s = ctx;
	(void)submission;
	(void)frame;
	(void)a;
	(void)n;
	s->commits++;
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	struct script *s = ctx;
	if (s->head == s->tail) {
		return false;
	}
	*out = s->queue[s->head++ % QUEUE];
	return true;
}

static const ce_backend_ops ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

static const ce_buffer_info xrgb = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };
static const ce_buffer_info argb = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_ARGB8888 };

/* A fresh engine; A, B xrgb and C, D argb are registered, all still writable. */
static ce_engine *fresh(struct script *s)
{
	memset(s, 0, sizeof(*s));
	memset(storage, 0xA5, sizeof(storage));
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, s);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		failures++;
		return NULL;
	}
	CHECK_EQ(ce_register_buffer(engine, BUF_A, &xrgb), CE_OK);
	CHECK_EQ(ce_register_buffer(engine, BUF_B, &xrgb), CE_OK);
	CHECK_EQ(ce_register_buffer(engine, BUF_C, &argb), CE_OK);
	CHECK_EQ(ce_register_buffer(engine, BUF_D, &argb), CE_OK);
	return engine;
}

static ce_layer layer(uint32_t buffer, int32_t z, uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.z_order = z,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static ce_status present_one(ce_engine *engine, uint32_t buffer, uint64_t *submission,
			     ce_error_info *info)
{
	ce_layer l = layer(buffer, 0, CE_BLEND_OPAQUE);
	ce_frame frame = { .layers = &l, .layer_count = 1, .output = OUT };
	memset(info, 0, sizeof(*info));
	return ce_present(engine, &frame, submission, info);
}

static int32_t poll(ce_engine *engine, ce_event *event)
{
	memset(event, 0xEE, sizeof(*event));
	return ce_poll_event(engine, event);
}

/* ---- cases ------------------------------------------------------------------ */

/* One unready layer among ready ones refuses the whole frame; nothing is committed. */
static void case_unready_layer_blocks_frame(void)
{
	struct script s;
	ce_engine *engine = fresh(&s);
	ce_error_info info;
	ce_event event;
	uint64_t sub = 0;
	if (!engine) {
		return;
	}
	ce_layer layers[2] = { layer(BUF_A, 0, CE_BLEND_OPAQUE),
			       layer(BUF_C, 1, CE_BLEND_PREMULTIPLIED) };
	ce_frame frame = { .layers = layers, .layer_count = 2, .output = OUT };

	/* The top layer is unready. */
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	memset(&info, 0, sizeof(info));
	CHECK_EQ(ce_present(engine, &frame, &sub, &info), CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.status, CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.buffer, BUF_C);
	CHECK_EQ(s.commits, 0);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_READY);
	CHECK_EQ(ce_buffer_state(engine, BUF_C), CE_BUFFER_WRITABLE);
	CHECK_EQ(poll(engine, &event), 0);

	/* Only the bottom layer is unready now. */
	CHECK_EQ(ce_finish_write(engine, BUF_C), CE_OK);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_OK);
	memset(&info, 0, sizeof(info));
	CHECK_EQ(ce_present(engine, &frame, &sub, &info), CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.buffer, BUF_A);
	CHECK_EQ(s.commits, 0);

	/* Both unready: the first one in frame order is named. */
	CHECK_EQ(ce_begin_write(engine, BUF_C), CE_OK);
	memset(&info, 0, sizeof(info));
	CHECK_EQ(ce_present(engine, &frame, &sub, &info), CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.buffer, BUF_A);
	CHECK_EQ(s.commits, 0);

	/* Both ready: accepted. */
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(ce_finish_write(engine, BUF_C), CE_OK);
	CHECK_EQ(ce_present(engine, &frame, &sub, &info), CE_OK);
	CHECK_EQ(s.commits, 1);
}

/* A producer that takes a ready buffer back makes it unready again. */
static void case_revoked_readiness(void)
{
	struct script s;
	ce_engine *engine = fresh(&s);
	ce_error_info info;
	uint64_t sub = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_OK);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_WRITABLE);
	CHECK_EQ(present_one(engine, BUF_A, &sub, &info), CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(info.buffer, BUF_A);
	CHECK_EQ(s.commits, 0);
	/* finish_write marks it ready again; a second one is refused. */
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_ERR_BUFFER_NOT_WRITABLE);
	CHECK_EQ(present_one(engine, BUF_A, &sub, &info), CE_OK);
	CHECK_EQ(s.commits, 1);
}

/*
 * The producer of the next frame fails: it never calls ce_finish_write. The
 * frame is refused every time, the frame on screen stays on screen, and no
 * drop or release is reported.
 */
static void case_producer_fails_scanning_stays(void)
{
	struct script s;
	ce_engine *engine = fresh(&s);
	ce_error_info info;
	ce_event event;
	uint64_t a = 0, b = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(present_one(engine, BUF_A, &a, &info), CE_OK);
	push(&s, CE_BACKEND_LATCHED, OUT, a);
	CHECK_EQ(poll(engine, &event), 1);
	CHECK_EQ(event.kind, CE_EVENT_PRESENTED);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);

	CHECK_EQ(ce_begin_write(engine, BUF_B), CE_OK);
	for (int i = 0; i < 3; i++) {
		CHECK_EQ(present_one(engine, BUF_B, &b, &info), CE_ERR_BUFFER_NOT_READY);
		CHECK_EQ(info.buffer, BUF_B);
		CHECK_EQ(s.commits, 1);
		CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
		CHECK_EQ(ce_buffer_state(engine, BUF_B), CE_BUFFER_WRITABLE);
		CHECK_EQ(poll(engine, &event), 0);
	}
	/* The producer cannot reach into the frame on screen. */
	CHECK_EQ(ce_begin_write(engine, BUF_A), CE_ERR_BUFFER_IN_USE);

	/* Recovery: the producer finishes, the frame is accepted and replaces A. */
	CHECK_EQ(ce_finish_write(engine, BUF_B), CE_OK);
	CHECK_EQ(present_one(engine, BUF_B, &b, &info), CE_OK);
	push(&s, CE_BACKEND_LATCHED, OUT, b);
	CHECK_EQ(poll(engine, &event), 1);
	CHECK_EQ(event.kind, CE_EVENT_PRESENTED);
	CHECK_EQ(event.submission, b);
	CHECK_EQ(poll(engine, &event), 1);
	CHECK_EQ(event.kind, CE_EVENT_RELEASED);
	CHECK_EQ(event.buffer, BUF_A);
	CHECK_EQ(poll(engine, &event), 0);
}

/*
 * Same, with the previous frame still pending (not latched): the refused
 * frame does not replace it, so it is not dropped and still latches.
 */
static void case_producer_fails_pending_stays(void)
{
	struct script s;
	ce_engine *engine = fresh(&s);
	ce_error_info info;
	ce_event event;
	uint64_t a = 0, b = 0;
	if (!engine) {
		return;
	}
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(present_one(engine, BUF_A, &a, &info), CE_OK);
	CHECK_EQ(present_one(engine, BUF_B, &b, &info), CE_ERR_BUFFER_NOT_READY);
	CHECK_EQ(s.commits, 1);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SUBMITTED);
	CHECK_EQ(poll(engine, &event), 0);
	push(&s, CE_BACKEND_LATCHED, OUT, a);
	CHECK_EQ(poll(engine, &event), 1);
	CHECK_EQ(event.kind, CE_EVENT_PRESENTED);
	CHECK_EQ(event.submission, a);
	CHECK_EQ(ce_buffer_state(engine, BUF_A), CE_BUFFER_SCANNING);
	CHECK_EQ(poll(engine, &event), 0);
}

/* ---- the failing sequence, run twice and compared --------------------------- */

struct log {
	char text[LOG];
	size_t len;
};

static void logf_(struct log *l, const char *fmt, ...) __attribute__((format(printf, 2, 3)));

static void logf_(struct log *l, const char *fmt, ...)
{
	va_list ap;
	va_start(ap, fmt);
	int n = vsnprintf(l->text + l->len, sizeof(l->text) - l->len, fmt, ap);
	va_end(ap);
	if (n < 0 || (size_t)n >= sizeof(l->text) - l->len) {
		failures++;
		return;
	}
	l->len += (size_t)n;
}

/* Submissions are logged by label, so the log does not depend on their numbers. */
static const char *label(uint64_t sub, uint64_t first, uint64_t second)
{
	return sub == first ? "S1" : sub == second ? "S2" : "?";
}

static void log_poll(struct log *l, ce_engine *engine, uint64_t s1, uint64_t s2)
{
	ce_event event;
	int32_t r = poll(engine, &event);
	if (r != 1) {
		logf_(l, "poll=%d\n", (int)r);
		return;
	}
	logf_(l, "poll event=%d sub=%s buf=%u\n", event.kind, label(event.submission, s1, s2),
	      (unsigned)event.buffer);
}

static void log_state(struct log *l, ce_engine *engine, const struct script *s)
{
	logf_(l, "state A=%d B=%d commits=%d\n", (int)ce_buffer_state(engine, BUF_A),
	      (int)ce_buffer_state(engine, BUF_B), s->commits);
}

static void run_sequence(struct log *l)
{
	struct script s;
	ce_engine *engine = fresh(&s);
	ce_error_info info;
	uint64_t s1 = 0, s2 = 0;
	ce_status r;
	if (!engine) {
		return;
	}
	l->len = 0;
	l->text[0] = 0;
	CHECK_EQ(ce_finish_write(engine, BUF_A), CE_OK);
	CHECK_EQ(ce_set_latch_timeout(engine, 10), CE_OK);
	CHECK_EQ(ce_advance_time(engine, 0), CE_OK);
	r = present_one(engine, BUF_A, &s1, &info);
	logf_(l, "present A: %d\n", (int)r);

	/* The latch is overdue; it is reported once. */
	CHECK_EQ(ce_advance_time(engine, 5), CE_OK);
	log_poll(l, engine, s1, s2);
	CHECK_EQ(ce_advance_time(engine, 20), CE_OK);
	log_poll(l, engine, s1, s2);
	log_poll(l, engine, s1, s2);

	/* The producer of B fails meanwhile. */
	CHECK_EQ(ce_begin_write(engine, BUF_B), CE_OK);
	r = present_one(engine, BUF_B, &s2, &info);
	logf_(l, "present B: %d buf=%u\n", (int)r, (unsigned)info.buffer);
	CHECK_EQ(ce_advance_time(engine, 1000), CE_OK);
	log_poll(l, engine, s1, s2);
	log_state(l, engine, &s);

	/* The late latch still counts; the failed producer is still refused. */
	push(&s, CE_BACKEND_LATCHED, OUT, s1);
	log_poll(l, engine, s1, s2);
	r = present_one(engine, BUF_B, &s2, &info);
	logf_(l, "present B: %d buf=%u\n", (int)r, (unsigned)info.buffer);
	log_poll(l, engine, s1, s2);
	log_state(l, engine, &s);

	/* Recovery. */
	CHECK_EQ(ce_finish_write(engine, BUF_B), CE_OK);
	r = present_one(engine, BUF_B, &s2, &info);
	logf_(l, "present B: %d\n", (int)r);
	push(&s, CE_BACKEND_LATCHED, OUT, s2);
	log_poll(l, engine, s1, s2);
	log_poll(l, engine, s1, s2);
	log_poll(l, engine, s1, s2);
	log_state(l, engine, &s);
}

static void case_failure_sequence(void)
{
	static struct log first, second;
	run_sequence(&first);
	run_sequence(&second);
	CHECK(strcmp(first.text, second.text) == 0);
	fputs(first.text, stdout);
}

/* ---- the table -------------------------------------------------------------- */

struct test_case {
	const char *name;
	void (*run)(void);
	bool quiet;
};

static const struct test_case cases[] = {
	{ "unready_layer_blocks_frame", case_unready_layer_blocks_frame, true },
	{ "revoked_readiness", case_revoked_readiness, true },
	{ "producer_fails_scanning_stays", case_producer_fails_scanning_stays, true },
	{ "producer_fails_pending_stays", case_producer_fails_pending_stays, true },
	{ "failure_sequence", case_failure_sequence, false },
};

int main(int argc, char **argv)
{
	if (!CE_ABI_CHECK()) {
		fprintf(stderr, "ABI mismatch\n");
		return 1;
	}
	if (argc != 2) {
		fprintf(stderr, "usage: %s <case>\n", argv[0]);
		return 2;
	}
	for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
		if (strcmp(argv[1], cases[i].name) == 0) {
			cases[i].run();
			if (failures) {
				fprintf(stderr, "FAIL %s\n", cases[i].name);
				return 1;
			}
			if (cases[i].quiet) {
				puts("ok");
			}
			return 0;
		}
	}
	fprintf(stderr, "unknown case %s\n", argv[1]);
	return 2;
}
"####;
