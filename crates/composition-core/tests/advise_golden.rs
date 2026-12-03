//! Golden pins of the stateless advisory planner, `composition_core::advise`.
//!
//! A seeded generator written in this file builds a few hundred
//! deterministic frames over hand-built capabilities (one output, 2-6
//! planes with mixed formats, scaling, alpha, blend and z constraints;
//! layers that are off the output, partly clipped or transformed). Each
//! option/accept family runs over all frames and folds the result into one
//! FNV-1a digest, which is compared with a constant recorded from the tree
//! as of this commit.
//!
//! IF A CONSTANT CHANGES, STATELESS BEHAVIOUR CHANGED. The refactor that
//! moves the candidate loop into a shared helper (and anything after it)
//! must not change what `advise` returns, so do not update a constant to
//! make a refactor pass; find the behaviour change instead. Update a
//! constant only for a deliberate, documented change of the stateless
//! advice. Digests are host-side facts about this code (read from source,
//! run on the host); they are not a hardware result.
//!
//! The digest hashes the `Debug` text of each layer's advice and of the
//! accessors (`compose`, `compose_run`, `candidates`, `backend_checks`), or
//! of the error. Set `ADVISE_GOLDEN_PRINT=1` to print the digests.

use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer, LayerTraits, Modifier,
    OutputCaps, OutputId, PixelFormat, Placement, Plan, PlaneCaps, PlaneId, PlaneKind, Rect,
    ResourceGroup, ScaleLimits, SearchLimits, Size, Transform, Verdict, Zpos, ALPHA_OPAQUE,
};
use std::fmt::Write as _;

// ---------------------------------------------------------------- generator

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    fn next(&mut self) -> u64 {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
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

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
/// A fourcc no plane lists.
const HWL0: PixelFormat = PixelFormat::fourcc(b"HWL0");
const FORMATS: [PixelFormat; 6] = [
    XR24,
    AR24,
    PixelFormat::RGB565,
    PixelFormat::NV12,
    PixelFormat::YUYV,
    HWL0,
];
const BLENDS: [BlendMode; 3] = [
    BlendMode::Opaque,
    BlendMode::Premultiplied,
    BlendMode::Coverage,
];
const TARGET: ComposeTarget = ComposeTarget {
    format: XR24,
    modifier: Modifier::LINEAR,
    blend: BlendMode::Opaque,
};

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

impl Case {
    fn frame(&self) -> Frame<'_> {
        Frame {
            output: OUT,
            layers: &self.layers,
        }
    }
}

fn single_output(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps
}

fn random_caps(rng: &mut Rng) -> Capabilities {
    let size = [Size::new(64, 48), Size::new(100, 60)][rng.below(2) as usize];
    let mut caps = single_output(size);
    for i in 0..2 + rng.below(5) {
        let mut p = PlaneCaps {
            id: PlaneId(100 + i as u32),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            ..PlaneCaps::default()
        };
        for f in FORMATS[..5].iter() {
            if rng.chance(65) {
                p.formats.push(FormatModifier::linear(*f)).unwrap();
            }
        }
        if rng.chance(50) {
            p.scaling = Some(ScaleLimits {
                max_upscale: 0x1_0000 + rng.below(0x3_0000) as u32,
                max_downscale: 0x1_0000 + rng.below(0x3_0000) as u32,
            });
        }
        if rng.chance(20) {
            p.max_source = Some(Size::new(
                rng.range(16, 100) as u32,
                rng.range(12, 60) as u32,
            ));
        }
        p.plane_alpha = rng.chance(70);
        for b in BLENDS {
            if rng.chance(70) {
                p.blend_modes |= b.mask();
            }
        }
        if rng.chance(30) {
            p.transforms |= Transform::Rotate180.mask() | Transform::FlipH.mask();
        }
        p.zpos = if rng.chance(50) {
            let min = rng.range(0, 2) as i32;
            Zpos::Range {
                min,
                max: min + rng.range(0, 4) as i32,
            }
        } else {
            Zpos::Fixed(rng.range(0, 3) as i32)
        };
        p.full_output_only = rng.chance(10);
        caps.planes.push(p).unwrap();
    }
    if rng.chance(30) {
        caps.resource_groups
            .push(ResourceGroup {
                consumers: [LayerTraits::ANY, LayerTraits::SCALED, LayerTraits::YUV]
                    [rng.below(3) as usize],
                planes: rng.below(1 << caps.planes.len()) as u32,
                capacity: rng.below(3) as u8,
            })
            .unwrap();
    }
    caps
}

/// One layer: whole output, a window inside, scaled, partly off, rotated
/// partly off, or entirely off; sometimes reflected.
fn gen_layer(rng: &mut Rng, id: u32, out: Size, z_order: i32) -> (Layer, BufferInfo) {
    let (bw, bh) = (
        rng.range(4, out.width as i64) as u32,
        rng.range(4, out.height as i64) as u32,
    );
    let info = BufferInfo {
        size: Size::new(bw, bh),
        format: FORMATS[rng.below(FORMATS.len() as u64) as usize],
        modifier: Modifier::LINEAR,
    };
    let mut layer = Layer::new(
        BufferId(id),
        Rect::new(0, 0, bw, bh),
        Rect::new(0, 0, bw, bh),
        z_order,
    );
    layer.destination = match rng.below(10) {
        0 | 1 => Rect::new(0, 0, out.width, out.height),
        2..=4 => Rect::new(
            rng.range(0, (out.width - bw) as i64) as i32,
            rng.range(0, (out.height - bh) as i64) as i32,
            bw,
            bh,
        ),
        5 => Rect::new(
            0,
            0,
            rng.range(1, out.width as i64) as u32,
            rng.range(1, out.height as i64) as u32,
        ),
        6 | 7 => Rect::new(
            rng.range(-(bw as i64) + 1, out.width as i64 - 1) as i32,
            rng.range(-(bh as i64) + 1, out.height as i64 - 1) as i32,
            bw,
            bh,
        ),
        8 => {
            layer.transform = Transform::Rotate90;
            Rect::new(-1, 0, bh, bw)
        }
        _ => Rect::new(out.width as i32 + rng.range(0, 5) as i32, 0, bw, bh),
    };
    if layer.transform == Transform::Normal && rng.chance(10) {
        layer.transform = [Transform::Rotate180, Transform::FlipH][rng.below(2) as usize];
        layer.destination = Rect::new(0, 0, bw, bh);
    }
    layer.blend = BLENDS[rng.below(3) as usize];
    if rng.chance(15) {
        layer.alpha = rng.below(ALPHA_OPAQUE as u64) as u16;
    }
    (layer, info)
}

const FRAMES: u64 = 300;

fn gen_case(seed: u64) -> Case {
    let mut rng = Rng::new(seed);
    let caps = random_caps(&mut rng);
    let out = caps.outputs[0].size;
    let mut buffers = Vec::new();
    let mut layers = Vec::new();
    for i in 0..rng.below(8) {
        let z = rng.range(-2, 3) as i32;
        let (layer, info) = gen_layer(&mut rng, i as u32 + 1, out, z);
        buffers.push((layer.buffer, info));
        layers.push(layer);
    }
    Case {
        seed,
        caps,
        buffers,
        layers,
    }
}

fn all_cases() -> Vec<Case> {
    (0..FRAMES).map(|n| gen_case(0x600d_0000 + n)).collect()
}

// ------------------------------------------------------------------- digest

struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(&mut self, b: &[u8]) {
        for x in b {
            self.0 = (self.0 ^ *x as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

/// Folds one result: the error, or every layer's advice and the accessors.
fn fold(h: &mut Fnv, r: &Result<Advice, AdviceError>) {
    let mut s = String::new();
    match r {
        Err(e) => write!(s, "E:{e:?}").unwrap(),
        Ok(a) => {
            write!(s, "O:{:?}", a.output()).unwrap();
            for l in a.layers() {
                write!(s, "|{:?},{:?},{:?}", l.placement, l.blocker, l.reasons).unwrap();
            }
            write!(
                s,
                "|c={:?}|r={:?}|n={}|b={}",
                a.compose(),
                a.compose_run(),
                a.candidates(),
                a.backend_checks()
            )
            .unwrap();
        }
    }
    h.bytes(s.as_bytes());
    h.bytes(&[0xff]);
}

#[derive(Clone, Copy)]
enum Accept {
    Always,
    /// Refuse (`TryNext`) calls 1, k+1, 2k+1, ...
    EveryKth(u32),
    /// Refuse a plan that has any layer on this plane.
    UsesPlane(u32),
    /// `TryNext` before call n, `GiveUp` from call n on (counting from 1).
    GiveUpAt(u32),
}

fn run(case: &Case, options: &AdviseOptions, kind: Accept) -> Result<Advice, AdviceError> {
    let mut calls = 0u32;
    advise(
        &case.frame(),
        &case.caps,
        case,
        options,
        |p: &Plan, _compose| {
            calls += 1;
            match kind {
                Accept::Always => Verdict::Accept,
                Accept::EveryKth(k) if (calls - 1) % k == 0 => Verdict::TryNext,
                Accept::EveryKth(_) => Verdict::Accept,
                Accept::UsesPlane(id) => {
                    if p.assignments().iter().any(|a| a.plane == PlaneId(id)) {
                        Verdict::TryNext
                    } else {
                        Verdict::Accept
                    }
                }
                Accept::GiveUpAt(n) if calls >= n => Verdict::GiveUp,
                Accept::GiveUpAt(_) => Verdict::TryNext,
            }
        },
    )
}

fn opts(compose: bool, max_candidates: u32, steps: u32, backend_checks: u32) -> AdviseOptions {
    AdviseOptions {
        limits: SearchLimits {
            steps,
            backend_checks,
        },
        max_candidates,
        compose: compose.then_some(TARGET),
    }
}

fn digest(options: &AdviseOptions, kind: Accept) -> u64 {
    let mut h = Fnv::new();
    for case in all_cases() {
        fold(&mut h, &run(&case, options, kind));
    }
    h.0
}

fn check(name: &str, got: u64, want: u64) {
    if std::env::var_os("ADVISE_GOLDEN_PRINT").is_some() {
        println!("{name} = {got:#018x}");
    }
    assert_eq!(
        got, want,
        "{name}: stateless advise changed (digest {got:#018x}, pinned {want:#018x})"
    );
}

// ------------------------------------------------------------ digest pins

#[test]
fn golden_no_compose_always_accept() {
    check(
        "none_accept",
        digest(&opts(false, 8, 20_000, 32), Accept::Always),
        0x74e52dd45ad78ad6,
    );
}

#[test]
fn golden_compose_always_accept() {
    check(
        "compose_accept",
        digest(&opts(true, 37, 20_000, 32), Accept::Always),
        0x6e5463869f4f44a3,
    );
}

#[test]
fn golden_compose_low_max_candidates() {
    check(
        "compose_cand2",
        digest(&opts(true, 2, 20_000, 32), Accept::Always),
        0xd1bff9dc073a7d0b,
    );
}

#[test]
fn golden_compose_low_steps() {
    check(
        "compose_steps",
        digest(&opts(true, 37, 6, 32), Accept::Always),
        0x87e5bc78fb9cf2dd,
    );
}

#[test]
fn golden_compose_low_backend_checks() {
    check(
        "compose_checks",
        digest(&opts(true, 37, 20_000, 2), Accept::EveryKth(2)),
        0x4847271440d48e7a,
    );
}

#[test]
fn golden_refuse_every_kth() {
    check(
        "every3",
        digest(&opts(true, 37, 20_000, 32), Accept::EveryKth(3)),
        0x4847271440d48e7a,
    );
    check(
        "every2_none",
        digest(&opts(false, 37, 20_000, 32), Accept::EveryKth(2)),
        0x20338d4f2ba6c882,
    );
}

#[test]
fn golden_refuse_plane() {
    check(
        "plane100",
        digest(&opts(true, 37, 20_000, 32), Accept::UsesPlane(100)),
        0x2027fe578b1ee2a0,
    );
    check(
        "plane101_none",
        digest(&opts(false, 37, 20_000, 32), Accept::UsesPlane(101)),
        0x4c379fb7ace84ff9,
    );
}

#[test]
fn golden_give_up() {
    check(
        "giveup2",
        digest(&opts(true, 37, 20_000, 32), Accept::GiveUpAt(2)),
        0xcce323547aee40f6,
    );
    check(
        "giveup1_none",
        digest(&opts(false, 37, 20_000, 32), Accept::GiveUpAt(1)),
        0xabbf485d5cba4972,
    );
}

// ------------------------------------------------------- explicit cases

fn am62p_like() -> Capabilities {
    let mut caps = single_output(Size::new(1920, 1080));
    for (id, kind) in [(31, PlaneKind::Primary), (33, PlaneKind::Overlay)] {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: 0b111,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        for f in [XR24, AR24] {
            p.formats.push(FormatModifier::linear(f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

fn xr24_case(caps: Capabilities, dests: &[Rect]) -> Case {
    let mut buffers = Vec::new();
    let mut layers = Vec::new();
    for (i, d) in dests.iter().enumerate() {
        let id = BufferId(i as u32 + 1);
        buffers.push((
            id,
            BufferInfo {
                size: Size::new(d.width, d.height),
                format: XR24,
                modifier: Modifier::LINEAR,
            },
        ));
        layers.push(Layer::new(
            id,
            Rect::new(0, 0, d.width, d.height),
            *d,
            i as i32,
        ));
    }
    Case {
        seed: 0,
        caps,
        buffers,
        layers,
    }
}

#[test]
fn explicit_two_layers_fit_two_planes() {
    let case = xr24_case(
        am62p_like(),
        &[Rect::new(0, 0, 1920, 1080), Rect::new(100, 100, 200, 200)],
    );
    let a = run(&case, &opts(true, 37, 20_000, 32), Accept::Always).unwrap();
    assert!(a.is_direct());
    assert_eq!(a.promoted(), 2);
    assert_eq!((a.candidates(), a.backend_checks()), (1, 1));
    assert_eq!(a.compose_run(), None);
    assert!(a.compose().is_none());
}

#[test]
fn explicit_three_layers_two_planes_compose_one_run() {
    let case = xr24_case(
        am62p_like(),
        &[
            Rect::new(0, 0, 1920, 1080),
            Rect::new(10, 10, 100, 100),
            Rect::new(300, 300, 100, 100),
        ],
    );
    let a = run(&case, &opts(true, 37, 20_000, 32), Accept::Always).unwrap();
    assert!(!a.is_direct());
    assert!(a.compose().is_some());
    assert!(a.compose_run().is_some());
    let composed = a
        .layers()
        .iter()
        .filter(|l| l.placement == Placement::Compose)
        .count();
    assert!(composed >= 2);
    assert_eq!(a.promoted() + composed, 3);

    // Without composition every layer is composed with a blocker.
    let n = run(&case, &opts(false, 37, 20_000, 32), Accept::Always).unwrap();
    assert!(n.compose().is_none());
    assert!(n.layers().iter().all(|l| l.placement == Placement::Compose));
    assert!(n.layers().iter().all(|l| l.blocker != Blocker::None));
}

#[test]
fn explicit_hidden_layer_and_refusal() {
    let case = xr24_case(
        am62p_like(),
        &[Rect::new(0, 0, 1920, 1080), Rect::new(2000, 0, 50, 50)],
    );
    let a = run(&case, &opts(true, 37, 20_000, 32), Accept::Always).unwrap();
    assert_eq!(a.layers()[1].placement, Placement::Hidden);
    assert_eq!(a.layers()[1].blocker, Blocker::None);
    assert_eq!(a.promoted(), 1);

    let refused = run(&case, &opts(false, 37, 20_000, 32), Accept::UsesPlane(31)).unwrap();
    // The check refuses plane 31, so the layer lands on plane 33.
    let Placement::Plane(on) = refused.layers()[0].placement else {
        panic!("layer 0 should be on a plane");
    };
    assert_eq!(on.plane, PlaneId(33));
    assert_eq!(refused.layers()[0].blocker, Blocker::None);
    assert_eq!(refused.candidates(), 1);
    assert_eq!(refused.backend_checks(), 2);
    assert_eq!(refused.layers()[1].placement, Placement::Hidden);
}

#[test]
fn explicit_give_up_and_unknown_output() {
    let case = xr24_case(am62p_like(), &[Rect::new(0, 0, 1920, 1080)]);
    assert_eq!(
        run(&case, &opts(true, 37, 20_000, 32), Accept::GiveUpAt(1)),
        Err(AdviceError::Aborted)
    );
    let bad = Frame {
        output: OutputId(9),
        layers: &case.layers,
    };
    assert_eq!(
        advise(
            &bad,
            &case.caps,
            &case,
            &opts(true, 37, 20_000, 32),
            |_, _| Verdict::Accept
        ),
        Err(AdviceError::UnknownOutput(OutputId(9)))
    );
}

#[test]
fn generated_frames_are_deterministic_and_varied() {
    let o = opts(true, 37, 20_000, 32);
    let (mut direct, mut composed, mut errors) = (0, 0, 0);
    for case in all_cases() {
        let a = run(&case, &o, Accept::Always);
        assert_eq!(a, run(&case, &o, Accept::Always), "seed {:#x}", case.seed);
        match a {
            Ok(a) if a.is_direct() => direct += 1,
            Ok(_) => composed += 1,
            Err(_) => errors += 1,
        }
    }
    assert!(
        direct > 0 && composed > 0 && errors > 0,
        "{direct} {composed} {errors}"
    );
}
