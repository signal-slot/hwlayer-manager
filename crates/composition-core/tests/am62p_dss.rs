//! The AM62P DSS as the MCU R5F sees it through `backends/twoplane`, planned
//! by the composition-core planner and `advise`. Host test on a model: nothing
//! here was observed on a board.
//!
//! Every constant is **read from source**, not observed:
//!
//! - plane count, ids, kinds, fixed z positions, blend modes, formats and
//!   `full_output_only`: `backends/twoplane/ce_twoplane.c`
//!   (`twoplane_capabilities`, `plane_caps`) and `docs/twoplane-backend.md`;
//! - one video port, two hardware planes (`vid`, `vidl1`) per DSS instance:
//!   `docs/am62p-dss-source.md` (rows "Video ports per instance" and "Planes
//!   per instance").
//!
//! The model is the backend's, not the silicon's: the silicon has more
//! formats and a scaler on `vid` (am62p-dss-source), but twoplane exposes
//! none of that, so the planner is shown what the backend would report.
//!
//! The core has no notion of a "safety" or "priority" layer. What it does
//! have is plane capabilities: the safety plane takes only premultiplied
//! ARGB8888, so a layer that needs that blend can only land on it, and the
//! application plane (opaque only) cannot take it. The test asserts that.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    advise, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform,
    Verdict, Zpos,
};

/// read from source: `CE_TWOPLANE_PLANE_APP` (`ce_twoplane.h`).
const APP: u32 = 0;
/// read from source: `CE_TWOPLANE_PLANE_SAFETY` (`ce_twoplane.h`).
const SAFETY: u32 = 1;
/// read from source: one output, one video port (docs/twoplane-backend.md,
/// `out->output_count = 1` in `ce_twoplane.c`).
const OUT: OutputId = OutputId(0);
/// Panel size: not a source constant. A test shape only (1280x800 is a size
/// the board-test doc uses; nothing is read from the panel).
const PANEL: Size = Size::new(1280, 800);

/// read from source: the application plane's formats, `app_formats[]` in
/// `ce_twoplane.c` (RGB565, XRGB8888, ARGB8888; the driver may drop some via
/// `app_format_ok`, all are assumed accepted here).
const APP_FORMATS: [PixelFormat; 3] = [
    PixelFormat::RGB565,
    PixelFormat::XRGB8888,
    PixelFormat::ARGB8888,
];

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size: PANEL,
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

fn plane(id: u32, kind: PlaneKind, z: i32, blend: BlendMode, formats: &[PixelFormat]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: false,
        blend_modes: blend.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(z),
        full_output_only: true,
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

/// `twoplane_capabilities` of `ce_twoplane.c`, read from source:
/// - app: Primary, zpos 0, Opaque only, `APP_FORMATS`;
/// - safety: Overlay, zpos 1, Premultiplied only, ARGB8888 only;
/// - both: Normal transform, no scaler, full output only.
fn caps() -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    c.planes
        .push(plane(
            APP,
            PlaneKind::Primary,
            0,
            BlendMode::Opaque,
            &APP_FORMATS,
        ))
        .unwrap();
    c.planes
        .push(plane(
            SAFETY,
            PlaneKind::Overlay,
            1,
            BlendMode::Premultiplied,
            &[PixelFormat::ARGB8888],
        ))
        .unwrap();
    // read from source: `out->replace_pending = 1` in `ce_twoplane.c`.
    c.replace_pending = true;
    c
}

fn full() -> Rect {
    Rect::new(0, 0, PANEL.width, PANEL.height)
}

/// Opaque application layer.
fn app_layer(id: u32, z: i32) -> Layer {
    Layer::new(BufferId(id), full(), full(), z)
}

/// Premultiplied layer, the only kind the safety plane takes.
fn safety_layer(id: u32, z: i32) -> Layer {
    Layer {
        blend: BlendMode::Premultiplied,
        ..Layer::new(BufferId(id), full(), full(), z)
    }
}

fn assignments(layers: &[Layer], b: &Buffers) -> Result<Vec<(u32, i32)>, PlanError> {
    let c = caps();
    let frame = Frame {
        output: OUT,
        layers,
    };
    plan(&frame, &c, b).map(|p| {
        p.assignments()
            .iter()
            .map(|a| (a.plane.0, a.zpos))
            .collect()
    })
}

#[test]
fn two_layers_map_to_the_two_planes() {
    let layers = [app_layer(1, 0), safety_layer(2, 1)];
    let b = Buffers(vec![
        buf(1, PixelFormat::XRGB8888),
        buf(2, PixelFormat::ARGB8888),
    ]);
    assert_eq!(assignments(&layers, &b), Ok(vec![(APP, 0), (SAFETY, 1)]));

    let c = caps();
    let a = advise(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &c,
        &b,
        &AdviseOptions::default(),
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(a.is_direct());
    assert_eq!(a.promoted(), 2);
    assert_eq!(a.compose_run(), None);
}

#[test]
fn app_formats_all_reach_the_app_plane() {
    for f in APP_FORMATS {
        let layers = [app_layer(1, 0)];
        let b = Buffers(vec![buf(1, f)]);
        assert_eq!(assignments(&layers, &b), Ok(vec![(APP, 0)]), "{f:?}");
    }
}

#[test]
fn the_safety_layer_stays_on_its_own_plane() {
    // A premultiplied ARGB8888 layer alone cannot use the app plane (opaque
    // only): it goes to the safety plane, whatever its z.
    let b = Buffers(vec![buf(1, PixelFormat::ARGB8888)]);
    assert_eq!(
        assignments(&[safety_layer(1, 0)], &b),
        Ok(vec![(SAFETY, 1)])
    );
    // Given in the opposite frame order, the app layer keeps the app plane.
    let layers = [safety_layer(2, 1), app_layer(1, 0)];
    let b = Buffers(vec![
        buf(1, PixelFormat::XRGB8888),
        buf(2, PixelFormat::ARGB8888),
    ]);
    let c = caps();
    let p = plan(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &c,
        &b,
    )
    .unwrap();
    let plane_of = |layer: usize| {
        p.assignments()
            .iter()
            .find(|a| a.layer == layer)
            .unwrap()
            .plane
    };
    assert_eq!(plane_of(0), PlaneId(SAFETY));
    assert_eq!(plane_of(1), PlaneId(APP));
}

#[test]
fn safety_plane_takes_only_argb8888() {
    // RGB565 is an app-plane format; the safety plane has only ARGB8888.
    let layers = [safety_layer(1, 0)];
    let b = Buffers(vec![buf(1, PixelFormat::RGB565)]);
    assert!(matches!(
        assignments(&layers, &b),
        Err(PlanError::NoPlane { layer: 0, reasons }) if reasons.contains(RejectReasons::FORMAT)
    ));
}

#[test]
fn a_third_layer_has_no_plane_and_advise_composes() {
    let layers = [app_layer(1, 0), app_layer(2, 1), safety_layer(3, 2)];
    let b = Buffers(vec![
        buf(1, PixelFormat::XRGB8888),
        buf(2, PixelFormat::ARGB8888),
        buf(3, PixelFormat::ARGB8888),
    ]);
    // Documented refusal: no plane for the layer left over.
    assert!(matches!(
        assignments(&layers, &b),
        Err(PlanError::NoPlane { .. })
    ));

    // Documented fallback: with a composition target `advise` composes a run
    // of layers into one buffer and puts that on a plane.
    let c = caps();
    let opts = AdviseOptions {
        compose: Some(ComposeTarget {
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let a = advise(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &c,
        &b,
        &opts,
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(!a.is_direct());
    assert!(a.compose().is_some());
    assert!(a.compose_run().is_some());
    // The safety layer, the top one, is not part of the composed run: it
    // stays on its plane.
    assert!(matches!(
        a.layers()[2].placement,
        Placement::Plane(x) if x.plane == PlaneId(SAFETY)
    ));
    assert_eq!(a.layers()[2].blocker, Blocker::None);
}
