//! SoW §6.2 (direct scanout) and §6.4 (full-hardware preference): `advise`
//! and the planner agree.
//!
//! `advise` documents that it plans the frame as it is first; the planner is
//! `plan_with` (the public wrapper of `plan_into`, same code path). Checked:
//!
//! * if the planner places the whole frame, `advise` reports every visible
//!   layer as `Placement::Plane` with the planner's own assignment, composes
//!   nothing and tries one candidate (§6.4: no GPU/software layer when a
//!   full-hardware assignment exists);
//! * the reverse: if `advise` reports the advice as direct, the planner
//!   places every visible layer with the same assignments (§6.2);
//! * if the planner fails and composition is forbidden, `advise` reports no
//!   layer on a plane.
//!
//! No energy or bandwidth optimality is claimed: only agreement between the
//! two. The generator is a seeded LCG; no dependency. A failure prints the
//! case number and seed.

use composition_core::planner::plan_with;
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, Assignment, BlendMode, Blocker, BufferId,
    BufferInfo, BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Placement, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind,
    Rect, ScaleLimits, SearchLimits, Size, Transform, Verdict, Zpos,
};

const SEED: u64 = 0x6ad1_5e00_c0de_0476;
const CASES: u64 = 400;
const OUT: OutputId = OutputId(0);
const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

struct Scene {
    caps: Capabilities,
    buffers: Vec<(BufferId, BufferInfo)>,
    layers: Vec<Layer>,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers
            .iter()
            .find(|(id, _)| *id == buffer)
            .map(|(_, info)| *info)
    }
}

const FORMATS: [PixelFormat; 3] = [
    PixelFormat::XRGB8888,
    PixelFormat::ARGB8888,
    PixelFormat::RGB565,
];
const BLENDS: [BlendMode; 3] = [
    BlendMode::Opaque,
    BlendMode::Premultiplied,
    BlendMode::Coverage,
];

fn compose_target() -> ComposeTarget {
    ComposeTarget {
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
        blend: BlendMode::Opaque,
    }
}

fn caps_with(planes: Vec<PlaneCaps>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(WIDTH, HEIGHT),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for plane in planes {
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// A plane with every format and blend mode, normal orientation, no scaling.
fn plain_plane(i: u32, kind: PlaneKind, zpos: Zpos) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id: PlaneId(10 + i),
        kind,
        outputs: 1,
        plane_alpha: true,
        zpos,
        ..PlaneCaps::default()
    };
    for format in FORMATS {
        plane.formats.push(FormatModifier::linear(format)).unwrap();
    }
    for blend in BLENDS {
        plane.blend_modes |= blend.mask();
    }
    plane.transforms = Transform::Normal.mask();
    plane
}

fn opaque_layer(i: u32, z: i32, rect: Rect) -> (BufferId, BufferInfo, Layer) {
    let id = BufferId(1 + i);
    let info = BufferInfo {
        size: Size::new(rect.width, rect.height),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    let layer = Layer::new(id, Rect::new(0, 0, rect.width, rect.height), rect, z);
    (id, info, layer)
}

fn stacked_scene(planes: Vec<PlaneCaps>, layer_count: u32) -> Scene {
    let mut buffers = Vec::new();
    let mut layers = Vec::new();
    for i in 0..layer_count {
        let (id, info, layer) = opaque_layer(i, i as i32, Rect::new(0, 0, 32, 24));
        buffers.push((id, info));
        layers.push(layer);
    }
    Scene {
        caps: caps_with(planes),
        buffers,
        layers,
    }
}

fn random_scene(rng: &mut Lcg) -> Scene {
    let plane_count = rng.range(1, 4) as u32;
    let mut planes = Vec::new();
    for i in 0..plane_count {
        let kind = if i == 0 {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        };
        let zpos = if rng.chance(50) {
            Zpos::Range {
                min: 0,
                max: rng.range(0, 3) as i32,
            }
        } else {
            Zpos::Fixed(i as i32)
        };
        let mut plane = plain_plane(i, kind, zpos);
        // Vary what the plane takes, but keep XRGB8888 + Opaque everywhere.
        plane.formats.clear();
        plane
            .formats
            .push(FormatModifier::linear(FORMATS[0]))
            .unwrap();
        for format in &FORMATS[1..] {
            if rng.chance(60) {
                plane.formats.push(FormatModifier::linear(*format)).unwrap();
            }
        }
        plane.blend_modes = BlendMode::Opaque.mask();
        for blend in &BLENDS[1..] {
            if rng.chance(80) {
                plane.blend_modes |= blend.mask();
            }
        }
        plane.plane_alpha = rng.chance(70);
        if rng.chance(50) {
            plane.scaling = Some(ScaleLimits {
                max_upscale: 0x1_0000 + rng.below(0x3_0000) as u32,
                max_downscale: 0x1_0000 + rng.below(0x3_0000) as u32,
            });
        }
        planes.push(plane);
    }
    let layer_count = rng.range(0, 6) as usize;
    let mut buffers = Vec::new();
    let mut layers = Vec::new();
    for i in 0..layer_count {
        let size = Size::new(rng.range(8, 64) as u32, rng.range(8, 48) as u32);
        let id = BufferId(1 + i as u32);
        buffers.push((
            id,
            BufferInfo {
                size,
                format: FORMATS[rng.below(3) as usize],
                modifier: Modifier::LINEAR,
            },
        ));
        let (dw, dh) = if rng.chance(60) {
            (size.width, size.height)
        } else {
            (rng.range(4, 64) as u32, rng.range(4, 48) as u32)
        };
        let dx = rng.range(0, (WIDTH - dw.min(WIDTH)) as i64) as i32;
        let dy = rng.range(0, (HEIGHT - dh.min(HEIGHT)) as i64) as i32;
        let mut layer = Layer::new(
            id,
            Rect::new(0, 0, size.width, size.height),
            Rect::new(dx, dy, dw, dh),
            rng.range(0, 4) as i32,
        );
        layer.blend = BLENDS[rng.below(3) as usize];
        if rng.chance(15) {
            layer.destination.x = rng.range(-80, 80) as i32;
        }
        layers.push(layer);
    }
    Scene {
        caps: caps_with(planes),
        buffers,
        layers,
    }
}

fn frame(scene: &Scene) -> Frame<'_> {
    Frame {
        output: OUT,
        layers: &scene.layers,
    }
}

fn run_advise(scene: &Scene, compose: Option<ComposeTarget>) -> Result<Advice, AdviceError> {
    let options = AdviseOptions {
        compose,
        ..AdviseOptions::default()
    };
    advise(&frame(scene), &scene.caps, scene, &options, |_, _| {
        Verdict::Accept
    })
}

fn run_plan(scene: &Scene) -> Result<Plan, PlanError> {
    plan_with(
        &frame(scene),
        &scene.caps,
        scene,
        SearchLimits::default(),
        |_| Verdict::Accept,
    )
}

/// Layers on a plane in the advice.
fn on_planes(advice: &Advice) -> Vec<Assignment> {
    advice
        .layers()
        .iter()
        .filter_map(|l| match l.placement {
            Placement::Plane(a) => Some(a),
            _ => None,
        })
        .collect()
}

/// The agreement checks for one scene; `label` names it in failures.
/// Returns `(planner_ok, composed_advice_ok)`.
fn check_agreement(scene: &Scene, label: &str) -> (bool, bool) {
    let planned = run_plan(scene);
    let with_compose = run_advise(scene, Some(compose_target()));
    let without = run_advise(scene, None);

    match planned {
        Ok(plan) => {
            // §6.4: a full-hardware assignment exists, advise returns it.
            let advice = with_compose.unwrap_or_else(|e| panic!("{label}: advise {e:?}"));
            assert!(advice.is_direct(), "{label}: direct frame must be direct");
            assert!(advice.compose().is_none() && advice.compose_run().is_none());
            assert_eq!(advice.candidates(), 1, "{label}");
            // §6.2: per-layer placement is the planner's.
            let mut advised = on_planes(&advice);
            advised.sort_by_key(|a| a.layer);
            let mut planned_assignments = plan.assignments().to_vec();
            planned_assignments.sort_by_key(|a| a.layer);
            assert_eq!(advised, planned_assignments, "{label}");
            for (i, l) in advice.layers().iter().enumerate() {
                let placed = plan.assignments().iter().any(|a| a.layer == i);
                match l.placement {
                    Placement::Plane(_) => assert!(placed, "{label}: layer {i}"),
                    Placement::Hidden => assert!(!placed, "{label}: layer {i}"),
                    Placement::Compose => panic!("{label}: layer {i} composed"),
                }
                assert_eq!(l.blocker, Blocker::None, "{label}: layer {i}");
            }
            // Forbidding composition changes nothing when none is needed.
            assert_eq!(without, Ok(advice), "{label}");
            (true, true)
        }
        Err(plan_error) => {
            // The planner failed: advise must not claim a direct frame.
            if let Ok(advice) = &with_compose {
                assert!(
                    !advice.is_direct(),
                    "{label}: {plan_error:?} but advice direct"
                );
                assert!(advice.compose().is_some(), "{label}");
                assert!(
                    advice
                        .layers()
                        .iter()
                        .any(|l| l.placement == Placement::Compose),
                    "{label}: failing frame needs a composed layer"
                );
            }
            // Without composition no layer is claimed to be on a plane.
            if let Ok(advice) = &without {
                assert!(!advice.is_direct(), "{label}");
                assert!(advice.compose().is_none(), "{label}");
                assert!(on_planes(advice).is_empty(), "{label}");
            }
            (false, with_compose.is_ok())
        }
    }
}

#[test]
fn seeded_scenes_agree() {
    let mut rng = Lcg(SEED);
    let (mut direct, mut composed) = (0, 0);
    for n in 0..CASES {
        let scene = random_scene(&mut rng);
        let label = format!("case {n}, seed {SEED:#x}");
        let (planner_ok, advice_ok) = check_agreement(&scene, &label);
        direct += planner_ok as u32;
        composed += (!planner_ok && advice_ok) as u32;
    }
    // Both sides are exercised, or the scenes prove nothing.
    assert!(
        direct > 40 && composed > 40,
        "direct {direct} composed {composed}"
    );
}

#[test]
fn zero_layers() {
    let scene = stacked_scene(vec![plain_plane(0, PlaneKind::Primary, Zpos::Fixed(0))], 0);
    assert_eq!(check_agreement(&scene, "zero layers"), (true, true));
    let advice = run_advise(&scene, Some(compose_target())).unwrap();
    assert!(advice.layers().is_empty() && advice.is_direct());
    assert!(run_plan(&scene).unwrap().assignments().is_empty());
}

#[test]
fn more_layers_than_planes_composes_some() {
    let scene = stacked_scene(
        vec![
            plain_plane(0, PlaneKind::Primary, Zpos::Fixed(0)),
            plain_plane(1, PlaneKind::Overlay, Zpos::Fixed(1)),
        ],
        3,
    );
    assert!(run_plan(&scene).is_err());
    assert_eq!(check_agreement(&scene, "3 layers, 2 planes"), (false, true));
    let advice = run_advise(&scene, Some(compose_target())).unwrap();
    assert!(!advice.is_direct() && advice.compose().is_some());
    let composed = advice
        .layers()
        .iter()
        .filter(|l| l.placement == Placement::Compose)
        .count();
    // Two layers share one composition target; the rest stay on planes.
    assert!(composed >= 2, "composed {composed}");
    assert_eq!(advice.promoted() + composed, 3);
    // Not claimed: that this split is the cheapest in energy or bandwidth.
}

#[test]
fn layer_count_equal_to_plane_count_is_direct() {
    let scene = stacked_scene(
        vec![
            plain_plane(0, PlaneKind::Primary, Zpos::Fixed(0)),
            plain_plane(1, PlaneKind::Overlay, Zpos::Fixed(1)),
            plain_plane(2, PlaneKind::Overlay, Zpos::Fixed(2)),
        ],
        3,
    );
    assert_eq!(check_agreement(&scene, "3 layers, 3 planes"), (true, true));
    assert_eq!(on_planes(&run_advise(&scene, None).unwrap()).len(), 3);
}

#[test]
fn one_plane_shared_by_every_layer() {
    let mut scene = stacked_scene(vec![plain_plane(0, PlaneKind::Primary, Zpos::Fixed(0))], 4);
    assert!(run_plan(&scene).is_err());
    assert_eq!(check_agreement(&scene, "4 layers, 1 plane"), (false, true));
    // Without composition no layer is claimed scannable.
    assert_eq!(run_advise(&scene, None).unwrap().promoted(), 0);
    // With it, the one plane carries at most the composition target.
    let advice = run_advise(&scene, Some(compose_target())).unwrap();
    assert_eq!(advice.promoted(), 0);

    // One layer on the one plane: direct, and the reverse holds.
    scene.layers.truncate(1);
    scene.buffers.truncate(1);
    assert_eq!(check_agreement(&scene, "1 layer, 1 plane"), (true, true));
}
