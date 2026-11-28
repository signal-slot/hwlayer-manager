//! SoW §3.1 "Core responsibilities", bullets 1 to 3, pinned against the
//! current public API of `composition-core`. Host test only: it asserts what
//! the code does today and says nothing about any board.
//!
//! Bullet 1, data model ("outputs, layers, source/destination rectangles,
//! clipping, z-order, blend mode and alpha, pixel format/modifier, buffer
//! handles, frame transactions, and display events"):
//!
//! - `s31_data_model_has_outputs_and_buffer_handles`: `OutputId`, `BufferId`,
//!   `PlaneId`, `SubmissionId` newtypes.
//! - `s31_data_model_has_source_and_destination_rect`: `Layer::source`,
//!   `Layer::destination`, `Rect`, `Size`.
//! - `s31_data_model_has_z_order_blend_alpha_transform`: `Layer::z_order`,
//!   `alpha`, `blend`, `transform`.
//! - `s31_data_model_has_pixel_format_and_modifier`: `PixelFormat`,
//!   `Modifier`, `BufferInfo`.
//! - `s31_data_model_clipping_is_a_planner_result`: clipping of a layer that
//!   reaches beyond the output, in `Assignment::source`/`destination`, and
//!   the `CannotClip` refusal.
//! - `s31_data_model_has_frame_transactions`: `Frame` (layers of one output)
//!   and `Presentation::submit` returning a `SubmissionId`.
//! - `s31_data_model_has_display_events`: `DisplayEvent` variants and the
//!   queue (`push_event`/`poll_event`).
//!
//! Bullet 2, capability description:
//!
//! - `s31_caps_per_plane_format_modifier_support`
//! - `s31_caps_scaling_and_source_size_limits`
//! - `s31_caps_alpha_blend_and_rotation`
//! - `s31_caps_z_order_restrictions`
//! - `s31_caps_resource_conflicts`
//! - `s31_caps_available_outputs`
//! - `s31_caps_commit_behaviour`
//!
//! Bullet 3, planner:
//!
//! - `s31_planner_makes_a_candidate_assignment`
//! - `s31_planner_rejects_unsupported_configurations_with_a_reason`
//! - `s31_planner_rejects_invalid_layers_with_a_clear_error`
//! - `s31_planner_allows_backend_specific_final_validation`
//!
//! Items with no public representation (nothing is invented here):
//!
//! - Clipping has no field of its own on `Layer` or `Frame`: there is no
//!   clip rectangle a caller can set. The core only clips a layer to the
//!   output (see above).
//! - "Alignment limits": `PlaneCaps` has no alignment field (no position or
//!   size granularity). Only `max_source` and `scaling` limit geometry.
//! - "Bandwidth": `ResourceGroup` counts units of a shared resource, but
//!   there is no bandwidth or clock budget in `Capabilities`.
//! - "Commit behaviour" is only `Capabilities::replace_pending`; there is no
//!   description of atomicity, vblank timing or async commits.
//! - A frame transaction is not a type of its own: it is `Frame` plus
//!   `Presentation::submit`; there is no transaction handle with a
//!   begin/commit API in the core.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_LAYERS;
use composition_core::planner::{plan, plan_with};
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, DisplayEvent, FormatModifier,
    Frame, Layer, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps,
    PlaneId, PlaneKind, Presentation, Rect, RejectReasons, ResourceGroup, ScaleLimits,
    SearchLimits, Size, SubmissionId, Transform, Verdict, Zpos, ALPHA_OPAQUE,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(100, 100);

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn info(w: u32, h: u32) -> BufferInfo {
    BufferInfo {
        size: Size::new(w, h),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// Buffers 1 and 2, both 100x100 XRGB8888 linear.
fn buffers() -> Buffers {
    Buffers(vec![
        (BufferId(1), info(100, 100)),
        (BufferId(2), info(100, 100)),
    ])
}

fn full(buffer: u32, z: i32) -> Layer {
    Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, 100, 100),
        Rect::new(0, 0, 100, 100),
        z,
    )
}

/// An overlay with linear XRGB8888 only: no scaling, no plane alpha, opaque
/// blend only, no transform, fixed zpos 0.
fn bare_plane(id: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 0b1,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    p.formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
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

fn one(layer: Layer, planes: &[PlaneCaps]) -> Result<composition_core::Plan, PlanError> {
    let layers = [layer];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    plan(&frame, &caps(planes), &buffers())
}

fn rejected(result: Result<composition_core::Plan, PlanError>) -> RejectReasons {
    match result {
        Err(PlanError::NoPlane { reasons, .. }) => reasons,
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Bullet 1: data model
// ---------------------------------------------------------------------------

#[test]
fn s31_data_model_has_outputs_and_buffer_handles() {
    assert_eq!(OutputId(3).0, 3);
    assert_eq!(BufferId(7).0, 7);
    assert_eq!(PlaneId(9).0, 9);
    assert_eq!(SubmissionId(11).0, 11);
    let output = OutputCaps {
        id: OutputId(2),
        size: Size::new(1920, 1080),
        refresh_mhz: 59_940,
    };
    assert_eq!(output.id, OutputId(2));
    assert_eq!(output.size, Size::new(1920, 1080));
    assert_eq!(output.refresh_mhz, 59_940);
    let frame = Frame {
        output: OutputId(2),
        layers: &[],
    };
    assert_eq!(frame.output, OutputId(2));
}

#[test]
fn s31_data_model_has_source_and_destination_rect() {
    let source = Rect::new(1, 2, 30, 40);
    let destination = Rect::new(-5, 6, 70, 80);
    let layer = Layer::new(BufferId(1), source, destination, 0);
    assert_eq!(layer.source, source);
    assert_eq!(layer.destination, destination);
    assert_eq!(
        (source.x, source.y, source.width, source.height),
        (1, 2, 30, 40)
    );
    assert!(!source.is_empty());
    assert!(Rect::new(0, 0, 0, 5).is_empty());
    assert!(Rect::new(0, 0, 50, 50).fits_within(Size::new(50, 50)));
    assert!(!destination.fits_within(Size::new(100, 100)));
    assert!(Rect::new(0, 0, 50, 50).covers(Size::new(50, 50)));
}

#[test]
fn s31_data_model_has_z_order_blend_alpha_transform() {
    let mut layer = full(1, -4);
    // Defaults of `Layer::new`.
    assert_eq!(layer.z_order, -4);
    assert_eq!(layer.alpha, ALPHA_OPAQUE);
    assert_eq!(layer.blend, BlendMode::Opaque);
    assert_eq!(layer.transform, Transform::Normal);
    layer.alpha = 0x8000;
    layer.blend = BlendMode::Premultiplied;
    layer.transform = Transform::Rotate90;
    layer.z_order = 12;
    assert_eq!(layer.alpha, 0x8000);
    assert_eq!(layer.blend, BlendMode::Premultiplied);
    assert_eq!(layer.transform, Transform::Rotate90);
    assert_eq!(layer.z_order, 12);
    // The three blend modes are distinct mask bits.
    let all = [
        BlendMode::Opaque,
        BlendMode::Premultiplied,
        BlendMode::Coverage,
    ]
    .iter()
    .fold(0u8, |m, b| m | b.mask());
    assert_eq!(all.count_ones(), 3);
    assert!(Transform::Rotate270.swaps_axes());
    assert!(!Transform::FlipH.swaps_axes());
}

#[test]
fn s31_data_model_has_pixel_format_and_modifier() {
    assert_eq!(PixelFormat::fourcc(b"XR24"), PixelFormat::XRGB8888);
    assert_eq!(PixelFormat::XRGB8888.0, 0x3432_5258);
    assert!(PixelFormat::NV12.is_known_yuv());
    assert!(PixelFormat::XRGB8888.is_known_opaque());
    assert!(!PixelFormat::ARGB8888.is_known_opaque());
    assert_eq!(Modifier::LINEAR, Modifier(0));
    let buffer = BufferInfo {
        size: Size::new(64, 32),
        format: PixelFormat::NV12,
        modifier: Modifier(0x1234),
    };
    assert_eq!(buffer.size, Size::new(64, 32));
    assert_eq!(buffer.format, PixelFormat::NV12);
    assert_eq!(buffer.modifier, Modifier(0x1234));
}

#[test]
fn s31_data_model_clipping_is_a_planner_result() {
    // A layer hanging off the left and top edge, not scaled: the plan holds
    // the visible destination and the matching part of the source.
    let layer = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 100, 100),
        Rect::new(-10, -20, 100, 100),
        0,
    );
    let p = one(layer, &[bare_plane(1)]).unwrap();
    let a = p.assignments()[0];
    assert_eq!(a.destination, Rect::new(0, 0, 90, 80));
    assert_eq!(a.source, Rect::new(10, 20, 90, 80));
    // Entirely off the output: no assignment at all.
    let off = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 100, 100),
        Rect::new(200, 0, 100, 100),
        0,
    );
    assert!(one(off, &[bare_plane(1)]).unwrap().assignments().is_empty());
    // A rotated layer reaching beyond the output cannot be clipped exactly.
    let mut rotated = layer;
    rotated.transform = Transform::Rotate90;
    let mut plane = bare_plane(1);
    plane.transforms |= Transform::Rotate90.mask();
    assert_eq!(
        one(rotated, &[plane]),
        Err(PlanError::CannotClip { layer: 0 })
    );
}

#[test]
fn s31_data_model_has_frame_transactions() {
    // A frame is the complete desired content of one output; submitting it
    // yields a monotonically increasing `SubmissionId`.
    let layers = [full(1, 0), full(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(frame.layers.len(), 2);
    assert_eq!(frame.layers[1].z_order, 1);
    let mut p = Presentation::new();
    for id in [BufferId(1), BufferId(2)] {
        p.register(id, info(100, 100)).unwrap();
        p.begin_write(id).unwrap();
        p.finish_write(id).unwrap();
    }
    let first = p.submit(OUT, &[BufferId(1)], false).unwrap();
    p.latched(OUT, first).unwrap();
    let second = p.submit(OUT, &[BufferId(2)], false).unwrap();
    assert!(second > first);
    assert!(p.has_pending(OUT));
    assert_eq!(p.on_screen(OUT), Some(first));
}

#[test]
fn s31_data_model_has_display_events() {
    let events = [
        DisplayEvent::Presented {
            output: OUT,
            submission: SubmissionId(1),
        },
        DisplayEvent::Dropped {
            output: OUT,
            submission: SubmissionId(2),
        },
        DisplayEvent::Released {
            buffer: BufferId(3),
        },
        DisplayEvent::DeviceLost,
        DisplayEvent::CapabilitiesChanged,
        DisplayEvent::LatchTimeout {
            output: OUT,
            submission: SubmissionId(4),
        },
    ];
    let mut p = Presentation::new();
    assert!(p.events_empty());
    for e in events {
        p.push_event(e).unwrap();
    }
    for e in events {
        assert_eq!(p.poll_event(), Some(e));
    }
    assert_eq!(p.poll_event(), None);
}

// ---------------------------------------------------------------------------
// Bullet 2: capability description
// ---------------------------------------------------------------------------

#[test]
fn s31_caps_per_plane_format_modifier_support() {
    let tiled = Modifier(0x800_0000_0000_0001);
    let mut plane = bare_plane(1);
    plane
        .formats
        .push(FormatModifier {
            format: PixelFormat::NV12,
            modifier: tiled,
        })
        .unwrap();
    assert_eq!(plane.formats.len(), 2);
    assert_eq!(plane.formats[1].format, PixelFormat::NV12);
    assert_eq!(plane.formats[1].modifier, tiled);
    // The planner reads it: NV12 with the tiled modifier is accepted, NV12
    // linear is not.
    let nv12 = |modifier| {
        Buffers(vec![(
            BufferId(1),
            BufferInfo {
                size: Size::new(100, 100),
                format: PixelFormat::NV12,
                modifier,
            },
        )])
    };
    let layers = [full(1, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let c = caps(&[plane]);
    assert!(plan(&frame, &c, &nv12(tiled)).is_ok());
    let reasons = rejected(plan(&frame, &c, &nv12(Modifier::LINEAR)));
    assert!(reasons.contains(RejectReasons::FORMAT));
}

#[test]
fn s31_caps_scaling_and_source_size_limits() {
    let layer = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 50, 50),
        Rect::new(0, 0, 100, 100),
        0,
    );
    // Cannot scale: `scaling` is `None`.
    assert!(rejected(one(layer, &[bare_plane(1)])).contains(RejectReasons::SCALING));
    // 2x upscale allowed, 16.16 fixed point.
    let mut scaler = bare_plane(1);
    scaler.scaling = Some(ScaleLimits {
        max_upscale: 0x2_0000,
        max_downscale: 0x1_0000,
    });
    assert!(one(layer, &[scaler]).is_ok());
    // 4x upscale is beyond the limit.
    let big = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 25, 25),
        Rect::new(0, 0, 100, 100),
        0,
    );
    assert!(rejected(one(big, &[scaler])).contains(RejectReasons::SCALING));
    // Largest accepted source.
    let mut small = bare_plane(1);
    small.max_source = Some(Size::new(64, 64));
    assert!(rejected(one(full(1, 0), &[small])).contains(RejectReasons::SOURCE_SIZE));
}

#[test]
fn s31_caps_alpha_blend_and_rotation() {
    let mut translucent = full(1, 0);
    translucent.alpha = 0x8000;
    assert!(rejected(one(translucent, &[bare_plane(1)])).contains(RejectReasons::ALPHA));
    let mut with_alpha = bare_plane(1);
    with_alpha.plane_alpha = true;
    assert!(one(translucent, &[with_alpha]).is_ok());

    let mut premultiplied = full(1, 0);
    premultiplied.blend = BlendMode::Premultiplied;
    assert!(rejected(one(premultiplied, &[bare_plane(1)])).contains(RejectReasons::BLEND));
    let mut blender = bare_plane(1);
    blender.blend_modes |= BlendMode::Premultiplied.mask();
    assert!(one(premultiplied, &[blender]).is_ok());

    let mut rotated = full(1, 0);
    rotated.transform = Transform::Rotate180;
    assert!(rejected(one(rotated, &[bare_plane(1)])).contains(RejectReasons::TRANSFORM));
    let mut rotator = bare_plane(1);
    rotator.transforms |= Transform::Rotate180.mask();
    assert!(one(rotated, &[rotator]).is_ok());
}

#[test]
fn s31_caps_z_order_restrictions() {
    // Two planes at the same fixed position cannot be stacked.
    let layers = [full(1, 0), full(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let c = caps(&[bare_plane(1), bare_plane(2)]);
    match plan(&frame, &c, &buffers()) {
        Err(PlanError::NoPlane { layer: 1, reasons }) => {
            assert!(reasons.contains(RejectReasons::Z_ORDER))
        }
        other => panic!("{other:?}"),
    }
    // Fixed positions 0 and 1 stack, and the plan reports each plane's own.
    let mut upper = bare_plane(2);
    upper.zpos = Zpos::Fixed(1);
    let p = plan(&frame, &caps(&[bare_plane(1), upper]), &buffers()).unwrap();
    let zpos: Vec<i32> = p.assignments().iter().map(|a| a.zpos).collect();
    assert_eq!(zpos, [0, 1]);
    // A range lets the planner choose.
    let mut lower = bare_plane(1);
    lower.zpos = Zpos::Range { min: 0, max: 3 };
    let mut upper = bare_plane(2);
    upper.zpos = Zpos::Range { min: 0, max: 3 };
    let p = plan(&frame, &caps(&[lower, upper]), &buffers()).unwrap();
    assert!(p.assignments()[0].zpos < p.assignments()[1].zpos);
}

#[test]
fn s31_caps_resource_conflicts() {
    let mut upper = bare_plane(2);
    upper.zpos = Zpos::Fixed(1);
    let mut c = caps(&[bare_plane(1), upper]);
    let layers = [full(1, 0), full(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(plan(&frame, &c, &buffers()).is_ok());
    // One fetch unit shared by both planes: only one layer fits.
    c.resource_groups
        .push(ResourceGroup {
            consumers: LayerTraits::ANY,
            planes: 0b11,
            capacity: 1,
        })
        .unwrap();
    match plan(&frame, &c, &buffers()) {
        Err(PlanError::NoPlane { layer: 1, reasons }) => {
            assert!(reasons.contains(RejectReasons::RESOURCE))
        }
        other => panic!("{other:?}"),
    }
    // Traits combine into a set.
    let both = LayerTraits::SCALED_H.union(LayerTraits::YUV);
    assert!(both.intersects(LayerTraits::YUV));
    assert!(!both.intersects(LayerTraits::SCALED_V));
}

#[test]
fn s31_caps_available_outputs() {
    let mut c = caps(&[bare_plane(1)]);
    c.outputs
        .push(OutputCaps {
            id: OutputId(5),
            size: Size::new(640, 480),
            refresh_mhz: 0,
        })
        .unwrap();
    assert_eq!(c.output_index(OUT), Some(0));
    assert_eq!(c.output_index(OutputId(5)), Some(1));
    assert_eq!(c.output_index(OutputId(9)), None);
    // A plane's reach is a mask over the output indices.
    let mut second_only = bare_plane(2);
    second_only.outputs = 0b10;
    let layers = [full(1, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    c.planes.clear();
    c.planes.push(second_only).unwrap();
    assert!(rejected(plan(&frame, &c, &buffers())).contains(RejectReasons::OUTPUT));
    let unknown = Frame {
        output: OutputId(9),
        layers: &layers,
    };
    assert_eq!(
        plan(&unknown, &c, &buffers()),
        Err(PlanError::UnknownOutput(OutputId(9)))
    );
}

#[test]
fn s31_caps_commit_behaviour() {
    // `replace_pending` states whether a commit may replace one that has
    // not latched; the lifecycle honours the value it is given.
    assert!(!Capabilities::default().replace_pending);
    let mut p = Presentation::new();
    for id in [BufferId(1), BufferId(2)] {
        p.register(id, info(100, 100)).unwrap();
        p.begin_write(id).unwrap();
        p.finish_write(id).unwrap();
    }
    p.submit(OUT, &[BufferId(1)], false).unwrap();
    assert!(p.submit(OUT, &[BufferId(2)], false).is_err());
    let replaced = p.submit(OUT, &[BufferId(2)], true).unwrap();
    assert!(matches!(p.poll_event(), Some(DisplayEvent::Dropped { .. })));
    assert_eq!(p.next_submission_id().0, replaced.0 + 1);
}

// ---------------------------------------------------------------------------
// Bullet 3: planner
// ---------------------------------------------------------------------------

#[test]
fn s31_planner_makes_a_candidate_assignment() {
    let layers = [full(1, 0), full(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let mut lower = bare_plane(10);
    lower.zpos = Zpos::Fixed(0);
    let mut upper = bare_plane(20);
    upper.zpos = Zpos::Fixed(1);
    let p = plan(&frame, &caps(&[lower, upper]), &buffers()).unwrap();
    assert_eq!(p.output(), OUT);
    assert!(p.matches(&frame));
    let a = p.assignments();
    assert_eq!(a.len(), 2);
    // Ordered bottom to top, each on a distinct plane.
    assert_eq!((a[0].layer, a[0].plane), (0, PlaneId(10)));
    assert_eq!((a[1].layer, a[1].plane), (1, PlaneId(20)));
    // A different frame does not match the plan.
    let other = [full(2, 0)];
    assert!(!p.matches(&Frame {
        output: OUT,
        layers: &other,
    }));
}

#[test]
fn s31_planner_rejects_unsupported_configurations_with_a_reason() {
    // More layers than planes: refused, not composed.
    let layers = [full(1, 0), full(2, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let c = caps(&[bare_plane(1)]);
    let reasons = rejected(plan(&frame, &c, &buffers()));
    assert!(!reasons.is_empty());
    assert!(reasons.contains(RejectReasons::IN_USE));
    // The reason set prints by name.
    assert!(format!("{reasons:?}").contains("IN_USE"));
    // A layer that does not cover the output on a full-output-only plane.
    let mut full_only = bare_plane(1);
    full_only.full_output_only = true;
    let part = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 50, 50),
        Rect::new(0, 0, 50, 50),
        0,
    );
    assert!(rejected(one(part, &[full_only])).contains(RejectReasons::FULL_OUTPUT));
    // No planes at all.
    assert!(matches!(
        one(full(1, 0), &[]),
        Err(PlanError::NoPlane { layer: 0, .. })
    ));
}

#[test]
fn s31_planner_rejects_invalid_layers_with_a_clear_error() {
    let planes = [bare_plane(1)];
    assert_eq!(
        one(full(99, 0), &planes),
        Err(PlanError::UnknownBuffer {
            layer: 0,
            buffer: BufferId(99)
        })
    );
    let outside = Layer::new(
        BufferId(1),
        Rect::new(50, 50, 100, 100),
        Rect::new(0, 0, 100, 100),
        0,
    );
    assert_eq!(
        one(outside, &planes),
        Err(PlanError::InvalidSource { layer: 0 })
    );
    let empty_destination = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 100, 100),
        Rect::new(0, 0, 0, 10),
        0,
    );
    assert_eq!(
        one(empty_destination, &planes),
        Err(PlanError::InvalidDestination { layer: 0 })
    );
    let many = vec![full(1, 0); MAX_LAYERS + 1];
    let frame = Frame {
        output: OUT,
        layers: &many,
    };
    assert_eq!(
        plan(&frame, &caps(&planes), &buffers()),
        Err(PlanError::TooManyLayers {
            count: MAX_LAYERS + 1
        })
    );
}

#[test]
fn s31_planner_allows_backend_specific_final_validation() {
    let layers = [full(1, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let c = caps(&[bare_plane(1), bare_plane(2)]);
    let b = buffers();
    let limits = SearchLimits::default();
    // The backend sees the candidate and may accept it...
    let mut seen = 0;
    let ok = plan_with(&frame, &c, &b, limits, |p| {
        seen += 1;
        assert_eq!(p.assignments().len(), 1);
        Verdict::Accept
    });
    assert!(ok.is_ok());
    assert_eq!(seen, 1);
    // ...ask for another one (the second plane is tried)...
    let mut planes = Vec::new();
    let r = plan_with(&frame, &c, &b, limits, |p| {
        planes.push(p.assignments()[0].plane);
        Verdict::TryNext
    });
    assert_eq!(r, Err(PlanError::BackendRejected { candidates: 2 }));
    assert_eq!(planes, [PlaneId(1), PlaneId(2)]);
    // ...or give up.
    let r = plan_with(&frame, &c, &b, limits, |_| Verdict::GiveUp);
    assert_eq!(r, Err(PlanError::Aborted));
}
