//! Seeded random scenes through `composition_core::advise`, one capability
//! set per `DriverProfile`.
//!
//! `DriverProfile` lives in `composition-drm`, which `composition-fake` does
//! not depend on (and this test adds no dependency). So the six profiles are
//! rebuilt here as capability sets of the same *shape* as
//! `DriverProfile::apply` produces on the boards' plane lists: plane counts,
//! formats, scaling limits, `max_source`, blend masks and resource groups. They
//! are copies written from `crates/composition-drm/src/profile.rs` and
//! `profile/{rk3588,vc4}.rs`, **not** the profile code itself; a change there
//! is not followed here. The plane lists (counts, formats) are made up for the
//! test, not recorded from boards (not measured).
//!
//! Properties checked for every scene on every profile:
//!
//! * `advise` does not panic (debug builds also catch overflow),
//! * the same input twice gives the same result,
//! * only the errors a scene can cause occur (never `UnknownOutput`,
//!   `TooManyLayers`, `UnknownBuffer`, `InvalidSource`, `InvalidDestination`:
//!   the generator makes valid input),
//! * an advice has one entry per layer; a layer is placed once (on one plane,
//!   composed, or hidden); at most one plane per layer index,
//! * no plane is used twice, composition target included,
//! * every plane used exists, reaches the output, and lists the format and
//!   modifier of the buffer placed on it (for the target: its own format),
//! * the planes used fit the plane count and the profile's `ANY` resource
//!   group,
//! * the zpos of an assignment is one the plane allows.
//!
//! `COMPOSITION_RANDOM_SCENES` sets the scenes per profile (default 700) and
//! `COMPOSITION_RANDOM_SEED` the base seed. A failure prints the profile, the
//! seed and the scene index.

use composition_core::fixed::FixedVec;
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, LayerTraits, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, ResourceGroup,
    ScaleLimits, SearchLimits, Size, Transform, Verdict, Zpos, ALPHA_OPAQUE,
};

const DEFAULT_SCENES: u32 = 700;
const DEFAULT_SEED: u64 = 0x5eed_0a11_5ce7_e5a1;
const OUT: OutputId = OutputId(0);
const OUT_SIZE: Size = Size::new(1920, 1080);

/// xorshift64*: small, fixed, no crate.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform enough in `0..bound` (`bound` >= 1).
    fn below(&mut self, bound: u32) -> u32 {
        ((self.next() >> 32) as u32) % bound
    }

    fn chance(&mut self, num: u32, den: u32) -> bool {
        self.below(den) < num
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u32) as usize]
    }
}

const ARGB: PixelFormat = PixelFormat::ARGB8888;
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const RGB565: PixelFormat = PixelFormat::RGB565;
const NV12: PixelFormat = PixelFormat::NV12;

/// Parameters that differ between the profiles' plane lists.
struct Shape {
    name: &'static str,
    /// (kind, formats) per plane, in plane order.
    planes: Vec<(PlaneKind, Vec<PixelFormat>)>,
    /// Plane blend modes.
    blend: u8,
    scaling: Option<ScaleLimits>,
    max_source: Option<Size>,
    /// Capacity of the `ANY` resource group over all planes, if any.
    any_capacity: Option<u8>,
    /// Extra groups, as the profile adds them.
    groups: Vec<(LayerTraits, u8)>,
    transforms: u8,
}

fn all_blend() -> u8 {
    BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask() | BlendMode::Coverage.mask()
}

fn overlays(n: usize, formats: &[PixelFormat]) -> Vec<(PlaneKind, Vec<PixelFormat>)> {
    (0..n)
        .map(|i| {
            let kind = if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            };
            (kind, formats.to_vec())
        })
        .collect()
}

fn shapes() -> Vec<Shape> {
    let up = |max_up: u32, max_down: u32| ScaleLimits {
        max_upscale: max_up << 16,
        max_downscale: max_down << 16,
    };
    vec![
        // Generic: only what KMS reports; nothing added.
        Shape {
            name: "Generic",
            planes: overlays(4, &[XRGB, ARGB, RGB565]),
            blend: all_blend(),
            scaling: None,
            max_source: None,
            any_capacity: None,
            groups: vec![],
            transforms: 0b111,
        },
        // Imx95Dpu: six alike planes, 2048x up, no down, 8192 source, ANY=6,
        // scaled-or-YUV=4, one H and one V scaler.
        Shape {
            name: "Imx95Dpu",
            planes: overlays(6, &[ARGB, XRGB, NV12]),
            blend: all_blend(),
            scaling: Some(up(2048, 1)),
            max_source: Some(Size::new(8192, 8192)),
            any_capacity: Some(6),
            groups: vec![
                (LayerTraits::SCALED.union(LayerTraits::YUV), 4),
                (LayerTraits::SCALED_H, 1),
                (LayerTraits::SCALED_V, 1),
            ],
            transforms: 0,
        },
        // Stm32Ltdc: three planes, straight alpha, upscale only.
        Shape {
            name: "Stm32Ltdc",
            planes: overlays(3, &[ARGB, XRGB, RGB565, NV12]),
            blend: BlendMode::Coverage.mask(),
            scaling: Some(up(1080, 1)),
            max_source: None,
            any_capacity: None,
            groups: vec![],
            transforms: 0,
        },
        // Rk3588Vop2: eight windows, 8x down, 4096x4320 source, one budget.
        Shape {
            name: "Rk3588Vop2",
            planes: overlays(8, &[ARGB, XRGB, NV12]),
            blend: all_blend(),
            scaling: Some(ScaleLimits {
                max_upscale: 8 << 16,
                max_downscale: 8 << 16,
            }),
            max_source: Some(Size::new(4096, 4320)),
            any_capacity: Some(8),
            groups: vec![],
            transforms: 0b111,
        },
        // Vc4Hvs5: HVS5 limits; 16 layers fit the display list.
        Shape {
            name: "Vc4Hvs5",
            planes: overlays(6, &[ARGB, XRGB, RGB565, NV12]),
            blend: all_blend(),
            scaling: Some(up(16, 16)),
            max_source: Some(Size::new(8191, 8191)),
            any_capacity: Some(16),
            groups: vec![(LayerTraits::SCALED, 8)],
            transforms: 0b111,
        },
        // Vc4Hvs6: as HVS5 with its own LBM capacity.
        Shape {
            name: "Vc4Hvs6",
            planes: overlays(8, &[ARGB, XRGB, RGB565, NV12]),
            blend: all_blend(),
            scaling: Some(up(16, 16)),
            max_source: Some(Size::new(16383, 16383)),
            any_capacity: Some(16),
            groups: vec![(LayerTraits::SCALED, 4)],
            transforms: 0b111,
        },
    ]
}

fn caps_of(shape: &Shape) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: OUT_SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let count = shape.planes.len() as i32;
    for (index, (kind, formats)) in shape.planes.iter().enumerate() {
        let mut formats_list = FixedVec::empty_filled(FormatModifier::default());
        formats_list.clear();
        for f in formats {
            formats_list.push(FormatModifier::linear(*f)).unwrap();
        }
        caps.planes
            .push(PlaneCaps {
                id: PlaneId(40 + index as u32),
                kind: *kind,
                outputs: 1,
                formats: formats_list,
                scaling: shape.scaling,
                max_source: shape.max_source,
                plane_alpha: true,
                blend_modes: shape.blend,
                transforms: shape.transforms,
                zpos: Zpos::Range {
                    min: 0,
                    max: count - 1,
                },
                full_output_only: false,
            })
            .unwrap();
    }
    let all = ((1u64 << shape.planes.len()) - 1) as u32;
    let mut groups = shape.groups.clone();
    if let Some(capacity) = shape.any_capacity {
        groups.push((LayerTraits::ANY, capacity));
    }
    for (consumers, capacity) in groups {
        caps.resource_groups
            .push(ResourceGroup {
                consumers,
                planes: all,
                capacity,
            })
            .unwrap();
    }
    caps
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

struct Scene {
    buffers: Buffers,
    layers: Vec<Layer>,
    options: AdviseOptions,
    /// Verdict seed: the caller's check refuses some plane sets, purely by
    /// their content, so the call is repeatable.
    refuse_seed: u64,
    refuse_of_8: u32,
}

fn gen_scene(rng: &mut Rng) -> Scene {
    let formats = [ARGB, XRGB, RGB565, NV12, PixelFormat::fourcc(b"ABCD")];
    let buffers: Vec<(BufferId, BufferInfo)> = (0..1 + rng.below(6))
        .map(|i| {
            (
                BufferId(1 + i),
                BufferInfo {
                    size: Size::new(
                        rng.pick(&[16, 64, 200, 640, 1280, 1920]),
                        rng.pick(&[16, 64, 100, 480, 720, 1080]),
                    ),
                    format: rng.pick(&formats),
                    modifier: Modifier::LINEAR,
                },
            )
        })
        .collect();
    // Layer counts 0..=16 with a bias to small scenes (run time).
    let count = if rng.chance(1, 10) {
        rng.below(17)
    } else {
        rng.below(8)
    };
    let layers = (0..count)
        .map(|_| {
            let (id, info) = buffers[rng.below(buffers.len() as u32) as usize];
            let w = 1 + rng.below(info.size.width);
            let h = 1 + rng.below(info.size.height);
            let source = if rng.chance(1, 2) {
                Rect::new(0, 0, info.size.width, info.size.height)
            } else {
                Rect::new(
                    rng.below(info.size.width - w + 1) as i32,
                    rng.below(info.size.height - h + 1) as i32,
                    w,
                    h,
                )
            };
            let destination = match rng.below(6) {
                0 => Rect::new(0, 0, OUT_SIZE.width, OUT_SIZE.height),
                1 | 2 => Rect::new(
                    rng.below(OUT_SIZE.width) as i32,
                    rng.below(OUT_SIZE.height) as i32,
                    source.width,
                    source.height,
                ),
                3 => Rect::new(
                    rng.below(OUT_SIZE.width) as i32,
                    rng.below(OUT_SIZE.height) as i32,
                    1 + rng.below(2500),
                    1 + rng.below(1500),
                ),
                // Partly off the output.
                4 => Rect::new(-(rng.below(300) as i32), -(rng.below(300) as i32), 400, 300),
                // Entirely off the output.
                _ => Rect::new(OUT_SIZE.width as i32 + 5, 0, 64, 64),
            };
            let mut layer = Layer::new(id, source, destination, rng.pick(&[-2, 0, 0, 1, 1, 2, 5]));
            layer.alpha = rng.pick(&[ALPHA_OPAQUE, ALPHA_OPAQUE, 0x8000]);
            layer.blend = rng.pick(&[
                BlendMode::Opaque,
                BlendMode::Premultiplied,
                BlendMode::Coverage,
            ]);
            layer.transform = rng.pick(&[
                Transform::Normal,
                Transform::Normal,
                Transform::Rotate180,
                Transform::FlipH,
                Transform::Rotate90,
            ]);
            layer
        })
        .collect();
    let compose = rng.chance(5, 6).then(|| ComposeTarget {
        format: rng.pick(&[XRGB, ARGB]),
        modifier: Modifier::LINEAR,
        blend: rng.pick(&[BlendMode::Opaque, BlendMode::Premultiplied]),
    });
    Scene {
        buffers: Buffers(buffers),
        layers,
        options: AdviseOptions {
            limits: SearchLimits {
                steps: rng.pick(&[20_000, 20_000, 200]),
                backend_checks: rng.pick(&[64, 64, 3]),
            },
            max_candidates: rng.pick(&[137, 137, 10]),
            compose,
        },
        refuse_seed: rng.next(),
        refuse_of_8: rng.pick(&[0, 0, 2, 5]),
    }
}

fn run(caps: &Capabilities, scene: &Scene) -> Result<Advice, AdviceError> {
    let frame = Frame {
        output: OUT,
        layers: &scene.layers,
    };
    advise(&frame, caps, &scene.buffers, &scene.options, |plan, _| {
        // Pure in the plane set.
        let mut h = scene.refuse_seed;
        for a in plan.assignments() {
            h = (h ^ (a.plane_index as u64 * 31 + a.zpos as i64 as u64))
                .wrapping_mul(0x100_0000_01B3);
        }
        if ((h >> 29) % 8) < scene.refuse_of_8 as u64 {
            Verdict::TryNext
        } else {
            Verdict::Accept
        }
    })
}

fn check_zpos(caps: &Capabilities, plane_index: usize, zpos: i32) {
    match caps.planes[plane_index].zpos {
        Zpos::Fixed(z) => assert_eq!(zpos, z, "zpos of a fixed plane"),
        Zpos::Range { min, max } => assert!((min..=max).contains(&zpos), "zpos out of range"),
    }
}

fn check_advice(shape: &Shape, caps: &Capabilities, scene: &Scene, advice: &Advice) {
    assert_eq!(
        advice.layers().len(),
        scene.layers.len(),
        "one entry per layer"
    );
    let mut used = vec![false; caps.planes.len()];
    let mut on_planes = 0usize;
    let mut take = |plane_index: usize, what: &str| {
        assert!(plane_index < caps.planes.len(), "{what}: plane index");
        assert!(!used[plane_index], "{what}: plane {plane_index} used twice");
        used[plane_index] = true;
        assert!(
            caps.planes[plane_index].outputs & 1 != 0,
            "{what}: plane does not reach the output"
        );
    };
    for (index, entry) in advice.layers().iter().enumerate() {
        if let Placement::Plane(a) = entry.placement {
            assert_eq!(a.layer, index, "assignment names its own layer");
            take(a.plane_index, "layer");
            on_planes += 1;
            assert_eq!(a.plane, caps.planes[a.plane_index].id, "plane id");
            let info = scene
                .buffers
                .buffer_info(scene.layers[index].buffer)
                .unwrap();
            assert!(
                caps.planes[a.plane_index]
                    .formats
                    .iter()
                    .any(|f| f.format == info.format && f.modifier == info.modifier),
                "layer {index}: format {:?} not listed by plane {}",
                info.format,
                a.plane_index
            );
            check_zpos(caps, a.plane_index, a.zpos);
        }
    }
    assert_eq!(on_planes, advice.promoted());
    let mut total = on_planes;
    match (advice.compose(), scene.options.compose) {
        (Some(c), Some(target)) => {
            take(c.plane_index, "compose target");
            total += 1;
            assert!(
                caps.planes[c.plane_index]
                    .formats
                    .iter()
                    .any(|f| f.format == target.format && f.modifier == target.modifier),
                "compose format not listed by its plane"
            );
            check_zpos(caps, c.plane_index, c.zpos);
        }
        (None, _) => {}
        (Some(_), None) => panic!("a compose assignment without a target"),
    }
    assert!(total <= caps.planes.len(), "more planes used than exist");
    if let Some(capacity) = shape.any_capacity {
        assert!(total <= capacity as usize, "ANY resource group exceeded");
    }
}

fn run_profile(shape: &Shape, seed: u64, scenes: u32) -> (u32, u32) {
    let caps = caps_of(shape);
    let mut rng = Rng(seed | 1);
    let (mut direct, mut composed) = (0, 0);
    for index in 0..scenes {
        let scene = gen_scene(&mut rng);
        let first = run(&caps, &scene);
        let second = run(&caps, &scene);
        let context = format!("profile {}, seed {seed:#x}, scene {index}", shape.name);
        assert_eq!(first, second, "not repeatable: {context}");
        match &first {
            Ok(advice) => {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    check_advice(shape, &caps, &scene, advice)
                }));
                if let Err(payload) = outcome {
                    eprintln!(
                        "{context}\nlayers: {:#?}\nadvice: {advice:#?}",
                        scene.layers
                    );
                    std::panic::resume_unwind(payload);
                }
                if advice.is_direct() {
                    direct += 1;
                } else {
                    composed += 1;
                }
            }
            Err(
                AdviceError::NoComposePlane { .. }
                | AdviceError::LimitExceeded
                | AdviceError::Aborted,
            ) => {}
            Err(other) => panic!("unexpected error {other:?}: {context}"),
        }
    }
    (direct, composed)
}

#[test]
fn advise_properties_hold_on_random_scenes_for_every_profile() {
    let scenes = std::env::var("COMPOSITION_RANDOM_SCENES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_SCENES);
    let base = std::env::var("COMPOSITION_RANDOM_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_SEED);
    let (mut direct, mut composed) = (0, 0);
    for (n, shape) in shapes().iter().enumerate() {
        let seed = base.wrapping_add((n as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let (d, c) = run_profile(shape, seed, scenes);
        eprintln!("{}: {d} direct, {c} composed of {scenes}", shape.name);
        direct += d;
        composed += c;
    }
    // The generator must reach both kinds of advice, or the properties check
    // little.
    if scenes >= DEFAULT_SCENES {
        assert!(direct > 100, "too few direct advices: {direct}");
        assert!(composed > 100, "too few composed advices: {composed}");
    }
}
