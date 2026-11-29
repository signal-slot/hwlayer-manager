//! Readiness tokens (docs/sync-fences.md §3.1) on layers that get no
//! hardware plane, on the fake backend. SoW §7: "no scanout of a partially
//! rendered/unready buffer".
//!
//! Host tests only, public APIs only. Nothing here reached a kernel or a
//! board.
//!
//! composition-core has NO fallback composition path: `planner` maps a frame
//! completely onto hardware planes or rejects it (`PlanError::NoPlane`). The
//! engine never composes a layer into a target or marks it for client
//! composition. So these tests use the two closest equivalents:
//! - a frame with more layers than planes, which the planner rejects as a
//!   whole for lack of planes (the "fallback" layer is the one it could not
//!   place);
//! - a layer entirely off the output, which the planner accepts but gives
//!   no plane.
//!
//! Pinned behaviour, per case of the item:
//! - (a) A pending layer in an over-capacity frame: the whole frame is
//!   refused with `Error::Plan(NoPlane)`, before readiness is looked at, and
//!   the previous frame stays on screen. Nothing reaches the commit. On a
//!   backend that waits for readiness the engine still hands the token to
//!   the backend (`set_readiness`) before planning.
//! - (b) After the token signals, the over-capacity frame is still refused
//!   (there is no fallback); the new content goes through only once the
//!   frame fits on the planes.
//! - (c) A failed or timed-out token: the over-capacity frame is refused with
//!   `NoPlane`, not with the `BufferNotReady` the same layer gets when it fits
//!   on a plane. An off-output layer with a failed token is not refused at
//!   all, because only buffers that got a plane are checked.
//! - (d) Moving a pending layer between a plane, the over-capacity frame,
//!   off the output and a new stacking order never puts it on screen until
//!   its token signals.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const SMALL: Rect = Rect::new(0, 0, 64, 64);
/// Entirely right of the 640x480 output: the planner gives it no plane.
const OFF: Rect = Rect::new(700, 0, 64, 64);

/// Background buffer, always ready.
const BG: BufferId = BufferId(1);
/// Overlay buffer, always ready.
const OV: BufferId = BufferId(2);
/// Buffer finished with the pending token `T`.
const P: BufferId = BufferId(3);

const T: ReadyToken = ReadyToken(77);

/// One output, two planes (primary and overlay): a third layer has no plane.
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

/// BG and OV finished plainly, P with token T.
fn engine(waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for buffer in [BG, OV, P] {
        e.register_buffer(buffer, info()).unwrap();
    }
    e.finish_write(BG).unwrap();
    e.finish_write(OV).unwrap();
    e.finish_write_pending(P, T).unwrap();
    e
}

/// The bottom layer is full screen, the others small; `(buffer, dst)` pairs.
fn present_at(
    e: &mut Engine<FakeBackend>,
    layers: &[(BufferId, Rect)],
) -> Result<SubmissionId, Error> {
    let layers: Vec<Layer> = layers
        .iter()
        .enumerate()
        .map(|(z, (b, dst))| {
            let src = if *dst == FULL { FULL } else { SMALL };
            Layer::new(*b, src, *dst, z as i32)
        })
        .collect();
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

/// Bottom layer full screen, the rest small and on screen.
fn present(e: &mut Engine<FakeBackend>, buffers: &[BufferId]) -> Result<SubmissionId, Error> {
    let layers: Vec<(BufferId, Rect)> = buffers
        .iter()
        .enumerate()
        .map(|(z, b)| (*b, if z == 0 { FULL } else { SMALL }))
        .collect();
    present_at(e, &layers)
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

fn no_plane_for_third_layer(result: Result<SubmissionId, Error>) {
    assert!(
        matches!(
            result,
            Err(Error::Plan(PlanError::NoPlane { layer: 2, .. }))
        ),
        "{result:?}"
    );
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// Shows [BG, OV] and latches it, as the last ready content.
fn show_ready_frame(e: &mut Engine<FakeBackend>) {
    present(e, &[BG, OV]).unwrap();
    e.backend_mut().vsync();
    drain(e);
    assert_eq!(scanned(e), [BG, OV]);
}

/// (a) and (b), on both a refusing and a waiting backend.
#[test]
fn pending_layer_in_an_over_capacity_frame_refuses_the_whole_frame() {
    for waits in [false, true] {
        let mut e = engine(waits);
        show_ready_frame(&mut e);
        let commits = e.backend().commit_count();

        // (a) The planner rejects the frame before readiness is looked at:
        // NoPlane, not BufferNotReady. The last ready frame stays.
        no_plane_for_third_layer(present(&mut e, &[BG, OV, P]));
        assert_eq!(e.backend().commit_count(), commits);
        assert_eq!(scanned(&e), [BG, OV]);
        assert_eq!(e.readiness(P), Some(ReadinessState::Pending(T)));
        assert!(drain(&mut e).is_empty());
        // A waiting backend is given the token before planning, even for a
        // frame that is then rejected; a refusing one never sees it.
        let given = e.backend().readiness_log().to_vec();
        if waits {
            assert_eq!(given, [(P, T)]);
        } else {
            assert!(given.is_empty());
        }

        // (b) Signalled: still no fallback for the over-capacity frame.
        // §3.1 expects signalled content to go through; here nothing goes
        // through until the frame fits on the planes (no fallback path).
        assert_eq!(e.readiness_signalled(T), 1);
        e.backend_mut().signal_token(T);
        no_plane_for_third_layer(present(&mut e, &[BG, OV, P]));
        assert_eq!(e.backend().commit_count(), commits);
        assert_eq!(scanned(&e), [BG, OV]);

        let sub = present(&mut e, &[BG, P]).unwrap();
        e.backend_mut().vsync();
        assert!(drain(&mut e).contains(&DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }));
        assert_eq!(scanned(&e), [BG, P]);
    }
}

/// The off-output variant of (a) and (b): the planner accepts the frame but
/// gives the pending layer no plane, so it is neither refused nor shown.
#[test]
fn pending_layer_off_the_output_gets_no_plane_and_is_not_shown() {
    for waits in [false, true] {
        let mut e = engine(waits);
        show_ready_frame(&mut e);

        let sub = present_at(&mut e, &[(BG, FULL), (P, OFF)]).unwrap();
        e.backend_mut().vsync();
        assert!(drain(&mut e).contains(&DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }));
        assert_eq!(scanned(&e), [BG]);
        assert_eq!(e.readiness(P), Some(ReadinessState::Pending(T)));

        // On screen, the plane rules apply again.
        if waits {
            present(&mut e, &[BG, P]).unwrap();
            e.backend_mut().vsync();
            assert!(drain(&mut e).is_empty(), "no latch with T pending");
            assert_eq!(scanned(&e), [BG]);
        } else {
            assert_eq!(present(&mut e, &[BG, P]), not_ready(P));
        }

        assert_eq!(e.readiness_signalled(T), 1);
        e.backend_mut().signal_token(T);
        present(&mut e, &[BG, P]).unwrap();
        e.backend_mut().vsync();
        drain(&mut e);
        assert_eq!(scanned(&e), [BG, P]);
    }
}

/// (c) A failed or timed-out token on the layer without a plane.
#[test]
fn failed_or_timed_out_token_on_a_layer_without_a_plane() {
    for waits in [false, true] {
        for timed_out in [false, true] {
            let mut e = engine(waits);
            show_ready_frame(&mut e);
            if timed_out {
                e.set_readiness_timeout(Some(10));
                e.advance_time(1_000);
                assert_eq!(e.readiness(P), Some(ReadinessState::TimedOut(T)));
            } else {
                assert_eq!(e.readiness_failed(T), Ok(1));
                assert_eq!(e.readiness(P), Some(ReadinessState::Failed(T)));
            }
            // Nothing in flight used P: nothing to drop.
            assert!(drain(&mut e).is_empty());
            let commits = e.backend().commit_count();

            // On a plane the layer is refused with BufferNotReady...
            assert_eq!(present(&mut e, &[BG, P]), not_ready(P));
            // ...but in the over-capacity frame the refusal is NoPlane. The
            // frame is refused either way, yet the reason differs from the
            // plane case: the readiness failure is not what the caller sees.
            no_plane_for_third_layer(present(&mut e, &[BG, OV, P]));
            assert_eq!(e.backend().commit_count(), commits);
            assert_eq!(scanned(&e), [BG, OV]);

            // Off the output, a failed buffer is not checked at all and the
            // frame goes through without it.
            let sub = present_at(&mut e, &[(BG, FULL), (P, OFF)]).unwrap();
            e.backend_mut().vsync();
            assert!(drain(&mut e).contains(&DisplayEvent::Presented {
                output: OUT,
                submission: sub
            }));
            assert_eq!(scanned(&e), [BG]);
        }
    }
}

/// (d) The pending layer moves between a plane, the over-capacity frame,
/// off the output and other stacking orders: never on screen until T
/// signals.
#[test]
fn pending_layer_moving_between_plane_and_no_plane_is_never_shown() {
    let frames: [&[(BufferId, Rect)]; 7] = [
        &[(BG, FULL), (P, SMALL)],
        &[(BG, FULL), (OV, SMALL), (P, SMALL)],
        &[(BG, FULL), (P, OFF)],
        &[(P, FULL), (BG, SMALL)],
        &[(BG, FULL), (P, SMALL), (OV, SMALL)],
        &[(BG, FULL), (OV, SMALL)],
        &[(P, FULL), (OV, SMALL), (BG, SMALL)],
    ];
    for waits in [false, true] {
        let mut e = engine(waits);
        show_ready_frame(&mut e);
        for _round in 0..2 {
            for layers in frames {
                let _ = present_at(&mut e, layers);
                e.backend_mut().vsync();
                drain(&mut e);
                assert!(
                    !scanned(&e).contains(&P),
                    "waits={waits}: P shown with T pending after {layers:?}"
                );
                assert_eq!(e.readiness(P), Some(ReadinessState::Pending(T)));
            }
        }
        assert_eq!(e.readiness_signalled(T), 1);
        e.backend_mut().signal_token(T);
        present_at(&mut e, frames[0]).unwrap();
        e.backend_mut().vsync();
        drain(&mut e);
        assert_eq!(scanned(&e), [BG, P]);
    }
}
