//! Plane-budget cascade on the modelled STM32MP257F-DK (LTDC) topology: more
//! layers than the three LTDC planes.
//!
//! MODELLED / INFERRED, not a hardware result. The capabilities are typed in
//! from `docs/platform-capabilities.md` (STM32MP257 section) and copied from
//! `topology_stm32mp257.rs`: planes 34 (Primary), 42 and 49 (Overlay) on one
//! CRTC, LINEAR only, zpos 0..=2, premultiplied blend, plane alpha, no
//! transforms or scaling claimed; NV12 and YUV 4:2:0 on plane 42 only. The
//! check closure always accepts, so only the shared planner and advisor are
//! exercised: no TEST_ONLY or commit reached a kernel, and nothing here says
//! anything about pixels. The recorded board fact modelled is the
//! `UNSUPPORTED layers` row (4 layers for 3 planes, `NoPlane IN_USE`).
//!
//! This is the plane-budget cascade (which layers stay on planes, which are
//! composed), not commit rejection. The tests pin current behaviour: the
//! engine refuses an over-committed frame with `IN_USE`, and `advise` composes
//! one contiguous run into a target that itself takes a plane.

#![forbid(unsafe_code)]

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Verdict, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const WINDOW_SRC: Rect = Rect::new(0, 0, 384, 540);
const WINDOW_SIZE: Size = Size::new(384, 540);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn ltdc_plane(id: u32, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in RGB_FORMATS.iter().copied().chain(extra.iter().copied()) {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn observed_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut yuv42 = PACKED_YUV.to_vec();
    yuv42.extend_from_slice(&PLANAR_YUV);
    for plane in [
        ltdc_plane(34, PlaneKind::Primary, &PACKED_YUV),
        ltdc_plane(42, PlaneKind::Overlay, &yuv42),
        ltdc_plane(49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(plane).unwrap();
    }
    caps
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, size: Size, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

/// 1: full-screen XR24; 2..=6: 384x540 AR24; 7: 384x540 NV12.
fn buffers() -> Buffers {
    let mut all = vec![buf(1, SCREEN, XR24)];
    for id in 2..=6 {
        all.push(buf(id, WINDOW_SIZE, AR24));
    }
    all.push(buf(7, WINDOW_SIZE, NV12));
    Buffers(all)
}

fn layer(buffer: u32, src: Rect, dst: Rect, z: i32) -> Layer {
    let mut layer = Layer::new(BufferId(buffer), src, dst, z);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn window(buffer: u32, x: i32, z: i32) -> Layer {
    layer(buffer, WINDOW_SRC, Rect::new(x, 100, 384, 540), z)
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Premultiplied,
        }),
        ..AdviseOptions::default()
    }
}

fn run(layers: &[Layer]) -> Advice {
    let frame = Frame {
        output: OUT,
        layers,
    };
    advise(&frame, &observed_caps(), &buffers(), &options(), |_, _| {
        Verdict::Accept
    })
    .expect("advice")
}

/// Per layer: `Some(plane id)` on a plane, `None` if composed.
fn placements(advice: &Advice) -> Vec<Option<u32>> {
    advice
        .layers()
        .iter()
        .map(|l| match l.placement {
            Placement::Plane(a) => Some(a.plane.0),
            Placement::Compose => None,
            Placement::Hidden => panic!("unexpected hidden layer"),
        })
        .collect()
}

fn composed(advice: &Advice) -> Vec<usize> {
    placements(advice)
        .iter()
        .enumerate()
        .filter(|(_, p)| p.is_none())
        .map(|(i, _)| i)
        .collect()
}

/// Common shape of every over-committed result: the composition target and
/// the promoted layers together use each of the three planes once, and every
/// composed layer is blocked by the combination.
fn assert_budget(advice: &Advice, layer_count: usize) {
    assert!(!advice.is_direct());
    let composed = composed(advice);
    assert_eq!(advice.promoted() + composed.len(), layer_count);
    assert_eq!(
        advice.promoted(),
        2,
        "two planes for layers, one for the target"
    );
    let mut planes: Vec<u32> = placements(advice).into_iter().flatten().collect();
    planes.push(advice.compose().expect("target").plane.0);
    planes.sort_unstable();
    assert_eq!(planes, [34, 42, 49]);
    for i in composed {
        assert_eq!(advice.layers()[i].blocker, Blocker::Combination, "{i}");
        assert!(advice.layers()[i].reasons.is_empty());
    }
    for l in advice.layers() {
        if matches!(l.placement, Placement::Plane(_)) {
            assert_eq!(l.blocker, Blocker::None);
        }
    }
}

fn engine_with_buffers() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(observed_caps()));
    for (id, info) in buffers().0 {
        engine.register_buffer(id, info).unwrap();
        engine.finish_write(id).unwrap();
    }
    engine
}

// Models: `UNSUPPORTED layers`. The engine does no composition: any frame of
// more than three layers is refused by the planner with IN_USE on the layer
// that finds no free plane, for 4, 5 and 6 layers alike, and nothing is
// committed. (Not a commit rejection: the check hook is never reached.)
#[test]
fn engine_refuses_more_layers_than_planes_with_in_use() {
    for count in 4..=6u32 {
        let mut engine = engine_with_buffers();
        let mut layers = vec![layer(1, FULL, FULL, 0)];
        for n in 1..count {
            layers.push(window(n + 1, 100 + 150 * n as i32, n as i32));
        }
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        match engine.validate(&frame).unwrap_err() {
            Error::Plan(PlanError::NoPlane { layer, reasons }) => {
                assert_eq!(layer, 3, "{count} layers: the first without a plane");
                assert_eq!(reasons, RejectReasons::IN_USE);
            }
            other => panic!("expected NoPlane, got {other:?}"),
        }
        assert_eq!(engine.backend().check_count(), 0);
        assert_eq!(engine.backend().commit_count(), 0);
    }
}

// Four layers, all RGB: a run of two is composed, two stay on planes.
#[test]
fn four_rgb_layers_compose_a_run_of_two() {
    let layers = [
        layer(1, FULL, FULL, 0),
        window(2, 100, 1),
        window(3, 300, 2),
        window(4, 500, 3),
    ];
    let advice = run(&layers);
    assert_budget(&advice, 4);
    assert_eq!(composed(&advice).len(), 2);
    assert!(advice.compose_run().is_some());
}

// Five and six RGB layers: one plane still goes to the target, so the other
// two planes hold two layers and the rest are composed.
#[test]
fn five_and_six_rgb_layers_keep_two_on_planes() {
    let five = [
        layer(1, FULL, FULL, 0),
        window(2, 100, 1),
        window(3, 300, 2),
        window(4, 500, 3),
        window(5, 700, 4),
    ];
    let advice = run(&five);
    assert_budget(&advice, 5);
    assert_eq!(composed(&advice).len(), 3);

    let six = [
        layer(1, FULL, FULL, 0),
        window(2, 100, 1),
        window(3, 300, 2),
        window(4, 500, 3),
        window(5, 700, 4),
        window(6, 900, 5),
    ];
    let advice = run(&six);
    assert_budget(&advice, 6);
    assert_eq!(composed(&advice).len(), 4);
}

// Mixed formats: NV12 is listed on plane 42 only, so an NV12 layer is either
// on plane 42 or composed.
#[test]
fn nv12_layer_among_four_is_on_plane_42_or_composed() {
    let layers = [
        layer(1, FULL, FULL, 0),
        window(2, 100, 1),
        window(7, 300, 2),
        window(4, 500, 3),
    ];
    let advice = run(&layers);
    assert_budget(&advice, 4);
    if let Some(plane) = placements(&advice)[2] {
        assert_eq!(plane, 42, "NV12 is listed on plane 42 only");
    }
}

// Mixed zpos: frame order differs from stacking order and two layers share a
// z. The composed layers are still a contiguous run of the stacking order.
#[test]
fn composed_layers_are_a_contiguous_run_in_stacking_order() {
    // Stacking order, bottom first: idx 2 (z0), idx 0 (z1), idx 3 (z1), idx 1 (z4).
    let layers = [
        window(2, 100, 1),
        window(3, 300, 4),
        layer(1, FULL, FULL, 0),
        window(4, 500, 1),
    ];
    let advice = run(&layers);
    assert_budget(&advice, 4);
    let (low, high) = advice.compose_run().expect("a run");
    assert_eq!(high - low + 1, 2);
    let order = [2usize, 0, 3, 1];
    let mut in_run: Vec<usize> = order[low..=high].to_vec();
    in_run.sort_unstable();
    assert_eq!(in_run, composed(&advice));
}

// The choice is stable: the same frame advised repeatedly gives the same
// advice, for 4, 5 and 6 layers with mixed formats.
#[test]
fn choice_is_stable_across_repeated_identical_frames() {
    let mut all = vec![layer(1, FULL, FULL, 0)];
    for n in 1..6u32 {
        let buffer = if n == 3 { 7 } else { n + 1 };
        all.push(window(buffer, 100 + 150 * n as i32, n as i32));
    }
    for count in 4..=6 {
        let layers = &all[..count];
        let first = run(layers);
        for _ in 0..20 {
            assert_eq!(run(layers), first, "{count} layers");
        }
        assert_budget(&first, count);
    }
}

// Swapping a layer's buffer for another of the same shape keeps the placement.
#[test]
fn placement_does_not_depend_on_which_same_shaped_buffer_is_shown() {
    let a = [
        layer(1, FULL, FULL, 0),
        window(2, 100, 1),
        window(3, 300, 2),
        window(4, 500, 3),
        window(5, 700, 4),
    ];
    let mut b = a;
    b[1].buffer = BufferId(6);
    assert_eq!(placements(&run(&a)), placements(&run(&b)));
}

// `compose: None` forbids composition: an over-committed frame reports every
// layer as composed with no target, and the run is the whole stack.
#[test]
fn without_a_target_every_layer_is_reported_composed() {
    let layers = [
        layer(1, FULL, FULL, 0),
        window(2, 100, 1),
        window(3, 300, 2),
        window(4, 500, 3),
    ];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let advice = advise(
        &frame,
        &observed_caps(),
        &buffers(),
        &AdviseOptions::default(),
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(advice.compose().is_none());
    assert_eq!(composed(&advice), [0, 1, 2, 3]);
    assert_eq!(advice.compose_run(), None, "no target, so no run");
}
