//! Tests of `composition_core::advise` against per-plane buffer modifiers
//! (tiling, compression). Hand-built scenes, public API only.
//!
//! Observed behaviour pinned here (read from `planner.rs`, checked by these
//! tests): a plane accepts a buffer only if the plane lists the exact
//! (format, modifier) pair; a missing pair is reported as
//! `RejectReasons::FORMAT`. There is no separate "modifier" reason bit, so
//! the "modifier reason" of a layer whose format is listed but whose
//! modifier is not is `FORMAT`. This is today's behaviour, not a documented
//! guarantee.
//!
//! Planes are identical except for the modifiers they list.

use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size,
    Transform, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const SCREEN: Size = Size::new(640, 480);
/// Vendor modifiers; the values are arbitrary and only need to differ.
const TILED_A: Modifier = Modifier(0x0100_0000_0000_0001);
const TILED_B: Modifier = Modifier(0x0200_0000_0000_0002);

struct Lookup(Vec<BufferInfo>);

impl BufferLookup for Lookup {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.get(buffer.0 as usize).copied()
    }
}

/// An overlay listing XRGB8888 with each of `modifiers`.
fn plane(id: u32, modifiers: &[Modifier]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        plane_alpha: true,
        blend_modes: 0b111,
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: 3 },
        ..PlaneCaps::default()
    };
    for m in modifiers {
        p.formats
            .push(FormatModifier {
                format: XR24,
                modifier: *m,
            })
            .unwrap();
    }
    p
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        c.planes.push(*p).unwrap();
    }
    c
}

/// One small opaque XRGB8888 layer per modifier, side by side.
fn scene(modifiers: &[Modifier]) -> (Vec<Layer>, Lookup) {
    let mut layers = Vec::new();
    let mut buffers = Vec::new();
    for (i, m) in modifiers.iter().enumerate() {
        buffers.push(BufferInfo {
            size: Size::new(64, 64),
            format: XR24,
            modifier: *m,
        });
        layers.push(Layer::new(
            BufferId(i as u32),
            Rect::new(0, 0, 64, 64),
            Rect::new(70 * i as i32, 0, 64, 64),
            i as i32,
        ));
    }
    (layers, Lookup(buffers))
}

fn run(c: &Capabilities, modifiers: &[Modifier]) -> Advice {
    let (layers, lookup) = scene(modifiers);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    advise(&frame, c, &lookup, &options, |_, _| Verdict::Accept).expect("advice")
}

fn plane_of(a: &Advice, layer: usize) -> Option<PlaneId> {
    match a.layers()[layer].placement {
        Placement::Plane(asg) => Some(asg.plane),
        _ => None,
    }
}

#[test]
fn modifier_no_plane_accepts_is_composed_with_static_blocker() {
    let c = caps(&[plane(1, &[Modifier::LINEAR]), plane(2, &[Modifier::LINEAR])]);
    for m in [TILED_A, TILED_B] {
        let a = run(&c, &[m]);
        let l = a.layers()[0];
        assert_eq!(l.placement, Placement::Compose, "{m:?}");
        assert_eq!(l.blocker, Blocker::Static, "{m:?}");
        assert!(l.reasons.contains(RejectReasons::FORMAT), "{m:?}");
        assert_eq!(a.promoted(), 0);
    }
}

#[test]
fn modifier_only_an_overlay_accepts_lands_there() {
    let c = caps(&[
        plane(1, &[Modifier::LINEAR]),
        plane(2, &[Modifier::LINEAR, TILED_A]),
    ]);
    let a = run(&c, &[TILED_A]);
    let l = a.layers()[0];
    assert_eq!(plane_of(&a, 0), Some(PlaneId(2)));
    assert_eq!(l.blocker, Blocker::None);
    assert!(l.reasons.is_empty());
}

#[test]
fn a_different_vendor_modifier_is_not_accepted() {
    let c = caps(&[plane(1, &[Modifier::LINEAR, TILED_A])]);
    let a = run(&c, &[TILED_B]);
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[0].blocker, Blocker::Static);
}

#[test]
fn linear_buffers_are_unaffected_by_tiled_capable_planes() {
    let c = caps(&[plane(1, &[Modifier::LINEAR, TILED_A])]);
    let a = run(&c, &[Modifier::LINEAR]);
    assert_eq!(plane_of(&a, 0), Some(PlaneId(1)));
    assert_eq!(a.layers()[0].blocker, Blocker::None);
}

#[test]
fn plane_listing_only_tiled_cannot_take_the_linear_compose_target() {
    // Pins today's behaviour: the LINEAR composition target needs a plane
    // too, so with a TILED-only plane the whole advice is an error.
    let c = caps(&[plane(1, &[TILED_A])]);
    let (layers, lookup) = scene(&[Modifier::LINEAR]);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let r = advise(&frame, &c, &lookup, &options, |_, _| Verdict::Accept);
    assert!(
        matches!(r, Err(AdviceError::NoComposePlane { reasons }) if reasons.contains(RejectReasons::FORMAT)),
        "{r:?}"
    );
}

#[test]
fn mixed_modifiers_one_advice_per_layer_and_no_plane_twice() {
    let c = caps(&[
        plane(1, &[Modifier::LINEAR]),
        plane(2, &[Modifier::LINEAR, TILED_A]),
        plane(3, &[TILED_A]),
    ]);
    let mods = [
        Modifier::LINEAR,
        TILED_A,
        TILED_B,
        Modifier::LINEAR,
        TILED_A,
    ];
    let a = run(&c, &mods);
    assert_eq!(a.layers().len(), mods.len());
    let mut used = Vec::new();
    for (i, l) in a.layers().iter().enumerate() {
        match l.placement {
            Placement::Plane(asg) => {
                assert_eq!(asg.layer, i);
                let p = c.planes[asg.plane_index];
                assert!(
                    p.formats
                        .iter()
                        .any(|f| f.format == XR24 && f.modifier == mods[i]),
                    "layer {i} on plane {:?} that does not list its modifier",
                    asg.plane
                );
                assert!(!used.contains(&asg.plane), "plane {:?} twice", asg.plane);
                used.push(asg.plane);
                assert_eq!(l.blocker, Blocker::None);
            }
            Placement::Compose => assert_ne!(l.blocker, Blocker::None, "layer {i}"),
            Placement::Hidden => panic!("layer {i} hidden"),
        }
    }
    // The TILED_B layer has no plane at all.
    assert_eq!(a.layers()[2].placement, Placement::Compose);
    assert_eq!(a.layers()[2].blocker, Blocker::Static);
    // The composition target does not share a plane with a layer.
    if let Some(t) = a.compose() {
        assert!(!used.contains(&t.plane), "target shares a plane");
    }
}
