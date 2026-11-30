//! Tests of `composition_core::advise` against per-plane blend-mode and
//! plane-alpha capabilities (`PlaneCaps::plane_alpha`, `PlaneCaps::blend_modes`).
//! Public API only; the scenes are hand-built, no random input.
//!
//! * Plane alpha: a layer with `alpha != ALPHA_OPAQUE` only goes on a plane
//!   with `plane_alpha`; if no plane has it the layer is composed with
//!   `Blocker::Static` and `RejectReasons::ALPHA`.
//! * Blend: a layer whose blend mode is not in a plane's `blend_modes` mask
//!   only goes on a plane that lists it. `BlendMode::Opaque` on a format
//!   known to be opaque needs no blend support at all.
//! * Alpha 0 is **not modelled** as "hidden": `Placement::Hidden` is only the
//!   result of a layer that lies entirely off the output. Today a layer with
//!   `alpha == 0` is advised like any other non-opaque layer;
//!   `alpha_zero_is_not_hidden` pins that.
//!
//! Each case also checks that every input layer is advised exactly once, in
//! input order.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform,
    Verdict, Zpos, ALPHA_OPAQUE,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const SCREEN: Size = Size::new(640, 480);
const OPAQUE: u8 = 0b001;
const PREMUL: u8 = 0b010;
const COVER: u8 = 0b100;

struct Lookup(Vec<BufferInfo>);

impl BufferLookup for Lookup {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.get(buffer.0 as usize).copied()
    }
}

fn plane(id: u32, alpha: bool, blend_modes: u8) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        plane_alpha: alpha,
        blend_modes,
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: 3 },
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(XR24)).unwrap();
    p.formats.push(FormatModifier::linear(AR24)).unwrap();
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

/// One layer per `(format, alpha, blend)`, side by side, stacked in order.
fn scene(spec: &[(PixelFormat, u16, BlendMode)]) -> (Vec<Layer>, Lookup) {
    let mut layers = Vec::new();
    let mut buffers = Vec::new();
    for (i, (f, alpha, blend)) in spec.iter().enumerate() {
        buffers.push(BufferInfo {
            size: Size::new(64, 64),
            format: *f,
            modifier: Modifier::LINEAR,
        });
        let mut l = Layer::new(
            BufferId(i as u32),
            Rect::new(0, 0, 64, 64),
            Rect::new(70 * i as i32, 0, 64, 64),
            i as i32,
        );
        l.alpha = *alpha;
        l.blend = *blend;
        layers.push(l);
    }
    (layers, Lookup(buffers))
}

fn run(c: &Capabilities, layers: &[Layer], lookup: &Lookup) -> Advice {
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let frame = Frame {
        output: OUT,
        layers,
    };
    let advice = advise(&frame, c, lookup, &options, |_, _| Verdict::Accept).expect("advice");
    // Exactly one advice per input layer, in input order.
    assert_eq!(advice.layers().len(), layers.len());
    for (i, la) in advice.layers().iter().enumerate() {
        if let Placement::Plane(a) = la.placement {
            assert_eq!(a.layer, i);
            assert_eq!(c.planes[a.plane_index].id, a.plane);
            assert_eq!(la.blocker, Blocker::None);
        }
    }
    advice
}

fn on_plane(advice: &Advice, layer: usize) -> Option<PlaneId> {
    match advice.layers()[layer].placement {
        Placement::Plane(a) => Some(a.plane),
        _ => None,
    }
}

#[test]
fn non_opaque_alpha_without_alpha_planes_is_composed_statically() {
    let c = caps(&[plane(1, false, OPAQUE), plane(2, false, OPAQUE)]);
    let (layers, lookup) = scene(&[(XR24, 0x8000, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    let la = advice.layers()[0];
    assert_eq!(la.placement, Placement::Compose);
    assert_eq!(la.blocker, Blocker::Static);
    assert!(la.reasons.contains(RejectReasons::ALPHA));
}

#[test]
fn non_opaque_alpha_lands_on_the_alpha_plane_only() {
    let c = caps(&[plane(1, false, OPAQUE), plane(2, true, OPAQUE)]);
    let (layers, lookup) = scene(&[(XR24, 0x8000, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(2)));
    assert_eq!(advice.layers()[0].blocker, Blocker::None);
}

#[test]
fn opaque_alpha_needs_no_alpha_support() {
    let c = caps(&[plane(1, false, OPAQUE)]);
    let (layers, lookup) = scene(&[(XR24, ALPHA_OPAQUE, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(1)));
    assert!(advice.is_direct());
}

#[test]
fn alpha_one_below_opaque_already_needs_plane_alpha() {
    let c = caps(&[plane(1, false, OPAQUE)]);
    let (layers, lookup) = scene(&[(XR24, ALPHA_OPAQUE - 1, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(advice.layers()[0].placement, Placement::Compose);
    assert!(advice.layers()[0].reasons.contains(RejectReasons::ALPHA));
}

#[test]
fn premultiplied_goes_only_to_the_plane_that_supports_it() {
    let c = caps(&[
        plane(1, true, OPAQUE | COVER),
        plane(2, true, OPAQUE | PREMUL),
    ]);
    let (layers, lookup) = scene(&[(AR24, ALPHA_OPAQUE, BlendMode::Premultiplied)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(2)));
}

#[test]
fn coverage_goes_only_to_the_plane_that_supports_it() {
    let c = caps(&[
        plane(1, true, OPAQUE | PREMUL),
        plane(2, true, OPAQUE | COVER),
    ]);
    let (layers, lookup) = scene(&[(AR24, ALPHA_OPAQUE, BlendMode::Coverage)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(2)));
}

#[test]
fn unsupported_blend_everywhere_is_composed_with_the_blend_reason() {
    let c = caps(&[plane(1, true, OPAQUE | PREMUL), plane(2, true, OPAQUE)]);
    let (layers, lookup) = scene(&[(AR24, ALPHA_OPAQUE, BlendMode::Coverage)]);
    let advice = run(&c, &layers, &lookup);
    let la = advice.layers()[0];
    assert_eq!(la.placement, Placement::Compose);
    assert_eq!(la.blocker, Blocker::Static);
    assert!(la.reasons.contains(RejectReasons::BLEND));
    assert!(!la.reasons.contains(RejectReasons::ALPHA));
}

#[test]
fn opaque_mode_on_an_opaque_format_needs_no_blend_support() {
    // Observed in the planner: `Opaque` on a known-opaque format (XRGB8888)
    // is "blend free", so a plane with an empty blend mask still takes it.
    let c = caps(&[plane(1, true, 0)]);
    let (layers, lookup) = scene(&[(XR24, ALPHA_OPAQUE, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(1)));
}

#[test]
fn opaque_mode_on_an_alpha_format_needs_the_opaque_bit() {
    // ARGB8888 is not known to be opaque, so even `Opaque` needs the bit.
    let c = caps(&[plane(1, true, PREMUL), plane(2, true, OPAQUE)]);
    let (layers, lookup) = scene(&[(AR24, ALPHA_OPAQUE, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(2)));
}

#[test]
fn mixed_scene_each_layer_follows_its_own_requirement() {
    // plane 1: alpha, premultiplied; plane 2: no alpha, opaque only;
    // plane 3: alpha, coverage.
    let c = caps(&[
        plane(1, true, OPAQUE | PREMUL),
        plane(2, false, OPAQUE),
        plane(3, true, OPAQUE | COVER),
    ]);
    let (layers, lookup) = scene(&[
        (AR24, ALPHA_OPAQUE, BlendMode::Premultiplied),
        (XR24, ALPHA_OPAQUE, BlendMode::Opaque),
        (AR24, ALPHA_OPAQUE, BlendMode::Coverage),
    ]);
    let advice = run(&c, &layers, &lookup);
    assert!(advice.is_direct());
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(1)));
    assert_eq!(on_plane(&advice, 2), Some(PlaneId(3)));
    assert!(on_plane(&advice, 1).is_some());
}

#[test]
fn fully_opaque_layers_are_all_direct() {
    let c = caps(&[plane(1, false, OPAQUE), plane(2, false, OPAQUE)]);
    let (layers, lookup) = scene(&[
        (XR24, ALPHA_OPAQUE, BlendMode::Opaque),
        (XR24, ALPHA_OPAQUE, BlendMode::Opaque),
    ]);
    let advice = run(&c, &layers, &lookup);
    assert!(advice.is_direct());
    assert!(advice.layers().iter().all(|l| l.blocker == Blocker::None));
}

#[test]
fn more_blended_layers_than_capable_planes_leave_a_combination_blocker() {
    // Both layers need premultiplied blend; only plane 1 has it, plane 2
    // takes opaque layers. Each layer is fine alone, not together.
    let c = caps(&[plane(1, true, OPAQUE | PREMUL), plane(2, true, OPAQUE)]);
    let (layers, lookup) = scene(&[
        (AR24, ALPHA_OPAQUE, BlendMode::Premultiplied),
        (AR24, ALPHA_OPAQUE, BlendMode::Premultiplied),
    ]);
    let advice = run(&c, &layers, &lookup);
    assert!(!advice.is_direct());
    let composed: Vec<_> = advice
        .layers()
        .iter()
        .filter(|l| l.placement == Placement::Compose)
        .collect();
    assert!(!composed.is_empty());
    for l in composed {
        assert_eq!(l.blocker, Blocker::Combination);
    }
}

#[test]
fn alpha_zero_is_not_hidden() {
    // Not modelled: advise does not treat alpha 0 as "invisible". The layer
    // is advised like any non-opaque layer; `Placement::Hidden` is only for
    // layers entirely off the output. This pins today's behaviour; a change
    // that hides alpha-0 layers should update this test.
    let c = caps(&[plane(1, false, OPAQUE), plane(2, true, OPAQUE)]);
    let (layers, lookup) = scene(&[(XR24, 0, BlendMode::Opaque)]);
    let advice = run(&c, &layers, &lookup);
    assert_ne!(advice.layers()[0].placement, Placement::Hidden);
    assert_eq!(on_plane(&advice, 0), Some(PlaneId(2)));

    let c = caps(&[plane(1, false, OPAQUE)]);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(advice.layers()[0].placement, Placement::Compose);
    assert!(advice.layers()[0].reasons.contains(RejectReasons::ALPHA));
}

#[test]
fn off_output_layer_is_hidden_whatever_its_blend() {
    let c = caps(&[plane(1, false, OPAQUE)]);
    let (mut layers, lookup) = scene(&[(AR24, 0x4000, BlendMode::Coverage)]);
    layers[0].destination = Rect::new(SCREEN.width as i32 + 100, 0, 64, 64);
    let advice = run(&c, &layers, &lookup);
    assert_eq!(advice.layers()[0].placement, Placement::Hidden);
    assert_eq!(advice.layers()[0].blocker, Blocker::None);
}
