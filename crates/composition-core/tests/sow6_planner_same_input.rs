//! SoW §6: the planner is a pure function of its input.
//!
//! The same `Capabilities` and `Frame` must give an identical `Plan`, or an
//! identical error with identical `RejectReasons`, whether the call is
//! repeated, made on a fresh planner or `Engine`, or made after other frames
//! were planned in between (no hidden state).
//!
//! Scope is small by design: 7 hand-built scenes plus `SEEDS.len()` (at most
//! 64) scenes from fixed seeds and a tiny LCG, each with at most 4 layers and
//! 4 planes. Every loop below is bounded by those constants; there is no
//! search over the scene space.

use composition_core::planner::{plan, plan_with};
use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    DisplayBackend, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, ScaleLimits, SearchLimits,
    Size, SubmissionId, Transform, Verdict, Zpos,
};

const MAX_SCENE_LAYERS: usize = 4;
const MAX_SCENE_PLANES: usize = 4;
const OUT: OutputId = OutputId(1);

/// Fixed seeds: 48 of them, below the cap of 64.
const SEEDS: [u64; 48] = [
    1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
    97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191,
    193, 197, 199, 211,
];

/// Tiny dependency-free linear congruential generator.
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
}

#[derive(Clone, Debug)]
struct Scene {
    name: String,
    caps: Capabilities,
    buffers: Vec<(BufferId, BufferInfo)>,
    layers: Vec<Layer>,
    /// Stub backend rule: reject assignments that put layer 0 on the plane
    /// with this index (`None`: accept everything).
    reject_layer0_on: Option<usize>,
    /// Stub backend rejects every assignment.
    reject_all: bool,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers.iter().find(|b| b.0 == buffer).map(|b| b.1)
    }
}

fn rejects(reject_layer0_on: Option<usize>, reject_all: bool, p: &Plan) -> bool {
    let hit = reject_layer0_on.is_some_and(|idx| {
        p.assignments()
            .iter()
            .any(|a| a.layer == 0 && a.plane_index == idx)
    });
    reject_all || hit
}

impl Scene {
    fn frame(&self) -> Frame<'_> {
        Frame {
            output: OUT,
            layers: &self.layers,
        }
    }
}

fn info(w: u32, h: u32, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(w, h),
        format,
        modifier: Modifier::LINEAR,
    }
}

fn plane(id: u32, kind: PlaneKind, zpos: Zpos, formats: &[PixelFormat]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    for &format in formats {
        p.formats
            .push(FormatModifier {
                format,
                modifier: Modifier::LINEAR,
            })
            .unwrap();
    }
    p
}

fn caps(planes: Vec<PlaneCaps>) -> Capabilities {
    assert!(planes.len() <= MAX_SCENE_PLANES);
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(64, 48),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        c.planes.push(p).unwrap();
    }
    c
}

fn layer(id: u32, w: u32, h: u32, dst: Rect, z: i32) -> Layer {
    Layer::new(BufferId(id), Rect::new(0, 0, w, h), dst, z)
}

fn scene(name: &str, caps: Capabilities, layers: Vec<Layer>, bufs: &[(u32, BufferInfo)]) -> Scene {
    assert!(layers.len() <= MAX_SCENE_LAYERS);
    Scene {
        name: name.into(),
        caps,
        buffers: bufs.iter().map(|(i, b)| (BufferId(*i), *b)).collect(),
        layers,
        reject_layer0_on: None,
        reject_all: false,
    }
}

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const FULL: Rect = Rect::new(0, 0, 64, 48);

fn named_scenes() -> Vec<Scene> {
    let two_planes = || {
        caps(vec![
            plane(10, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB, ARGB]),
            plane(
                11,
                PlaneKind::Overlay,
                Zpos::Range { min: 1, max: 3 },
                &[ARGB],
            ),
        ])
    };
    let mut scenes = vec![
        scene(
            "single layer, single plane",
            caps(vec![plane(10, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB])]),
            vec![layer(1, 64, 48, FULL, 0)],
            &[(1, info(64, 48, XRGB))],
        ),
        scene(
            "two layers, two planes",
            two_planes(),
            vec![
                layer(1, 64, 48, FULL, 0),
                layer(2, 16, 16, Rect::new(8, 8, 16, 16), 1),
            ],
            &[(1, info(64, 48, XRGB)), (2, info(16, 16, ARGB))],
        ),
        // Nothing takes NV12: NoPlane with reject reasons.
        scene(
            "unsupported format",
            two_planes(),
            vec![layer(1, 64, 48, FULL, 0)],
            &[(1, info(64, 48, PixelFormat::NV12))],
        ),
    ];
    // Needs a 4x upscale; the plane scales at most 2x.
    let mut scaler = plane(10, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB]);
    scaler.scaling = Some(ScaleLimits {
        max_upscale: 0x2_0000,
        max_downscale: 0x1_0000,
    });
    scenes.push(scene(
        "scale beyond limit",
        caps(vec![scaler]),
        vec![layer(1, 16, 12, FULL, 0)],
        &[(1, info(16, 12, XRGB))],
    ));
    scenes.push(scene(
        "unknown buffer",
        two_planes(),
        vec![layer(9, 64, 48, FULL, 0)],
        &[],
    ));
    // Legal assignments exist; the backend refuses the first and takes the
    // next, then (second variant) refuses all.
    let mut retry = scene(
        "backend refuses first assignment",
        caps(vec![
            plane(
                10,
                PlaneKind::Primary,
                Zpos::Range { min: 0, max: 2 },
                &[ARGB],
            ),
            plane(
                11,
                PlaneKind::Overlay,
                Zpos::Range { min: 0, max: 2 },
                &[ARGB],
            ),
        ]),
        vec![layer(1, 32, 24, Rect::new(0, 0, 32, 24), 0)],
        &[(1, info(32, 24, ARGB))],
    );
    retry.reject_layer0_on = Some(0);
    scenes.push(retry.clone());
    retry.name = "backend refuses all".into();
    retry.reject_layer0_on = None;
    retry.reject_all = true;
    scenes.push(retry);
    assert_eq!(scenes.len(), 7);
    scenes
}

fn seeded_scene(seed: u64) -> Scene {
    let mut r = Lcg(seed);
    let formats = [XRGB, ARGB, PixelFormat::RGB565, PixelFormat::NV12];
    let n_planes = 1 + r.below(MAX_SCENE_PLANES as u64) as usize;
    let mut planes = Vec::new();
    for i in 0..n_planes {
        let kind = [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Cursor][r.below(3) as usize];
        let zpos = if r.below(2) == 0 {
            Zpos::Fixed(i as i32)
        } else {
            Zpos::Range { min: 0, max: 3 }
        };
        let mut fs = Vec::new();
        for f in formats {
            if r.below(3) != 0 {
                fs.push(f);
            }
        }
        let mut p = plane(10 + i as u32, kind, zpos, &fs);
        if r.below(2) == 0 {
            p.scaling = Some(ScaleLimits {
                max_upscale: 0x1_0000 + r.below(0x2_0000) as u32,
                max_downscale: 0x1_0000 + r.below(0x2_0000) as u32,
            });
        }
        planes.push(p);
    }
    let n_layers = r.below(MAX_SCENE_LAYERS as u64 + 1) as usize;
    let mut layers = Vec::new();
    let mut bufs = Vec::new();
    for i in 0..n_layers {
        let (w, h) = (8 + r.below(57) as u32, 8 + r.below(41) as u32);
        let f = formats[r.below(4) as usize];
        let dst = if r.below(2) == 0 {
            FULL
        } else {
            Rect::new(
                r.below(16) as i32,
                r.below(16) as i32,
                1 + r.below(32) as u32,
                1 + r.below(24) as u32,
            )
        };
        let mut l = layer(i as u32 + 1, w, h, dst, i as i32 - r.below(2) as i32);
        if r.below(3) == 0 {
            l.blend = BlendMode::Premultiplied;
        }
        layers.push(l);
        bufs.push((i as u32 + 1, info(w, h, f)));
    }
    let mut s = scene(&format!("seed {seed}"), caps(planes), layers, &bufs);
    match r.below(4) {
        0 => s.reject_layer0_on = Some(r.below(n_planes as u64) as usize),
        1 => s.reject_all = r.below(4) == 0,
        _ => {}
    }
    s
}

fn all_scenes() -> Vec<Scene> {
    let mut v = named_scenes();
    assert!(SEEDS.len() <= 64);
    v.extend(SEEDS.iter().map(|&s| seeded_scene(s)));
    v
}

// ------------------------------------------------------------- planner side

/// Planner with default limits and the scene's stub backend rule.
fn run_planner(s: &Scene) -> Result<Plan, PlanError> {
    plan_with(&s.frame(), &s.caps, s, SearchLimits::default(), |p| {
        if rejects(s.reject_layer0_on, s.reject_all, p) {
            Verdict::TryNext
        } else {
            Verdict::Accept
        }
    })
}

#[test]
fn planner_repeated_calls_are_identical() {
    for s in all_scenes() {
        let first = run_planner(&s);
        for _ in 0..3 {
            assert_eq!(run_planner(&s), first, "{}", s.name);
        }
        // `plan` (no backend) is deterministic too.
        let bare = plan(&s.frame(), &s.caps, &s);
        assert_eq!(plan(&s.frame(), &s.caps, &s), bare, "{}", s.name);
    }
}

#[test]
fn planner_cloned_input_gives_identical_result() {
    // A deep copy of caps, buffers and layers stands in for "fresh planner
    // state": the planner keeps none, so only the input can matter.
    for s in all_scenes() {
        let copy = s.clone();
        assert_eq!(run_planner(&s), run_planner(&copy), "{}", s.name);
    }
}

#[test]
fn planner_has_no_hidden_state_across_other_frames() {
    let scenes = all_scenes();
    let baseline: Vec<_> = scenes.iter().map(run_planner).collect();
    // Replay in reverse order, so every scene runs after all the others.
    for (s, want) in scenes.iter().zip(&baseline).rev() {
        assert_eq!(&run_planner(s), want, "{}", s.name);
    }
    // And interleaved with an unrelated scene before each call.
    let noise = &scenes[1];
    for (s, want) in scenes.iter().zip(&baseline) {
        let _ = run_planner(noise);
        assert_eq!(&run_planner(s), want, "{}", s.name);
    }
}

#[test]
fn planner_errors_carry_identical_reject_reasons() {
    let mut no_plane = 0;
    for s in all_scenes() {
        let a = run_planner(&s);
        let b = run_planner(&s);
        if let (
            Err(PlanError::NoPlane {
                layer: la,
                reasons: ra,
            }),
            Err(PlanError::NoPlane {
                layer: lb,
                reasons: rb,
            }),
        ) = (a, b)
        {
            no_plane += 1;
            assert_eq!((la, ra), (lb, rb), "{}", s.name);
            assert_eq!(format!("{ra:?}"), format!("{rb:?}"), "{}", s.name);
        }
    }
    assert!(no_plane >= 1, "the scene set must exercise NoPlane");
}

#[test]
fn scene_set_exercises_success_and_failure() {
    let results: Vec<_> = all_scenes().iter().map(run_planner).collect();
    assert!(results.iter().any(|r| r.is_ok()));
    assert!(results.iter().any(|r| r.is_err()));
    assert!(results
        .iter()
        .any(|r| matches!(r, Err(PlanError::BackendRejected { .. }))));
}

// -------------------------------------------------------------- engine side

struct Stub {
    caps: Capabilities,
    reject_layer0_on: Option<usize>,
    reject_all: bool,
}

impl DisplayBackend for Stub {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        *caps = self.caps;
    }
    fn check(&mut self, _frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        if rejects(self.reject_layer0_on, self.reject_all, plan) {
            Err(BackendError::Rejected)
        } else {
            Ok(())
        }
    }
    fn commit(
        &mut self,
        _submission: SubmissionId,
        _frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        Err(BackendError::Rejected)
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        None
    }
}

fn engine_for(s: &Scene) -> Engine<Stub> {
    let mut e = Engine::new(Stub {
        caps: s.caps,
        reject_layer0_on: s.reject_layer0_on,
        reject_all: s.reject_all,
    });
    for (id, info) in &s.buffers {
        e.register_buffer(*id, *info).unwrap();
    }
    e
}

#[test]
fn engine_validate_repeated_and_fresh_instances_agree() {
    for s in all_scenes() {
        let mut e = engine_for(&s);
        let first = e.validate(&s.frame());
        for _ in 0..3 {
            assert_eq!(e.validate(&s.frame()), first, "{}", s.name);
        }
        let mut fresh = engine_for(&s);
        assert_eq!(fresh.validate(&s.frame()), first, "{}", s.name);
    }
}

#[test]
fn engine_validate_has_no_hidden_state_across_other_frames() {
    for s in all_scenes() {
        let mut e = engine_for(&s);
        let first = e.validate(&s.frame());
        // Other frames on the same engine: empty, unknown output, and the
        // layers in reverse order.
        let _ = e.validate(&Frame {
            output: OUT,
            layers: &[],
        });
        let _ = e.validate(&Frame {
            output: OutputId(99),
            layers: &s.layers,
        });
        let reversed: Vec<Layer> = s.layers.iter().rev().copied().collect();
        let _ = e.validate(&Frame {
            output: OUT,
            layers: &reversed,
        });
        assert_eq!(e.validate(&s.frame()), first, "{}", s.name);
    }
}

#[test]
fn engine_validate_matches_planner() {
    // The engine's validate is the planner plus the backend check: same
    // assignments, same errors.
    for s in all_scenes() {
        let mut e = engine_for(&s);
        let via_engine = e.validate(&s.frame());
        let via_planner = run_planner(&s);
        match (via_engine, via_planner) {
            (Ok(a), Ok(b)) => {
                assert_eq!(a.output(), b.output(), "{}", s.name);
                assert_eq!(a.assignments(), b.assignments(), "{}", s.name);
            }
            (Err(Error::Plan(a)), Err(b)) => assert_eq!(a, b, "{}", s.name),
            (a, b) => panic!("{}: engine {a:?} vs planner {b:?}", s.name),
        }
    }
}
