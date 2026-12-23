//! Pins the current repository tree against SoW §12 "Repository structure
//! (proposal)". Host only, std only, no hardware claim.
//!
//! Mapping of assertions to §12 bullets:
//!
//! - `crates_proposed_and_present`: `crates/composition-core`,
//!   `composition-drm` and `composition-ffi` are proposed and exist.
//! - `crates_proposed_but_absent`: `composition-backend-api`,
//!   `composition-dlmclient`, `composition-imx95` and `composition-am62p`
//!   are proposed and do not exist as directories under `crates/`.
//! - `crates_extra_beyond_proposal`: the real `crates/` set also holds
//!   `composition-fake`, `composition-fd`, `composition-ffi-staticlib` and
//!   `composition-trace`, and `backends/twoplane` exists.
//! - `proposed_examples_absent`: the four proposed `examples/*` directories
//!   do not exist (only `examples/c` does).
//! - `proposed_tests_dirs_absent`: `tests/scenarios`, `tests/planner` and
//!   `tests/presentation` do not exist (the real top-level `tests/` holds
//!   `board`, `fixtures`, `qemu` and `zephyr`; `fixtures` holds the synthetic
//!   pages for `scripts/check-coexistence-page.sh`).
//! - `docs_proposed`: `docs/architecture.md`, `platform-capabilities.md`,
//!   `buffer-lifecycle.md`, `agl-integration.md` and `validation.md` all
//!   exist.
//!
//! When the tree changes on purpose, this test and the matching row of
//! `docs/sow-architecture-audit.md` change together.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn is_dir(rel: &str) -> bool {
    root().join(rel).is_dir()
}

fn is_file(rel: &str) -> bool {
    root().join(rel).is_file()
}

fn subdirs(rel: &str) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(root().join(rel))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn crates_proposed_and_present() {
    for c in ["composition-core", "composition-drm", "composition-ffi"] {
        assert!(is_dir(&format!("crates/{c}")), "{c} missing");
        assert!(is_file(&format!("crates/{c}/Cargo.toml")), "{c} manifest");
    }
}

#[test]
fn crates_proposed_but_absent() {
    for c in [
        "composition-backend-api",
        "composition-dlmclient",
        "composition-imx95",
        "composition-am62p",
    ] {
        assert!(!is_dir(&format!("crates/{c}")), "{c} now exists");
    }
}

#[test]
fn crates_extra_beyond_proposal() {
    assert_eq!(
        subdirs("crates"),
        [
            "composition-blend",
            "composition-core",
            "composition-dmabuf",
            "composition-drm",
            "composition-fake",
            "composition-fd",
            "composition-ffi",
            "composition-ffi-staticlib",
            "composition-trace",
        ]
    );
    assert!(is_dir("backends/twoplane"));
}

#[test]
fn proposed_examples_absent() {
    for e in [
        "imx95-drm-leased-output",
        "imx95-zephyr",
        "am62p-zephyr",
        "host-simulator",
    ] {
        assert!(!is_dir(&format!("examples/{e}")), "examples/{e} now exists");
    }
    assert!(is_dir("examples/c"));
}

#[test]
fn proposed_tests_dirs_absent() {
    for t in ["scenarios", "planner", "presentation"] {
        assert!(!is_dir(&format!("tests/{t}")), "tests/{t} now exists");
    }
    assert_eq!(subdirs("tests"), ["board", "fixtures", "qemu", "zephyr"]);
}

#[test]
fn docs_proposed() {
    for d in [
        "architecture.md",
        "platform-capabilities.md",
        "buffer-lifecycle.md",
        "agl-integration.md",
        "validation.md",
    ] {
        assert!(is_file(&format!("docs/{d}")), "docs/{d} missing");
    }
}
