//! The two-plane backend (`ce_twoplane.c`) as a backend that waits for
//! readiness tokens: `ce_twoplane_readiness_ops` registered with
//! `ce_set_readiness_ops`, the flag table set by `ce_twoplane_token_ready`.
//!
//! Built like `tests/twoplane.rs`: the system C compiler, the backend behind
//! the fake driver of `tests/c/twoplane_readiness_test.c` and the static
//! library of the engine, driven through the engine's C API. Each test runs
//! one case of that program, which asserts on the fake driver's write log:
//! no register write for a frame still waiting on its token, and none from
//! interrupt context (the vsync callback, or the producer's DMA-done
//! interrupt around `ce_twoplane_token_ready`).

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::OnceLock;

const FLAGS: [&str; 5] = ["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"];

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn engine_include() -> PathBuf {
    backend_dir().join("../../crates/composition-ffi/include")
}

fn compiler() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".into())
}

fn run(command: &mut Command, what: &str) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("cannot run {what}: {e}"));
    assert!(
        output.status.success(),
        "{what} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// The path of the engine's static library, from Cargo's JSON messages (as
/// `tests/twoplane.rs` finds it: the target layout is not a stable
/// interface).
fn build_static_library() -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--lib", "-p", "composition-ffi-staticlib"])
        .arg("--message-format=json")
        .current_dir(backend_dir());
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let output = run(&mut build, "cargo build of the static library");
    let messages = String::from_utf8_lossy(&output.stdout);
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .flat_map(|line| line.split('"'))
        .find(|piece| piece.ends_with("libcomposition_engine.a"))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "static library not found at {}",
        library.display()
    );
    library
}

/// The test program, built once for every case.
fn program() -> &'static PathBuf {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let library = build_static_library();
        let program =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("composition_twoplane_readiness");
        run(
            Command::new(compiler())
                .args(FLAGS)
                .arg("-I")
                .arg(engine_include())
                .arg("-I")
                .arg(backend_dir())
                .arg(backend_dir().join("ce_twoplane.c"))
                .arg(backend_dir().join("tests/c/twoplane_readiness_test.c"))
                .arg(&library)
                // What the Rust standard library needs on Linux.
                .args(["-lpthread", "-ldl", "-lm"])
                .arg("-o")
                .arg(&program),
            "the C compiler",
        );
        program
    })
}

fn case(name: &str) {
    let output = run(Command::new(program()).arg(name), name);
    let stdout = String::from_utf8_lossy(&output.stdout);
    print!("{stdout}");
    assert!(stdout.contains(&format!("ok {name}")), "{stdout}");
}

/// A token pending, then its flag set from the simulated DMA-done
/// interrupt, then the engine's poll: the planes are written on the
/// engine's thread, then the frame is presented.
#[test]
fn ready() {
    case("ready");
}

/// `ce_set_readiness_timeout` and `ce_advance_time`: the held frame is
/// dropped without a register write, and the old frame stays on screen.
#[test]
fn never_ready() {
    case("never_ready");
}

/// `ce_readiness_failed`: the held frame is dropped without a register
/// write.
#[test]
fn failed() {
    case("failed");
}

/// The same token value for a later frame after the first was released:
/// the slot starts unset, and the flag of the first use does not let the
/// new frame through.
#[test]
fn token_reused_after_release() {
    case("token_reused_after_release");
}

/// The flag set, then `ce_readiness_failed` before any poll: the engine's
/// own poll writes the frame, the engine drops it, and the backend never
/// reports its latch and writes the planes back.
#[test]
fn failed_after_flag_set() {
    case("failed_after_flag_set");
}
