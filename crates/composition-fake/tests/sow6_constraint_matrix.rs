//! SoW §6 item 3: "Account for plane-type constraints, shared scalers,
//! alignment, pixel formats, modifiers, color handling, alpha/premultiplication,
//! rotation, clipping, bandwidth, and resource conflicts."
//!
//! One table, one row per constraint. Every row builds a minimal
//! `Capabilities` in which exactly that constraint decides acceptance and
//! checks both sides: a frame that satisfies it is placed, a frame that
//! violates it is refused with the named reason (or error).
//!
//! Found: the core models plane-type routing (output mask, full-output
//! planes), shared scalers and resource pools, pixel formats, modifiers,
//! constant alpha, blend/premultiplication, rotation, source-size limits and
//! clipping. It does NOT model alignment, colour space/range or bandwidth,
//! and `PlaneKind` is informational only. Those are left to the backend
//! check (`Verdict`, here `FakeBackend::set_check_hook`); the second half of
//! this file documents that and shows a hook enforcing each.
//!
//! Deeper format/modifier/premultiplication validation lives in
//! `sow7_buffer_validation.rs`; one row each is enough here.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits, Size, Transform, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const HALF: Rect = Rect::new(0, 0, 640, 360);
const ONE: u32 = 0x1_0000;
const TILED: Modifier = Modifier(0x0100_0000_0000_0001);

// Buffers registered in every engine.
const XRGB_BUF: u32 = 1;
const ARGB_BUF: u32 = 2;
const NV12_BUF: u32 = 3;
const TILED_BUF: u32 = 4;

/// A plane accepting linear XRGB/ARGB with premultiplied blending, on
/// output 0, no scaling, rotation or plane alpha. Rows change one thing.
fn base_plane(id: u32, zpos: i32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for f in [PixelFormat::XRGB8888, PixelFormat::ARGB8888] {
        p.formats.push(FormatModifier::linear(f)).unwrap();
    }
    p
}

fn with_nv12(mut p: PlaneCaps) -> PlaneCaps {
    p.formats
        .push(FormatModifier::linear(PixelFormat::NV12))
        .unwrap();
    p
}

fn scaler(p: PlaneCaps) -> PlaneCaps {
    PlaneCaps {
        scaling: Some(ScaleLimits {
            max_upscale: 2 * ONE,
            max_downscale: 2 * ONE,
        }),
        ..p
    }
}

fn caps(planes: &[PlaneCaps], groups: &[ResourceGroup]) -> Capabilities {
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
    for g in groups {
        caps.resource_groups.push(*g).unwrap();
    }
    caps
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (id, format, modifier) in [
        (XRGB_BUF, PixelFormat::XRGB8888, Modifier::LINEAR),
        (ARGB_BUF, PixelFormat::ARGB8888, Modifier::LINEAR),
        (NV12_BUF, PixelFormat::NV12, Modifier::LINEAR),
        (TILED_BUF, PixelFormat::XRGB8888, TILED),
    ] {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: SCREEN,
                    format,
                    modifier,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn full(buffer: u32, z: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z)
}

fn at(buffer: u32, src: Rect, dst: Rect, z: i32) -> Layer {
    Layer::new(BufferId(buffer), src, dst, z)
}

fn validate(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<usize, Error> {
    engine
        .validate(&Frame {
            output: OUT,
            layers,
        })
        .map(|plan| plan.assignments().len())
}

/// What a violating frame must be refused with.
enum Refusal {
    Reasons(usize, RejectReasons),
    Error(PlanError),
}

struct Row {
    constraint: &'static str,
    caps: Capabilities,
    accepted: Vec<Layer>,
    refused: Vec<Layer>,
    expect: Refusal,
}

// One commented push per constraint reads better than a single vec![].
#[allow(clippy::vec_init_then_push)]
fn rows() -> Vec<Row> {
    let mut rows = Vec::new();

    // Plane-type constraint: a plane that cannot reach the output. The
    // second layer finds only that plane left.
    rows.push(Row {
        constraint: "plane-type: output routing",
        caps: caps(
            &[
                PlaneCaps {
                    outputs: 0,
                    ..base_plane(10, 0)
                },
                base_plane(11, 1),
            ],
            &[],
        ),
        accepted: vec![full(XRGB_BUF, 0)],
        refused: vec![full(XRGB_BUF, 0), full(ARGB_BUF, 1)],
        expect: Refusal::Reasons(1, RejectReasons::OUTPUT),
    });
    // Plane-type constraint: a full-output (primary-like) plane.
    rows.push(Row {
        constraint: "plane-type: full-output plane",
        caps: caps(
            &[PlaneCaps {
                full_output_only: true,
                kind: PlaneKind::Primary,
                ..base_plane(10, 0)
            }],
            &[],
        ),
        accepted: vec![full(XRGB_BUF, 0)],
        refused: vec![at(XRGB_BUF, FULL, HALF, 0)],
        expect: Refusal::Reasons(0, RejectReasons::FULL_OUTPUT),
    });
    // Shared scaler: one unit shared by two scaling planes.
    rows.push(Row {
        constraint: "shared scaler",
        caps: caps(
            &[scaler(base_plane(10, 0)), scaler(base_plane(11, 1))],
            &[ResourceGroup {
                consumers: LayerTraits::SCALED,
                planes: 0b11,
                capacity: 1,
            }],
        ),
        accepted: vec![at(XRGB_BUF, FULL, HALF, 0), full(ARGB_BUF, 1)],
        refused: vec![
            at(XRGB_BUF, FULL, HALF, 0),
            at(ARGB_BUF, FULL, Rect::new(640, 360, 640, 360), 1),
        ],
        expect: Refusal::Reasons(1, RejectReasons::RESOURCE),
    });
    // Scaling factor (the scaler's own limit).
    rows.push(Row {
        constraint: "scaling factor",
        caps: caps(&[scaler(base_plane(10, 0))], &[]),
        accepted: vec![at(XRGB_BUF, FULL, HALF, 0)],
        refused: vec![at(XRGB_BUF, FULL, Rect::new(0, 0, 639, 360), 0)],
        expect: Refusal::Reasons(0, RejectReasons::SCALING),
    });
    // Source-size limit.
    rows.push(Row {
        constraint: "maximum source size",
        caps: caps(
            &[PlaneCaps {
                max_source: Some(Size::new(1280, 719)),
                ..base_plane(10, 0)
            }],
            &[],
        ),
        accepted: vec![at(
            XRGB_BUF,
            Rect::new(0, 0, 1280, 719),
            Rect::new(0, 0, 1280, 719),
            0,
        )],
        refused: vec![full(XRGB_BUF, 0)],
        expect: Refusal::Reasons(0, RejectReasons::SOURCE_SIZE),
    });
    // Pixel format (YUV buffer on a plane without it).
    rows.push(Row {
        constraint: "pixel format",
        caps: caps(&[base_plane(10, 0)], &[]),
        accepted: vec![full(ARGB_BUF, 0)],
        refused: vec![full(NV12_BUF, 0)],
        expect: Refusal::Reasons(0, RejectReasons::FORMAT),
    });
    // Modifier: same format, other layout.
    rows.push(Row {
        constraint: "modifier",
        caps: caps(&[base_plane(10, 0)], &[]),
        accepted: vec![full(XRGB_BUF, 0)],
        refused: vec![full(TILED_BUF, 0)],
        expect: Refusal::Reasons(0, RejectReasons::FORMAT),
    });
    // Colour handling the core does model: the YUV class, as a resource.
    // A group consumed by YUV layers with capacity 0 stands for "this plane
    // has no YUV-to-RGB converter free".
    rows.push(Row {
        constraint: "colour handling: YUV conversion unit",
        caps: caps(
            &[with_nv12(base_plane(10, 0))],
            &[ResourceGroup {
                consumers: LayerTraits::YUV,
                planes: 1,
                capacity: 0,
            }],
        ),
        accepted: vec![full(XRGB_BUF, 0)],
        refused: vec![full(NV12_BUF, 0)],
        expect: Refusal::Reasons(0, RejectReasons::RESOURCE),
    });
    // Constant plane alpha.
    rows.push(Row {
        constraint: "alpha: constant plane alpha",
        caps: caps(&[base_plane(10, 0)], &[]),
        accepted: vec![full(XRGB_BUF, 0)],
        refused: vec![Layer {
            alpha: 0x8000,
            ..full(XRGB_BUF, 0)
        }],
        expect: Refusal::Reasons(0, RejectReasons::ALPHA),
    });
    // Premultiplication: the plane blends premultiplied only.
    rows.push(Row {
        constraint: "premultiplication",
        caps: caps(&[base_plane(10, 0)], &[]),
        accepted: vec![Layer {
            blend: BlendMode::Premultiplied,
            ..full(ARGB_BUF, 0)
        }],
        refused: vec![Layer {
            blend: BlendMode::Coverage,
            ..full(ARGB_BUF, 0)
        }],
        expect: Refusal::Reasons(0, RejectReasons::BLEND),
    });
    // Rotation: the plane rotates by 180 only.
    rows.push(Row {
        constraint: "rotation",
        caps: caps(
            &[PlaneCaps {
                transforms: Transform::Rotate180.mask(),
                ..base_plane(10, 0)
            }],
            &[],
        ),
        accepted: vec![Layer {
            transform: Transform::Rotate180,
            ..full(XRGB_BUF, 0)
        }],
        refused: vec![Layer {
            transform: Transform::FlipH,
            ..full(XRGB_BUF, 0)
        }],
        expect: Refusal::Reasons(0, RejectReasons::TRANSFORM),
    });
    // Clipping: an unscaled layer partly off the output is cut exactly; a
    // scaled one whose cut falls inside a source pixel cannot be.
    rows.push(Row {
        constraint: "clipping",
        caps: caps(&[scaler(base_plane(10, 0))], &[]),
        accepted: vec![at(XRGB_BUF, FULL, Rect::new(100, 0, 1280, 720), 0)],
        // 2x upscale of a 640x360 source placed at x = -1: the cut is half
        // a source pixel.
        refused: vec![at(XRGB_BUF, HALF, Rect::new(-1, 0, 1280, 720), 0)],
        expect: Refusal::Error(PlanError::CannotClip { layer: 0 }),
    });
    // Resource conflict: a pool limiting how many planes are enabled.
    rows.push(Row {
        constraint: "resource conflict: fetch-unit pool",
        caps: caps(
            &[base_plane(10, 0), base_plane(11, 1)],
            &[ResourceGroup {
                consumers: LayerTraits::ANY,
                planes: 0b11,
                capacity: 1,
            }],
        ),
        accepted: vec![full(XRGB_BUF, 0)],
        refused: vec![full(XRGB_BUF, 0), full(ARGB_BUF, 1)],
        expect: Refusal::Reasons(1, RejectReasons::RESOURCE),
    });
    rows
}

#[test]
fn constraint_matrix_accepts_and_refuses_each_modelled_constraint() {
    for row in rows() {
        let name = row.constraint;
        let mut e = engine(row.caps);
        let placed = validate(&mut e, &row.accepted)
            .unwrap_or_else(|err| panic!("{name}: accepted side refused: {err:?}"));
        assert_eq!(placed, row.accepted.len(), "{name}");
        let err = validate(&mut e, &row.refused)
            .expect_err(&format!("{name}: violating frame was accepted"));
        match (row.expect, err) {
            (
                Refusal::Reasons(layer, want),
                Error::Plan(PlanError::NoPlane { layer: l, reasons }),
            ) => {
                assert_eq!(l, layer, "{name}: layer");
                assert!(
                    reasons.contains(want),
                    "{name}: want {want:?}, got {reasons:?}"
                );
            }
            (Refusal::Error(want), Error::Plan(got)) => assert_eq!(got, want, "{name}"),
            (_, other) => panic!("{name}: unexpected refusal {other:?}"),
        }
        // Validation alone never touches the display.
        assert_eq!(e.backend().commit_count(), 0, "{name}");
    }
}

#[test]
fn clipping_cuts_source_and_destination_together() {
    // The accepted side of the clipping row, looked at in detail.
    let mut e = engine(caps(&[base_plane(10, 0)], &[]));
    let plan = e
        .validate(&Frame {
            output: OUT,
            layers: &[at(XRGB_BUF, FULL, Rect::new(100, 0, 1280, 720), 0)],
        })
        .unwrap();
    let a = plan.assignments()[0];
    assert_eq!(a.source, Rect::new(0, 0, 1180, 720));
    assert_eq!(a.destination, Rect::new(100, 0, 1180, 720));
}

#[test]
fn plane_kind_is_informational_not_a_constraint() {
    // Found: `PlaneKind` does not influence planning. A cursor-kind plane
    // with full capabilities takes a full-screen layer; what makes a plane
    // behave like a primary or cursor plane is expressed through
    // `full_output_only`, `max_source`, formats and the output mask.
    for kind in [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Cursor] {
        let mut e = engine(caps(
            &[PlaneCaps {
                kind,
                ..base_plane(10, 0)
            }],
            &[],
        ));
        assert_eq!(validate(&mut e, &[full(XRGB_BUF, 0)]), Ok(1), "{kind:?}");
    }
}

// ---- constraints the core does not model: left to the backend check ----

fn is_backend_rejected(r: Result<usize, Error>) -> bool {
    matches!(r, Err(Error::Plan(PlanError::BackendRejected { .. })))
}

#[test]
fn alignment_is_left_to_the_backend_check() {
    // Found: the core knows no alignment (no pitch, offset or position
    // granularity in `PlaneCaps`). An odd destination x passes the capability
    // model; a backend that needs even x says so through the check.
    let src = Rect::new(0, 0, 640, 360);
    let odd = at(XRGB_BUF, src, Rect::new(1, 0, 640, 360), 0);
    let even = at(XRGB_BUF, src, Rect::new(2, 0, 640, 360), 0);
    let mut e = engine(caps(&[base_plane(10, 0)], &[]));
    assert_eq!(validate(&mut e, &[odd]), Ok(1), "core accepts odd x");

    e.backend_mut().set_check_hook(|frame, _| {
        frame
            .layers
            .iter()
            .all(|l| l.destination.x % 2 == 0 && l.destination.width % 2 == 0)
    });
    assert_eq!(validate(&mut e, &[even]), Ok(1));
    assert!(is_backend_rejected(validate(&mut e, &[odd])));
}

#[test]
fn colour_space_and_range_are_left_to_the_backend_check() {
    // Found: `Layer` and `BufferInfo` carry no colour space, range or
    // transfer function; the only colour fact the core sees is "YUV or not"
    // (the YUV row above). A backend whose converter's colour matrix is only
    // programmed for one plane enforces that through the check, which sees
    // the plan.
    let mut e = engine(caps(
        &[with_nv12(base_plane(10, 0)), with_nv12(base_plane(11, 1))],
        &[],
    ));
    let frame = [full(NV12_BUF, 0)];
    let plane_of = |e: &mut Engine<FakeBackend>| {
        e.validate(&Frame {
            output: OUT,
            layers: &frame,
        })
        .map(|p| p.assignments()[0].plane.0)
    };
    assert_eq!(plane_of(&mut e), Ok(10), "core takes the first plane");

    // Only plane 11 has the converter set up for the layer's colour space.
    e.backend_mut()
        .set_check_hook(|_, plan| plan.assignments().iter().all(|a| a.plane.0 == 11));
    assert_eq!(plane_of(&mut e), Ok(11), "search moved on to plane 11");

    // With no plane acceptable the frame is refused, not weakened.
    e.backend_mut().set_check_hook(|_, _| false);
    assert!(is_backend_rejected(validate(&mut e, &frame)));
}

#[test]
fn bandwidth_is_left_to_the_backend_check() {
    // Found: no bandwidth or clock budget in `Capabilities`. Two full-screen
    // layers pass; a backend with a fetch budget per frame refuses the sum.
    let mut e = engine(caps(&[base_plane(10, 0), base_plane(11, 1)], &[]));
    let frame = [full(XRGB_BUF, 0), full(ARGB_BUF, 1)];
    assert_eq!(validate(&mut e, &frame), Ok(2), "core accepts both");

    let budget = 1280u64 * 720 * 3 / 2;
    e.backend_mut().set_check_hook(move |frame, _| {
        let fetched: u64 = frame
            .layers
            .iter()
            .map(|l| l.source.width as u64 * l.source.height as u64)
            .sum();
        fetched <= budget
    });
    assert!(is_backend_rejected(validate(&mut e, &frame)));
    assert_eq!(validate(&mut e, &frame[..1]), Ok(1), "one layer fits");
}
