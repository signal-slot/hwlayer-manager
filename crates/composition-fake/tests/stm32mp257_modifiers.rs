//! Linear-only modifiers on the modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODEL, NOT A HARDWARE RESULT. Topology as in `stm32mp257_formats.rs`
//! (typed in from `docs/platform-capabilities.md` (STM32MP257 section)). Nothing here ran on
//! the board and nothing counts toward M1, M2 or M3.
//!
//! inferred: LTDC accepts no tiled or compressed modifiers, so every modelled
//! plane lists each of its formats with `Modifier::LINEAR` only. This is an
//! assumption, not an observation.
//!
//! API note: the fake model does carry modifiers (`FormatModifier` per plane,
//! `BufferInfo::modifier` per buffer), and the planner matches format and
//! modifier together. It has no composition fallback: a buffer no plane can
//! take makes `Engine::validate` fail with `PlanError::NoPlane` carrying
//! `RejectReasons::FORMAT`; falling back to composition is the caller's
//! decision. Only linear versus a non-linear value is tested; the model does
//! not know what any real modifier code means.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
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
const TILED: Modifier = Modifier(0x0100_0000_0000_0001);
const OTHER: Modifier = Modifier(0x0800_0000_0000_0002);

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

fn register_mod(engine: &mut Eng, id: u32, format: PixelFormat, modifier: Modifier) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size: SIZE,
                format,
                modifier,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn register(engine: &mut Eng, id: u32, format: PixelFormat) -> BufferId {
    register_mod(engine, id, format, Modifier::LINEAR)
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

fn refusal(engine: &mut Eng, layers: &[Layer]) -> (usize, RejectReasons) {
    match engine.validate(&frame(layers)).unwrap_err() {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

/// Every modelled plane advertises linear and nothing else.
#[test]
fn every_plane_is_linear_only() {
    let caps = caps();
    assert_eq!(caps.planes.len(), 3);
    for p in caps.planes.iter() {
        assert!(!p.formats.is_empty());
        assert!(
            p.formats.iter().all(|f| f.modifier == Modifier::LINEAR),
            "plane {:?}",
            p.id
        );
    }
}

/// A linear buffer places on the primary plane.
#[test]
fn linear_buffer_places() {
    let mut e = engine();
    let b = register(&mut e, 1, XR24);
    assert_eq!(placement(&mut e, &[layer(b, 0)]), [(0, P34)]);
}

/// A tiled buffer is refused for FORMAT, whichever z it has.
#[test]
fn tiled_buffer_is_refused() {
    for z in [0, 1, 2] {
        let mut e = engine();
        let b = register_mod(&mut e, 1, XR24, TILED);
        let (idx, reasons) = refusal(&mut e, &[layer(b, z)]);
        assert_eq!(idx, 0, "z={z}");
        assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
    }
}

/// The modifier alone decides: the same format is accepted linear and
/// refused with another modifier, also NV12 on plane 42.
#[test]
fn same_format_different_modifier() {
    for fmt in [XR24, AR24, NV12] {
        let mut e = engine();
        let lin = register(&mut e, 1, fmt);
        assert_eq!(placement(&mut e, &[layer(lin, 0)]).len(), 1, "{fmt:?}");
        let mut e = engine();
        let odd = register_mod(&mut e, 2, fmt, OTHER);
        let (_, reasons) = refusal(&mut e, &[layer(odd, 0)]);
        assert!(
            reasons.contains(RejectReasons::FORMAT),
            "{fmt:?} {reasons:?}"
        );
    }
}

/// A tiled layer among linear ones is the one refused; the planner names its
/// index and places nothing.
#[test]
fn tiled_layer_among_linear_ones_is_the_refused_one() {
    for tiled_at in 0..3usize {
        let mut e = engine();
        let mut layers = Vec::new();
        for i in 0..3usize {
            let m = if i == tiled_at {
                TILED
            } else {
                Modifier::LINEAR
            };
            let b = register_mod(&mut e, i as u32 + 1, XR24, m);
            layers.push(layer(b, i as i32));
        }
        let (idx, reasons) = refusal(&mut e, &layers);
        assert_eq!(idx, tiled_at);
        assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
    }
}

/// Dropping the tiled layer (the caller's composition fallback) leaves the
/// linear layers placeable.
#[test]
fn linear_layers_place_once_tiled_one_is_dropped() {
    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let t = register_mod(&mut e, 2, XR24, TILED);
    let c = register(&mut e, 3, AR24);
    assert!(e
        .validate(&frame(&[layer(a, 0), layer(t, 1), layer(c, 2)]))
        .is_err());
    let got = placement(&mut e, &[layer(a, 0), layer(c, 1)]);
    assert_eq!(got.len(), 2);
}
