//! An output is connected while a buffer's readiness token is pending
//! (docs/sync-fences.md §3.1), on the fake backend.
//!
//! Hotplug on the fake is `set_capabilities` with one more output and its
//! planes; the engine reports `CapabilitiesChanged`. Disconnect is covered
//! by `readiness_output_removal.rs`.
//!
//! HOST EVIDENCE ONLY. The fake models no HPD, EDID or modeset; nothing here
//! is claimed for vkms or hardware, nor for M1 to M3. Public APIs only.

#![forbid(unsafe_code)]

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const A: OutputId = OutputId(0);
const B: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const BUF: BufferId = BufferId(1);
const PLAIN: BufferId = BufferId(2);
const PLAIN2: BufferId = BufferId(3);
const T: ReadyToken = ReadyToken(77);

fn caps(outputs: &[OutputId]) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
        ..Capabilities::default()
    };
    for (i, out) in outputs.iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id: *out,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(i as u32 + 1),
            kind: PlaneKind::Primary,
            outputs: 1 << i,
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

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// Output A only; the buffers registered and the plain ones finished. BUF
/// stays writable: the test finishes it with or without a token.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(&[A]));
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for b in [BUF, PLAIN, PLAIN2] {
        e.register_buffer(b, info()).unwrap();
    }
    e.finish_write(PLAIN).unwrap();
    e.finish_write(PLAIN2).unwrap();
    e
}

fn plug_b(e: &mut Engine<FakeBackend>) {
    e.backend_mut().set_capabilities(caps(&[A, B]));
    assert_eq!(drain(e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs.len(), 2);
}

fn show(e: &mut Engine<FakeBackend>, out: OutputId, b: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(b, FULL, FULL, 0)];
    e.present(&Frame {
        output: out,
        layers: &layers,
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn refused(b: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(b)))
}

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

#[test]
fn pending_buffer_shown_on_a_stays_refused_after_b_appears() {
    let mut e = engine(true);
    e.finish_write_pending(BUF, T).unwrap();
    let s = show(&mut e, A, BUF).unwrap();
    assert_eq!(e.backend().waiting_tokens(A), [T]);

    plug_b(&mut e);

    // Still waiting, still protected, nothing leaked to B.
    assert_eq!(e.readiness(BUF), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(BUF), Some(BufferState::Submitted));
    assert_eq!(e.backend().waiting_tokens(A), [T]);
    assert!(e.backend().waiting_tokens(B).is_empty());
    assert!(e.backend().scanout(B).is_none_or(|s| s.is_empty()));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());

    // Signalling afterwards still releases A's submission.
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(A, s)));
}

/// A backend that does not wait refuses the pending buffer on A before and
/// after B appears, and on B too.
#[test]
fn pending_buffer_stays_refused_on_a_after_b_appears_without_waiting() {
    let mut e = engine(false);
    e.finish_write_pending(BUF, T).unwrap();
    assert_eq!(show(&mut e, A, BUF), refused(BUF));
    plug_b(&mut e);
    assert_eq!(show(&mut e, A, BUF), refused(BUF));
    assert_eq!(show(&mut e, B, BUF), refused(BUF));
    assert_eq!(e.readiness(BUF), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(BUF), Some(BufferState::Ready));
    assert!(e.backend().readiness_log().is_empty());
}

#[test]
fn same_buffer_on_new_output_is_refused_until_signalled() {
    let mut e = engine(false);
    e.finish_write_pending(BUF, T).unwrap();
    plug_b(&mut e);
    let commits = e.backend().commit_count();

    assert_eq!(show(&mut e, B, BUF), refused(BUF));
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.readiness(BUF), Some(ReadinessState::Pending(T)));

    // One buffer was waiting for T (it counts although it was refused).
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(BUF), None);
    let s = show(&mut e, B, BUF).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(B, s)));
}

/// On a waiting backend the new output accepts the pending buffer but does
/// not latch it until the token is signalled at the backend.
#[test]
fn same_buffer_on_new_output_waits_for_the_token() {
    let mut e = engine(true);
    e.finish_write_pending(BUF, T).unwrap();
    plug_b(&mut e);

    let s = show(&mut e, B, BUF).unwrap();
    assert_eq!(e.backend().waiting_tokens(B), [T]);
    e.backend_mut().vsync();
    assert!(!drain(&mut e).contains(&presented(B, s)));
    assert!(e.backend().scanout(B).is_none_or(|s| s.is_empty()));

    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(B, s)));
}

#[test]
fn readiness_timeout_across_hotplug_is_an_observable_drop() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    e.advance_time(1000);
    e.finish_write_pending(BUF, T).unwrap();
    let s = show(&mut e, A, BUF).unwrap();

    plug_b(&mut e);
    e.advance_time(1099);
    assert!(drain(&mut e).is_empty());

    e.advance_time(1100);
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: A,
                submission: s,
            },
            DisplayEvent::Released { buffer: BUF },
        ]
    );
    assert_eq!(e.readiness(BUF), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);

    // Refused on both outputs, old and new.
    assert_eq!(show(&mut e, A, BUF), refused(BUF));
    assert_eq!(show(&mut e, B, BUF), refused(BUF));
}

#[test]
fn caller_without_tokens_sees_the_same_across_a_hotplug() {
    let mut e = engine(true);
    e.finish_write(BUF).unwrap();
    let s1 = show(&mut e, A, BUF).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(A, s1)));

    plug_b(&mut e);
    assert_eq!(e.readiness(BUF), None);

    let s2 = show(&mut e, A, PLAIN).unwrap();
    let s3 = show(&mut e, B, PLAIN2).unwrap();
    assert!(s1 < s2 && s2 < s3);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&presented(A, s2)));
    assert!(events.contains(&presented(B, s3)));

    assert!(e.backend().readiness_log().is_empty());
    assert!(e.backend().failed_tokens().is_empty());
    for b in [BUF, PLAIN, PLAIN2] {
        assert_eq!(e.readiness(b), None);
    }
}
