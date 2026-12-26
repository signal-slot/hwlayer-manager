//! SoW §7 (observability): failure paths are visible in the engine's
//! structured trace, not only in the event queue.
//!
//! `trace.rs` and `trace_counts.rs` pin the normal rotation, a replaced
//! pending submission, a latch timeout and a device loss. This file adds the
//! paths they leave out (readiness failure and timeout, `PlanError::NoPlane`,
//! a device lost during a commit) and, for each path, states which trace
//! record appears. Where none does, that is recorded as found.
//!
//! Findings, recorded below as tests of the behaviour as found:
//! - `Engine::readiness_failed` and the readiness timeout leave no record of
//!   their own: only their effects (`Dropped`, `Released`) are traced, and
//!   only when a pending submission showed the buffer. A token failing on a
//!   buffer nothing has submitted leaves no record at all.
//! - A submission dropped by readiness is traced with `DropReason::Replaced`
//!   (documented in the engine), so the trace cannot tell a readiness drop
//!   from a replacement.

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent,
    DropReason, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, ReadinessState, ReadyToken, Rect, Size,
    SubmissionId, Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const PLANE: PlaneId = PlaneId(1);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

/// Owned copy of a [`TraceEvent`], reduced to what the assertions need.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Check(Result<(), BackendError>),
    Validate(Result<usize, Error>),
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Released(BufferId, Option<SubmissionId>),
    Dropped(SubmissionId, DropReason),
    LatchTimeout(SubmissionId),
    DeviceLost,
    CapabilitiesChanged,
}

#[derive(Default)]
struct Recorder(Vec<(u64, Entry)>);

impl Recorder {
    fn take(&mut self) -> Vec<(u64, Entry)> {
        core::mem::take(&mut self.0)
    }
}

impl Trace for Recorder {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        let entry = match event {
            TraceEvent::Check { result, .. } => Entry::Check(result),
            TraceEvent::Validate { result, .. } => Entry::Validate(result.map(<[_]>::len)),
            TraceEvent::Commit { result, .. } => Entry::Commit(result),
            TraceEvent::Latched { submission, .. } => Entry::Latched(submission),
            TraceEvent::Released { buffer, submission } => Entry::Released(buffer, submission),
            TraceEvent::Dropped {
                submission, reason, ..
            } => Entry::Dropped(submission, reason),
            TraceEvent::LatchTimeout { submission, .. } => Entry::LatchTimeout(submission),
            TraceEvent::Compose { .. } => panic!("the engine does not compose yet"),
            TraceEvent::Fill { .. } => panic!("these tests fill no spare"),
            TraceEvent::DeviceLost => Entry::DeviceLost,
            TraceEvent::CapabilitiesChanged => Entry::CapabilitiesChanged,
        };
        self.0.push((at, entry));
    }
}

type Eng = Engine<FakeBackend, Recorder>;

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
        id: PLANE,
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine(replace_pending: bool, waits: bool) -> Eng {
    let mut backend = FakeBackend::new(caps(replace_pending));
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend).with_trace(Recorder::default());
    for buffer in [A, B] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn present(engine: &mut Eng, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    core::iter::from_fn(|| engine.poll_event().unwrap()).collect()
}

/// Rewrites `buffer` and hands it over with `token`.
fn rewrite_pending(engine: &mut Eng, buffer: BufferId, token: ReadyToken) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write_pending(buffer, token).unwrap();
}

const S1: SubmissionId = SubmissionId(1);
const S2: SubmissionId = SubmissionId(2);

/// Traced: `PlanError::NoPlane` appears in the `Validate` entry, without a
/// `Check` (the backend is never asked) and without a `Commit`.
#[test]
fn no_plane_is_traced_as_a_failed_validate() {
    let mut engine = engine(false, false);
    engine.advance_time(3);
    // The only plane takes ARGB8888; a buffer of another format has none.
    let info = BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::RGB565,
        modifier: Modifier::LINEAR,
    };
    engine.register_buffer(BufferId(9), info).unwrap();
    engine.finish_write(BufferId(9)).unwrap();
    let error = present(&mut engine, BufferId(9)).unwrap_err();
    assert!(
        matches!(error, Error::Plan(PlanError::NoPlane { layer: 0, .. })),
        "{error:?}"
    );
    assert_eq!(
        engine.trace_mut().take(),
        [(3, Entry::Validate(Err(error)))]
    );
}

/// Traced: a commit the hardware refuses appears as `Commit(Err)` after the
/// accepted `Check` and `Validate`; no submission id is consumed.
#[test]
fn refused_commit_is_traced_and_consumes_no_submission() {
    let mut engine = engine(false, false);
    engine.backend_mut().fail_next_commits(1);
    let refused = Error::Backend(BackendError::Platform(-5));
    assert_eq!(present(&mut engine, A), Err(refused));
    assert_eq!(
        engine.trace_mut().take(),
        [
            (0, Entry::Check(Ok(()))),
            (0, Entry::Validate(Ok(1))),
            (0, Entry::Commit(Err(refused))),
        ]
    );
    assert_eq!(present(&mut engine, A), Ok(S1));
}

/// Traced: a device lost while a frame is pending shows as `Dropped` with
/// `DeviceLost`, the buffer's `Released` with no owner, then `DeviceLost`;
/// the frame that follows fails validation with `DeviceLost`.
#[test]
fn device_loss_and_the_commit_it_fails_are_traced() {
    let mut engine = engine(false, false);
    engine.advance_time(1);
    present(&mut engine, A).unwrap();
    engine.trace_mut().take();

    engine.advance_time(2);
    engine.backend_mut().lose_device();
    let lost = Error::Backend(BackendError::DeviceLost);
    // The commit collects the backend's events first and fails with the loss.
    assert_eq!(present(&mut engine, B), Err(lost));
    let trace = engine.trace_mut().take();
    assert!(
        trace.contains(&(2, Entry::Dropped(S1, DropReason::DeviceLost))),
        "{trace:?}"
    );
    assert!(trace.contains(&(2, Entry::Released(A, None))), "{trace:?}");
    assert!(trace.contains(&(2, Entry::DeviceLost)), "{trace:?}");
    // `present` takes the loss before validating, so the failure is traced
    // as the `Validate` entry; no `Commit` entry follows.
    assert_eq!(trace.last(), Some(&(2, Entry::Validate(Err(lost)))));
    assert!(drain(&mut engine).contains(&DisplayEvent::DeviceLost));
    // Draining the display events traces nothing more.
    assert_eq!(engine.trace_mut().take(), []);
}

/// Traced: a capability change is traced when the engine takes it from the
/// backend, and ends no submission.
#[test]
fn capability_change_is_traced_once() {
    let mut engine = engine(false, false);
    present(&mut engine, A).unwrap();
    engine.trace_mut().take();
    engine.advance_time(7);
    engine.backend_mut().set_capabilities(caps(false));
    // Nothing is traced before the engine takes the event.
    assert_eq!(engine.trace_mut().take(), []);
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(engine.trace_mut().take(), [(7, Entry::CapabilitiesChanged)]);
}

/// Traced: a latch timeout is traced at the `advance_time` that finds it,
/// once; with the timeout off nothing is traced.
#[test]
fn latch_timeout_is_traced_only_when_enabled() {
    let mut engine = engine(false, false);
    present(&mut engine, A).unwrap();
    engine.trace_mut().take();
    engine.advance_time(1000);
    assert_eq!(engine.trace_mut().take(), [], "timeout off: no record");

    engine.set_latch_timeout(Some(10));
    engine.advance_time(1010);
    assert_eq!(engine.trace_mut().take(), [(1010, Entry::LatchTimeout(S1))]);
    engine.advance_time(1500);
    assert_eq!(engine.trace_mut().take(), [], "reported once");
}

/// Traced: a pending submission withdrawn because its token failed shows as
/// `Dropped` (reason `Replaced`, see the file comment) and `Released`.
/// Found: no entry names the token or says that readiness was the cause.
#[test]
fn readiness_failure_traces_its_effects_only() {
    let mut engine = engine(true, true);
    let token = ReadyToken(77);
    rewrite_pending(&mut engine, A, token);
    engine.advance_time(4);
    assert_eq!(present(&mut engine, A), Ok(S1));
    engine.trace_mut().take();

    engine.advance_time(5);
    assert_eq!(engine.readiness_failed(token), Ok(1));
    assert_eq!(
        engine.trace_mut().take(),
        [
            (5, Entry::Dropped(S1, DropReason::Replaced)),
            (5, Entry::Released(A, Some(S1))),
        ]
    );
    assert_eq!(engine.readiness(A), Some(ReadinessState::Failed(token)));
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: S1
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
}

/// Found: a failed token on a buffer nothing has submitted leaves no trace
/// record. The buffer's refusal at the next frame is traced only as a failed
/// `Commit`.
#[test]
fn readiness_failure_without_a_submission_leaves_no_record() {
    let mut engine = engine(false, false);
    let token = ReadyToken(5);
    rewrite_pending(&mut engine, A, token);
    engine.trace_mut().take();
    assert_eq!(engine.readiness_failed(token), Ok(1));
    assert_eq!(
        engine.trace_mut().take(),
        [],
        "found: the failure itself is not traced"
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    let error = present(&mut engine, A).unwrap_err();
    let trace = engine.trace_mut().take();
    assert_eq!(trace.last(), Some(&(0, Entry::Commit(Err(error)))));
}

/// Traced like a failure: the readiness timeout drops the waiting submission
/// at the `advance_time` that expires it, again as `Replaced`.
#[test]
fn readiness_timeout_traces_its_effects_at_advance_time() {
    let mut engine = engine(true, true);
    engine.set_readiness_timeout(Some(20));
    engine.advance_time(100);
    let token = ReadyToken(8);
    rewrite_pending(&mut engine, A, token);
    assert_eq!(present(&mut engine, A), Ok(S1));
    engine.trace_mut().take();

    engine.advance_time(110);
    assert_eq!(engine.trace_mut().take(), []);
    engine.advance_time(120);
    assert_eq!(
        engine.trace_mut().take(),
        [
            (120, Entry::Dropped(S1, DropReason::Replaced)),
            (120, Entry::Released(A, Some(S1))),
        ]
    );
    assert_eq!(engine.readiness(A), Some(ReadinessState::TimedOut(token)));
}

/// A frame that replaces a pending one is traced as `Dropped`, `Released`
/// and then its own `Commit` (the engine traces an operation's entry last).
#[test]
fn overwritten_pending_frame_is_traced_before_the_commit_entry() {
    let mut engine = engine(true, false);
    present(&mut engine, A).unwrap();
    engine.trace_mut().take();
    engine.advance_time(9);
    assert_eq!(present(&mut engine, B), Ok(S2));
    assert_eq!(
        engine.trace_mut().take(),
        [
            (9, Entry::Check(Ok(()))),
            (9, Entry::Validate(Ok(1))),
            (9, Entry::Dropped(S1, DropReason::Replaced)),
            (9, Entry::Released(A, Some(S1))),
            (9, Entry::Commit(Ok(S2))),
        ]
    );
    // And the latch is traced when the vsync is taken.
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(engine.trace_mut().take(), [(9, Entry::Latched(S2))]);
}
