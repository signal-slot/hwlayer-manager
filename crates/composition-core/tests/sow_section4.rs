//! SoW §4.1 bullet 3 and the "Important" paragraph, as a host model: the
//! planner is given `Capabilities` that hold only a subset of a larger
//! device, the way a DRM lease holds only some of the device's connectors,
//! CRTCs and planes.
//!
//! Host model only: no DRM lease is opened, no DRM device is touched and
//! nothing here is a hardware result. The "device" is a made-up eight-plane,
//! two-output table; `lease_subset` copies the planes and outputs a lease
//! would hold into a fresh `Capabilities`. Only the public API of
//! `composition-core` is used.
//!
//! What the tests pin: layers land only on planes present in the
//! `Capabilities` (a), a frame needing more planes than the subset has is
//! refused with `PlanError::NoPlane` (the planner has no composition
//! fallback; `advise` turns that into one) (b), absent planes and outputs
//! never appear in a `Plan` (c), and one output's plan uses only planes
//! that reach that output (d).

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Transform, Zpos,
};

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const XR24: PixelFormat = PixelFormat::fourcc(b"XR24");

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer.0 < 100).then_some(BufferInfo {
            size: Size::new(256, 256),
            format: XR24,
            modifier: Modifier::LINEAR,
        })
    }
}

/// Plane ids of the model device. Planes 10..=13 reach output 0 only,
/// 20..=23 reach output 1 only.
const DEVICE_PLANES: [u32; 8] = [10, 11, 12, 13, 20, 21, 22, 23];

fn plane(id: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: if id % 10 == 0 {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        },
        outputs: 0,
        plane_alpha: true,
        blend_modes: (1 << BlendMode::Opaque as u8)
            | (1 << BlendMode::Coverage as u8)
            | (1 << BlendMode::Premultiplied as u8),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: 7 },
        ..PlaneCaps::default()
    };
    p.formats
        .push(FormatModifier::linear(XR24))
        .expect("one format fits");
    p
}

fn output(id: OutputId) -> OutputCaps {
    OutputCaps {
        id,
        size: Size::new(640, 480),
        refresh_mhz: 60_000,
    }
}

/// What a lease holding `planes` and `outputs` of the device would report.
/// Plane `outputs` masks are indexes into the lease's own output list, as the
/// planner reads them, so they are rebuilt here.
fn lease_subset(planes: &[u32], outputs: &[OutputId]) -> Capabilities {
    let mut caps = Capabilities::default();
    for &o in outputs {
        caps.outputs.push(output(o)).expect("outputs fit");
    }
    for &id in planes {
        assert!(DEVICE_PLANES.contains(&id), "not a device plane: {id}");
        let mut p = plane(id);
        let device_output = if id < 20 { OUT0 } else { OUT1 };
        p.outputs = caps
            .output_index(device_output)
            .map_or(0, |index| 1u32 << index);
        caps.planes.push(p).expect("planes fit");
    }
    caps
}

fn layer(buffer: u32, z: i32) -> Layer {
    Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, 256, 256),
        Rect::new(0, 0, 256, 256),
        z,
    )
}

fn layers(n: u32) -> Vec<Layer> {
    (0..n).map(|i| layer(i + 1, i as i32)).collect()
}

fn plan_ids(p: &composition_core::Plan) -> Vec<u32> {
    p.assignments().iter().map(|a| a.plane.0).collect()
}

fn frame(output: OutputId, layers: &[Layer]) -> Frame<'_> {
    Frame { output, layers }
}

#[test]
fn sow4_layers_use_only_planes_in_the_subset() {
    // The lease holds two of the four output-0 planes.
    let caps = lease_subset(&[11, 13], &[OUT0]);
    let ls = layers(2);
    let p = plan(&frame(OUT0, &ls), &caps, &Buffers).expect("two layers fit two planes");
    let mut ids = plan_ids(&p);
    ids.sort_unstable();
    assert_eq!(ids, [11, 13]);
    for a in p.assignments() {
        assert_eq!(caps.planes[a.plane_index].id, a.plane);
    }
}

#[test]
fn sow4_frame_needing_more_planes_than_the_subset_is_refused() {
    let caps = lease_subset(&[11, 13], &[OUT0]);
    let ls = layers(3);
    let err =
        plan(&frame(OUT0, &ls), &caps, &Buffers).expect_err("three layers cannot fit two planes");
    // Current behaviour: the planner refuses with NoPlane, never reaching
    // for the device's other planes and with no composition fallback.
    match err {
        PlanError::NoPlane { layer, reasons } => {
            assert_eq!(layer, 2);
            // The reason is IN_USE (both planes taken), not RESOURCE or
            // OUTPUT: the planner reports no trace of the absent planes.
            assert_eq!(reasons, RejectReasons::IN_USE);
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    // The same three layers fit once the lease holds three planes.
    let caps = lease_subset(&[11, 12, 13], &[OUT0]);
    let p = plan(&frame(OUT0, &ls), &caps, &Buffers).expect("fits three planes");
    assert_eq!(p.assignments().len(), 3);
}

#[test]
fn sow4_absent_planes_and_outputs_never_appear() {
    // Planes 20 and 21 are listed, but reach only output 1, which the lease
    // does not hold.
    let caps = lease_subset(&[10, 11, 20, 21], &[OUT0]);
    let ls = layers(2);
    let p = plan(&frame(OUT0, &ls), &caps, &Buffers).expect("fits");
    let ids = plan_ids(&p);
    assert!(ids.iter().all(|id| [10, 11].contains(id)), "{ids:?}");
    for absent in [12, 13, 22, 23] {
        assert!(!ids.contains(&absent));
    }
    // Output 1 is not held: planning for it is UnknownOutput.
    assert_eq!(
        plan(&frame(OUT1, &ls), &caps, &Buffers).unwrap_err(),
        PlanError::UnknownOutput(OUT1)
    );
    // A third layer does not reach the listed-but-unreachable planes.
    let ls = layers(3);
    assert!(matches!(
        plan(&frame(OUT0, &ls), &caps, &Buffers),
        Err(PlanError::NoPlane { .. })
    ));
}

#[test]
fn sow4_each_outputs_plan_uses_only_its_own_planes() {
    let caps = lease_subset(&[10, 11, 12, 20, 21], &[OUT0, OUT1]);
    let cases: [(OutputId, &[u32]); 2] = [(OUT0, &[10, 11, 12]), (OUT1, &[20, 21])];
    for (out, own) in cases {
        let ls = layers(own.len() as u32);
        let p = plan(&frame(out, &ls), &caps, &Buffers).expect("fits");
        assert_eq!(p.output(), out);
        let ids = plan_ids(&p);
        assert_eq!(ids.len(), own.len());
        assert!(ids.iter().all(|id| own.contains(id)), "{out:?}: {ids:?}");
    }
    // Output 1 has two planes only: three layers must not borrow plane 12.
    let ls = layers(3);
    assert!(matches!(
        plan(&frame(OUT1, &ls), &caps, &Buffers),
        Err(PlanError::NoPlane { .. })
    ));
}

#[test]
fn sow4_lease_without_planes_plans_only_a_blank_frame() {
    let caps = lease_subset(&[], &[OUT0]);
    let p = plan(&frame(OUT0, &[]), &caps, &Buffers).expect("blank frame plans");
    assert!(p.assignments().is_empty());
    let ls = layers(1);
    assert!(matches!(
        plan(&frame(OUT0, &ls), &caps, &Buffers),
        Err(PlanError::NoPlane { .. })
    ));
}
