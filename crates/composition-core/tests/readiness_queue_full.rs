//! A readiness failure or timeout that meets a full event queue
//! (docs/sync-fences.md §3.1) at the core level, against a minimal backend
//! defined here.
//!
//! The queue is filled without polling: submissions on four outputs wait on
//! one token, then the backend reports many capability changes, which
//! `Engine::commit` records until little room is left. Failing the token
//! then needs more events (a Dropped per output plus a Released per buffer)
//! than fit.
//!
//! Host tests only: they pin the engine's bookkeeping. They say nothing
//! about any kernel or board.

#![forbid(unsafe_code)]

use composition_core::planner::Plan;
use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, Capabilities, DisplayBackend, DisplayEvent,
    Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size,
    SubmissionId, Zpos,
};

const OUTPUTS: u32 = 4;
const LAYERS: u32 = 4;
const FULL: Rect = Rect::new(0, 0, 64, 48);
const T: ReadyToken = ReadyToken(17);

/// Buffer shown by layer `layer` of output `output`; 1..=16.
fn buf(output: u32, layer: u32) -> BufferId {
    BufferId(1 + output * LAYERS + layer)
}

/// A plain buffer for probing frames.
const PLAIN: BufferId = BufferId(100);

struct Backend {
    waits: bool,
    capability_changes: usize,
    failed_calls: usize,
}

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        for o in 0..OUTPUTS {
            caps.outputs
                .push(OutputCaps {
                    id: OutputId(o),
                    size: Size::new(64, 48),
                    refresh_mhz: 60_000,
                })
                .unwrap();
            for k in 0..LAYERS {
                let mut plane = PlaneCaps {
                    id: PlaneId(o * LAYERS + k),
                    kind: if k == 0 {
                        PlaneKind::Primary
                    } else {
                        PlaneKind::Overlay
                    },
                    outputs: 1 << o,
                    zpos: Zpos::Fixed(k as i32),
                    ..PlaneCaps::default()
                };
                plane
                    .formats
                    .push(FormatModifier::linear(PixelFormat::XRGB8888))
                    .unwrap();
                caps.planes.push(plane).unwrap();
            }
        }
    }

    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        if self.capability_changes > 0 {
            self.capability_changes -= 1;
            return Some(BackendEvent::CapabilitiesChanged);
        }
        None
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits
    }

    fn set_readiness(&mut self, _: BufferId, _: ReadyToken) -> Result<(), BackendError> {
        Ok(())
    }

    fn clear_readiness(&mut self, _: BufferId) {}

    fn readiness_failed(&mut self, _: ReadyToken) {
        self.failed_calls += 1;
    }
}

fn present_output(engine: &mut Engine<Backend>, output: u32) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = (0..LAYERS)
        .map(|k| Layer::new(buf(output, k), FULL, FULL, k as i32))
        .collect();
    engine.present(&Frame {
        output: OutputId(output),
        layers: &layers,
    })
}

/// An engine with sixteen buffers, four per output, all finished with `T`.
fn engine(waits: bool) -> Engine<Backend> {
    let mut engine = Engine::new(Backend {
        waits,
        capability_changes: 0,
        failed_calls: 0,
    });
    let info = BufferInfo {
        size: Size::new(64, 48),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    for o in 0..OUTPUTS {
        for k in 0..LAYERS {
            let b = buf(o, k);
            engine.register_buffer(b, info).unwrap();
            engine.begin_write(b).unwrap();
            engine.finish_write_pending(b, T).unwrap();
        }
    }
    engine.register_buffer(PLAIN, info).unwrap();
    engine
}

/// With a waiting backend, submits every output (each waits on `T`). Then
/// lets the backend report capability changes until the engine has taken
/// as many as it has room for, without any poll.
fn fill(engine: &mut Engine<Backend>) {
    if engine.backend().waits {
        for o in 0..OUTPUTS {
            present_output(engine, o).expect("a waiting backend accepts pending buffers");
        }
    }
    engine.backend_mut().capability_changes = 1000;
    // Recording happens on the way into a commit; the result is of no
    // interest (the plan is stale or refused for lack of room).
    let layers = [Layer::new(PLAIN, FULL, FULL, 0)];
    let _ = engine.present(&Frame {
        output: OutputId(0),
        layers: &layers,
    });
    assert!(
        engine.backend().capability_changes < 1000,
        "the commit took backend events into the queue"
    );
}

fn drain(engine: &mut Engine<Backend>) -> Vec<DisplayEvent> {
    // The backend still holds capability changes; stop feeding them.
    engine.backend_mut().capability_changes = 0;
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn full(e: Error) -> bool {
    e == Error::Present(PresentError::EventQueueFull)
}

fn count(events: &[DisplayEvent], f: fn(&DisplayEvent) -> bool) -> usize {
    events.iter().filter(|e| f(e)).count()
}

fn is_dropped(e: &DisplayEvent) -> bool {
    matches!(e, DisplayEvent::Dropped { .. })
}

fn is_released(e: &DisplayEvent) -> bool {
    matches!(e, DisplayEvent::Released { .. })
}

#[test]
fn failure_on_a_full_queue_is_refused_and_changes_nothing() {
    let mut engine = engine(true);
    fill(&mut engine);
    let err = engine.readiness_failed(T).unwrap_err();
    assert!(full(err), "got {err:?}");
    // Nothing changed: still pending, the backend was not told.
    assert_eq!(
        engine.readiness(buf(0, 0)),
        Some(ReadinessState::Pending(T))
    );
    assert_eq!(engine.backend().failed_calls, 0);
    // Repeating does not panic and gives the same answer.
    assert!(full(engine.readiness_failed(T).unwrap_err()));

    // After draining, the retry succeeds and the drops show up.
    let events = drain(&mut engine);
    assert_eq!(count(&events, is_dropped), 0, "the refusal queued no drop");
    assert_eq!(engine.readiness_failed(T), Ok(16));
    assert_eq!(engine.backend().failed_calls, 1);
    let events = drain(&mut engine);
    assert_eq!(count(&events, is_dropped), OUTPUTS as usize);
    assert_eq!(count(&events, is_released), 16);
    assert_eq!(engine.readiness(buf(0, 0)), Some(ReadinessState::Failed(T)));
}

#[test]
fn buffer_is_refused_for_submit_after_the_retried_failure() {
    let mut engine = engine(true);
    fill(&mut engine);
    assert!(full(engine.readiness_failed(T).unwrap_err()));
    drain(&mut engine);
    engine.readiness_failed(T).unwrap();
    drain(&mut engine);
    // The backend waits, but the token failed: the buffers are refused.
    let err = present_output(&mut engine, 0).unwrap_err();
    assert_eq!(err, Error::Present(PresentError::BufferNotReady(buf(0, 0))));
    // Writing a buffer again lifts the refusal for it.
    engine.begin_write(buf(0, 0)).unwrap();
    assert_eq!(engine.readiness(buf(0, 0)), None);
}

#[test]
fn timeout_on_a_full_queue_waits_for_room_and_is_not_lost() {
    let mut engine = engine(true);
    engine.set_readiness_timeout(Some(10));
    fill(&mut engine);
    // The timeout expires but the events do not fit: no panic, the token
    // stays pending and the backend is not told.
    engine.advance_time(100);
    assert_eq!(
        engine.readiness(buf(0, 0)),
        Some(ReadinessState::Pending(T))
    );
    assert_eq!(engine.backend().failed_calls, 0);
    engine.advance_time(200);
    assert_eq!(
        engine.readiness(buf(0, 0)),
        Some(ReadinessState::Pending(T))
    );

    // With room, the next call turns the timeout into the drops.
    let events = drain(&mut engine);
    assert_eq!(count(&events, is_dropped), 0);
    engine.advance_time(300);
    assert_eq!(
        engine.readiness(buf(0, 0)),
        Some(ReadinessState::TimedOut(T))
    );
    assert_eq!(engine.backend().failed_calls, 1);
    let events = drain(&mut engine);
    assert_eq!(count(&events, is_dropped), OUTPUTS as usize);
    assert!(matches!(
        present_output(&mut engine, 1),
        Err(Error::Present(PresentError::BufferNotReady(_)))
    ));
}

#[test]
fn a_signal_on_a_full_queue_needs_no_room() {
    let mut engine = engine(true);
    fill(&mut engine);
    assert_eq!(engine.readiness_signalled(T), 16);
    assert_eq!(engine.readiness(buf(0, 0)), None);
    // The failure that comes late changes nothing.
    assert_eq!(engine.readiness_failed(T), Ok(0));
}

#[test]
fn without_a_waiting_submission_a_full_queue_does_not_matter() {
    // A backend that does not wait never holds a submission for the token,
    // so failing it needs no events: no drop can be lost.
    let mut engine = engine(false);
    fill(&mut engine);
    assert_eq!(engine.readiness_failed(T), Ok(16));
    assert_eq!(engine.readiness(buf(2, 1)), Some(ReadinessState::Failed(T)));
    assert_eq!(
        present_output(&mut engine, 2).unwrap_err(),
        Error::Present(PresentError::BufferNotReady(buf(2, 0)))
    );
    assert_eq!(count(&drain(&mut engine), is_dropped), 0);
}
