//! Tests of `composition_core::advise` against per-plane transform support.
//!
//! Transforms are modelled in the capability input: `PlaneCaps::transforms`
//! is a mask of `Transform::mask()` bits. The planner (and so `advise`)
//! rejects a non-`Normal` layer transform on a plane whose mask lacks that
//! bit, with `RejectReasons::TRANSFORM`. `Transform::Normal` is never
//! checked against the mask (read from `planner.rs`; pinned below by a plane
//! with an empty mask). Layers are square and equally sized on both sides so
//! that the 90/270 axis swap does not matter. Scenes are hand-built.
//!
//! Cases: (a) a transform no plane supports leaves the layer composed with
//! `Blocker::Static` and `RejectReasons::TRANSFORM`; (b) a transform only
//! one plane supports lands on that plane; (c) `Normal` is unaffected.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const OTHERS: [Transform; 5] = [
    Transform::Rotate90,
    Transform::Rotate180,
    Transform::Rotate270,
    Transform::FlipH,
    Transform::FlipV,
];

struct Lookup;

impl BufferLookup for Lookup {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(64, 64),
            format: XR24,
            modifier: Modifier::LINEAR,
        })
    }
}

fn plane(id: u32, transforms: u8) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        plane_alpha: true,
        blend_modes: 0b111,
        transforms,
        zpos: Zpos::Range { min: 0, max: 3 },
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(XR24)).unwrap();
    p
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        c.planes.push(*p).unwrap();
    }
    c
}

fn layer(index: i32, transform: Transform) -> Layer {
    let mut l = Layer::new(
        BufferId(index as u32),
        Rect::new(0, 0, 64, 64),
        Rect::new(70 * index, 0, 64, 64),
        index,
    );
    l.transform = transform;
    l
}

fn run(c: &Capabilities, layers: &[Layer]) -> Advice {
    let frame = Frame {
        output: OUT,
        layers,
    };
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    advise(&frame, c, &Lookup, &options, |_, _| Verdict::Accept).expect("advice")
}

#[test]
fn unsupported_transform_is_composed_with_static_blocker() {
    // Every plane supports only Normal.
    let c = caps(&[
        plane(1, Transform::Normal.mask()),
        plane(2, Transform::Normal.mask()),
    ]);
    for t in OTHERS {
        let advice = run(&c, &[layer(0, t)]);
        let l = advice.layers()[0];
        assert_eq!(l.placement, Placement::Compose, "{t:?}");
        assert_eq!(l.blocker, Blocker::Static, "{t:?}");
        assert_eq!(l.reasons, RejectReasons::TRANSFORM, "{t:?}");
    }
}

#[test]
fn transform_missing_on_every_plane_even_if_others_are_listed() {
    // The planes support other transforms, but not the one asked for.
    let c = caps(&[
        plane(1, Transform::Normal.mask() | Transform::Rotate90.mask()),
        plane(2, Transform::Normal.mask() | Transform::FlipH.mask()),
    ]);
    let advice = run(
        &c,
        &[layer(0, Transform::Rotate270), layer(1, Transform::Normal)],
    );
    let l = advice.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Static);
    assert_eq!(l.reasons, RejectReasons::TRANSFORM);
    // The unrotated neighbour is placed on a plane.
    assert!(matches!(advice.layers()[1].placement, Placement::Plane(_)));
    assert_eq!(advice.layers()[1].blocker, Blocker::None);
}

#[test]
fn transform_supported_by_one_plane_lands_on_that_plane() {
    for t in OTHERS {
        // The supporting plane is listed last, then first, so the result
        // cannot be an accident of list order.
        for supporting_first in [false, true] {
            let with = plane(7, Transform::Normal.mask() | t.mask());
            let without = plane(8, Transform::Normal.mask());
            let planes = if supporting_first {
                [with, without]
            } else {
                [without, with]
            };
            let c = caps(&planes);
            let advice = run(&c, &[layer(0, t)]);
            let l = advice.layers()[0];
            match l.placement {
                Placement::Plane(a) => {
                    assert_eq!(a.plane, PlaneId(7), "{t:?} first={supporting_first}");
                    assert_eq!(c.planes[a.plane_index].id, PlaneId(7));
                }
                other => panic!("{t:?}: expected a plane, got {other:?}"),
            }
            assert_eq!(l.blocker, Blocker::None, "{t:?}");
            assert_eq!(l.reasons, RejectReasons::NONE, "{t:?}");
        }
    }
}

#[test]
fn identity_transform_needs_no_mask_bit() {
    // A plane with an empty transform mask still takes a Normal layer: the
    // planner does not test Normal against the mask.
    let c = caps(&[plane(1, 0)]);
    let advice = run(&c, &[layer(0, Transform::Normal)]);
    let l = advice.layers()[0];
    assert!(matches!(l.placement, Placement::Plane(_)));
    assert_eq!(l.blocker, Blocker::None);
    assert_eq!(l.reasons, RejectReasons::NONE);
    // ... and a rotated layer on the same plane is blocked.
    let advice = run(&c, &[layer(0, Transform::Rotate90)]);
    assert_eq!(advice.layers()[0].blocker, Blocker::Static);
    assert_eq!(advice.layers()[0].reasons, RejectReasons::TRANSFORM);
}
