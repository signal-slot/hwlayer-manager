//! Golden pins of the stateless `composition_core::advise` on fake
//! topologies.
//!
//! For each topology a fixed, seeded set of frames is run through `advise`
//! with several `AdviseOptions` (compose target `None` / `Some`, default and
//! small budgets) and several accept closures (always `Accept`, periodic
//! refusal, a hash-of-the-plane-set refusal). The full result of every run
//! (the error, or every `LayerAdvice`, `compose`, `compose_run`,
//! `candidates`, `backend_checks`) is folded into one FNV-1a `u64` per
//! topology and compared with a constant taken from the tree at the time of
//! writing.
//!
//! A mismatch means the stateless behaviour of `advise` changed (or that the
//! `Debug` form of a result type did, which feeds the digest). That is only
//! right when the change is intended; then take the new constants from the
//! failing assert message.
//!
//! Generators and topologies are copies, not shared code (the sources are
//! not edited):
//!
//! * `fuzz_src`: `advise_fuzz.rs` (splitmix64, the seven topologies,
//!   `gen_buffers`, `gen_layer`, `Check`),
//! * `random_src`: `advise_random_scenes.rs` (xorshift64*, the six
//!   driver-profile-shaped capability sets, `gen_scene`),
//! * `rk3588_src`: `advise_scenes.rs` (`mod rk3588`, full-screen layers).
//!
//! Host-only digests of today's results; not a hardware result and no claim
//! that any compositor accepts the advice.

use composition_core::{
    advise, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, Frame, Layer, Modifier, OutputId, PixelFormat, SearchLimits, Verdict,
};

// ---- copies from advise_fuzz.rs -----------------------------------------
mod fuzz_src {
    #![allow(dead_code)]
    use composition_core::fixed::FixedVec;
    use composition_core::{
        BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Layer,
        OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, ScaleLimits,
        Size, Transform, Verdict, Zpos, ALPHA_OPAQUE,
    };

    /// splitmix64, as in `malformed_frames.rs`.
    pub struct Rng(pub u64);

    impl Rng {
        pub fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        /// Uniform in `0..bound`; `bound` must be at least 1.
        pub fn below(&mut self, bound: u32) -> u32 {
            ((self.next_u64() >> 32) as u32) % bound
        }

        fn chance(&mut self, num: u32, den: u32) -> bool {
            self.below(den) < num
        }

        fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
            items[self.below(items.len() as u32) as usize]
        }
    }

    const XRGB: FormatModifier = FormatModifier::linear(PixelFormat::XRGB8888);
    const ARGB: FormatModifier = FormatModifier::linear(PixelFormat::ARGB8888);
    const RGB565: FormatModifier = FormatModifier::linear(PixelFormat::RGB565);
    const NV12: FormatModifier = FormatModifier::linear(PixelFormat::NV12);

    fn plane(id: u32, kind: PlaneKind, zpos: Zpos, formats: &[FormatModifier]) -> PlaneCaps {
        PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 0b11,
            formats: FixedVec::from_slice(formats).unwrap(),
            scaling: None,
            max_source: None,
            plane_alpha: true,
            blend_modes: 0b111,
            transforms: 0b111_111,
            zpos,
            full_output_only: false,
        }
    }

    fn caps_with(outputs: &[(u32, u32, u32)], planes: &[PlaneCaps]) -> Capabilities {
        let mut caps = Capabilities::default();
        for &(id, width, height) in outputs {
            caps.outputs
                .push(OutputCaps {
                    id: OutputId(id),
                    size: Size::new(width, height),
                    refresh_mhz: 60_000,
                })
                .unwrap();
        }
        for p in planes {
            caps.planes.push(*p).unwrap();
        }
        caps
    }

    type Topology = (&'static str, fn() -> Capabilities);

    /// Fake topologies: the shapes of the LTDC, a four-overlay scaler SoC, a
    /// single full-output primary, a primary plus cursor, two outputs with split
    /// planes, and one with planes that take nothing.
    pub fn topologies() -> [Topology; 7] {
        [
            ("ltdc-like, three planes", || {
                let mut planes = [
                    plane(
                        34,
                        PlaneKind::Primary,
                        Zpos::Range { min: 0, max: 2 },
                        &[XRGB, ARGB, RGB565],
                    ),
                    plane(
                        42,
                        PlaneKind::Overlay,
                        Zpos::Range { min: 0, max: 2 },
                        &[XRGB, ARGB, NV12],
                    ),
                    plane(
                        49,
                        PlaneKind::Overlay,
                        Zpos::Range { min: 0, max: 2 },
                        &[XRGB, ARGB],
                    ),
                ];
                for p in &mut planes {
                    p.outputs = 1;
                    p.blend_modes = BlendMode::Premultiplied.mask();
                    p.transforms = 0;
                }
                caps_with(&[(0, 1920, 1080)], &planes)
            }),
            ("four overlays with scalers", || {
                let mut a = plane(
                    1,
                    PlaneKind::Overlay,
                    Zpos::Range { min: 0, max: 3 },
                    &[XRGB, ARGB],
                );
                a.scaling = Some(ScaleLimits {
                    max_upscale: 8 << 16,
                    max_downscale: 8 << 16,
                });
                let mut b = plane(
                    2,
                    PlaneKind::Overlay,
                    Zpos::Range { min: 0, max: 3 },
                    &[XRGB, ARGB],
                );
                b.scaling = Some(ScaleLimits {
                    max_upscale: 2 << 16,
                    max_downscale: 2 << 16,
                });
                let c = plane(3, PlaneKind::Overlay, Zpos::Fixed(2), &[RGB565, XRGB]);
                let d = plane(
                    4,
                    PlaneKind::Overlay,
                    Zpos::Range { min: 0, max: 1 },
                    &[ARGB, NV12],
                );
                caps_with(&[(0, 1920, 1080)], &[a, b, c, d])
            }),
            ("single full-output primary", || {
                let mut p = plane(1, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB, RGB565]);
                p.full_output_only = true;
                p.plane_alpha = false;
                p.blend_modes = BlendMode::Opaque.mask();
                caps_with(&[(0, 1920, 1080)], &[p])
            }),
            ("primary and cursor", || {
                let mut primary = plane(1, PlaneKind::Primary, Zpos::Fixed(0), &[XRGB, ARGB]);
                primary.full_output_only = true;
                let mut cursor = plane(2, PlaneKind::Cursor, Zpos::Fixed(8), &[ARGB]);
                cursor.max_source = Some(Size::new(64, 64));
                caps_with(&[(0, 1280, 720)], &[primary, cursor])
            }),
            ("two outputs, split planes", || {
                let mut first = plane(1, PlaneKind::Overlay, Zpos::Fixed(0), &[XRGB]);
                first.outputs = 0b01;
                let mut second = plane(2, PlaneKind::Overlay, Zpos::Fixed(0), &[ARGB]);
                second.outputs = 0b10;
                let both = plane(3, PlaneKind::Overlay, Zpos::Fixed(1), &[XRGB, ARGB]);
                caps_with(&[(0, 1920, 1080), (1, 800, 480)], &[first, second, both])
            }),
            ("planes without formats", || {
                let a = plane(1, PlaneKind::Overlay, Zpos::Fixed(0), &[]);
                let b = plane(2, PlaneKind::Overlay, Zpos::Fixed(1), &[]);
                caps_with(&[(0, 1920, 1080)], &[a, b])
            }),
            ("many planes", || {
                let planes: Vec<PlaneCaps> = (0..8)
                    .map(|i| {
                        let mut p = plane(
                            10 + i,
                            PlaneKind::Overlay,
                            Zpos::Range { min: 0, max: 7 },
                            &[XRGB, ARGB],
                        );
                        p.outputs = 1;
                        p
                    })
                    .collect();
                caps_with(&[(0, 1920, 1080)], &planes)
            }),
        ]
    }
    struct Buffers(Vec<(BufferId, BufferInfo)>);

    impl BufferLookup for Buffers {
        fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
            self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
        }
    }

    /// The caller's check: a pure function of the plane set, so advice is
    /// repeatable. `refuse` is the share of plane sets refused, out of 8.
    #[derive(Clone, Copy, Debug)]
    pub struct Check {
        pub seed: u64,
        pub refuse: u32,
        pub give_up: bool,
    }

    impl Check {
        pub fn verdict(&self, plan: &Plan) -> Verdict {
            if self.give_up {
                return Verdict::GiveUp;
            }
            let mut h = self.seed;
            for a in plan.assignments() {
                h = h
                    .wrapping_mul(0x100_0000_01B3)
                    .wrapping_add(a.plane_index as u64 * 31 + (a.zpos as i64 as u64));
            }
            let mut rng = Rng(h);
            if rng.below(8) < self.refuse {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        }
    }
    pub fn gen_buffers(rng: &mut Rng, caps: &Capabilities) -> Vec<(BufferId, BufferInfo)> {
        let mut formats: Vec<FormatModifier> = Vec::new();
        for p in caps.planes.iter() {
            formats.extend(p.formats.iter().copied());
        }
        if formats.is_empty() {
            formats.push(XRGB);
        }
        (0..1 + rng.below(6))
            .map(|i| {
                let f = if rng.chance(1, 8) {
                    // A format no plane lists.
                    FormatModifier::linear(PixelFormat::fourcc(b"ABCD"))
                } else {
                    rng.one_of(&formats)
                };
                let width = rng.one_of(&[16, 64, 200, 640, 1920]);
                let height = rng.one_of(&[16, 64, 100, 480, 1080]);
                (
                    BufferId(1 + i),
                    BufferInfo {
                        size: Size::new(width, height),
                        format: f.format,
                        modifier: f.modifier,
                    },
                )
            })
            .collect()
    }

    pub fn gen_layer(rng: &mut Rng, buffers: &[(BufferId, BufferInfo)], out: Size) -> Layer {
        let (id, info) = buffers[rng.below(buffers.len() as u32) as usize];
        let mut buffer = id;
        let mut source = Rect::new(0, 0, info.size.width, info.size.height);
        if rng.chance(1, 2) {
            let w = 1 + rng.below(info.size.width);
            let h = 1 + rng.below(info.size.height);
            source = Rect::new(
                rng.below(info.size.width - w + 1) as i32,
                rng.below(info.size.height - h + 1) as i32,
                w,
                h,
            );
        }
        let ow = out.width.max(1);
        let oh = out.height.max(1);
        let destination = match rng.below(10) {
            0 => Rect::new(0, 0, out.width, out.height),
            // Same size as the source: no scaling needed.
            1..=4 => Rect::new(
                rng.below(ow) as i32,
                rng.below(oh) as i32,
                source.width,
                source.height,
            ),
            5..=6 => Rect::new(
                rng.below(ow) as i32,
                rng.below(oh) as i32,
                1 + rng.below(ow),
                1 + rng.below(oh),
            ),
            // Partly off the output.
            7 => Rect::new(-(rng.below(300) as i32), -(rng.below(300) as i32), 400, 300),
            // Entirely off the output.
            8 => Rect::new(out.width as i32 + 10, 0, 100, 100),
            _ => Rect::new(
                rng.below(ow) as i32,
                rng.below(oh) as i32,
                1 + rng.below(3000),
                1 + rng.below(3000),
            ),
        };
        let mut layer = Layer::new(
            buffer,
            source,
            destination,
            rng.one_of(&[-2, 0, 0, 1, 1, 2, 5]),
        );
        layer.alpha = rng.one_of(&[ALPHA_OPAQUE, ALPHA_OPAQUE, ALPHA_OPAQUE, 0x8000]);
        layer.blend = rng.one_of(&[
            BlendMode::Opaque,
            BlendMode::Premultiplied,
            BlendMode::Opaque,
        ]);
        layer.transform = rng.one_of(&[
            Transform::Normal,
            Transform::Normal,
            Transform::Normal,
            Transform::Rotate180,
            Transform::FlipH,
            Transform::Rotate90,
        ]);
        // Malformations.
        match rng.below(60) {
            0 => buffer = BufferId(900 + rng.below(5)),
            1 => layer.source = Rect::new(0, 0, 0, 5),
            2 => layer.source = Rect::new(info.size.width as i32 - 1, 0, 2, 1),
            3 => layer.source = Rect::new(-1, 0, 1, 1),
            4 => layer.destination = Rect::new(5, 5, 0, 10),
            5 => layer.destination = Rect::new(5, 5, 10, 0),
            _ => {}
        }
        layer.buffer = buffer;
        layer
    }
}

// ---- copies from advise_random_scenes.rs --------------------------------
mod random_src {
    #![allow(dead_code)]
    use composition_core::fixed::FixedVec;
    use composition_core::{
        AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget,
        FormatModifier, Layer, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
        PlaneId, PlaneKind, Rect, ResourceGroup, ScaleLimits, SearchLimits, Size, Transform, Zpos,
        ALPHA_OPAQUE,
    };

    pub const OUT: OutputId = OutputId(0);
    const OUT_SIZE: Size = Size::new(1920, 1080);

    /// xorshift64*: small, fixed, no crate.
    pub struct Rng(pub u64);

    impl Rng {
        pub fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }

        /// Uniform enough in `0..bound` (`bound` >= 1).
        pub fn below(&mut self, bound: u32) -> u32 {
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
    pub struct Shape {
        pub name: &'static str,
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

    pub fn shapes() -> Vec<Shape> {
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

    pub fn caps_of(shape: &Shape) -> Capabilities {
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

    pub struct Buffers(pub Vec<(BufferId, BufferInfo)>);

    impl BufferLookup for Buffers {
        fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
            self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
        }
    }

    pub struct Scene {
        pub buffers: Buffers,
        pub layers: Vec<Layer>,
        options: AdviseOptions,
        /// Verdict seed: the caller's check refuses some plane sets, purely by
        /// their content, so the call is repeatable.
        pub refuse_seed: u64,
        refuse_of_8: u32,
    }

    pub fn gen_scene(rng: &mut Rng) -> Scene {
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
                let mut layer =
                    Layer::new(id, source, destination, rng.pick(&[-2, 0, 0, 1, 1, 2, 5]));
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
}

// ---- copies from advise_scenes.rs (mod rk3588) --------------------------
mod rk3588_src {
    use composition_core::{
        BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Layer, Modifier, OutputCaps,
        OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
    };
    const XR24: PixelFormat = PixelFormat::XRGB8888;

    fn info(size: Size, format: PixelFormat) -> BufferInfo {
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        }
    }

    pub const VP0: OutputId = OutputId(0);
    pub const VP1: OutputId = OutputId(1);
    /// A third output no plane reaches.
    pub const VP2: OutputId = OutputId(2);
    pub const SCREEN: Size = Size::new(1920, 1080);
    pub const FULL: Rect = Rect::new(0, 0, 1920, 1080);

    const PLANES: [(u32, PlaneKind, u32, bool); 8] = [
        (33, PlaneKind::Primary, 0b01, false),
        (39, PlaneKind::Primary, 0b10, false),
        (45, PlaneKind::Overlay, 0b11, false),
        (51, PlaneKind::Overlay, 0b11, false),
        (57, PlaneKind::Overlay, 0b11, true),
        (63, PlaneKind::Overlay, 0b11, true),
        (69, PlaneKind::Overlay, 0b11, true),
        (75, PlaneKind::Overlay, 0b11, true),
    ];

    pub fn caps() -> Capabilities {
        let mut caps = Capabilities::default();
        for id in [VP0, VP1, VP2] {
            caps.outputs
                .push(OutputCaps {
                    id,
                    size: SCREEN,
                    refresh_mhz: 60_000,
                })
                .unwrap();
        }
        for (id, kind, outputs, esmart) in PLANES {
            let mut p = PlaneCaps {
                id: PlaneId(id),
                kind,
                outputs,
                zpos: Zpos::Range { min: 0, max: 7 },
                plane_alpha: true,
                blend_modes: BlendMode::Opaque.mask()
                    | BlendMode::Premultiplied.mask()
                    | BlendMode::Coverage.mask(),
                ..PlaneCaps::default()
            };
            p.formats.push(FormatModifier::linear(XR24)).unwrap();
            p.formats
                .push(FormatModifier::linear(PixelFormat::ARGB8888))
                .unwrap();
            if esmart {
                p.formats
                    .push(FormatModifier::linear(PixelFormat::NV12))
                    .unwrap();
            }
            caps.planes.push(p).unwrap();
        }
        caps
    }

    pub fn buffers(n: u32) -> Vec<(BufferId, BufferInfo)> {
        (1..=n).map(|i| (BufferId(i), info(SCREEN, XR24))).collect()
    }

    pub fn layers(n: u32) -> Vec<Layer> {
        (0..n)
            .map(|i| Layer::new(BufferId(1 + i), FULL, FULL, i as i32))
            .collect()
    }
}

// ---- the pins -----------------------------------------------------------

const TARGET: ComposeTarget = ComposeTarget {
    format: PixelFormat::XRGB8888,
    modifier: Modifier::LINEAR,
    blend: BlendMode::Opaque,
};

struct Lookup<'a>(&'a [(BufferId, BufferInfo)]);

impl BufferLookup for Lookup<'_> {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

/// FNV-1a over bytes, 64 bit.
struct Digest(u64);

impl Digest {
    fn new() -> Self {
        Digest(0xcbf2_9ce4_8422_2325)
    }

    fn text(&mut self, s: &str) {
        for &b in s.as_bytes().iter().chain(&[0xff]) {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100_0000_01b3);
        }
    }
}

/// Every run of one frame: compose `None` / `Some`, two budgets, three
/// accept closures; the full result of each is folded into `digest`.
fn run_variants(
    digest: &mut Digest,
    caps: &Capabilities,
    output: OutputId,
    layers: &[Layer],
    buffers: &[(BufferId, BufferInfo)],
    check_seed: u64,
) {
    let frame = Frame { output, layers };
    let lookup = Lookup(buffers);
    for compose in [None, Some(TARGET)] {
        for (steps, backend_checks, max_candidates) in [(20_000, 32, 137), (40, 3, 4)] {
            let options = AdviseOptions {
                limits: SearchLimits {
                    steps,
                    backend_checks,
                },
                max_candidates,
                compose,
            };
            for accept in 0..3 {
                let hash = fuzz_src::Check {
                    seed: check_seed,
                    refuse: 3,
                    give_up: false,
                };
                let mut calls = 0u32;
                let result = advise(&frame, caps, &lookup, &options, |plan, _| {
                    calls += 1;
                    match accept {
                        0 => Verdict::Accept,
                        // Periodic refusal: every third call.
                        1 if calls % 3 == 0 => Verdict::TryNext,
                        1 => Verdict::Accept,
                        _ => hash.verdict(plan),
                    }
                });
                digest.text(&format!("{compose:?}/{steps}/{backend_checks}/{accept}"));
                match &result {
                    Err(e) => digest.text(&format!("err {e:?}")),
                    Ok(a) => {
                        for l in a.layers() {
                            digest.text(&format!("{l:?}"));
                        }
                        digest.text(&format!(
                            "{:?} {:?} {} {}",
                            a.compose(),
                            a.compose_run(),
                            a.candidates(),
                            a.backend_checks()
                        ));
                    }
                }
                digest.text(&format!("calls {calls}"));
            }
        }
    }
}

const FRAMES: u32 = 40;
const SEED: u64 = 0x601d_e4ad_5eed_0001;

/// Frames of `advise_fuzz.rs`' generator over one of its topologies.
fn fuzz_digest(index: usize, build: fn() -> Capabilities) -> u64 {
    let caps = build();
    let mut rng = fuzz_src::Rng(SEED ^ ((index as u64 + 1) << 32));
    let mut digest = Digest::new();
    for frame_index in 0..FRAMES {
        let output = &caps.outputs[rng.below(caps.outputs.len() as u32) as usize];
        let buffers = fuzz_src::gen_buffers(&mut rng, &caps);
        let count = match frame_index {
            9 | 19 | 29 => 16,
            39 => 17,
            _ => rng.below(7),
        };
        let layers: Vec<Layer> = (0..count)
            .map(|_| fuzz_src::gen_layer(&mut rng, &buffers, output.size))
            .collect();
        let check_seed = rng.next_u64();
        run_variants(&mut digest, &caps, output.id, &layers, &buffers, check_seed);
    }
    digest.0
}

/// Scenes of `advise_random_scenes.rs`' generator over one of its shapes.
fn random_digest(index: usize) -> u64 {
    let shapes = random_src::shapes();
    let caps = random_src::caps_of(&shapes[index]);
    let mut rng = random_src::Rng((SEED ^ ((index as u64 + 101) << 32)) | 1);
    let mut digest = Digest::new();
    for _ in 0..FRAMES {
        let scene = random_src::gen_scene(&mut rng);
        run_variants(
            &mut digest,
            &caps,
            random_src::OUT,
            &scene.layers,
            &scene.buffers.0,
            scene.refuse_seed,
        );
    }
    digest.0
}

/// Full-screen layer stacks of `advise_scenes.rs`' RK3588 model, zero to
/// seventeen layers, on its three outputs (the third is reached by no plane).
fn rk3588_digest() -> u64 {
    let caps = rk3588_src::caps();
    let mut digest = Digest::new();
    for output in [rk3588_src::VP0, rk3588_src::VP1, rk3588_src::VP2] {
        for n in 0..=17u32 {
            let buffers = rk3588_src::buffers(n);
            let layers = rk3588_src::layers(n);
            run_variants(&mut digest, &caps, output, &layers, &buffers, 7 + n as u64);
        }
    }
    digest.0
}

/// If a digest below changes, the stateless behaviour of `advise` changed
/// (design note `docs/engine-advise-stateful-design.md`: the stateless path
/// must stay as it is). Update a constant only for an intended change.
const GOLDEN: [(&str, u64); 14] = [
    ("fuzz: ltdc-like, three planes", 0xc8573097a68b5cea),
    ("fuzz: four overlays with scalers", 0xcd5d8d241aecfd2d),
    ("fuzz: single full-output primary", 0xf9c6fabbe133aae5),
    ("fuzz: primary and cursor", 0x8b366c29753db7df),
    ("fuzz: two outputs, split planes", 0x144e949fe1b6f246),
    ("fuzz: planes without formats", 0x77de74f0c4a6b9af),
    ("fuzz: many planes", 0x620aed6ceac4ffcd),
    ("random: Generic", 0x8898a7e7e9163024),
    ("random: Imx95Dpu", 0xd0bec2720eef4383),
    ("random: Stm32Ltdc", 0x0651dd0d59a0278f),
    ("random: Rk3588Vop2", 0xde3f10a4f5e1cbf9),
    ("random: Vc4Hvs5", 0x4c24047a456e9665),
    ("random: Vc4Hvs6", 0xf62f3173dd747cc3),
    ("scenes: rk3588", 0x3dba01f7e275c87c),
];

#[test]
fn stateless_advice_digests_per_topology_are_pinned() {
    let mut got: Vec<(String, u64)> = Vec::new();
    for (i, (name, build)) in fuzz_src::topologies().into_iter().enumerate() {
        got.push((format!("fuzz: {name}"), fuzz_digest(i, build)));
    }
    for (i, shape) in random_src::shapes().iter().enumerate() {
        got.push((format!("random: {}", shape.name), random_digest(i)));
    }
    got.push(("scenes: rk3588".to_string(), rk3588_digest()));

    assert_eq!(got.len(), GOLDEN.len());
    let mut report = String::new();
    for ((name, digest), (want_name, want)) in got.iter().zip(GOLDEN) {
        assert_eq!(name, want_name);
        if *digest != want {
            report += &format!("    (\"{name}\", {digest:#018x}),  // was {want:#018x}\n");
        }
    }
    assert!(
        report.is_empty(),
        "stateless advise changed; digests now:\n{report}"
    );
}
