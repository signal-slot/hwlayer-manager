//! Engine-side flip and Latched counts on the recorded Raspberry Pi HVS
//! topologies: BCM2711 HVS5 (reTerminal CM4) and BCM2712 HVS6 (RPi5), each
//! with a primary plane plus one overlay per frame. The HVS twin of
//! `rk3588_flip_latch.rs`.
//!
//! This is NOT a hardware measurement. It pins what `composition-core`'s
//! `Engine` does with the fake backend's one-event-per-commit model, i.e. the
//! engine side of HVS design question Q6 (`replace_pending`). What vc4 does
//! on the boards (whether a commit that has not latched can be replaced,
//! whether it delivers one event per commit, what it reports) is for the
//! pending board sessions to measure. Nothing below says how the kernel
//! behaves.
//!
//! The semantics under test are those of `docs/composition-drm-latch-path.md`
//! section 4 for `replace_pending == false`: the default, which the `Vc4Hvs5`
//! and `Vc4Hvs6` profiles leave as reported (`crates/composition-drm/src/
//! profile/vc4.rs` says `replace_pending` "stays as reported"). A second
//! commit while one is pending is refused by the engine as
//! `PresentError::Busy`, before any backend call.
//!
//! Topology values, all observed 2026-11-28 and copied here, never read at
//! runtime:
//! - BCM2711 (`topology_bcm2711.rs`, `bcm2711_hvs5.rs`): output 0 is the DSI
//!   panel 720x1280 at 60 Hz, primary plane 79 (zpos fixed 0), first
//!   overlay 127 (zpos 1..=17), linear formats, plane alpha, three blend
//!   modes, no scaling, no transforms.
//! - BCM2712 (`topology_bcm2712.rs`, `bcm2712_hvs6.rs`): output 0 is the
//!   active CRTC at 1920x1080 60 Hz, primary plane 83 (zpos fixed 0), first
//!   shared overlay 107 (zpos 1..=17), same plane properties. Plane 83 is
//!   the primary of CRTC index 2 in `bcm2712_hvs6.rs`.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);

/// One recorded topology: output size, primary id, overlay id.
#[derive(Clone, Copy)]
struct Topo {
    screen: Size,
    primary: u32,
    overlay: u32,
}

/// `topology_bcm2711.rs`: W 720, H 1280, PRIMARY 79, first overlay 127.
const BCM2711: Topo = Topo {
    screen: Size::new(720, 1280),
    primary: 79,
    overlay: 127,
};
/// `topology_bcm2712.rs`: SCREEN 1920x1080, PRIMARY 83, overlay 107.
const BCM2712: Topo = Topo {
    screen: Size::new(1920, 1080),
    primary: 83,
    overlay: 107,
};

fn plane(id: u32, kind: PlaneKind, format: PixelFormat) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: match kind {
            PlaneKind::Primary => Zpos::Fixed(0),
            _ => Zpos::Range { min: 1, max: 17 },
        },
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        scaling: None,
        transforms: 0,
        ..PlaneCaps::default()
    };
    caps.formats.push(FormatModifier::linear(format)).unwrap();
    caps
}

fn engine(t: Topo) -> Engine<FakeBackend> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: t.screen,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(t.primary, PlaneKind::Primary, PixelFormat::XRGB8888))
        .unwrap();
    caps.planes
        .push(plane(t.overlay, PlaneKind::Overlay, PixelFormat::ARGB8888))
        .unwrap();
    assert!(!caps.replace_pending, "the default the profiles leave");
    let mut engine = Engine::new(FakeBackend::new(caps));
    // Two sets of (primary, overlay) buffers: frame n uses set n % 2, so a
    // frame never reuses the buffers of the one still on screen.
    for (id, format) in [
        (1, PixelFormat::XRGB8888),
        (2, PixelFormat::ARGB8888),
        (3, PixelFormat::XRGB8888),
        (4, PixelFormat::ARGB8888),
    ] {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: t.screen,
                    format,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, t: Topo, set: u32) -> Result<SubmissionId, Error> {
    let full = Rect::new(0, 0, t.screen.width, t.screen.height);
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

fn a_primary_and_an_overlay_use_both_planes(t: Topo) {
    let mut engine = engine(t);
    present(&mut engine, t, 0).unwrap();
    engine.backend_mut().vsync();
    let planes: Vec<u32> = engine
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| p.plane.0)
        .collect();
    assert_eq!(planes.len(), 2);
    assert!(planes.contains(&t.primary) && planes.contains(&t.overlay));
}

fn one_event_per_commit_makes_every_frame_latched_in_order(t: Topo) {
    const N: u32 = 8;
    let mut engine = engine(t);
    let mut ids = Vec::new();
    let mut latched = Vec::new();
    for n in 0..N {
        let id = present(&mut engine, t, n % 2).unwrap();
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

fn a_commit_before_the_event_is_busy_and_changes_nothing(t: Topo) {
    let mut engine = engine(t);
    let first = present(&mut engine, t, 0).unwrap();
    let commits = engine.backend().commit_count();
    // replace_pending is false: the engine refuses without asking the backend.
    for _ in 0..3 {
        assert_eq!(
            present(&mut engine, t, 1),
            Err(Error::Present(PresentError::Busy(OUT)))
        );
    }
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.backend().pending(OUT), Some(first));
    assert!(presented(&mut engine).is_empty());

    // After the flip event the same frame is accepted, and only the first
    // submission has been reported Latched so far.
    engine.backend_mut().vsync();
    let second = present(&mut engine, t, 1).unwrap();
    assert_eq!(presented(&mut engine), [first]);
    engine.backend_mut().vsync();
    assert_eq!(presented(&mut engine), [second]);
    assert_eq!(engine.backend().commit_count(), commits + 1);
}

fn an_event_every_other_attempt_latches_every_other_attempt(t: Topo) {
    // Even rounds commit; odd rounds try again before the event and are Busy,
    // then the event arrives. Six attempts: three commits, three Busy, three
    // Latched, each Latched one round after its commit.
    let mut engine = engine(t);
    let (mut accepted, mut busy, mut latched) = (Vec::new(), 0u32, Vec::new());
    for round in 0..6u32 {
        match present(&mut engine, t, (round / 2) % 2) {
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

macro_rules! topology_cases {
    ($name:ident, $topo:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn a_primary_and_an_overlay_use_both_planes() {
                super::a_primary_and_an_overlay_use_both_planes($topo);
            }

            #[test]
            fn one_event_per_commit_makes_every_frame_latched_in_order() {
                super::one_event_per_commit_makes_every_frame_latched_in_order($topo);
            }

            #[test]
            fn a_commit_before_the_event_is_busy_and_changes_nothing() {
                super::a_commit_before_the_event_is_busy_and_changes_nothing($topo);
            }

            #[test]
            fn an_event_every_other_attempt_latches_every_other_attempt() {
                super::an_event_every_other_attempt_latches_every_other_attempt($topo);
            }
        }
    };
}

topology_cases!(bcm2711_hvs5, BCM2711);
topology_cases!(bcm2712_hvs6, BCM2712);
