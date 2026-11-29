//! SoW §6 item 5, through the C ABI: the backend gets a final check before a
//! plan is committed; a refusal leads to the next candidate or to a reject,
//! never to a commit of a refused plan. The Rust-side counterpart is
//! `composition-fake/tests/sow6_backend_validation.rs`.
//!
//! The C ABI does let a caller supply the backend: `ce_backend_ops.check` is
//! called with candidate assignments before `ce_backend_ops.commit`. A C
//! program (written to the target tmp directory and compiled against the
//! header and the static library, like the other C ABI tests) records every
//! check and commit, so each test can compare what was committed with what
//! was refused.
//!
//! Not expressible through the C ABI: `ce_present` reports a refusal only as
//! a status code (plus `ce_error_info`); a caller cannot see the candidates
//! the planner tried beyond what its own `check` callback records, and cannot
//! choose the search order. The first candidate tried is therefore not
//! asserted, only that the committed one was never refused.
//!
//! Unsafe code: none needed; the C part is an external program.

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

/// The C program. `argv[1]` selects the scenario; exit status 0 means every
/// check passed.
const C_SOURCE: &str = r##"
#include "composition_engine.h"

#include <stdio.h>
#include <stdlib.h>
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

enum { OUT = 7, PRIMARY = 31, OVERLAY = 32, BUF = 1 };

struct backend {
	int checks;
	int commits;
	int refused;
	int commit_of_refused; /* commits of an assignment the check refused */
	uint32_t committed_plane;
	ce_status verdict;     /* what check returns for a refused candidate */
	int refuse_plane;      /* 0: refuse nothing, else refuse that plane id */
	int refuse_all;
};

static void be_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 2;
	for (int i = 0; i < 2; i++) {
		out->planes[i] = (ce_plane_caps){
			.id = i == 0 ? PRIMARY : OVERLAY,
			.kind = i == 0 ? CE_PLANE_PRIMARY : CE_PLANE_OVERLAY,
			.outputs = 1, .format_count = 1, .zpos_min = i, .zpos_max = i,
			.blend_modes = 1u << CE_BLEND_OPAQUE,
		};
		out->planes[i].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	}
	out->replace_pending = 1;
}

static int is_refused(const struct backend *b, const ce_assignment *a, size_t n)
{
	if (b->refuse_all) {
		return 1;
	}
	for (size_t i = 0; i < n; i++) {
		if ((int)a[i].plane == b->refuse_plane) {
			return 1;
		}
	}
	return 0;
}

static ce_status be_check(void *ctx, const ce_frame *frame, const ce_assignment *a, size_t n)
{
	struct backend *b = ctx;
	(void)frame;
	b->checks++;
	if (is_refused(b, a, n)) {
		b->refused++;
		return b->verdict;
	}
	return CE_OK;
}

static ce_status be_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			   const ce_assignment *a, size_t n)
{
	struct backend *b = ctx;
	(void)submission;
	(void)frame;
	b->commits++;
	if (n) {
		b->committed_plane = a[0].plane;
	}
	if (is_refused(b, a, n)) {
		b->commit_of_refused++;
	}
	return CE_OK;
}

static bool be_poll_event(void *ctx, ce_backend_event *out)
{
	(void)ctx;
	(void)out;
	return false;
}

static const ce_backend_ops ops = {
	.capabilities = be_capabilities,
	.check = be_check,
	.commit = be_commit,
	.poll_event = be_poll_event,
};

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

int main(int argc, char **argv)
{
	struct backend be;
	const ce_buffer_info buffer_info = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };
	ce_layer layer = {
		.buffer = BUF,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };
	ce_error_info info;
	ce_event event;
	uint64_t submission = 0;
	ce_status status;
	const char *scenario = argc > 1 ? argv[1] : "";

	memset(&be, 0, sizeof(be));
	be.verdict = CE_ERR_BACKEND_REJECTED;
	if (!CE_ABI_CHECK()) {
		fprintf(stderr, "ABI mismatch\n");
		return 1;
	}
	ce_engine *engine = ce_engine_init(storage, sizeof(storage), &ops, &be);
	if (engine == NULL) {
		fprintf(stderr, "ce_engine_init failed\n");
		return 1;
	}
	CHECK_EQ(ce_register_buffer(engine, BUF, &buffer_info), CE_OK);
	CHECK_EQ(ce_finish_write(engine, BUF), CE_OK);
	memset(&info, 0, sizeof(info));

	if (strcmp(scenario, "accept") == 0) {
		/* A check that accepts: the plan is committed once. */
		CHECK_EQ(ce_present(engine, &frame, &submission, &info), CE_OK);
		CHECK_EQ(be.checks >= 1, 1);
		CHECK_EQ(be.commits, 1);
		CHECK_EQ(be.commit_of_refused, 0);
		CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_SUBMITTED);
	} else if (strcmp(scenario, "refuse_all") == 0) {
		/* Every candidate refused: an error, no commit, buffer untouched. */
		be.refuse_all = 1;
		status = ce_present(engine, &frame, &submission, &info);
		printf("status %d\n", (int)status);
		CHECK_EQ(status < 0, 1);
		CHECK_EQ(info.status, status);
		CHECK_EQ(be.checks >= 1, 1);
		CHECK_EQ(be.commits, 0);
		CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_READY);
		CHECK_EQ(ce_poll_event(engine, &event), 0);
	} else if (strcmp(scenario, "refuse_then_next") == 0) {
		/* Refuse one plane: the next candidate is committed, not the refused. */
		be.refuse_plane = PRIMARY;
		status = ce_present(engine, &frame, &submission, &info);
		CHECK_EQ(status, CE_OK);
		CHECK_EQ(be.commits, 1);
		CHECK_EQ(be.commit_of_refused, 0);
		CHECK_EQ(be.committed_plane, OVERLAY);
		CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_SUBMITTED);
	} else if (strcmp(scenario, "refuse_other") == 0) {
		/* A refusal that is not BACKEND_REJECTED ends the search: no commit. */
		be.refuse_all = 1;
		be.verdict = CE_ERR_BACKEND_BUSY;
		status = ce_present(engine, &frame, &submission, &info);
		printf("status %d\n", (int)status);
		CHECK_EQ(status, CE_ERR_BACKEND_BUSY);
		CHECK_EQ(be.commits, 0);
		CHECK_EQ(ce_buffer_state(engine, BUF), CE_BUFFER_READY);
	} else {
		fprintf(stderr, "unknown scenario %s\n", scenario);
		return 2;
	}

	if (failures) {
		return 1;
	}
	puts("ok");
	return 0;
}
"##;

/// Compiles the C program (one binary per test) and runs a scenario.
fn run_scenario(scenario: &str) -> std::process::Output {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let library = build_static_library(&manifest);

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join(format!("sow6_c_backend_check_{scenario}.c"));
    std::fs::write(&source, C_SOURCE).expect("cannot write the C source");
    let program = dir.join(format!("sow6_c_backend_check_{scenario}"));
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
    Command::new(&program).arg(scenario).output().unwrap()
}

fn expect_ok(scenario: &str) {
    let run = run_scenario(scenario);
    assert!(
        run.status.success(),
        "C scenario {scenario} failed ({:?}):\n{}{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn accepted_check_commits_once() {
    expect_ok("accept");
}

#[test]
fn refused_everywhere_is_an_error_and_never_committed() {
    expect_ok("refuse_all");
}

#[test]
fn refused_candidate_leads_to_the_next_not_to_a_commit() {
    expect_ok("refuse_then_next");
}

#[test]
fn other_check_failure_stops_the_search_without_commit() {
    expect_ok("refuse_other");
}
