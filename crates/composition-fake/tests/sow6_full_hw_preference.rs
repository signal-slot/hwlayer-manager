//! SoW §6 items 2 and 4: layers are scanned out directly or assigned to
//! hardware planes, and a fully hardware-composed frame is preferred when one
//! exists, without any promise of globally optimal energy or bandwidth use.
//!
//! What the planner does (crates/composition-core/src/planner.rs): a bounded
//! depth-first search over layers from bottom to top, trying planes in the
//! order of `Capabilities::planes`. It returns the *first* legal assignment in
//! that order. There is no cost model; "prefer full hardware" holds because
//! the only alternative to a full assignment is a rejected frame (there is no
//! GPU fallback), so any plan it returns is fully hardware-composed.
//!
//! Complements planner.rs, advise_vs_plan.rs and advise_scenes.rs, which are
//! not repeated here.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, ScaleLimits, SearchLimits, Size, Verdict, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const HALF: Rect = Rect::new(0, 0, 640, 360);

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const RGB565: PixelFormat = PixelFormat::RGB565;

fn plane(id: u32, kind: PlaneKind, zpos: Zpos, formats: &[PixelFormat]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for format in formats {
        caps.formats.push(FormatModifier::linear(*format)).unwrap();
    }
    caps
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for plane in planes {
        caps.planes.push(*plane).unwrap();
    }
    caps
}

/// Buffer `i + 1` is full-screen with `formats[i]`, ready to be shown.
fn engine(caps: Capabilities, formats: &[PixelFormat]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (i, format) in formats.iter().enumerate() {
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

fn validate(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<Plan, Error> {
    engine.validate(&Frame {
        output: OUT,
        layers,
    })
}

/// Seeded generator; no external crates.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as u32) % bound
    }
}

// ---- (1) completeness against a brute force --------------------------------

/// What the brute force knows about a plane and a layer; deliberately written
/// from the SoW rules, not from the planner's code.
struct Case {
    planes: Vec<PlaneCaps>,
    /// (format of the buffer, scaled, z_order) per layer, in frame order.
    layers: Vec<(PixelFormat, bool, i32)>,
}

fn plane_takes(plane: &PlaneCaps, format: PixelFormat, scaled: bool) -> bool {
    plane.formats.iter().any(|f| f.format == format) && (!scaled || plane.scaling.is_some())
}

/// Is there an injective layer-to-plane mapping with strictly increasing
/// stacking positions, bottom layer first (stable for equal z_order)?
fn brute_force(case: &Case) -> bool {
    let mut order: Vec<usize> = (0..case.layers.len()).collect();
    order.sort_by_key(|&i| case.layers[i].2); // stable
    fn go(case: &Case, order: &[usize], depth: usize, used: u32, below: Option<i32>) -> bool {
        if depth == order.len() {
            return true;
        }
        let (format, scaled, _) = case.layers[order[depth]];
        for (p, plane) in case.planes.iter().enumerate() {
            if used & (1 << p) != 0 || !plane_takes(plane, format, scaled) {
                continue;
            }
            // Lowest position above `below` the plane can take.
            let z = match (plane.zpos, below) {
                (Zpos::Fixed(z), None) => Some(z),
                (Zpos::Fixed(z), Some(b)) => (z > b).then_some(z),
                (Zpos::Range { min, max }, None) => (min <= max).then_some(min),
                (Zpos::Range { min, max }, Some(b)) => {
                    let z = min.max(b + 1);
                    (z <= max).then_some(z)
                }
            };
            if let Some(z) = z {
                if go(case, order, depth + 1, used | (1 << p), Some(z)) {
                    return true;
                }
            }
        }
        false
    }
    go(case, &order, 0, 0, None)
}

fn random_case(rng: &mut Lcg) -> Case {
    let formats = [XRGB, ARGB, RGB565];
    let plane_count = 2 + rng.next(3) as usize; // 2..=4
    let layer_count = 1 + rng.next(4) as usize; // 1..=4
    let planes = (0..plane_count)
        .map(|i| {
            let zpos = if rng.next(2) == 0 {
                Zpos::Fixed(rng.next(5) as i32)
            } else {
                let min = rng.next(3) as i32;
                Zpos::Range {
                    min,
                    max: min + rng.next(4) as i32,
                }
            };
            let accepted: Vec<PixelFormat> = formats
                .iter()
                .copied()
                .filter(|_| rng.next(3) != 0)
                .collect();
            let mut p = plane(i as u32 + 1, PlaneKind::Overlay, zpos, &accepted);
            if rng.next(2) == 0 {
                p.scaling = Some(ScaleLimits {
                    max_upscale: 4 << 16,
                    max_downscale: 4 << 16,
                });
            }
            p
        })
        .collect();
    let layers = (0..layer_count)
        .map(|_| {
            (
                formats[rng.next(3) as usize],
                rng.next(4) == 0,
                rng.next(3) as i32,
            )
        })
        .collect();
    Case { planes, layers }
}

#[test]
fn validate_finds_a_full_assignment_whenever_one_exists() {
    let mut rng = Lcg(0x5011_c0de);
    let (mut feasible, mut infeasible) = (0, 0);
    for round in 0..1500 {
        let case = random_case(&mut rng);
        let formats = [XRGB, ARGB, RGB565];
        let mut engine = engine(caps(&case.planes), &formats);
        // Scaled layers show a half-size source on the full screen (x2).
        let layers: Vec<Layer> = case
            .layers
            .iter()
            .map(|&(format, scaled, z)| {
                let buffer = formats.iter().position(|f| *f == format).unwrap() as u32 + 1;
                let source = if scaled { HALF } else { FULL };
                Layer::new(BufferId(buffer), source, FULL, z)
            })
            .collect();
        let expected = brute_force(&case);
        let result = validate(&mut engine, &layers);
        if expected {
            feasible += 1;
            let plan = result.unwrap_or_else(|e| {
                panic!("round {round}: a full assignment exists but validate said {e:?}")
            });
            // A returned plan is fully hardware-composed: every layer is on
            // its own plane.
            assert_eq!(plan.assignments().len(), layers.len());
        } else {
            infeasible += 1;
            assert!(
                matches!(result, Err(Error::Plan(PlanError::NoPlane { .. }))),
                "round {round}: no assignment exists, expected NoPlane, got {result:?}"
            );
        }
    }
    // Guard against a generator that only produces one kind of case.
    assert!(
        feasible > 150 && infeasible > 150,
        "{feasible}/{infeasible}"
    );
}

// ---- (2) direct scanout of one full-screen layer ----------------------------

#[test]
fn single_full_screen_layer_is_scanned_out_on_the_primary_plane_unscaled() {
    let mut primary = plane(10, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB]);
    primary.full_output_only = true;
    // An overlay that cannot take the buffer's format must not attract it.
    let overlay = plane(11, PlaneKind::Overlay, Zpos::Fixed(1), &[ARGB]);
    let mut engine = engine(caps(&[primary, overlay]), &[XRGB]);
    let plan = validate(&mut engine, &[Layer::new(BufferId(1), FULL, FULL, 0)]).unwrap();
    let [a] = plan.assignments() else {
        panic!("one layer, one assignment: {:?}", plan.assignments());
    };
    assert_eq!((a.layer, a.plane, a.zpos), (0, PlaneId(10), 0));
    // Direct scanout: the plane shows the whole buffer, 1:1, no scaler used.
    assert_eq!(a.source, FULL);
    assert_eq!(a.destination, FULL);
}

#[test]
fn a_scaler_less_primary_refuses_a_scaled_layer_rather_than_scaling() {
    let mut primary = plane(10, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB]);
    primary.full_output_only = true;
    let mut engine = engine(caps(&[primary]), &[XRGB]);
    let result = validate(&mut engine, &[Layer::new(BufferId(1), HALF, FULL, 0)]);
    assert!(
        matches!(
            result,
            Err(Error::Plan(PlanError::NoPlane { layer: 0, .. }))
        ),
        "{result:?}"
    );
}

// ---- (3) determinism ---------------------------------------------------------

#[test]
fn the_same_frame_and_caps_give_the_same_plan() {
    let mut rng = Lcg(0xdede);
    let formats = [XRGB, ARGB, RGB565];
    let mut compared = 0;
    for _ in 0..300 {
        let case = random_case(&mut rng);
        let layers: Vec<Layer> = case
            .layers
            .iter()
            .map(|&(format, scaled, z)| {
                let buffer = formats.iter().position(|f| *f == format).unwrap() as u32 + 1;
                Layer::new(BufferId(buffer), if scaled { HALF } else { FULL }, FULL, z)
            })
            .collect();
        let first = validate(&mut engine(caps(&case.planes), &formats), &layers);
        // Fresh engines, and the same engine asked again.
        let mut again = engine(caps(&case.planes), &formats);
        let second = validate(&mut again, &layers);
        let third = validate(&mut again, &layers);
        assert_eq!(first, second);
        assert_eq!(second, third);
        compared += first.is_ok() as u32;
    }
    assert!(compared > 20, "{compared}");
}

// ---- (4) first legal plan in search order, no optimality claim ----------------

/// Collects every legal assignment by refusing each one.
struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == BufferId(1)).then_some(BufferInfo {
            size: SCREEN,
            format: XRGB,
            modifier: Modifier::LINEAR,
        })
    }
}

fn legal_plans(caps: &Capabilities, layers: &[Layer]) -> Vec<Vec<(usize, u32)>> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    let mut all = Vec::new();
    let result = composition_core::planner::plan_with(
        &frame,
        caps,
        &Buffers,
        SearchLimits::default(),
        |p: &Plan| {
            all.push(
                p.assignments()
                    .iter()
                    .map(|a| (a.layer, a.plane.0))
                    .collect(),
            );
            Verdict::TryNext
        },
    );
    assert!(matches!(result, Err(PlanError::BackendRejected { .. })));
    all
}

/// Several legal plans exist; the planner returns the first in its search
/// order (planes in `Capabilities::planes` order, bottom layer first). It does
/// not compare them: nothing here claims the result is best for energy or
/// memory bandwidth, and reordering the plane list changes the answer.
#[test]
fn the_first_legal_plan_in_search_order_is_returned_without_ranking() {
    let a = plane(
        1,
        PlaneKind::Overlay,
        Zpos::Range { min: 0, max: 3 },
        &[XRGB],
    );
    let b = plane(
        2,
        PlaneKind::Overlay,
        Zpos::Range { min: 0, max: 3 },
        &[XRGB],
    );
    let layers = [
        Layer::new(BufferId(1), FULL, FULL, 0),
        Layer::new(BufferId(1), FULL, FULL, 1),
    ];

    let forward = caps(&[a, b]);
    let candidates = legal_plans(&forward, &layers);
    assert_eq!(candidates, [[(0, 1), (1, 2)], [(0, 2), (1, 1)]]);
    let chosen = composition_core::planner::plan(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &forward,
        &Buffers,
    )
    .unwrap();
    let chosen: Vec<_> = chosen
        .assignments()
        .iter()
        .map(|x| (x.layer, x.plane.0))
        .collect();
    assert_eq!(chosen, candidates[0]);

    // Same planes listed the other way round: a different, equally legal plan.
    let backward = caps(&[b, a]);
    let chosen = composition_core::planner::plan(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &backward,
        &Buffers,
    )
    .unwrap();
    let chosen: Vec<_> = chosen
        .assignments()
        .iter()
        .map(|x| (x.layer, x.plane.0))
        .collect();
    assert_eq!(chosen, [(0, 2), (1, 1)]);
}

// ---- (5) the default search limits ---------------------------------------------

/// `n` layers on `n` planes. Every plane takes XRGB; only plane 1 takes ARGB,
/// and the top layer is the one that needs ARGB. A full assignment exists (the
/// top layer on plane 1, the others on the rest), but depth-first search in
/// plane order puts the bottom layers on plane 1 first and has to exhaust
/// every permutation of the lower layers before moving the bottom one.
fn adversarial(n: usize) -> (Engine<FakeBackend>, Vec<Layer>) {
    let planes: Vec<PlaneCaps> = (0..n)
        .map(|i| {
            let formats: &[PixelFormat] = if i == 0 { &[XRGB, ARGB] } else { &[XRGB] };
            plane(
                i as u32 + 1,
                PlaneKind::Overlay,
                Zpos::Range {
                    min: 0,
                    max: n as i32,
                },
                formats,
            )
        })
        .collect();
    let engine = engine(caps(&planes), &[XRGB, ARGB]);
    let layers = (0..n)
        .map(|i| {
            let buffer = if i == n - 1 { 2 } else { 1 };
            Layer::new(BufferId(buffer), FULL, FULL, i as i32)
        })
        .collect();
    (engine, layers)
}

/// Finding: the default limit of 20 000 search steps is not enough for a
/// frame of ten layers on ten planes with one badly placed constraint, although
/// a full assignment exists. validate then reports `LimitExceeded`, i.e. the
/// frame is rejected even though hardware could show it. Real display
/// controllers have far fewer planes, but the limit is hit at 9-10 layers.
/// This test pins the behaviour as found; the ignored test below states the
/// correct behaviour.
#[test]
fn finding_default_limits_can_miss_a_full_assignment() {
    // Small cases are fine: 5 layers solve well inside the limit.
    let (mut small, layers) = adversarial(5);
    assert!(validate(&mut small, &layers).is_ok());

    let (mut engine, layers) = adversarial(10);
    let result = validate(&mut engine, &layers);
    assert_eq!(result, Err(Error::Plan(PlanError::LimitExceeded)));

    // With room to search, the same frame is found: it was a limit, not a
    // lack of an assignment.
    engine.set_search_limits(SearchLimits {
        steps: 100_000_000,
        ..SearchLimits::default()
    });
    let plan = validate(&mut engine, &layers).unwrap();
    assert_eq!(plan.assignments().len(), 10);
}

#[test]
#[ignore = "defect: default SearchLimits report LimitExceeded for a feasible 10-layer frame"]
fn default_limits_find_a_full_assignment_when_one_exists() {
    let (mut engine, layers) = adversarial(10);
    let plan = validate(&mut engine, &layers).expect("a full assignment exists");
    assert_eq!(plan.assignments().len(), 10);
}
