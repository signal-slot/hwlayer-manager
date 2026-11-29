//! SoW §3.3 ("what the final API must also define") as observable through
//! the fake backend. Host tests only: they pin what the code does today and
//! claim nothing about hardware.
//!
//! Deeper coverage already exists and is not repeated here:
//!
//! * input readiness, its timeout and failure paths: `readiness.rs`;
//! * event ordering under random and adversarial sequences, device loss with
//!   late latches, plans made stale by a queued capability change:
//!   `event_order.rs`;
//! * buffer lifecycle errors: `lifecycle.rs`, `sow7_buffer_reuse.rs`.
//!
//! Gaps, recorded and not worked around (no API is invented):
//!
//! * **Cancellation** of a pending commit: there is no `cancel` call on
//!   `Engine`. A pending frame leaves only by being replaced (when the
//!   backend allows `replace_pending`), by a readiness failure or timeout, or
//!   by device loss.
//! * **Maximum in-flight transactions**: there is no `MAX_IN_FLIGHT`
//!   constant. The bound is structural: one pending and one displayed
//!   submission per output (see `sow33_in_flight_is_one_pending_per_output`),
//!   and `MAX_OUTPUTS` outputs.
//! * **Reconfiguration** as a call: there is none. The backend announces a
//!   new capability set and the engine adopts it (see
//!   `sow33_reconfiguration_is_a_backend_announced_capability_change`).

use composition_core::{
    BackendError, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const O0: OutputId = OutputId(0);
const O1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 64, 64);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

fn caps(replace_pending: bool, refresh_mhz: u32) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    for (index, id) in [O0, O1].into_iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id,
                size: Size::new(64, 64),
                refresh_mhz,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(10 + index as u32),
            kind: PlaneKind::Primary,
            outputs: 1 << index,
            zpos: Zpos::Fixed(0),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn info(width: u32, height: u32) -> BufferInfo {
    BufferInfo {
        size: Size::new(width, height),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// An engine with A, B and C registered (64x64) and finished.
fn engine(replace_pending: bool) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(replace_pending, 60_000)));
    for buffer in [A, B, C] {
        engine.register_buffer(buffer, info(64, 64)).unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn show(
    engine: &mut Engine<FakeBackend>,
    output: OutputId,
    buffer: BufferId,
) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output,
        layers: &layers,
    })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<Result<DisplayEvent, Error>> {
    let mut events = Vec::new();
    loop {
        match engine.poll_event() {
            Ok(None) => return events,
            Ok(Some(event)) => events.push(Ok(event)),
            Err(error) => events.push(Err(error)),
        }
    }
}

/// SoW §3.3 "buffer registration/import": a registered identifier cannot be
/// registered again, and every call that names an unregistered buffer is
/// refused, as is a frame that uses one. (Import of platform handles is not
/// in `composition-core`; see the DRM backend's tests.)
#[test]
fn sow33_registration_refuses_duplicates_and_unknown_buffers() {
    let mut e = engine(true);
    assert_eq!(
        e.register_buffer(A, info(64, 64)),
        Err(Error::Present(PresentError::DuplicateBuffer(A)))
    );
    let unknown = BufferId(99);
    let missing = Err(Error::Present(PresentError::UnknownBuffer(unknown)));
    assert_eq!(e.begin_write(unknown), missing);
    assert_eq!(e.finish_write(unknown), missing);
    assert_eq!(e.unregister_buffer(unknown), missing);
    assert_eq!(e.buffer_state(unknown), None);

    let layers = [Layer::new(unknown, FULL, FULL, 0)];
    let frame = Frame {
        output: O0,
        layers: &layers,
    };
    assert_eq!(
        e.validate(&frame),
        Err(Error::Plan(PlanError::UnknownBuffer {
            layer: 0,
            buffer: unknown
        }))
    );
    assert_eq!(e.backend().commit_count(), 0);
}

/// SoW §3.3 "buffer registration/import" and the bounded-memory mode: the
/// buffer table has a fixed size and a full table is refused, not grown.
#[test]
fn sow33_buffer_table_is_bounded() {
    let mut e = Engine::new(FakeBackend::new(caps(true, 60_000)));
    let mut registered = 0;
    let refusal = loop {
        match e.register_buffer(BufferId(registered + 1), info(64, 64)) {
            Ok(()) => registered += 1,
            Err(error) => break error,
        }
        assert!(registered <= 4096, "the table never filled");
    };
    assert_eq!(refusal, Error::Present(PresentError::BufferTableFull));
    assert_eq!(registered as usize, composition_core::limits::MAX_BUFFERS);
}

/// SoW §3.3 "immutable buffer metadata": `BufferInfo` is given once. A second
/// registration with other metadata is refused and leaves the first intact
/// (a source region valid only for the larger size stays invalid); only
/// unregistering and registering again changes it.
#[test]
fn sow33_buffer_metadata_is_fixed_until_unregistered() {
    let mut e = Engine::new(FakeBackend::new(caps(true, 60_000)));
    e.register_buffer(A, info(64, 64)).unwrap();
    let big = Rect::new(0, 0, 128, 128);
    let layers = [Layer::new(A, big, FULL, 0)];
    let frame = Frame {
        output: O0,
        layers: &layers,
    };
    let invalid = Err(Error::Plan(PlanError::InvalidSource { layer: 0 }));
    assert_eq!(e.validate(&frame).map(|_| ()), invalid);

    assert_eq!(
        e.register_buffer(A, info(128, 128)),
        Err(Error::Present(PresentError::DuplicateBuffer(A)))
    );
    assert_eq!(e.validate(&frame).map(|_| ()), invalid);

    e.unregister_buffer(A).unwrap();
    e.register_buffer(A, info(128, 128)).unwrap();
    // The 128x128 source now fits the buffer, so the planner gets past
    // validating it; the 64x64 output then only fits it by scaling.
    assert_ne!(e.validate(&frame).map(|_| ()), invalid);
}

/// SoW §3.3 "input readiness synchronization": planning does not look at
/// readiness, the commit does. A frame of a buffer whose token is pending
/// validates, and its commit is refused with nothing changed; a buffer still
/// being written is refused the same way. Timeout and failure paths:
/// `readiness.rs`.
#[test]
fn sow33_unready_input_validates_but_commit_is_refused() {
    let mut e = engine(true);
    e.begin_write(A).unwrap();
    e.begin_write(B).unwrap();
    e.finish_write_pending(B, composition_core::ReadyToken(5))
        .unwrap();
    for buffer in [A, B] {
        let layers = [Layer::new(buffer, FULL, FULL, 0)];
        let frame = Frame {
            output: O0,
            layers: &layers,
        };
        let plan = e.validate(&frame).unwrap();
        assert_eq!(
            e.commit(&frame, &plan),
            Err(Error::Present(PresentError::BufferNotReady(buffer)))
        );
    }
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().pending(O0), None);
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    assert!(drain(&mut e).is_empty());
}

/// SoW §3.3 "timeout" (readiness): the timer runs on the client's clock and
/// is off by default; a timed-out buffer stays refused until written again.
/// Only the contract the SoW item names is pinned here; the full sequence is
/// in `readiness.rs`.
#[test]
fn sow33_readiness_timeout_is_client_clocked_and_sticky() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(10));
    e.advance_time(100);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, composition_core::ReadyToken(1))
        .unwrap();
    e.advance_time(109);
    assert_eq!(
        e.readiness(A),
        Some(composition_core::ReadinessState::Pending(
            composition_core::ReadyToken(1)
        ))
    );
    e.advance_time(110);
    assert_eq!(
        e.readiness(A),
        Some(composition_core::ReadinessState::TimedOut(
            composition_core::ReadyToken(1)
        ))
    );
    assert_eq!(
        show(&mut e, O0, A),
        Err(Error::Present(PresentError::BufferNotReady(A)))
    );
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    show(&mut e, O0, A).unwrap();
}

/// SoW §3.3 "event ordering": events come out in the order the backend
/// latched them, one `Presented` per submission, and replaying the same
/// calls gives the same sequence.
#[test]
fn sow33_events_follow_commit_order_and_replay_identically() {
    fn run() -> Vec<Result<DisplayEvent, Error>> {
        let mut e = engine(true);
        let a = show(&mut e, O1, A).unwrap();
        let b = show(&mut e, O0, B).unwrap();
        e.backend_mut().vsync();
        let mut events = drain(&mut e);
        // A replacing frame on O1: the old submission is dropped, then its
        // buffer released, before the new one presents.
        let c = show(&mut e, O1, C).unwrap();
        e.backend_mut().vsync();
        events.extend(drain(&mut e));
        assert_eq!(
            events,
            [
                Ok(DisplayEvent::Presented {
                    output: O1,
                    submission: a
                }),
                Ok(DisplayEvent::Presented {
                    output: O0,
                    submission: b
                }),
                Ok(DisplayEvent::Presented {
                    output: O1,
                    submission: c
                }),
                Ok(DisplayEvent::Released { buffer: A }),
            ]
        );
        events
    }
    assert_eq!(run(), run());
}

/// SoW §3.3 "device loss": the loss is reported once, after what it dropped
/// and released; until the backend is restored every call that reaches it
/// fails with `DeviceLost`, and a restore announces fresh capabilities.
#[test]
fn sow33_device_loss_reports_then_refuses_until_restored() {
    let mut e = engine(true);
    let shown = show(&mut e, O0, A).unwrap();
    e.backend_mut().vsync();
    let pending = show(&mut e, O0, B).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));

    e.backend_mut().lose_device();
    assert_eq!(
        drain(&mut e),
        [
            Ok(DisplayEvent::Presented {
                output: O0,
                submission: shown
            }),
            Ok(DisplayEvent::Dropped {
                output: O0,
                submission: pending
            }),
            Ok(DisplayEvent::Released { buffer: B }),
            Ok(DisplayEvent::Released { buffer: A }),
            Ok(DisplayEvent::DeviceLost),
        ]
    );
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(
        show(&mut e, O0, C),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(e.buffer_state(C), Some(BufferState::Ready));

    e.backend_mut().restore(caps(true, 60_000));
    assert_eq!(drain(&mut e), [Ok(DisplayEvent::CapabilitiesChanged)]);
    show(&mut e, O0, C).unwrap();
}

/// SoW §3.3 "reconfiguration": there is no reconfiguration call. The backend
/// announces a new capability set; `Engine::capabilities` keeps the old one
/// until the event is taken, then reports the new one, and the next frame is
/// planned against it.
#[test]
fn sow33_reconfiguration_is_a_backend_announced_capability_change() {
    let mut e = engine(true);
    assert_eq!(e.capabilities().outputs[0].refresh_mhz, 60_000);
    e.backend_mut().set_capabilities(caps(true, 30_000));
    assert_eq!(e.capabilities().outputs[0].refresh_mhz, 60_000);
    assert_eq!(drain(&mut e), [Ok(DisplayEvent::CapabilitiesChanged)]);
    assert_eq!(e.capabilities().outputs[0].refresh_mhz, 30_000);

    // An output that disappears makes frames for it fail to plan.
    let mut one = caps(true, 30_000);
    one.outputs.clear();
    one.outputs
        .push(OutputCaps {
            id: O0,
            size: Size::new(64, 64),
            refresh_mhz: 30_000,
        })
        .unwrap();
    e.backend_mut().set_capabilities(one);
    assert_eq!(
        show(&mut e, O1, A),
        Err(Error::Plan(PlanError::UnknownOutput(O1)))
    );
    show(&mut e, O0, A).unwrap();
}

/// SoW §3.3 "Plan bound to the validated state": a plan is refused for a
/// different frame (`PlanMismatch`) and, once the capabilities changed and
/// the change was taken, for any frame (`StalePlan`); a refused commit
/// changes nothing. The queued-but-not-yet-polled case is in `event_order.rs`.
#[test]
fn sow33_plan_is_bound_to_its_frame_and_capability_generation() {
    let mut e = engine(true);
    let layers = [Layer::new(A, FULL, FULL, 0)];
    let frame = Frame {
        output: O0,
        layers: &layers,
    };
    let plan = e.validate(&frame).unwrap();

    let other = [Layer::new(B, FULL, FULL, 0)];
    let other_frame = Frame {
        output: O0,
        layers: &other,
    };
    assert_eq!(e.commit(&other_frame, &plan), Err(Error::PlanMismatch));

    e.backend_mut().set_capabilities(caps(true, 30_000));
    drain(&mut e);
    assert_eq!(e.commit(&frame, &plan), Err(Error::StalePlan));
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));

    // A fresh plan for the same frame is accepted.
    let fresh = e.validate(&frame).unwrap();
    e.commit(&frame, &fresh).unwrap();
}

/// SoW §3.3 "timeout/cancellation" and the bounded-memory mode's "maximum
/// in-flight transactions": there is no cancel call and no `MAX_IN_FLIGHT`;
/// the bound is one pending submission per output. Where the backend cannot
/// replace a pending frame the second one is refused (`Busy`), and the other
/// output is unaffected; where it can, the second replaces the first.
#[test]
fn sow33_in_flight_is_one_pending_per_output() {
    let mut e = engine(false);
    let first = show(&mut e, O0, A).unwrap();
    assert_eq!(
        show(&mut e, O0, B),
        Err(Error::Present(PresentError::Busy(O0)))
    );
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    let other = show(&mut e, O1, C).unwrap();
    assert_eq!(e.backend().pending(O0), Some(first));
    assert_eq!(e.backend().pending(O1), Some(other));
    // Cancelling is not possible; the frame leaves by latching.
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e).len(), 2);
    show(&mut e, O0, B).unwrap();

    let mut r = engine(true);
    let old = show(&mut r, O0, A).unwrap();
    let new = show(&mut r, O0, B).unwrap();
    assert_eq!(r.backend().pending(O0), Some(new));
    assert_eq!(
        drain(&mut r),
        [
            Ok(DisplayEvent::Dropped {
                output: O0,
                submission: old
            }),
            Ok(DisplayEvent::Released { buffer: A }),
        ]
    );
}
