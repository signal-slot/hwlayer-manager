//! NV12 layers at odd and even positions and sizes on the modelled
//! STM32MP257F-DK (LTDC) planes.
//!
//! INFERRED MODEL, NOT A HARDWARE RESULT. The LTDC's real alignment rules for
//! NV12 chroma (even x, y, width, height, or none) are NOT measured; nothing
//! here ran on the board. The topology is the one typed in by
//! `stm32mp257_formats.rs` (plane 42 is the only NV12-capable plane; no
//! scaling claimed). The fake models no chroma subsampling alignment, so these
//! tests only pin what the shared planner does today with such rectangles:
//! place the layer on plane 42 as given (no rounding), or refuse it with
//! `PlanError::NoPlane` (composition fallback is the caller's decision). The
//! planner must never panic. If the planner or the fake later learn
//! alignment rules, these pins change on purpose. Nothing counts toward M1,
//! M2 or M3.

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

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn nv12_layer(buffer: BufferId, src: Rect, dst: Rect) -> Layer {
    let mut l = Layer::new(buffer, src, dst, 0);
    l.blend = BlendMode::Premultiplied;
    l
}

/// Validate one NV12 layer; `Ok(plane)` or `Err(NoPlane reasons)`.
fn run(src: Rect, dst: Rect) -> Result<u32, RejectReasons> {
    let mut e = engine();
    let nv = register(&mut e, 1, NV12);
    let layers = [nv12_layer(nv, src, dst)];
    match e.validate(&frame(&layers)) {
        Ok(plan) => {
            let a = plan.assignments();
            assert_eq!(a.len(), 1);
            Ok(a[0].plane.0)
        }
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert_eq!(layer, 0);
            Err(reasons)
        }
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

fn r(x: i32, y: i32, w: u32, h: u32) -> Rect {
    Rect::new(x, y, w, h)
}

/// Even position and even size at 1:1: plane 42, not rounded.
#[test]
fn even_position_even_size_on_plane_42() {
    assert_eq!(run(r(0, 0, 640, 360), r(100, 50, 640, 360)), Ok(P42));
}

/// Odd x and y on the screen: the fake models no chroma alignment, so the
/// layer stays on plane 42 unrounded.
#[test]
fn odd_position_is_placed_on_plane_42() {
    for (x, y) in [(1, 0), (0, 1), (1, 1), (101, 51)] {
        assert_eq!(
            run(r(0, 0, 640, 360), r(x, y, 640, 360)),
            Ok(P42),
            "{x},{y}"
        );
    }
}

/// Odd width and height at 1:1: still plane 42.
#[test]
fn odd_size_is_placed_on_plane_42() {
    for (w, h) in [(641, 360), (640, 361), (641, 361), (3, 5)] {
        assert_eq!(run(r(0, 0, w, h), r(10, 10, w, h)), Ok(P42), "{w}x{h}");
    }
}

/// Odd source origin (chroma sample straddled): still plane 42.
#[test]
fn odd_source_origin_is_placed_on_plane_42() {
    assert_eq!(run(r(1, 1, 639, 359), r(10, 10, 639, 359)), Ok(P42));
}

/// 1-pixel and 2-pixel layers, odd and even positions: plane 42, no panic.
#[test]
fn tiny_layers_do_not_panic() {
    for (w, h) in [(1, 1), (1, 2), (2, 1), (2, 2)] {
        for (x, y) in [(0, 0), (1, 1), (2, 2), (1919 - 1, 1079 - 1)] {
            assert_eq!(
                run(r(0, 0, w, h), r(x, y, w, h)),
                Ok(P42),
                "{w}x{h} at {x},{y}"
            );
        }
    }
}

/// A layer crossing the right/bottom screen edge, with odd and even overhang:
/// planner places it on plane 42 (no clipping or refusal in the fake).
#[test]
fn layer_crossing_screen_edge() {
    for (x, y) in [(1600, 900), (1601, 901), (1919, 1079)] {
        assert_eq!(
            run(r(0, 0, 640, 360), r(x, y, 640, 360)),
            Ok(P42),
            "{x},{y}"
        );
    }
}

/// A layer crossing the left/top edge (negative, odd and even origin).
#[test]
fn layer_crossing_origin_edge() {
    for (x, y) in [(-100, -50), (-101, -51), (-1, -1)] {
        assert_eq!(
            run(r(0, 0, 640, 360), r(x, y, 640, 360)),
            Ok(P42),
            "{x},{y}"
        );
    }
}

/// An odd-sized layer scaled: plane 42 claims no scaling, so the planner
/// refuses it (caller falls back to composition). Even-sized scaling is the
/// same, so odd chroma does not change the verdict.
#[test]
fn scaled_layers_are_refused() {
    for (sw, sh, dw, dh) in [(641, 361, 640, 360), (640, 360, 641, 361), (2, 2, 4, 4)] {
        let got = run(r(0, 0, sw, sh), r(10, 10, dw, dh));
        assert!(got.is_err(), "{sw}x{sh}->{dw}x{dh}: {got:?}");
    }
}

/// Zero-size NV12 layers are refused as `InvalidSource` (a malformed
/// request, not a placement), never a panic.
#[test]
fn zero_size_is_invalid_source() {
    for (src, dst) in [
        (r(0, 0, 0, 0), r(0, 0, 0, 0)),
        (r(0, 0, 1, 0), r(1, 1, 1, 0)),
    ] {
        let mut e = engine();
        let nv = register(&mut e, 1, NV12);
        let layers = [nv12_layer(nv, src, dst)];
        match e.validate(&frame(&layers)) {
            Err(Error::Plan(PlanError::InvalidSource { layer: 0 })) => {}
            other => panic!("expected InvalidSource, got {other:?}"),
        }
    }
}
