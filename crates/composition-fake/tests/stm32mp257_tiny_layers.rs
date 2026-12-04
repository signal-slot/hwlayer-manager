//! Zero-size, 1x1, 2x2 and full-screen layers on the modelled STM32MP257F-DK
//! (LTDC) topology.
//!
//! MODEL, NOT A HARDWARE RESULT: this is inferred host evidence. The planes
//! are typed in from `docs/platform-capabilities.md` (STM32MP257 section) (as in
//! `stm32mp257_app_restart.rs`): 34 Primary, 42 Overlay (also NV12), 49
//! Overlay, all LINEAR, no scaling, zpos 0..=2, one 1920x1080@60 Hz CRTC.
//! 1920x1080 is the only (hence largest) mode the model offers. Nothing here
//! says what the board or the driver does with such layers; the tests pin
//! what the engine does today.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn ltdc_plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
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

fn observed_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut yuv42 = PACKED_YUV.to_vec();
    yuv42.extend_from_slice(&PLANAR_YUV);
    for plane in [
        ltdc_plane(P34, PlaneKind::Primary, &PACKED_YUV),
        ltdc_plane(P42, PlaneKind::Overlay, &yuv42),
        ltdc_plane(P49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// Buffers: 1 full-screen XR24, 2 1x1 XR24, 3 2x2 NV12, 4 full-screen NV12.
fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(observed_caps()));
    for (id, size, format) in [
        (1, SCREEN, XR24),
        (2, Size::new(1, 1), XR24),
        (3, Size::new(2, 2), NV12),
        (4, SCREEN, NV12),
    ] {
        let info = BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(BufferId(id), info).unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn layer(buffer: u32, src: Rect, dst: Rect, z: i32) -> Layer {
    let mut layer = Layer::new(BufferId(buffer), src, dst, z);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn try_present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<(), Error> {
    engine
        .present(&Frame {
            output: OUT,
            layers,
        })
        .map(|_| ())
}

fn scanout(engine: &mut Engine<FakeBackend>) -> Vec<PlaneState> {
    engine.backend_mut().vsync();
    engine
        .backend()
        .scanout(OUT)
        .map(<[PlaneState]>::to_vec)
        .unwrap_or_default()
}

fn plane(plane: PlaneId, buffer: u32, zpos: i32) -> PlaneState {
    PlaneState {
        plane,
        buffer: BufferId(buffer),
        zpos,
    }
}

fn one(src: Rect, dst: Rect, buffer: u32) -> Vec<Layer> {
    vec![layer(buffer, src, dst, 0)]
}

const R0: Rect = Rect::new(0, 0, 0, 0);
const PX: Rect = Rect::new(0, 0, 1, 1);
const PX2: Rect = Rect::new(0, 0, 2, 2);

// (1) Zero-size layers are refused with a reason, never planned and never
// committed; the output keeps no scanout. The engine checks the source
// first, so a zero-size destination with a valid source reports the
// destination, a zero-size source reports the source.
#[test]
fn zero_size_layers_are_refused_with_a_reason() {
    let cases = [
        (one(R0, R0, 1), Some("source")),
        (one(FULL, Rect::new(0, 0, 0, 100), 1), Some("destination")),
        (one(FULL, Rect::new(0, 0, 100, 0), 1), Some("destination")),
        (
            one(Rect::new(0, 0, 0, 100), Rect::new(0, 0, 100, 100), 1),
            Some("source"),
        ),
        (
            one(Rect::new(0, 0, 100, 0), Rect::new(0, 0, 100, 100), 1),
            Some("source"),
        ),
    ];
    for (layers, kind) in cases {
        let mut engine = engine();
        let error = try_present(&mut engine, &layers).unwrap_err();
        let text = format!("{error:?}");
        match kind {
            Some("source") => assert!(text.contains("InvalidSource"), "{text}"),
            _ => assert!(text.contains("InvalidDestination"), "{text}"),
        }
        assert!(matches!(error, Error::Plan(_)));
        assert!(scanout(&mut engine).is_empty(), "no plane taken");
        assert!(engine.poll_event().unwrap().is_none(), "no event");
    }
}

// (2) A 1x1 XRGB8888 layer lands on plane 34 and a 2x2 NV12 layer on plane
// 42 (the only NV12 plane), at the origin and at the bottom-right corner.
#[test]
fn one_pixel_xrgb_and_two_by_two_nv12_get_planes_at_both_corners() {
    let corner1 = Rect::new(1919, 1079, 1, 1);
    let corner2 = Rect::new(1918, 1078, 2, 2);
    for (layers, expect) in [
        (one(PX, PX, 2), plane(P34, 2, 0)),
        (one(PX, corner1, 2), plane(P34, 2, 0)),
        (one(PX2, PX2, 3), plane(P42, 3, 0)),
        (one(PX2, corner2, 3), plane(P42, 3, 0)),
    ] {
        let mut engine = engine();
        try_present(&mut engine, &layers).unwrap();
        assert_eq!(scanout(&mut engine), [expect]);
    }
}

// (2b) The 1 pixel dimension is not special: the model does not scale, so a
// 1x1 source into a larger destination is refused (no plane scales).
#[test]
fn one_pixel_source_stretched_is_refused_without_scaling() {
    let mut engine = engine();
    let layers = one(PX, Rect::new(0, 0, 64, 64), 2);
    assert!(try_present(&mut engine, &layers).is_err());
    assert!(scanout(&mut engine).is_empty());
}

// (3) A full-screen layer at 1920x1080: XRGB8888 takes primary plane 34,
// NV12 takes plane 42, and with 34 and 42 already used by lower layers a
// full-screen XRGB8888 layer lands on plane 49.
#[test]
fn full_screen_layers_on_each_plane_type() {
    let mut engine_a = engine();
    try_present(&mut engine_a, &one(FULL, FULL, 1)).unwrap();
    assert_eq!(scanout(&mut engine_a), [plane(P34, 1, 0)]);

    let mut engine_b = engine();
    try_present(&mut engine_b, &one(FULL, FULL, 4)).unwrap();
    assert_eq!(scanout(&mut engine_b), [plane(P42, 4, 0)]);

    // Plane 49 is an Overlay without NV12; it only receives XRGB8888 once the
    // other two are taken by the layers below.
    let mut engine_c = engine();
    let layers = [
        layer(2, PX, PX, 0),
        layer(3, PX2, Rect::new(10, 10, 2, 2), 1),
        layer(1, FULL, FULL, 2),
    ];
    try_present(&mut engine_c, &layers).unwrap();
    assert_eq!(
        scanout(&mut engine_c),
        [plane(P34, 2, 0), plane(P42, 3, 1), plane(P49, 1, 2)]
    );
}

// (4) A tiny layer and a normal layer: both get planes, the tiny one is not
// dropped and does not push the normal layer off the hardware. A zero-size
// layer next to a normal one refuses the whole frame (nothing is skipped).
#[test]
fn tiny_and_normal_layer_both_get_planes() {
    let mut engine = engine();
    let layers = [layer(2, PX, PX, 0), layer(1, FULL, FULL, 1)];
    try_present(&mut engine, &layers).unwrap();
    assert_eq!(
        scanout(&mut engine),
        [plane(P34, 2, 0), plane(P42, 1, 1)],
        "the full-screen layer sits above the tiny one"
    );

    let mut flipped = self::engine();
    let layers = [layer(1, FULL, FULL, 0), layer(2, PX, PX, 1)];
    try_present(&mut flipped, &layers).unwrap();
    assert_eq!(scanout(&mut flipped), [plane(P34, 1, 0), plane(P42, 2, 1)]);
}

#[test]
fn zero_size_layer_next_to_a_normal_layer_refuses_the_whole_frame() {
    let mut engine = engine();
    let layers = [layer(3, R0, R0, 0), layer(1, FULL, FULL, 1)];
    let error = try_present(&mut engine, &layers).unwrap_err();
    assert!(matches!(error, Error::Plan(_)), "{error:?}");
    assert!(
        scanout(&mut engine).is_empty(),
        "the normal layer is not shown either"
    );
}
