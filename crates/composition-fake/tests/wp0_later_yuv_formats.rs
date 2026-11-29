//! WP0 "Video + UI" with YUV formats other than NV12, on three modelled planes.
//!
//! MODEL, NOT A HARDWARE RESULT. The planes are typed in for this test and
//! copy no recorded board; nothing here ran on a device and nothing counts
//! toward any milestone. The tests show only how the shared planner places a
//! video layer under an ARGB UI layer for each YUV format `composition-core`
//! knows (NV12, NV21, NV16, YUYV, UYVY, YUV420) and for `P010`, which the core
//! does not name.
//!
//! API note: the planner has no composition fallback. A layer no plane can
//! take makes `Engine::validate` fail with `PlanError::NoPlane` and the
//! reject reasons; falling back to composition is the caller's decision. So
//! "mismatch falls back" is checked as "the frame is refused with FORMAT, and
//! the video layer is never placed on a plane that does not list its format".
//!
//! Three topologies, each a RGB-only primary plus one overlay, zpos 0..=2:
//! * `Nv12Only`: the overlay takes RGB and NV12.
//! * `Several`: the overlay takes RGB, NV12, NV16, YUYV and UYVY.
//! * `NoYuv`: the overlay takes RGB only.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, ScaleLimits, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const PRIMARY: u32 = 10;
const OVERLAY: u32 = 20;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const XR24: PixelFormat = PixelFormat::XRGB8888;
const P010: PixelFormat = PixelFormat::fourcc(b"P010");

/// Every YUV format the core knows, plus one it does not name.
const ALL_YUV: [PixelFormat; 7] = [
    PixelFormat::NV12,
    PixelFormat::NV21,
    PixelFormat::NV16,
    PixelFormat::YUYV,
    PixelFormat::UYVY,
    PixelFormat::YUV420,
    P010,
];

#[derive(Clone, Copy)]
enum Topo {
    Nv12Only,
    Several,
    NoYuv,
}

impl Topo {
    fn overlay_yuv(self) -> &'static [PixelFormat] {
        match self {
            Topo::Nv12Only => &[PixelFormat::NV12],
            Topo::Several => &[
                PixelFormat::NV12,
                PixelFormat::NV16,
                PixelFormat::YUYV,
                PixelFormat::UYVY,
            ],
            Topo::NoYuv => &[],
        }
    }
}

fn plane(id: u32, kind: PlaneKind, yuv: &[PixelFormat], scaling: Option<ScaleLimits>) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for f in [AR24, XR24].iter().chain(yuv) {
        caps.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    caps
}

fn caps(topo: Topo, overlay_scaling: Option<ScaleLimits>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(PRIMARY, PlaneKind::Primary, &[], None))
        .unwrap();
    caps.planes
        .push(plane(
            OVERLAY,
            PlaneKind::Overlay,
            topo.overlay_yuv(),
            overlay_scaling,
        ))
        .unwrap();
    caps
}

type Eng = Engine<FakeBackend>;

fn engine(topo: Topo) -> Eng {
    Engine::new(FakeBackend::new(caps(topo, None)))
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

fn layer(buffer: BufferId, src: Size, dst: Size, z: i32) -> Layer {
    let mut l = Layer::new(
        buffer,
        Rect::new(0, 0, src.width, src.height),
        Rect::new(0, 0, dst.width, dst.height),
        z,
    );
    l.blend = BlendMode::Premultiplied;
    l
}

/// Video at z 0 and the ARGB UI at z 1, both full screen.
fn video_ui(e: &mut Eng, format: PixelFormat) -> [Layer; 2] {
    let v = register(e, 1, SIZE, format);
    let ui = register(e, 2, SIZE, AR24);
    [layer(v, SIZE, SIZE, 0), layer(ui, SIZE, SIZE, 1)]
}

/// Placement as `(layer, plane, zpos)`, or the refusal.
type Placed = Vec<(usize, u32, i32)>;

fn plan(e: &mut Eng, layers: &[Layer]) -> Result<Placed, (usize, RejectReasons)> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    match e.validate(&frame) {
        Ok(p) => Ok(p
            .assignments()
            .iter()
            .map(|a| (a.layer, a.plane.0, a.zpos))
            .collect()),
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => Err((layer, reasons)),
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

fn find(got: &[(usize, u32, i32)], layer: usize) -> (u32, i32) {
    let a = got.iter().find(|a| a.0 == layer).unwrap();
    (a.1, a.2)
}

/// The oracle: a topology lists the format on the overlay or it does not.
fn overlay_takes(topo: Topo, f: PixelFormat) -> bool {
    topo.overlay_yuv().contains(&f)
}

/// Each YUV format, each topology: placed on the overlay exactly when the
/// overlay lists it, otherwise the frame is refused for FORMAT on the video
/// layer (index 0). Never placed on the RGB-only primary. The UI stays above.
#[test]
fn video_under_ui_every_format_every_topology() {
    for topo in [Topo::Nv12Only, Topo::Several, Topo::NoYuv] {
        for f in ALL_YUV {
            let mut e = engine(topo);
            let layers = video_ui(&mut e, f);
            let got = plan(&mut e, &layers);
            if overlay_takes(topo, f) {
                let got = got.unwrap_or_else(|r| panic!("{f:?} refused: {r:?}"));
                assert_eq!(got.len(), 2, "{f:?}");
                let (vp, vz) = find(&got, 0);
                let (up, uz) = find(&got, 1);
                assert_eq!(vp, OVERLAY, "{f:?} video plane");
                assert_eq!(up, PRIMARY, "{f:?} UI plane");
                assert!(uz > vz, "{f:?}: UI zpos {uz} not above video zpos {vz}");
            } else {
                let (idx, reasons) = got.expect_err("format no plane lists must be refused");
                assert_eq!(idx, 0, "{f:?}: the video layer is the one refused");
                assert!(reasons.contains(RejectReasons::FORMAT), "{f:?} {reasons:?}");
            }
        }
    }
}

/// Spot checks of the table above, so a change to the oracle shows up.
#[test]
fn nv12_only_plane_takes_nv12_and_nothing_else() {
    let mut e = engine(Topo::Nv12Only);
    let layers = video_ui(&mut e, PixelFormat::NV12);
    assert!(plan(&mut e, &layers).is_ok());
    for f in ALL_YUV.iter().copied().filter(|f| *f != PixelFormat::NV12) {
        let mut e = engine(Topo::Nv12Only);
        let layers = video_ui(&mut e, f);
        assert!(plan(&mut e, &layers).is_err(), "{f:?} must not be placed");
    }
}

/// The several-format plane takes exactly its four listed formats; NV21,
/// YUV420 and the unnamed P010 fall through to a refusal.
#[test]
fn several_format_plane_takes_exactly_its_list() {
    let taken = [
        PixelFormat::NV12,
        PixelFormat::NV16,
        PixelFormat::YUYV,
        PixelFormat::UYVY,
    ];
    for f in ALL_YUV {
        let mut e = engine(Topo::Several);
        let layers = video_ui(&mut e, f);
        assert_eq!(plan(&mut e, &layers).is_ok(), taken.contains(&f), "{f:?}");
    }
}

/// With no YUV plane every YUV format is refused, the UI layer alone still
/// plans, and the video layer is never put on the primary or overlay.
#[test]
fn no_yuv_plane_refuses_video_but_ui_alone_plans() {
    for f in ALL_YUV {
        let mut e = engine(Topo::NoYuv);
        let layers = video_ui(&mut e, f);
        let (idx, reasons) = plan(&mut e, &layers).unwrap_err();
        assert_eq!(idx, 0, "{f:?}");
        assert!(reasons.contains(RejectReasons::FORMAT), "{f:?}");
        // The fallback the caller owns: drop the video layer, keep the UI.
        let ui_only = [layers[1]];
        let got = plan(&mut e, &ui_only).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(find(&got, 0).0, PRIMARY, "{f:?}");
    }
}

/// An ARGB UI under the video (UI z 0, video z 1) on a plane set where only
/// the overlay takes YUV: the primary's zpos range still lets the UI go below,
/// the video stays on the overlay above it.
#[test]
fn ui_below_video_places_video_on_overlay_above() {
    let mut e = engine(Topo::Several);
    let v = register(&mut e, 1, SIZE, PixelFormat::YUYV);
    let ui = register(&mut e, 2, SIZE, AR24);
    let layers = [layer(v, SIZE, SIZE, 1), layer(ui, SIZE, SIZE, 0)];
    let got = plan(&mut e, &layers).unwrap();
    let (vp, vz) = find(&got, 0);
    let (up, uz) = find(&got, 1);
    assert_eq!((vp, up), (OVERLAY, PRIMARY));
    assert!(vz > uz);
}

/// Two video layers of listed formats compete for the single YUV overlay: the
/// second is refused (IN_USE from the overlay, FORMAT from the primary), not
/// put on the primary.
#[test]
fn second_video_layer_is_not_placed_on_the_wrong_plane() {
    let mut e = engine(Topo::Several);
    let a = register(&mut e, 1, SIZE, PixelFormat::NV12);
    let b = register(&mut e, 2, SIZE, PixelFormat::UYVY);
    let layers = [layer(a, SIZE, SIZE, 0), layer(b, SIZE, SIZE, 1)];
    let (idx, reasons) = plan(&mut e, &layers).unwrap_err();
    assert_eq!(idx, 1);
    assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
    assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
}

/// Scaling: the core models per-plane limits. A 1280x720 NV16 video scaled up
/// to the screen (1.5x) fits a plane with 2x upscale; a 4x enlargement does
/// not and is refused for SCALING, not moved to the primary (which cannot
/// scale and would also reject on FORMAT).
#[test]
fn video_scaling_limits_are_respected() {
    const ONE: u32 = 0x1_0000;
    let limits = ScaleLimits {
        max_upscale: 2 * ONE,
        max_downscale: 2 * ONE,
    };
    let mk = || Engine::new(FakeBackend::new(caps(Topo::Several, Some(limits))));
    let src = |w, h| Size::new(w, h);

    // 1.5x up: placed on the overlay.
    let mut e = mk();
    let v = register(&mut e, 1, src(1280, 720), PixelFormat::NV16);
    let layers = [layer(v, src(1280, 720), SIZE, 0)];
    assert_eq!(find(&plan(&mut e, &layers).unwrap(), 0).0, OVERLAY);

    // 2x down (3840x2160 to 1920x1080): at the limit, placed.
    let mut e = mk();
    let v = register(&mut e, 1, src(3840, 2160), PixelFormat::YUYV);
    let layers = [layer(v, src(3840, 2160), SIZE, 0)];
    assert_eq!(find(&plan(&mut e, &layers).unwrap(), 0).0, OVERLAY);

    // 4x up (480x270 to 1920x1080): refused for SCALING.
    let mut e = mk();
    let v = register(&mut e, 1, src(480, 270), PixelFormat::NV12);
    let layers = [layer(v, src(480, 270), SIZE, 0)];
    let (idx, reasons) = plan(&mut e, &layers).unwrap_err();
    assert_eq!(idx, 0);
    assert!(reasons.contains(RejectReasons::SCALING), "{reasons:?}");

    // 4x down (7680x4320 buffer is not needed: use 1920x1080 to 480x270).
    let mut e = mk();
    let v = register(&mut e, 1, SIZE, PixelFormat::NV12);
    let layers = [layer(v, SIZE, src(480, 270), 0)];
    let (_, reasons) = plan(&mut e, &layers).unwrap_err();
    assert!(reasons.contains(RejectReasons::SCALING), "{reasons:?}");

    // A matching format but a scaling plane that is out of range never
    // lets the primary take the video: with the UI added the result is the
    // same refusal of layer 0.
    let mut e = mk();
    let v = register(&mut e, 1, src(480, 270), PixelFormat::NV12);
    let ui = register(&mut e, 2, SIZE, AR24);
    let layers = [layer(v, src(480, 270), SIZE, 0), layer(ui, SIZE, SIZE, 1)];
    assert_eq!(plan(&mut e, &layers).unwrap_err().0, 0);
}

/// The engine's verdict does not depend on the order the formats are tried:
/// replanning the same frame twice gives the same answer, and a refused frame
/// leaves the engine able to plan a placeable one afterwards.
#[test]
fn refusal_is_stable_and_leaves_the_engine_usable() {
    let mut e = engine(Topo::Nv12Only);
    let bad = video_ui(&mut e, PixelFormat::NV16);
    let first = plan(&mut e, &bad).unwrap_err();
    let second = plan(&mut e, &bad).unwrap_err();
    assert_eq!(first, second);
    let v = register(&mut e, 10, SIZE, PixelFormat::NV12);
    let ui = register(&mut e, 11, SIZE, AR24);
    let ok = [layer(v, SIZE, SIZE, 0), layer(ui, SIZE, SIZE, 1)];
    let got = plan(&mut e, &ok).unwrap();
    assert_eq!((find(&got, 0).0, find(&got, 1).0), (OVERLAY, PRIMARY));
}
