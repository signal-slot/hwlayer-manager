//! Several buffers sharing one readiness token (docs/sync-fences.md §3.1)
//! against the fake backend. Host tests only.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const ALL: [BufferId; 3] = [A, B, C];

const T: ReadyToken = ReadyToken(41);
const U: ReadyToken = ReadyToken(42);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for n in 0..3u32 {
        let mut plane = PlaneCaps {
            id: PlaneId(n + 1),
            kind: if n == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Fixed(n as i32),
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

fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    for buffer in ALL {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(buffer, info).unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, buffers: &[BufferId]) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = buffers
        .iter()
        .enumerate()
        .map(|(z, b)| Layer::new(*b, FULL, FULL, z as i32))
        .collect();
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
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

/// The refusal names one buffer of `among`, whichever the engine checks first.
fn assert_refused(r: Result<SubmissionId, Error>, among: &[BufferId]) {
    match r {
        Err(Error::Present(PresentError::BufferNotReady(b))) => {
            assert!(among.contains(&b), "{b:?} not in {among:?}")
        }
        other => panic!("expected a readiness refusal, got {other:?}"),
    }
}

fn pend_all(e: &mut Engine<FakeBackend>, token: ReadyToken) {
    for b in ALL {
        e.finish_write_pending(b, token).unwrap();
    }
}

fn count(events: &[DisplayEvent], wanted: DisplayEvent) -> usize {
    events.iter().filter(|ev| **ev == wanted).count()
}

#[test]
fn shared_token_pending_refuses_then_signal_allows() {
    for n in [2, 3] {
        let mut e = engine(false);
        pend_all(&mut e, T);
        for b in ALL {
            assert_eq!(e.readiness(b), Some(ReadinessState::Pending(T)));
        }
        assert_refused(present(&mut e, &ALL[..n]), &ALL[..n]);
        assert_eq!(e.backend().commit_count(), 0);
        assert!(drain(&mut e).is_empty());

        // One signal clears every sharer.
        assert_eq!(e.readiness_signalled(T), 3);
        for b in ALL {
            assert_eq!(e.readiness(b), None);
        }
        let sub = present(&mut e, &ALL[..n]).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(sub)]);
        assert_eq!(e.readiness_signalled(T), 0);
    }
}

#[test]
fn shared_token_failure_refuses_every_buffer() {
    let mut e = engine(false);
    pend_all(&mut e, T);
    assert_eq!(e.readiness_failed(T), Ok(3));
    for b in ALL {
        assert_eq!(e.readiness(b), Some(ReadinessState::Failed(T)));
        assert_eq!(e.buffer_state(b), Some(BufferState::Ready));
        // Each buffer alone is refused.
        assert_eq!(
            present(&mut e, &[b]),
            Err(Error::Present(PresentError::BufferNotReady(b)))
        );
    }
    assert_refused(present(&mut e, &ALL), &ALL);
    // A late signal does not help.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_refused(present(&mut e, &ALL), &ALL);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().commit_count(), 0);
}

#[test]
fn shared_token_timeout_refuses_every_buffer() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(10));
    e.advance_time(100);
    pend_all(&mut e, T);
    e.advance_time(109);
    for b in ALL {
        assert_eq!(e.readiness(b), Some(ReadinessState::Pending(T)));
    }
    e.advance_time(110);
    for b in ALL {
        assert_eq!(e.readiness(b), Some(ReadinessState::TimedOut(T)));
    }
    assert_refused(present(&mut e, &ALL), &ALL);
    assert_eq!(e.readiness_signalled(T), 0);
    assert_refused(present(&mut e, &ALL[..2]), &ALL[..2]);
    // Nothing was submitted, so nothing is dropped.
    assert!(drain(&mut e).is_empty());
}

#[test]
fn shared_token_failure_on_a_waiting_backend_drops_the_frame_once() {
    let mut e = engine(true);
    pend_all(&mut e, T);
    let sub = present(&mut e, &ALL).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    assert_eq!(e.readiness_failed(T), Ok(3));
    let events = drain(&mut e);
    assert_eq!(count(&events, dropped(sub)), 1, "{events:?}");
    for b in ALL {
        assert_eq!(
            count(&events, DisplayEvent::Released { buffer: b }),
            1,
            "{b:?} in {events:?}"
        );
        assert_eq!(e.readiness(b), Some(ReadinessState::Failed(T)));
    }
    assert_eq!(count(&events, presented(sub)), 0);

    // The withdrawn frame never latches.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT), None);
    assert_refused(present(&mut e, &ALL), &ALL);
}

#[test]
fn shared_token_timeout_on_a_waiting_backend_drops_the_frame_once() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(50));
    pend_all(&mut e, T);
    let sub = present(&mut e, &ALL).unwrap();
    e.advance_time(49);
    assert!(drain(&mut e).is_empty());
    e.advance_time(50);
    let events = drain(&mut e);
    assert_eq!(count(&events, dropped(sub)), 1, "{events:?}");
    for b in ALL {
        assert_eq!(e.readiness(b), Some(ReadinessState::TimedOut(T)));
    }
    // Reported once; a late signal changes nothing.
    e.advance_time(5000);
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.readiness_signalled(T), 0);
}

#[test]
fn begin_write_detaches_only_that_buffer() {
    let mut e = engine(false);
    pend_all(&mut e, T);

    e.begin_write(B).unwrap();
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(T)));
    // A and C are still refused while the token is pending.
    assert_refused(present(&mut e, &[A, C]), &[A, C]);

    // The signal clears the two that remain, and finds nothing for B.
    assert_eq!(e.readiness_signalled(T), 2);
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.readiness(C), None);

    // A and C are good now; B is still being written.
    assert!(present(&mut e, &ALL).is_err());
    let sub = present(&mut e, &[A, C]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(sub)]);
}

#[test]
fn rewriting_one_buffer_does_not_hide_a_failure_for_the_others() {
    let mut e = engine(false);
    pend_all(&mut e, T);
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();

    assert_eq!(e.readiness_failed(T), Ok(2));
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.readiness(B), Some(ReadinessState::Failed(T)));
    assert_eq!(e.readiness(C), Some(ReadinessState::Failed(T)));
    assert_refused(present(&mut e, &ALL), &[B, C]);
    // A alone is fine.
    present(&mut e, &[A]).unwrap();
}

#[test]
fn rewriting_with_another_token_leaves_the_rest_on_the_first() {
    let mut e = engine(false);
    pend_all(&mut e, T);
    e.begin_write(C).unwrap();
    e.finish_write_pending(C, U).unwrap();

    assert_eq!(e.readiness_signalled(T), 2);
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.readiness(B), None);
    assert_eq!(e.readiness(C), Some(ReadinessState::Pending(U)));
    assert_refused(present(&mut e, &ALL), &[C]);
    assert_eq!(e.readiness_signalled(U), 1);
    present(&mut e, &ALL).unwrap();
}
