//! SoW §3 diagram ("constraints, priority, fallback") and §1 ("pre-composition
//! where explicitly supported") on the fake backend and `composition_core::advise`.
//! Host MODEL results only: nothing here reached a kernel or a board.
//!
//! Not repeated: the driver scenes of `advise_scenes.rs` / `advise_vs_plan.rs`
//! (RK3588, HVS5) and fixed/high-priority failure (`sow3_fixed_priority.rs`).
//! This file uses a small two-plane model and shows:
//! - layers over planes: the planner names the first layer without a plane and
//!   the reasons and yields no partial Plan; the advice has one entry per input
//!   layer, each on a plane or composed, never hidden or dropped, with a
//!   blocker saying why;
//! - pre-composition is proposed only when the caller offers a composition
//!   target AND some plane can show it; never for a frame that plans directly.
//!
//! GAPS needing an owner decision (recorded, not decided; src untouched):
//! - `Layer` has no priority field. The only ordering is `z_order`, so "lower
//!   priority layers are reported first" is not expressible; the ignored test
//!   `gap_priority_orders_the_reported_layers` records it.
//! - `Capabilities` has no "pre-composition supported" flag. Support is the
//!   caller's opt-in (`AdviseOptions::compose`) plus a plane that accepts the
//!   target; whether the engine should also carry a capability bit is open.

use composition_core::planner::plan;
use composition_core::{
    advise, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Verdict, Zpos,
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

#[test]
fn layers_over_planes_are_named_with_a_reason_by_the_planner_and_the_engine() {
    let caps = caps(2, &[XR24]);
    let b = buffers(3, XR24);
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    match plan(&frame, &caps, &b) {
        Err(PlanError::NoPlane { layer, reasons }) => {
            assert_eq!(layer, 2);
            assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    // Engine on the fake backend: same refusal, and no partial Plan.
    let mut e = Engine::new(FakeBackend::new(caps));
    for i in 1..=3 {
        e.register_buffer(BufferId(i), info(XR24)).unwrap();
        e.finish_write(BufferId(i)).unwrap();
    }
    match e.validate(&frame) {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert_eq!(layer, 2);
            assert!(reasons.contains(RejectReasons::IN_USE));
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    // Two layers fit: the refusal is about the count, not the content.
    let frame2 = Frame {
        output: OUT,
        layers: &ls[..2],
    };
    assert!(e.validate(&frame2).is_ok());
}

#[test]
fn advice_never_drops_a_layer_and_says_why_each_is_composed() {
    let caps = caps(2, &[XR24]);
    for n in 3..=6u32 {
        let b = buffers(n, XR24);
        let ls = layers(n);
        let frame = Frame {
            output: OUT,
            layers: &ls,
        };
        let a = advise(&frame, &caps, &b, &with_target(), |_, _| Verdict::Accept).unwrap();
        assert_eq!(a.layers().len(), n as usize, "one entry per input layer");
        let mut on_plane = 0;
        let mut composed = 0;
        for (i, l) in a.layers().iter().enumerate() {
            match l.placement {
                Placement::Plane(asg) => {
                    assert_eq!(asg.layer, i);
                    assert_eq!(l.blocker, Blocker::None);
                    on_plane += 1;
                }
                Placement::Compose => {
                    assert_ne!(l.blocker, Blocker::None, "layer {i} composed unexplained");
                    composed += 1;
                }
                Placement::Hidden => panic!("layer {i} silently dropped"),
            }
        }
        assert_eq!(on_plane + composed, n as usize);
        // One of the two planes holds the composition buffer.
        assert_eq!(on_plane, 1);
        assert_eq!(composed, n as usize - 1);
        assert!(a.compose().is_some());
    }
}

#[test]
fn a_layer_no_plane_accepts_is_reported_with_its_reason() {
    // Planes list XR24 only; layer 1 is NV12: a Static FORMAT blocker.
    let caps = caps(4, &[XR24]);
    let mut b = buffers(3, XR24);
    b.0[1].1.format = PixelFormat::NV12;
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    let a = advise(&frame, &caps, &b, &with_target(), |_, _| Verdict::Accept).unwrap();
    let l = a.layers()[1];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Static);
    assert!(l.reasons.contains(RejectReasons::FORMAT), "{:?}", l.reasons);
    assert_eq!(a.layers()[0].blocker, Blocker::None);
    assert_eq!(a.layers()[2].blocker, Blocker::None);
}

#[test]
fn without_a_composition_target_every_layer_is_still_reported() {
    let caps = caps(2, &[XR24]);
    let b = buffers(4, XR24);
    let ls = layers(4);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    let a = advise(&frame, &caps, &b, &AdviseOptions::default(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    assert_eq!(a.layers().len(), 4);
    assert!(a.layers().iter().all(|l| l.placement == Placement::Compose));
    // Pre-composition is not proposed: no target, no composition assignment.
    assert!(a.compose().is_none());
}

#[test]
fn pre_composition_is_not_proposed_for_a_frame_that_plans_directly() {
    let caps = caps(2, &[XR24]);
    let b = buffers(2, XR24);
    let ls = layers(2);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    assert!(plan(&frame, &caps, &b).is_ok());
    let a = advise(&frame, &caps, &b, &with_target(), |_, _| Verdict::Accept).unwrap();
    assert!(a.is_direct());
    assert!(a.compose().is_none());
    assert!(a.compose_run().is_none());
}

#[test]
fn pre_composition_needs_a_plane_that_shows_the_composition_buffer() {
    // The planes list NV12 only: layers over planes, target is XR24.
    let caps = caps(2, &[PixelFormat::NV12]);
    let b = buffers(3, PixelFormat::NV12);
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    match advise(&frame, &caps, &b, &with_target(), |_, _| Verdict::Accept) {
        Err(AdviceError::NoComposePlane { reasons }) => {
            assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
        }
        other => panic!("expected NoComposePlane, got {other:?}"),
    }
    // A target in a format the planes do list is proposed.
    let nv12 = AdviseOptions {
        compose: Some(ComposeTarget {
            format: PixelFormat::NV12,
            ..target()
        }),
        ..AdviseOptions::default()
    };
    let a = advise(&frame, &caps, &b, &nv12, |_, _| Verdict::Accept).unwrap();
    assert!(a.compose().is_some());
}

#[test]
fn pre_composition_is_not_proposed_when_the_backend_refuses_every_candidate() {
    // The caller's check is the backend's last word: if it refuses all, the
    // result is an error, not a composition the backend cannot show.
    let caps = caps(2, &[XR24]);
    let b = buffers(3, XR24);
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    let r = advise(&frame, &caps, &b, &with_target(), |_, _| Verdict::GiveUp);
    assert!(r.is_err(), "{r:?}");
}

#[test]
#[ignore = "gap: Layer has no priority field (only z_order); owner decision needed"]
fn gap_priority_orders_the_reported_layers() {
    // Wanted: with priorities set, the lowest-priority layers are composed or
    // reported first. Not expressible today: `Layer` carries no priority and
    // the composed run is chosen by the search order.
    todo!("needs an owner decision on a priority field in the layer model");
}

#[test]
#[ignore = "gap: no pre-composition capability bit in Capabilities; owner decision needed"]
fn gap_capabilities_do_not_declare_pre_composition_support() {
    // Wanted: "where explicitly supported" read from capabilities. Today it is
    // the caller's opt-in via AdviseOptions::compose.
    todo!("needs an owner decision on a capability flag");
}
