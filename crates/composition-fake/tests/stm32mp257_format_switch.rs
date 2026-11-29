//! A layer switching format between frames (XRGB8888 to NV12 and back) on the
//! modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODELLED / INFERRED, NOT A HARDWARE RESULT. The topology is repeated
//! locally from `topology_stm32mp257.rs` / `stm32mp257_formats.rs`: plane 34
//! Primary and 49 Overlay take RGB (plane 34 also packed YUV), plane 42
//! Overlay takes RGB, packed YUV and NV12; zpos 0..=2. Nothing here ran on the
//! board and nothing counts toward M1, M2 or M3. The tests assert what the
//! shared engine and the fake backend do today.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const P34: u32 = 34;
const P42: u32 = 42;
const P49: u32 = 49;
const XR24: PixelFormat = PixelFormat::XRGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

const BG: u32 = 1;
const VID_RGB: u32 = 2;
const VID_NV: u32 = 3;
const VID_NV2: u32 = 4;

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

fn refusal(engine: &mut Eng, layers: &[Layer]) -> (usize, RejectReasons) {
    match engine.validate(&frame(layers)).unwrap_err() {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

fn on(got: &[(usize, u32)], layer: usize) -> u32 {
    got.iter().find(|a| a.0 == layer).unwrap().1
}

fn scanout(e: &Eng) -> Vec<(u32, u32)> {
    e.backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|s| (s.plane.0, s.buffer.0))
        .collect()
}

/// Present, latch, and return the sorted released buffers and the scanout.
fn step(e: &mut Eng, layers: &[Layer]) -> (Vec<u32>, Vec<(u32, u32)>) {
    e.present(&frame(layers)).unwrap();
    e.backend_mut().vsync();
    let mut released = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        if let DisplayEvent::Released { buffer } = ev {
            released.push(buffer.0);
        }
    }
    released.sort_unstable();
    (released, scanout(e))
}

/// Every plane in the scanout must list its buffer's format in the model.
fn assert_formats_supported(e: &Eng, scan: &[(u32, u32)], fmts: &[(u32, PixelFormat)]) {
    for (plane, buf) in scan {
        let f = fmts.iter().find(|x| x.0 == *buf).unwrap().1;
        let caps = e
            .capabilities()
            .planes
            .iter()
            .find(|p| p.id.0 == *plane)
            .unwrap();
        assert!(
            caps.formats.iter().any(|m| m.format == f),
            "plane {plane} carries unsupported {f:?}"
        );
    }
}

/// The video layer is XRGB8888, then NV12, then XRGB8888 again, over an
/// XRGB8888 background. Placement, plane support and release at each step.
#[test]
fn switch_to_nv12_and_back_reassigns_planes_and_releases_buffers() {
    let mut e = engine();
    let bg = register(&mut e, BG, XR24);
    let rgb = register(&mut e, VID_RGB, XR24);
    let nv = register(&mut e, VID_NV, NV12);
    let fmts = [(BG, XR24), (VID_RGB, XR24), (VID_NV, NV12)];

    // Frame 1: both RGB; the bottom layer takes the primary plane.
    let l = [layer(bg, 0), layer(rgb, 1)];
    let got1 = placement(&mut e, &l);
    assert_eq!(on(&got1, 0), P34, "{got1:?}");
    let (rel, scan) = step(&mut e, &l);
    assert!(rel.is_empty(), "{rel:?}");
    assert_formats_supported(&e, &scan, &fmts);
    assert_eq!(e.buffer_state(rgb), Some(BufferState::Scanning));

    // Frame 2: the video layer is NV12 and must be on plane 42.
    let l = [layer(bg, 0), layer(nv, 1)];
    let got2 = placement(&mut e, &l);
    assert_eq!(on(&got2, 1), P42, "{got2:?}");
    let (rel, scan) = step(&mut e, &l);
    assert_formats_supported(&e, &scan, &fmts);
    assert!(scan.contains(&(P42, VID_NV)), "{scan:?}");
    assert_eq!(rel, [VID_RGB], "{scan:?}");
    assert_eq!(e.buffer_state(rgb), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(nv), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(bg), Some(BufferState::Scanning));

    // Frame 3: back to RGB; the NV12 buffer is released.
    let l = [layer(bg, 0), layer(rgb, 1)];
    let got3 = placement(&mut e, &l);
    assert_eq!(got3, got1, "back to the frame 1 placement");
    let (rel, scan) = step(&mut e, &l);
    assert_formats_supported(&e, &scan, &fmts);
    assert_eq!(rel, [VID_NV], "{scan:?}");
    assert_eq!(e.buffer_state(nv), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(rgb), Some(BufferState::Scanning));
}

/// With the video layer at the bottom, NV12 cannot take the primary plane, so
/// the switch moves the layers between planes; switching back restores them.
#[test]
fn nv12_at_the_bottom_lands_on_plane_42_and_back() {
    let mut e = engine();
    let top = register(&mut e, BG, XR24);
    let rgb = register(&mut e, VID_RGB, XR24);
    let nv = register(&mut e, VID_NV, NV12);
    let rgb_layers = [layer(rgb, 0), layer(top, 1)];
    let rgb_got = placement(&mut e, &rgb_layers);
    assert_eq!(on(&rgb_got, 0), P34, "{rgb_got:?}");
    let nv_layers = [layer(nv, 0), layer(top, 1)];
    let nv_got = placement(&mut e, &nv_layers);
    assert_eq!(on(&nv_got, 0), P42, "{nv_got:?}");
    assert!([P34, P49].contains(&on(&nv_got, 1)), "{nv_got:?}");
    assert_eq!(placement(&mut e, &rgb_layers), rgb_got);
}

/// A refused switch (a second NV12 layer) leaves the screen and the buffers
/// of the last good frame alone.
#[test]
fn refused_switch_leaves_screen_and_buffers_alone() {
    let mut e = engine();
    let nv1 = register(&mut e, VID_NV, NV12);
    let rgb = register(&mut e, VID_RGB, XR24);
    let nv2 = register(&mut e, VID_NV2, NV12);
    step(&mut e, &[layer(nv1, 0), layer(rgb, 1)]);
    let bad = [layer(nv1, 0), layer(nv2, 1)];
    let (idx, reasons) = refusal(&mut e, &bad);
    assert_eq!(idx, 1);
    assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
    assert!(e.present(&frame(&bad)).is_err());
    assert_eq!(e.buffer_state(nv1), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(rgb), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(nv2), Some(BufferState::Ready));
    assert!(scanout(&e).contains(&(P42, VID_NV)));
}
