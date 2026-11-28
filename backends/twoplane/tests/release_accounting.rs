//! Buffer releases against commits and latches, scene by scene, for the eight
//! board scenes (`tests/board/am62p_r5f/src/scenes.c`) behind the fake panel
//! (`tests/board/am62p_r5f/host/fake_panel.c`).
//!
//! Host reference only, not a board result. The scenes and the fake panel are
//! built unchanged. A small C runner includes the fake panel (its `main`
//! renamed) to read the panel's registers, and taps the engine's C API with the
//! linker's `--wrap` for `ce_present` and `ce_poll_event`, so the program
//! prints what the scenes themselves consume: every frame handed over, every
//! event, and the screen at that moment. The checks below read that trace.
//!
//! Checked, for each scene and over the whole run:
//! 1. Releases against commits and latches (the table in `EXPECTED`).
//! 2. No buffer is released twice: a release needs a frame that handed the
//!    buffer over and no release since.
//! 3. No buffer is released while it is on screen (in the panel's active
//!    registers when the event is taken).
//! 4. The safety buffer on screen is never released, and the foreign safety
//!    buffer of scene 8 (refused, never handed over) is never released.
//!
//! "Pinned" below marks current behaviour, not a requirement.

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

/// The tap and the entry point. `panel_main` is the fake panel's `main`.
const RUNNER: &str = r#"
#define main panel_main
#include "fake_panel.c"
#undef main

#include <composition_engine.h>

ce_status __real_ce_present(ce_engine *, const ce_frame *, uint64_t *, ce_error_info *);
int32_t __real_ce_poll_event(ce_engine *, ce_event *);

static unsigned scene_now(void) { return held + 1; }

/* ids as in scenes.c: 10, 11 the driver's safety buffers (A at safety_mem[0]),
 * 1, 2 the application buffers, 12 the foreign safety buffer. */
static int on_screen(uint32_t id)
{
	switch (id) {
	case 10: return active.safety == 0;
	case 11: return active.safety == 1;
	case 1: return active.app_on && active.app.pa == (uintptr_t)app_mem[0];
	case 2: return active.app_on && active.app.pa == (uintptr_t)app_mem[1];
	default: return 0;
	}
}

ce_status __wrap_ce_present(ce_engine *e, const ce_frame *f, uint64_t *sub, ce_error_info *info)
{
	/* the state at the start of a scene is the end of the previous one */
	printf("T %u %u %u\n", scene_now(), (unsigned)commits, (unsigned)latched);
	ce_status st = __real_ce_present(e, f, sub, info);
	printf("P %u %d %u %u", scene_now(), (int)st, (unsigned)commits, (unsigned)latched);
	for (size_t i = 0; i < f->layer_count; i++) printf(" %u", (unsigned)f->layers[i].buffer);
	printf("\n");
	return st;
}

int32_t __wrap_ce_poll_event(ce_engine *e, ce_event *ev)
{
	int32_t rc = __real_ce_poll_event(e, ev);
	if (rc == 1) {
		printf("E %u %d %u %u %d %u %u\n", scene_now(), (int)ev->kind,
		       (unsigned)ev->buffer, (unsigned)ev->submission,
		       ev->kind == CE_EVENT_RELEASED ? on_screen(ev->buffer) : -1,
		       (unsigned)commits, (unsigned)latched);
	}
	return rc;
}

int main(void)
{
	int rc = panel_main();
	printf("T %u %u %u\n", scene_now(), (unsigned)commits, (unsigned)latched);
	printf("END %d\n", rc);
	return rc;
}
"#;

fn backend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(command: &mut Command, what: &str) -> std::process::Output {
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

/// The engine's static library, built by a nested cargo (see `tests/twoplane.rs`).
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
        .find_map(|line| {
            let end = line.find("libcomposition_engine.a")? + "libcomposition_engine.a".len();
            let start = line[..end].rfind('"')? + 1;
            Some(PathBuf::from(&line[start..end]))
        })
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "no static library at {}",
        library.display()
    );
    library
}

/// The runner's trace, built and run once for the three tests.
fn trace() -> &'static str {
    static TRACE: OnceLock<String> = OnceLock::new();
    TRACE.get_or_init(build_and_run)
}

fn build_and_run() -> String {
    let library = build_static_library();
    let board = backend_dir().join("../../tests/board/am62p_r5f");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join("release_accounting_runner.c");
    std::fs::write(&source, RUNNER).unwrap();
    let program = dir.join("release_accounting_runner");
    run(
        Command::new(std::env::var("CC").unwrap_or_else(|_| "cc".into()))
            .args(["-std=c11", "-Wall", "-Wextra", "-Werror"])
            .arg("-I")
            .arg(backend_dir().join("../../crates/composition-ffi/include"))
            .arg("-I")
            .arg(backend_dir())
            .arg("-I")
            .arg(board.join("src"))
            .arg("-I")
            .arg(board.join("host"))
            .arg(&source)
            .arg(board.join("src/scenes.c"))
            .arg(backend_dir().join("ce_twoplane.c"))
            .arg(&library)
            .args([
                "-Wl,--wrap=ce_present",
                "-Wl,--wrap=ce_poll_event",
                "-lpthread",
                "-ldl",
                "-lm",
            ])
            .arg("-o")
            .arg(&program),
        "the C compiler",
    );
    let output = run(&mut Command::new(&program), "the board scenes on the host");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

// Buffer ids, as in scenes.c.
const APP_1: u32 = 1;
const APP_2: u32 = 2;
const SAFETY_A: u32 = 10;
const SAFETY_B: u32 = 11;
const FOREIGN: u32 = 12;

/// One scene as the checks expect it.
struct Expected {
    /// Commits the driver counted for the scene's `ce_present`.
    commits: u32,
    /// Whether `ce_present` returned CE_OK (otherwise it was refused).
    accepted: bool,
    /// The buffers released while the scene was presented, in order.
    released: &'static [u32],
}

/// Pinned: the releases of the current engine and backend, scene 1 to 8.
///
/// - Scene 1 releases nothing: the buffer the plane scanned at start-up
///   (SAFETY_A) was never handed over, so it is not released when B replaces it.
/// - Scene 2 releases SAFETY_B, a safety buffer: the engine reports a
///   superseded safety buffer like any other once its successor is latched.
///   Scene 4 releases SAFETY_A the same way. The buffer on screen is never the
///   one released.
/// - Scene 3 releases APP_1 (replaced by APP_2), scene 5 releases APP_2 (the
///   application plane goes off).
/// - Refused scenes (6, 7, 8) write nothing, latch nothing and release nothing.
const EXPECTED: [Expected; 8] = [
    Expected {
        commits: 1,
        accepted: true,
        released: &[],
    },
    Expected {
        commits: 3,
        accepted: true,
        released: &[SAFETY_B],
    },
    Expected {
        commits: 1,
        accepted: true,
        released: &[APP_1],
    },
    Expected {
        commits: 1,
        accepted: true,
        released: &[SAFETY_A],
    },
    Expected {
        commits: 1,
        accepted: true,
        released: &[APP_2],
    },
    Expected {
        commits: 0,
        accepted: false,
        released: &[],
    },
    Expected {
        commits: 0,
        accepted: false,
        released: &[],
    },
    Expected {
        commits: 0,
        accepted: false,
        released: &[],
    },
];

#[derive(Default, Clone)]
struct Scene {
    /// Commit and latched counts at the start of the scene's ce_present.
    commits_before: u32,
    latched_before: u32,
    status: Option<i32>,
    /// The commit count right after ce_present returned.
    commits_after_present: u32,
    layers: Vec<u32>,
    presented: u32,
    released: Vec<u32>,
}

struct Run {
    scenes: Vec<Scene>,
    /// (scene, buffer, on screen) for every release.
    releases: Vec<(usize, u32, bool)>,
    /// Releases of a buffer that was not held, and unexpected events.
    problems: Vec<String>,
    /// Commit and latched counts at the end.
    end: (u32, u32),
}

fn parse(trace: &str) -> Run {
    let mut scenes = vec![Scene::default(); 8];
    let mut releases = Vec::new();
    let mut problems = Vec::new();
    // Handed over by an accepted frame and not released since.
    let mut held: Vec<u32> = Vec::new();
    let mut end = (0, 0);
    for line in trace.lines() {
        let mut f = line.split_whitespace();
        let tag = f.next().unwrap_or("");
        let n: Vec<i64> = f.filter_map(|x| x.parse().ok()).collect();
        match tag {
            "T" if (1..=8).contains(&n[0]) => {
                let s = &mut scenes[n[0] as usize - 1];
                s.commits_before = n[1] as u32;
                s.latched_before = n[2] as u32;
            }
            "T" => end = (n[1] as u32, n[2] as u32),
            "P" => {
                let s = &mut scenes[n[0] as usize - 1];
                s.status = Some(n[1] as i32);
                s.commits_after_present = n[2] as u32;
                s.layers = n[4..].iter().map(|&x| x as u32).collect();
                if n[1] == 0 {
                    for &b in &s.layers {
                        if !held.contains(&b) {
                            held.push(b);
                        }
                    }
                }
            }
            "E" => {
                let (scene, kind, buffer) = (n[0] as usize, n[1], n[2] as u32);
                let s = &mut scenes[scene - 1];
                match kind {
                    0 => s.presented += 1,
                    2 => {
                        s.released.push(buffer);
                        releases.push((scene, buffer, n[4] == 1));
                        match held.iter().position(|&b| b == buffer) {
                            Some(i) => {
                                held.remove(i);
                            }
                            None => problems.push(format!(
                                "scene {scene}: buffer {buffer} released but not held \
                                 (twice, or never handed over)"
                            )),
                        }
                    }
                    other => problems.push(format!("scene {scene}: unexpected event kind {other}")),
                }
            }
            _ => {}
        }
    }
    Run {
        scenes,
        releases,
        problems,
        end,
    }
}

#[test]
fn releases_match_commits_and_latches_per_scene() {
    let text = trace();
    print!("{text}");
    assert!(text.contains("END 0"), "the scenes did not pass:\n{text}");
    let run = parse(text);
    assert!(run.problems.is_empty(), "{:?}\n{text}", run.problems);

    // The start of scene n+1 is the end of scene n (every scene holds, and a
    // hold starts frames until the panel has latched what was written).
    let after: Vec<(u32, u32)> = (0..8)
        .map(|i| {
            if i < 7 {
                (
                    run.scenes[i + 1].commits_before,
                    run.scenes[i + 1].latched_before,
                )
            } else {
                run.end
            }
        })
        .collect();

    for (i, (want, s)) in EXPECTED.iter().zip(&run.scenes).enumerate() {
        let n = i + 1;
        let (commits_end, latched_end) = after[i];
        let written = commits_end - s.commits_before;
        let latched = latched_end - s.latched_before;
        assert_eq!(
            s.status == Some(0),
            want.accepted,
            "scene {n} status\n{text}"
        );
        // Commits written by this scene's ce_present, and nothing after it.
        assert_eq!(written, want.commits, "scene {n} commits\n{text}");
        assert_eq!(
            s.commits_after_present - s.commits_before,
            want.commits,
            "scene {n}: commits written inside ce_present\n{text}"
        );
        // Every commit is latched by the end of the scene, none more.
        assert_eq!(
            latched, written,
            "scene {n}: latched against commits\n{text}"
        );
        assert_eq!(
            latched_end, commits_end,
            "scene {n}: latched count at the end"
        );
        // Releases, as listed, and against the latches.
        assert_eq!(s.released, want.released, "scene {n} releases\n{text}");
        if latched == 0 {
            // Refused scenes: nothing latched, so nothing is presented or
            // released.
            assert!(s.released.is_empty(), "scene {n}: release without a latch");
            assert_eq!(s.presented, 0, "scene {n}: presented without a latch");
        } else {
            // Pinned: an accepted scene is presented once however many
            // register writes it took (scene 2 wrote three), and releases at
            // most one buffer: each frame supersedes at most one earlier one.
            assert_eq!(s.presented, 1, "scene {n} presented events");
            assert!(
                s.released.len() <= 1,
                "scene {n}: more releases than frames"
            );
        }
    }

    // Over the whole run: commits 1+3+1+1+1, latched the same, four releases.
    // The buffers still held at the end are those on screen.
    assert_eq!(run.end.0, 7, "total commits\n{text}");
    assert_eq!(run.end.1, run.end.0, "total latched against commits");
    let total: usize = run.scenes.iter().map(|s| s.released.len()).sum();
    assert_eq!(total, 4, "total releases\n{text}");
}

#[test]
fn no_buffer_is_released_twice_or_while_on_screen() {
    let text = trace();
    let run = parse(text);
    assert!(run.problems.is_empty(), "{:?}\n{text}", run.problems);
    assert_eq!(run.releases.len(), 4, "{text}");
    for &(scene, buffer, on_screen) in &run.releases {
        assert!(
            !on_screen,
            "scene {scene}: buffer {buffer} released while on screen\n{text}"
        );
    }
    // `parse` already rejects a release without a hand-over since the last
    // release. Pinned: in these scenes no buffer is released more than once at
    // all, because each is handed over again only after its release is taken.
    let mut seen: Vec<u32> = Vec::new();
    for &(_, buffer, _) in &run.releases {
        assert!(
            !seen.contains(&buffer),
            "buffer {buffer} released twice\n{text}"
        );
        seen.push(buffer);
    }
}

#[test]
fn the_safety_buffer_on_screen_and_the_foreign_buffer_are_never_released() {
    let text = trace();
    let run = parse(text);
    // Pinned (a surprise against "the safety buffer is never released to the
    // application"): superseded safety buffers ARE reported released, as
    // scenes.c expects (scene 2 "B is released"). What is never released is
    // the safety buffer on screen: after SAFETY_B goes (scene 2) the panel
    // scans A; after SAFETY_A goes (scene 4), B. Checked per event above.
    let safety: Vec<(usize, u32)> = run
        .releases
        .iter()
        .filter(|r| r.1 == SAFETY_A || r.1 == SAFETY_B)
        .map(|r| (r.0, r.1))
        .collect();
    assert_eq!(safety, [(2, SAFETY_B), (4, SAFETY_A)], "{text}");
    // The foreign buffer was offered in scene 8 and refused: never handed over,
    // never released.
    assert!(run.releases.iter().all(|r| r.1 != FOREIGN), "{text}");
    assert_eq!(run.scenes[7].status.map(|s| s != 0), Some(true), "{text}");
    assert_eq!(run.scenes[7].layers, [FOREIGN]);
}
