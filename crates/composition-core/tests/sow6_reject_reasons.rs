//! SoW §6 item 6: when no legal assignment exists the planner says which
//! constraint stands in the way, and for which layer. Core level, through
//! the public planner API only; no backend and no fake.
//!
//! Behaviour as found (asserted below, so a change shows up here):
//!
//! * The report is `PlanError::NoPlane { layer, reasons }`. It names ONE
//!   layer: the lowest layer in stacking order that the search could not get
//!   past. `layer` is the index in the frame as given. Reasons of layers
//!   stacked above it are not in the report, and a lower layer that could be
//!   placed never appears in it. Fixing the reported layer and planning again
//!   reveals the next failing layer, if any.
//! * `reasons` is a bit set. It is the union, over the planes tried for that
//!   layer, of why each was unsuitable, so several constraints on one layer
//!   combine, and constraints that hit different planes combine too.
//!   `RejectReasons::NONE` is never reported with `NoPlane`.
//! * The static reasons (`OUTPUT`, `FORMAT`, `SCALING`, `SOURCE_SIZE`,
//!   `ALPHA`, `BLEND`, `TRANSFORM`, `FULL_OUTPUT`) depend on one layer and one
//!   plane. The search reasons (`Z_ORDER`, `RESOURCE`, `IN_USE`) arise from
//!   the layers placed below.
//! * More layers than attachable planes is reported without searching:
//!   `IN_USE`, plus `OUTPUT` if some plane cannot attach to the output; the
//!   layer is the first one that has no plane left.
//! * The report does not depend on the order of the layers in the frame
//!   (layers are ordered by `z_order`; only equal `z_order` falls back to
//!   input order, which is not tested here) nor on the order of the planes
//!   for static reasons.
//! * A frame that can be met returns `Ok`; there is no reason set at all.

use composition_core::planner::{plan, plan_with};
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits, SearchLimits, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(1);
const OUT_SIZE: Size = Size::new(64, 48);

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn caps_with(planes: Vec<PlaneCaps>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: OUT_SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(p).unwrap();
    }
    caps
}

/// A plane that takes XRGB8888/ARGB8888 linear, opaque and premultiplied
/// blending and any zpos in `0..=8`, and nothing else (no scaling, no plane
/// alpha, no transform).
fn plain_plane(id: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 8 },
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for f in [PixelFormat::XRGB8888, PixelFormat::ARGB8888] {
        p.formats.push(FormatModifier::linear(f)).unwrap();
    }
    p
}

fn only_format(mut p: PlaneCaps, format: PixelFormat) -> PlaneCaps {
    p.formats.clear();
    p.formats.push(FormatModifier::linear(format)).unwrap();
    p
}

fn buffer(id: u32, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size: Size::new(40, 40),
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

/// A layer the plain plane takes: unscaled XRGB, opaque, inside the output.
fn good(id: u32, z: i32) -> Layer {
    let mut l = Layer::new(
        BufferId(id),
        Rect::new(0, 0, 40, 40),
        Rect::new(0, 0, 40, 40),
        z,
    );
    l.blend = BlendMode::Opaque;
    l
}

fn xrgb_buffers(ids: &[u32]) -> Buffers {
    Buffers(
        ids.iter()
            .map(|&i| buffer(i, PixelFormat::XRGB8888))
            .collect(),
    )
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn no_plane(
    caps: &Capabilities,
    buffers: &Buffers,
    layers: &[Layer],
) -> Result<(usize, RejectReasons), String> {
    match plan(&frame(layers), caps, buffers) {
        Err(PlanError::NoPlane { layer, reasons }) => Ok((layer, reasons)),
        other => Err(format!("expected NoPlane, got {other:?}")),
    }
}

// ------------------------------------------------- one reason per constraint

/// Every static reason is reported alone when exactly that constraint is the
/// only one violated.
#[test]
fn each_static_reason_is_reported_alone() {
    type Case = (
        RejectReasons,
        fn(&mut PlaneCaps),
        fn(&mut Layer),
        PixelFormat,
    );
    let cases: [Case; 7] = [
        (RejectReasons::FORMAT, |_| {}, |_| {}, PixelFormat::RGB565),
        (
            RejectReasons::SCALING,
            |_| {},
            |l| l.destination = Rect::new(0, 0, 60, 40),
            PixelFormat::XRGB8888,
        ),
        (
            RejectReasons::SOURCE_SIZE,
            |p| p.max_source = Some(Size::new(10, 10)),
            |_| {},
            PixelFormat::XRGB8888,
        ),
        (
            RejectReasons::ALPHA,
            |_| {},
            |l| l.alpha = 0x8000,
            PixelFormat::XRGB8888,
        ),
        (
            RejectReasons::BLEND,
            |_| {},
            |l| l.blend = BlendMode::Coverage,
            PixelFormat::ARGB8888,
        ),
        (
            RejectReasons::TRANSFORM,
            |_| {},
            |l| l.transform = Transform::FlipH,
            PixelFormat::XRGB8888,
        ),
        (
            RejectReasons::FULL_OUTPUT,
            |p| p.full_output_only = true,
            |_| {},
            PixelFormat::XRGB8888,
        ),
    ];
    for (reason, tweak_plane, tweak_layer, format) in cases {
        let mut p = plain_plane(10);
        tweak_plane(&mut p);
        let mut l = good(1, 0);
        tweak_layer(&mut l);
        let b = Buffers(vec![buffer(1, format)]);
        let got = no_plane(&caps_with(vec![p]), &b, &[l]).unwrap();
        assert_eq!(got, (0, reason), "{reason:?}");
    }
}

/// A plane that cannot attach to the output is `OUTPUT`; with no plane left
/// to try, the early "more layers than planes" report adds `IN_USE`.
#[test]
fn output_reason_when_no_plane_attaches() {
    let mut p = plain_plane(10);
    p.outputs = 0;
    let got = no_plane(&caps_with(vec![p]), &xrgb_buffers(&[1]), &[good(1, 0)]).unwrap();
    assert_eq!(got, (0, RejectReasons::IN_USE | RejectReasons::OUTPUT));
}

/// `OUTPUT` of one plane combines with the reason another plane fails for.
#[test]
fn output_reason_combines_with_other_planes_reason() {
    let mut elsewhere = plain_plane(10);
    elsewhere.outputs = 0;
    let wrong_format = only_format(plain_plane(11), PixelFormat::RGB565);
    let got = no_plane(
        &caps_with(vec![elsewhere, wrong_format]),
        &xrgb_buffers(&[1]),
        &[good(1, 0)],
    )
    .unwrap();
    assert_eq!(got, (0, RejectReasons::OUTPUT | RejectReasons::FORMAT));
}

// --------------------------------------------------- several on one layer

/// Every subset of the seven static reasons on one layer is reported
/// exactly: nothing lost, nothing added. The empty subset is a frame that
/// can be met.
#[test]
fn every_subset_of_static_reasons_combines_exactly() {
    const ALL: [RejectReasons; 7] = [
        RejectReasons::FORMAT,
        RejectReasons::SCALING,
        RejectReasons::SOURCE_SIZE,
        RejectReasons::ALPHA,
        RejectReasons::BLEND,
        RejectReasons::TRANSFORM,
        RejectReasons::FULL_OUTPUT,
    ];
    // The layer asks for all of them at once.
    let mut layer = good(1, 0);
    layer.destination = Rect::new(0, 0, 60, 40); // scaled up, not full output
    layer.alpha = 0x8000;
    layer.blend = BlendMode::Premultiplied;
    layer.transform = Transform::FlipH;
    let buffers = Buffers(vec![buffer(1, PixelFormat::ARGB8888)]);

    for mask in 0u32..(1 << ALL.len()) {
        let has = |r: RejectReasons| {
            let i = ALL.iter().position(|a| *a == r).unwrap();
            mask & (1 << i) != 0
        };
        // The plane is capable of everything except what `mask` names.
        let mut p = plain_plane(10);
        p.plane_alpha = !has(RejectReasons::ALPHA);
        p.blend_modes = if has(RejectReasons::BLEND) {
            BlendMode::Opaque.mask()
        } else {
            BlendMode::Premultiplied.mask()
        };
        p.transforms = if has(RejectReasons::TRANSFORM) {
            0
        } else {
            Transform::FlipH.mask()
        };
        p.scaling = (!has(RejectReasons::SCALING)).then_some(ScaleLimits {
            max_upscale: 0x4_0000,
            max_downscale: 0x4_0000,
        });
        p.max_source = has(RejectReasons::SOURCE_SIZE).then_some(Size::new(10, 10));
        p.full_output_only = has(RejectReasons::FULL_OUTPUT);
        if has(RejectReasons::FORMAT) {
            p = only_format(p, PixelFormat::XRGB8888);
        }
        let expected = ALL
            .iter()
            .filter(|r| has(**r))
            .fold(RejectReasons::NONE, |a, r| a | *r);
        let caps = caps_with(vec![p]);
        let got = plan(&frame(&[layer]), &caps, &buffers);
        if expected.is_empty() {
            assert!(got.is_ok(), "mask {mask:#x}: {got:?}");
        } else {
            assert_eq!(
                got,
                Err(PlanError::NoPlane {
                    layer: 0,
                    reasons: expected
                }),
                "mask {mask:#x}"
            );
        }
    }
}

/// Reasons that hit different planes are unioned for the layer.
#[test]
fn reasons_of_different_planes_combine() {
    // Plane 10: wrong format. Plane 11: right format, no plane alpha.
    // The layer has a constant alpha. Plane 10 also lacks plane alpha.
    let wrong_format = only_format(plain_plane(10), PixelFormat::RGB565);
    let no_alpha = plain_plane(11);
    let mut layer = good(1, 0);
    layer.alpha = 0x8000;
    let got = no_plane(
        &caps_with(vec![wrong_format, no_alpha]),
        &xrgb_buffers(&[1]),
        &[layer],
    )
    .unwrap();
    assert_eq!(got, (0, RejectReasons::FORMAT | RejectReasons::ALPHA));

    // Plane 10 has plane alpha but the wrong format; plane 11 has the right
    // format but no plane alpha. Neither plane has both reasons.
    let mut wrong_format = only_format(plain_plane(10), PixelFormat::RGB565);
    wrong_format.plane_alpha = true;
    let no_alpha = plain_plane(11);
    let got = no_plane(
        &caps_with(vec![wrong_format, no_alpha]),
        &xrgb_buffers(&[1]),
        &[layer],
    )
    .unwrap();
    assert_eq!(got, (0, RejectReasons::FORMAT | RejectReasons::ALPHA));
}

// ------------------------------------------------------- search reasons

#[test]
fn in_use_when_layers_outnumber_planes() {
    let caps = caps_with(vec![plain_plane(10)]);
    let layers = [good(1, 0), good(2, 1)];
    let got = no_plane(&caps, &xrgb_buffers(&[1, 2]), &layers).unwrap();
    // The upper layer is the one left without a plane.
    assert_eq!(got, (1, RejectReasons::IN_USE));
}

#[test]
fn in_use_and_format_combine_on_the_upper_layer() {
    // Plane 10 takes only ARGB, plane 11 only XRGB: both layers (XRGB) can
    // only use plane 11, so the upper one finds it taken.
    let argb_only = only_format(plain_plane(10), PixelFormat::ARGB8888);
    let xrgb_only = only_format(plain_plane(11), PixelFormat::XRGB8888);
    let caps = caps_with(vec![argb_only, xrgb_only]);
    let got = no_plane(&caps, &xrgb_buffers(&[1, 2]), &[good(1, 0), good(2, 1)]).unwrap();
    assert_eq!(got, (1, RejectReasons::FORMAT | RejectReasons::IN_USE));
}

#[test]
fn z_order_reason_when_planes_cannot_stack() {
    let mut a = plain_plane(10);
    a.zpos = Zpos::Fixed(1);
    let mut b = plain_plane(11);
    b.zpos = Zpos::Fixed(1);
    let caps = caps_with(vec![a, b]);
    let got = no_plane(&caps, &xrgb_buffers(&[1, 2]), &[good(1, 0), good(2, 1)]).unwrap();
    assert_eq!(got, (1, RejectReasons::Z_ORDER | RejectReasons::IN_USE));
}

#[test]
fn resource_reason_when_a_shared_budget_is_exhausted() {
    let mut caps = caps_with(vec![plain_plane(10), plain_plane(11)]);
    caps.resource_groups
        .push(ResourceGroup {
            consumers: LayerTraits::ANY,
            planes: 0b11,
            capacity: 1,
        })
        .unwrap();
    let got = no_plane(&caps, &xrgb_buffers(&[1, 2]), &[good(1, 0), good(2, 1)]).unwrap();
    assert_eq!(got, (1, RejectReasons::RESOURCE | RejectReasons::IN_USE));
}

// ------------------------------------------ the report ties reasons to layers

/// A defect of one layer: the reason it must produce, how to apply it, and
/// the format of its buffer.
type Defect = (RejectReasons, fn(&mut Layer), PixelFormat);

const DEFECTS: [Defect; 5] = [
    (RejectReasons::FORMAT, |_| {}, PixelFormat::NV12),
    (
        RejectReasons::ALPHA,
        |l| l.alpha = 0x8000,
        PixelFormat::XRGB8888,
    ),
    (
        RejectReasons::SCALING,
        |l| l.destination = Rect::new(0, 0, 50, 40),
        PixelFormat::XRGB8888,
    ),
    (
        RejectReasons::TRANSFORM,
        |l| l.transform = Transform::FlipV,
        PixelFormat::XRGB8888,
    ),
    (
        RejectReasons::BLEND,
        |l| l.blend = BlendMode::Coverage,
        PixelFormat::ARGB8888,
    ),
];

fn three_planes() -> Capabilities {
    caps_with(vec![plain_plane(10), plain_plane(11), plain_plane(12)])
}

/// Three layers, buffers 1..=3, stacked at z 0..=2 and listed bottom first.
/// `bad` gives a defect for some stacking positions.
fn stack(bad: &[(usize, Defect)]) -> (Vec<Layer>, Buffers) {
    let mut layers = Vec::new();
    let mut bufs = Vec::new();
    for z in 0..3usize {
        let id = z as u32 + 1;
        let mut l = good(id, z as i32);
        let mut format = PixelFormat::XRGB8888;
        if let Some((_, (_, apply, f))) = bad.iter().find(|(pos, _)| *pos == z) {
            apply(&mut l);
            format = *f;
        }
        layers.push(l);
        bufs.push(buffer(id, format));
    }
    (layers, Buffers(bufs))
}

/// Whichever layer is the one failing, and whatever its defect, the report
/// names that layer and only that defect.
#[test]
fn each_failing_layer_gets_its_own_reasons() {
    let caps = three_planes();
    for position in 0..3 {
        for defect in DEFECTS {
            let (layers, buffers) = stack(&[(position, defect)]);
            let got = no_plane(&caps, &buffers, &layers).unwrap();
            assert_eq!(got, (position, defect.0), "layer {position}");
        }
    }
}

/// With two failing layers the report is about the lowest one, with its own
/// reasons only; the other layer's reasons do not leak in.
#[test]
fn lowest_failing_layer_is_reported_without_the_others_reasons() {
    let caps = three_planes();
    for (lower, low) in DEFECTS.iter().enumerate() {
        for (upper, up) in DEFECTS.iter().enumerate() {
            if lower == upper {
                continue;
            }
            let (layers, buffers) = stack(&[(1, *low), (2, *up)]);
            let got = no_plane(&caps, &buffers, &layers).unwrap();
            assert_eq!(got, (1, low.0));
        }
    }
}

/// Fixing the reported layer reveals the next failing one: the layers are
/// reported one at a time, bottom first.
#[test]
fn fixing_the_reported_layer_reveals_the_next() {
    let caps = three_planes();
    let (mut layers, mut buffers) = stack(&[(0, DEFECTS[0]), (2, DEFECTS[1])]);
    assert_eq!(
        no_plane(&caps, &buffers, &layers).unwrap(),
        (0, RejectReasons::FORMAT)
    );
    layers[0] = good(1, 0);
    buffers.0[0] = buffer(1, PixelFormat::XRGB8888);
    assert_eq!(
        no_plane(&caps, &buffers, &layers).unwrap(),
        (2, RejectReasons::ALPHA)
    );
    layers[2] = good(3, 2);
    assert!(plan(&frame(&layers), &caps, &buffers).is_ok());
}

// ------------------------------------------------ independence of input order

const PERMUTATIONS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// The same frame with its layers given in any order names the same layer
/// (by buffer) and the same reasons.
#[test]
fn report_does_not_depend_on_layer_input_order() {
    let caps = three_planes();
    let cases: [Vec<(usize, Defect)>; 4] = [
        vec![(0, DEFECTS[0])],
        vec![(1, DEFECTS[2])],
        vec![(2, DEFECTS[3])],
        vec![(1, DEFECTS[1]), (2, DEFECTS[4])],
    ];
    for bad in &cases {
        let (layers, buffers) = stack(bad);
        let (base_layer, base_reasons) = no_plane(&caps, &buffers, &layers).unwrap();
        let base_buffer = layers[base_layer].buffer;
        for perm in PERMUTATIONS {
            let shuffled: Vec<Layer> = perm.iter().map(|&i| layers[i]).collect();
            let (idx, reasons) = no_plane(&caps, &buffers, &shuffled).unwrap();
            assert_eq!(shuffled[idx].buffer, base_buffer, "{perm:?}");
            assert_eq!(reasons, base_reasons, "{perm:?}");
        }
    }
}

/// Static reasons do not depend on the order the planes are listed in.
#[test]
fn static_reasons_do_not_depend_on_plane_order() {
    let wrong_format = only_format(plain_plane(10), PixelFormat::RGB565); // FORMAT, ALPHA
    let no_alpha = plain_plane(11); // ALPHA
    let mut small = plain_plane(12); // ALPHA, SOURCE_SIZE
    small.max_source = Some(Size::new(8, 8));
    let mut layer = good(1, 0);
    layer.alpha = 0x8000;
    let buffers = xrgb_buffers(&[1]);
    let expected = RejectReasons::FORMAT | RejectReasons::ALPHA | RejectReasons::SOURCE_SIZE;
    for order in PERMUTATIONS {
        let planes = [wrong_format, no_alpha, small];
        let caps = caps_with(order.iter().map(|&i| planes[i]).collect());
        assert_eq!(
            no_plane(&caps, &buffers, &[layer]).unwrap(),
            (0, expected),
            "{order:?}"
        );
    }
}

// -------------------------------------------------------- a frame that fits

#[test]
fn a_frame_that_can_be_met_yields_no_reasons() {
    let caps = three_planes();
    let (layers, buffers) = stack(&[]);
    let f = frame(&layers);
    let p = plan(&f, &caps, &buffers).expect("plan");
    assert_eq!(p.assignments().len(), 3);
    assert!(p.matches(&f));
    // Every input order is met as well.
    for perm in PERMUTATIONS {
        let shuffled: Vec<Layer> = perm.iter().map(|&i| layers[i]).collect();
        assert!(plan(&frame(&shuffled), &caps, &buffers).is_ok(), "{perm:?}");
    }
    // An empty frame needs no plane and gives no reason either.
    assert!(plan(&frame(&[]), &caps, &buffers).is_ok());
}

/// A backend refusing every candidate is not an unmet plane constraint: it
/// is `BackendRejected`, never a `NoPlane` with empty reasons.
#[test]
fn backend_refusal_is_not_reported_as_a_plane_reason() {
    let caps = three_planes();
    let (layers, buffers) = stack(&[]);
    let got = plan_with(
        &frame(&layers),
        &caps,
        &buffers,
        SearchLimits::default(),
        |_| Verdict::TryNext,
    );
    assert!(
        matches!(got, Err(PlanError::BackendRejected { .. })),
        "{got:?}"
    );
}

// ----------------------------------------------------------- the report type

/// A small seeded sweep over defects, plane counts and stacking: a failure
/// is always `NoPlane` with a valid layer index and a non-empty reason set.
#[test]
fn no_plane_never_carries_empty_reasons() {
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut next = move |n: u64| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) % n
    };
    let mut failures = 0;
    for _ in 0..500 {
        let planes: Vec<PlaneCaps> = (0..1 + next(3))
            .map(|i| plain_plane(10 + i as u32))
            .collect();
        let caps = caps_with(planes);
        let count = 1 + next(3) as usize;
        let mut layers = Vec::new();
        let mut bufs = Vec::new();
        for i in 0..count {
            let mut l = good(i as u32 + 1, i as i32);
            let mut format = PixelFormat::XRGB8888;
            if next(2) == 0 {
                let (_, apply, f) = DEFECTS[next(DEFECTS.len() as u64) as usize];
                apply(&mut l);
                format = f;
            }
            layers.push(l);
            bufs.push(buffer(i as u32 + 1, format));
        }
        match plan(&frame(&layers), &caps, &Buffers(bufs)) {
            Ok(_) => {}
            Err(PlanError::NoPlane { layer, reasons }) => {
                failures += 1;
                assert!(layer < layers.len());
                assert!(!reasons.is_empty());
            }
            Err(e) => panic!("unexpected {e:?}"),
        }
    }
    assert!(failures > 0, "the sweep must reach the failure path");
}

#[test]
fn reasons_have_names_in_debug() {
    assert_eq!(format!("{:?}", RejectReasons::NONE), "NONE");
    assert_eq!(
        format!("{:?}", RejectReasons::ALPHA | RejectReasons::FORMAT),
        "FORMAT | ALPHA"
    );
}
