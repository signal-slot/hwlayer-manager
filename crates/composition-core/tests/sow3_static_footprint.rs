//! SoW §3.2: "The core shall have a bounded-memory mode with explicit maximum
//! numbers of outputs, layers, planes, and in-flight transactions."
//!
//! Host evidence only (read from source / measured on the host target). It
//! does not count as milestone or hardware evidence.
//!
//! What this file checks (enforcement at runtime is a separate item,
//! `crates/composition-fake/tests/sow3_limits.rs`, and is not repeated here):
//!
//! 1. The limits in `limits.rs` are public and their documented relations hold.
//! 2. A text scan of `src/*.rs` finds no heap or `std` use outside test code,
//!    comments and string literals.
//! 3. `size_of` of the main types stays under loose upper bounds, so the
//!    footprint cannot grow unnoticed. The bounds are for the host (64-bit);
//!    they are about 2x the measured value, not exact.
//!
//! GAP (needs an owner decision, not decided here): there is no explicit
//! constant for the maximum number of *in-flight transactions*. The bound is
//! implicit: `Presentation` keeps `slots: FixedVec<OutputSlot, MAX_OUTPUTS>`
//! and each `OutputSlot` holds `pending: Option<Submission>`, so at most one
//! unlatched submission per output (plus the current one), i.e.
//! MAX_OUTPUTS pending submissions engine-wide. See the `#[ignore]` test.

use composition_core::backend::{BackendError, BackendEvent, DisplayBackend};
use composition_core::caps::Capabilities;
use composition_core::limits::{
    MAX_BUFFERS, MAX_EVENTS, MAX_FORMATS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES, MAX_RESOURCE_GROUPS,
};
use composition_core::planner::Plan;
use composition_core::presentation::Presentation;
use composition_core::types::{Frame, SubmissionId};
use composition_core::Engine;
use std::fs;
use std::path::Path;

// (a) Limits: public, typed usize, documented relations -------------------

#[test]
fn limits_are_public_usize_and_related_as_documented() {
    // Naming each as `usize` fails to compile if one stops being public or
    // changes type.
    let all: [(&str, usize); 7] = [
        ("MAX_OUTPUTS", MAX_OUTPUTS),
        ("MAX_PLANES", MAX_PLANES),
        ("MAX_LAYERS", MAX_LAYERS),
        ("MAX_FORMATS", MAX_FORMATS),
        ("MAX_BUFFERS", MAX_BUFFERS),
        ("MAX_RESOURCE_GROUPS", MAX_RESOURCE_GROUPS),
        ("MAX_EVENTS", MAX_EVENTS),
    ];
    for (name, v) in all {
        println!("{name} = {v}");
        assert!(v > 0, "{name} must be non-zero");
    }
    // limits.rs: plane sets are u32 bit masks.
    const { assert!(MAX_PLANES <= 32) };
    const { assert!(MAX_OUTPUTS <= 32) };
    // limits.rs: a full reset (every output dropping a pending submission and
    // releasing all its buffers) fits into an empty event queue.
    assert_eq!(MAX_EVENTS, MAX_OUTPUTS * (2 * MAX_LAYERS + 1) + 16);
}

// (b) No heap, no std in the core source ----------------------------------

/// Removes comments (`//`, `///`, `//!`, nested `/* */`) and the contents of
/// string literals, keeping line breaks.
fn strip(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let (mut i, mut depth) = (0, 0usize);
    while i < b.len() {
        let c = b[i];
        let n = b.get(i + 1).copied().unwrap_or('\0');
        if depth > 0 {
            if c == '/' && n == '*' {
                depth += 1;
                i += 2;
            } else if c == '*' && n == '/' {
                depth -= 1;
                i += 2;
            } else {
                if c == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
        } else if c == '/' && n == '*' {
            depth = 1;
            i += 2;
        } else if c == '/' && n == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                if b.get(i) == Some(&'\n') {
                    out.push('\n');
                }
                i += 1;
            }
            i += 1;
            out.push_str("\"\"");
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Production part of a source file: everything before the first
/// `#[cfg(test)]` at column 0. Documented exception: every unit-test module
/// in this crate is a trailing `#[cfg(test)] mod tests` (checked below).
fn production(src: &str) -> &str {
    match src.find("\n#[cfg(test)]") {
        Some(p) => &src[..p],
        None => src,
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Finds `needle` at an identifier boundary on its left, so `FixedVec<` does
/// not match `Vec<`.
fn find_tokens(code: &str, needle: &str) -> Vec<usize> {
    let mut hits = Vec::new();
    for (pos, _) in code.match_indices(needle) {
        let before = code[..pos].chars().next_back();
        let after = code[pos + needle.len()..].chars().next();
        let left_ok = !before.is_some_and(is_ident);
        // A bare word needle (String) also needs a right boundary.
        let right_ok = !needle.chars().all(is_ident) || !after.is_some_and(is_ident);
        if left_ok && right_ok {
            hits.push(pos);
        }
    }
    hits
}

const FORBIDDEN: [&str; 6] = ["extern crate", "alloc::", "Vec<", "Box<", "String", "std::"];

fn sources() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut v = Vec::new();
    for e in fs::read_dir(&dir).expect("read src") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "rs") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            v.push((name, fs::read_to_string(&p).expect("read source")));
        }
    }
    v.sort();
    v
}

#[test]
fn scanner_self_check() {
    let code =
        strip("let a = \"Vec<u8>\"; // Box<u8>\n/* String /* std:: */ */ FixedVec<u8, 2>; Vec<u8>");
    assert_eq!(find_tokens(&code, "Vec<").len(), 1, "{code:?}");
    assert!(find_tokens(&code, "Box<").is_empty());
    assert!(find_tokens(&code, "String").is_empty());
    assert!(find_tokens(&code, "std::").is_empty());
    assert_eq!(find_tokens("fn f(s: String) {}", "String").len(), 1);
    assert!(find_tokens("StringLike", "String").is_empty());
}

#[test]
fn core_source_has_no_heap_and_no_std_outside_tests() {
    let files = sources();
    assert!(files.len() >= 10, "found only {} source files", files.len());
    let mut problems = Vec::new();
    for (name, src) in &files {
        // Unit tests may use std: they must all be in a trailing module, so
        // that cutting at the first `#[cfg(test)]` drops nothing else.
        if let Some(p) = src.find("\n#[cfg(test)]") {
            let tail = &src[p + 1..];
            assert_eq!(
                tail.matches("#[cfg(test)]").count(),
                1,
                "{name}: more than one cfg(test) item; scan would be unsound"
            );
            assert!(
                tail.lines().nth(1).is_some_and(|l| l.starts_with("mod ")),
                "{name}: cfg(test) item is not a `mod`"
            );
        }
        let code = strip(production(src));
        for needle in FORBIDDEN {
            for pos in find_tokens(&code, needle) {
                let line = code[..pos].matches('\n').count() + 1;
                problems.push(format!("{name}:{line}: `{needle}` in production code"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));

    // The crate root declares the mode this scan relies on.
    let lib = &files.iter().find(|(n, _)| n == "lib.rs").expect("lib.rs").1;
    assert!(lib.contains("#![no_std]"));
    assert!(lib.contains("#![forbid(unsafe_code)]"));
}

// (c) size_of upper bounds -------------------------------------------------

/// Smallest backend: no outputs, nothing to commit.
struct NullBackend;

impl DisplayBackend for NullBackend {
    fn capabilities(&mut self, _caps: &mut Capabilities) {}
    fn check(&mut self, _f: &Frame<'_>, _p: &Plan) -> Result<(), BackendError> {
        Ok(())
    }
    fn commit(&mut self, _s: SubmissionId, _f: &Frame<'_>, _p: &Plan) -> Result<(), BackendError> {
        Ok(())
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        None
    }
}

fn bound<T>(name: &str, max: usize) {
    let n = core::mem::size_of::<T>();
    println!("size_of {name} = {n} bytes (bound {max})");
    assert!(n <= max, "{name} is {n} bytes, over the bound {max}");
    assert!(n > 0, "{name} is zero-sized");
}

#[test]
fn main_types_stay_under_size_bounds() {
    // Measured on x86_64: 920, 24, 9376, 7320, 16824 bytes.
    // Plan: 1544 before and 2160 after room for a second composition
    // (`docs/precomposition-q10-multi.md`, option B with MAX_COMPOSITIONS
    // = 2), measured on x86_64 2026-12-25; the bound moved from 2 KiB.
    bound::<Plan>("Plan", 3 * 1024);
    bound::<Frame<'static>>("Frame", 64);
    bound::<Capabilities>("Capabilities", 20 * 1024);
    bound::<Presentation>("Presentation", 16 * 1024);
    bound::<Engine<NullBackend>>("Engine<NullBackend>", 36 * 1024);
}

#[test]
fn engine_size_is_dominated_by_fixed_tables() {
    // The engine holds capabilities and presentation inline, nothing else of
    // note: it must not exceed their sum plus slack for the counters.
    let e = core::mem::size_of::<Engine<NullBackend>>();
    let sum = core::mem::size_of::<Capabilities>() + core::mem::size_of::<Presentation>();
    println!("Engine = {e}, Capabilities + Presentation = {sum}");
    assert!(e <= sum + 2048, "engine has {} bytes unaccounted", e - sum);
}

// In-flight transactions ----------------------------------------------------

#[test]
#[ignore = "gap: no explicit maximum for in-flight transactions; the bound is implicit (one pending submission per output, MAX_OUTPUTS in total). Owner decision: add a named limit or document the implicit one"]
fn in_flight_transactions_have_an_explicit_limit() {
    // Would read e.g. `composition_core::limits::MAX_IN_FLIGHT`. Not written
    // because the name and the value (per output or total) are a design
    // decision.
    panic!("no explicit in-flight limit exists");
}
