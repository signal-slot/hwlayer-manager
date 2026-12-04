//! Planner and fake-engine test of the extra (overlay and cursor) planes of
//! each CRTC on the recorded BCM2711 (reTerminal CM4, vc4 / HVS5) topology.
//!
//! This is a MODEL, not a hardware result: the fake backend has no HVS, no
//! kernel and no `TEST_ONLY`. The data is copied from
//! `docs/platform-capabilities.md` (BCM2711 section) ("Plane topology
//! with two outputs", observed 2026-11-28, kernel 6.12.47+rpt-rpi-v8,
//! `probe` example): output 0 = CRTC 102 (HDMI-A-1) with primary 91 and
//! cursor 688; output 1 = CRTC 90 (DSI-1) with primary 79 and cursor 677;
//! overlays 127 ... 292 reach both (mask `0b11`); the `MAX_PLANES` cap
//! (16) drops overlays 259, 270, 281 and 292 from the listing. Cursor zpos
//! 1..=17, primary fixed 0, overlays 1..=17, plane alpha, three blend modes:
//! `docs/platform-capabilities.md` (BCM2711 section) (observed 2026-11-28).
//! The source rows (one cursor per CRTC, overlays a pool shared by all
//! non-TXP CRTCs) are in `docs/platform-capabilities.md` (BCM2712/BCM2711 HVS section) (read from
//! source).
//!
//! What the tests show: composition-core's planner looks at output reach,
//! formats and zpos, not at the plane kind, so a cursor plane the backend
//! reports is an ordinary candidate for a layer. It is used last only
//! because it is listed last (primaries, overlays, cursors). Whether the
//! HVS5 profile lets a cursor take a scaled or transformed layer belongs to
//! the profile and is not covered here. The 32 TXP overlays and the
//! writeback CRTC are not modelled.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
};
use composition_fake::FakeBackend;

/// HDMI-A-1, CRTC 102 (observed 2026-11-28).
const HDMI: OutputId = OutputId(0);
/// DSI-1, CRTC 90 (observed 2026-11-28).
const DSI: OutputId = OutputId(1);
const HDMI_PRIMARY: u32 = 91;
const DSI_PRIMARY: u32 = 79;
const HDMI_CURSOR: u32 = 688;
const DSI_CURSOR: u32 = 677;
/// Overlays kept by the 16-plane cap, on the observed step of 11
/// (127 ... 248; 259 ... 292 are dropped, observed 2026-11-28).
const OVERLAY_IDS: [u32; 12] = [127, 138, 149, 160, 171, 182, 193, 204, 215, 226, 237, 248];
const DROPPED_OVERLAY: u32 = 259;

/// The 32 formats probe printed on every plane (observed 2026-11-28).
const FORMATS: [&[u8; 4]; 32] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RG16", b"BG16", b"AR15", b"XR15", b"RG24", b"BG24",
    b"YU16", b"YV16", b"YU24", b"YV24", b"YU12", b"YV12", b"NV12", b"NV21", b"NV16", b"NV61",
    b"XR30", b"AR30", b"AB30", b"XB30", b"RGB8", b"BGR8", b"XR12", b"AR12", b"XB12", b"AB12",
    b"BX12", b"BA12",
];

fn plane(id: u32, kind: PlaneKind, outputs: u32) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        zpos: match kind {
            PlaneKind::Primary => Zpos::Fixed(0),
            _ => Zpos::Range { min: 1, max: 17 },
        },
        ..PlaneCaps::default()
    };
    for code in FORMATS {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

/// The two-output recorded view: primaries, then the twelve kept overlays
/// (mask `0b11`), then the cursors: 2 + 12 + 2 = 16 planes.
fn recorded() -> Capabilities {
    let mut caps = Capabilities::default();
    for (id, size) in [(HDMI, Size::new(1920, 1080)), (DSI, Size::new(720, 1280))] {
        caps.outputs
            .push(OutputCaps {
                id,
                size,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    let planes = [
        (HDMI_PRIMARY, PlaneKind::Primary, 0b01),
        (DSI_PRIMARY, PlaneKind::Primary, 0b10),
    ]
    .into_iter()
    .chain(OVERLAY_IDS.map(|id| (id, PlaneKind::Overlay, 0b11)))
    .chain([
        (HDMI_CURSOR, PlaneKind::Cursor, 0b01),
        (DSI_CURSOR, PlaneKind::Cursor, 0b10),
    ]);
    for (id, kind, mask) in planes {
        caps.planes.push(plane(id, kind, mask)).unwrap();
    }
    caps
}

fn layer(id: u32, z: i32) -> Layer {
    let mut layer = Layer::new(
        BufferId(id),
        Rect::new(0, 0, 64, 64),
        Rect::new(z * 8, z * 8, 64, 64),
        z,
    );
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for i in 0..16 {
        let id = BufferId(100 + i);
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: Size::new(64, 64),
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    }
    engine
}

/// Plane ids the planner assigns to `n` layers on `output`, in layer order.
fn used(engine: &mut Engine<FakeBackend>, output: OutputId, n: u32) -> Result<Vec<u32>, PlanError> {
    let layers: Vec<Layer> = (0..n).map(|i| layer(100 + i, i as i32)).collect();
    match engine.validate(&Frame {
        output,
        layers: &layers,
    }) {
        Ok(plan) => Ok(plan.assignments().iter().map(|a| a.plane.0).collect()),
        Err(Error::Plan(error)) => Err(error),
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

// "Plane topology with two outputs": 16 planes, two primaries, two cursors,
// twelve shared overlays; each primary and cursor on its own CRTC.
#[test]
fn model_matches_the_recorded_plane_list() {
    let caps = recorded();
    assert_eq!(caps.planes.len(), 16);
    let ids = |kind: PlaneKind, mask: u32| -> Vec<u32> {
        caps.planes
            .iter()
            .filter(|p| p.kind == kind && p.outputs == mask)
            .map(|p| p.id.0)
            .collect()
    };
    assert_eq!(ids(PlaneKind::Primary, 0b01), [HDMI_PRIMARY]);
    assert_eq!(ids(PlaneKind::Primary, 0b10), [DSI_PRIMARY]);
    assert_eq!(ids(PlaneKind::Cursor, 0b01), [HDMI_CURSOR]);
    assert_eq!(ids(PlaneKind::Cursor, 0b10), [DSI_CURSOR]);
    assert_eq!(ids(PlaneKind::Overlay, 0b11), OVERLAY_IDS);
    for bit in [1, 2] {
        let reach = caps.planes.iter().filter(|p| p.outputs & bit != 0).count();
        assert_eq!(reach, 14, "primary + cursor + 12 shared overlays");
    }
}

// The capability table holds 16 planes: the next recorded overlay (259) does
// not fit, which is why probe dropped it (observed 2026-11-28).
#[test]
fn a_seventeenth_plane_does_not_fit_the_table() {
    let mut caps = recorded();
    assert!(caps
        .planes
        .push(plane(DROPPED_OVERLAY, PlaneKind::Overlay, 0b11))
        .is_err());
    assert_eq!(caps.planes.len(), 16);
}

// 1..=13 layers on either output take the own primary, then the shared
// overlays in listed order. The own cursor and the other CRTC's primary and
// cursor stay unused.
#[test]
fn up_to_thirteen_layers_use_own_primary_then_shared_overlays() {
    for (out, primary, other_primary, own_cursor, other_cursor) in [
        (HDMI, HDMI_PRIMARY, DSI_PRIMARY, HDMI_CURSOR, DSI_CURSOR),
        (DSI, DSI_PRIMARY, HDMI_PRIMARY, DSI_CURSOR, HDMI_CURSOR),
    ] {
        let mut eng = engine(recorded());
        for n in 1..=13u32 {
            let planes = used(&mut eng, out, n).unwrap();
            assert_eq!(planes.len(), n as usize);
            assert_eq!(planes[0], primary, "{n} layers: layer 0 on the primary");
            assert_eq!(planes[1..], OVERLAY_IDS[..n as usize - 1]);
            for unused in [other_primary, own_cursor, other_cursor] {
                assert!(!planes.contains(&unused), "{n} layers used plane {unused}");
            }
        }
    }
}

// The planner does not read the plane kind: with primary and twelve overlays
// taken, the fourteenth layer goes to the own cursor plane (never the other
// CRTC's). A fifteenth has no plane: OUTPUT|IN_USE at layer 14.
#[test]
fn the_cursor_takes_the_fourteenth_layer_and_a_fifteenth_has_no_plane() {
    for (out, cursor, other_cursor) in [
        (HDMI, HDMI_CURSOR, DSI_CURSOR),
        (DSI, DSI_CURSOR, HDMI_CURSOR),
    ] {
        let mut eng = engine(recorded());
        let planes = used(&mut eng, out, 14).unwrap();
        assert_eq!(planes.len(), 14);
        assert_eq!(planes[13], cursor);
        assert!(!planes.contains(&other_cursor));
        assert_eq!(
            used(&mut eng, out, 15).unwrap_err(),
            PlanError::NoPlane {
                layer: 14,
                reasons: RejectReasons::OUTPUT.union(RejectReasons::IN_USE),
            }
        );
    }
}
