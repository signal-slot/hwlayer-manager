//! Engine-side flip and Latched counts on the recorded NanoPC-T6 RK3588
//! (Rockchip VOP2) topology: a primary plane plus one overlay per frame.
//!
//! This is NOT a hardware measurement. It pins what `composition-core`'s
//! `Engine` does with the fake backend's one-event-per-commit model, i.e. the
//! engine side of RK3588 design question Q9 (overlay flip and Latched
//! semantics). How VOP2 on a real board times its flip events, and whether it
//! delivers one event per commit, is for the board session to measure. Nothing
//! below says how the kernel behaves.
//!
//! The topology is the one the sibling tests record (observed 2026-11-27,
//! kernel 6.18.55-current-rockchip64): Cluster primary 33 taking AFBC, Esmart
//! overlay 57 taking linear formats, both reaching `video_port0`, zpos 0..=7,
//! no scaling. The engine semantics under test are those in
//! `docs/composition-drm-latch-path.md` section 4 for `replace_pending ==
//! false`, the default and the value of every profile: a second commit while
//! one is pending is refused by the engine as `PresentError::Busy`, before
//! any backend call.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const AFBC_1: Modifier = Modifier(0x800_0000_0000_0001);
const PRIMARY: u32 = 33;
const OVERLAY: u32 = 57;

fn plane(id: u32, kind: PlaneKind, format: FormatModifier) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 7 },
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        scaling: None,
        transforms: 0,
        ..PlaneCaps::default()
    };
    caps.formats.push(format).unwrap();
    caps
}

fn engine() -> Engine<FakeBackend> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(
            PRIMARY,
            PlaneKind::Primary,
            FormatModifier {
                format: PixelFormat::XRGB8888,
                modifier: AFBC_1,
            },
        ))
        .unwrap();
    caps.planes
        .push(plane(
            OVERLAY,
            PlaneKind::Overlay,
            FormatModifier::linear(PixelFormat::ARGB8888),
        ))
        .unwrap();
    assert!(!caps.replace_pending, "the default the profiles leave");
    let mut engine = Engine::new(FakeBackend::new(caps));
    // Two sets of (primary, overlay) buffers: frame n uses set n % 2, so a
    // frame never reuses the buffers of the one still on screen.
    for (id, format, modifier) in [
        (1, PixelFormat::XRGB8888, AFBC_1),
        (2, PixelFormat::ARGB8888, Modifier::LINEAR),
        (3, PixelFormat::XRGB8888, AFBC_1),
        (4, PixelFormat::ARGB8888, Modifier::LINEAR),
    ] {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: SCREEN,
                    format,
                    modifier,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, set: u32) -> Result<SubmissionId, Error> {
    let full = Rect::new(0, 0, 1920, 1080);
    let overlay = Rect::new(100, 100, 400, 300);
    let layers = [
        Layer::new(BufferId(set * 2 + 1), full, full, 0),
        Layer::new(BufferId(set * 2 + 2), overlay, overlay, 1),
    ];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

/// Drains the engine's events and returns the submissions reported Presented.
fn presented(engine: &mut Engine<FakeBackend>) -> Vec<SubmissionId> {
    let mut out = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        if let DisplayEvent::Presented { output, submission } = event {
            assert_eq!(output, OUT);
            out.push(submission);
        }
    }
    out
}

#[test]
fn a_primary_and_an_overlay_use_both_planes() {
    let mut engine = engine();
    present(&mut engine, 0).unwrap();
    engine.backend_mut().vsync();
    let planes: Vec<u32> = engine
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| p.plane.0)
        .collect();
    assert_eq!(planes.len(), 2);
    assert!(planes.contains(&PRIMARY) && planes.contains(&OVERLAY));
}

#[test]
fn one_event_per_commit_makes_every_frame_latched_in_order() {
    const N: u32 = 8;
    let mut engine = engine();
    let mut ids = Vec::new();
    let mut latched = Vec::new();
    for n in 0..N {
        let id = present(&mut engine, n % 2).unwrap();
        // Committed but not yet flipped: not reported, and the backend holds it.
        assert!(presented(&mut engine).is_empty(), "frame {n} early");
        assert_eq!(engine.backend().pending(OUT), Some(id));
        engine.backend_mut().vsync();
        assert_eq!(engine.backend().pending(OUT), None);
        // The event makes exactly this frame Latched, now and not before.
        let got = presented(&mut engine);
        assert_eq!(got, [id], "frame {n}");
        ids.push(id);
        latched.extend(got);
    }
    assert_eq!(latched, ids, "N frames, N Latched, in commit order");
    assert_eq!(engine.backend().commit_count(), N);
}

#[test]
fn a_commit_before_the_event_is_busy_and_changes_nothing() {
    let mut engine = engine();
    let first = present(&mut engine, 0).unwrap();
    let commits = engine.backend().commit_count();
    // replace_pending is false: the engine refuses without asking the backend.
    for _ in 0..3 {
        assert_eq!(
            present(&mut engine, 1),
            Err(Error::Present(PresentError::Busy(OUT)))
        );
    }
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.backend().pending(OUT), Some(first));
    assert!(presented(&mut engine).is_empty());

    // After the flip event the same frame is accepted, and only the first
    // submission has been reported Latched so far.
    engine.backend_mut().vsync();
    let second = present(&mut engine, 1).unwrap();
    assert_eq!(presented(&mut engine), [first]);
    engine.backend_mut().vsync();
    assert_eq!(presented(&mut engine), [second]);
    assert_eq!(engine.backend().commit_count(), commits + 1);
}

#[test]
fn an_event_every_other_attempt_latches_every_other_attempt() {
    // Even rounds commit; odd rounds try again before the event and are Busy,
    // then the event arrives. Six attempts: three commits, three Busy, three
    // Latched, each Latched one round after its commit.
    let mut engine = engine();
    let (mut accepted, mut busy, mut latched) = (Vec::new(), 0u32, Vec::new());
    for round in 0..6u32 {
        match present(&mut engine, (round / 2) % 2) {
            Ok(id) => {
                assert_eq!(round % 2, 0);
                accepted.push(id);
            }
            Err(Error::Present(PresentError::Busy(OUT))) => {
                assert_eq!(round % 2, 1);
                busy += 1;
                engine.backend_mut().vsync();
            }
            Err(e) => panic!("round {round}: {e:?}"),
        }
        let got = presented(&mut engine);
        assert_eq!(got.len(), (round % 2) as usize, "round {round}");
        latched.extend(got);
    }
    assert_eq!((accepted.len(), busy), (3, 3));
    assert_eq!(latched, accepted);
}
