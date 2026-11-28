//! The board test's scenes (`tests/board/am62p_r5f/src/scenes.c`) behind the
//! fake panel (`tests/board/am62p_r5f/host/fake_panel.c`) at other panel
//! sizes than the fake panel's own 96x48.
//!
//! Limit, found by reading the two C files: the panel size is not a -D
//! define or an environment variable. `fake_panel.c` fixes it in
//! `enum { WIDTH = 96, HEIGHT = 48 }` (a macro cannot replace an enumerator
//! name), and the size of the application buffers in
//! `app_mem[2][WIDTH * HEIGHT]`; `scenes.c` takes both from the driver.
//! `TEST_APP_MAX_WIDTH/HEIGHT` exist only in the Zephyr app's `main.c`.
//! So this test builds from a copy of `fake_panel.c` in the scratch
//! directory with those two declarations substituted (and fails loudly if
//! they are not found); the repository's files are not edited. The
//! application buffers get `TEST_APP_MAX_WIDTH * TEST_APP_MAX_HEIGHT`
//! pixels, as `main.c` declares them (1280x800 unless a case says
//! otherwise), which is what makes a larger panel refused by `scenes.c`.
//!
//! Host only: nothing here says anything about the board's panel.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FLAGS: [&str; 5] = ["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"];

/// `main.c`'s defaults for `TEST_APP_MAX_*`.
const DEFAULT_MAX: (u32, u32) = (1280, 800);

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn engine_include() -> PathBuf {
    backend_dir().join("../../crates/composition-ffi/include")
}

fn scratch_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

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

/// The engine's static library, built by a nested cargo in the same profile.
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
        "no static library at {}",
        library.display()
    );
    library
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

/// `fake_panel.c` with the panel size and the application buffers' size
/// substituted.
fn fake_panel_source(board: &Path, panel: (u32, u32), max: (u32, u32)) -> String {
    let text = std::fs::read_to_string(board.join("host/fake_panel.c")).unwrap();
    let size = "enum { WIDTH = 96, HEIGHT = 48 };";
    let memory = "static uint16_t app_mem[2][WIDTH * HEIGHT];";
    assert!(text.contains(size), "fake_panel.c no longer has: {size}");
    assert!(
        text.contains(memory),
        "fake_panel.c no longer has: {memory}"
    );
    text.replace(
        size,
        &format!("enum {{ WIDTH = {}, HEIGHT = {} }};", panel.0, panel.1),
    )
    .replace(
        memory,
        &format!("static uint16_t app_mem[2][{} * {}];", max.0, max.1),
    )
}

/// Builds and runs the scenes at `panel` with application buffers of `max`;
/// returns the exit success flag and the console.
fn scenes_at(name: &str, panel: (u32, u32), max: (u32, u32)) -> (bool, String) {
    let library = build_static_library();
    let board = backend_dir().join("../../tests/board/am62p_r5f");
    let dir = scratch_dir().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let panel_c = dir.join("fake_panel.c");
    std::fs::write(&panel_c, fake_panel_source(&board, panel, max)).unwrap();

    let program = dir.join("scenes");
    run(
        Command::new(compiler())
            .args(FLAGS)
            .arg("-I")
            .arg(engine_include())
            .arg("-I")
            .arg(backend_dir())
            .arg("-I")
            .arg(board.join("src"))
            .arg(backend_dir().join("ce_twoplane.c"))
            .arg(board.join("src/scenes.c"))
            .arg(&panel_c)
            .arg(&library)
            .args(["-lpthread", "-ldl", "-lm"])
            .arg("-o")
            .arg(&program),
        "the C compiler",
    );
    let output = Command::new(&program)
        .output()
        .unwrap_or_else(|e| panic!("cannot run the scenes: {e}"));
    let console = String::from_utf8_lossy(&output.stdout).into_owned();
    print!("{console}");
    (output.status.success(), console)
}

fn passes(name: &str, panel: (u32, u32), max: (u32, u32)) {
    let (ok, console) = scenes_at(name, panel, max);
    assert!(ok, "{console}");
    assert!(console.contains("RESULT PASS"), "{console}");
    let setup = format!("SETUP: panel {}x{},", panel.0, panel.1);
    assert!(console.contains(&setup), "{console}");
    for scene in 1..=8 {
        let prefix = format!("SCENE {scene} ");
        assert!(
            console.lines().any(|l| l.starts_with(&prefix)),
            "no SCENE {scene} line:\n{console}"
        );
    }
    assert_eq!(console.matches("SCENE ").count(), 8, "{console}");
    assert_eq!(console.matches("PANEL ").count(), 8, "{console}");
    assert!(!console.contains("unexpected"), "{console}");
}

#[test]
fn panel_800x480() {
    passes("panel_800x480", (800, 480), DEFAULT_MAX);
}

#[test]
fn panel_1280x800() {
    passes("panel_1280x800", (1280, 800), DEFAULT_MAX);
}

#[test]
fn panel_1920x1080_with_larger_buffers() {
    passes("panel_1920x1080_big", (1920, 1080), (1920, 1080));
}

#[test]
fn panel_larger_than_the_buffers_is_refused() {
    for (name, panel) in [
        ("panel_1920x1080_over", (1920, 1080)),
        ("panel_1281x800_over", (1281, 800)),
    ] {
        let (ok, console) = scenes_at(name, panel, DEFAULT_MAX);
        let refusal = format!("SETUP: panel {}x{} needs", panel.0, panel.1);
        assert!(!ok, "{console}");
        assert!(console.contains(&refusal), "{console}");
        assert!(!console.contains("RESULT PASS"), "{console}");
        assert_eq!(console.matches("SCENE ").count(), 0, "{console}");
        assert_eq!(console.matches("PANEL ").count(), 0, "{console}");
    }
}
