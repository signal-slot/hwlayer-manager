//! Long deterministic frame sequence on the MODELLED STM32MP257F-DK (LTDC)
//! topology (SoW §10). Model only, not a hardware result: the capabilities
//! are copied from `topology_stm32mp257.rs` (typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section)). A small inline LCG with a fixed
//! seed drives layer add/remove, z-order swaps, XRGB8888 <-> NV12 switches
//! and moves; after every frame the invariants below are checked.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;
use std::collections::{HashMap, HashSet};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const BUF: Size = Size::new(640, 360);
const FRAMES: usize = 300;
const SEED: u64 = 0x5EED_0257;

const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn ltdc_plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        scaling: None,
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
        ltdc_plane(P34, PlaneKind::Primary, &PACKED_YUV),
        ltdc_plane(P42, PlaneKind::Overlay, &yuv42),
        ltdc_plane(P49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// Fixed-seed LCG (Knuth MMIX constants); the high bits are used.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[derive(Clone, Copy)]
struct Entry {
    buffer: BufferId,
    dst: Rect,
}

fn random_dst(rng: &mut Lcg) -> Rect {
    let x = rng.below(1920 - 640 + 1) as i32;
    let y = rng.below(1080 - 360 + 1) as i32;
    Rect::new(x, y, 640, 360)
}

fn pick_free(rng: &mut Lcg, pool: &[BufferId], in_set: &[Entry]) -> Option<BufferId> {
    let free: Vec<BufferId> = pool
        .iter()
        .copied()
        .filter(|b| !in_set.iter().any(|e| e.buffer == *b))
        .collect();
    if free.is_empty() {
        None
    } else {
        Some(free[rng.below(free.len())])
    }
}

#[test]
fn long_sequence_keeps_invariants() {
    let mut engine = Engine::new(FakeBackend::new(observed_caps()));
    let xr_pool: Vec<BufferId> = (1..6).map(BufferId).collect();
    let nv_pool: Vec<BufferId> = (11..16).map(BufferId).collect();
    let mut format_of: HashMap<BufferId, PixelFormat> = HashMap::new();
    for (pool, format) in [(&xr_pool, XR24), (&nv_pool, NV12)] {
        for id in pool {
            engine
                .register_buffer(
                    *id,
                    BufferInfo {
                        size: BUF,
                        format,
                        modifier: Modifier::LINEAR,
                    },
                )
                .unwrap();
            engine.finish_write(*id).unwrap();
            format_of.insert(*id, format);
        }
    }

    let mut rng = Lcg(SEED);
    // The layers of the frame on screen, bottom (z 0) to top.
    let first_dst = random_dst(&mut rng);
    let mut current: Vec<Entry> = vec![Entry {
        buffer: xr_pool[0],
        dst: first_dst,
    }];
    // Buffers the engine still references (displayed or pending).
    let mut held: HashSet<BufferId> = HashSet::new();
    let mut uses: HashMap<BufferId, u32> = HashMap::new();
    let mut releases: HashMap<BufferId, u32> = HashMap::new();
    let (mut presented, mut refused) = (0u32, 0u32);
    let (mut nv12_frames, mut max_layers) = (0u32, 0usize);

    for n in 0..FRAMES {
        let mut candidate = current.clone();
        // One mutation per frame (the first frame shows the seed layer).
        if n > 0 {
            match rng.below(5) {
                0 if candidate.len() < 3 => {
                    let pool = if rng.below(3) == 0 {
                        &nv_pool
                    } else {
                        &xr_pool
                    };
                    if let Some(buffer) = pick_free(&mut rng, pool, &candidate) {
                        let at = rng.below(candidate.len() + 1);
                        let dst = random_dst(&mut rng);
                        candidate.insert(at, Entry { buffer, dst });
                    }
                }
                1 if candidate.len() > 1 => {
                    let at = rng.below(candidate.len());
                    candidate.remove(at);
                }
                2 if candidate.len() > 1 => {
                    let a = rng.below(candidate.len());
                    let b = rng.below(candidate.len());
                    candidate.swap(a, b);
                }
                3 => {
                    let at = rng.below(candidate.len());
                    let pool = if format_of[&candidate[at].buffer] == XR24 {
                        &nv_pool
                    } else {
                        &xr_pool
                    };
                    if let Some(buffer) = pick_free(&mut rng, pool, &candidate) {
                        candidate[at].buffer = buffer;
                    }
                }
                _ => {
                    let at = rng.below(candidate.len());
                    candidate[at].dst = random_dst(&mut rng);
                }
            }
        }

        let layers: Vec<Layer> = candidate
            .iter()
            .enumerate()
            .map(|(z, e)| {
                let mut layer = Layer::new(e.buffer, Rect::new(0, 0, 640, 360), e.dst, z as i32);
                layer.blend = BlendMode::Premultiplied;
                layer
            })
            .collect();
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let commits_before = engine.backend().commit_count();
        let two_nv12 = candidate
            .iter()
            .filter(|e| format_of[&e.buffer] == NV12)
            .count()
            > 1;
        match engine.present(&frame) {
            Err(Error::Plan(PlanError::NoPlane { .. })) => {
                // Only a second NV12 layer may be refused: plane 42 is the
                // only plane that lists it.
                assert!(two_nv12, "frame {n}: refused without two NV12 layers");
                assert_eq!(engine.backend().commit_count(), commits_before);
                refused += 1;
                // Nothing changed: the frame on screen is still `current`.
                if n > 0 {
                    for e in &current {
                        assert_eq!(engine.buffer_state(e.buffer), Some(BufferState::Scanning));
                    }
                }
                continue;
            }
            Err(other) => panic!("frame {n}: unexpected error {other:?}"),
            Ok(_) => assert!(!two_nv12, "frame {n}: two NV12 layers were accepted"),
        }
        assert_eq!(engine.backend().commit_count(), commits_before + 1);
        for e in &candidate {
            // A use is one stretch of residency, not one frame.
            if held.insert(e.buffer) {
                *uses.entry(e.buffer).or_default() += 1;
            }
        }
        engine.backend_mut().vsync();
        while let Some(event) = engine.poll_event().unwrap() {
            match event {
                DisplayEvent::Presented { .. } => presented += 1,
                DisplayEvent::Released { buffer } => {
                    assert!(held.remove(&buffer), "frame {n}: {buffer:?} released twice");
                    assert!(
                        !candidate.iter().any(|e| e.buffer == buffer),
                        "frame {n}: {buffer:?} released while on screen"
                    );
                    *releases.entry(buffer).or_default() += 1;
                }
                other => panic!("frame {n}: unexpected {other:?}"),
            }
        }
        current = candidate;

        // Invariants after the frame.
        let scanout = engine.backend().scanout(OUT).unwrap();
        assert_eq!(scanout.len(), current.len(), "frame {n}");
        let mut planes = HashSet::new();
        for state in scanout {
            assert!(planes.insert(state.plane), "frame {n}: plane used twice");
            if format_of[&state.buffer] == NV12 {
                assert_eq!(state.plane, P42, "frame {n}: NV12 off plane 42");
            }
        }
        let shown: HashSet<BufferId> = scanout.iter().map(|s| s.buffer).collect();
        let wanted: HashSet<BufferId> = current.iter().map(|e| e.buffer).collect();
        assert_eq!(shown, wanted, "frame {n}: scanout differs from the frame");
        assert_eq!(held, wanted, "frame {n}: stray unreleased buffers");
        for id in xr_pool.iter().chain(nv_pool.iter()) {
            let expected = if wanted.contains(id) {
                BufferState::Scanning
            } else {
                BufferState::Ready
            };
            assert_eq!(
                engine.buffer_state(*id),
                Some(expected),
                "frame {n}: {id:?}"
            );
        }
        if current.iter().any(|e| format_of[&e.buffer] == NV12) {
            nv12_frames += 1;
        }
        max_layers = max_layers.max(current.len());
    }

    // Each use was released once, except those still on screen.
    for id in xr_pool.iter().chain(nv_pool.iter()) {
        let u = uses.get(id).copied().unwrap_or(0);
        let r = releases.get(id).copied().unwrap_or(0);
        let on_screen = u32::from(held.contains(id));
        assert_eq!(u - on_screen, r, "{id:?}: uses {u}, releases {r}");
    }
    assert!(presented > 100, "sequence too trivial: {presented}");
    assert!(nv12_frames > 10 && max_layers == 3 && refused >= 1);
    println!(
        "frames={FRAMES} presented={presented} refused={refused} nv12_frames={nv12_frames} \
         max_layers={max_layers} commits={}",
        engine.backend().commit_count()
    );
}
