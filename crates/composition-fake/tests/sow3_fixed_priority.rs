//! SoW §3 diagram ("constraints, priority, fallback") and §1: a layer marked
//! fixed or high priority is either kept on its plane or fails clearly, and is
//! never silently dropped. Host MODEL results only (fake backend, core planner
//! and advice): nothing here reached a kernel or a board, and none of it is
//! milestone evidence.
//!
//! SoW text tested: §3 diagram "constraints, priority, fallback"; §1
//! "pre-composition where explicitly supported".
//!
//! Evidence (read from source):
//! - crates/composition-core/src/types.rs:215-231: `Layer` has buffer, source,
//!   destination, z_order, alpha, blend, transform. No priority or fixed flag.
//! - crates/composition-core/src/planner.rs:163-168 `PlanError::NoPlane`
//!   carries the frame index of the layer and `RejectReasons`; :452-461 the
//!   "more layers than planes" refusal names `search.order[attachable]` with
//!   `IN_USE`; no partial Plan is returned (`Result<Plan, _>`).
//! - crates/composition-core/src/advise.rs: one `LayerAdvice` per input layer
//!   (placement Plane / Compose / Hidden, plus a `Blocker`); see also
//!   sow3_fallback.rs.
//!
//! Pinned here: when layers outnumber planes, the result is a NoPlane error
//! naming a layer with a reason, or advice naming the layers to compose; never
//! a silent drop; the choice is deterministic and follows z-order, not input
//! position.
//!
//! GAPS needing an owner decision (recorded, not decided; src untouched):
//! - no layer priority or "fixed" flag exists, so a caller cannot say "this
//!   layer must stay on a plane"; the planner names the topmost excess layer
//!   by z-order. See the two ignored tests.

use composition_core::planner::plan;
use composition_core::{
    advise, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size,
    Verdict, Zpos,
};
use composition_fake::FakeBackend;

const XR24: PixelFormat = PixelFormat::XRGB8888;
const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(640, 480);
const FULL: Rect = Rect::new(0, 0, 640, 480);

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: SCREEN,
        format,
        modifier: Modifier::LINEAR,
    }
}

fn caps(planes: u32, formats: &[PixelFormat]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        let mut p = PlaneCaps {
            id: PlaneId(10 + i),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Range { min: 0, max: 7 },
            blend_modes: BlendMode::Opaque.mask(),
            ..PlaneCaps::default()
        };
        for f in formats {
            p.formats.push(FormatModifier::linear(*f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

fn buffers(n: u32, format: PixelFormat) -> Buffers {
    Buffers((1..=n).map(|i| (BufferId(i), info(format))).collect())
}

fn layers(n: u32) -> Vec<Layer> {
    (0..n)
        .map(|i| Layer::new(BufferId(1 + i), FULL, FULL, i as i32))
        .collect()
}

fn target() -> ComposeTarget {
    ComposeTarget {
        format: XR24,
        modifier: Modifier::LINEAR,
        blend: BlendMode::Opaque,
    }
}

fn with_target() -> AdviseOptions {
    AdviseOptions {
        compose: Some(target()),
        ..AdviseOptions::default()
    }
}

fn frame_of(ls: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers: ls,
    }
}

#[test]
fn excess_layers_fail_with_a_named_layer_and_reason_and_no_plan() {
    let caps = caps(2, &[XR24]);
    let b = buffers(4, XR24);
    let ls = layers(4);
    let r = plan(&frame_of(&ls), &caps, &b);
    match r {
        Err(PlanError::NoPlane { layer, reasons }) => {
            assert!(layer < ls.len());
            assert!(!reasons.is_empty());
            assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

#[test]
fn the_named_layer_follows_z_order_not_input_position() {
    let caps = caps(2, &[XR24]);
    let b = buffers(3, XR24);
    // Same three layers, listed in reverse z-order: the top layer is index 0.
    let mut ls = layers(3);
    ls.reverse();
    let named = match plan(&frame_of(&ls), &caps, &b) {
        Err(PlanError::NoPlane { layer, .. }) => layer,
        other => panic!("expected NoPlane, got {other:?}"),
    };
    let straight = layers(3);
    let named_straight = match plan(&frame_of(&straight), &caps, &b) {
        Err(PlanError::NoPlane { layer, .. }) => layer,
        other => panic!("expected NoPlane, got {other:?}"),
    };
    // Both name the same layer (the same buffer), whatever its frame index.
    assert_eq!(ls[named].buffer, straight[named_straight].buffer);
    assert_eq!(ls[named].z_order, straight[named_straight].z_order);
}

#[test]
fn the_refusal_is_deterministic() {
    let caps = caps(2, &[XR24]);
    let b = buffers(5, XR24);
    let ls = layers(5);
    let first = plan(&frame_of(&ls), &caps, &b).unwrap_err();
    for _ in 0..10 {
        assert_eq!(plan(&frame_of(&ls), &caps, &b).unwrap_err(), first);
    }
}

#[test]
fn lower_layers_keep_a_deterministic_assignment_when_they_fit() {
    let caps = caps(3, &[XR24]);
    let b = buffers(3, XR24);
    let ls = layers(3);
    let p1 = plan(&frame_of(&ls), &caps, &b).unwrap();
    let p2 = plan(&frame_of(&ls), &caps, &b).unwrap();
    assert_eq!(p1.assignments(), p2.assignments());
    assert_eq!(p1.assignments().len(), 3);
    // Stacking is preserved: a higher z_order never gets a lower zpos.
    let mut by_layer = p1.assignments().to_vec();
    by_layer.sort_by_key(|a| a.layer);
    for w in by_layer.windows(2) {
        assert!(w[0].zpos < w[1].zpos, "{w:?}");
    }
    // Each layer sits on its own plane.
    let mut planes: Vec<_> = by_layer.iter().map(|a| a.plane).collect();
    planes.sort_by_key(|p| p.0);
    planes.dedup();
    assert_eq!(planes.len(), 3);
}

#[test]
fn the_engine_refuses_excess_layers_with_the_same_error() {
    let c = caps(2, &[XR24]);
    let mut e = Engine::new(FakeBackend::new(c));
    for i in 1..=3 {
        e.register_buffer(BufferId(i), info(XR24)).unwrap();
        e.finish_write(BufferId(i)).unwrap();
    }
    let ls = layers(3);
    let expected = plan(&frame_of(&ls), &c, &buffers(3, XR24)).unwrap_err();
    match e.validate(&frame_of(&ls)) {
        Err(Error::Plan(err)) => assert_eq!(err, expected),
        other => panic!("expected a plan error, got {other:?}"),
    }
}

#[test]
fn advice_names_every_layer_to_compose_and_drops_none() {
    let caps = caps(2, &[XR24]);
    for n in 3..=6u32 {
        let b = buffers(n, XR24);
        let ls = layers(n);
        let a = advise(&frame_of(&ls), &caps, &b, &with_target(), |_, _| {
            Verdict::Accept
        })
        .unwrap();
        assert_eq!(a.layers().len(), n as usize);
        for (i, l) in a.layers().iter().enumerate() {
            match l.placement {
                Placement::Plane(asg) => assert_eq!(asg.layer, i),
                Placement::Compose => assert_ne!(l.blocker, Blocker::None),
                Placement::Hidden => panic!("layer {i} silently dropped"),
            }
        }
        // Deterministic: the same input gives the same advice.
        let again = advise(&frame_of(&ls), &caps, &b, &with_target(), |_, _| {
            Verdict::Accept
        })
        .unwrap();
        assert_eq!(a.layers(), again.layers());
    }
}

#[test]
#[ignore = "gap: no layer priority; owner decision"]
fn gap_a_fixed_layer_is_kept_on_its_plane_or_the_frame_fails() {
    // Wanted: a layer marked fixed stays on a plane; if it cannot, the error
    // names it. Today `Layer` has no such flag.
    todo!("needs an owner decision on a fixed/priority field in the layer model");
}

#[test]
#[ignore = "gap: no layer priority; owner decision"]
fn gap_high_priority_layers_are_composed_last() {
    // Wanted: when composing, lower-priority layers go first. Today only
    // z_order exists.
    todo!("needs an owner decision on the priority semantics");
}
