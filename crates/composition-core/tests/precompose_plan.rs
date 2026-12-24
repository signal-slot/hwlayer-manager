//! Planning side of pre-composition (`docs/precomposition-design.md`, §3 and
//! §4): the engine-writable flag, the compose mask of `validate_with`, the
//! conditions of §4.2, the search order of §4.3 and `Plan::composition`.
//!
//! Host tests of the core's planner only. Nothing is blended or committed
//! here (the commit side is in `composition-fake/tests/precompose_adversarial.rs`),
//! and nothing here is a hardware result.

use composition_core::backend::{BackendError, BackendEvent, DisplayBackend};
use composition_core::limits::MAX_LAYERS;
use composition_core::planner::{plan_with, plan_with_mask};
use composition_core::{
    BlendError, BlendMode, BlendSource, BufferFlags, BufferId, BufferInfo, BufferLookup,
    BufferState, Capabilities, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, ScaleLimits, SearchLimits, Size, SubmissionId, Transform, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const W: u32 = 640;
const H: u32 = 480;
const FULL: Rect = Rect::new(0, 0, W, H);
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

struct Buffers(Vec<(BufferId, BufferInfo, BufferFlags)>);

impl Buffers {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn add(mut self, id: u32, size: Size, format: PixelFormat, flags: BufferFlags) -> Self {
        let info = BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        };
        self.0.push((BufferId(id), info, flags));
        self
    }

    /// A full-output buffer.
    fn full(self, id: u32, format: PixelFormat, flags: BufferFlags) -> Self {
        self.add(id, Size::new(W, H), format, flags)
    }
}

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|e| e.0 == buffer).map(|e| e.1)
    }

    fn buffer_flags(&self, buffer: BufferId) -> BufferFlags {
        self.0
            .iter()
            .find(|e| e.0 == buffer)
            .map_or(BufferFlags::NONE, |e| e.2)
    }
}

const WRITABLE: BufferFlags = BufferFlags::ENGINE_WRITABLE;
const NONE: BufferFlags = BufferFlags::NONE;

fn plane(id: u32, z: i32, scaler: bool) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Fixed(z),
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        plane_alpha: true,
        transforms: Transform::FlipH.mask() | Transform::Rotate180.mask(),
        ..PlaneCaps::default()
    };
    if scaler {
        caps.scaling = Some(ScaleLimits {
            max_upscale: 8 << 16,
            max_downscale: 8 << 16,
        });
    }
    for format in [XRGB, ARGB, PixelFormat::RGB565, PixelFormat::NV12] {
        caps.formats.push(FormatModifier::linear(format)).unwrap();
    }
    caps
}

/// An output of `W` x `H` with `planes` planes stacked in order.
fn caps(planes: usize) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        caps.planes
            .push(plane(i as u32 + 1, i as i32, true))
            .unwrap();
    }
    caps
}

fn full(buffer: u32, z: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z)
}

/// An overlay of `w` x `h` from the corner of its buffer, shown at `x, y`,
/// premultiplied.
fn overlay(buffer: u32, x: i32, y: i32, w: u32, h: u32, z: i32) -> Layer {
    let mut layer = Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, w, h),
        Rect::new(x, y, w, h),
        z,
    );
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn mask(layers: &[usize]) -> LayerMask {
    layers.iter().fold(LayerMask::EMPTY, |m, &l| m.with(l))
}

fn run(
    layers: &[Layer],
    caps: &Capabilities,
    buffers: &Buffers,
    compose: LayerMask,
) -> Result<Plan, PlanError> {
    plan_with_mask(
        &Frame {
            output: OUT,
            layers,
        },
        caps,
        buffers,
        SearchLimits::default(),
        compose,
        |_| Verdict::Accept,
    )
}

fn placed(plan: &Plan) -> Vec<usize> {
    plan.assignments().iter().map(|a| a.layer).collect()
}

fn blended(plan: &Plan) -> Option<(usize, Vec<usize>)> {
    plan.composition().map(|c| {
        (
            c.destination_layer(),
            c.sources().iter().map(|s| s.layer).collect(),
        )
    })
}

fn no_plane_reasons(result: Result<Plan, PlanError>) -> RejectReasons {
    match result {
        Err(PlanError::NoPlane { reasons, .. }) => reasons,
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

/// Background (writable) and a premultiplied overlay over it.
fn two_layer_scene() -> ([Layer; 2], Buffers) {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, Size::new(100, 50), ARGB, NONE);
    ([full(1, 0), overlay(2, 20, 30, 100, 50, 1)], buffers)
}

// ------------------------------------------------------------ search order

#[test]
fn planes_suffice_so_no_composition() {
    let (layers, buffers) = two_layer_scene();
    let plan = run(&layers, &caps(2), &buffers, LayerMask::ALL).unwrap();
    assert!(plan.composition().is_none());
    assert_eq!(placed(&plan), [0, 1]);
}

#[test]
fn one_plane_blends_the_overlay_into_the_background() {
    let (layers, buffers) = two_layer_scene();
    let plan = run(&layers, &caps(1), &buffers, mask(&[1])).unwrap();
    assert_eq!(placed(&plan), [0]);
    let composition = plan.composition().unwrap();
    assert_eq!(composition.destination_layer(), 0);
    assert_eq!(
        composition.sources(),
        [BlendSource {
            layer: 1,
            source: Rect::new(0, 0, 100, 50),
            destination: Rect::new(20, 30, 100, 50),
        }]
    );
    assert!(composition.blends(1));
    assert!(!composition.blends(0));
    // The fingerprint covers every layer, blended or not.
    assert!(plan.matches(&Frame {
        output: OUT,
        layers: &layers
    }));
    let mut moved = layers;
    moved[1].destination.x += 1;
    assert!(!plan.matches(&Frame {
        output: OUT,
        layers: &moved
    }));
}

#[test]
fn empty_mask_is_exactly_the_plane_search() {
    let (layers, buffers) = two_layer_scene();
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let caps = caps(1);
    let without = plan_with(&frame, &caps, &buffers, SearchLimits::default(), |_| {
        Verdict::Accept
    });
    assert_eq!(
        without,
        Err(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::IN_USE
        })
    );
    assert_eq!(run(&layers, &caps, &buffers, LayerMask::EMPTY), without);
}

#[test]
fn lowest_run_of_the_shortest_length_wins() {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .full(2, ARGB, WRITABLE)
        .add(3, Size::new(64, 64), ARGB, NONE);
    // Every run of one layer is possible; with two planes the lowest one is
    // taken: layer 1 into layer 0.
    let mut middle = full(2, 1);
    middle.blend = BlendMode::Premultiplied;
    let layers = [full(1, 0), middle, overlay(3, 10, 10, 64, 64, 2)];
    let plan = run(&layers, &caps(2), &buffers, LayerMask::ALL).unwrap();
    assert_eq!(blended(&plan), Some((0, vec![1])));
    assert_eq!(placed(&plan), [0, 2]);

    // With one plane only a run of two fits.
    let plan = run(&layers, &caps(1), &buffers, LayerMask::ALL).unwrap();
    assert_eq!(blended(&plan), Some((0, vec![1, 2])));
    assert_eq!(placed(&plan), [0]);

    // A run of one that is not allowed is passed over for the next one of
    // the same length, not for a longer one.
    let plan = run(&layers, &caps(2), &buffers, mask(&[2])).unwrap();
    assert_eq!(blended(&plan), Some((1, vec![2])));
    assert_eq!(placed(&plan), [0, 1]);
}

#[test]
fn stacking_order_not_frame_order_defines_the_run() {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, Size::new(64, 64), ARGB, NONE);
    // Listed top first.
    let layers = [overlay(2, 0, 0, 64, 64, 5), full(1, -3)];
    let plan = run(&layers, &caps(1), &buffers, mask(&[0])).unwrap();
    assert_eq!(blended(&plan), Some((1, vec![0])));
    assert_eq!(placed(&plan), [1]);
}

#[test]
fn backend_refusal_moves_on_to_the_next_run() {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .full(2, XRGB, WRITABLE)
        .add(3, Size::new(64, 64), ARGB, NONE);
    let layers = [full(1, 0), full(2, 1), overlay(3, 0, 0, 64, 64, 2)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let mut offered = Vec::new();
    let plan = plan_with_mask(
        &frame,
        &caps(2),
        &buffers,
        SearchLimits::default(),
        LayerMask::ALL,
        |p| {
            offered.push(blended(p));
            // The candidate carries its composition for the check.
            if p.composition().is_some_and(|c| c.destination_layer() == 0) {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        },
    )
    .unwrap();
    assert_eq!(blended(&plan), Some((1, vec![2])));
    assert_eq!(offered, [Some((0, vec![1])), Some((1, vec![2]))]);

    // Refused everywhere: the candidates of every search are counted.
    let refused = plan_with_mask(
        &Frame {
            output: OUT,
            layers: &layers[..2],
        },
        &caps(2),
        &buffers,
        SearchLimits::default(),
        LayerMask::ALL,
        |_| Verdict::TryNext,
    );
    // One for the planes alone (two fixed planes, two layers), two for the
    // composition (its one remaining layer fits either plane).
    assert_eq!(refused, Err(PlanError::BackendRejected { candidates: 3 }));
}

#[test]
fn search_budget_is_shared_with_the_runs() {
    let (layers, buffers) = two_layer_scene();
    let tight = SearchLimits {
        steps: 20_000,
        backend_checks: 0,
    };
    // The planes alone never reach the backend (two layers, one plane); the
    // composition would, but no check is left.
    assert_eq!(
        plan_with_mask(
            &Frame {
                output: OUT,
                layers: &layers,
            },
            &caps(1),
            &buffers,
            tight,
            LayerMask::ALL,
            |_| Verdict::Accept,
        ),
        Err(PlanError::LimitExceeded)
    );
}

#[test]
fn two_separated_runs_are_refused() {
    // Layers 1 and 3 must both go; layer 2 can be neither blended nor
    // blended into (with layer 3 on top), so they would need two runs.
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, Size::new(64, 64), ARGB, NONE)
        .full(3, XRGB, WRITABLE)
        .add(4, Size::new(64, 64), ARGB, NONE);
    let mut layers = [
        full(1, 0),
        overlay(2, 0, 0, 64, 64, 1),
        full(3, 2),
        overlay(4, 0, 0, 64, 64, 3),
    ];
    layers[2].blend = BlendMode::Opaque;
    let reasons = no_plane_reasons(run(&layers, &caps(2), &buffers, mask(&[1, 3])));
    assert!(reasons.contains(RejectReasons::IN_USE));
    assert!(reasons.contains(RejectReasons::COMPOSE_WRITABLE));
    assert!(reasons.contains(RejectReasons::COMPOSE_MASK));
    // Layer 2 may be blended too: one run of three over layer 0 then fits.
    let plan = run(&layers, &caps(2), &buffers, mask(&[1, 2, 3])).unwrap();
    assert_eq!(blended(&plan), Some((0, vec![1, 2])));
    assert_eq!(placed(&plan), [0, 3]);
}

// --------------------------------------------------------------- conditions

#[test]
fn flag_absent_is_no_plane_with_the_reason() {
    let buffers = Buffers::new()
        .full(1, XRGB, NONE)
        .add(2, Size::new(100, 50), ARGB, NONE);
    let layers = [full(1, 0), overlay(2, 20, 30, 100, 50, 1)];
    assert_eq!(
        run(&layers, &caps(1), &buffers, LayerMask::ALL),
        Err(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::IN_USE | RejectReasons::COMPOSE_WRITABLE
        })
    );
}

#[test]
fn mask_excluding_the_layer_is_no_plane_with_the_reason() {
    let (layers, buffers) = two_layer_scene();
    // The background is in the mask, the overlay is not.
    assert_eq!(
        run(&layers, &caps(1), &buffers, mask(&[0])),
        Err(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::IN_USE | RejectReasons::COMPOSE_MASK
        })
    );
    // Indices beyond the limit are not in any mask.
    assert!(!LayerMask::ALL.contains(MAX_LAYERS));
    assert_eq!(LayerMask::EMPTY.with(MAX_LAYERS), LayerMask::EMPTY);
    assert_eq!(LayerMask::from_bits(u32::MAX), LayerMask::ALL);
}

#[test]
fn writable_flag_is_checked_before_the_mask() {
    let buffers = Buffers::new()
        .full(1, XRGB, NONE)
        .add(2, Size::new(100, 50), ARGB, NONE);
    let layers = [full(1, 0), overlay(2, 20, 30, 100, 50, 1)];
    let reasons = no_plane_reasons(run(&layers, &caps(1), &buffers, mask(&[0])));
    assert_eq!(
        reasons,
        RejectReasons::IN_USE | RejectReasons::COMPOSE_WRITABLE
    );
}

fn geometry_refused(layers: &[Layer], buffers: &Buffers) {
    let reasons = no_plane_reasons(run(layers, &caps(1), buffers, LayerMask::ALL));
    assert!(
        reasons.contains(RejectReasons::COMPOSE_GEOMETRY),
        "{reasons:?} for {layers:?}"
    );
}

#[test]
fn scaled_or_transformed_layers_are_not_composed() {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, Size::new(100, 50), ARGB, NONE)
        .add(3, Size::new(W / 2, H / 2), XRGB, WRITABLE);
    let (base, top) = (full(1, 0), overlay(2, 20, 30, 100, 50, 1));

    // Scaled destination: half-size buffer stretched over the output.
    let scaled_base = Layer::new(BufferId(3), Rect::new(0, 0, W / 2, H / 2), FULL, 0);
    geometry_refused(&[scaled_base, top], &buffers);

    let mut flipped_base = base;
    flipped_base.transform = Transform::FlipH;
    geometry_refused(&[flipped_base, top], &buffers);

    let mut scaled_top = top;
    scaled_top.destination = Rect::new(20, 30, 200, 100);
    geometry_refused(&[base, scaled_top], &buffers);

    let mut rotated_top = top;
    rotated_top.transform = Transform::Rotate180;
    geometry_refused(&[base, rotated_top], &buffers);
}

#[test]
fn overlay_outside_the_destination_is_not_composed() {
    let buffers = Buffers::new()
        .add(1, Size::new(300, 200), XRGB, WRITABLE)
        .add(2, Size::new(100, 50), ARGB, NONE);
    let window = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 300, 200),
        Rect::new(100, 100, 300, 200),
        0,
    );
    // One pixel beyond the window's right edge.
    let reasons = no_plane_reasons(run(
        &[window, overlay(2, 301, 120, 100, 50, 1)],
        &caps(1),
        &buffers,
        LayerMask::ALL,
    ));
    assert!(
        reasons.contains(RejectReasons::COMPOSE_BOUNDS),
        "{reasons:?}"
    );
    // Flush with the window's edges: inside.
    let plan = run(
        &[window, overlay(2, 300, 250, 100, 50, 1)],
        &caps(1),
        &buffers,
        LayerMask::ALL,
    )
    .unwrap();
    assert_eq!(
        plan.composition().unwrap().sources()[0].destination,
        Rect::new(200, 150, 100, 50)
    );
}

#[test]
fn clipping_happens_before_the_bounds_check_and_the_rectangles() {
    // The background's buffer is larger than the output and shown from an
    // offset; it reaches off the left of the output.
    let buffers = Buffers::new()
        .add(1, Size::new(W + 200, H), XRGB, WRITABLE)
        .add(2, Size::new(100, 50), ARGB, NONE);
    let base = Layer::new(
        BufferId(1),
        Rect::new(100, 0, W, H),
        Rect::new(-40, 0, W, H),
        0,
    );
    // The overlay hangs off the left edge of the output by 30 pixels, and
    // off the clipped background's left edge too, but not after clipping.
    let top = overlay(2, -30, 10, 100, 50, 1);
    let plan = run(&[base, top], &caps(1), &buffers, LayerMask::ALL).unwrap();
    assert_eq!(plan.assignments()[0].source, Rect::new(140, 0, W - 40, H));
    assert_eq!(
        plan.assignments()[0].destination,
        Rect::new(0, 0, W - 40, H)
    );
    assert_eq!(
        plan.composition().unwrap().sources(),
        [BlendSource {
            layer: 1,
            // The 30 pixels cut off the overlay's left.
            source: Rect::new(30, 0, 70, 50),
            // Output x 0 is background buffer x 140.
            destination: Rect::new(140, 10, 70, 50),
        }]
    );
}

#[test]
fn unsupported_formats_are_refused_not_converted() {
    let size = Size::new(100, 50);
    let check = |base_format: PixelFormat, top_format: PixelFormat, blend: BlendMode| {
        let buffers = Buffers::new()
            .full(1, base_format, WRITABLE)
            .add(2, size, top_format, NONE);
        let mut top = overlay(2, 0, 0, 100, 50, 1);
        top.blend = blend;
        run(&[full(1, 0), top], &caps(1), &buffers, LayerMask::ALL)
    };
    let refused = |result: Result<Plan, PlanError>| {
        let reasons = no_plane_reasons(result);
        assert!(
            reasons.contains(RejectReasons::COMPOSE_FORMAT),
            "{reasons:?}"
        );
    };
    use BlendMode::{Coverage, Opaque, Premultiplied};
    for (base, top, blend) in [
        (XRGB, ARGB, Premultiplied),
        (ARGB, ARGB, Premultiplied),
        (XRGB, ARGB, Coverage),
        (XRGB, ARGB, Opaque),
        (ARGB, XRGB, Opaque),
    ] {
        assert!(
            check(base, top, blend).unwrap().composition().is_some(),
            "{base:?} {top:?} {blend:?}"
        );
    }
    refused(check(PixelFormat::RGB565, ARGB, Premultiplied));
    refused(check(PixelFormat::XBGR8888, ARGB, Premultiplied));
    refused(check(XRGB, XRGB, Premultiplied));
    refused(check(XRGB, XRGB, Coverage));
    refused(check(XRGB, PixelFormat::ABGR8888, Premultiplied));
    refused(check(XRGB, PixelFormat::NV12, Opaque));

    // A tiled destination cannot be written by a CPU blender either.
    let mut buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, size, ARGB, NONE);
    buffers.0[0].1.modifier = Modifier(0x0100_0000_0000_0001);
    let mut caps = caps(1);
    let mut p = caps.planes[0];
    p.formats
        .push(FormatModifier {
            format: XRGB,
            modifier: Modifier(0x0100_0000_0000_0001),
        })
        .unwrap();
    caps.planes.as_mut_slice()[0] = p;
    refused(run(
        &[full(1, 0), overlay(2, 0, 0, 100, 50, 1)],
        &caps,
        &buffers,
        LayerMask::ALL,
    ));
}

#[test]
fn plane_alpha_is_allowed() {
    let (mut layers, buffers) = two_layer_scene();
    layers[1].alpha = 0x8000;
    layers[0].alpha = 0xC000;
    let plan = run(&layers, &caps(1), &buffers, LayerMask::ALL).unwrap();
    assert_eq!(blended(&plan), Some((0, vec![1])));
}

#[test]
fn destination_buffer_shown_twice_is_not_written() {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, Size::new(64, 64), ARGB, NONE);
    // The background buffer also shows as a small window on top.
    let mut window = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 64, 64),
        Rect::new(200, 200, 64, 64),
        2,
    );
    window.blend = BlendMode::Opaque;
    let layers = [full(1, 0), overlay(2, 0, 0, 64, 64, 1), window];
    let reasons = no_plane_reasons(run(&layers, &caps(2), &buffers, mask(&[1])));
    assert!(
        reasons.contains(RejectReasons::COMPOSE_ALIAS),
        "{reasons:?}"
    );
}

#[test]
fn layer_off_the_output_does_not_break_a_run() {
    let buffers = Buffers::new()
        .full(1, XRGB, WRITABLE)
        .add(2, Size::new(64, 64), ARGB, NONE);
    let layers = [
        full(1, 0),
        overlay(2, 10, 10, 64, 64, 1),
        // Entirely off the output, and not in the mask.
        overlay(2, 5000, 0, 64, 64, 2),
        overlay(2, 100, 10, 64, 64, 3),
    ];
    let plan = run(&layers, &caps(1), &buffers, mask(&[1, 3])).unwrap();
    assert_eq!(blended(&plan), Some((0, vec![1, 3])));
    assert_eq!(placed(&plan), [0]);
}

#[test]
fn new_reasons_have_names() {
    let all = RejectReasons::COMPOSE_WRITABLE
        | RejectReasons::COMPOSE_MASK
        | RejectReasons::COMPOSE_GEOMETRY
        | RejectReasons::COMPOSE_BOUNDS
        | RejectReasons::COMPOSE_FORMAT
        | RejectReasons::COMPOSE_ALIAS;
    assert_eq!(
        format!("{all:?}"),
        "COMPOSE_WRITABLE | COMPOSE_MASK | COMPOSE_GEOMETRY | COMPOSE_BOUNDS | COMPOSE_FORMAT \
         | COMPOSE_ALIAS"
    );
    // Above the reasons that existed before.
    assert_eq!(all.bits() & 0x7FF, 0);
}

// -------------------------------------------------------------------- engine

struct Backend {
    caps: Capabilities,
    checks: Vec<Option<usize>>,
    commits: u32,
}

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        *caps = self.caps;
    }
    fn check(&mut self, _frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.checks
            .push(plan.composition().map(|c| c.destination_layer()));
        Ok(())
    }
    fn commit(&mut self, _s: SubmissionId, _f: &Frame<'_>, _p: &Plan) -> Result<(), BackendError> {
        self.commits += 1;
        Ok(())
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        None
    }
}

#[test]
fn engine_registers_flags_and_validates_with_a_mask() {
    let mut engine = Engine::new(Backend {
        caps: caps(1),
        checks: Vec::new(),
        commits: 0,
    });
    let info = |w, h, format| BufferInfo {
        size: Size::new(w, h),
        format,
        modifier: Modifier::LINEAR,
    };
    engine
        .register_buffer_with_flags(BufferId(1), info(W, H, XRGB), WRITABLE)
        .unwrap();
    engine
        .register_buffer(BufferId(2), info(100, 50, ARGB))
        .unwrap();
    assert_eq!(engine.buffer_flags(BufferId(1)), Some(WRITABLE));
    assert_eq!(engine.buffer_flags(BufferId(2)), Some(NONE));
    assert_eq!(engine.buffer_flags(BufferId(3)), None);
    assert!(matches!(
        engine.register_buffer_with_flags(BufferId(1), info(W, H, XRGB), NONE),
        Err(Error::Present(_))
    ));
    for id in [1, 2] {
        engine.finish_write(BufferId(id)).unwrap();
    }

    let layers = [full(1, 0), overlay(2, 20, 30, 100, 50, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    // `validate` is unchanged: no mask, no composition.
    assert_eq!(
        engine.validate(&frame),
        Err(Error::Plan(PlanError::NoPlane {
            layer: 1,
            reasons: RejectReasons::IN_USE
        }))
    );
    let plan = engine.validate_with(&frame, mask(&[1])).unwrap();
    assert_eq!(blended(&plan), Some((0, vec![1])));
    assert_eq!(placed(&plan), [0]);
    assert_eq!(engine.backend().checks, [Some(0)]);

    // Without a blender the composition cannot be committed: refused, and
    // nothing changes (the commit side is tested in composition-fake's
    // precompose_adversarial.rs).
    assert_eq!(
        engine.commit(&frame, &plan),
        Err(Error::Blend(BlendError::NoBlender))
    );
    assert_eq!(engine.backend().commits, 0);
    for id in [1, 2] {
        assert_eq!(engine.buffer_state(BufferId(id)), Some(BufferState::Ready));
    }
    // `present` never composes.
    assert!(matches!(
        engine.present(&frame),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
}

#[test]
fn buffer_flags_from_bits_refuses_unknown_bits() {
    assert_eq!(BufferFlags::from_bits(0), Some(NONE));
    assert_eq!(BufferFlags::from_bits(1), Some(WRITABLE));
    assert_eq!(BufferFlags::from_bits(2), None);
    assert_eq!(BufferFlags::default(), NONE);
}

// ------------------------------------------------------------------ random

/// xorshift64: small, seeded, deterministic.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Random frames over random planes, flags and masks: every composition
/// found obeys §4, blended layers never get a plane, and an empty mask
/// changes nothing.
#[test]
fn random_frames_keep_blended_layers_off_the_planes() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let formats = [ARGB, ARGB, XRGB, PixelFormat::RGB565];
    let (mut composed, mut refused) = (0, 0);
    for case in 0..4000 {
        let plane_count = 1 + rng.below(3) as usize;
        let caps = caps(plane_count);
        let mut buffers = Buffers::new();
        // Buffer 0 is a background candidate: full-size, mostly writable.
        // The others are mostly small.
        for id in 0..5u32 {
            let size = if id == 0 {
                Size::new(W, H)
            } else if rng.below(4) == 0 {
                Size::new(
                    32 + rng.below(W as u64) as u32,
                    32 + rng.below(H as u64) as u32,
                )
            } else {
                Size::new(8 + rng.below(160) as u32, 8 + rng.below(120) as u32)
            };
            let format = formats[rng.below(4) as usize];
            let flags = if rng.below(4) != 0 { WRITABLE } else { NONE };
            buffers = buffers.add(id, size, format, flags);
        }
        let count = 1 + rng.below(5) as usize;
        let mut layers = Vec::new();
        if rng.below(4) != 0 {
            layers.push(full(0, -1));
        }
        for _ in 0..count {
            let id = rng.below(5) as u32;
            let size = buffers.0[id as usize].1.size;
            let w = 1 + rng.below(size.width as u64) as u32;
            let h = 1 + rng.below(size.height as u64) as u32;
            let sx = rng.below((size.width - w + 1) as u64) as i32;
            let sy = rng.below((size.height - h + 1) as u64) as i32;
            let (dw, dh) = if rng.below(6) == 0 {
                (w * 2, h)
            } else {
                (w, h)
            };
            let x = rng.below(W as u64 + 100) as i32 - 50;
            let y = rng.below(H as u64 + 100) as i32 - 50;
            let mut layer = Layer::new(
                BufferId(id),
                Rect::new(sx, sy, w, h),
                Rect::new(x, y, dw, dh),
                rng.below(4) as i32,
            );
            layer.blend = [
                BlendMode::Opaque,
                BlendMode::Premultiplied,
                BlendMode::Coverage,
            ][rng.below(3) as usize];
            if rng.below(8) == 0 {
                layer.transform = Transform::FlipH;
            }
            layers.push(layer);
        }
        let compose = if rng.below(4) == 0 {
            LayerMask::from_bits(rng.next() as u32)
        } else {
            LayerMask::ALL
        };
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let planes_only = plan_with(&frame, &caps, &buffers, SearchLimits::default(), |_| {
            Verdict::Accept
        });
        assert_eq!(
            run(&layers, &caps, &buffers, LayerMask::EMPTY),
            planes_only,
            "case {case}"
        );
        let result = run(&layers, &caps, &buffers, compose);
        if planes_only.is_ok() {
            assert_eq!(result, planes_only, "case {case}: planes suffice");
            continue;
        }
        let Ok(plan) = result else {
            refused += 1;
            continue;
        };
        composed += 1;
        let composition = plan.composition().expect("a plan the planes refused");
        let d = composition.destination_layer();
        let sources = composition.sources();
        assert!(!sources.is_empty());
        assert!(plan.assignments().iter().any(|a| a.layer == d));
        for a in plan.assignments() {
            assert!(!composition.blends(a.layer), "case {case}: {plan:?}");
        }
        let base = plan.assignments().iter().find(|a| a.layer == d).unwrap();
        assert!(buffers.buffer_flags(layers[d].buffer).contains(WRITABLE));
        let base_info = buffers.buffer_info(layers[d].buffer).unwrap();
        // Bottom to top and contiguous: no placed layer between D and the
        // top of the run, and every blended layer above D.
        let rank = |layer: usize| {
            let z = layers[layer].z_order;
            (z, layer)
        };
        let top = rank(sources.last().unwrap().layer);
        for pair in sources.windows(2) {
            assert!(rank(pair[0].layer) < rank(pair[1].layer));
        }
        assert!(rank(d) < rank(sources[0].layer));
        for a in plan.assignments() {
            assert!(
                !(rank(d) < rank(a.layer) && rank(a.layer) < top),
                "case {case}"
            );
        }
        for s in sources {
            let layer = &layers[s.layer];
            assert!(compose.contains(s.layer));
            assert_eq!(layer.transform, Transform::Normal);
            assert_eq!(
                (s.source.width, s.source.height),
                (s.destination.width, s.destination.height)
            );
            assert!(s.destination.fits_within(base_info.size), "case {case}");
            // Inside the part of D's buffer that is on screen.
            assert!(s.destination.x >= base.source.x && s.destination.y >= base.source.y);
            assert!(
                s.destination.x as i64 + s.destination.width as i64
                    <= base.source.x as i64 + base.source.width as i64
            );
            assert!(
                s.destination.y as i64 + s.destination.height as i64
                    <= base.source.y as i64 + base.source.height as i64
            );
        }
        // Every visible layer is either on a plane or blended.
        let visible = layers
            .iter()
            .filter(|l| {
                let r = l.destination;
                r.x < W as i32
                    && r.y < H as i32
                    && r.x + r.width as i32 > 0
                    && r.y + r.height as i32 > 0
            })
            .count();
        assert_eq!(plan.assignments().len() + sources.len(), visible);
    }
    // Guard against a generator that only produces one kind of case.
    assert!(
        composed > 100 && refused > 100,
        "{composed} composed, {refused} refused"
    );
}
