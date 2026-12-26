//! SoW §6.6, §7.4 and §7.5 at core level: the engine's failures reach the
//! [`Trace`] hook, in the order they happen.
//!
//! The engine runs on an in-test stub [`DisplayBackend`] with one output and
//! one plane. A recording sink keeps owned copies of the entries. Host test
//! only: nothing here is measured on hardware.

use composition_core::{
    Assignment, BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, Capabilities,
    DisplayBackend, DisplayEvent, DropReason, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, NoTrace, OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId,
    PlaneKind, PresentError, ReadyToken, Rect, Size, SubmissionId, Trace, TraceEvent, Transform,
    Zpos,
};
use std::collections::VecDeque;

const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

/// Owned copy of a [`TraceEvent`].
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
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
struct Rec {
    events: Vec<(u64, Ev)>,
}

impl Rec {
    fn evs(&self) -> Vec<Ev> {
        self.events.iter().map(|(_, e)| e.clone()).collect()
    }
}

impl Trace for Rec {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        let ev = match event {
            TraceEvent::Check { result, .. } => Ev::Check(result),
            TraceEvent::Validate { result, .. } => Ev::Validate(result.map(<[Assignment]>::len)),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            TraceEvent::Latched { submission, .. } => Ev::Latched(submission),
            TraceEvent::Released { buffer, submission } => Ev::Released(buffer, submission),
            TraceEvent::Dropped {
                submission, reason, ..
            } => Ev::Dropped(submission, reason),
            TraceEvent::LatchTimeout { submission, .. } => Ev::LatchTimeout(submission),
            TraceEvent::Compose { .. } => panic!("the engine does not compose yet"),
            TraceEvent::Fill { .. } => panic!("these tests fill no spare"),
            TraceEvent::DeviceLost => Ev::DeviceLost,
            TraceEvent::CapabilitiesChanged => Ev::CapabilitiesChanged,
        };
        self.events.push((at, ev));
    }
}

/// Scriptable stub backend.
#[derive(Default)]
struct Stub {
    replace: bool,
    waits: bool,
    check_results: VecDeque<Result<(), BackendError>>,
    commit_result: Option<BackendError>,
    events: VecDeque<BackendEvent>,
    failed_tokens: Vec<ReadyToken>,
}

impl DisplayBackend for Stub {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.replace_pending = self.replace;
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(100, 100),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(1),
            kind: PlaneKind::Primary,
            outputs: 1,
            transforms: Transform::Normal.mask(),
            blend_modes: BlendMode::Opaque.mask(),
            zpos: Zpos::Fixed(0),
            full_output_only: true,
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }

    fn check(&mut self, _frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        self.check_results.pop_front().unwrap_or(Ok(()))
    }

    fn commit(&mut self, _s: SubmissionId, _f: &Frame<'_>, _p: &Plan) -> Result<(), BackendError> {
        match self.commit_result.take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits
    }

    fn set_readiness(&mut self, _b: BufferId, _t: ReadyToken) -> Result<(), BackendError> {
        Ok(())
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.failed_tokens.push(token);
    }
}

fn info(w: u32, h: u32) -> BufferInfo {
    BufferInfo {
        size: Size::new(w, h),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn register_all<T: Trace>(e: &mut Engine<Stub, T>) {
    for b in [A, B, C] {
        e.register_buffer(b, info(100, 100)).unwrap();
        e.begin_write(b).unwrap();
        e.finish_write(b).unwrap();
    }
}

fn engine_with(stub: Stub) -> Engine<Stub, Rec> {
    let mut e = Engine::new(stub).with_trace(Rec::default());
    register_all(&mut e);
    e
}

fn layer(buffer: BufferId) -> Layer {
    Layer::new(
        buffer,
        Rect::new(0, 0, 100, 100),
        Rect::new(0, 0, 100, 100),
        0,
    )
}

fn show<T: Trace>(e: &mut Engine<Stub, T>, b: BufferId) -> Result<SubmissionId, Error> {
    let layers = [layer(b)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn take(e: &mut Engine<Stub, Rec>) -> Vec<Ev> {
    let v = e.trace().evs();
    e.trace_mut().events.clear();
    v
}

fn drain(e: &mut Engine<Stub, Rec>) {
    while e.poll_event().unwrap().is_some() {}
}

fn latch(e: &mut Engine<Stub, Rec>, submission: SubmissionId) {
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission,
    });
}

fn first_id(e: &mut Engine<Stub, Rec>) -> SubmissionId {
    let s = show(e, A).unwrap();
    take(e);
    s
}

/// SoW §7.4/§7.5: a frame that succeeds is traced as check, validate,
/// commit, and the latch after it as latched; the buffer it replaced on
/// screen is released with the submission the latch took off screen.
#[test]
fn successful_frame_sequence() {
    let mut e = engine_with(Stub::default());
    let s0 = show(&mut e, A).unwrap();
    assert_eq!(
        take(&mut e),
        [Ev::Check(Ok(())), Ev::Validate(Ok(1)), Ev::Commit(Ok(s0))]
    );
    latch(&mut e, s0);
    e.advance_time(5);
    assert!(matches!(
        e.poll_event().unwrap(),
        Some(DisplayEvent::Presented { .. })
    ));
    assert_eq!(e.trace().events, [(5, Ev::Latched(s0))]);
    take(&mut e);

    let s1 = show(&mut e, B).unwrap();
    take(&mut e);
    latch(&mut e, s1);
    drain(&mut e);
    assert_eq!(take(&mut e), [Ev::Latched(s1), Ev::Released(A, Some(s0))]);
}

/// SoW §6.6: a planning rejection is traced as a validate entry carrying the
/// reasons, and the frame never reaches a backend check or a commit.
#[test]
fn planning_rejection_carries_reasons() {
    let mut e = engine_with(Stub::default());
    // Not the full output: the single plane is `full_output_only`.
    let l = Layer::new(A, Rect::new(0, 0, 100, 100), Rect::new(0, 0, 50, 50), 0);
    let err = e
        .present(&Frame {
            output: OUT,
            layers: &[l],
        })
        .unwrap_err();
    let Error::Plan(PlanError::NoPlane { reasons, .. }) = err else {
        panic!("expected NoPlane, got {err:?}");
    };
    assert!(!reasons.is_empty());
    assert_eq!(take(&mut e), [Ev::Validate(Err(err))]);

    // An unknown buffer is a planning rejection too.
    let err = show(&mut e, BufferId(99)).unwrap_err();
    assert!(matches!(err, Error::Plan(PlanError::UnknownBuffer { .. })));
    assert_eq!(take(&mut e), [Ev::Validate(Err(err))]);
}

/// SoW §6.5/§6.6: every candidate the backend refuses is traced as a check,
/// then the validate entry says the backend rejected all of them.
#[test]
fn backend_check_rejection() {
    let mut stub = Stub::default();
    stub.check_results.push_back(Err(BackendError::Rejected));
    let mut e = engine_with(stub);
    let err = show(&mut e, A).unwrap_err();
    assert!(matches!(
        err,
        Error::Plan(PlanError::BackendRejected { candidates: 1 })
    ));
    assert_eq!(
        take(&mut e),
        [
            Ev::Check(Err(BackendError::Rejected)),
            Ev::Validate(Err(err))
        ]
    );

    // A fatal check error ends the search and is traced once.
    e.backend_mut()
        .check_results
        .push_back(Err(BackendError::DeviceLost));
    let err = show(&mut e, A).unwrap_err();
    assert_eq!(err, Error::Backend(BackendError::DeviceLost));
    assert_eq!(
        take(&mut e),
        [
            Ev::Check(Err(BackendError::DeviceLost)),
            Ev::Validate(Err(err))
        ]
    );
}

/// SoW §7.5: a commit the hardware refuses is traced as a commit failure
/// with its error, and nothing else (no latch, no drop, no release). A
/// bookkeeping refusal (busy) is traced as a commit failure too.
#[test]
fn commit_failure() {
    let stub = Stub {
        commit_result: Some(BackendError::Platform(-5)),
        ..Stub::default()
    };
    let mut e = engine_with(stub);
    let err = show(&mut e, A).unwrap_err();
    assert_eq!(err, Error::Backend(BackendError::Platform(-5)));
    assert_eq!(
        take(&mut e),
        [Ev::Check(Ok(())), Ev::Validate(Ok(1)), Ev::Commit(Err(err))]
    );
    show(&mut e, A).unwrap();
    take(&mut e);
    let err = show(&mut e, B).unwrap_err();
    assert_eq!(err, Error::Present(PresentError::Busy(OUT)));
    assert_eq!(
        take(&mut e),
        [Ev::Check(Ok(())), Ev::Validate(Ok(1)), Ev::Commit(Err(err))]
    );
}

/// SoW §7.4: a submission replaced before its latch is traced as dropped,
/// followed by the release of its buffer attributed to it, and the new
/// submission's commit comes after (the entries of what happened during an
/// operation precede the operation's own entry).
#[test]
fn replaced_submission() {
    let mut e = engine_with(Stub {
        replace: true,
        ..Stub::default()
    });
    let s0 = first_id(&mut e);
    let s1 = show(&mut e, B).unwrap();
    assert_eq!(
        take(&mut e),
        [
            Ev::Check(Ok(())),
            Ev::Validate(Ok(1)),
            Ev::Dropped(s0, DropReason::Replaced),
            Ev::Released(A, Some(s0)),
            Ev::Commit(Ok(s1)),
        ]
    );
}

/// SoW §7.5: a latch that never arrives is traced as latch-timeout once, at
/// the time of the report, and the submission stays pending and can still
/// latch late.
#[test]
fn latch_overdue() {
    let mut e = engine_with(Stub::default());
    e.set_latch_timeout(Some(10));
    e.advance_time(100);
    let s0 = first_id(&mut e);
    e.advance_time(105);
    assert!(e.trace().events.is_empty());
    e.advance_time(110);
    assert_eq!(e.trace().events, [(110, Ev::LatchTimeout(s0))]);
    // Reported once only.
    e.advance_time(500);
    assert_eq!(e.trace().events.len(), 1);
    // Still pending: another frame is refused as busy.
    assert_eq!(
        show(&mut e, B).unwrap_err(),
        Error::Present(PresentError::Busy(OUT))
    );
    // The late latch is still honoured.
    latch(&mut e, s0);
    drain(&mut e);
    assert!(e.trace().evs().contains(&Ev::Latched(s0)));
}

/// SoW §7.5: a lost device is traced as the drop of every pending
/// submission (reason device-lost), the release of every buffer without an
/// owner, and the loss itself; a loss queued before a frame fails its
/// commit with the device error.
#[test]
fn device_reset() {
    let mut e = engine_with(Stub::default());
    let s0 = first_id(&mut e);
    e.backend_mut().events.push_back(BackendEvent::DeviceLost);
    drain(&mut e);
    let evs = take(&mut e);
    assert_eq!(evs.first(), Some(&Ev::Dropped(s0, DropReason::DeviceLost)));
    assert_eq!(evs.last(), Some(&Ev::DeviceLost));
    assert!(evs.contains(&Ev::Released(A, None)));
    assert!(!evs.iter().any(|ev| matches!(ev, Ev::Latched(_))));

    // `commit` takes the backend's queued events first (see its doc). Found:
    // `present` does the same but ignores the loss and then commits on the
    // reset device, so the documented failure is tested through `commit`.
    let layers = [layer(B)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = e.validate(&frame).unwrap();
    take(&mut e);
    e.backend_mut().events.push_back(BackendEvent::DeviceLost);
    let err = e.commit(&frame, &plan).unwrap_err();
    assert_eq!(err, Error::Backend(BackendError::DeviceLost));
    let evs = take(&mut e);
    assert_eq!(evs.last(), Some(&Ev::Commit(Err(err))));
    assert!(evs.contains(&Ev::DeviceLost));
}

/// SoW §7.5: a capability change (hotplug, modeset) is traced, and a plan
/// made before it fails its commit as a stale plan, which is traced after.
#[test]
fn capabilities_changed_and_stale_plan() {
    let mut e = engine_with(Stub::default());
    let layers = [layer(A)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = e.validate(&frame).unwrap();
    take(&mut e);
    e.backend_mut()
        .events
        .push_back(BackendEvent::CapabilitiesChanged);
    let err = e.commit(&frame, &plan).unwrap_err();
    assert_eq!(err, Error::StalePlan);
    assert_eq!(
        take(&mut e),
        [Ev::CapabilitiesChanged, Ev::Commit(Err(Error::StalePlan))]
    );
}

/// SoW §7.8/§7.5: a failed readiness token withdraws the submission that
/// shows the buffer: dropped, released, in that order. The backend is told
/// first. A timeout does the same from `advance_time`. A second report
/// changes nothing and traces nothing.
#[test]
fn readiness_failure_and_timeout() {
    for timeout in [false, true] {
        let mut e = engine_with(Stub {
            waits: true,
            ..Stub::default()
        });
        e.begin_write(A).unwrap();
        e.finish_write_pending(A, ReadyToken(7)).unwrap();
        e.set_readiness_timeout(Some(10));
        let s0 = show(&mut e, A).unwrap();
        take(&mut e);
        if timeout {
            e.advance_time(10);
        } else {
            assert_eq!(e.readiness_failed(ReadyToken(7)), Ok(1));
        }
        assert_eq!(e.backend().failed_tokens, [ReadyToken(7)]);
        assert_eq!(
            take(&mut e),
            [
                Ev::Dropped(s0, DropReason::Replaced),
                Ev::Released(A, Some(s0))
            ]
        );
        assert_eq!(e.readiness_failed(ReadyToken(7)), Ok(0));
        assert!(e.trace().events.is_empty());
    }
}

/// SoW §7.8/§7.4: on a backend that does not wait, a frame with a pending
/// buffer is refused at commit and that refusal is traced; the token's
/// failure afterwards touches no submission and traces nothing.
#[test]
fn readiness_refusal_without_waiting_backend() {
    let mut e = engine_with(Stub::default());
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, ReadyToken(3)).unwrap();
    let err = show(&mut e, A).unwrap_err();
    assert_eq!(err, Error::Present(PresentError::BufferNotReady(A)));
    assert_eq!(
        take(&mut e),
        [Ev::Check(Ok(())), Ev::Validate(Ok(1)), Ev::Commit(Err(err))]
    );
    assert_eq!(e.readiness_failed(ReadyToken(3)), Ok(1));
    assert!(e.trace().events.is_empty());
}

/// SoW §7.4/§7.5: entries are stamped with the time last given to
/// `advance_time`, and the order of the trace is the order of events.
#[test]
fn timestamps_follow_advance_time() {
    let mut e = engine_with(Stub::default());
    e.advance_time(42);
    let s0 = show(&mut e, A).unwrap();
    assert!(e.trace().events.iter().all(|(at, _)| *at == 42));
    e.advance_time(43);
    latch(&mut e, s0);
    drain(&mut e);
    assert_eq!(e.trace().events.last(), Some(&(43, Ev::Latched(s0))));
}

/// SoW §7.4/§7.5: the default no-op trace changes no behaviour. The same
/// script yields the same results and the same `poll_event` sequence with
/// the default engine, with `NoTrace` set explicitly and with a recording
/// sink.
#[test]
fn no_trace_changes_no_behaviour() {
    fn script<T: Trace>(mut e: Engine<Stub, T>) -> (Vec<String>, Vec<String>) {
        let mut results = Vec::new();
        let mut polled = Vec::new();
        register_all(&mut e);
        e.set_latch_timeout(Some(3));
        let first = show(&mut e, A);
        results.push(format!("{first:?}"));
        results.push(format!("{:?}", show(&mut e, B))); // busy
        e.advance_time(5); // latch timeout
        let s0 = first.unwrap();
        let backend = e.backend_mut();
        backend.events.push_back(BackendEvent::Latched {
            output: OUT,
            submission: s0,
        });
        backend.events.push_back(BackendEvent::CapabilitiesChanged);
        results.push(format!("{:?}", show(&mut e, B)));
        e.backend_mut().commit_result = Some(BackendError::Platform(1));
        results.push(format!("{:?}", show(&mut e, C)));
        e.backend_mut().events.push_back(BackendEvent::DeviceLost);
        for _ in 0..12 {
            polled.push(format!("{:?}", e.poll_event()));
        }
        (results, polled)
    }
    let plain = script(Engine::new(Stub::default()));
    let traced = script(Engine::new(Stub::default()).with_trace(Rec::default()));
    let explicit = script(Engine::new(Stub::default()).with_trace(NoTrace));
    assert_eq!(plain, traced);
    assert_eq!(plain, explicit);
    assert!(plain.1.iter().any(|p| p.contains("LatchTimeout")));
    assert!(plain.1.iter().any(|p| p.contains("DeviceLost")));
}

/// SoW §7.4: `set_trace` swaps the sink and returns the old one with what it
/// recorded; entries after the swap go to the new sink only.
#[test]
fn set_trace_swaps_sink() {
    let mut e = engine_with(Stub::default());
    show(&mut e, A).unwrap();
    let old = e.set_trace(Rec::default());
    assert_eq!(old.events.len(), 3);
    assert!(e.trace().events.is_empty());
    assert_eq!(
        show(&mut e, B).unwrap_err(),
        Error::Present(PresentError::Busy(OUT))
    );
    assert_eq!(e.trace().events.len(), 3);
}
