//! SoW §7 "no scanout of a partially rendered or unready buffer", with
//! readiness tokens instead of the caller's bare promise. Host tests on the
//! fake backend only.
//!
//! The same scenarios as `sow7_unready_scanout.rs`: while a token is pending
//! the buffer is in no committed frame and never on screen, a signal lets the
//! next present scan it out, a failure or timeout never does and is
//! observable, and the previously shown buffer stays on screen throughout.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const OLD: BufferId = BufferId(1);
const NEW: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(5);

fn caps() -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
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

fn show(e: &mut Engine<FakeBackend>, b: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(b, FULL, FULL, 0)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        events.push(ev);
    }
    events
}

fn on_screen(e: &Engine<FakeBackend>) -> Option<BufferId> {
    e.backend().scanout(OUT).map(|p| p[0].buffer)
}

fn not_ready(b: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(b)))
}

/// OLD is on screen (finished without a token); NEW is registered.
fn setup(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for b in [OLD, NEW] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(b, info).unwrap();
    }
    e.finish_write(OLD).unwrap();
    let sub = show(&mut e, OLD).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }]
    );
    assert_eq!(on_screen(&e), Some(OLD));
    e
}

#[test]
fn pending_token_never_reaches_a_commit_and_the_old_frame_stays() {
    let mut e = setup(false);
    let commits = e.backend().commit_count();
    e.finish_write_pending(NEW, T).unwrap();

    for _ in 0..3 {
        assert_eq!(show(&mut e, NEW), not_ready(NEW));
        e.backend_mut().vsync();
    }
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(on_screen(&e), Some(OLD));
    assert_eq!(e.buffer_state(OLD), Some(BufferState::Scanning));
    assert!(drain(&mut e).is_empty());
}

#[test]
fn signalled_token_lets_the_next_present_scan_it_out() {
    let mut e = setup(false);
    e.finish_write_pending(NEW, T).unwrap();
    assert_eq!(show(&mut e, NEW), not_ready(NEW));
    assert_eq!(on_screen(&e), Some(OLD));

    assert_eq!(e.readiness_signalled(T), 1);
    let sub = show(&mut e, NEW).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: sub
            },
            DisplayEvent::Released { buffer: OLD }
        ]
    );
    assert_eq!(on_screen(&e), Some(NEW));
}

#[test]
fn waiting_backend_holds_the_frame_until_the_signal_then_scans_out() {
    let mut e = setup(true);
    e.finish_write_pending(NEW, T).unwrap();
    let sub = show(&mut e, NEW).unwrap();

    // Committed but waiting: vertical blanks never show it.
    for _ in 0..3 {
        e.backend_mut().vsync();
        assert_eq!(on_screen(&e), Some(OLD));
    }
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);

    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().vsync();
    assert_eq!(on_screen(&e), Some(NEW));
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: sub
            },
            DisplayEvent::Released { buffer: OLD }
        ]
    );
}

#[test]
fn failed_token_is_never_scanned_out_and_is_observable() {
    let mut e = setup(true);
    e.finish_write_pending(NEW, T).unwrap();
    let sub = show(&mut e, NEW).unwrap();
    assert_eq!(e.readiness_failed(T), Ok(1));

    // Observable as an event, a state and a refusal.
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: sub
            },
            DisplayEvent::Released { buffer: NEW }
        ]
    );
    assert_eq!(e.readiness(NEW), Some(ReadinessState::Failed(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);
    assert_eq!(show(&mut e, NEW), not_ready(NEW));

    // A late signal at either side does not resurrect it.
    e.readiness_signalled(T);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(on_screen(&e), Some(OLD));
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(e.buffer_state(OLD), Some(BufferState::Scanning));
    assert!(drain(&mut e).is_empty());
}

#[test]
fn timed_out_token_is_never_scanned_out_and_is_observable() {
    let mut e = setup(true);
    e.set_readiness_timeout(Some(50));
    e.advance_time(1000);
    e.finish_write_pending(NEW, T).unwrap();
    let sub = show(&mut e, NEW).unwrap();

    e.advance_time(1049);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e), Some(OLD));

    e.advance_time(1050);
    assert_eq!(e.readiness(NEW), Some(ReadinessState::TimedOut(T)));
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: sub
            },
            DisplayEvent::Released { buffer: NEW }
        ]
    );
    e.readiness_signalled(T);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert_eq!(on_screen(&e), Some(OLD));
    assert_eq!(show(&mut e, NEW), not_ready(NEW));
    assert!(drain(&mut e).is_empty());
}

#[test]
fn timeout_on_a_non_waiting_backend_is_a_refusal_and_the_old_frame_stays() {
    let mut e = setup(false);
    e.set_readiness_timeout(Some(10));
    e.finish_write_pending(NEW, T).unwrap();
    e.advance_time(10);
    assert_eq!(e.readiness(NEW), Some(ReadinessState::TimedOut(T)));
    assert_eq!(show(&mut e, NEW), not_ready(NEW));
    e.backend_mut().vsync();
    assert_eq!(on_screen(&e), Some(OLD));
}

#[test]
fn rewritten_buffer_after_failure_is_shown_while_old_stayed_until_then() {
    let mut e = setup(true);
    e.finish_write_pending(NEW, T).unwrap();
    show(&mut e, NEW).unwrap();
    e.readiness_failed(T).unwrap();
    drain(&mut e);
    assert_eq!(on_screen(&e), Some(OLD));

    e.begin_write(NEW).unwrap();
    assert_eq!(e.readiness(NEW), None);
    e.finish_write(NEW).unwrap();
    let sub = show(&mut e, NEW).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(on_screen(&e), Some(NEW));
}
