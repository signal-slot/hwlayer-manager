//! SoW §3.1 bullet 5 from C: can a C client tell the desired, submitted,
//! hardware-latched and safely released states apart? Compiles
//! `tests/c/sow3_state_queries.c` with only the public header and the static
//! library, and runs it.
//!
//! Host evidence only; this is not a hardware result.
//!
//! States a C client can see (read from `composition_engine.h`):
//! - submitted: `ce_present` returns `CE_OK` and a submission id;
//!   `ce_buffer_state` is `CE_BUFFER_SUBMITTED`; no event yet.
//! - latched (on screen): `CE_EVENT_PRESENTED` from `ce_poll_event`;
//!   `ce_buffer_state` is `CE_BUFFER_SCANNING`.
//! - released: `CE_EVENT_RELEASED` (with the buffer id) and
//!   `CE_BUFFER_READY`; `ce_begin_write` works again.
//! - pending commit, only indirectly: `CE_ERR_BUSY` from `ce_present` on a
//!   backend without `replace_pending`.
//!
//! Gaps (need an owner decision on API shape; none is decided here):
//! - there is no "has pending" query per output (Rust has
//!   `Presentation::has_pending`); the ignored test names it;
//! - there is no "what is on screen" query per output (Rust `on_screen`);
//!   only per-buffer `CE_BUFFER_SCANNING`;
//! - "desired" has no engine-side state: the client's `ce_frame` is not
//!   kept, and there is no validate-only call, since `ce_present` validates
//!   and commits in one step.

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

/// Builds the static library (same profile) and returns its path as Cargo
/// reports it.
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

#[test]
fn c_client_tells_submitted_latched_and_released_apart() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let library = build_static_library(&manifest);

    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("composition_ffi_sow3_state_queries");
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let output = Command::new(&compiler)
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("../composition-ffi/include"))
        .arg(manifest.join("tests/c/sow3_state_queries.c"))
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

    let run = Command::new(&program).output().unwrap();
    assert!(
        run.status.success(),
        "C program failed:\n{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// True if the header declares a function whose name contains `needle`.
fn header_declares(needle: &str) -> bool {
    let header = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../composition-ffi/include/composition_engine.h");
    let text = std::fs::read_to_string(header).unwrap();
    text.lines()
        .filter(|l| !l.trim_start().starts_with(['*', '/']))
        .any(|l| l.contains("ce_") && l.contains(needle) && l.contains('('))
}

#[test]
#[ignore = "gap, owner decision on API shape: the C header has no per-output 'has pending' query (Rust: Presentation::has_pending)"]
fn c_header_has_a_pending_query() {
    assert!(header_declares("pending"));
}

#[test]
#[ignore = "gap, owner decision on API shape: the C header has no per-output 'on screen' query (Rust: on_screen)"]
fn c_header_has_an_on_screen_query() {
    assert!(header_declares("on_screen") || header_declares("scanout"));
}
