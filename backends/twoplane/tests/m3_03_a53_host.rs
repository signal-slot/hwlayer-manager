//! HOST SIMULATION of M3-03 with the producer on the A53
//! (`docs/m3-03-a53-producer-design.md` §10 step 1): the R5F side of
//! `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c` with a producer driven
//! through the rings of `tests/board/am62p_r5f_m3_03_a53/m3_shared.h`, and a
//! separate producer process that maps the same shared memory file, draws
//! the application pixels into it and drives the protocol. This is NOT a
//! board result. Nothing here ran on an AM62P, a DSS, an R5F or an A53; the
//! panel is the fake of `tests/board/am62p_r5f/host/fake_panel.c` with a fake
//! clock, and the "section" is a file under this test's own temporary
//! directory. It shows the protocol and the scene logic, and claims nothing
//! about caches, memory ordering or timing.
//!
//! Cases: scene a53-9d (the producer killed with SIGKILL after GRANT while
//! drawing, after DONE before SUBMIT and after PRESENTED, then a new producer
//! process with HELLO; plus three bad ring entries) and scene a53-10-free
//! (the producer submits at its own times; an empty phase bin is
//! INCONCLUSIVE, not FAIL). The C programs are compiled with the system C
//! compiler together with `ce_twoplane.c` and the engine's static library,
//! as in `m3_03_host.rs`, and need POSIX (`fork`, `mmap`): Linux.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::OnceLock;

const FLAGS: [&str; 6] = [
    "-std=c11",
    "-Wall",
    "-Wextra",
    "-Werror",
    "-pedantic",
    "-D_POSIX_C_SOURCE=200809L",
];

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_dir() -> PathBuf {
    backend_dir().join("../..")
}

fn app_dir() -> PathBuf {
    repo_dir().join("tests/board/am62p_r5f_m3_03_a53")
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

/// The first `libcomposition_engine.a` named in cargo's JSON messages.
fn static_library_in(messages: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter_map(|line| line.split_once("\"filenames\":["))
        .flat_map(|(_, rest)| {
            let list = rest.split_once(']').map_or(rest, |(list, _)| list);
            list.split('"')
                .skip(1)
                .step_by(2)
                .map(PathBuf::from)
                .collect::<Vec<_>>()
        })
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "libcomposition_engine.a")
        })
}

fn build_static_library() -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--lib", "-p", "composition-ffi-staticlib"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(backend_dir());
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let output = run(&mut build, "cargo build of the static library");
    let messages = String::from_utf8_lossy(&output.stdout);
    let library = static_library_in(&messages)
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "no static library at {}",
        library.display()
    );
    library
}

/// The run's console and whether the R5F program exited with 0.
struct Run {
    console: String,
    success: bool,
}

/// Builds both programs and runs the simulation once for all the tests of
/// this file.
fn simulation() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let library = build_static_library();
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("m3_03_a53");
        std::fs::create_dir_all(&work).unwrap();
        let r5f = work.join("m3_a53_host");
        let producer = work.join("m3_a53_producer");
        let repo = repo_dir();
        let app = app_dir();
        run(
            Command::new(compiler())
                .args(FLAGS)
                .arg("-I")
                .arg(repo.join("crates/composition-ffi/include"))
                .arg("-I")
                .arg(backend_dir())
                .arg("-I")
                .arg(repo.join("tests/board/am62p_r5f/src"))
                .arg("-I")
                .arg(repo.join("tests/board/am62p_r5f/host"))
                .arg("-I")
                .arg(repo.join("tests/board/am62p_r5f_m3_03/src"))
                .arg("-I")
                .arg(&app)
                .arg(app.join("host/m3_a53_host.c"))
                .arg(app.join("m3_a53_r5f.c"))
                .arg(repo.join("tests/board/am62p_r5f/src/scenes.c"))
                .arg(backend_dir().join("ce_twoplane.c"))
                .arg(&library)
                .args(["-lpthread", "-ldl", "-lm"])
                .arg("-o")
                .arg(&r5f),
            "the C compiler (R5F side)",
        );
        run(
            Command::new(compiler())
                .args(FLAGS)
                .arg("-I")
                .arg(&app)
                .arg(app.join("host/m3_a53_producer.c"))
                .arg("-o")
                .arg(&producer),
            "the C compiler (producer)",
        );
        let output = Command::new(&r5f)
            .arg(&work)
            .arg(&producer)
            .output()
            .unwrap_or_else(|e| panic!("cannot run the simulation: {e}"));
        let console = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Run {
            console,
            success: output.status.success(),
        }
    })
}

/// The one `SCENE` line that starts with `prefix` (the scene's name and a
/// colon).
fn scene_line<'a>(console: &'a str, prefix: &str) -> &'a str {
    let lines: Vec<&str> = console
        .lines()
        .filter(|line| line.starts_with(prefix))
        .collect();
    assert_eq!(lines.len(), 1, "one line {prefix}:\n{console}");
    lines[0]
}

fn assert_ok(prefix: &str) {
    let run = simulation();
    let line = scene_line(&run.console, prefix);
    assert!(line.ends_with(": ok"), "{line}\n{}", run.console);
}

/// 9d, kill point 1: SIGKILL after GRANT while the producer draws. The
/// half-drawn buffer is refused by `ce_present`, STALE comes on the
/// threshold's vsync, the safety layer and the last frame stay, and the new
/// producer is granted the WRITABLE buffer again and presents it whole.
#[test]
fn a53_9d_killed_after_grant() {
    for part in [
        "grant-present",
        "grant-stale",
        "grant-safety",
        "grant-hello",
        "grant-restart",
        "grant",
    ] {
        assert_ok(&format!("SCENE 9 a53-9d-{part}:"));
    }
    let console = &simulation().console;
    assert!(
        console.contains("REGRANT: buffer 2 left WRITABLE by epoch 1, granted again in epoch 2")
    );
}

/// 9d, kill point 2: SIGKILL after DONE, before SUBMIT. Nothing is presented
/// without a SUBMIT; the READY buffer goes to the new producer.
#[test]
fn a53_9d_killed_after_done() {
    for part in [
        "done-stale",
        "done-safety",
        "done-hello",
        "done-restart",
        "done",
    ] {
        assert_ok(&format!("SCENE 9 a53-9d-{part}:"));
    }
}

/// 9d, kill point 3: SIGKILL after PRESENTED. The SCANNING buffer stays the
/// R5F's until RELEASED: refused before, granted after.
#[test]
fn a53_9d_killed_after_presented() {
    for part in [
        "presented-stale",
        "presented-safety",
        "presented-hello",
        "presented-restart",
        "presented-released",
        "presented",
    ] {
        assert_ok(&format!("SCENE 9 a53-9d-{part}:"));
    }
}

/// 9d: every HELLO is answered with RESET(epoch + 1), and the three
/// restarts come after STALE; three bad entries are BADCMD and reach no
/// engine call.
#[test]
fn a53_9d_reset_and_bad_entries() {
    let console = &simulation().console;
    for epoch in 1..=5 {
        assert!(
            console.contains(&format!("RESET: epoch {epoch} at HELLO")),
            "{console}"
        );
    }
    assert_eq!(console.matches("STALE: a53_beat").count(), 3, "{console}");
    assert_eq!(console.matches("BADCMD: ").count(), 3, "{console}");
    assert_ok("SCENE 9 a53-9d-badcmd:");
}

/// 10-free: the producer submits at its own times; every submission ends
/// once; coverage is a result, so an empty bin makes the line INCONCLUSIVE
/// and never FAIL.
#[test]
fn a53_10_free() {
    let run = simulation();
    let line = scene_line(&run.console, "SCENE 10 a53-10-free:");
    assert!(
        line.ends_with(": ok") || line.contains(": INCONCLUSIVE"),
        "{line}\n{}",
        run.console
    );
    assert_eq!(
        run.console.matches("FREE 10 bin ").count(),
        8,
        "{}",
        run.console
    );
}

/// One final RESULT PASS line, every hold judged right by the fake panel,
/// no FAIL anywhere, no producer left running, exit status 0.
#[test]
fn a53_result_pass() {
    let run = simulation();
    let results: Vec<&str> = run
        .console
        .lines()
        .filter(|line| line.starts_with("RESULT "))
        .collect();
    assert_eq!(results.len(), 1, "{}", run.console);
    assert!(results[0].starts_with("RESULT PASS"), "{}", run.console);
    assert!(!run.console.contains("FAIL"), "{}", run.console);
    assert!(
        run.console
            .contains("PANEL 10 a53-10-free: every pixel as expected"),
        "{}",
        run.console
    );
    assert!(
        run.console.contains("producer left running no"),
        "{}",
        run.console
    );
    assert!(run.success, "{}", run.console);
}
