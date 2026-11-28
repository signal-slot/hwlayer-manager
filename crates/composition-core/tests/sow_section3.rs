//! Host tests pinning SoW §3.2 (platform boundary) and §3.3 (what the final
//! API must define) against `composition-core` as it behaves today.
//!
//! One test per requirement, named `sow3_<topic>`. Each asserts the current
//! observable contract through the public API only. Where the current
//! behaviour does not fully meet the requirement, the test asserts what
//! happens today and a `// SoW §3.3 gap:` comment says what is missing.
//!
//! These are host results from an in-file test backend. No hardware was used
//! and nothing here says anything about hardware behaviour.
//!
//! `composition-core` has no dependencies and `composition-fake` depends on
//! it, so the backend below is written here.

#![forbid(unsafe_code)]

use composition_core::limits::{MAX_BUFFERS, MAX_EVENTS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES};
use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Presentation, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Transform,
};
use std::collections::VecDeque;

const W: u32 = 64;
const H: u32 = 64;

/// Minimal backend: one output, one full-screen primary plane, events and
/// call logs driven by the test.
struct TestBackend {
    caps: Capabilities,
    events: VecDeque<BackendEvent>,
    waits: bool,
    readiness_given: Vec<(BufferId, ReadyToken)>,
    readiness_failed: Vec<ReadyToken>,
}

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps.replace_pending = replace_pending;
    caps
}

impl TestBackend {
    fn new(replace_pending: bool) -> Self {
        Self {
            caps: caps(replace_pending),
            events: VecDeque::new(),
            waits: false,
            readiness_given: Vec::new(),
            readiness_failed: Vec::new(),
        }
    }
}

impl DisplayBackend for TestBackend {
    fn capabilities(&mut self, out: &mut Capabilities) {
        *out = self.caps;
    }
    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }
    fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }
    fn waits_for_readiness(&self) -> bool {
        self.waits
    }
    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.readiness_given.push((buffer, token));
        Ok(())
    }
    fn readiness_failed(&mut self, token: ReadyToken) {
        self.readiness_failed.push(token);
    }
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(W, H),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn layer(buffer: u32) -> Layer {
    Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, W, H),
        Rect::new(0, 0, W, H),
        0,
    )
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OutputId(0),
        layers,
    }
}

/// An engine with buffers `1..=n` registered and finished (plainly ready).
fn engine(replace_pending: bool, n: u32) -> Engine<TestBackend> {
    let mut engine = Engine::new(TestBackend::new(replace_pending));
    for id in 1..=n {
        engine.register_buffer(BufferId(id), info()).unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn latch(engine: &mut Engine<TestBackend>, submission: SubmissionId) {
    engine
        .backend_mut()
        .events
        .push_back(BackendEvent::Latched {
            output: OutputId(0),
            submission,
        });
}

fn drain(engine: &mut Engine<TestBackend>) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        out.push(event);
    }
    out
}

/// §3.2: "The core works with opaque, registered `BufferId`/`BufferHandle`
/// and never directly assumes Linux file descriptors, physical addresses, or
/// MCU bus addresses."
///
/// Status: met (host). Through the public types a buffer is a 32-bit
/// newtype, a readiness token a 64-bit newtype; the only buffer data the
/// core holds is `BufferInfo` (size, format, modifier). Arbitrary id values
/// are accepted, so no value is interpreted as a descriptor or address.
#[test]
fn sow3_opaque_buffer_id() {
    assert_eq!(std::mem::size_of::<BufferId>(), 4);
    assert_eq!(std::mem::size_of::<ReadyToken>(), 8);
    // The only data carried with a registered buffer.
    let BufferInfo {
        size: _,
        format: _,
        modifier: _,
    } = info();

    let mut engine = Engine::new(TestBackend::new(false));
    for id in [0, 3, u32::MAX, 0xdead_beef] {
        engine.register_buffer(BufferId(id), info()).unwrap();
        assert_eq!(
            engine.buffer_state(BufferId(id)),
            Some(BufferState::Writable)
        );
    }
}

/// §3.2: "The core shall have a bounded-memory mode with explicit maximum
/// numbers of outputs, layers, planes, and in-flight transactions."
///
/// Status: met (host). Limits are compile-time constants and each overflow
/// is a specific error. In-flight transactions are bounded by one pending
/// submission per output (`Busy` without `replace_pending`), the output slot
/// table (`TooManyOutputs`) and the event queue (`MAX_EVENTS`).
///
// SoW §3.3 gap: the bound is fixed at compile time for every build; there is
// no separate runtime-selectable "bounded mode", and `MAX_EVENTS` has no
// error-path test here beyond being derived from the other limits.
#[test]
fn sow3_bounded_memory_limits() {
    assert_eq!(MAX_OUTPUTS, 4);
    assert_eq!(MAX_PLANES, 16);
    assert_eq!(MAX_LAYERS, 16);
    assert_eq!(MAX_BUFFERS, 64);
    assert_eq!(MAX_EVENTS, MAX_OUTPUTS * (2 * MAX_LAYERS + 1) + 16);

    // Outputs and planes: the capability tables refuse one more.
    let mut c = Capabilities::default();
    for i in 0..MAX_OUTPUTS {
        c.outputs
            .push(OutputCaps {
                id: OutputId(i as u32),
                ..OutputCaps::default()
            })
            .unwrap();
    }
    assert!(c.outputs.push(OutputCaps::default()).is_err());
    for i in 0..MAX_PLANES {
        c.planes
            .push(PlaneCaps {
                id: PlaneId(i as u32),
                ..PlaneCaps::default()
            })
            .unwrap();
    }
    assert!(c.planes.push(PlaneCaps::default()).is_err());

    // Layers: one more than MAX_LAYERS is a planning error.
    let mut one = engine(false, 1);
    let layers = vec![layer(1); MAX_LAYERS + 1];
    assert_eq!(
        one.validate(&frame(&layers)).unwrap_err(),
        Error::Plan(PlanError::TooManyLayers {
            count: MAX_LAYERS + 1
        })
    );

    // Buffers: the table is full at MAX_BUFFERS.
    let mut full = Engine::new(TestBackend::new(false));
    for id in 0..MAX_BUFFERS as u32 {
        full.register_buffer(BufferId(id), info()).unwrap();
    }
    assert_eq!(
        full.register_buffer(BufferId(MAX_BUFFERS as u32), info()),
        Err(Error::Present(PresentError::BufferTableFull))
    );

    // In-flight, per output: a second submission is Busy without replace.
    let mut two = engine(false, 2);
    two.present(&frame(&[layer(1)])).unwrap();
    assert_eq!(
        two.present(&frame(&[layer(2)])),
        Err(Error::Present(PresentError::Busy(OutputId(0))))
    );

    // In-flight, across outputs: MAX_OUTPUTS slots, one more is refused.
    let mut p = Presentation::new();
    for i in 0..=MAX_OUTPUTS as u32 {
        p.register(BufferId(i), info()).unwrap();
        p.finish_write(BufferId(i)).unwrap();
    }
    for i in 0..MAX_OUTPUTS as u32 {
        p.submit(OutputId(i), &[BufferId(i)], false).unwrap();
    }
    assert_eq!(
        p.submit(
            OutputId(MAX_OUTPUTS as u32),
            &[BufferId(MAX_OUTPUTS as u32)],
            false
        ),
        Err(PresentError::TooManyOutputs)
    );
}

/// §3.3: "The final API must additionally define buffer registration/import".
///
/// Status: partial. Registration is `register_buffer` / `unregister_buffer`
/// with specific errors; import itself is by design the platform's job and
/// is not in the core.
///
// SoW §3.3 gap: the core has no import call and the `DisplayBackend` trait
// is not told about registration or unregistration, so a backend only
// learns of a buffer id when a frame uses it (and can answer
// `BackendError::UnknownBuffer`).
#[test]
fn sow3_buffer_registration() {
    let mut engine = Engine::new(TestBackend::new(false));
    let b = BufferId(1);
    assert_eq!(engine.buffer_state(b), None);
    engine.register_buffer(b, info()).unwrap();
    assert_eq!(engine.buffer_state(b), Some(BufferState::Writable));
    assert_eq!(
        engine.register_buffer(b, info()),
        Err(Error::Present(PresentError::DuplicateBuffer(b)))
    );
    assert_eq!(
        engine.unregister_buffer(BufferId(9)),
        Err(Error::Present(PresentError::UnknownBuffer(BufferId(9))))
    );

    // Unregistering a buffer that is submitted or on screen is refused.
    engine.finish_write(b).unwrap();
    let submission = engine.present(&frame(&[layer(1)])).unwrap();
    assert_eq!(engine.buffer_state(b), Some(BufferState::Submitted));
    assert_eq!(
        engine.unregister_buffer(b),
        Err(Error::Present(PresentError::BufferInUse(b)))
    );
    latch(&mut engine, submission);
    drain(&mut engine);
    assert_eq!(engine.buffer_state(b), Some(BufferState::Scanning));
    assert_eq!(
        engine.unregister_buffer(b),
        Err(Error::Present(PresentError::BufferInUse(b)))
    );

    // An idle buffer can be unregistered, and its id reused.
    engine.register_buffer(BufferId(2), info()).unwrap();
    engine.unregister_buffer(BufferId(2)).unwrap();
    assert_eq!(engine.buffer_state(BufferId(2)), None);
    engine.register_buffer(BufferId(2), info()).unwrap();
}

/// §3.3: "The final API must additionally define ... immutable buffer
/// metadata".
///
/// Status: partial. `BufferInfo` is supplied once at registration and no
/// public call changes it in place: re-registering the id is refused while
/// it is registered, and changing the metadata takes an unregister (refused
/// while in use) followed by a new registration.
///
// SoW §3.3 gap: `Engine` has no accessor that returns the registered
// `BufferInfo`, so immutability is observable only through its effect on
// validation (below), not by reading the value back.
#[test]
fn sow3_immutable_buffer_metadata() {
    let mut engine = Engine::new(TestBackend::new(false));
    let b = BufferId(1);
    engine.register_buffer(b, info()).unwrap();
    engine.finish_write(b).unwrap();

    // A different description of the same id is refused: nothing changes.
    let other = BufferInfo {
        size: Size::new(W * 2, H * 2),
        ..info()
    };
    assert_eq!(
        engine.register_buffer(b, other),
        Err(Error::Present(PresentError::DuplicateBuffer(b)))
    );
    // The original 64x64 metadata still governs: a source in the
    // lower-right quarter of a 128x128 buffer does not fit the buffer.
    engine.validate(&frame(&[layer(1)])).unwrap();
    let big = Layer::new(
        b,
        Rect::new(W as i32, H as i32, W, H),
        Rect::new(0, 0, W, H),
        0,
    );
    assert!(engine.validate(&frame(&[big])).is_err());

    // The only way to change it: unregister, register anew.
    engine.unregister_buffer(b).unwrap();
    engine.register_buffer(b, other).unwrap();
    engine.finish_write(b).unwrap();
    assert!(engine.validate(&frame(&[big])).is_ok());
}

/// §3.3: "The final API must additionally define ... input readiness
/// synchronization".
///
/// Status: met (host). A buffer finished with a token is refused by a
/// backend that does not wait; a signal makes it ready; a failure refuses it
/// until it is written again; a waiting backend is handed the token and
/// accepts the frame.
#[test]
fn sow3_input_readiness() {
    let t = ReadyToken(7);
    let b = BufferId(1);
    let mut engine = engine(false, 0);
    engine.register_buffer(b, info()).unwrap();
    engine.finish_write_pending(b, t).unwrap();
    assert_eq!(engine.readiness(b), Some(ReadinessState::Pending(t)));
    assert_eq!(
        engine.present(&frame(&[layer(1)])),
        Err(Error::Present(PresentError::BufferNotReady(b)))
    );
    assert_eq!(engine.readiness_signalled(t), 1);
    assert_eq!(engine.readiness(b), None);
    engine.present(&frame(&[layer(1)])).unwrap();

    // Failure: refused until written again. A late signal changes nothing.
    let mut failed = self::engine(false, 0);
    failed.register_buffer(b, info()).unwrap();
    failed.finish_write_pending(b, t).unwrap();
    assert_eq!(failed.readiness_failed(t), Ok(1));
    assert_eq!(failed.readiness(b), Some(ReadinessState::Failed(t)));
    assert_eq!(failed.readiness_signalled(t), 0);
    assert_eq!(
        failed.present(&frame(&[layer(1)])),
        Err(Error::Present(PresentError::BufferNotReady(b)))
    );
    failed.begin_write(b).unwrap();
    failed.finish_write(b).unwrap();
    failed.present(&frame(&[layer(1)])).unwrap();

    // A backend that waits itself gets the token and takes the frame.
    let mut waiting = self::engine(false, 0);
    waiting.backend_mut().waits = true;
    waiting.register_buffer(b, info()).unwrap();
    waiting.finish_write_pending(b, t).unwrap();
    waiting.present(&frame(&[layer(1)])).unwrap();
    // Given at validate and again at commit; always the same pair.
    let given = &waiting.backend().readiness_given;
    assert!(!given.is_empty() && given.iter().all(|g| *g == (b, t)));
}

/// §3.3: "The final API must additionally define ... timeout/cancellation".
///
/// Status: partial. Timeouts: a latch timeout reports a submission not
/// latched in time (once), a readiness timeout fails a pending token.
/// Cancellation exists for readiness (`readiness_failed` withdraws a
/// submission a waiting backend holds) and by replacing a pending
/// submission.
///
// SoW §3.3 gap: there is no call that cancels a given submission, and a
// latch timeout only reports: the submission stays pending and the core
// takes no action on it.
#[test]
fn sow3_timeout_and_cancellation() {
    let out = OutputId(0);
    // Latch timeout: reported once, submission stays pending.
    let mut engine = engine(false, 1);
    engine.set_latch_timeout(Some(10));
    engine.advance_time(100);
    let s = engine.present(&frame(&[layer(1)])).unwrap();
    engine.advance_time(109);
    assert_eq!(drain(&mut engine), vec![]);
    engine.advance_time(110);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::LatchTimeout {
            output: out,
            submission: s
        }]
    );
    engine.advance_time(200);
    assert_eq!(drain(&mut engine), vec![]);
    assert_eq!(
        engine.buffer_state(BufferId(1)),
        Some(BufferState::Submitted)
    );
    // It can still latch afterwards.
    latch(&mut engine, s);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: out,
            submission: s
        }]
    );

    // Readiness timeout: a pending token becomes TimedOut.
    let (b, t) = (BufferId(1), ReadyToken(3));
    let mut timed = self::engine(false, 0);
    timed.set_readiness_timeout(Some(10));
    timed.advance_time(5);
    timed.register_buffer(b, info()).unwrap();
    timed.finish_write_pending(b, t).unwrap();
    timed.advance_time(14);
    assert_eq!(timed.readiness(b), Some(ReadinessState::Pending(t)));
    timed.advance_time(15);
    assert_eq!(timed.readiness(b), Some(ReadinessState::TimedOut(t)));
    assert_eq!(timed.readiness_signalled(t), 0);

    // Cancellation of a submission waiting on readiness (waiting backend).
    let mut waiting = self::engine(false, 0);
    waiting.backend_mut().waits = true;
    waiting.register_buffer(b, info()).unwrap();
    waiting.finish_write_pending(b, t).unwrap();
    let s = waiting.present(&frame(&[layer(1)])).unwrap();
    assert_eq!(waiting.readiness_failed(t), Ok(1));
    assert_eq!(waiting.backend().readiness_failed, vec![t]);
    assert_eq!(
        drain(&mut waiting),
        vec![
            DisplayEvent::Dropped {
                output: out,
                submission: s
            },
            DisplayEvent::Released { buffer: b },
        ]
    );
}

/// §3.3: "The final API must additionally define ... event ordering".
///
/// Status: met (host). Events come out of one FIFO queue: a latch reports
/// `Presented` before the `Released` of the frame it replaced; a replaced
/// pending submission reports `Dropped` before the `Released` of buffers
/// nothing else uses.
#[test]
fn sow3_event_ordering() {
    let out = OutputId(0);
    let mut engine = engine(true, 3);
    let a = engine.present(&frame(&[layer(1)])).unwrap();
    latch(&mut engine, a);
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: out,
            submission: a
        }]
    );

    let b = engine.present(&frame(&[layer(2)])).unwrap();
    latch(&mut engine, b);
    assert_eq!(
        drain(&mut engine),
        vec![
            DisplayEvent::Presented {
                output: out,
                submission: b
            },
            DisplayEvent::Released {
                buffer: BufferId(1)
            },
        ]
    );

    // Replace a pending submission before it latches.
    let c = engine.present(&frame(&[layer(3)])).unwrap();
    engine.begin_write(BufferId(1)).unwrap();
    engine.finish_write(BufferId(1)).unwrap();
    let d = engine.present(&frame(&[layer(1)])).unwrap();
    assert_eq!(
        drain(&mut engine),
        vec![
            DisplayEvent::Dropped {
                output: out,
                submission: c
            },
            DisplayEvent::Released {
                buffer: BufferId(3)
            },
        ]
    );
    assert!(d > c && c > b && b > a);
}

/// §3.3: "The final API must additionally define ... device loss".
///
/// Status: partial. A backend `DeviceLost` drops pending submissions,
/// releases every buffer the engine held, then reports `DeviceLost`, in that
/// order. A `commit` that meets the loss fails with
/// `BackendError::DeviceLost`, and the engine is usable again afterwards.
///
// SoW §3.3 gap: recovery is "present again"; the core has no distinct state
// or call for a lost device, and a plan validated before the loss is not
// marked stale by the loss itself (the commit fails with `DeviceLost`
// instead).
#[test]
fn sow3_device_loss() {
    let out = OutputId(0);
    let mut engine = engine(false, 2);
    let a = engine.present(&frame(&[layer(1)])).unwrap();
    latch(&mut engine, a);
    drain(&mut engine);
    let plan = engine.validate(&frame(&[layer(2)])).unwrap();
    let b = engine.commit(&frame(&[layer(2)]), &plan).unwrap();

    engine
        .backend_mut()
        .events
        .push_back(BackendEvent::DeviceLost);
    let events = drain(&mut engine);
    assert_eq!(events.len(), 4);
    assert_eq!(
        events[0],
        DisplayEvent::Dropped {
            output: out,
            submission: b
        }
    );
    // Both buffers are released, in either order, before DeviceLost.
    let mut released: Vec<_> = events[1..3].to_vec();
    released.sort_by_key(|e| match e {
        DisplayEvent::Released { buffer } => buffer.0,
        _ => u32::MAX,
    });
    assert_eq!(
        released,
        vec![
            DisplayEvent::Released {
                buffer: BufferId(1)
            },
            DisplayEvent::Released {
                buffer: BufferId(2)
            },
        ]
    );
    assert_eq!(events[3], DisplayEvent::DeviceLost);
    assert_eq!(engine.buffer_state(BufferId(1)), Some(BufferState::Ready));

    // A commit that finds the loss queued fails with DeviceLost.
    let plan = engine.validate(&frame(&[layer(1)])).unwrap();
    engine
        .backend_mut()
        .events
        .push_back(BackendEvent::DeviceLost);
    assert_eq!(
        engine.commit(&frame(&[layer(1)]), &plan),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(drain(&mut engine), vec![DisplayEvent::DeviceLost]);
    engine.present(&frame(&[layer(1)])).unwrap();
}

/// §3.3: "The final API must additionally define ... reconfiguration".
///
/// Status: met (host). A `CapabilitiesChanged` backend event re-reads the
/// capabilities and is reported as `DisplayEvent::CapabilitiesChanged`;
/// `probe` re-reads them on request.
#[test]
fn sow3_reconfiguration() {
    let mut engine = engine(false, 1);
    assert!(!engine.capabilities().replace_pending);
    assert_eq!(engine.capabilities().planes.len(), 1);

    engine.backend_mut().caps = caps(true);
    // Not seen until the engine is told.
    assert!(!engine.capabilities().replace_pending);
    engine
        .backend_mut()
        .events
        .push_back(BackendEvent::CapabilitiesChanged);
    assert_eq!(drain(&mut engine), vec![DisplayEvent::CapabilitiesChanged]);
    assert!(engine.capabilities().replace_pending);

    engine.backend_mut().caps = caps(false);
    engine.probe();
    assert!(!engine.capabilities().replace_pending);
}

/// §3.3: "`Plan` must bind resource assignment to the validated output
/// configuration and be invalidated when backend resources or capabilities
/// change."
///
/// Status: partial. A plan is refused after a capability change
/// (`StalePlan`, also after `probe`) and for any frame other than the
/// validated one (`PlanMismatch`: output, layers, geometry, alpha, buffer
/// ids).
///
// SoW §3.3 gap: only capabilities are versioned. Buffer registration
// changes do not invalidate a plan; commit instead re-checks the buffers of
// the frame (unknown / writable -> `UnknownBuffer` / `BufferNotReady`). The
// plan is not bound to buffer metadata.
#[test]
fn sow3_plan_bound_to_validated_state() {
    let f = [layer(1)];
    let mut engine = engine(true, 2);
    let plan = engine.validate(&frame(&f)).unwrap();
    assert_eq!(plan.output(), OutputId(0));

    // A different frame.
    let g = [layer(2)];
    assert_eq!(engine.commit(&frame(&g), &plan), Err(Error::PlanMismatch));
    let mut moved = f[0];
    moved.destination = Rect::new(0, 0, W / 2, H / 2);
    assert_eq!(
        engine.commit(&frame(&[moved]), &plan),
        Err(Error::PlanMismatch)
    );
    let mut dimmed = f[0];
    dimmed.alpha = 0x8000;
    assert_eq!(
        engine.commit(&frame(&[dimmed]), &plan),
        Err(Error::PlanMismatch)
    );
    assert_eq!(
        engine.commit(&frame(&[f[0], g[0]]), &plan),
        Err(Error::PlanMismatch)
    );

    // Capability change, by event or by probe.
    engine
        .backend_mut()
        .events
        .push_back(BackendEvent::CapabilitiesChanged);
    drain(&mut engine);
    assert_eq!(engine.commit(&frame(&f), &plan), Err(Error::StalePlan));
    let plan = engine.validate(&frame(&f)).unwrap();
    engine.probe();
    assert_eq!(engine.commit(&frame(&f), &plan), Err(Error::StalePlan));

    // The same frame with a fresh plan commits.
    let plan = engine.validate(&frame(&f)).unwrap();
    engine.commit(&frame(&f), &plan).unwrap();

    // Resource (buffer) changes: not StalePlan, but the buffers are re-checked.
    let plan = engine.validate(&frame(&g)).unwrap();
    engine.begin_write(BufferId(2)).unwrap();
    assert_eq!(
        engine.commit(&frame(&g), &plan),
        Err(Error::Present(PresentError::BufferNotReady(BufferId(2))))
    );
    engine.unregister_buffer(BufferId(2)).unwrap();
    assert_eq!(
        engine.commit(&frame(&g), &plan),
        Err(Error::Present(PresentError::UnknownBuffer(BufferId(2))))
    );
}
