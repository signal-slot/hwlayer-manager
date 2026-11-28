//! `composition_core::advise` is deterministic.
//!
//! The rustdoc of `advise` says "Nothing is remembered between calls, and the
//! same input always gives the same advice." These tests check exactly that:
//! repeated calls on one input, and calls on scenes built twice in the same
//! way. The documentation says nothing about input orders that are
//! irrelevant (the order of `frame.layers` is the stacking order, and the
//! lookup is only asked by buffer id), so no order-independence is claimed or
//! tested here.
//!
//! Scenes are hand-built; the generator is a small inline LCG, no crates.

use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, ScaleLimits, Size, Transform, Verdict,
    Zpos,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;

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

struct Scene {
    caps: Capabilities,
    buffers: Vec<(BufferId, BufferInfo)>,
    layers: Vec<Layer>,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers.iter().find(|(i, _)| *i == buffer).map(|b| b.1)
    }
}

fn caps(planes: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for n in 0..planes {
        let mut p = PlaneCaps {
            id: PlaneId(30 + n),
            kind: if n == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            scaling: if n % 2 == 0 {
                Some(ScaleLimits {
                    max_upscale: 8 << 16,
                    max_downscale: 4 << 16,
                })
            } else {
                None
            },
            plane_alpha: true,
            blend_modes: 0b111,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range {
                min: 0,
                max: planes as i32 - 1,
            },
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

/// `n` layers on `planes` planes; the shapes come from `seed` (0 gives
/// full-screen layers).
fn scene(planes: u32, n: u32, seed: u64) -> Scene {
    let mut rng = Lcg(seed);
    let mut buffers = Vec::new();
    let mut layers = Vec::new();
    for i in 0..n {
        let (w, h) = if seed == 0 {
            (1920, 1080)
        } else {
            (64 + rng.below(1857) as u32, 64 + rng.below(1017) as u32)
        };
        let id = BufferId(i + 1);
        buffers.push((
            id,
            BufferInfo {
                size: Size::new(w, h),
                format: XR24,
                modifier: Modifier::LINEAR,
            },
        ));
        let src = Rect::new(0, 0, w, h);
        let dst = if seed == 0 {
            src
        } else {
            Rect::new(rng.below(200) as i32, rng.below(200) as i32, w, h)
        };
        layers.push(Layer::new(id, src, dst, i as i32));
    }
    Scene {
        caps: caps(planes),
        buffers,
        layers,
    }
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

fn run(s: &Scene) -> Result<Advice, AdviceError> {
    let frame = Frame {
        output: OUT,
        layers: &s.layers,
    };
    advise(&frame, &s.caps, s, &options(), |_, _| Verdict::Accept)
}

/// Shapes covering fit, composition and over-subscription.
const SHAPES: [(u32, u32); 6] = [(2, 1), (2, 2), (2, 3), (2, 5), (4, 6), (6, 6)];

#[test]
fn repeated_calls_give_identical_advice() {
    for (planes, n) in SHAPES {
        let s = scene(planes, n, 0);
        let first = run(&s);
        assert!(first.is_ok(), "{planes} planes, {n} layers");
        for _ in 0..50 {
            assert_eq!(run(&s), first, "{planes} planes, {n} layers");
        }
    }
}

#[test]
fn scenes_built_twice_give_identical_advice() {
    for seed in 0..64u64 {
        for (planes, n) in SHAPES {
            let a = scene(planes, n, seed);
            let b = scene(planes, n, seed);
            assert_eq!(run(&a), run(&b), "seed {seed}, {planes} planes, {n} layers");
        }
    }
}

#[test]
fn repeated_calls_on_random_scenes_are_identical() {
    for seed in 1..64u64 {
        let s = scene(3, 7, seed);
        let first = run(&s);
        for _ in 0..5 {
            assert_eq!(run(&s), first, "seed {seed}");
        }
    }
}

#[test]
fn accept_sees_the_same_calls_every_time() {
    // The caller's check is part of the input: with a recording check the
    // sequence of (plan, target index) it is asked about must repeat too.
    let s = scene(2, 4, 0);
    let record = || {
        let frame = Frame {
            output: OUT,
            layers: &s.layers,
        };
        let mut seen: Vec<(Plan, Option<usize>)> = Vec::new();
        let advice = advise(&frame, &s.caps, &s, &options(), |p, t| {
            seen.push((*p, t));
            // Refuse the first two checks so more than one candidate runs.
            if seen.len() <= 2 {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        });
        (advice, seen)
    };
    let first = record();
    assert!(first.1.len() >= 2, "expected several checks");
    for _ in 0..20 {
        assert_eq!(record(), first);
    }
}

#[test]
fn errors_repeat_too() {
    let s = scene(2, 2, 0);
    let frame = Frame {
        output: OutputId(9),
        layers: &s.layers,
    };
    let call = || advise(&frame, &s.caps, &s, &options(), |_, _| Verdict::Accept);
    let first = call();
    assert_eq!(first, Err(AdviceError::UnknownOutput(OutputId(9))));
    for _ in 0..10 {
        assert_eq!(call(), first);
    }
}
