//! SoW §6.1 / §6.3: input validation and fixed-capacity limits of the core,
//! at the boundary, through the public API only.
//!
//! Behaviour as found (no defect turned up, so no core change):
//! - `MAX_LAYERS` layers on `MAX_PLANES` planes plan fine; `MAX_LAYERS + 1`
//!   layers fail with `PlanError::TooManyLayers { count }` (the documented
//!   limit error; `LimitExceeded` is reserved for `SearchLimits`). The check
//!   comes before any buffer lookup, and nothing is truncated.
//! - More layers than attachable planes (below the layer limit) fail with
//!   `NoPlane` naming `IN_USE`, never a silent drop.
//! - `FixedVec` for outputs/planes at `MAX_OUTPUTS`/`MAX_PLANES` accepts the
//!   last element and refuses the next with `CapacityError`; nothing is
//!   overwritten.
//! - An empty frame plans to an empty plan (it blanks the output).
//! - Empty/outside source -> `InvalidSource`; empty destination ->
//!   `InvalidDestination`; destination fully off the output is accepted and
//!   dropped from the plan (not an error); partly off with a clippable
//!   mapping is clipped; a rotated layer partly off -> `CannotClip`.
//!   Validation of a layer happens in frame order, first failure wins.

use composition_core::limits::{MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES};
use composition_core::planner::{plan, plan_with};
use composition_core::{
    BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer, OutputCaps,
    OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons,
    SearchLimits, Size, Transform, Verdict, Zpos,
};

const OUT: Size = Size::new(64, 64);
const BUF: Size = Size::new(16, 16);

struct Buffers;
impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        // Every id below 1000 is registered.
        (buffer.0 < 1000).then(|| BufferInfo {
            size: BUF,
            format: PixelFormat::XRGB8888,
            ..BufferInfo::default()
        })
    }
}

fn plane(id: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 63 },
        ..PlaneCaps::default()
    };
    p.formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    p
}

fn output(id: u32) -> OutputCaps {
    OutputCaps {
        id: OutputId(id),
        size: OUT,
        refresh_mhz: 60_000,
    }
}

fn caps(planes: usize) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs.push(output(0)).unwrap();
    for i in 0..planes {
        c.planes.push(plane(i as u32)).unwrap();
    }
    c
}

fn layer(i: usize) -> Layer {
    Layer::new(
        BufferId(i as u32),
        Rect::new(0, 0, 16, 16),
        Rect::new((i as i32 % 4) * 16, (i as i32 / 4) * 16, 16, 16),
        i as i32,
    )
}

fn layers(n: usize) -> Vec<Layer> {
    (0..n).map(layer).collect()
}

fn frame(l: &[Layer]) -> Frame<'_> {
    Frame {
        output: OutputId(0),
        layers: l,
    }
}

#[test]
fn layers_at_the_limit_plan_and_none_is_dropped() {
    let c = caps(MAX_PLANES);
    let l = layers(MAX_LAYERS);
    let p = plan(&frame(&l), &c, &Buffers).expect("N layers on N planes");
    assert_eq!(p.assignments().len(), MAX_LAYERS);
    let mut seen: Vec<usize> = p.assignments().iter().map(|a| a.layer).collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..MAX_LAYERS).collect::<Vec<_>>());
    let mut planes: Vec<u32> = p.assignments().iter().map(|a| a.plane.0).collect();
    planes.sort_unstable();
    planes.dedup();
    assert_eq!(planes.len(), MAX_LAYERS, "one plane per layer");
}

#[test]
fn one_layer_over_the_limit_is_the_limit_error() {
    let c = caps(MAX_PLANES);
    let l = layers(MAX_LAYERS + 1);
    let expected = Err(PlanError::TooManyLayers {
        count: MAX_LAYERS + 1,
    });
    assert_eq!(plan(&frame(&l), &c, &Buffers), expected);
    // Also with a backend check and generous search limits: never reached.
    let mut asked = false;
    let r = plan_with(
        &frame(&l),
        &c,
        &Buffers,
        SearchLimits {
            steps: u32::MAX,
            backend_checks: u32::MAX,
        },
        |_| {
            asked = true;
            Verdict::Accept
        },
    );
    assert_eq!(r, expected);
    assert!(!asked);
}

#[test]
fn layer_limit_is_checked_before_layer_contents() {
    // Layer 0 is invalid and the frame is too large: the size error wins.
    let c = caps(MAX_PLANES);
    let mut l = layers(MAX_LAYERS + 1);
    l[0].buffer = BufferId(5000);
    assert!(matches!(
        plan(&frame(&l), &c, &Buffers),
        Err(PlanError::TooManyLayers { .. })
    ));
}

#[test]
fn far_over_the_limit_does_not_panic() {
    let c = caps(MAX_PLANES);
    let l = layers(10 * MAX_LAYERS);
    assert_eq!(
        plan(&frame(&l), &c, &Buffers),
        Err(PlanError::TooManyLayers {
            count: 10 * MAX_LAYERS
        })
    );
}

#[test]
fn layers_beyond_planes_fail_with_in_use_not_a_drop() {
    for planes in [0usize, 1, 3, MAX_PLANES - 1] {
        let c = caps(planes);
        let l = layers(planes + 1);
        match plan(&frame(&l), &c, &Buffers) {
            Err(PlanError::NoPlane { reasons, .. }) => {
                assert!(reasons.contains(RejectReasons::IN_USE));
            }
            other => panic!("{planes} planes, {} layers: {other:?}", planes + 1),
        }
        // And exactly as many layers as planes succeeds.
        if planes > 0 {
            let l = layers(planes);
            let p = plan(&frame(&l), &c, &Buffers).unwrap();
            assert_eq!(p.assignments().len(), planes);
        }
    }
}

#[test]
fn plane_and_output_tables_refuse_the_next_element() {
    let mut c = Capabilities::default();
    for i in 0..MAX_PLANES {
        c.planes.push(plane(i as u32)).expect("up to N");
    }
    assert!(c.planes.push(plane(99)).is_err(), "N+1 planes");
    assert_eq!(c.planes.as_slice().len(), MAX_PLANES);
    assert_eq!(
        c.planes.as_slice()[MAX_PLANES - 1].id,
        PlaneId(MAX_PLANES as u32 - 1)
    );

    for i in 0..MAX_OUTPUTS {
        c.outputs.push(output(i as u32)).expect("up to N");
    }
    assert!(c.outputs.push(output(99)).is_err(), "N+1 outputs");
    assert_eq!(c.outputs.as_slice().len(), MAX_OUTPUTS);
    // The last output is addressable and an unregistered one is unknown.
    assert_eq!(
        c.output_index(OutputId(MAX_OUTPUTS as u32 - 1)),
        Some(MAX_OUTPUTS - 1)
    );
    assert_eq!(c.output_index(OutputId(99)), None);
    let l = layers(1);
    let f = Frame {
        output: OutputId(99),
        layers: &l,
    };
    assert_eq!(
        plan(&f, &c, &Buffers),
        Err(PlanError::UnknownOutput(OutputId(99)))
    );
}

#[test]
fn planning_on_the_last_output_works() {
    let mut c = Capabilities::default();
    for i in 0..MAX_OUTPUTS {
        c.outputs.push(output(i as u32)).unwrap();
    }
    let last = MAX_OUTPUTS - 1;
    let mut p = plane(0);
    p.outputs = 1 << last;
    c.planes.push(p).unwrap();
    let l = layers(1);
    let f = |o: usize| Frame {
        output: OutputId(o as u32),
        layers: &l,
    };
    assert_eq!(plan(&f(last), &c, &Buffers).unwrap().assignments().len(), 1);
    // The plane cannot reach output 0.
    assert!(matches!(
        plan(&f(0), &c, &Buffers),
        Err(PlanError::NoPlane { .. })
    ));
}

#[test]
fn empty_frame_plans_to_an_empty_plan() {
    for planes in [0usize, 1, MAX_PLANES] {
        let c = caps(planes);
        let p = plan(&frame(&[]), &c, &Buffers).expect("blanking frame");
        assert!(p.assignments().is_empty());
        assert_eq!(p.output(), OutputId(0));
    }
}

#[test]
fn empty_or_outside_source_is_invalid_source() {
    let c = caps(2);
    let bad = [
        Rect::new(0, 0, 0, 16),
        Rect::new(0, 0, 16, 0),
        Rect::new(-1, 0, 16, 16),
        Rect::new(0, -1, 16, 16),
        Rect::new(1, 0, 16, 16),
        Rect::new(0, 1, 16, 16),
        Rect::new(0, 0, 17, 16),
        Rect::new(0, 0, 16, 17),
        Rect::new(i32::MAX, 0, 16, 16),
        Rect::new(0, 0, u32::MAX, u32::MAX),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
    ];
    for src in bad {
        let mut l = layers(2);
        l[1].source = src;
        assert_eq!(
            plan(&frame(&l), &c, &Buffers),
            Err(PlanError::InvalidSource { layer: 1 }),
            "{src:?}"
        );
    }
    // The whole buffer and a one-pixel corner are fine.
    for src in [Rect::new(0, 0, 16, 16), Rect::new(15, 15, 1, 1)] {
        let mut l = layers(1);
        l[0].source = src;
        l[0].destination = Rect::new(0, 0, src.width, src.height);
        assert!(plan(&frame(&l), &c, &Buffers).is_ok(), "{src:?}");
    }
}

#[test]
fn empty_destination_is_invalid_destination() {
    let c = caps(2);
    for dst in [
        Rect::new(0, 0, 0, 16),
        Rect::new(5, 5, 16, 0),
        Rect::new(0, 0, 0, 0),
    ] {
        let mut l = layers(1);
        l[0].destination = dst;
        assert_eq!(
            plan(&frame(&l), &c, &Buffers),
            Err(PlanError::InvalidDestination { layer: 0 }),
            "{dst:?}"
        );
    }
}

#[test]
fn first_failing_layer_in_frame_order_wins() {
    let c = caps(4);
    let mut l = layers(3);
    l[2].buffer = BufferId(4000);
    l[1].source = Rect::new(0, 0, 0, 0);
    assert_eq!(
        plan(&frame(&l), &c, &Buffers),
        Err(PlanError::InvalidSource { layer: 1 })
    );
    l[1].source = Rect::new(0, 0, 16, 16);
    assert_eq!(
        plan(&frame(&l), &c, &Buffers),
        Err(PlanError::UnknownBuffer {
            layer: 2,
            buffer: BufferId(4000)
        })
    );
}

#[test]
fn destination_outside_the_output_is_dropped_or_clipped_never_panics() {
    let c = caps(2);
    let off = [
        Rect::new(64, 0, 16, 16),
        Rect::new(0, 64, 16, 16),
        Rect::new(-16, 0, 16, 16),
        Rect::new(0, -16, 16, 16),
        Rect::new(i32::MAX, i32::MAX, u32::MAX, u32::MAX),
        Rect::new(i32::MIN, i32::MIN, 1, 1),
    ];
    for dst in off {
        let mut l = layers(1);
        l[0].destination = dst;
        let p = plan(&frame(&l), &c, &Buffers).expect("invisible layer");
        assert!(p.assignments().is_empty(), "{dst:?} is not shown");
    }
    // Partly off, 1:1 scale: clipped to the output, source cut to match.
    let mut l = layers(1);
    l[0].destination = Rect::new(56, 56, 16, 16);
    let p = plan(&frame(&l), &c, &Buffers).expect("clippable");
    let a = p.assignments()[0];
    assert_eq!(a.destination, Rect::new(56, 56, 8, 8));
    assert_eq!(a.source, Rect::new(0, 0, 8, 8));
    // Partly off but rotated: refused explicitly, not mis-clipped.
    l[0].transform = Transform::Rotate90;
    assert_eq!(
        plan(&frame(&l), &c, &Buffers),
        Err(PlanError::CannotClip { layer: 0 })
    );
}

#[test]
fn search_limit_error_is_distinct_from_the_layer_limit() {
    // A legal frame with a zero step budget is `LimitExceeded`, not a
    // layer-count error: the two limits do not blur.
    let c = caps(2);
    let l = layers(2);
    let r = plan_with(
        &frame(&l),
        &c,
        &Buffers,
        SearchLimits {
            steps: 0,
            backend_checks: 32,
        },
        |_| Verdict::Accept,
    );
    assert_eq!(r, Err(PlanError::LimitExceeded));
}
