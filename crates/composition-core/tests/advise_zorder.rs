#![forbid(unsafe_code)]
//! Stacking-order tests of `composition_core::advise`.
//!
//! The core model does have an explicit z-order: `Layer::z_order`, larger is
//! closer to the viewer, equal values stack in frame order with the later
//! layer on top (read from `types.rs`; `advise.rs` states the same for
//! `Advice::compose_run`). The advice has no field that states "layer A is
//! above layer B"; the ordering is only visible through the `zpos` of each
//! `Placement::Plane` assignment, through `Advice::compose()` (the
//! composition target, which stands in for the run at the position of its
//! lowest layer) and through `Advice::compose_run()` (positions in stacking
//! order). These tests check the guarantee through those three.
//!
//! Gap: the model orders the layers of one frame only (a frame has one
//! output), and `Advice` carries no stacking field of its own. Scenes are
//! hand-typed shapes (two planes of which one cannot scale, three planes),
//! not recorded capability tables.
//!
//! Status: host tests only; nothing here is measured on hardware.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlaneCaps, PlaneId, PlaneKind, Rect, ScaleLimits, Size, Transform, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const ALL_BLENDS: u8 = 0b111;

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(400, 400),
            format: XR24,
            modifier: Modifier::LINEAR,
        })
    }
}

/// `(plane id, can scale)` per plane, first is the primary.
fn caps(planes: &[(u32, bool)]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let top = planes.len() as i32 - 1;
    for (i, &(id, scales)) in planes.iter().enumerate() {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            scaling: scales.then_some(ScaleLimits {
                max_upscale: 8 << 16,
                max_downscale: 4 << 16,
            }),
            plane_alpha: true,
            blend_modes: ALL_BLENDS,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: top },
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

/// Two planes, only the first scales (the AM62P shape).
fn two_planes() -> Capabilities {
    caps(&[(31, true), (41, false)])
}

/// Three planes, none scales.
fn three_planes() -> Capabilities {
    caps(&[(34, false), (42, false), (49, false)])
}

/// Layer `id`: odd ids are scaled up, so planes that cannot scale never take
/// them and the choice of run depends on where the scene stacks them.
fn layer(id: u32, z: i32) -> Layer {
    let side = if id % 2 == 1 { 200 } else { 100 };
    Layer::new(
        BufferId(id),
        Rect::new(0, 0, 100, 100),
        Rect::new(10 * id as i32, 10 * id as i32, side, side),
        z,
    )
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

fn run_advice(caps: &Capabilities, layers: &[Layer]) -> Advice {
    let frame = Frame {
        output: OUT,
        layers,
    };
    advise(&frame, caps, &Buffers, &options(), |_, _| Verdict::Accept).expect("advice")
}

/// Frame indices of the non-hidden layers, bottom first, equal z in frame
/// order.
fn stacking(layers: &[Layer], advice: &Advice) -> Vec<usize> {
    let mut order: Vec<usize> = (0..layers.len())
        .filter(|&i| advice.layers()[i].placement != Placement::Hidden)
        .collect();
    order.sort_by_key(|&i| (layers[i].z_order, i));
    order
}

fn all_permutations(n: usize) -> Vec<Vec<usize>> {
    fn go(prefix: &mut Vec<usize>, rest: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if rest.is_empty() {
            out.push(prefix.clone());
            return;
        }
        for k in 0..rest.len() {
            let v = rest.remove(k);
            prefix.push(v);
            go(prefix, rest, out);
            prefix.pop();
            rest.insert(k, v);
        }
    }
    let mut out = Vec::new();
    go(&mut Vec::new(), &mut (0..n).collect(), &mut out);
    out
}

/// The ordering guarantee: promoted layers keep the scene's relative order
/// (strictly increasing `zpos`), layers below the composed run get a lower
/// `zpos` than the target and layers above it a higher one, composed layers
/// are exactly the run, and no promoted layer lies inside the run.
fn check_order(layers: &[Layer], advice: &Advice, what: &str) {
    let order = stacking(layers, advice);
    let run = advice.compose_run();
    let mut last: Option<i32> = None;
    for (position, &index) in order.iter().enumerate() {
        match advice.layers()[index].placement {
            Placement::Plane(a) => {
                if let Some(prev) = last {
                    assert!(a.zpos > prev, "{what}: zpos not increasing at {position}");
                }
                last = Some(a.zpos);
                if let Some((low, high)) = run {
                    assert!(
                        position < low || position > high,
                        "{what}: promoted layer {index} inside composed run {run:?}"
                    );
                    let target = advice.compose().expect("run without target");
                    if position < low {
                        assert!(a.zpos < target.zpos, "{what}: {index} not below target");
                    } else {
                        assert!(a.zpos > target.zpos, "{what}: {index} not above target");
                    }
                }
            }
            Placement::Compose => {
                let (low, high) = run.expect("composed layer without a run");
                assert!(
                    (low..=high).contains(&position),
                    "{what}: composed layer {index} outside run {run:?}"
                );
            }
            Placement::Hidden => unreachable!(),
        }
    }
    if let Some((low, high)) = run {
        let composed = order
            .iter()
            .filter(|&&i| advice.layers()[i].placement == Placement::Compose)
            .count();
        assert_eq!(composed, high - low + 1, "{what}: run not contiguous");
    }
}

fn scene_with_z(z: &[i32]) -> Vec<Layer> {
    z.iter()
        .enumerate()
        .map(|(i, &z)| layer(i as u32, z))
        .collect()
}

#[test]
fn every_stacking_of_four_layers_keeps_order_on_two_planes() {
    let caps = two_planes();
    let mut composed_somewhere = false;
    for perm in all_permutations(4) {
        let z: Vec<i32> = perm.iter().map(|&p| p as i32).collect();
        let layers = scene_with_z(&z);
        let advice = run_advice(&caps, &layers);
        composed_somewhere |= advice.compose().is_some();
        check_order(&layers, &advice, &format!("z={z:?}"));
    }
    assert!(composed_somewhere, "scenes must exercise composition");
}

#[test]
fn every_stacking_of_five_layers_keeps_order_on_three_planes() {
    let caps = three_planes();
    let mut composed_somewhere = false;
    let mut promoted_somewhere = false;
    for perm in all_permutations(5) {
        let z: Vec<i32> = perm.iter().map(|&p| p as i32).collect();
        let layers = scene_with_z(&z);
        let advice = run_advice(&caps, &layers);
        composed_somewhere |= advice.compose().is_some();
        promoted_somewhere |= advice.promoted() > 0;
        check_order(&layers, &advice, &format!("z={z:?}"));
    }
    assert!(composed_somewhere && promoted_somewhere);
}

#[test]
fn z_values_not_indices_decide_the_stacking() {
    // The same ordering expressed with negative, sparse and extreme values.
    let caps = two_planes();
    let reference = [1, 3, 0, 2];
    let variants: [[i32; 4]; 3] = [
        [-5, 100, -900, 7],
        [i32::MIN + 1, i32::MAX, i32::MIN, 0],
        [10, 30, 0, 20],
    ];
    let base = run_advice(&caps, &scene_with_z(&reference));
    for z in variants {
        let layers = scene_with_z(&z);
        let advice = run_advice(&caps, &layers);
        assert_eq!(advice, base, "z={z:?} differs from order {reference:?}");
        check_order(&layers, &advice, &format!("z={z:?}"));
    }
}

#[test]
fn reordering_the_frame_gives_the_matching_reordered_advice() {
    for (name, caps) in [("two", two_planes()), ("three", three_planes())] {
        // Distinct z per layer; the frame order is permuted, z is not.
        let base_layers = scene_with_z(&[2, 0, 3, 1]);
        let base = run_advice(&caps, &base_layers);
        for perm in all_permutations(4) {
            let layers: Vec<Layer> = perm.iter().map(|&p| base_layers[p]).collect();
            let advice = run_advice(&caps, &layers);
            check_order(&layers, &advice, &format!("{name} perm={perm:?}"));
            assert_eq!(advice.compose_run(), base.compose_run(), "{name} {perm:?}");
            assert_eq!(advice.compose(), base.compose(), "{name} {perm:?}");
            for (new_index, &old_index) in perm.iter().enumerate() {
                let (a, b) = (advice.layers()[new_index], base.layers()[old_index]);
                match (a.placement, b.placement) {
                    (Placement::Plane(x), Placement::Plane(y)) => {
                        assert_eq!(
                            (x.plane, x.zpos, x.source, x.destination),
                            (y.plane, y.zpos, y.source, y.destination),
                            "{name} {perm:?} old layer {old_index}"
                        );
                        assert_eq!(x.layer, new_index);
                    }
                    (x, y) => assert_eq!(x, y, "{name} {perm:?} old layer {old_index}"),
                }
                assert_eq!((a.blocker, a.reasons), (b.blocker, b.reasons));
            }
        }
    }
}

#[test]
fn equal_z_stacks_in_frame_order_later_on_top() {
    let caps = two_planes();
    for perm in all_permutations(4) {
        let layers: Vec<Layer> = perm.iter().map(|&p| layer(p as u32, 0)).collect();
        let advice = run_advice(&caps, &layers);
        check_order(&layers, &advice, &format!("equal z perm={perm:?}"));
        // Same as the frame with z spelled out as the frame position.
        let spelled: Vec<Layer> = perm
            .iter()
            .enumerate()
            .map(|(pos, &p)| layer(p as u32, pos as i32))
            .collect();
        assert_eq!(advice, run_advice(&caps, &spelled), "perm={perm:?}");
    }
}

#[test]
fn hidden_layers_take_no_part_in_the_order() {
    let caps = two_planes();
    let mut layers = scene_with_z(&[0, 1, 2, 3]);
    // Entirely off the 1920x1080 output, in the middle of the stack.
    layers[1].destination = Rect::new(5000, 5000, 100, 100);
    let advice = run_advice(&caps, &layers);
    assert_eq!(advice.layers()[1].placement, Placement::Hidden);
    check_order(&layers, &advice, "hidden middle");
    // Positions of compose_run count only layers on the output (3 here).
    if let Some((_, high)) = advice.compose_run() {
        assert!(high < 3);
    }
}

#[test]
fn moving_a_blocking_layer_through_the_stack_moves_the_run_with_it() {
    // Layers 1 and 3 are scaled and only the first plane can take one of
    // them. Slide layer 1 through every stack position.
    let caps = two_planes();
    for at in 0..4usize {
        let mut z = [0i32; 4];
        let mut next = 0;
        for id in [0usize, 2, 3] {
            if next == at {
                next += 1;
            }
            z[id] = next as i32;
            next += 1;
        }
        z[1] = at as i32;
        let layers = scene_with_z(&z);
        let advice = run_advice(&caps, &layers);
        check_order(&layers, &advice, &format!("layer 1 at {at}"));
        // Nothing may be composed that the scene stacks outside the run:
        // layer 1 is on a plane or inside the run, never above the target.
        if let Placement::Plane(a) = advice.layers()[1].placement {
            if let Some(target) = advice.compose() {
                assert_ne!(a.zpos, target.zpos);
            }
        }
    }
}
