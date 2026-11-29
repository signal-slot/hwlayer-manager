//! Planner on an AM62P DSS two-plane topology that loses a plane and gets it
//! back. This is a HOST MODEL of the topology, not a board observation:
//! nothing here was observed on hardware.
//!
//! The topology and the plane properties follow `tests/am62p_dss.rs`, which
//! reads them from `backends/twoplane/ce_twoplane.c` and
//! `docs/am62p-dss-source.md`: one output; an application plane (Primary,
//! zpos 0, opaque, RGB565/XRGB8888/ARGB8888) and a safety plane (Overlay,
//! zpos 1, premultiplied ARGB8888 only); no scaler, full output only. The
//! panel size is a test shape.
//!
//! The planner is a pure function of `Capabilities`; the core has no API that
//! removes a plane in place. A "plane loss" is therefore modelled the way a
//! backend reports it: the next plan is made against capabilities without that
//! plane, and recovery is capabilities with it again. Each step builds a fresh
//! `Capabilities`. The core has no "safety layer" notion; a layer is the
//! safety layer here because only the safety plane takes its blend mode.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Transform, Zpos,
};

const APP: u32 = 0;
const SAFETY: u32 = 1;
const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1280, 800);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let format = match buffer.0 {
            1 => PixelFormat::XRGB8888,
            2 => PixelFormat::ARGB8888,
            _ => return None,
        };
        Some(BufferInfo {
            size: PANEL,
            format,
            modifier: Modifier::LINEAR,
        })
    }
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

/// Capabilities with the named planes present.
fn caps(app: bool, safety: bool) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    if app {
        let f = [
            PixelFormat::RGB565,
            PixelFormat::XRGB8888,
            PixelFormat::ARGB8888,
        ];
        let p = plane(APP, PlaneKind::Primary, 0, BlendMode::Opaque, &f);
        c.planes.push(p).unwrap();
    }
    if safety {
        let f = [PixelFormat::ARGB8888];
        let p = plane(SAFETY, PlaneKind::Overlay, 1, BlendMode::Premultiplied, &f);
        c.planes.push(p).unwrap();
    }
    c.replace_pending = true;
    c
}

fn full() -> Rect {
    Rect::new(0, 0, PANEL.width, PANEL.height)
}

fn app_layer() -> Layer {
    Layer::new(BufferId(1), full(), full(), 0)
}

fn safety_layer() -> Layer {
    Layer {
        blend: BlendMode::Premultiplied,
        ..Layer::new(BufferId(2), full(), full(), 1)
    }
}

/// `(layer index, plane id)` pairs of the plan, or the refusal.
fn place(layers: &[Layer], c: &Capabilities) -> Result<Vec<(usize, u32)>, PlanError> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    plan(&frame, c, &Buffers).map(|p| {
        p.assignments()
            .iter()
            .map(|a| (a.layer, a.plane.0))
            .collect()
    })
}

#[test]
fn app_plane_lost_and_recovered() {
    let scene = [app_layer(), safety_layer()];
    let both = Ok(vec![(0, APP), (1, SAFETY)]);

    // (1) both planes: each layer on its own plane.
    assert_eq!(place(&scene, &caps(true, true)), both);

    // (2) app plane gone. The planner has no fallback composition: two
    // layers for one plane is refused before any search, as NoPlane with
    // IN_USE, naming the layer beyond the plane count (index 1, the safety
    // layer; the first `count - planes` layers by z order stay unnamed).
    // OBSERVED: the refusal names the safety layer, not the app layer that
    // actually has no suitable plane; the reason is IN_USE, not BLEND/FORMAT.
    assert_eq!(
        place(&scene, &caps(false, true)),
        Err(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::IN_USE
        })
    );
    // The safety layer alone still lands on the safety plane.
    assert_eq!(
        place(&scene[1..], &caps(false, true)),
        Ok(vec![(0, SAFETY)])
    );

    // (3) the plane comes back: placed again as in (1).
    assert_eq!(place(&scene, &caps(true, true)), both);
}

#[test]
fn safety_plane_lost_and_recovered() {
    let scene = [app_layer(), safety_layer()];
    let both = Ok(vec![(0, APP), (1, SAFETY)]);
    assert_eq!(place(&scene, &caps(true, true)), both);

    // (4) safety plane gone: same refusal as for the app plane (two layers,
    // one plane: NoPlane at layer 1 with IN_USE). The scene is not silently
    // dropped or demoted. OBSERVED: same shape as step (2), the reason does
    // not say that the safety layer's blend needs the lost plane. The app
    // layer alone keeps the app plane.
    assert_eq!(
        place(&scene, &caps(true, false)),
        Err(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::IN_USE
        })
    );
    assert_eq!(place(&scene[..1], &caps(true, false)), Ok(vec![(0, APP)]));

    // Recovery: both planes again.
    assert_eq!(place(&scene, &caps(true, true)), both);
}

#[test]
fn both_planes_lost_refuses_everything() {
    let scene = [app_layer(), safety_layer()];
    assert!(matches!(
        place(&scene, &caps(false, false)),
        Err(PlanError::NoPlane { layer: 0, .. })
    ));
    assert_eq!(
        place(&scene, &caps(true, true)),
        Ok(vec![(0, APP), (1, SAFETY)])
    );
}
