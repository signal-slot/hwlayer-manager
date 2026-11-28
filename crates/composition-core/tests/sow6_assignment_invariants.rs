//! SoW §6 item 3 at the planner level: every accepted assignment respects
//! every constraint, and every rejection had a reason.
//!
//! Frames and capability descriptions come from a xorshift generator written
//! in this file with fixed seeds (no dependency). The oracle below restates
//! the constraints of `caps.rs` independently of `planner.rs`:
//!
//! * accepted plan: one assignment per visible layer, bottom to top, each on
//!   a distinct plane that can attach to the output, accepts the buffer's
//!   format and modifier, the scaling, source-size, plane-alpha, blend,
//!   transform and full-output limits, a zpos inside the plane's range or
//!   equal to its fixed value and strictly increasing up the stack, and no
//!   resource group over capacity;
//! * rejected frame: the error is `NoPlane`, a small exhaustive search finds
//!   no legal assignment, the blamed layer is a visible one and at least one
//!   reason is named. Frames with a frame-level defect get the matching
//!   frame-level error.
//!
//! Frames are kept to 4 layers and 5 planes so that the exhaustive search is
//! cheap. Layers are placed inside the output or fully off it. Partial clips,
//! determinism and search limits are covered by `planner_props.rs` and the
//! planner determinism test, not here.
//!
//! A failure prints the seed; reproduce with `SOW6_INVARIANTS_SEED=<seed>`.
//! `SOW6_INVARIANTS_CASES=<n>` changes the case count per style.

use composition_core::planner::{plan, plan_with};
use composition_core::{
    Assignment, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame,
    Layer, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps,
    PlaneId, PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits, SearchLimits, Size,
    Transform, Verdict, Zpos, ALPHA_OPAQUE,
};

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // xorshift64 must not start at zero.
        Self((seed ^ 0x2545_f491_4f6c_dd1d) | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11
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

const FORMATS: [PixelFormat; 5] = [
    PixelFormat::XRGB8888,
    PixelFormat::ARGB8888,
    PixelFormat::RGB565,
    PixelFormat::NV12,
    PixelFormat::ABGR8888,
];
const MODIFIERS: [Modifier; 2] = [Modifier::LINEAR, Modifier(0x0100_0000_0000_0001)];
const BLENDS: [BlendMode; 3] = [
    BlendMode::Opaque,
    BlendMode::Premultiplied,
    BlendMode::Coverage,
];
const TRANSFORMS: [Transform; 6] = [
    Transform::Normal,
    Transform::Rotate90,
    Transform::Rotate180,
    Transform::Rotate270,
    Transform::FlipH,
    Transform::FlipV,
];
const OUT: Size = Size::new(64, 48);
const OUTPUT: OutputId = OutputId(7);
const OTHER_OUTPUT: OutputId = OutputId(8);

#[derive(Clone, Debug)]
struct Case {
    seed: u64,
    caps: Capabilities,
    buffers: Vec<(BufferId, BufferInfo)>,
    layers: Vec<Layer>,
}

impl BufferLookup for Case {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers
            .iter()
            .find(|(id, _)| *id == buffer)
            .map(|(_, i)| *i)
    }
}

/// `restrict` is the chance in percent that a plane lacks a capability.
fn gen_caps(rng: &mut Rng, restrict: u64) -> Capabilities {
    let mut caps = Capabilities::default();
    for id in [OUTPUT, OTHER_OUTPUT] {
        caps.outputs
            .push(OutputCaps {
                id,
                size: OUT,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    let n = 1 + rng.below(5) as usize;
    for i in 0..n {
        let mut p = PlaneCaps {
            id: PlaneId(40 + 2 * i as u32),
            kind: [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Cursor]
                [rng.below(3) as usize],
            outputs: if rng.chance(restrict / 3) { 0b10 } else { 0b11 },
            ..PlaneCaps::default()
        };
        for f in FORMATS {
            for m in MODIFIERS {
                let keep = if m == Modifier::LINEAR { 75 } else { 30 };
                if !rng.chance(restrict) && rng.chance(keep) {
                    p.formats
                        .push(FormatModifier {
                            format: f,
                            modifier: m,
                        })
                        .unwrap();
                }
            }
        }
        if !rng.chance(restrict) {
            p.scaling = Some(ScaleLimits {
                max_upscale: 0x1_0000 + rng.below(0x2_0000) as u32,
                max_downscale: 0x1_0000 + rng.below(0x2_0000) as u32,
            });
        }
        if rng.chance(30) {
            p.max_source = Some(Size::new(rng.range(10, 70) as u32, rng.range(8, 50) as u32));
        }
        p.plane_alpha = !rng.chance(restrict);
        for b in BLENDS {
            if !rng.chance(restrict) {
                p.blend_modes |= b.mask();
            }
        }
        for t in &TRANSFORMS[1..] {
            if !rng.chance(restrict + 20) {
                p.transforms |= t.mask();
            }
        }
        p.zpos = if rng.chance(40) {
            Zpos::Fixed(rng.range(-1, 4) as i32)
        } else {
            let min = rng.range(-1, 2) as i32;
            Zpos::Range {
                min,
                max: min + rng.range(1, 5) as i32,
            }
        };
        p.full_output_only = rng.chance(10);
        caps.planes.push(p).unwrap();
    }
    for _ in 0..rng.below(3) {
        let mut consumers = LayerTraits(0);
        for t in [
            LayerTraits::ANY,
            LayerTraits::SCALED_H,
            LayerTraits::SCALED_V,
            LayerTraits::YUV,
        ] {
            if rng.chance(40) {
                consumers = consumers.union(t);
            }
        }
        caps.resource_groups
            .push(ResourceGroup {
                consumers,
                planes: rng.below(1 << n) as u32,
                capacity: rng.below(4) as u8,
            })
            .unwrap();
    }
    caps
}

fn gen_layer(rng: &mut Rng, id: u32) -> (Layer, BufferInfo) {
    let (bw, bh) = (rng.range(4, 80) as u32, rng.range(4, 60) as u32);
    let info = BufferInfo {
        size: Size::new(bw, bh),
        format: FORMATS[rng.below(5) as usize],
        modifier: MODIFIERS[rng.below(2) as usize],
    };
    let source = if rng.chance(60) {
        Rect::new(0, 0, bw, bh)
    } else {
        let (w, h) = (rng.range(1, bw as i64), rng.range(1, bh as i64));
        Rect::new(
            rng.range(0, bw as i64 - w) as i32,
            rng.range(0, bh as i64 - h) as i32,
            w as u32,
            h as u32,
        )
    };
    let transform = if rng.chance(70) {
        Transform::Normal
    } else {
        TRANSFORMS[rng.below(6) as usize]
    };
    let (ow, oh) = if transform.swaps_axes() {
        (source.height, source.width)
    } else {
        (source.width, source.height)
    };
    let destination = match rng.below(10) {
        0 | 1 => Rect::new(0, 0, OUT.width, OUT.height),
        2..=4 if ow <= OUT.width && oh <= OUT.height => Rect::new(
            rng.range(0, (OUT.width - ow) as i64) as i32,
            rng.range(0, (OUT.height - oh) as i64) as i32,
            ow,
            oh,
        ),
        // Entirely off the output: needs no plane.
        9 => Rect::new(OUT.width as i32 + rng.range(0, 8) as i32, 0, ow, oh),
        _ => {
            let (w, h) = (
                rng.range(1, OUT.width as i64) as u32,
                rng.range(1, OUT.height as i64) as u32,
            );
            Rect::new(
                rng.range(0, (OUT.width - w) as i64) as i32,
                rng.range(0, (OUT.height - h) as i64) as i32,
                w,
                h,
            )
        }
    };
    let mut layer = Layer::new(BufferId(id), source, destination, rng.range(-2, 3) as i32);
    layer.transform = transform;
    layer.blend = BLENDS[rng.below(3) as usize];
    layer.alpha = if rng.chance(70) {
        ALPHA_OPAQUE
    } else {
        rng.below(ALPHA_OPAQUE as u64) as u16
    };
    (layer, info)
}

fn gen_case(seed: u64, restrict: u64) -> Case {
    let mut rng = Rng::new(seed);
    let caps = gen_caps(&mut rng, restrict);
    let mut buffers = Vec::new();
    let mut layers = Vec::new();
    for i in 0..rng.below(5) {
        let (l, b) = gen_layer(&mut rng, i as u32 + 1);
        buffers.push((l.buffer, b));
        layers.push(l);
    }
    Case {
        seed,
        caps,
        buffers,
        layers,
    }
}

// ------------------------------------------------------------------- oracle

fn is_opaque_format(f: PixelFormat) -> bool {
    [
        PixelFormat::XRGB8888,
        PixelFormat::RGB565,
        PixelFormat::NV12,
    ]
    .contains(&f)
}

fn on_output(l: &Layer) -> bool {
    let d = l.destination;
    d.x < OUT.width as i32 && d.y < OUT.height as i32 && d.x + d.width as i32 > 0
}

fn axis_ok(from: u32, to: u32, s: ScaleLimits) -> bool {
    let (from, to) = (from as u128, to as u128);
    if to > from {
        to << 16 <= from * s.max_upscale as u128
    } else {
        from << 16 <= to * s.max_downscale as u128
    }
}

fn traits(l: &Layer, info: &BufferInfo) -> LayerTraits {
    let (sw, sh) = if l.transform.swaps_axes() {
        (l.source.height, l.source.width)
    } else {
        (l.source.width, l.source.height)
    };
    let mut t = LayerTraits::ANY;
    if sw != l.destination.width {
        t = t.union(LayerTraits::SCALED_H);
    }
    if sh != l.destination.height {
        t = t.union(LayerTraits::SCALED_V);
    }
    if info.format == PixelFormat::NV12 {
        t = t.union(LayerTraits::YUV);
    }
    t
}

/// Constraints of one layer on one plane; empty when the plane can take it.
fn unmet(l: &Layer, info: &BufferInfo, p: &PlaneCaps, oi: usize) -> RejectReasons {
    let mut r = RejectReasons::NONE;
    if p.outputs >> oi & 1 == 0 {
        r |= RejectReasons::OUTPUT;
    }
    if !p
        .formats
        .iter()
        .any(|f| f.format == info.format && f.modifier == info.modifier)
    {
        r |= RejectReasons::FORMAT;
    }
    let (sw, sh) = if l.transform.swaps_axes() {
        (l.source.height, l.source.width)
    } else {
        (l.source.width, l.source.height)
    };
    if (sw, sh) != (l.destination.width, l.destination.height)
        && !p.scaling.is_some_and(|s| {
            axis_ok(sw, l.destination.width, s) && axis_ok(sh, l.destination.height, s)
        })
    {
        r |= RejectReasons::SCALING;
    }
    if p.max_source
        .is_some_and(|m| l.source.width > m.width || l.source.height > m.height)
    {
        r |= RejectReasons::SOURCE_SIZE;
    }
    if l.alpha != ALPHA_OPAQUE && !p.plane_alpha {
        r |= RejectReasons::ALPHA;
    }
    let free = l.blend == BlendMode::Opaque && is_opaque_format(info.format);
    if !free && p.blend_modes & l.blend.mask() == 0 {
        r |= RejectReasons::BLEND;
    }
    if l.transform != Transform::Normal && p.transforms & l.transform.mask() == 0 {
        r |= RejectReasons::TRANSFORM;
    }
    if p.full_output_only && !l.destination.covers(OUT) {
        r |= RejectReasons::FULL_OUTPUT;
    }
    r
}

/// Frame indices of the layers that need a plane, bottom to top.
fn visible(case: &Case) -> Vec<usize> {
    let mut v: Vec<usize> = (0..case.layers.len())
        .filter(|&i| on_output(&case.layers[i]))
        .collect();
    v.sort_by_key(|&i| (case.layers[i].z_order, i));
    v
}

fn groups_ok(caps: &Capabilities, placed: &[(usize, LayerTraits)]) -> bool {
    caps.resource_groups.iter().all(|g| {
        placed
            .iter()
            .filter(|(p, t)| g.planes >> p & 1 == 1 && g.consumers.intersects(*t))
            .count()
            <= g.capacity as usize
    })
}

fn zpos_values(p: &PlaneCaps) -> Vec<i64> {
    match p.zpos {
        Zpos::Fixed(z) => vec![z as i64],
        Zpos::Range { min, max } => (min as i64..=max as i64).collect(),
    }
}

fn search(
    case: &Case,
    vis: &[usize],
    used: u32,
    prev: Option<i64>,
    placed: &mut Vec<(usize, LayerTraits)>,
) -> bool {
    let Some((&i, rest)) = vis.split_first() else {
        return groups_ok(&case.caps, placed);
    };
    let l = &case.layers[i];
    let info = case.buffer_info(l.buffer).unwrap();
    for (pi, p) in case.caps.planes.iter().enumerate() {
        // Every generated frame targets OUTPUT, index 0.
        if used >> pi & 1 == 1 || !unmet(l, &info, p, 0).is_empty() {
            continue;
        }
        for z in zpos_values(p) {
            if prev.is_some_and(|b| z <= b) {
                continue;
            }
            placed.push((pi, traits(l, &info)));
            let ok = search(case, rest, used | 1 << pi, Some(z), placed);
            placed.pop();
            if ok {
                return true;
            }
        }
    }
    false
}

/// Every §6.3 constraint on an accepted plan.
fn check_plan(case: &Case, frame: &Frame<'_>, plan: &Plan) -> Result<(), String> {
    if plan.output() != frame.output || !plan.matches(frame) {
        return Err("plan is not for this frame".into());
    }
    let vis = visible(case);
    let a: &[Assignment] = plan.assignments();
    if a.len() != vis.len() {
        return Err(format!(
            "{} assignments, {} visible layers",
            a.len(),
            vis.len()
        ));
    }
    let (mut used, mut prev, mut placed) = (0u32, None::<i64>, Vec::new());
    for (k, (asg, &i)) in a.iter().zip(&vis).enumerate() {
        let at = |m: String| format!("assignment {k} (layer {}): {m}", asg.layer);
        if asg.layer != i {
            return Err(at(format!("expected layer {i} at this stacking position")));
        }
        let l = &case.layers[i];
        let info = case.buffer_info(l.buffer).unwrap();
        let p = case
            .caps
            .planes
            .get(asg.plane_index)
            .ok_or_else(|| at("plane_index out of range".into()))?;
        if p.id != asg.plane {
            return Err(at("plane id mismatch".into()));
        }
        if used >> asg.plane_index & 1 == 1 {
            return Err(at("plane used twice".into()));
        }
        used |= 1 << asg.plane_index;
        if asg.source != l.source || asg.destination != l.destination {
            return Err(at(
                "rectangles changed although the layer is not clipped".into()
            ));
        }
        let r = unmet(l, &info, p, 0);
        if !r.is_empty() {
            return Err(at(format!("plane constraints violated: {r:?}")));
        }
        if !zpos_values(p).contains(&(asg.zpos as i64)) {
            return Err(at(format!("zpos {} not allowed by {:?}", asg.zpos, p.zpos)));
        }
        if prev.is_some_and(|b| asg.zpos as i64 <= b) {
            return Err(at(format!("zpos {} not above {prev:?}", asg.zpos)));
        }
        prev = Some(asg.zpos as i64);
        placed.push((asg.plane_index, traits(l, &info)));
    }
    if !groups_ok(&case.caps, &placed) {
        return Err("a resource group is over capacity".into());
    }
    Ok(())
}

/// A rejection of a well-formed frame must be justified.
fn check_rejection(case: &Case, err: &PlanError) -> Result<(), String> {
    let PlanError::NoPlane { layer, reasons } = err else {
        return Err(format!("unexpected error {err:?} for a well-formed frame"));
    };
    if reasons.is_empty() {
        return Err("NoPlane names no constraint".into());
    }
    let vis = visible(case);
    if !vis.contains(layer) {
        return Err(format!("layer {layer} needs no plane"));
    }
    if search(case, &vis, 0, None, &mut Vec::new()) {
        return Err("rejected, but a legal assignment exists".into());
    }
    Ok(())
}

fn run(case: &Case) -> (u32, u32) {
    let frame = Frame {
        output: OUTPUT,
        layers: &case.layers,
    };
    let seed = case.seed;
    let (mut accepted, mut rejected) = (0, 0);
    match plan(&frame, &case.caps, case) {
        Ok(p) => {
            accepted += 1;
            if let Err(m) = check_plan(case, &frame, &p) {
                panic!("seed {seed}: {m}\n{case:#?}");
            }
        }
        Err(e) => {
            rejected += 1;
            if let Err(m) = check_rejection(case, &e) {
                panic!("seed {seed}: {m}\n{e:?}\n{case:#?}");
            }
        }
    }
    // A backend that vetoes every other assignment: whatever is finally
    // accepted is still a legal plan, and the backend never saw an illegal
    // one.
    let mut seen = 0u32;
    let mut bad: Option<String> = None;
    let r = plan_with(&frame, &case.caps, case, SearchLimits::default(), |p| {
        if let Err(m) = check_plan(case, &frame, p) {
            bad.get_or_insert(m);
        }
        seen += 1;
        if seen % 2 == 0 {
            Verdict::Accept
        } else {
            Verdict::TryNext
        }
    });
    if let Some(m) = bad {
        panic!("seed {seed}: backend was offered an illegal plan: {m}\n{case:#?}");
    }
    match r {
        Ok(p) => {
            if let Err(m) = check_plan(case, &frame, &p) {
                panic!("seed {seed}: {m}\n{case:#?}");
            }
        }
        Err(PlanError::BackendRejected { candidates }) => {
            assert_eq!(candidates, seen, "seed {seed}: candidate count");
            // A second candidate would have been accepted.
            assert_eq!(seen, 1, "seed {seed}: only one assignment existed");
        }
        Err(e) => {
            if let Err(m) = check_rejection(case, &e) {
                panic!("seed {seed}: {m}\n{e:?}\n{case:#?}");
            }
        }
    }
    (accepted, rejected)
}

fn cases() -> u64 {
    std::env::var("SOW6_INVARIANTS_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1500)
}

#[test]
fn accepted_plans_respect_every_constraint_and_rejections_have_a_reason() {
    let only = std::env::var("SOW6_INVARIANTS_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok());
    // Permissive hardware mostly accepts, restrictive mostly rejects.
    for restrict in [5u64, 25, 50] {
        let (mut acc, mut rej) = (0, 0);
        for n in 0..cases() {
            let seed = only.unwrap_or(0x5eed_0000 + restrict * 1_000_003 + n);
            let (a, r) = run(&gen_case(seed, restrict));
            acc += a;
            rej += r;
            if only.is_some() {
                break;
            }
        }
        eprintln!("restrict {restrict}%: {acc} accepted, {rej} rejected");
        if only.is_none() {
            assert!(
                acc > 50,
                "restrict {restrict}: too few accepted plans ({acc})"
            );
            assert!(rej > 50, "restrict {restrict}: too few rejections ({rej})");
        }
    }
}

#[test]
fn frame_level_defects_are_reported_as_such() {
    let mut rng = Rng::new(0xfeed);
    let mut checked = 0;
    for n in 0..300u64 {
        let mut case = gen_case(0xbad0_0000 + n, 5);
        if case.layers.is_empty() {
            continue;
        }
        let victim = rng.below(case.layers.len() as u64) as usize;
        let info = case.buffer_info(case.layers[victim].buffer).unwrap();
        let mut output = OUTPUT;
        let expected = match rng.below(5) {
            0 => {
                output = OutputId(999);
                PlanError::UnknownOutput(OutputId(999))
            }
            1 => {
                case.layers[victim].buffer = BufferId(900);
                PlanError::UnknownBuffer {
                    layer: victim,
                    buffer: BufferId(900),
                }
            }
            2 => {
                case.layers[victim].source = Rect::new(0, 0, info.size.width + 1, 1);
                PlanError::InvalidSource { layer: victim }
            }
            3 => {
                case.layers[victim].destination.width = 0;
                PlanError::InvalidDestination { layer: victim }
            }
            _ => {
                let one = case.layers[victim];
                let count = composition_core::limits::MAX_LAYERS + 1;
                case.layers = vec![one; count];
                PlanError::TooManyLayers { count }
            }
        };
        let frame = Frame {
            output,
            layers: &case.layers,
        };
        let err = plan(&frame, &case.caps, &case).expect_err("a defective frame was accepted");
        assert_eq!(err, expected, "seed {}", case.seed);
        checked += 1;
    }
    assert!(checked > 200);
}
