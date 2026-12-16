//! `replaced-gate` on a host with no DRM device: the harness's readiness
//! gate (`src/replaced_gate.rs`) under its provoking wrapper
//! (`src/provoked_backend.rs`), driven through the engine over
//! `composition-fake` set up like a DRM driver that refuses a second
//! commit while one is pending (`replace_pending == false`, `EBUSY`) and
//! has no fence source of its own (it does not wait for readiness). The
//! steps are the scenario's: a frame latched, a gated frame withdrawn by
//! the readiness timeout, one withdrawn by a declared failure, a last
//! frame latched. The trace is written by `composition-trace` and checked
//! by `drm-harness trace-check`.
//!
//! Nothing here touches a display; no hardware result follows from it.

#![forbid(unsafe_code)]
#![allow(dead_code)]

#[path = "../src/provoked_backend.rs"]
mod provoked_backend;
#[path = "../src/replaced_gate.rs"]
mod replaced_gate;

use std::path::PathBuf;
use std::process::Command;

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayBackend, DisplayEvent, Engine,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;
use composition_trace::{Clock, Header, LineTrace, Source};
use provoked_backend::Provoked;
use replaced_gate::{commit_gated, GateOutcome, Gated, GATE_TIMEOUT_MS};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const FIRST: BufferId = BufferId(1);
const GATED: BufferId = BufferId(2);
const LAST: BufferId = BufferId(3);

type Sink = LineTrace<String, fn() -> u64>;
type TestEngine = Engine<Provoked<Gated<FakeBackend>>, Sink>;

fn clock() -> u64 {
    0
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(31),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    // A DRM driver that refuses a second nonblocking commit.
    caps.replace_pending = false;
    caps
}

fn fake() -> &'static str {
    "fake"
}

/// The engine with the `hdr` line written, buffers 1..=3 ready and
/// buffer 1 latched, as the scenario has it after its first hold.
fn engine() -> TestEngine {
    let mut sink: Sink = LineTrace::new(String::new(), clock as fn() -> u64);
    sink.header(&Header {
        src: Source::Linux,
        clock: Clock::MonotonicNs,
        freq_hz: 1_000_000_000,
        t0: 0,
        at_unit: "ms",
        build: "test",
        board: fake(),
    })
    .unwrap();
    let backend = Provoked::new(Gated::new(FakeBackend::new(caps())));
    let mut engine = Engine::new(backend).with_trace(sink);
    for id in [FIRST, GATED, LAST] {
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: Size::new(640, 480),
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    }
    let shown = engine.present(&frame_of(&layers(FIRST))).unwrap();
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: shown
    }));
    engine
}

fn layers(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(buffer, FULL, FULL, 0)]
}

fn frame_of(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain(engine: &mut TestEngine) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn outcome(engine: &TestEngine, sub: SubmissionId, events: &[DisplayEvent]) -> GateOutcome {
    let gate: &Gated<FakeBackend> = engine.backend();
    GateOutcome::new(gate, sub, GATED, events)
}

/// The scenario's steps; returns the two gated submissions and the last.
fn run(engine: &mut TestEngine) -> (SubmissionId, SubmissionId, SubmissionId) {
    let commits = engine.backend().commit_count();

    // Timeout: the engine decides the drop from the time it is told.
    engine.set_readiness_timeout(Some(GATE_TIMEOUT_MS));
    engine.advance_time(10);
    let b = layers(GATED);
    let (timed, _) = commit_gated(engine, &frame_of(&b), GATED).unwrap();
    assert_eq!(
        engine.backend().commit_count(),
        commits,
        "held, not committed"
    );
    assert_eq!(engine.backend().pending(OUT), None);
    engine.advance_time(10 + GATE_TIMEOUT_MS - 1);
    let early = drain(engine);
    assert_eq!(outcome(engine, timed, &early), GateOutcome::Unseen);
    engine.advance_time(10 + GATE_TIMEOUT_MS);
    let events = drain(engine);
    assert_eq!(
        outcome(engine, timed, &events),
        GateOutcome::DroppedReplaced
    );
    engine.set_readiness_timeout(None);

    // Failure declared by the client.
    let (failed, token) = commit_gated(engine, &frame_of(&b), GATED).unwrap();
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.readiness_failed(token).unwrap(), 1);
    let events = drain(engine);
    assert_eq!(
        outcome(engine, failed, &events),
        GateOutcome::DroppedReplaced
    );
    assert_eq!(engine.backend().withdrawn(), &[timed, failed]);
    assert_eq!(engine.backend().commit_count(), commits, "never reached");

    // The display goes on: a normal frame latches, the first is released.
    let last = engine.present(&frame_of(&layers(LAST))).unwrap();
    assert_eq!(engine.backend().commit_count(), commits + 1);
    engine.backend_mut().vsync();
    let events = drain(engine);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: last
    }));
    assert!(events.contains(&DisplayEvent::Released { buffer: FIRST }));
    (timed, failed, last)
}

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("drm-harness-replaced-gate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn printed(stdout: &str, name: &str) -> Option<u64> {
    stdout.lines().find_map(|l| {
        let mut w = l.split_whitespace();
        (w.next() == Some("TRACE") && w.next() == Some(name)).then(|| w.next()?.parse().ok())?
    })
}

#[test]
fn the_gated_frame_is_dropped_as_replaced_and_trace_check_parses_it() {
    let mut engine = engine();
    let (timed, failed, last) = run(&mut engine);
    assert_eq!(engine.trace().failed(), 0, "no trace line failed to format");
    let text = engine.trace().writer().clone();
    for sub in [timed, failed] {
        let line = text
            .lines()
            .find(|l| l.contains("ev=dropped") && l.contains(&format!(" sub={} ", sub.0)))
            .unwrap_or_else(|| panic!("no dropped line for sub {}:\n{text}", sub.0));
        assert!(line.ends_with("reason=replaced"), "{line}");
        assert!(
            text.lines().any(|l| l.contains("ev=released")
                && l.contains(&format!("buf={} sub={}", GATED.0, sub.0))),
            "buffer {} released for sub {}:\n{text}",
            GATED.0,
            sub.0
        );
    }
    assert!(text
        .lines()
        .any(|l| l.contains("ev=latched") && l.contains(&format!(" sub={}", last.0))));

    let file = scratch("gate.trace");
    std::fs::write(&file, &text).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("trace-check")
        .arg(&file)
        .output()
        .expect("run drm-harness trace-check");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "trace-check failed: {}\n{stdout}",
        String::from_utf8_lossy(&out.stderr)
    );
    for (name, n) in [
        ("commit_ok", 4),
        ("commit_err", 0),
        ("latched", 2),
        ("released", 3),
        ("dropped", 2),
        ("dropped_replaced", 2),
        ("dropped_device_lost", 0),
    ] {
        assert_eq!(printed(&stdout, name), Some(n), "{name}:\n{stdout}");
    }
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn a_signalled_gate_token_lets_the_frame_through_to_latch() {
    let mut engine = engine();
    let commits = engine.backend().commit_count();
    let b = layers(GATED);
    let (sub, token) = commit_gated(&mut engine, &frame_of(&b), GATED).unwrap();
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.readiness_signalled(token), 1);
    assert_eq!(
        engine.backend().commit_count(),
        commits + 1,
        "committed now"
    );
    assert_eq!(engine.backend().late_error(), None);
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert_eq!(outcome(&engine, sub, &events), GateOutcome::Latched);
    assert!(engine.backend().withdrawn().is_empty());
}

#[test]
fn without_a_gate_token_the_wrapper_is_the_backend() {
    let mut engine = engine();
    assert!(!engine.backend().waits_for_readiness());
    let commits = engine.backend().commit_count();
    let sub = engine.present(&frame_of(&layers(GATED))).unwrap();
    assert_eq!(engine.backend().commit_count(), commits + 1);
    assert_eq!(engine.backend().pending(OUT), Some(sub));
    // The engine still refuses a second frame itself, as before.
    assert!(engine.present(&frame_of(&layers(LAST))).is_err());
    assert!(!engine.trace().writer().contains("ev=dropped"));
}

#[test]
fn help_lists_replaced_gate_and_provoke_is_refused_for_it() {
    let help = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .arg("--help")
        .output()
        .expect("run drm-harness --help");
    let text = String::from_utf8_lossy(&help.stdout);
    assert!(text
        .lines()
        .any(|l| l.split_whitespace().next() == Some("replaced-gate")));
    let out = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--provoke", "replaced", "replaced-gate"])
        .output()
        .expect("run drm-harness");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("two-planes"));
}
