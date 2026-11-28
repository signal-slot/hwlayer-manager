//! SoW §6 item 7 at the planner level: protected or priority layers are
//! kept on hardware planes, or the frame is rejected; never silently weakened.
//!
//! Behaviour as found (read from `planner.rs`, checked here, nothing
//! measured on a board):
//!
//! - `Layer` has no priority or protected flag. A "priority layer" is modelled
//!   here the only way the core can express one: a layer that few planes
//!   can take (NV12, which only some planes accept) and/or a layer high in
//!   the z-order. The core has no composited, dropped or lower-priority
//!   fallback to demote to: a frame maps completely onto planes or is
//!   rejected with `PlanError::NoPlane { layer, reasons }`.
//! - Backtracking lets a scarce plane go to the layer that needs it, whatever
//!   the order the layers are tried in.
//! - Plans do not depend on the order of layers in the frame when z orders
//!   are distinct. Equal z orders stack in frame order, so permuting such
//!   layers is a real change of stacking, not an input-order artefact.
//! - A layer wholly off the output gets no assignment and no error. That is
//!   documented clipping (`planner.rs` module docs), and it is the one case
//!   where a layer has no plane in an accepted plan.
//!
//! Only the public API is used.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind,
    Rect, RejectReasons, Size, Transform, Zpos,
};

const W: u32 = 640;
const H: u32 = 480;
const OUT: OutputId = OutputId(0);

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

/// Buffers `1..=n`; those listed in `nv12` are NV12, the rest XRGB8888.
fn buffers(n: u32, nv12: &[u32]) -> Buffers {
    Buffers(
        (1..=n)
            .map(|id| {
                let format = if nv12.contains(&id) {
                    PixelFormat::NV12
                } else {
                    PixelFormat::XRGB8888
                };
                (
                    BufferId(id),
                    BufferInfo {
                        size: Size::new(W, H),
                        format,
                        modifier: Modifier::LINEAR,
                    },
                )
            })
            .collect(),
    )
}

/// `with_nv12` planes accept NV12 and XRGB8888; `plain` planes only XRGB8888.
/// All have a free stacking position range and no scaling.
fn caps(with_nv12: u32, plain: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..with_nv12 + plain {
        let mut p = PlaneCaps {
            id: PlaneId(10 + i),
            kind: PlaneKind::Overlay,
            outputs: 1,
            scaling: None,
            plane_alpha: false,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 7 },
            full_output_only: false,
            ..PlaneCaps::default()
        };
        p.formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        if i < with_nv12 {
            p.formats
                .push(FormatModifier::linear(PixelFormat::NV12))
                .unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

fn layer(buffer: u32, z: i32) -> Layer {
    let r = Rect::new(0, 0, W, H);
    Layer::new(BufferId(buffer), r, r, z)
}

fn run(layers: &[Layer], caps: &Capabilities, bufs: &Buffers) -> Result<Plan, PlanError> {
    plan(
        &Frame {
            output: OUT,
            layers,
        },
        caps,
        bufs,
    )
}

/// Assignment of `buffer` in `p`.
fn find<'a>(p: &'a Plan, layers: &[Layer], buffer: u32) -> &'a composition_core::Assignment {
    p.assignments()
        .iter()
        .find(|a| layers[a.layer].buffer == BufferId(buffer))
        .unwrap_or_else(|| panic!("buffer {buffer} has no plane in {p:?}"))
}

fn plane_of(p: &Plan, layers: &[Layer], buffer: u32) -> PlaneId {
    find(p, layers, buffer).plane
}

fn is_nv12_plane(caps: &Capabilities, plane: PlaneId) -> bool {
    caps.planes
        .iter()
        .find(|p| p.id == plane)
        .unwrap()
        .formats
        .iter()
        .any(|f| f.format == PixelFormat::NV12)
}

/// Every layer has its own plane and the planes stack in z order.
fn assert_complete(p: &Plan, layers: &[Layer]) {
    assert_eq!(p.assignments().len(), layers.len(), "{p:?}");
    let mut seen = Vec::new();
    for a in p.assignments() {
        assert!(!seen.contains(&a.plane), "plane shared: {p:?}");
        seen.push(a.plane);
    }
    for w in p.assignments().windows(2) {
        assert!(w[0].zpos < w[1].zpos, "stacking not increasing: {p:?}");
    }
}

#[test]
fn every_layer_gets_a_plane_when_planes_suffice() {
    let c = caps(1, 2);
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let p = run(&layers, &c, &buffers(3, &[])).unwrap();
    assert_complete(&p, &layers);
}

#[test]
fn short_of_planes_the_frame_is_rejected_not_thinned() {
    // Three layers, two planes: no plan at all, in particular no plan that
    // carries two layers and leaves the third out.
    let c = caps(1, 1);
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let err = run(&layers, &c, &buffers(3, &[])).unwrap_err();
    match err {
        PlanError::NoPlane { layer, reasons } => {
            assert!(layer < layers.len());
            assert!(!reasons.is_empty(), "reject without a reason");
            assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

#[test]
fn priority_layer_takes_the_plane_only_it_can_use() {
    // The video layer (NV12) is above a UI layer; one plane takes NV12. The
    // search may try the UI layer on the NV12 plane first and must hand it back.
    let c = caps(1, 1);
    let layers = [layer(1, 0), layer(2, 1)];
    let p = run(&layers, &c, &buffers(2, &[2])).unwrap();
    assert_complete(&p, &layers);
    assert!(is_nv12_plane(&c, plane_of(&p, &layers, 2)));
    assert!(!is_nv12_plane(&c, plane_of(&p, &layers, 1)));
}

#[test]
fn priority_layer_at_the_bottom_also_keeps_its_plane() {
    let c = caps(1, 1);
    let layers = [layer(1, 0), layer(2, 1)];
    let p = run(&layers, &c, &buffers(2, &[1])).unwrap();
    assert_complete(&p, &layers);
    assert!(is_nv12_plane(&c, plane_of(&p, &layers, 1)));
}

#[test]
fn priority_layer_is_not_demoted_to_a_plane_that_cannot_take_it() {
    // Only plain planes: the NV12 layer is rejected, naming FORMAT, rather
    // than being put on a plane that would show it wrongly or left out.
    let c = caps(0, 3);
    let layers = [layer(1, 0), layer(2, 1)];
    let err = run(&layers, &c, &buffers(2, &[2])).unwrap_err();
    match err {
        PlanError::NoPlane { layer, reasons } => {
            assert_eq!(layer, 1);
            assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

#[test]
fn priority_layers_compete_for_fewer_planes_than_they_need() {
    // Three NV12 layers, two NV12-capable planes and two plain ones.
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let bufs = buffers(3, &[1, 2, 3]);
    let err = run(&layers, &caps(2, 2), &bufs).unwrap_err();
    match err {
        PlanError::NoPlane { reasons, .. } => {
            assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    // One more NV12 plane and all three are kept, each on an NV12 plane.
    let c = caps(3, 0);
    let p = run(&layers, &c, &bufs).unwrap();
    assert_complete(&p, &layers);
    for b in 1..=3 {
        assert!(is_nv12_plane(&c, plane_of(&p, &layers, b)));
    }
}

#[test]
fn two_priority_layers_with_two_scarce_planes_among_plain_layers() {
    // Layers 2 and 4 are NV12, two NV12 planes among four: each priority
    // layer lands on one, distinct, and the plain layers take the rest.
    let c = caps(2, 2);
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2), layer(4, 3)];
    let p = run(&layers, &c, &buffers(4, &[2, 4])).unwrap();
    assert_complete(&p, &layers);
    assert!(is_nv12_plane(&c, plane_of(&p, &layers, 2)));
    assert!(is_nv12_plane(&c, plane_of(&p, &layers, 4)));
    assert_ne!(plane_of(&p, &layers, 2), plane_of(&p, &layers, 4));
}

/// All permutations of `0..n`.
fn permutations(n: usize) -> Vec<Vec<usize>> {
    fn go(cur: &mut Vec<usize>, used: &mut [bool], out: &mut Vec<Vec<usize>>) {
        if cur.len() == used.len() {
            out.push(cur.clone());
            return;
        }
        for i in 0..used.len() {
            if !used[i] {
                used[i] = true;
                cur.push(i);
                go(cur, used, out);
                cur.pop();
                used[i] = false;
            }
        }
    }
    let mut out = Vec::new();
    go(&mut Vec::new(), &mut vec![false; n], &mut out);
    out
}

#[test]
fn plan_does_not_depend_on_frame_order_when_z_is_distinct() {
    let c = caps(2, 2);
    let bufs = buffers(4, &[2, 4]);
    let base = [layer(1, 0), layer(2, 1), layer(3, 2), layer(4, 3)];
    let reference = run(&base, &c, &bufs).unwrap();
    let summary = |p: &Plan, l: &[Layer]| -> Vec<(u32, PlaneId, i32)> {
        p.assignments()
            .iter()
            .map(|a| (l[a.layer].buffer.0, a.plane, a.zpos))
            .collect()
    };
    let expected = summary(&reference, &base);
    for perm in permutations(base.len()) {
        let layers: Vec<Layer> = perm.iter().map(|&i| base[i]).collect();
        let p = run(&layers, &c, &bufs).unwrap();
        assert_eq!(summary(&p, &layers), expected, "order {perm:?}");
    }
}

#[test]
fn rejection_does_not_depend_on_frame_order() {
    // Three NV12 layers on two NV12 planes is rejected in every order, with
    // the same reasons.
    let c = caps(2, 2);
    let bufs = buffers(3, &[1, 2, 3]);
    let base = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let mut seen = Vec::new();
    for perm in permutations(base.len()) {
        let layers: Vec<Layer> = perm.iter().map(|&i| base[i]).collect();
        match run(&layers, &c, &bufs) {
            Err(PlanError::NoPlane { reasons, .. }) => seen.push(reasons),
            other => panic!("order {perm:?}: {other:?}"),
        }
    }
    assert!(seen.windows(2).all(|w| w[0] == w[1]), "{seen:?}");
}

#[test]
fn equal_z_orders_stack_in_frame_order() {
    // Recorded as found: with equal z the later layer is on top, so swapping
    // two such layers swaps their stacking.
    let c = caps(0, 2);
    let bufs = buffers(2, &[]);
    let ab = [layer(1, 5), layer(2, 5)];
    let ba = [layer(2, 5), layer(1, 5)];
    let pab = run(&ab, &c, &bufs).unwrap();
    let pba = run(&ba, &c, &bufs).unwrap();
    assert!(find(&pab, &ab, 2).zpos > find(&pab, &ab, 1).zpos);
    assert!(find(&pba, &ba, 1).zpos > find(&pba, &ba, 2).zpos);
}

#[test]
fn off_output_layer_gets_no_plane_by_documented_clipping() {
    // Recorded as found: the only layer an accepted plan leaves without a
    // plane is one entirely outside the output.
    let c = caps(0, 1);
    let off = Layer::new(
        BufferId(2),
        Rect::new(0, 0, W, H),
        Rect::new(W as i32 + 10, 0, W, H),
        1,
    );
    let layers = [layer(1, 0), off];
    let p = run(&layers, &c, &buffers(2, &[])).unwrap();
    assert_eq!(p.assignments().len(), 1);
    assert_eq!(layers[p.assignments()[0].layer].buffer, BufferId(1));
}
