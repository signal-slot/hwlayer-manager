//! Two apps sharing the three modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODELLED / INFERRED, NOT A HARDWARE RESULT. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, one CRTC, zpos 0..=2, linear modifiers, NV12 on plane 42 only).
//! Nothing here ran on the board and nothing counts toward M1, M2 or M3.
//!
//! The engine has no notion of an app or client: `Engine::present` takes one
//! `Frame` per output and the planner sees only layers. As `engine.rs` does
//! with its "application" and "safety" layers, an app is modelled as a set of
//! layer owners whose layers the host merges into one frame, z_order choosing
//! the stacking. The arbitration asserted is therefore the planner's: the
//! assignment of merged layers to planes, the refusal when the merge needs
//! more than three planes, and buffer release when one owner's layers are
//! dropped from the next frame. Which app is dropped when the merge does not
//! fit is the host's decision, not the engine's.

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

fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

/// App A owns buffers 1 (XRGB, z 0) and 2 (ARGB, z 2). App B owns 3 (ARGB,
/// z 1) and 4 (NV12, z 3). One engine, because the host owns all buffers.
const A_BG: BufferId = BufferId(1);
const A_TOP: BufferId = BufferId(2);
const B_WIN: BufferId = BufferId(3);
const B_VIDEO: BufferId = BufferId(4);

fn setup() -> Eng {
    let mut e = Engine::new(FakeBackend::new(caps()));
    register(&mut e, 1, XR24);
    register(&mut e, 2, AR24);
    register(&mut e, 3, AR24);
    register(&mut e, 4, NV12);
    e
}

fn a_layers() -> Vec<Layer> {
    vec![layer(A_BG, 0), layer(A_TOP, 2)]
}

/// A's two layers plus B's RGB layer: three layers, three planes, each plane
/// used once; the bottom layer (app A, z 0) takes the primary plane.
#[test]
fn three_layers_from_two_apps_use_all_three_planes() {
    let mut e = setup();
    let mut layers = a_layers();
    layers.push(layer(B_WIN, 1));
    let got = placement(&mut e, &layers);
    let mut planes: Vec<u32> = got.iter().map(|a| a.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [P34, P42, P49], "{got:?}");
    assert_eq!(on(&got, 0), P34, "{got:?}");
}

/// Together the apps ask for four layers: the planner refuses the whole
/// frame and names a layer it could not place. It does not drop an app, and
/// the refused validation submits nothing.
#[test]
fn four_layers_from_two_apps_are_refused_as_a_whole() {
    let mut e = setup();
    let mut layers = a_layers();
    layers.push(layer(B_WIN, 1));
    layers.push(layer(B_VIDEO, 3));
    let (idx, reasons) = refusal(&mut e, &layers);
    assert!(idx < layers.len());
    assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(e.buffer_state(B_VIDEO), Some(BufferState::Ready));
}

/// App B's NV12 layer takes plane 42 wherever it sits in the stack; the RGB
/// layers of both apps share planes 34 and 49.
#[test]
fn app_b_nv12_takes_plane_42_and_rgb_of_both_apps_share_the_rest() {
    let mut e = setup();
    let layers = [layer(A_BG, 0), layer(B_VIDEO, 1), layer(A_TOP, 2)];
    let got = placement(&mut e, &layers);
    assert_eq!(on(&got, 1), P42, "{got:?}");
    let rgb = [on(&got, 0), on(&got, 2)];
    assert!(rgb.contains(&P34) && rgb.contains(&P49), "{got:?}");
}

/// When app B goes away the host drops its layers from the next frame: app A
/// keeps scanning out, B's buffer is released once the new frame latches, and
/// one plane is left unused.
#[test]
fn app_going_away_releases_its_buffers_and_keeps_the_other() {
    let mut e = setup();
    let mut both = a_layers();
    both.push(layer(B_WIN, 1));
    let first = e.present(&frame(&both)).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
    assert_eq!(e.backend().scanout(OUT).unwrap().len(), 3);

    let only_a = a_layers();
    let second = e.present(&frame(&only_a)).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: second
            },
            DisplayEvent::Released { buffer: B_WIN }
        ]
    );
    let scan = e.backend().scanout(OUT).unwrap();
    assert_eq!(scan.len(), 2);
    let bufs: Vec<BufferId> = scan.iter().map(|s| s.buffer).collect();
    assert!(bufs.contains(&A_BG) && bufs.contains(&A_TOP), "{bufs:?}");
    assert_eq!(e.buffer_state(B_WIN), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(A_BG), Some(BufferState::Scanning));
}

/// After the four-layer merge is refused, dropping app A instead leaves B's
/// two layers, which fit with the NV12 layer on plane 42.
#[test]
fn after_a_refused_merge_dropping_one_app_makes_the_frame_valid() {
    let mut e = setup();
    let mut all = a_layers();
    all.push(layer(B_WIN, 1));
    all.push(layer(B_VIDEO, 3));
    assert!(e.validate(&frame(&all)).is_err());

    let only_b = [layer(B_WIN, 1), layer(B_VIDEO, 3)];
    let got = placement(&mut e, &only_b);
    assert_eq!(on(&got, 1), P42, "{got:?}");
    assert_ne!(on(&got, 0), P42, "{got:?}");
}
