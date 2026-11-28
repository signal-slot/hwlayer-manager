//! Inferred: modelled STM32MP257 topology on the fake backend; not a hardware result.
//!
//! Commit rejection and the "no plane takes this layer" case on the modelled
//! STM32MP257F-DK (LTDC) topology (SoW §5.4 and §10, portability). The
//! topology (planes 34 Primary, 42 and 49 Overlay, zpos 0..=2, NV12 on plane
//! 42 only, no scaling or transforms) is copied from
//! `stm32mp257_clipping.rs`, which this file does not change. Nothing here
//! ran on the board and none of it counts toward M1, M2 or M3.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, NoTrace, OutputCaps, OutputId, PixelFormat,
    PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);
const XR24: PixelFormat = PixelFormat::XRGB8888;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in RGB_FORMATS.iter().copied().chain(extra.iter().copied()) {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn caps_for(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut yuv42 = PACKED_YUV.to_vec();
    yuv42.extend_from_slice(&PLANAR_YUV);
    for p in [
        plane(P34, PlaneKind::Primary, &PACKED_YUV),
        plane(P42, PlaneKind::Overlay, &yuv42),
        plane(P49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend, NoTrace>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps_for(FULL_HD)))
}

fn register(engine: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size,
                format,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn full_screen(buffer: BufferId) -> Layer {
    let r = Rect::new(0, 0, FULL_HD.width, FULL_HD.height);
    let mut l = Layer::new(buffer, r, r, 0);
    l.blend = BlendMode::Premultiplied;
    l
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(e) = engine.poll_event().unwrap() {
        events.push(e);
    }
    events
}

fn on_p34(buffer: BufferId) -> [PlaneState; 1] {
    [PlaneState {
        plane: P34,
        buffer,
        zpos: 0,
    }]
}

/// Outcome: a refused real commit is reported as `Error::Backend(Platform(-5))`;
/// the scanout still shows the last good frame, nothing is pending, no commit
/// is counted, no event is queued and the buffer stays Ready.
#[test]
fn refused_commit_is_reported_and_last_good_frame_stays() {
    let mut e = engine();
    let a = register(&mut e, 1, FULL_HD, XR24);
    let b = register(&mut e, 2, FULL_HD, XR24);
    let la = [full_screen(a)];
    let lb = [full_screen(b)];

    let good = e.present(&frame(&la)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: good
    }));
    let commits = e.backend().commit_count();

    e.backend_mut().fail_next_commits(1);
    assert_eq!(
        e.present(&frame(&lb)),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(e.backend().scanout(OUT).unwrap(), on_p34(a));
    assert_eq!(e.buffer_state(b), Some(BufferState::Ready));
    assert!(drain(&mut e).is_empty());
}

/// Outcome: after the refusal the same frame commits on the next try, takes
/// the next submission id (the failure consumed none) and reaches the scanout.
#[test]
fn next_valid_frame_commits_after_a_refusal() {
    let mut e = engine();
    let a = register(&mut e, 1, FULL_HD, XR24);
    let b = register(&mut e, 2, FULL_HD, XR24);
    let la = [full_screen(a)];
    let lb = [full_screen(b)];

    let good = e.present(&frame(&la)).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);

    e.backend_mut().fail_next_commits(1);
    assert!(e.present(&frame(&lb)).is_err());

    let retry = e.present(&frame(&lb)).unwrap();
    assert_eq!(retry.0, good.0 + 1);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: retry
    }));
    assert_eq!(e.backend().scanout(OUT).unwrap(), on_p34(b));
}

/// Outcome (today): there is no engine-side fallback. A layer whose format no
/// modelled plane lists (P010 here) is refused with `PlanError::NoPlane`
/// naming the layer and the FORMAT reason; nothing is committed. Drawing it
/// with the GPU first is the caller's job, not the engine's.
#[test]
fn format_no_plane_lists_is_refused_with_no_plane() {
    let mut e = engine();
    let bg = register(&mut e, 1, FULL_HD, XR24);
    let odd = register(&mut e, 2, FULL_HD, PixelFormat::fourcc(b"P010"));
    let layers = [full_screen(bg), full_screen(odd)];

    match e.present(&frame(&layers)) {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert_eq!(layer, 1);
            assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().scanout(OUT), None);
    assert!(drain(&mut e).is_empty());
}
