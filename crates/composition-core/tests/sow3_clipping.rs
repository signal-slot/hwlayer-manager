//! SoW §3.1 bullet 1: source/destination rectangles and clipping in the core
//! data model. Host test of `composition_core::planner::plan`, which needs no
//! backend; nothing here was observed on a board.
//!
//! Defined behaviour, read from `planner.rs` (`plan_into`, `clip_to_output`):
//!
//! - an empty source, or one not inside the buffer, is `InvalidSource`
//!   (checked first); an empty destination is `InvalidDestination`;
//! - a destination reaching beyond the output is clipped, and the source is
//!   cropped in proportion, when the cut maps to whole source pixels and the
//!   transform is Normal, FlipH or FlipV; otherwise `CannotClip`;
//! - a destination fully outside the output is not an error: the layer takes
//!   no plane and the plan has no assignment for it;
//! - capability checks (scaling, `max_source`) see the clipped layer.
//!
//! Gaps (current behaviour asserted, no decision taken here):
//!
//! - gap: an empty destination is `InvalidDestination` even when it would be
//!   invisible (far outside the output); owner decision.
//! - gap: a rotated layer that overhangs the output is `CannotClip` even
//!   when the plane supports the rotation; owner decision (needs the
//!   hardware's rotation convention, see the comment in `clip_to_output`).
//! - gap: an overhang that would need a fractional source pixel is refused
//!   (`CannotClip`), never rounded; owner decision.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, ScaleLimits, Size, Transform, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FORMAT: PixelFormat = PixelFormat::XRGB8888;

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

/// Buffer 1 of the given size.
fn buffers(width: u32, height: u32) -> Buffers {
    Buffers(vec![(
        BufferId(1),
        BufferInfo {
            size: Size::new(width, height),
            format: FORMAT,
            modifier: Modifier::LINEAR,
        },
    )])
}

/// One output, one plane that takes XRGB, flips and rotates, scales by up to
/// `scale` (16.16) either way if given; `max_source` as given.
fn caps_with(scale: Option<u32>, max_source: Option<Size>) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut p = PlaneCaps {
        id: PlaneId(0),
        kind: PlaneKind::Primary,
        outputs: 1,
        scaling: scale.map(|s| ScaleLimits {
            max_upscale: s,
            max_downscale: s,
        }),
        max_source,
        plane_alpha: false,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask()
            | Transform::FlipH.mask()
            | Transform::FlipV.mask()
            | Transform::Rotate90.mask(),
        zpos: Zpos::Fixed(0),
        full_output_only: false,
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(FORMAT)).unwrap();
    c.planes.push(p).unwrap();
    c
}

fn caps(scaling: bool, max_source: Option<Size>) -> Capabilities {
    caps_with(scaling.then_some(2 << 16), max_source)
}

fn layer(source: Rect, destination: Rect) -> Layer {
    Layer::new(BufferId(1), source, destination, 0)
}

type Placed = Result<Option<(Rect, Rect)>, PlanError>;

/// Plans one layer, returning its (source, destination) as assigned, or
/// `None` when the plan has no assignment.
fn run(l: Layer, b: &Buffers, c: &Capabilities) -> Placed {
    let layers = [l];
    let p = plan(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        c,
        b,
    )?;
    Ok(p.assignments().first().map(|a| (a.source, a.destination)))
}

fn rejected_for(r: Placed, reason: RejectReasons) -> bool {
    matches!(r, Err(PlanError::NoPlane { reasons, .. }) if reasons.contains(reason))
}

#[test]
fn overhang_is_clipped_and_source_cropped_proportionally() {
    let b = buffers(1000, 1000);
    let c = caps(false, None);
    let src = Rect::new(0, 0, 400, 300);
    // Unscaled: top-left overhang of 100x50.
    assert_eq!(
        run(layer(src, Rect::new(-100, -50, 400, 300)), &b, &c),
        Ok(Some((
            Rect::new(100, 50, 300, 250),
            Rect::new(0, 0, 300, 250)
        )))
    );
    // Bottom-right overhang of 20x30 on a source with an origin.
    let src = Rect::new(10, 20, 400, 300);
    assert_eq!(
        run(layer(src, Rect::new(1540, 810, 400, 300)), &b, &c),
        Ok(Some((
            Rect::new(10, 20, 380, 270),
            Rect::new(1540, 810, 380, 270)
        )))
    );
    // Overhang on all four sides: a 2200x1300 layer on the 1920x1080 screen.
    let b = buffers(2200, 1300);
    let src = Rect::new(0, 0, 2200, 1300);
    assert_eq!(
        run(layer(src, Rect::new(-100, -100, 2200, 1300)), &b, &c),
        Ok(Some((
            Rect::new(100, 100, 1920, 1080),
            Rect::new(0, 0, 1920, 1080)
        )))
    );
    // Touching the edges exactly is not an overhang: source untouched.
    let src = Rect::new(0, 0, 1920, 1080);
    let b = buffers(1920, 1080);
    assert_eq!(
        run(layer(src, Rect::new(0, 0, 1920, 1080)), &b, &c),
        Ok(Some((src, src)))
    );
}

#[test]
fn clipping_a_scaled_layer_keeps_the_ratio() {
    let b = buffers(1000, 1000);
    let c = caps(true, None);
    // 2x upscale, 100 destination pixels cut = 50 source pixels.
    assert_eq!(
        run(
            layer(Rect::new(0, 0, 400, 300), Rect::new(-100, 0, 800, 600)),
            &b,
            &c
        ),
        Ok(Some((
            Rect::new(50, 0, 350, 300),
            Rect::new(0, 0, 700, 600)
        )))
    );
    // 2x downscale, 1:1 vertically; cut on the right.
    assert_eq!(
        run(
            layer(Rect::new(0, 0, 800, 300), Rect::new(1720, 0, 400, 300)),
            &b,
            &c
        ),
        Ok(Some((
            Rect::new(0, 0, 400, 300),
            Rect::new(1720, 0, 200, 300)
        )))
    );
    // gap: a cut that needs a fractional source pixel is refused, not
    // rounded; owner decision.
    assert_eq!(
        run(
            layer(Rect::new(0, 0, 400, 300), Rect::new(-101, 0, 800, 600)),
            &b,
            &c
        ),
        Err(PlanError::CannotClip { layer: 0 })
    );
}

#[test]
fn flips_crop_the_opposite_source_edge_and_rotation_is_not_clipped() {
    let b = buffers(1000, 1000);
    let c = caps(false, None);
    let mut l = layer(Rect::new(0, 0, 400, 300), Rect::new(-100, 0, 400, 300));
    l.transform = Transform::FlipH;
    assert_eq!(
        run(l, &b, &c),
        Ok(Some((Rect::new(0, 0, 300, 300), Rect::new(0, 0, 300, 300))))
    );
    let mut l = layer(Rect::new(0, 0, 400, 300), Rect::new(0, -100, 400, 300));
    l.transform = Transform::FlipV;
    assert_eq!(
        run(l, &b, &c),
        Ok(Some((Rect::new(0, 0, 400, 200), Rect::new(0, 0, 400, 200))))
    );
    // gap: rotated and overhanging is refused even though the plane lists
    // Rotate90; owner decision.
    let mut l = layer(Rect::new(0, 0, 300, 400), Rect::new(-100, 0, 400, 300));
    l.transform = Transform::Rotate90;
    assert_eq!(run(l, &b, &c), Err(PlanError::CannotClip { layer: 0 }));
    // Rotated and fully inside is planned (axes swapped, so unscaled).
    let mut l = layer(Rect::new(0, 0, 300, 400), Rect::new(0, 0, 400, 300));
    l.transform = Transform::Rotate90;
    assert!(run(l, &b, &c).unwrap().is_some());
}

#[test]
fn destination_fully_outside_takes_no_plane() {
    let b = buffers(1000, 1000);
    let c = caps(false, None);
    let src = Rect::new(0, 0, 400, 300);
    for dest in [
        Rect::new(1920, 0, 400, 300), // touches the right edge
        Rect::new(0, 1080, 400, 300), // touches the bottom edge
        Rect::new(-400, 0, 400, 300), // touches the left edge
        Rect::new(0, -300, 400, 300), // touches the top edge
        Rect::new(-5000, -5000, 10, 10),
        Rect::new(5000, 5000, 10, 10),
    ] {
        assert_eq!(run(layer(src, dest), &b, &c), Ok(None), "{dest:?}");
    }
    // The frame is still valid and the plan is a real one with no layer.
    let layers = [layer(src, Rect::new(1920, 0, 400, 300))];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let p = plan(&frame, &c, &b).unwrap();
    assert!(p.assignments().is_empty());
    assert!(p.matches(&frame));
    // Invisible layers are still validated: a bad source is an error.
    assert_eq!(
        run(
            layer(Rect::new(0, 0, 0, 5), Rect::new(5000, 0, 10, 10)),
            &b,
            &c
        ),
        Err(PlanError::InvalidSource { layer: 0 })
    );
}

#[test]
fn zero_size_and_negative_origin_rectangles() {
    let b = buffers(1000, 1000);
    let c = caps(false, None);
    let ok = Rect::new(0, 0, 100, 100);
    for zero in [
        Rect::new(0, 0, 0, 100),
        Rect::new(0, 0, 100, 0),
        Rect::new(0, 0, 0, 0),
    ] {
        assert_eq!(
            run(layer(zero, ok), &b, &c),
            Err(PlanError::InvalidSource { layer: 0 })
        );
        assert_eq!(
            run(layer(ok, zero), &b, &c),
            Err(PlanError::InvalidDestination { layer: 0 })
        );
    }
    // Source is checked before destination.
    assert_eq!(
        run(layer(Rect::new(0, 0, 0, 0), Rect::new(0, 0, 0, 0)), &b, &c),
        Err(PlanError::InvalidSource { layer: 0 })
    );
    // gap: an empty destination is an error even where it would be
    // invisible; owner decision.
    assert_eq!(
        run(layer(ok, Rect::new(-9000, 0, 0, 5)), &b, &c),
        Err(PlanError::InvalidDestination { layer: 0 })
    );
    // Negative destination origin, partly visible after the clip.
    assert_eq!(
        run(layer(ok, Rect::new(-40, -60, 100, 100)), &b, &c),
        Ok(Some((Rect::new(40, 60, 60, 40), Rect::new(0, 0, 60, 40))))
    );
    // Negative destination origin that ends exactly at 0: invisible.
    assert_eq!(
        run(layer(ok, Rect::new(-100, -100, 100, 100)), &b, &c),
        Ok(None)
    );
    // A negative source origin is outside the buffer.
    assert_eq!(
        run(layer(Rect::new(-1, 0, 100, 100), ok), &b, &c),
        Err(PlanError::InvalidSource { layer: 0 })
    );
    assert_eq!(
        run(layer(Rect::new(0, i32::MIN, 100, 100), ok), &b, &c),
        Err(PlanError::InvalidSource { layer: 0 })
    );
}

#[test]
fn source_outside_the_buffer_is_refused() {
    let b = buffers(640, 480);
    let c = caps(false, None);
    let d = Rect::new(0, 0, 100, 100);
    // Exactly the buffer is fine.
    assert!(run(
        layer(Rect::new(0, 0, 640, 480), Rect::new(0, 0, 640, 480)),
        &b,
        &c
    )
    .is_ok());
    for src in [
        Rect::new(0, 0, 641, 480), // one pixel too wide
        Rect::new(0, 0, 640, 481), // one pixel too high
        Rect::new(1, 0, 640, 480), // shifted off the right edge
        Rect::new(0, 1, 640, 480), // shifted off the bottom edge
        Rect::new(640, 0, 1, 1),   // starts at the edge
        Rect::new(10_000, 10_000, 1, 1),
    ] {
        assert_eq!(
            run(layer(src, d), &b, &c),
            Err(PlanError::InvalidSource { layer: 0 }),
            "{src:?}"
        );
    }
    // The source is checked against the whole buffer even when the layer is
    // invisible.
    assert_eq!(
        run(
            layer(Rect::new(600, 0, 100, 10), Rect::new(-500, 0, 100, 10)),
            &b,
            &c
        ),
        Err(PlanError::InvalidSource { layer: 0 })
    );
    // Unknown buffer is a separate error.
    let l = Layer::new(BufferId(9), Rect::new(0, 0, 1, 1), d, 0);
    assert_eq!(
        run(l, &b, &c),
        Err(PlanError::UnknownBuffer {
            layer: 0,
            buffer: BufferId(9)
        })
    );
}

#[test]
fn integer_extremes_do_not_overflow_or_panic() {
    let huge = buffers(u32::MAX, u32::MAX);
    let c = caps(false, None);
    let tiny = Rect::new(0, 0, 1, 1);

    // Destinations whose far edge does not fit i32/u32 arithmetic but which
    // are outside the screen: invisible, not wrapped into it.
    for dest in [
        Rect::new(i32::MAX, i32::MAX, u32::MAX, u32::MAX),
        Rect::new(i32::MAX, 0, 1, 1),
        Rect::new(0, i32::MAX, u32::MAX, 1),
        Rect::new(i32::MIN, i32::MIN, 1, 1),
        Rect::new(i32::MIN, 0, 1, u32::MAX),
    ] {
        assert_eq!(run(layer(tiny, dest), &huge, &c), Ok(None), "{dest:?}");
    }

    // Spans the whole i32 range and covers the screen. A 1x1 source cannot
    // be cut at a whole pixel, so it is refused (no wrap, no panic).
    let dest = Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX);
    assert_eq!(
        run(layer(tiny, dest), &huge, &c),
        Err(PlanError::CannotClip { layer: 0 })
    );
    // A source as large as the destination: the cut maps 1:1 but the source
    // offset (2^31) does not fit an i32 origin, so the clip is refused.
    let full = Rect::new(0, 0, u32::MAX, u32::MAX);
    assert_eq!(
        run(layer(full, dest), &huge, &c),
        Err(PlanError::CannotClip { layer: 0 })
    );

    // Source origin plus offset would pass i32::MAX.
    let near = Rect::new(i32::MAX - 2, 0, 10, 10);
    assert_eq!(
        run(layer(near, Rect::new(-5, 0, 10, 10)), &huge, &c),
        Err(PlanError::CannotClip { layer: 0 })
    );
    // ... but a cut that stays in range is clipped.
    assert_eq!(
        run(layer(near, Rect::new(-2, 0, 10, 10)), &huge, &c),
        Ok(Some((
            Rect::new(i32::MAX, 0, 8, 10),
            Rect::new(0, 0, 8, 10)
        )))
    );
    // Source rectangles whose far edge does not fit are refused up front.
    for src in [
        Rect::new(i32::MAX, i32::MAX, u32::MAX, u32::MAX),
        Rect::new(i32::MIN, 0, u32::MAX, 1),
    ] {
        assert_eq!(
            run(layer(src, tiny), &huge, &c),
            Err(PlanError::InvalidSource { layer: 0 }),
            "{src:?}"
        );
    }
    // The largest legal source and the largest scale factors: the limit
    // check is in u64 and rejects (or accepts) instead of overflowing.
    let big = Rect::new(0, 0, u32::MAX, u32::MAX);
    assert!(rejected_for(
        run(layer(big, Rect::new(0, 0, 1, 1)), &huge, &caps(true, None)),
        RejectReasons::SCALING
    ));
    let max_scale = caps_with(Some(u32::MAX), None);
    assert!(rejected_for(
        run(layer(big, Rect::new(0, 0, 1, 1)), &huge, &max_scale),
        RejectReasons::SCALING
    ));
    assert!(run(layer(tiny, Rect::new(0, 0, 1920, 1080)), &huge, &max_scale).is_ok());
    // z_order extremes are only ordering keys.
    let layers = [
        Layer::new(BufferId(1), tiny, Rect::new(0, 0, 1, 1), i32::MIN),
        Layer::new(BufferId(1), tiny, Rect::new(5000, 0, 1, 1), i32::MAX),
    ];
    assert!(plan(
        &Frame {
            output: OUT,
            layers: &layers
        },
        &c,
        &huge
    )
    .is_ok());
}

#[test]
fn crop_and_scale_at_the_capability_limits() {
    let b = buffers(2000, 2000);
    let c = caps(true, None);
    // Exactly 2x up and 2x down are accepted, with and without a clip.
    let up = |x| layer(Rect::new(0, 0, 400, 300), Rect::new(x, 0, 800, 600));
    let down = |x| layer(Rect::new(0, 0, 800, 600), Rect::new(x, 0, 400, 300));
    assert!(matches!(run(up(0), &b, &c), Ok(Some(_))));
    assert!(matches!(run(up(-100), &b, &c), Ok(Some(_))));
    assert!(matches!(run(down(0), &b, &c), Ok(Some(_))));
    assert!(matches!(run(down(1720), &b, &c), Ok(Some(_))));
    // One destination pixel past the limit is rejected. An exact clip keeps
    // the ratio, so it cannot rescue the layer.
    let over_up = |x| layer(Rect::new(0, 0, 400, 300), Rect::new(x, 0, 802, 600));
    assert!(rejected_for(
        run(over_up(0), &b, &c),
        RejectReasons::SCALING
    ));
    // Exact clip of an over-limit layer (804/400 = 2.01; 201 cut = 100
    // source pixels) is still over the limit.
    let over_clipped = layer(Rect::new(0, 0, 400, 300), Rect::new(-201, 0, 804, 600));
    assert!(rejected_for(
        run(over_clipped, &b, &c),
        RejectReasons::SCALING
    ));
    let over_down = layer(Rect::new(0, 0, 800, 600), Rect::new(0, 0, 399, 300));
    assert!(rejected_for(run(over_down, &b, &c), RejectReasons::SCALING));
    // 802 wide from 400 cut by 1 would need 0.4988 source pixels: refused as
    // a clip before the capability is looked at.
    assert_eq!(
        run(over_up(-1), &b, &c),
        Err(PlanError::CannotClip { layer: 0 })
    );
    // Scaling on one axis only, at the limit, clip on the other axis.
    assert!(matches!(
        run(
            layer(Rect::new(0, 0, 400, 300), Rect::new(0, -50, 800, 300)),
            &b,
            &c
        ),
        Ok(Some(_))
    ));
    // No scaler at all: any size change is rejected, a pure crop is not.
    let none = caps(false, None);
    assert!(rejected_for(run(up(0), &b, &none), RejectReasons::SCALING));
    assert!(matches!(
        run(
            layer(Rect::new(0, 0, 400, 300), Rect::new(-100, 0, 400, 300)),
            &b,
            &none
        ),
        Ok(Some(_))
    ));
}

#[test]
fn max_source_is_checked_on_the_clipped_source() {
    let b = buffers(2000, 2000);
    let c = caps(false, Some(Size::new(300, 300)));
    let src = Rect::new(0, 0, 400, 300);
    // 400 wide exceeds the plane's 300 ...
    assert!(rejected_for(
        run(layer(src, Rect::new(0, 0, 400, 300)), &b, &c),
        RejectReasons::SOURCE_SIZE
    ));
    // ... but the visible 300 after the clip fits: the clip helps here.
    assert_eq!(
        run(layer(src, Rect::new(-100, 0, 400, 300)), &b, &c),
        Ok(Some((
            Rect::new(100, 0, 300, 300),
            Rect::new(0, 0, 300, 300)
        )))
    );
    // Exactly at the limit is accepted.
    assert!(matches!(
        run(
            layer(Rect::new(0, 0, 300, 300), Rect::new(0, 0, 300, 300)),
            &b,
            &c
        ),
        Ok(Some(_))
    ));
}
