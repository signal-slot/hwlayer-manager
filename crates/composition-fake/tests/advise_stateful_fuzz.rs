//! Frame-SEQUENCE fuzz harness for the stateful advisory planner
//! (`docs/engine-advise-stateful-design.md` §6), stateless half.
//!
//! This file holds what a later item (stateful-fake-fuzz) needs to compare
//! `advise_with_memory` with `advise`: a deterministic seeded generator of
//! frame sequences over models of the fake topologies, stable per-layer
//! `u64` keys, a random `Committed` / `CommitFailed` outcome stream, and a
//! legality checker for one `Advice`. The only advice test here runs the
//! stateless `composition_core::advise::advise` on every step of a few
//! hundred sequences and asserts no panic, an `Ok` result (or a listed
//! budget error) and legality. The stateful tests at the end compare
//! `advise_with_memory` with it (zero equivalence, epoch change), check
//! legality, determinism and a constant `size_of` under random hold and
//! time to live with random outcome reports, and the key-count error.
//!
//! Sources: the splitmix64 `Rng`, `Buffers`, the check and the reduced-frame
//! legality check are copied in shape from `advise_fuzz.rs`; the topologies
//! are compact MODELS (not hardware results) of the plane sets in
//! `advise_scenes.rs` (RK3588 video ports), `topology_bcm2711.rs`,
//! `topology_bcm2712.rs` and `topology_stm32mp257.rs`, with a scaling claim
//! on some planes so that a scaling toggle can make a layer plane-illegal.
//!
//! `COMPOSITION_STATEFUL_FUZZ_SEQUENCES` and `COMPOSITION_STATEFUL_FUZZ_SEED`
//! change the number of sequences (default 300) and the seed.
#![forbid(unsafe_code)]

use composition_core::advise_stateful::{
    advise_with_memory, report_outcome, reset, AdviseMemory, Outcome, StatefulAdvice,
    StatefulError, StatefulOptions, MAX_REFUSALS,
};
use composition_core::fixed::FixedVec;
use composition_core::planner::plan_with;
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, Assignment, BlendMode, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, ScaleLimits,
    SearchLimits, Size, Verdict, Zpos,
};

const DEFAULT_SEQUENCES: u32 = 300;
const DEFAULT_SEED: u64 = 0x57a7_efd1_5eed_0001;
const STEPS: usize = 24;
/// Fewer than the planner's maximum so the search stays fast in debug.
const MAX_SEQ_LAYERS: usize = 8;

/// splitmix64, copied from `advise_fuzz.rs`.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..bound`; `bound` must be at least 1.
    fn below(&mut self, bound: u32) -> u32 {
        ((self.next_u64() >> 32) as u32) % bound
    }

    fn chance(&mut self, num: u32, den: u32) -> bool {
        self.below(den) < num
    }
}

const XRGB: FormatModifier = FormatModifier::linear(PixelFormat::XRGB8888);
const ARGB: FormatModifier = FormatModifier::linear(PixelFormat::ARGB8888);
const RGB565: FormatModifier = FormatModifier::linear(PixelFormat::RGB565);
const NV12: FormatModifier = FormatModifier::linear(PixelFormat::NV12);
/// A format no plane lists: a layer on it is plane-illegal.
const ODD_FORMAT: PixelFormat = PixelFormat::fourcc(b"HWL0");

// ------------------------------------------------------------ topologies

fn base_plane(id: u32, kind: PlaneKind, outputs: u32, zpos: Zpos) -> PlaneCaps {
    PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        formats: FixedVec::from_slice(&[XRGB, ARGB, RGB565]).unwrap(),
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        zpos,
        ..PlaneCaps::default()
    }
}

fn caps_of(outputs: &[(u32, Size)], planes: Vec<PlaneCaps>) -> Capabilities {
    let mut caps = Capabilities::default();
    for &(id, size) in outputs {
        caps.outputs
            .push(OutputCaps {
                id: OutputId(id),
                size,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    for p in planes {
        caps.planes.push(p).unwrap();
    }
    caps
}

const HD: Size = Size::new(1920, 1080);

/// RK3588 video ports (plane ids and reach read from `advise_scenes.rs`):
/// two primaries, six shared overlays, the last four with NV12 and, as a
/// modelling choice, a 4x scaling claim. A third output no plane reaches.
fn rk3588() -> Capabilities {
    let spec = [
        (33, PlaneKind::Primary, 0b01, false),
        (39, PlaneKind::Primary, 0b10, false),
        (45, PlaneKind::Overlay, 0b11, false),
        (51, PlaneKind::Overlay, 0b11, false),
        (57, PlaneKind::Overlay, 0b11, true),
        (63, PlaneKind::Overlay, 0b11, true),
        (69, PlaneKind::Overlay, 0b11, true),
        (75, PlaneKind::Overlay, 0b11, true),
    ];
    let planes = spec
        .iter()
        .map(|&(id, kind, outputs, esmart)| {
            let mut p = base_plane(id, kind, outputs, Zpos::Range { min: 0, max: 7 });
            if esmart {
                p.formats.push(NV12).unwrap();
                p.scaling = Some(ScaleLimits {
                    max_upscale: 4 << 16,
                    max_downscale: 4 << 16,
                });
            }
            p
        })
        .collect();
    caps_of(&[(0, HD), (1, HD), (2, HD)], planes)
}

/// BCM2711 DSI view (`topology_bcm2711.rs`): the one primary that reaches
/// the CRTC, zpos fixed 0, and ten shared overlays 1..=17; no scaling claim
/// and no transforms (read from source). 720x1280.
fn bcm2711() -> Capabilities {
    let mut planes = vec![base_plane(79, PlaneKind::Primary, 1, Zpos::Fixed(0))];
    for i in 0..10 {
        planes.push(base_plane(
            127 + 11 * i,
            PlaneKind::Overlay,
            1,
            Zpos::Range { min: 1, max: 17 },
        ));
    }
    caps_of(&[(0, Size::new(720, 1280))], planes)
}

/// BCM2712 CRTC view (`topology_bcm2712.rs`): primary 83 and four overlays
/// 107, 118, ...; the model gives the overlays a 2x scaling claim.
fn bcm2712() -> Capabilities {
    let mut planes = vec![base_plane(83, PlaneKind::Primary, 1, Zpos::Fixed(0))];
    for i in 0..4 {
        let mut p = base_plane(
            107 + 11 * i,
            PlaneKind::Overlay,
            1,
            Zpos::Range { min: 1, max: 17 },
        );
        p.scaling = Some(ScaleLimits {
            max_upscale: 2 << 16,
            max_downscale: 2 << 16,
        });
        planes.push(p);
    }
    caps_of(&[(0, HD)], planes)
}

/// STM32MP257 LTDC (`topology_stm32mp257.rs`): planes 34, 42, 49, zpos
/// 0..=2, premultiplied blend only, no scaling, no transforms.
fn stm32mp257() -> Capabilities {
    let planes = [
        (34, PlaneKind::Primary),
        (42, PlaneKind::Overlay),
        (49, PlaneKind::Overlay),
    ]
    .iter()
    .map(|&(id, kind)| {
        let mut p = base_plane(id, kind, 1, Zpos::Range { min: 0, max: 2 });
        p.blend_modes = BlendMode::Premultiplied.mask();
        p.transforms = 0;
        p
    })
    .collect();
    caps_of(&[(0, HD)], planes)
}

type Topology = (&'static str, fn() -> Capabilities);

const TOPOLOGIES: [Topology; 4] = [
    ("rk3588", rk3588),
    ("bcm2711", bcm2711),
    ("bcm2712", bcm2712),
    ("stm32mp257", stm32mp257),
];

// ------------------------------------------------------------- sequences

/// Good buffers (formats planes list) and odd ones (format no plane lists).
/// A layer's buffer id is a slot of one of the two pools; changing it keeps
/// the layer's key and its size.
const GOOD_SLOTS: u32 = 3;
const ODD_SLOTS: u32 = 2;
const BUFFER_SIZES: [Size; 3] = [Size::new(64, 64), Size::new(256, 128), Size::new(320, 180)];

fn buffer_id(odd: bool, slot: u32, size_index: usize) -> BufferId {
    let pool = if odd { 100 } else { 0 };
    BufferId(1 + pool + slot * 3 + size_index as u32)
}

fn buffer_table() -> Vec<(BufferId, BufferInfo)> {
    let mut table = Vec::new();
    for odd in [false, true] {
        let slots = if odd { ODD_SLOTS } else { GOOD_SLOTS };
        for slot in 0..slots {
            for (si, size) in BUFFER_SIZES.iter().enumerate() {
                let format = if odd {
                    ODD_FORMAT
                } else if slot == 1 {
                    PixelFormat::ARGB8888
                } else {
                    PixelFormat::XRGB8888
                };
                table.push((
                    buffer_id(odd, slot, si),
                    BufferInfo {
                        size: *size,
                        format,
                        modifier: Modifier::LINEAR,
                    },
                ));
            }
        }
    }
    table
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

/// One layer of a sequence: the stable key and the knobs the generator turns.
#[derive(Clone, Copy, Debug)]
struct SeqLayer {
    /// Stable for the layer's whole life; what a caller passes as its layer
    /// key to the stateful advisor.
    key: u64,
    size_index: usize,
    slot: u32,
    /// Odd format: no plane lists it.
    odd: bool,
    /// Destination is the source scaled by 3/2: illegal on planes that
    /// claim no scaling.
    scaled: bool,
    x: i32,
    y: i32,
    z: i32,
}

impl SeqLayer {
    fn layer(&self) -> Layer {
        let size = BUFFER_SIZES[self.size_index];
        let (w, h) = if self.scaled {
            (size.width * 3 / 2, size.height * 3 / 2)
        } else {
            (size.width, size.height)
        };
        Layer::new(
            buffer_id(self.odd, self.slot, self.size_index),
            Rect::new(0, 0, size.width, size.height),
            Rect::new(self.x, self.y, w, h),
            self.z,
        )
    }
}

/// What a step did to the scene (kept for failure messages and so that a
/// later item can aim assertions at a kind of change).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Add,
    Remove,
    Move,
    Rebuffer,
    ToggleScale,
    ToggleFormat,
    None,
}

/// The outcome the caller reports for a step's advice. Local to this file:
/// the stateful module's own `Outcome` does not exist yet; map it by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepOutcome {
    Committed,
    CommitFailed,
}

#[derive(Clone, Debug)]
struct Step {
    edit: Edit,
    layers: Vec<SeqLayer>,
    outcome: StepOutcome,
}

impl Step {
    fn frame_layers(&self) -> Vec<Layer> {
        self.layers.iter().map(SeqLayer::layer).collect()
    }

    /// Layer keys in frame order, for the stateful advisor.
    fn keys(&self) -> Vec<u64> {
        self.layers.iter().map(|l| l.key).collect()
    }
}

struct Sequence {
    topology: &'static str,
    caps: Capabilities,
    output: OutputId,
    out_size: Size,
    compose: ComposeTarget,
    steps: Vec<Step>,
}

fn new_layer(rng: &mut Rng, next_key: &mut u64, out: Size, z: i32) -> SeqLayer {
    let key = *next_key;
    *next_key += 1;
    let mut layer = SeqLayer {
        key,
        size_index: rng.below(BUFFER_SIZES.len() as u32) as usize,
        slot: rng.below(GOOD_SLOTS),
        odd: rng.chance(1, 10),
        scaled: rng.chance(1, 5),
        x: 0,
        y: 0,
        z,
    };
    if layer.odd {
        layer.slot %= ODD_SLOTS;
    }
    place(rng, &mut layer, out);
    layer
}

/// Random position that keeps the (possibly scaled) destination on the output.
fn place(rng: &mut Rng, layer: &mut SeqLayer, out: Size) {
    let size = BUFFER_SIZES[layer.size_index];
    layer.x = rng.below(out.width - size.width * 3 / 2) as i32;
    layer.y = rng.below(out.height - size.height * 3 / 2) as i32;
}

fn gen_sequence(rng: &mut Rng) -> Sequence {
    let (topology, build) = TOPOLOGIES[rng.below(TOPOLOGIES.len() as u32) as usize];
    let caps = build();
    // Outputs no plane reaches are left out: the interest is in sequences
    // that mostly succeed.
    let reachable: Vec<&OutputCaps> = caps
        .outputs
        .iter()
        .enumerate()
        .filter(|(i, _)| caps.planes.iter().any(|p| p.outputs & (1 << i) != 0))
        .map(|(_, o)| o)
        .collect();
    let out = reachable[rng.below(reachable.len() as u32) as usize];
    let (output, out_size) = (out.id, out.size);
    let compose = ComposeTarget {
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
        blend: if rng.chance(1, 2) {
            BlendMode::Opaque
        } else {
            BlendMode::Premultiplied
        },
    };

    let mut next_key = 0x1000 + (rng.next_u64() & 0xffff_ffff) * 16;
    let mut z_counter = 0;
    let mut layers: Vec<SeqLayer> = Vec::new();
    for _ in 0..1 + rng.below(4) {
        layers.push(new_layer(rng, &mut next_key, out_size, z_counter));
        z_counter += 1;
    }
    let mut steps = Vec::with_capacity(STEPS);
    for i in 0..STEPS {
        let mut edit = Edit::None;
        // The first step is the initial scene; later ones edit it. A step
        // sometimes repeats the scene (a frame with no change).
        if i > 0 && !rng.chance(1, 5) {
            let n = layers.len();
            let pick = rng.below(n as u32) as usize;
            let other = rng.below(n as u32) as usize;
            edit = match rng.below(12) {
                0..=1 if n < MAX_SEQ_LAYERS => {
                    layers.push(new_layer(rng, &mut next_key, out_size, z_counter));
                    z_counter += 1;
                    Edit::Add
                }
                2..=3 if n > 1 => {
                    layers.remove(pick);
                    Edit::Remove
                }
                4..=5 => {
                    if rng.chance(1, 3) && n > 1 {
                        // Swap stacking with another layer.
                        let (zk, zj) = (layers[pick].z, layers[other].z);
                        layers[pick].z = zj;
                        layers[other].z = zk;
                    } else {
                        let mut l = layers[pick];
                        place(rng, &mut l, out_size);
                        layers[pick] = l;
                    }
                    Edit::Move
                }
                6..=7 => {
                    // The buffer id changes; key, size and format class stay.
                    let slots = if layers[pick].odd {
                        ODD_SLOTS
                    } else {
                        GOOD_SLOTS
                    };
                    layers[pick].slot = rng.below(slots);
                    Edit::Rebuffer
                }
                8..=9 => {
                    layers[pick].scaled = !layers[pick].scaled;
                    Edit::ToggleScale
                }
                10..=11 => {
                    let l = &mut layers[pick];
                    l.odd = !l.odd;
                    l.slot %= if l.odd { ODD_SLOTS } else { GOOD_SLOTS };
                    Edit::ToggleFormat
                }
                _ => Edit::None,
            };
        }
        steps.push(Step {
            edit,
            layers: layers.clone(),
            outcome: if rng.chance(1, 4) {
                StepOutcome::CommitFailed
            } else {
                StepOutcome::Committed
            },
        });
    }
    Sequence {
        topology,
        caps,
        output,
        out_size,
        compose,
        steps,
    }
}

// ---------------------------------------------------------------- checker

/// The caller's check: a pure function of the plane set (copied in shape from
/// `advise_fuzz.rs`). `refuse` is the share refused, out of 8.
#[derive(Clone, Copy, Debug)]
struct Check {
    seed: u64,
    refuse: u32,
}

impl Check {
    fn verdict(&self, plan: &Plan) -> Verdict {
        let mut h = self.seed;
        for a in plan.assignments() {
            h = h
                .wrapping_mul(0x100_0000_01B3)
                .wrapping_add(a.plane_index as u64 * 31 + (a.zpos as i64 as u64));
        }
        if Rng(h).below(8) < self.refuse {
            Verdict::TryNext
        } else {
            Verdict::Accept
        }
    }
}

fn options(seq: &Sequence) -> AdviseOptions {
    AdviseOptions {
        compose: Some(seq.compose),
        ..AdviseOptions::default()
    }
}

/// One stateless call for a step; also returns the number of check calls.
fn run_stateless(seq: &Sequence, step: &Step, check: &Check) -> (Result<Advice, AdviceError>, u32) {
    let layers = step.frame_layers();
    let frame = Frame {
        output: seq.output,
        layers: &layers,
    };
    let mut calls = 0;
    let result = advise(
        &frame,
        &seq.caps,
        &Buffers(buffer_table()),
        &options(seq),
        |plan, _| {
            calls += 1;
            check.verdict(plan)
        },
    );
    (result, calls)
}

/// Stacking order: by `z_order`, equal values in frame order.
fn stacking(layers: &[Layer], advice: &Advice) -> Vec<usize> {
    let mut order: Vec<usize> = (0..layers.len())
        .filter(|&i| advice.layers()[i].placement != Placement::Hidden)
        .collect();
    order.sort_by_key(|&i| (layers[i].z_order, i));
    order
}

/// Legality of one advice for a step, from the input alone: one entry per
/// layer, one contiguous composed run, and the reduced frame (promoted
/// layers plus one synthetic layer for the run) accepted by `plan_with` with
/// exactly the advised assignments and by the caller's check. Works for any
/// advice, stateless or stateful. Returns the reason as text.
fn legality(seq: &Sequence, step: &Step, check: &Check, advice: &Advice) -> Result<(), String> {
    let layers = step.frame_layers();
    if advice.layers().len() != layers.len() {
        return Err("not one entry per layer".into());
    }
    let order = stacking(&layers, advice);
    let kinds: Vec<bool> = order
        .iter()
        .map(|&i| advice.layers()[i].placement == Placement::Compose)
        .collect();
    let first = kinds.iter().position(|&c| c);
    let last = kinds.iter().rposition(|&c| c);
    if let (Some(f), Some(l)) = (first, last) {
        if !kinds[f..=l].iter().all(|&c| c) {
            return Err("a Plane placement lies between two Compose placements".into());
        }
    }
    if advice.compose_run() != first.zip(last) {
        return Err(format!(
            "compose_run {:?} disagrees with placements",
            advice.compose_run()
        ));
    }

    let target_id = BufferId(u32::MAX);
    let mut table = buffer_table();
    let mut reduced: Vec<Layer> = Vec::new();
    let mut expected: Vec<Assignment> = Vec::new();
    let lowest = order
        .iter()
        .copied()
        .find(|&i| advice.layers()[i].placement == Placement::Compose);
    for (i, l) in layers.iter().enumerate() {
        match advice.layers()[i].placement {
            Placement::Plane(a) => {
                reduced.push(*l);
                expected.push(a);
            }
            Placement::Compose if Some(i) == lowest => {
                table.push((
                    target_id,
                    BufferInfo {
                        size: seq.out_size,
                        format: seq.compose.format,
                        modifier: seq.compose.modifier,
                    },
                ));
                let full = Rect::new(0, 0, seq.out_size.width, seq.out_size.height);
                let mut synthetic = Layer::new(target_id, full, full, l.z_order);
                synthetic.blend = seq.compose.blend;
                reduced.push(synthetic);
                expected.push(*advice.compose().ok_or("no compose assignment")?);
            }
            _ => {}
        }
    }
    let frame = Frame {
        output: seq.output,
        layers: &reduced,
    };
    let matches = |plan: &Plan| {
        plan.assignments().len() == expected.len()
            && plan.assignments().iter().all(|a| {
                let e = &expected[a.layer];
                a.plane == e.plane
                    && a.plane_index == e.plane_index
                    && a.zpos == e.zpos
                    && a.source == e.source
                    && a.destination == e.destination
            })
    };
    let plan = plan_with(
        &frame,
        &seq.caps,
        &Buffers(table),
        SearchLimits {
            steps: u32::MAX,
            backend_checks: u32::MAX,
        },
        |p| {
            if matches(p) {
                Verdict::Accept
            } else {
                Verdict::TryNext
            }
        },
    )
    .map_err(|e| format!("reduced frame not accepted with the advised assignments: {e:?}"))?;
    // The check is pure; an empty plan is exempt as in `advise_fuzz.rs`.
    if !order.is_empty() && check.verdict(&plan) != Verdict::Accept {
        return Err("advised plane set refused by the caller's check".into());
    }
    Ok(())
}

// ------------------------------------------------------------------ tests

fn env_or<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[test]
fn generator_is_deterministic_and_keys_are_stable() {
    let a = gen_sequence(&mut Rng(DEFAULT_SEED));
    let b = gen_sequence(&mut Rng(DEFAULT_SEED));
    assert_eq!(a.topology, b.topology);
    assert_eq!(a.steps.len(), STEPS);
    let mut seen = std::collections::HashMap::new();
    for (sa, sb) in a.steps.iter().zip(&b.steps) {
        assert_eq!(sa.keys(), sb.keys());
        assert_eq!(sa.outcome, sb.outcome);
        let mut keys = sa.keys();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), sa.layers.len(), "keys unique within a frame");
        assert!(sa.layers.len() <= MAX_SEQ_LAYERS);
        for l in &sa.layers {
            // A key always names the same buffer size: a layer is edited in
            // place, never re-keyed.
            let size = *seen.entry(l.key).or_insert(l.size_index);
            assert_eq!(size, l.size_index);
        }
    }
}

#[test]
fn stateless_advise_over_frame_sequences_is_legal() {
    let sequences: u32 = env_or("COMPOSITION_STATEFUL_FUZZ_SEQUENCES", DEFAULT_SEQUENCES);
    let seed: u64 = env_or("COMPOSITION_STATEFUL_FUZZ_SEED", DEFAULT_SEED);
    let mut rng = Rng(seed);
    let (mut ok, mut composed, mut direct, mut budget_errors) = (0u32, 0u32, 0u32, 0u32);
    let mut edits = std::collections::HashMap::new();
    let mut failed_outcomes = 0u32;
    for index in 0..sequences {
        let seq = gen_sequence(&mut rng);
        let check = Check {
            seed: rng.next_u64(),
            refuse: [0, 0, 1, 2][rng.below(4) as usize],
        };
        for (n, step) in seq.steps.iter().enumerate() {
            *edits.entry(format!("{:?}", step.edit)).or_insert(0u32) += 1;
            failed_outcomes += (step.outcome == StepOutcome::CommitFailed) as u32;
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_stateless(&seq, step, &check)
            }));
            let (result, calls) = match outcome {
                Ok(r) => r,
                Err(payload) => {
                    eprintln!(
                        "stateful fuzz: panic, seed {seed:#x}, sequence {index}, step {n}, topology {}\n{step:#?}",
                        seq.topology
                    );
                    std::panic::resume_unwind(payload);
                }
            };
            match result {
                Ok(advice) => {
                    ok += 1;
                    if advice.is_direct() {
                        direct += 1;
                    } else {
                        composed += 1;
                    }
                    assert_eq!(advice.backend_checks(), calls);
                    if let Err(why) = legality(&seq, step, &check, &advice) {
                        panic!(
                            "illegal advice: {why}\nseed {seed:#x}, sequence {index}, step {n}, topology {}\n{step:#?}\n{advice:#?}",
                            seq.topology
                        );
                    }
                }
                // Budget or capability limits; every frame here is valid
                // input, so no other error is acceptable.
                Err(AdviceError::LimitExceeded | AdviceError::NoComposePlane { .. }) => {
                    budget_errors += 1
                }
                Err(other) => panic!(
                    "unexpected {other:?}\nseed {seed:#x}, sequence {index}, step {n}, topology {}\n{step:#?}",
                    seq.topology
                ),
            }
        }
    }
    let total = sequences * STEPS as u32;
    if sequences >= DEFAULT_SEQUENCES {
        // The generator must reach both kinds of advice and every edit, or
        // the checks above cover nothing.
        assert!(composed > 100, "too few composed advices: {composed}");
        assert!(direct > 100, "too few direct advices: {direct}");
        assert!(
            budget_errors < total / 10,
            "too many errors: {budget_errors}"
        );
        for kind in [
            "Add",
            "Remove",
            "Move",
            "Rebuffer",
            "ToggleScale",
            "ToggleFormat",
            "None",
        ] {
            assert!(edits.get(kind).copied().unwrap_or(0) > 50, "edit {kind}");
        }
        assert!(failed_outcomes > total / 10, "too few CommitFailed");
    }
    eprintln!(
        "stateful fuzz (stateless baseline): {sequences} sequences, {total} steps, {ok} ok ({direct} direct, {composed} composed), {budget_errors} budget errors, {failed_outcomes} CommitFailed outcomes (host count, not a hardware result)"
    );
}

// ------------------------------------------------------- stateful tests

/// Sequences for the stateful tests; modest, as each step runs the advisor
/// once or twice.
fn stateful_sequences() -> u32 {
    env_or("COMPOSITION_STATEFUL_FUZZ_SEQUENCES", DEFAULT_SEQUENCES) / 2
}

fn stateful_seed() -> u64 {
    env_or("COMPOSITION_STATEFUL_FUZZ_SEED", DEFAULT_SEED)
}

fn outcome_of(o: StepOutcome) -> Outcome {
    match o {
        StepOutcome::Committed => Outcome::Committed,
        StepOutcome::CommitFailed => Outcome::CommitFailed,
    }
}

/// Options of a stateful call for a step.
fn stateful_options<'a>(
    seq: &Sequence,
    keys: &'a [u64],
    hold_frames: u16,
    refusal_ttl_frames: u16,
) -> StatefulOptions<'a> {
    StatefulOptions {
        advise: options(seq),
        layer_keys: keys,
        hold_frames,
        refusal_ttl_frames,
    }
}

/// One stateful call for a step; also returns the number of check calls.
fn run_stateful(
    seq: &Sequence,
    step: &Step,
    check: &Check,
    memory: &mut AdviseMemory,
    hold_frames: u16,
    refusal_ttl_frames: u16,
    epoch: u32,
) -> (Result<StatefulAdvice, StatefulError>, u32) {
    let layers = step.frame_layers();
    let keys = step.keys();
    let frame = Frame {
        output: seq.output,
        layers: &layers,
    };
    let opts = stateful_options(seq, &keys, hold_frames, refusal_ttl_frames);
    let mut calls = 0;
    let result = advise_with_memory(
        memory,
        &frame,
        &seq.caps,
        &Buffers(buffer_table()),
        &opts,
        epoch,
        |plan, _| {
            calls += 1;
            check.verdict(plan)
        },
    );
    (result, calls)
}

fn gen_check(rng: &mut Rng) -> Check {
    Check {
        seed: rng.next_u64(),
        refuse: [0, 0, 1, 2][rng.below(4) as usize],
    }
}

/// Compares a stateless and a stateful result of the same step.
fn assert_same(
    want: &Result<Advice, AdviceError>,
    got: &Result<StatefulAdvice, StatefulError>,
    ctx: &str,
) -> bool {
    match (want, got) {
        (Ok(w), Ok(g)) => {
            assert_eq!(w, g.advice(), "advice differs, {ctx}");
            true
        }
        (Err(w), Err(StatefulError::Advise(g))) => {
            assert_eq!(w, g, "error differs, {ctx}");
            false
        }
        _ => panic!("result kinds differ: {want:?} vs {got:?}, {ctx}"),
    }
}

/// §6 test 2: with `hold_frames` 0 and `refusal_ttl_frames` 0 the advice
/// equals the stateless one on every step, `candidates()` and
/// `backend_checks()` included, also with outcomes reported.
#[test]
fn zero_options_equal_stateless_advice() {
    let seed = stateful_seed();
    let mut rng = Rng(seed);
    let mut compared = 0u32;
    for index in 0..stateful_sequences() {
        let seq = gen_sequence(&mut rng);
        let check = gen_check(&mut rng);
        let mut memory = AdviseMemory::new();
        for (n, step) in seq.steps.iter().enumerate() {
            let ctx = format!(
                "seed {seed:#x}, sequence {index}, step {n}, {}",
                seq.topology
            );
            let (want, want_calls) = run_stateless(&seq, step, &check);
            let (got, got_calls) = run_stateful(&seq, step, &check, &mut memory, 0, 0, 1);
            compared += assert_same(&want, &got, &ctx) as u32;
            assert_eq!(want_calls, got_calls, "check calls differ, {ctx}");
            if got.is_ok() {
                report_outcome(&mut memory, seq.output, outcome_of(step.outcome), 0)
                    .expect("advice is in the memory");
            }
        }
    }
    eprintln!("stateful fuzz: {compared} advices equal the stateless ones (host count)");
    assert!(compared > 100);
}

/// Counts of one `stateful_run`, plus the log of every result.
struct RunSummary {
    log: Vec<String>,
    size: usize,
    held: u32,
    skipped: u32,
}

/// Runs random hold and time to live with random reports. With `strict`,
/// every advice is checked for legality.
fn stateful_run(seed: u64, sequences: u32, strict: bool) -> RunSummary {
    let mut rng = Rng(seed);
    let mut run = RunSummary {
        log: Vec::new(),
        size: std::mem::size_of::<AdviseMemory>(),
        held: 0,
        skipped: 0,
    };
    for index in 0..sequences {
        let seq = gen_sequence(&mut rng);
        let check = gen_check(&mut rng);
        let hold = rng.below(6) as u16;
        let ttl = rng.below(6) as u16;
        let mut memory = AdviseMemory::new();
        for (n, step) in seq.steps.iter().enumerate() {
            let ctx = format!(
                "seed {seed:#x}, sequence {index}, step {n}, {}",
                seq.topology
            );
            let (result, calls) = run_stateful(&seq, step, &check, &mut memory, hold, ttl, 7);
            assert_eq!(std::mem::size_of_val(&memory), run.size);
            match result {
                Ok(adv) => {
                    run.held += adv.held() as u32;
                    run.skipped += (adv.from_memory_skips() > 0) as u32;
                    if strict {
                        if let Err(why) = legality(&seq, step, &check, adv.advice()) {
                            panic!(
                                "illegal stateful advice: {why}\n{ctx}\nhold {hold}, ttl {ttl}\n{step:#?}\n{adv:#?}"
                            );
                        }
                    }
                    run.log.push(format!("{adv:?} {calls}"));
                    // Random reports: the generated outcome, and sometimes an
                    // extra failure.
                    report_outcome(&mut memory, seq.output, outcome_of(step.outcome), ttl)
                        .expect("advice present");
                    if rng.chance(1, 8) {
                        report_outcome(&mut memory, seq.output, Outcome::CommitFailed, ttl)
                            .expect("advice present");
                    }
                }
                Err(e) => {
                    // Budget or capability limits; every frame is valid input.
                    assert!(
                        matches!(
                            e,
                            StatefulError::Advise(
                                AdviceError::LimitExceeded | AdviceError::NoComposePlane { .. }
                            )
                        ),
                        "unexpected {e:?}, {ctx}"
                    );
                    run.log.push(format!("{e:?} {calls}"));
                    // The memory may or may not hold an advice; the report
                    // must not panic either way.
                    let _ = report_outcome(&mut memory, seq.output, Outcome::CommitFailed, ttl);
                }
            }
            if rng.chance(1, 40) {
                reset(&mut memory);
                assert_eq!(memory, AdviseMemory::new());
            }
            assert!(memory.refusal_count() <= MAX_REFUSALS);
        }
    }
    run
}

/// §6 test 11 and the legality rule: random hold and time to live with
/// random reports give legal advice, no panic, a constant `size_of` and the
/// same advice sequence for the same seed.
#[test]
fn random_hold_and_ttl_are_legal_and_deterministic() {
    let seed = stateful_seed();
    let n = stateful_sequences();
    let a = stateful_run(seed, n, true);
    let b = stateful_run(seed, n, false);
    assert_eq!(a.size, b.size);
    assert_eq!(a.log, b.log, "same seed, different advice sequence");
    eprintln!(
        "stateful fuzz: {} calls, size_of AdviseMemory {}, {} held, {} with memory skips (host count, not a hardware result)",
        a.log.len(),
        a.size,
        a.held,
        a.skipped
    );
    if n >= DEFAULT_SEQUENCES / 2 {
        assert!(a.held > 0, "hold never exercised");
        assert!(a.skipped > 0, "refusal skip never exercised");
    }
}

/// A key count that is neither 0 nor the layer count is an error and the
/// memory stays as it was, an epoch change in the same call included.
#[test]
fn key_count_mismatch_errors_and_keeps_memory() {
    let mut rng = Rng(stateful_seed() ^ 0x1);
    for index in 0..stateful_sequences().min(100) {
        let seq = gen_sequence(&mut rng);
        let check = gen_check(&mut rng);
        let (hold, ttl) = (rng.below(4) as u16, 1 + rng.below(4) as u16);
        let mut memory = AdviseMemory::new();
        for (n, step) in seq.steps.iter().take(8).enumerate() {
            let _ = run_stateful(&seq, step, &check, &mut memory, hold, ttl, 3);
            let _ = report_outcome(&mut memory, seq.output, outcome_of(step.outcome), ttl);
            let before = memory;
            let layers = step.frame_layers();
            let count = layers.len();
            let mut keys = step.keys();
            keys.push(0xdead);
            // One key too many, and (when it is not empty) one too few.
            let mut wrong: Vec<&[u64]> = vec![&keys];
            if count > 1 {
                wrong.push(&keys[1..count]);
            }
            for bad in wrong {
                for epoch in [3, 99] {
                    let frame = Frame {
                        output: seq.output,
                        layers: &layers,
                    };
                    let opts = stateful_options(&seq, bad, hold, ttl);
                    let mut calls = 0;
                    let r = advise_with_memory(
                        &mut memory,
                        &frame,
                        &seq.caps,
                        &Buffers(buffer_table()),
                        &opts,
                        epoch,
                        |_, _| {
                            calls += 1;
                            Verdict::Accept
                        },
                    );
                    assert_eq!(
                        r.err(),
                        Some(StatefulError::KeyCount {
                            expected: count,
                            got: bad.len()
                        }),
                        "sequence {index}, step {n}"
                    );
                    assert_eq!(calls, 0, "check called on a key-count error");
                    assert_eq!(memory, before, "memory changed, sequence {index}, step {n}");
                }
            }
        }
    }
}

/// An epoch change makes the next call equal the stateless advice, even
/// with hold and refusals in the memory.
#[test]
fn epoch_change_gives_stateless_advice() {
    let seed = stateful_seed() ^ 0x2;
    let mut rng = Rng(seed);
    let mut changes = 0u32;
    for index in 0..stateful_sequences() {
        let seq = gen_sequence(&mut rng);
        let check = gen_check(&mut rng);
        let hold = 1 + rng.below(5) as u16;
        let ttl = 1 + rng.below(5) as u16;
        let mut memory = AdviseMemory::new();
        let mut epoch = 1u32;
        for (n, step) in seq.steps.iter().enumerate() {
            if n > 0 && rng.chance(1, 4) {
                epoch += 1;
                changes += 1;
                let (want, want_calls) = run_stateless(&seq, step, &check);
                let (got, got_calls) =
                    run_stateful(&seq, step, &check, &mut memory, hold, ttl, epoch);
                let ctx = format!(
                    "seed {seed:#x}, sequence {index}, step {n}, {}",
                    seq.topology
                );
                assert_same(&want, &got, &ctx);
                assert_eq!(want_calls, got_calls, "{ctx}");
                assert_eq!(memory.tick(), 1, "tick restarts after the clear, {ctx}");
            } else {
                let _ = run_stateful(&seq, step, &check, &mut memory, hold, ttl, epoch);
            }
            let _ = report_outcome(&mut memory, seq.output, outcome_of(step.outcome), ttl);
        }
    }
    assert!(changes > 100, "too few epoch changes: {changes}");
}
