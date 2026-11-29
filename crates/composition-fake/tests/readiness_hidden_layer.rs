//! Pending readiness on a hidden or never-shown layer (docs/sync-fences.md
//! §3.1), on the fake backend.
//!
//! The engine has no visibility flag on a layer. "Hidden" here is the nearest
//! public equivalent: a layer whose destination lies wholly outside the
//! output area, which the planner clips away (it gets no plane). "Never
//! shown" is a layer that is only ever presented off screen, or is in no
//! frame at all, until it is moved on screen. Zero alpha is not used: the
//! planner still puts such a layer on a plane.
//!
//! Host tests only, public APIs only.

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const SMALL: Rect = Rect::new(0, 0, 64, 64);
/// Wholly outside the 640x480 output.
const OFF: Rect = Rect::new(1000, 1000, 64, 64);

const BG: BufferId = BufferId(1);
const OV: BufferId = BufferId(2);

const T: ReadyToken = ReadyToken(51);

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
    for (id, kind, z) in [(1, PlaneKind::Primary, 0), (2, PlaneKind::Overlay, 1)] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            zpos: Zpos::Fixed(z),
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

/// BG ready; OV finished with the pending token T.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for buffer in [BG, OV] {
        e.register_buffer(buffer, info()).unwrap();
    }
    e.finish_write(BG).unwrap();
    e.finish_write_pending(OV, T).unwrap();
    e
}

fn present_ov(e: &mut Engine<FakeBackend>, shown: bool) -> Result<SubmissionId, Error> {
    let d = if shown { SMALL } else { OFF };
    e.present(&Frame {
        output: OUT,
        layers: &[Layer::new(BG, FULL, FULL, 0), Layer::new(OV, SMALL, d, 1)],
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn scanned(e: &Engine<FakeBackend>) -> Vec<BufferId> {
    e.backend()
        .scanout(OUT)
        .map(|s| s.iter().map(|p| p.buffer).collect())
        .unwrap_or_default()
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn not_ready() -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(OV)))
}

/// (a) A pending buffer on a hidden layer is not scanned out, and hiding it
/// neither signals, fails nor drops its token.
#[test]
fn hidden_pending_layer_is_not_scanned_out_and_token_untouched() {
    for waits in [true, false] {
        let mut e = engine(waits);
        let sub = present_ov(&mut e, false).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(sub)]);
        assert_eq!(scanned(&e), [BG], "waits={waits}");
        assert_eq!(e.readiness(OV), Some(ReadinessState::Pending(T)));
        assert!(e.backend().waiting_tokens(OUT).is_empty());
        // Hiding it again changes nothing.
        let again = present_ov(&mut e, false).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(again)]);
        assert_eq!(e.readiness(OV), Some(ReadinessState::Pending(T)));
        assert_eq!(scanned(&e), [BG]);
    }
}

/// (b) Shown again while pending: held on a waiting backend, refused on a
/// non-waiting one; after the signal it is presented.
#[test]
fn shown_again_while_pending_is_held_then_presented() {
    let mut e = engine(true);
    present_ov(&mut e, false).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);

    let shown = present_ov(&mut e, true).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty(), "held while pending");
    assert_eq!(scanned(&e), [BG]);
    assert_eq!(e.buffer_state(OV), Some(BufferState::Submitted));
    assert_eq!(e.backend().waiting_tokens(OUT), [T]);

    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().signal_token(T);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(shown)));
    assert_eq!(scanned(&e), [BG, OV]);
}

#[test]
fn shown_again_while_pending_is_refused_without_a_waiting_backend() {
    let mut e = engine(false);
    present_ov(&mut e, false).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);

    assert_eq!(present_ov(&mut e, true), not_ready());
    assert_eq!(e.backend().commit_count(), 1, "only the hidden frame");
    assert_eq!(scanned(&e), [BG]);

    assert_eq!(e.readiness_signalled(T), 1);
    let shown = present_ov(&mut e, true).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(shown)));
    assert_eq!(scanned(&e), [BG, OV]);
}

/// (c) Hidden while pending, then the token fails or times out. The hidden
/// frame holds nothing on the token, so there is nothing to drop; the
/// refusal shows when the layer is shown, as for a visible layer.
#[test]
fn hidden_then_token_fails_is_refused_when_shown() {
    for waits in [true, false] {
        let mut e = engine(waits);
        present_ov(&mut e, false).unwrap();
        e.backend_mut().vsync();
        drain(&mut e);

        assert_eq!(e.readiness_failed(T), Ok(1));
        assert_eq!(e.readiness(OV), Some(ReadinessState::Failed(T)));
        // No drop for the hidden frame: it was already presented.
        assert!(drain(&mut e).is_empty());
        assert_eq!(scanned(&e), [BG]);
        assert_eq!(present_ov(&mut e, true), not_ready(), "waits={waits}");
        // The hidden form keeps presenting.
        let hidden = present_ov(&mut e, false).unwrap();
        e.backend_mut().vsync();
        assert!(drain(&mut e).contains(&presented(hidden)));
    }
}

#[test]
fn hidden_then_token_times_out_is_refused_when_shown() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(100));
    present_ov(&mut e, false).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);

    e.advance_time(100);
    assert_eq!(e.readiness(OV), Some(ReadinessState::TimedOut(T)));
    assert!(drain(&mut e).is_empty(), "nothing waited on the token");
    assert_eq!(scanned(&e), [BG]);
    assert_eq!(present_ov(&mut e, true), not_ready());
    assert!(e.backend().waiting_tokens(OUT).is_empty());
}

/// (d) A layer never shown, with a pending buffer, signalled, then shown:
/// presents on the next frame.
#[test]
fn never_shown_signalled_then_shown_presents_next_frame() {
    for waits in [true, false] {
        let mut e = engine(waits);
        // Never in any frame so far; BG alone is on screen.
        let bg = e
            .present(&Frame {
                output: OUT,
                layers: &[Layer::new(BG, FULL, FULL, 0)],
            })
            .unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(bg)]);

        assert_eq!(e.readiness_signalled(T), 1);
        assert_eq!(e.readiness(OV), None);
        e.backend_mut().signal_token(T);
        let shown = present_ov(&mut e, true).unwrap();
        e.backend_mut().vsync();
        assert!(drain(&mut e).contains(&presented(shown)), "waits={waits}");
        assert_eq!(scanned(&e), [BG, OV]);
    }
}

#[test]
fn never_shown_off_screen_signalled_then_shown_presents() {
    let mut e = engine(true);
    present_ov(&mut e, false).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(e.readiness_signalled(T), 1);
    e.backend_mut().signal_token(T);
    let shown = present_ov(&mut e, true).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(shown)));
    assert_eq!(scanned(&e), [BG, OV]);
}
