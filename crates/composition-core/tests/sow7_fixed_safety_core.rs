//! SoW §6.7 / §7 safety paragraph at core level, on the fixed two-plane model
//! of the AM62P DSS as the MCU R5F sees it (`backends/twoplane`).
//!
//! **Scope.** The core has no "protected" or "priority" field on `Layer`. The
//! only way a frame can ask for a layer to be kept is capability matching:
//! here the safety layer is the one whose blend (premultiplied) only the safety
//! plane accepts. These tests check that requested placement only: the layer
//! either keeps the safety plane or the frame fails with an explicit
//! `PlanError`, never moved, dropped or demoted silently. They do not check
//! ownership enforced on a SoC; hardware enforcement is not measured.
//!
//! Plane constants are read from source (`ce_twoplane.c`, as in
//! `am62p_dss.rs`); nothing here was observed on a board.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Transform, Zpos,
};

const APP: u32 = 0;
const SAFETY: u32 = 1;
const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1280, 800);

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, size: Size, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size,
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
            &[
                PixelFormat::RGB565,
                PixelFormat::XRGB8888,
                PixelFormat::ARGB8888,
            ],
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
    c.replace_pending = true;
    c
}

fn full() -> Rect {
    Rect::new(0, 0, PANEL.width, PANEL.height)
}

/// The protected layer: premultiplied, so only the safety plane takes it.
fn protected(id: u32, z: i32) -> Layer {
    Layer {
        blend: BlendMode::Premultiplied,
        ..Layer::new(BufferId(id), full(), full(), z)
    }
}

fn other(id: u32, z: i32) -> Layer {
    Layer::new(BufferId(id), full(), full(), z)
}

/// Plans and returns the plane the layer at `index` got, or the error.
fn plane_of(layers: &[Layer], b: &Buffers, index: usize) -> Result<PlaneId, PlanError> {
    let c = caps();
    let p = plan(
        &Frame {
            output: OUT,
            layers,
        },
        &c,
        b,
    )?;
    // The layer must appear exactly once: not dropped, not duplicated.
    let hits: Vec<_> = p
        .assignments()
        .iter()
        .filter(|a| a.layer == index)
        .collect();
    assert_eq!(hits.len(), 1, "layer {index} must be assigned exactly once");
    Ok(hits[0].plane)
}

fn ok_buffers() -> Buffers {
    Buffers(vec![
        buf(1, PANEL, PixelFormat::XRGB8888),
        buf(2, PANEL, PixelFormat::ARGB8888),
    ])
}

/// Row 6.7 / 7.S (requested priority only, not SoC ownership; hardware
/// enforcement is not measured). Baseline: the protected layer is on the
/// safety plane whatever its position in the frame.
#[test]
fn baseline_protected_layer_on_safety_plane() {
    let b = ok_buffers();
    assert_eq!(
        plane_of(&[other(1, 0), protected(2, 1)], &b, 1),
        Ok(PlaneId(SAFETY))
    );
    assert_eq!(
        plane_of(&[protected(2, 1), other(1, 0)], &b, 0),
        Ok(PlaneId(SAFETY))
    );
}

/// Row 7.S (requested priority only; hardware enforcement is not measured).
/// The other producer's buffer changes format: the protected layer keeps the
/// safety plane, or the frame fails with an explicit `NoPlane`.
#[test]
fn other_producer_changes_format() {
    for f in [
        PixelFormat::RGB565,
        PixelFormat::ARGB8888,
        PixelFormat::XRGB8888,
    ] {
        let b = Buffers(vec![buf(1, PANEL, f), buf(2, PANEL, PixelFormat::ARGB8888)]);
        let layers = [other(1, 0), protected(2, 1)];
        match plane_of(&layers, &b, 1) {
            Ok(p) => assert_eq!(p, PlaneId(SAFETY), "format {f:?}"),
            Err(e) => assert!(matches!(e, PlanError::NoPlane { .. }), "{f:?}: {e:?}"),
        }
    }
}

/// Row 7.S (requested priority only; hardware enforcement is not measured).
/// The other producer's buffer changes size (smaller, then larger than the
/// panel): the protected layer stays on its plane or the frame is rejected
/// with an explicit error.
#[test]
fn other_producer_changes_size() {
    for s in [Size::new(640, 400), Size::new(1920, 1080)] {
        let b = Buffers(vec![
            buf(1, s, PixelFormat::XRGB8888),
            buf(2, PANEL, PixelFormat::ARGB8888),
        ]);
        let layers = [other(1, 0), protected(2, 1)];
        match plane_of(&layers, &b, 1) {
            Ok(p) => assert_eq!(p, PlaneId(SAFETY), "size {s:?}"),
            Err(e) => assert!(
                matches!(
                    e,
                    PlanError::NoPlane { .. }
                        | PlanError::InvalidSource { .. }
                        | PlanError::InvalidDestination { .. }
                ),
                "{s:?}: {e:?}"
            ),
        }
    }
}

/// Row 7.S (requested priority only; hardware enforcement is not measured).
/// The other producer's layer count changes: with none, the protected layer
/// still gets the safety plane; with two, the frame fails explicitly rather
/// than evicting the protected layer.
#[test]
fn other_producer_count_changes() {
    let b = ok_buffers();
    assert_eq!(plane_of(&[protected(2, 0)], &b, 0), Ok(PlaneId(SAFETY)));
    let b = Buffers(vec![
        buf(1, PANEL, PixelFormat::XRGB8888),
        buf(3, PANEL, PixelFormat::XRGB8888),
        buf(2, PANEL, PixelFormat::ARGB8888),
    ]);
    let layers = [other(1, 0), other(3, 1), protected(2, 2)];
    assert!(matches!(
        plane_of(&layers, &b, 2),
        Err(PlanError::NoPlane { .. })
    ));
}

/// Row 7.S (requested priority only; hardware enforcement is not measured).
/// The protected layer's own buffer is not available (the core's stand-in for
/// "not ready"; readiness tokens are tested elsewhere): planning fails with
/// `UnknownBuffer` naming that layer. The frame is not planned without it.
#[test]
fn protected_buffer_not_ready_rejects() {
    let b = Buffers(vec![buf(1, PANEL, PixelFormat::XRGB8888)]);
    let layers = [other(1, 0), protected(2, 1)];
    assert_eq!(
        plane_of(&layers, &b, 1),
        Err(PlanError::UnknownBuffer {
            layer: 1,
            buffer: BufferId(2)
        })
    );
    // With the buffer present the same frame plans.
    assert_eq!(plane_of(&layers, &ok_buffers(), 1), Ok(PlaneId(SAFETY)));
}

/// Row 6.7 / 7.S (requested priority only; hardware enforcement is not
/// measured). More layers than planes: the frame fails with an explicit
/// `NoPlane`; no layer is dropped to fit and the protected layer is never
/// demoted onto the app plane.
#[test]
fn more_layers_than_planes_rejects() {
    let b = Buffers(vec![
        buf(1, PANEL, PixelFormat::XRGB8888),
        buf(2, PANEL, PixelFormat::ARGB8888),
        buf(3, PANEL, PixelFormat::XRGB8888),
    ]);
    for layers in [
        [other(1, 0), other(3, 1), protected(2, 2)],
        [protected(2, 0), other(1, 1), other(3, 2)],
        [other(1, 0), protected(2, 1), other(3, 2)],
    ] {
        let c = caps();
        let r = plan(
            &Frame {
                output: OUT,
                layers: &layers,
            },
            &c,
            &b,
        );
        assert!(matches!(r, Err(PlanError::NoPlane { .. })), "{r:?}");
    }
}
