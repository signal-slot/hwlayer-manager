//! Three invariants of `composition_core::advise` on a few hand-written
//! scenes: every input layer is advised exactly once, no plane is given two
//! layers, and every plane in the advice exists in the input capabilities.
//!
//! "Exactly once" holds by construction of the types (one `LayerAdvice` per
//! input layer, with one `Placement`); the tests check the count and that a
//! plane assignment names its own layer. Determinism, limits, formats,
//! z-order, scaling and agreement with `plan` are covered elsewhere.
#![forbid(unsafe_code)]

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(64, 64),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

/// One output of 128x128 and `planes` planes, ids 10, 11, ..., stacking
/// anywhere in `0..planes`, XRGB8888 linear only.
fn caps(planes: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(128, 128),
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
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range {
                min: 0,
                max: planes as i32 - 1,
            },
            ..PlaneCaps::default()
        };
        p.formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

fn layer(x: i32, z: i32) -> Layer {
    Layer::new(
        BufferId(1 + z as u32),
        Rect::new(0, 0, 64, 64),
        Rect::new(x, 0, 64, 64),
        z,
    )
}

fn run(caps: &Capabilities, layers: &[Layer]) -> Advice {
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let frame = Frame {
        output: OUT,
        layers,
    };
    advise(&frame, caps, &Buffers, &options, |_, _| Verdict::Accept).unwrap()
}

/// Every plane assignment of the advice: the layers' and the composition
/// target's.
fn assigned_planes(advice: &Advice) -> Vec<PlaneId> {
    let mut planes: Vec<PlaneId> = advice
        .layers()
        .iter()
        .filter_map(|l| match l.placement {
            Placement::Plane(a) => Some(a.plane),
            _ => None,
        })
        .collect();
    planes.extend(advice.compose().map(|a| a.plane));
    planes
}

/// Scenes: all fit; more layers than planes (forces composition); a layer
/// entirely off the output (hidden) among shown ones.
fn scenes() -> Vec<(Capabilities, Vec<Layer>)> {
    vec![
        (caps(3), vec![layer(0, 0), layer(32, 1)]),
        (
            caps(2),
            vec![layer(0, 0), layer(16, 1), layer(32, 2), layer(48, 3)],
        ),
        (caps(2), vec![layer(0, 0), layer(500, 1), layer(32, 2)]),
    ]
}

#[test]
fn every_layer_is_advised_exactly_once() {
    for (caps, layers) in scenes() {
        let advice = run(&caps, &layers);
        assert_eq!(advice.layers().len(), layers.len());
        for (index, l) in advice.layers().iter().enumerate() {
            if let Placement::Plane(a) = l.placement {
                assert_eq!(a.layer, index, "assignment names another layer");
            }
        }
    }
}

#[test]
fn promoted_count_matches_plane_placements() {
    for (caps, layers) in scenes() {
        let advice = run(&caps, &layers);
        let on_planes = advice
            .layers()
            .iter()
            .filter(|l| matches!(l.placement, Placement::Plane(_)))
            .count();
        assert_eq!(advice.promoted(), on_planes);
    }
}

#[test]
fn no_plane_is_given_two_layers() {
    for (caps, layers) in scenes() {
        let advice = run(&caps, &layers);
        let planes = assigned_planes(&advice);
        for (i, a) in planes.iter().enumerate() {
            assert!(!planes[i + 1..].contains(a), "plane {a:?} used twice");
        }
    }
}

#[test]
fn every_advised_plane_exists_in_the_capabilities() {
    for (caps, layers) in scenes() {
        let advice = run(&caps, &layers);
        for plane in assigned_planes(&advice) {
            assert!(
                caps.planes.iter().any(|p| p.id == plane),
                "plane {plane:?} is not in the input"
            );
        }
        for l in advice.layers() {
            if let Placement::Plane(a) = l.placement {
                assert_eq!(caps.planes[a.plane_index].id, a.plane);
            }
        }
    }
}
