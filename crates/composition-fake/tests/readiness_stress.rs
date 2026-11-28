//! Many-frame stress of the readiness token (docs/sync-fences.md §3.1)
//! against the fake backend.
//!
//! Deterministic: token values and signal orders come from the frame
//! number, with no randomness. Host tests only; nothing here says anything
//! about hardware.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const FRAMES: u64 = 1000;
const BUFFERS: [BufferId; 3] = [BufferId(1), BufferId(2), BufferId(3)];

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
        id: PlaneId(1),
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

/// A non-waiting backend: pending readiness refuses a frame.
fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    for buffer in BUFFERS {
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

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// Shows `buffer` (already ready), latches it and checks the events.
/// Returns the buffer released by it, if any.
fn present_and_latch(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Option<BufferId> {
    let submission = show(engine, buffer).unwrap();
    engine.backend_mut().vsync();
    let mut released = None;
    let mut presented = false;
    for event in drain(engine) {
        match event {
            DisplayEvent::Presented { submission: s, .. } => {
                assert_eq!(s, submission);
                presented = true;
            }
            DisplayEvent::Released { buffer } => {
                assert!(released.replace(buffer).is_none(), "released twice");
            }
            other => panic!("unexpected event {other:?}"),
        }
    }
    assert!(presented);
    assert_eq!(engine.buffer_state(buffer), Some(BufferState::Scanning));
    released
}

/// Signals pending tokens in an order that rotates with the frame, and
/// checks after each signal that exactly that buffer became ready.
#[test]
fn stress_signals_out_of_order_over_many_frames() {
    const ORDERS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [2, 1, 0],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [0, 2, 1],
    ];
    let mut e = engine();
    let mut on_screen: Option<BufferId> = None;
    for frame in 0..FRAMES {
        let tokens: Vec<ReadyToken> = (0..3).map(|i| ReadyToken(frame * 3 + i)).collect();
        // Every buffer not on screen is written with its own token.
        let mut idle = Vec::new();
        for (i, buffer) in BUFFERS.iter().enumerate() {
            if on_screen == Some(*buffer) {
                continue;
            }
            if frame > 0 {
                e.begin_write(*buffer).unwrap();
            }
            e.finish_write_pending(*buffer, tokens[i]).unwrap();
            idle.push(i);
        }
        for &i in &idle {
            assert_eq!(
                e.readiness(BUFFERS[i]),
                Some(ReadinessState::Pending(tokens[i]))
            );
            assert_eq!(show(&mut e, BUFFERS[i]), not_ready(BUFFERS[i]));
        }
        let order = ORDERS[(frame % 6) as usize];
        let mut signalled = Vec::new();
        for i in order.into_iter().filter(|i| idle.contains(i)) {
            assert_eq!(e.readiness_signalled(tokens[i]), 1);
            signalled.push(i);
            for &j in &idle {
                let expect = if signalled.contains(&j) {
                    None
                } else {
                    Some(ReadinessState::Pending(tokens[j]))
                };
                assert_eq!(e.readiness(BUFFERS[j]), expect, "frame {frame}");
            }
        }
        let pick = idle[(frame as usize) % idle.len()];
        let released = present_and_latch(&mut e, BUFFERS[pick]);
        assert_eq!(released, on_screen, "frame {frame}");
        on_screen = Some(BUFFERS[pick]);
    }
}

/// One token value used for every frame, again and again, after the buffer
/// it named was released.
#[test]
fn stress_token_value_reused_after_release() {
    let mut e = engine();
    let t = ReadyToken(42);
    let mut on_screen: Option<BufferId> = None;
    for frame in 0..FRAMES {
        let buffer = BUFFERS[(frame % 3) as usize];
        if frame >= 3 {
            e.begin_write(buffer).unwrap();
        }
        e.finish_write_pending(buffer, t).unwrap();
        assert_eq!(e.readiness(buffer), Some(ReadinessState::Pending(t)));
        assert_eq!(show(&mut e, buffer), not_ready(buffer));
        // Only the buffer written now is pending on the shared value.
        assert_eq!(e.readiness_signalled(t), 1, "frame {frame}");
        assert_eq!(e.readiness_signalled(t), 0);
        let released = present_and_latch(&mut e, buffer);
        assert_eq!(released, on_screen, "frame {frame}");
        on_screen = Some(buffer);
        if let Some(old) = released {
            // A signal of the reused value never touches a released buffer.
            assert_eq!(e.readiness(old), None);
            assert_eq!(e.buffer_state(old), Some(BufferState::Ready));
        }
    }
}

/// Tokens that were never given, or are already signalled or failed, leave
/// every other buffer alone.
#[test]
fn stress_stale_and_unknown_signals_change_nothing() {
    let mut e = engine();
    let [a, b, c] = BUFFERS;
    let ta = ReadyToken(1_000_000);
    let tb = ReadyToken(2_000_000);
    e.finish_write_pending(a, ta).unwrap();
    e.finish_write_pending(b, tb).unwrap();
    e.finish_write(c).unwrap();
    for frame in 0..FRAMES {
        let stale = [
            ReadyToken(frame),
            ReadyToken(u64::MAX - frame),
            ReadyToken(1_000_001 + frame),
        ];
        for token in stale {
            assert_eq!(e.readiness_signalled(token), 0);
            assert_eq!(e.readiness_failed(token), Ok(0));
        }
        assert_eq!(e.readiness(a), Some(ReadinessState::Pending(ta)));
        assert_eq!(e.readiness(b), Some(ReadinessState::Pending(tb)));
        assert_eq!(e.readiness(c), None);
        assert_eq!(show(&mut e, a), not_ready(a));
    }
    assert!(drain(&mut e).is_empty());
    // The real tokens still work, independently.
    assert_eq!(e.readiness_signalled(tb), 1);
    assert_eq!(e.readiness(a), Some(ReadinessState::Pending(ta)));
    assert_eq!(e.readiness(b), None);
    show(&mut e, b).unwrap();
    // An unregistered buffer forgets its token; a later signal of it does
    // not touch the others.
    e.unregister_buffer(a).unwrap();
    assert_eq!(e.readiness(a), None);
    assert_eq!(e.readiness_signalled(ta), 0);
    assert_eq!(e.readiness(b), None);
}

/// A late signal of a failed token does not revive the buffer, and a write
/// that reuses the token value starts pending anew.
#[test]
fn stress_late_signal_after_failure_changes_nothing() {
    let mut e = engine();
    let a = BUFFERS[0];
    let t = ReadyToken(5);
    e.finish_write_pending(a, t).unwrap();
    for frame in 0..FRAMES {
        assert_eq!(e.readiness_failed(t), Ok(1));
        assert_eq!(e.readiness(a), Some(ReadinessState::Failed(t)));
        assert_eq!(e.readiness_signalled(t), 0);
        assert_eq!(show(&mut e, a), not_ready(a), "frame {frame}");
        e.begin_write(a).unwrap();
        e.finish_write_pending(a, t).unwrap();
        assert_eq!(e.readiness(a), Some(ReadinessState::Pending(t)));
    }
    assert_eq!(e.readiness_signalled(t), 1);
    show(&mut e, a).unwrap();
}

/// A buffer finished with a token, then written again and finished plainly:
/// the old token is forgotten, so neither its signal nor its failure applies.
#[test]
fn stress_plain_rewrite_after_pending_write() {
    let mut e = engine();
    let t = ReadyToken(9);
    let mut on_screen: Option<BufferId> = None;
    for frame in 0..FRAMES {
        // Alternate two buffers; the one shown two frames ago is released.
        let buffer = BUFFERS[(frame % 2) as usize];
        if frame >= 2 {
            e.begin_write(buffer).unwrap();
        }
        e.finish_write_pending(buffer, t).unwrap();
        assert_eq!(show(&mut e, buffer), not_ready(buffer));
        e.begin_write(buffer).unwrap();
        assert_eq!(e.readiness(buffer), None);
        // Being written: not shown.
        assert!(show(&mut e, buffer).is_err());
        e.finish_write(buffer).unwrap();
        assert_eq!(e.readiness(buffer), None);
        // The old token is gone: failing or signalling it finds nothing,
        // and the plainly finished buffer is not refused.
        assert_eq!(e.readiness_failed(t), Ok(0), "frame {frame}");
        assert_eq!(e.readiness_signalled(t), 0);
        let released = present_and_latch(&mut e, buffer);
        assert_eq!(released, on_screen, "frame {frame}");
        on_screen = Some(buffer);
    }
}
