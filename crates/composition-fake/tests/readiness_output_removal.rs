//! Buffers with pending readiness (docs/sync-fences.md §3.1) when the output
//! they are shown on goes away, on the fake backend.
//!
//! Host tests only: nothing here runs on a display driver, vkms or a board.
//! Public APIs of `composition-core` and `composition-fake` only.
//!
//! The fake backend has neither hotplug nor a disable operation, so the
//! closest supported things are tested:
//!
//! * a modeset that drops output 0 ([`FakeBackend::set_capabilities`] with
//!   the capabilities of output 1 only), while output 1 stays; and
//! * a device loss ([`FakeBackend::lose_device`]) followed by
//!   [`FakeBackend::restore`], which takes every output away at once.
//!
//! Pinned today: the fake keeps the commit it already holds for a dropped
//! output. The engine refuses new frames for it (`UnknownOutput`), but a
//! token that signals afterwards still lets that old commit latch at the
//! fake. A failed token withdraws it. A device loss forgets everything.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const O0: OutputId = OutputId(0);
const O1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A: BufferId = BufferId(1); // pending on T, shown on O0
const B: BufferId = BufferId(2); // ready, shown on O1
const C: BufferId = BufferId(3); // ready, a later frame on O1
const D: BufferId = BufferId(4); // ready, a fresh frame on O0
const T: ReadyToken = ReadyToken(7);

fn caps(outputs: &[OutputId]) -> Capabilities {
    let mut caps = Capabilities::default();
    for (i, id) in outputs.iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id: *id,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(id.0 + 1),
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

fn show(
    e: &mut Engine<FakeBackend>,
    output: OutputId,
    buffer: BufferId,
) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    e.present(&Frame {
        output,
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

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

fn on_screen(e: &Engine<FakeBackend>, output: OutputId) -> Option<BufferId> {
    e.backend().scanout(output).map(|p| p[0].buffer)
}

/// B on screen at O1; A, pending on T, committed and waited for at O0.
fn setup() -> (Engine<FakeBackend>, SubmissionId, SubmissionId) {
    let mut backend = FakeBackend::new(caps(&[O0, O1]));
    backend.set_waits_for_readiness(true);
    let mut e = Engine::new(backend);
    for buffer in [A, B, C, D] {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        e.register_buffer(buffer, info).unwrap();
    }
    e.finish_write(B).unwrap();
    let b = show(&mut e, O1, B).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(O1, b)]);
    e.finish_write_pending(A, T).unwrap();
    let a = show(&mut e, O0, A).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty(), "A must not latch while pending");
    (e, a, b)
}

/// The modeset that drops O0; its event is drained.
fn drop_o0(e: &mut Engine<FakeBackend>) {
    e.backend_mut().set_capabilities(caps(&[O1]));
    assert_eq!(drain(e), [DisplayEvent::CapabilitiesChanged]);
}

#[test]
fn modeset_dropping_the_output_refuses_new_frames_and_never_latches_pending() {
    let (mut e, _a, _b) = setup();
    drop_o0(&mut e);
    // Frames for the gone output are refused by the planner, no panic.
    assert!(matches!(
        show(&mut e, O0, D),
        Err(Error::Plan(PlanError::UnknownOutput(O0)))
    ));
    // A is still pending: it was never latched, and vsyncs change nothing.
    for _ in 0..3 {
        e.backend_mut().vsync();
    }
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e, O0), None);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
}

#[test]
fn second_output_keeps_presenting_through_the_removal() {
    let (mut e, _a, b) = setup();
    drop_o0(&mut e);
    e.finish_write(C).unwrap();
    let c = show(&mut e, O1, C).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(O1, c), DisplayEvent::Released { buffer: B }]
    );
    assert_eq!(on_screen(&e, O1), Some(C));
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    let _ = b;
}

#[test]
fn failure_after_removal_drops_the_pending_submission_once() {
    let (mut e, a, _b) = setup();
    drop_o0(&mut e);
    assert_eq!(e.readiness_failed(T).unwrap(), 1);
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: O0,
                submission: a
            },
            DisplayEvent::Released { buffer: A }
        ]
    );
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    assert_eq!(e.backend().failed_tokens(), [T]);
    // Never latched, later signals and failures change nothing.
    assert_eq!(e.readiness_failed(T).unwrap(), 0);
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e, O0), None);
    // O1 is untouched.
    assert_eq!(on_screen(&e, O1), Some(B));
}

#[test]
fn signal_after_removal_does_not_panic_and_the_fake_latches_its_old_commit() {
    let (mut e, a, _b) = setup();
    drop_o0(&mut e);
    e.backend_mut().signal_token(T);
    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);
    e.backend_mut().vsync();
    // Pinned: the fake still holds the commit for the dropped output.
    assert_eq!(drain(&mut e), [presented(O0, a)]);
    assert_eq!(on_screen(&e, O0), Some(A));
    // A repeated signal is a no-op.
    assert_eq!(e.readiness_signalled(T), 0);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
}

#[test]
fn reenabled_output_presents_a_fresh_signalled_buffer() {
    let (mut e, a, _b) = setup();
    drop_o0(&mut e);
    assert_eq!(e.readiness_failed(T).unwrap(), 1);
    drain(&mut e);
    // The modeset brings O0 back.
    e.backend_mut().set_capabilities(caps(&[O0, O1]));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    // A stays refused until written again.
    assert!(show(&mut e, O0, A).is_err());
    e.finish_write(D).unwrap();
    let d = show(&mut e, O0, D).unwrap();
    assert!(d > a);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(O0, d)]);
    assert_eq!(on_screen(&e, O0), Some(D));
    assert_eq!(on_screen(&e, O1), Some(B));
}

#[test]
fn device_loss_takes_both_outputs_and_pending_is_never_latched() {
    let (mut e, a, b) = setup();
    e.backend_mut().lose_device();
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Dropped {
        output: O0,
        submission: a
    }));
    assert!(events.contains(&DisplayEvent::Released { buffer: A }));
    assert!(events.contains(&DisplayEvent::Released { buffer: B }));
    assert!(events.contains(&DisplayEvent::DeviceLost));
    assert!(!events.contains(&presented(O0, a)));
    let _ = b;
    assert_eq!(on_screen(&e, O0), None);
    assert_eq!(on_screen(&e, O1), None);
    assert!(show(&mut e, O0, D).is_err());
}

#[test]
fn signal_or_failure_after_device_loss_changes_nothing_visible() {
    let (mut e, _a, _b) = setup();
    e.backend_mut().lose_device();
    drain(&mut e);
    e.backend_mut().signal_token(T);
    let _ = e.readiness_signalled(T);
    let _ = e.readiness_failed(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(on_screen(&e, O0), None);
    assert_eq!(on_screen(&e, O1), None);
}

#[test]
fn restored_device_presents_fresh_buffers_again() {
    let (mut e, _a, _b) = setup();
    e.backend_mut().lose_device();
    drain(&mut e);
    e.backend_mut().restore(caps(&[O0, O1]));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    e.finish_write(D).unwrap();
    let d = show(&mut e, O0, D).unwrap();
    e.finish_write(C).unwrap();
    let c = show(&mut e, O1, C).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&presented(O0, d)));
    assert!(events.contains(&presented(O1, c)));
    assert_eq!(on_screen(&e, O0), Some(D));
    assert_eq!(on_screen(&e, O1), Some(C));
}
