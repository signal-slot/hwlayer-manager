//! Readiness (docs/sync-fences.md §3.1, §5) across the commit and
//! presentation modes of the fake backend. Host tests only.
//!
//! The mode matrix is: backend waits for readiness or not, `replace_pending`
//! on or off (single outstanding commit versus replaceable pending commit),
//! and when the vertical blank meets the commit: later, right after the
//! commit, or inside the next commit. Each cell shows that a pending token
//! never reaches the screen, that a signalled one does, and in which order
//! the events come. The busy case is in `readiness_busy.rs` and the base
//! event order in `readiness_events.rs`; they are not repeated here.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const PRIMARY: PlaneId = PlaneId(1);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const T: ReadyToken = ReadyToken(41);

/// When the vertical blank meets a commit.
#[derive(Clone, Copy, Debug)]
enum Blank {
    /// A later, separate `vsync()`.
    Later,
    /// Right after the commit, before it returns to the engine.
    AfterCommit,
}

const BLANKS: [Blank; 2] = [Blank::Later, Blank::AfterCommit];
const BOOLS: [bool; 2] = [false, true];

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PRIMARY,
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine(waits: bool, replace_pending: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(replace_pending));
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in [A, B, C] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine
}

fn show(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

/// Presents `buffer`, with the blank arranged as `blank` says.
fn show_with(
    engine: &mut Engine<FakeBackend>,
    buffer: BufferId,
    blank: Blank,
) -> Result<SubmissionId, Error> {
    if matches!(blank, Blank::AfterCommit) {
        engine.backend_mut().vsync_after_next_commit();
    }
    show(engine, buffer)
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn shown(engine: &Engine<FakeBackend>) -> Option<BufferId> {
    engine
        .backend()
        .scanout(OUT)
        .and_then(|planes| planes.first())
        .map(|p| p.buffer)
}

/// B, finished plainly, on screen.
fn with_b_on_screen(engine: &mut Engine<FakeBackend>) {
    engine.finish_write(B).unwrap();
    let sub = show(engine, B).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(engine), [presented(sub)]);
    assert_eq!(shown(engine), Some(B));
}

#[test]
fn present_modes_pending_readiness_never_reaches_the_screen() {
    for waits in BOOLS {
        for replace in BOOLS {
            for blank in BLANKS {
                let ctx = format!("waits={waits} replace={replace} blank={blank:?}");
                let mut e = engine(waits, replace);
                with_b_on_screen(&mut e);
                e.finish_write_pending(A, T).unwrap();
                let result = show_with(&mut e, A, blank);
                if waits {
                    // Accepted and held by the backend, never latched.
                    result.unwrap_or_else(|err| panic!("{ctx}: {err:?}"));
                    for _ in 0..3 {
                        e.backend_mut().vsync();
                    }
                    assert_eq!(e.backend().waiting_tokens(OUT), [T], "{ctx}");
                } else {
                    // Refused by the engine before any commit.
                    assert_eq!(
                        result,
                        Err(Error::Present(PresentError::BufferNotReady(A))),
                        "{ctx}"
                    );
                    let commits = e.backend().commit_count();
                    e.backend_mut().vsync();
                    assert_eq!(e.backend().commit_count(), commits, "{ctx}");
                }
                assert!(drain(&mut e).is_empty(), "{ctx}: no event for pending A");
                assert_eq!(shown(&e), Some(B), "{ctx}: A must not be scanned out");
            }
        }
    }
}

#[test]
fn present_modes_signalled_readiness_presents_in_event_order() {
    for waits in BOOLS {
        for replace in BOOLS {
            for blank in BLANKS {
                let ctx = format!("waits={waits} replace={replace} blank={blank:?}");
                let mut e = engine(waits, replace);
                with_b_on_screen(&mut e);
                e.finish_write_pending(A, T).unwrap();
                assert_eq!(e.readiness_signalled(T), 1, "{ctx}");
                let sub = show_with(&mut e, A, blank).unwrap();
                if matches!(blank, Blank::Later) {
                    // Nothing before the blank: submitted, not yet latched.
                    assert!(drain(&mut e).is_empty(), "{ctx}");
                    assert_eq!(shown(&e), Some(B), "{ctx}");
                    e.backend_mut().vsync();
                }
                // Latched first, then the replaced buffer is released.
                assert_eq!(drain(&mut e), [presented(sub), released(B)], "{ctx}");
                assert_eq!(shown(&e), Some(A), "{ctx}");
                assert_eq!(e.readiness(A), None, "{ctx}");
            }
        }
    }
}

#[test]
fn present_modes_waiting_backend_latches_only_after_its_own_signal() {
    for replace in BOOLS {
        for blank in BLANKS {
            let ctx = format!("replace={replace} blank={blank:?}");
            let mut e = engine(true, replace);
            with_b_on_screen(&mut e);
            e.finish_write_pending(A, T).unwrap();
            let sub = show_with(&mut e, A, blank).unwrap();
            // The blank that came with the commit (or comes now) skips it.
            e.backend_mut().vsync();
            assert!(drain(&mut e).is_empty(), "{ctx}");
            assert_eq!(shown(&e), Some(B), "{ctx}");

            e.backend_mut().signal_token(T);
            e.backend_mut().vsync();
            assert_eq!(drain(&mut e), [presented(sub), released(B)], "{ctx}");
            assert_eq!(shown(&e), Some(A), "{ctx}");
            // The latch made A plainly ready.
            assert_eq!(e.readiness(A), None, "{ctx}");
        }
    }
}

#[test]
fn present_modes_vsync_inside_the_next_commit_does_not_latch_a_waiting_frame() {
    // replace_pending on: a waiting commit is replaced by a ready one, the
    // blank inside the second commit finds the first still waiting.
    let mut e = engine(true, true);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    let waiting = show(&mut e, A).unwrap();
    e.finish_write(C).unwrap();
    e.backend_mut().vsync_in_next_commit();
    let next = show(&mut e, C).unwrap();
    assert_eq!(drain(&mut e), [dropped(waiting), released(A)]);
    assert_eq!(shown(&e), Some(B));
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(B)]);
    assert_eq!(shown(&e), Some(C));
    // A still waits on its token; it was never shown.
    assert!(e.readiness(A).is_some());
}

#[test]
fn present_modes_vsync_inside_the_next_commit_latches_a_signalled_frame() {
    // The same shape with a signalled first frame: the blank in the second
    // commit latches it, so it is presented before the replacement.
    let mut e = engine(true, true);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    let first = show(&mut e, A).unwrap();
    e.backend_mut().signal_token(T);
    e.finish_write(C).unwrap();
    e.backend_mut().vsync_in_next_commit();
    let second = show(&mut e, C).unwrap();
    assert_eq!(drain(&mut e), [presented(first), released(B)]);
    assert_eq!(shown(&e), Some(A));
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(second), released(A)]);
    assert_eq!(shown(&e), Some(C));
}

#[test]
fn present_modes_single_commit_mode_refuses_a_second_frame_behind_a_waiting_one() {
    // replace_pending off: while a waiting commit is outstanding the next
    // frame cannot be committed, and nothing reaches the screen.
    let mut e = engine(true, false);
    with_b_on_screen(&mut e);
    e.finish_write_pending(A, T).unwrap();
    show(&mut e, A).unwrap();
    e.finish_write(C).unwrap();
    assert!(show(&mut e, C).is_err());
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(shown(&e), Some(B));

    // Once the token signals, the waiting frame latches and C may follow.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e).len(), 2);
    assert_eq!(shown(&e), Some(A));
    let next = show(&mut e, C).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(A)]);
}
