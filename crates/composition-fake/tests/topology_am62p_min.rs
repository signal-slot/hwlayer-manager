//! AM62P DSS two-plane topology on the fake backend: a MODEL typed in from
//! merged source docs, a host test with no hardware claim.
//!
//! Modelled properties and their source doc:
//! - One output, two planes per video port: `docs/am62p-dss-limits-source.md`
//!   section 1 (`vid` and `vidl1`, one pair per DSS instance; "two planes"
//!   means these two on one video port) and `docs/twoplane-backend.md`
//!   (two planes on one output).
//! - Plane kinds: the lite `vidl1` is Primary, the full `vid` is Overlay, with
//!   one CRTC (`docs/am62p-dss-limits-source.md` section 1). Plane ids 1 and 0
//!   (`docs/am62p-dss-source.md`, "Planes per instance"), created in the
//!   order vidl1, vid.
//! - Scaling: only `vid` scales, up 16x, down 4x (5-tap); `vidl1` has none
//!   (`docs/am62p-dss-limits-source.md` section 2).
//! - Formats: the same list on both planes, linear only
//!   (`docs/am62p-dss-limits-source.md` section 3).
//! - zpos: mutable 0..=1 on both planes (`docs/am62p-dss-limits-source.md`
//!   section 5); both planes reach the one output (mask 0x1, same section 1).
//! - Plane alpha, blend modes Premultiplied and Coverage (no None)
//!   (`docs/am62p-dss-limits-source.md` section 5). Transforms: none (no
//!   rotation property, "Rotation" row of `docs/am62p-dss-source.md`).
//!
//! Not modelled (the fake API cannot express them, or the docs give no
//! value): the GO bit and shadow-register latch per video port; input-width
//! limits of the 5-tap and 3-tap scaler filters; horizontal decimation limit
//! (128); source x/y/width multiples of hsub/vsub for YUV; colour encoding
//! and range properties; the colour-space check for YUV; whether VIDL renders
//! YUV; memory-bandwidth check; per-plane maximum size, pitch and alignment
//! (not recorded in the docs); shared mode with a remote core; the second
//! output of a two-CRTC setup; the panel size (1280x800 below is arbitrary).

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, RejectReasons, ScaleLimits, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 800);
const FULL: Rect = Rect::new(0, 0, 1280, 800);
const WINDOW: Rect = Rect::new(100, 100, 400, 300);
const WINDOW_SRC: Rect = Rect::new(0, 0, 400, 300);

/// `vidl1`: hw id 1, the lite plane, created first.
const VIDL1: PlaneId = PlaneId(1);
/// `vid`: hw id 0, the full plane.
const VID: PlaneId = PlaneId(0);

const BG: BufferId = BufferId(1);
const OVL: BufferId = BufferId(2);
const THIRD: BufferId = BufferId(3);

/// The 29 formats the source doc names (fourcc), linear on both planes.
const FORMATS: [&[u8; 4]; 29] = [
    b"AR12", b"AB12", b"RA12", b"RG16", b"BG16", b"AR15", b"AB15", b"AR24", b"AB24", b"RA24",
    b"BA24", b"RG24", b"BG24", b"AR30", b"AB30", b"XR12", b"XB12", b"RX12", b"XR15", b"XB15",
    b"XR24", b"XB24", b"RX24", b"BX24", b"XR30", b"XB30", b"YUYV", b"UYVY", b"NV12",
];

fn plane(id: PlaneId, kind: PlaneKind, scaling: Option<ScaleLimits>) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        scaling,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Coverage.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 1 },
        ..PlaneCaps::default()
    };
    for code in FORMATS {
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
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(VIDL1, PlaneKind::Primary, None))
        .unwrap();
    caps.planes
        .push(plane(
            VID,
            PlaneKind::Overlay,
            Some(ScaleLimits {
                max_upscale: 16 << 16,
                max_downscale: 4 << 16,
            }),
        ))
        .unwrap();
    caps
}

fn register(engine: &mut Engine<FakeBackend>, id: BufferId, size: Size, format: PixelFormat) {
    let info = BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    };
    engine.register_buffer(id, info).unwrap();
    engine.finish_write(id).unwrap();
}

fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    register(&mut engine, BG, SCREEN, PixelFormat::RGB565);
    register(&mut engine, OVL, Size::new(400, 300), PixelFormat::ARGB8888);
    register(
        &mut engine,
        THIRD,
        Size::new(400, 300),
        PixelFormat::ARGB8888,
    );
    engine
}

fn premul(mut layer: Layer) -> Layer {
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

// Models: docs/am62p-dss-limits-source.md sections 1, 2, 3, 5.
#[test]
fn topology_reports_two_planes_as_the_docs_describe() {
    let engine = engine();
    let caps = engine.capabilities();
    assert_eq!(caps.outputs.len(), 1);
    assert_eq!(caps.planes.len(), 2);
    let (lite, full) = (&caps.planes[0], &caps.planes[1]);
    assert_eq!((lite.id, lite.kind), (VIDL1, PlaneKind::Primary));
    assert_eq!((full.id, full.kind), (VID, PlaneKind::Overlay));
    assert!(lite.scaling.is_none(), "lite plane cannot scale");
    let limits = full.scaling.expect("vid scales");
    assert_eq!(
        (limits.max_upscale, limits.max_downscale),
        (16 << 16, 4 << 16)
    );
    for p in [lite, full] {
        assert_eq!(p.outputs, 1);
        assert_eq!(p.zpos, Zpos::Range { min: 0, max: 1 });
        assert!(p.plane_alpha);
        assert_eq!(p.transforms, 0);
        assert_eq!(p.formats.len(), FORMATS.len());
        assert!(p.blend_modes & BlendMode::Premultiplied.mask() != 0);
        assert!(p.blend_modes & BlendMode::Coverage.mask() != 0);
        assert!(p.blend_modes & BlendMode::Opaque.mask() == 0, "no None");
    }
}

// Models: background on the lite primary plane at zpos 0, overlay on the full
// plane at zpos 1 (docs/am62p-dss-limits-source.md sections 1 and 5).
#[test]
fn two_layers_go_on_the_two_planes_in_z_order() {
    let mut engine = engine();
    let layers = [
        premul(Layer::new(BG, FULL, FULL, 0)),
        premul(Layer::new(OVL, WINDOW_SRC, WINDOW, 1)),
    ];
    let plan = engine.validate(&frame(&layers)).unwrap();
    let placed: Vec<(usize, u32, i32)> = plan
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0, a.zpos))
        .collect();
    assert_eq!(placed, [(0, 1, 0), (1, 0, 1)]);
    let submission = engine.present(&frame(&layers)).unwrap();
    engine.backend_mut().vsync();
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    assert_eq!(
        events,
        [DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
    assert_eq!(
        engine.backend().scanout(OUT).unwrap(),
        [
            PlaneState {
                plane: VIDL1,
                buffer: BG,
                zpos: 0
            },
            PlaneState {
                plane: VID,
                buffer: OVL,
                zpos: 1
            },
        ]
    );
}

// NOTE: current behaviour: a third layer is refused with NoPlane IN_USE on
// layer 2 (no plane left); the planner does not compose or fall back.
#[test]
fn three_layers_are_refused_for_lack_of_a_plane() {
    let mut engine = engine();
    let layers = [
        premul(Layer::new(BG, FULL, FULL, 0)),
        premul(Layer::new(OVL, WINDOW_SRC, WINDOW, 1)),
        premul(Layer::new(
            THIRD,
            WINDOW_SRC,
            Rect::new(500, 400, 400, 300),
            2,
        )),
    ];
    match engine.present(&frame(&layers)).unwrap_err() {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => {
            assert_eq!((layer, reasons), (2, RejectReasons::IN_USE));
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    assert_eq!(engine.backend().commit_count(), 0);
}
