//! SoW §7 bullet 5, atomic commit failure, on the fake backend.
//!
//! Behaviour as found (nothing here is a hardware result):
//! - A failed commit is reported only through the `Err` returned by
//!   `commit`/`present`. There is no `DisplayEvent` for a failed commit:
//!   the frame never becomes a submission, so nothing is `Presented`,
//!   `Dropped` or `Released` for it.
//! - A failed commit takes no submission identifier and leaves every buffer
//!   state and the displayed frame unchanged. The buffers of the failed frame
//!   were never `Submitted`: they stay `Ready`, owned by the engine, and the
//!   producer may `begin_write` them at once. No release is emitted, so none
//!   can be doubled.
//! - Validation failures (`Error::Plan(..)`, `Error::PlanMismatch`,
//!   `Error::StalePlan`, `Error::Present(..)`) and a failed hardware commit
//!   (`Error::Backend(..)`) are told apart by the error variant. The fake's
//!   injected commit failure is `BackendError::Platform(-5)`; a veto by the
//!   backend check is `Error::Plan(PlanError::BackendRejected { .. })`, and
//!   it happens before any commit call.

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const PLANE: PlaneId = PlaneId(31);
const PLATFORM: Error = Error::Backend(BackendError::Platform(-5));

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PLANE,
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::RGB565))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine(replace_pending: bool) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(replace_pending)));
    for buffer in [A, B, C] {
        let info = BufferInfo {
            size: Size::new(1280, 720),
            format: PixelFormat::RGB565,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layers(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(buffer, FULL, FULL, 0)]
}

fn present(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    engine.present(&Frame {
        output: OUT,
        layers: &layers(buffer),
    })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn on_screen(engine: &Engine<FakeBackend>) -> Option<Vec<PlaneState>> {
    engine.backend().scanout(OUT).map(<[_]>::to_vec)
}

fn states(engine: &Engine<FakeBackend>) -> Vec<Option<BufferState>> {
    [A, B, C].iter().map(|b| engine.buffer_state(*b)).collect()
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

/// (a) The failed frame is not presented; the displayed frame stays.
#[test]
fn failed_commit_keeps_the_displayed_frame() {
    let mut engine = engine(false);
    let first = present(&mut engine, A).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(first)]);
    let shown = on_screen(&engine);
    assert!(shown.is_some());

    engine.backend_mut().fail_next_commits(1);
    assert_eq!(present(&mut engine, B), Err(PLATFORM));

    assert_eq!(on_screen(&engine), shown);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(engine.backend().pending(OUT), None);
    // A later vsync has nothing to latch: the failed frame never appears.
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).is_empty());
    assert_eq!(on_screen(&engine), shown);
}

/// (b) Buffers of the failed frame stay with the engine, idle and reusable,
/// and no `Released` or `Dropped` is emitted for them.
#[test]
fn failed_commit_neither_leaks_nor_releases_buffers() {
    let mut engine = engine(false);
    engine.backend_mut().fail_next_commits(1);
    assert_eq!(present(&mut engine, A), Err(PLATFORM));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());

    // The producer can take the buffer back and give it again.
    engine.begin_write(A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Writable));
    engine.finish_write(A).unwrap();
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));

    // It was never submitted, so it cannot be released a second time.
    assert!(drain(&mut engine).is_empty());
    let id = present(&mut engine, A).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(id)]);
}

/// (b) A failed replacement leaves the pending submission and its buffers
/// pending; they are latched later exactly once.
#[test]
fn failed_replacement_keeps_the_pending_submission() {
    let mut engine = engine(true);
    let pending = present(&mut engine, A).unwrap();
    engine.backend_mut().fail_next_commits(1);
    assert_eq!(present(&mut engine, B), Err(PLATFORM));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(engine.backend().pending(OUT), Some(pending));
    assert!(drain(&mut engine).is_empty());

    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(pending)]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
}

/// (c) The next commit succeeds and the state machine goes on.
#[test]
fn next_commit_after_failure_succeeds() {
    let mut engine = engine(false);
    let first = present(&mut engine, A).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);

    engine.backend_mut().fail_next_commits(1);
    assert_eq!(present(&mut engine, B), Err(PLATFORM));

    // No identifier was consumed by the failure.
    let second = present(&mut engine, B).unwrap();
    assert_eq!(second.0, first.0 + 1);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [presented(second), DisplayEvent::Released { buffer: A }]
    );
    assert_eq!(engine.buffer_state(B), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
}

/// (d) Validation failures and a failed commit are different errors, and
/// the former never reach the hardware commit.
#[test]
fn validation_failure_and_commit_failure_are_told_apart() {
    let mut engine = engine(false);

    // A veto by the backend check is a plan error, not a backend error.
    engine.backend_mut().set_check_hook(|_, _| false);
    let before = engine.backend().commit_count();
    let err = present(&mut engine, A).unwrap_err();
    assert!(matches!(
        err,
        Error::Plan(PlanError::BackendRejected { .. })
    ));
    assert_eq!(engine.backend().commit_count(), before);
    engine.backend_mut().set_check_hook(|_, _| true);

    // A commit failure armed now is not consumed by a validation failure.
    engine.backend_mut().fail_next_commits(1);
    let unknown = [Layer::new(BufferId(99), FULL, FULL, 0)];
    let err = engine
        .present(&Frame {
            output: OUT,
            layers: &unknown,
        })
        .unwrap_err();
    assert!(!matches!(err, Error::Backend(_)), "{err:?}");
    assert_eq!(present(&mut engine, A), Err(PLATFORM));

    // Single-slot queue full: a bookkeeping refusal, not a backend error.
    present(&mut engine, A).unwrap();
    let err = present(&mut engine, B).unwrap_err();
    assert!(!matches!(err, Error::Backend(_)), "{err:?}");
    assert!(
        matches!(err, Error::Present(PresentError::Busy(_))),
        "{err:?}"
    );
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
}

/// (e) Repeated, seeded failures do not corrupt the state.
#[test]
fn repeated_failures_keep_the_state_consistent() {
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, bound: u32) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 33) as u32) % bound
        }
    }
    for seed in 0..30u64 {
        let replace = seed % 2 == 0;
        let mut engine = engine(replace);
        let mut rng = Lcg(seed);
        let mut last_id = 0u64;
        let mut accepted = 0u32;
        let mut shown_count = 0u32;
        for _ in 0..300 {
            let buffer = [A, B, C][rng.next(3) as usize];
            engine.backend_mut().fail_next_commits(rng.next(2));
            let before = states(&engine);
            let pending = engine.backend().pending(OUT);
            let shown = on_screen(&engine);
            match present(&mut engine, buffer) {
                Ok(id) => {
                    assert!(id.0 > last_id, "seed {seed}: id went back");
                    last_id = id.0;
                    accepted += 1;
                }
                Err(Error::Backend(BackendError::Platform(-5))) => {
                    // Atomic: nothing moved.
                    assert_eq!(before, states(&engine), "seed {seed}");
                    assert_eq!(pending, engine.backend().pending(OUT), "seed {seed}");
                    assert_eq!(shown, on_screen(&engine), "seed {seed}");
                }
                Err(Error::Present(_)) => {}
                Err(other) => panic!("seed {seed}: unexpected {other:?}"),
            }
            // Disarm so a failure does not outlive its step.
            engine.backend_mut().fail_next_commits(0);
            if rng.next(3) != 0 {
                engine.backend_mut().vsync();
            }
            while let Some(event) = engine.poll_event().unwrap() {
                match event {
                    DisplayEvent::Presented { .. } => shown_count += 1,
                    DisplayEvent::Released { buffer } => {
                        assert_eq!(engine.buffer_state(buffer), Some(BufferState::Ready));
                    }
                    DisplayEvent::Dropped { .. } => {}
                    other => panic!("seed {seed}: unexpected event {other:?}"),
                }
            }
            for b in [A, B, C] {
                let scanned = engine
                    .backend()
                    .scanout(OUT)
                    .is_some_and(|p| p.iter().any(|s| s.buffer == b));
                assert_eq!(
                    engine.buffer_state(b) == Some(BufferState::Scanning),
                    scanned,
                    "seed {seed}: {b:?} disagrees with the hardware"
                );
            }
        }
        assert!(accepted > 0, "seed {seed}: nothing accepted");
        assert!(shown_count > 0, "seed {seed}: nothing presented");
    }
}
