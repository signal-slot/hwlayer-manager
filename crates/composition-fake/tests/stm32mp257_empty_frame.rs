//! Zero-layer frames and the return to layers on the modelled STM32MP257F-DK
//! (LTDC) topology, on the fake backend.
//!
//! INFERRED HOST EVIDENCE, NOT A HARDWARE RESULT. The topology is typed in
//! from `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC; NV12 on plane 42 only; no scaling) and the
//! helpers are copied from `stm32mp257_trace.rs`. The tests pin what the
//! engine and the fake backend do for an empty frame: it is accepted, the
//! fake scans out no plane after its flip, and buffers of the earlier frame
//! are released at that flip. Nothing here ran on the board and it never
//! counts toward M1, M2 or M3.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const WIN: Size = Size::new(384, 540);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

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

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: FULL_HD,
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

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps()))
}

fn register(e: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, size: Size, dst: Rect, z: i32) -> Layer {
    let mut l = Layer::new(buffer, Rect::new(0, 0, size.width, size.height), dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

/// Presents, flips and drains the events; returns the events.
fn flip(e: &mut Eng, layers: &[Layer]) -> (SubmissionId, Vec<DisplayEvent>) {
    let s = e
        .present(&Frame {
            output: OUT,
            layers,
        })
        .unwrap();
    e.backend_mut().vsync();
    let mut events = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        events.push(ev);
    }
    (s, events)
}

fn scanout(e: &Eng) -> Vec<(PlaneId, BufferId)> {
    e.backend()
        .scanout(OUT)
        .unwrap_or(&[])
        .iter()
        .map(|p| (p.plane, p.buffer))
        .collect()
}

struct Scene {
    bufs: [BufferId; 3],
    layers: [Layer; 3],
}

fn scene(e: &mut Eng) -> Scene {
    let b0 = register(e, 1, FULL_HD, XR24);
    let b1 = register(e, 2, WIN, AR24);
    let b2 = register(e, 3, WIN, AR24);
    Scene {
        bufs: [b0, b1, b2],
        layers: [
            layer(b0, FULL_HD, Rect::new(0, 0, 1920, 1080), 0),
            layer(b1, WIN, Rect::new(100, 100, 384, 540), 1),
            layer(b2, WIN, Rect::new(900, 100, 384, 540), 2),
        ],
    }
}

const THREE: [(PlaneId, BufferId); 3] =
    [(P34, BufferId(1)), (P42, BufferId(2)), (P49, BufferId(3))];

fn released(events: &[DisplayEvent]) -> Vec<BufferId> {
    events
        .iter()
        .filter_map(|ev| match ev {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect()
}

/// Case 1: a frame with zero layers is accepted from a cold start.
#[test]
fn empty_frame_is_accepted_and_no_plane_holds_a_buffer() {
    let mut e = engine();
    let (s, events) = flip(&mut e, &[]);
    assert_eq!(s, SubmissionId(1));
    assert!(scanout(&e).is_empty());
    assert!(released(&events).is_empty());
    assert_eq!(e.backend().pending(OUT), None);
}

/// Case 2: every buffer of the earlier frame is released at the flip of the
/// empty frame, and none is scanned out.
#[test]
fn empty_frame_releases_every_earlier_buffer() {
    let mut e = engine();
    let sc = scene(&mut e);
    let (s1, _) = flip(&mut e, &sc.layers);
    assert_eq!(scanout(&e), THREE);

    let (s2, events) = flip(&mut e, &[]);
    assert!(s2 > s1);
    assert!(scanout(&e).is_empty());
    let mut got = released(&events);
    got.sort_by_key(|b| b.0);
    assert_eq!(got, sc.bufs);
    for b in sc.bufs {
        assert_eq!(e.buffer_state(b), Some(BufferState::Ready), "{b:?}");
    }
}

/// Case 3: after an empty frame the same layers take the same planes.
#[test]
fn layers_return_to_the_same_planes_after_an_empty_frame() {
    let mut e = engine();
    let sc = scene(&mut e);
    flip(&mut e, &sc.layers);
    flip(&mut e, &[]);
    flip(&mut e, &sc.layers);
    assert_eq!(scanout(&e), THREE);
    let zpos: Vec<i32> = e
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| p.zpos)
        .collect();
    assert_eq!(zpos, [0, 1, 2]);
}

/// Case 4: repeated empty frames, interleaved with returns, stay stable.
#[test]
fn repeated_empty_frames_are_stable() {
    let mut e = engine();
    let sc = scene(&mut e);
    flip(&mut e, &sc.layers);
    let mut last = SubmissionId(0);
    for i in 0..12 {
        let (s, events) = flip(&mut e, &[]);
        assert!(s > last);
        last = s;
        assert!(scanout(&e).is_empty());
        assert!(e.backend().pending(OUT).is_none());
        // The first empty flip releases the three buffers, later ones none.
        assert_eq!(released(&events).len(), if i == 0 { 3 } else { 0 });
    }
    for b in sc.bufs {
        assert_eq!(e.buffer_state(b), Some(BufferState::Ready), "{b:?}");
    }
    flip(&mut e, &sc.layers);
    assert_eq!(scanout(&e), THREE);
}
