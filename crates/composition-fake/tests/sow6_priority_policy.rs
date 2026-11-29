//! SoW §6 item 7: a layer that must stay on screen (protected or high
//! priority) is either kept on a hardware plane or the frame is rejected with
//! an explicit reason; the policy is never weakened silently.
//!
//! # What the core models (as found)
//!
//! `composition_core::Layer` has no `protected` or `priority` field. The only
//! ordering is `z_order` (stacking). The planner is all-or-nothing: every
//! layer of a frame gets a hardware plane or the whole frame fails with
//! `PlanError::NoPlane { layer, reasons }`. There is no partial plan, no
//! "fallback layer" output and no dropping of a layer to make room for
//! another. So the policy "never silently weakened" holds trivially: a layer
//! that cannot be placed rejects the frame, and the rejection is reported.
//! These tests pin that behaviour for the case where the layer that matters
//! is the top (highest `z_order`) layer, or the bottom one. They add no API;
//! protected/priority marking itself is not modelled and is not tested here
//! (core and MCU planner cases belong to other items).
//!
//! Everything is a fixed hand-written scene: no loops beyond a few fixed
//! iterations, no randomness, no threads, no sleeps.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

fn plane(id: u32, z: i32, formats: &[PixelFormat]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Fixed(z),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for format in formats {
        caps.formats.push(FormatModifier::linear(*format)).unwrap();
    }
    caps
}

fn engine(planes: &[PlaneCaps], buffers: &[PixelFormat]) -> Engine<FakeBackend> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (i, format) in buffers.iter().enumerate() {
        let id = BufferId(i as u32 + 1);
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: SCREEN,
                    format: *format,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    }
    engine
}

fn layer(buffer: u32, z_order: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z_order)
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

/// (buffer id, plane id) pairs of a successful plan, in assignment order.
fn placed(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Vec<(u32, u32)> {
    let plan = engine.validate(&frame(layers)).expect("plan");
    plan.assignments()
        .iter()
        .map(|a| (layers[a.layer].buffer.0, a.plane.0))
        .collect()
}

fn no_plane(result: Result<composition_core::Plan, Error>) -> (usize, RejectReasons) {
    match result {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

fn assert_nothing_shown(engine: &Engine<FakeBackend>) {
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT), None);
}

/// (a) Enough planes: every layer, the top ("high priority") one included,
/// gets its own plane, and the higher layer gets the higher plane.
#[test]
fn enough_planes_keep_every_layer_including_the_top_one() {
    let mut e = engine(
        &[
            plane(10, 0, &[XRGB]),
            plane(11, 1, &[XRGB]),
            plane(12, 2, &[XRGB]),
        ],
        &[XRGB, XRGB, XRGB],
    );
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let mut got = placed(&mut e, &layers);
    got.sort_unstable();
    assert_eq!(got, vec![(1, 10), (2, 11), (3, 12)]);
}

/// (e) Ordering is by `z_order`, not by position in the frame: the same three
/// layers given in reverse frame order land on the same planes. This is the
/// only ordering the core models; there is no separate priority.
#[test]
fn z_order_decides_placement_not_frame_position() {
    let planes = [
        plane(10, 0, &[XRGB]),
        plane(11, 1, &[XRGB]),
        plane(12, 2, &[XRGB]),
    ];
    let mut e = engine(&planes, &[XRGB, XRGB, XRGB]);
    let forward = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let reversed = [layer(3, 2), layer(2, 1), layer(1, 0)];
    let mut a = placed(&mut e, &forward);
    let mut b = placed(&mut e, &reversed);
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
    assert_eq!(a, vec![(1, 10), (2, 11), (3, 12)]);
}

/// (b) Too few planes. As found there is no fallback and no partial plan: the
/// whole frame is rejected, naming the first layer (bottom to top) the search
/// could not place, with a non-empty reason. No layer is dropped to make room
/// for another and nothing is committed.
#[test]
fn too_few_planes_rejects_frame_with_reason_and_shows_nothing() {
    let mut e = engine(
        &[plane(10, 0, &[XRGB]), plane(11, 1, &[XRGB])],
        &[XRGB, XRGB, XRGB],
    );
    // Layer 2 is the top layer (the one that would be protected).
    let layers = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let (index, reasons) = no_plane(e.validate(&frame(&layers)));
    assert_eq!(index, 2, "the layer left without a plane is the top one");
    assert!(!reasons.is_empty(), "rejection must carry a reason");
    assert_nothing_shown(&e);

    // Presenting the same frame fails the same way and still shows nothing.
    assert!(matches!(
        e.present(&frame(&layers)),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_nothing_shown(&e);
}

/// (c) A top layer that no plane can take (format): the frame is rejected
/// with FORMAT for that layer, even though the other layers are fine. It is
/// not composited elsewhere and not dropped.
#[test]
fn unplaceable_top_layer_rejects_frame_with_format_reason() {
    let mut e = engine(
        &[plane(10, 0, &[XRGB]), plane(11, 1, &[XRGB])],
        &[XRGB, ARGB],
    );
    let layers = [layer(1, 0), layer(2, 1)];
    let (index, reasons) = no_plane(e.validate(&frame(&layers)));
    assert_eq!(index, 1);
    assert_eq!(reasons, RejectReasons::FORMAT);
    assert_nothing_shown(&e);
}

/// (c, bottom) The same with the unplaceable layer at the bottom: it is the
/// one named, and the frame is still rejected rather than shown without it.
#[test]
fn unplaceable_bottom_layer_rejects_frame_with_format_reason() {
    let mut e = engine(
        &[plane(10, 0, &[XRGB]), plane(11, 1, &[XRGB])],
        &[ARGB, XRGB],
    );
    let layers = [layer(1, 0), layer(2, 1)];
    let (index, reasons) = no_plane(e.validate(&frame(&layers)));
    assert_eq!(index, 0);
    assert_eq!(reasons, RejectReasons::FORMAT);
    assert_nothing_shown(&e);
}

/// (d) Two layers (both "protected") compete for one plane. The result is
/// deterministic: repeated validation gives the identical rejection, naming
/// the upper layer; the lower one is never kept at its expense.
#[test]
fn two_layers_for_one_plane_is_a_deterministic_rejection() {
    let mut e = engine(&[plane(10, 0, &[XRGB])], &[XRGB, XRGB]);
    let layers = [layer(1, 0), layer(2, 1)];
    let first = no_plane(e.validate(&frame(&layers)));
    for _ in 0..3 {
        assert_eq!(no_plane(e.validate(&frame(&layers))), first);
    }
    assert_eq!(first.0, 1);
    assert!(!first.1.is_empty());
    assert_nothing_shown(&e);

    // Swapping frame positions does not change which layer is refused.
    let swapped = [layer(2, 1), layer(1, 0)];
    let (index, reasons) = no_plane(e.validate(&frame(&swapped)));
    assert_eq!(swapped[index].buffer, BufferId(2));
    assert_eq!(reasons, first.1);
}

/// A rejected frame does not disturb what is already on screen: a frame that
/// fit is shown, then a frame that does not fit is rejected and the earlier
/// scanout and commit count are unchanged.
#[test]
fn rejected_frame_leaves_previous_scanout_untouched() {
    let mut e = engine(&[plane(10, 0, &[XRGB])], &[XRGB, XRGB]);
    let ok = [layer(1, 0)];
    e.present(&frame(&ok)).expect("single layer fits");
    let commits = e.backend().commit_count();
    let pending = format!("{:?}", e.backend().pending(OUT));
    let scanout = format!("{:?}", e.backend().scanout(OUT));

    let too_many = [layer(1, 0), layer(2, 1)];
    assert!(matches!(
        e.present(&frame(&too_many)),
        Err(Error::Plan(PlanError::NoPlane { layer: 1, .. }))
    ));
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(format!("{:?}", e.backend().pending(OUT)), pending);
    assert_eq!(format!("{:?}", e.backend().scanout(OUT)), scanout);
}
