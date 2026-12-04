//! Unchanged frames and single-layer damage on the modelled STM32MP257F-DK
//! (LTDC) planes 34, 42 and 49.
//!
//! MODEL, NOT A HARDWARE RESULT. Topology helpers are copied from
//! `stm32mp257_formats.rs` (typed from `docs/platform-capabilities.md` (STM32MP257 section)).
//! Nothing here ran on the board and nothing counts toward M1, M2 or M3. The
//! tests pin only what the engine does with the fake today.
//!
//! Not expressible with the fake: `PlaneState` carries plane, buffer and zpos
//! only, so a moved layer cannot be observed in the scanout, only that the
//! commit goes through and the plane is kept. The engine has no damage-region
//! input, so "damage" here means a changed buffer or rectangle. Whether
//! hardware would skip or reprogram an unchanged plane (register writes) is
//! not modelled.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const P34: u32 = 34;
const P42: u32 = 42;
const P49: u32 = 49;
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn plane(id: u32, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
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
            size: SIZE,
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

fn register(engine: &mut Eng, id: u32, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size: SIZE,
                format,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let mut l = Layer::new(buffer, full, full, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn placement(engine: &mut Eng, layers: &[Layer]) -> Vec<(usize, u32)> {
    engine
        .validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0))
        .collect()
}

fn present_placement(e: &mut Eng, layers: &[Layer]) -> Vec<(usize, u32)> {
    let plan = e.validate(&frame(layers)).unwrap();
    let got = plan
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0))
        .collect();
    e.commit(&frame(layers), &plan).unwrap();
    got
}

fn flip(e: &mut Eng) {
    e.backend_mut().vsync();
    while e.poll_event().unwrap().is_some() {}
}

/// (plane, buffer, zpos) of the scanout, bottom to top.
fn scan(e: &Eng) -> Vec<(u32, u32, i32)> {
    e.backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| (p.plane.0, p.buffer.0, p.zpos))
        .collect()
}

fn three(e: &mut Eng) -> Vec<Layer> {
    let a = register(e, 1, XR24);
    let n = register(e, 2, NV12);
    let c = register(e, 3, AR24);
    vec![layer(a, 0), layer(n, 1), layer(c, 2)]
}

/// An unchanged frame is committed again, not skipped, and lands on the same
/// planes with the same scanout.
#[test]
fn unchanged_frame_commits_again_with_same_planes() {
    let mut e = engine();
    let layers = three(&mut e);
    let first = present_placement(&mut e, &layers);
    flip(&mut e);
    let scan1 = scan(&e);
    let second = present_placement(&mut e, &layers);
    flip(&mut e);
    assert_eq!(first, second);
    assert_eq!(scan(&e), scan1);
    assert_eq!(e.backend().commit_count(), 2);
    assert_eq!(e.backend().check_count(), 2);
}

/// Validating an unchanged frame repeatedly yields the same plan and does
/// not commit.
#[test]
fn repeated_validate_is_stable() {
    let mut e = engine();
    let layers = three(&mut e);
    let first = placement(&mut e, &layers);
    for _ in 0..5 {
        assert_eq!(placement(&mut e, &layers), first);
    }
    assert_eq!(e.backend().commit_count(), 0);
}

/// Replacing one layer's buffer keeps every layer on its plane and changes
/// only that plane's scanned buffer.
#[test]
fn buffer_change_on_one_layer_keeps_all_planes() {
    for changed in 0..3usize {
        let mut e = engine();
        let mut layers = three(&mut e);
        let first = present_placement(&mut e, &layers);
        flip(&mut e);
        let before = scan(&e);
        let fmt = [XR24, NV12, AR24][changed];
        let nb = register(&mut e, 50, fmt);
        layers[changed].buffer = nb;
        let second = present_placement(&mut e, &layers);
        flip(&mut e);
        assert_eq!(first, second, "changed={changed}");
        let after = scan(&e);
        assert_eq!(before.len(), after.len());
        for (b, a) in before.iter().zip(&after) {
            assert_eq!((b.0, b.2), (a.0, a.2), "changed={changed}");
        }
        let diff: Vec<_> = before
            .iter()
            .zip(&after)
            .filter(|(b, a)| b.1 != a.1)
            .collect();
        assert_eq!(diff.len(), 1, "changed={changed} {before:?} {after:?}");
        assert_eq!(diff[0].1 .1, 50);
    }
}

/// Moving one layer's destination rectangle keeps its plane (the fake does
/// not expose the position in the scanout).
#[test]
fn position_change_keeps_plane() {
    let mut e = engine();
    let mut layers = three(&mut e);
    let first = present_placement(&mut e, &layers);
    flip(&mut e);
    let before = scan(&e);
    layers[2].source = Rect::new(0, 0, 1820, 1030);
    layers[2].destination = Rect::new(100, 50, 1820, 1030);
    let second = present_placement(&mut e, &layers);
    flip(&mut e);
    assert_eq!(first, second);
    assert_eq!(scan(&e), before);
}

/// An unchanged frame committed while the first is still pending follows the
/// `replace_pending` capability; the scanout is still the full frame after
/// a vsync.
#[test]
fn unchanged_frame_while_pending_follows_replace_rule() {
    let mut e = engine();
    let layers = three(&mut e);
    present_placement(&mut e, &layers);
    let plan = e.validate(&frame(&layers)).unwrap();
    let second = e.commit(&frame(&layers), &plan);
    let replace = e.capabilities().replace_pending;
    assert_eq!(second.is_ok(), replace, "{second:?}");
    flip(&mut e);
    assert_eq!(scan(&e).len(), 3);
}

/// Dropping the top layer keeps the remaining layers on the planes they had
/// in the three-layer frame.
#[test]
fn removing_top_layer_keeps_lower_planes() {
    let mut e = engine();
    let layers = three(&mut e);
    let full = present_placement(&mut e, &layers);
    flip(&mut e);
    let fewer = present_placement(&mut e, &layers[..2]);
    flip(&mut e);
    assert_eq!(fewer, full[..2].to_vec());
    assert_eq!(scan(&e).len(), 2);
}
