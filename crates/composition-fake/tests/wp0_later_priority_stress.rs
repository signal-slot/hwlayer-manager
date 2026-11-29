//! Seeded churn around a priority layer (SoW §6.7, WP0 scenario "application
//! plus persistent priority layer").
//!
//! The core has no "protected" flag: a priority layer is a layer of the frame
//! that sits on top and whose format only one plane takes. Over 1000 frames the
//! application layers are added, removed, resized, moved and change format.
//! On every frame the test checks, against an independent brute-force search:
//!
//! * the frame is accepted exactly when some assignment of all its layers to
//!   planes exists, and refused as a whole (`NoPlane`, display untouched)
//!   exactly when none does;
//! * an accepted frame has the priority layer on its own plane, with the same
//!   buffer, source, destination and stacking position as every other accepted
//!   frame, never degraded or moved.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    ScaleLimits, Size, Zpos, ALPHA_OPAQUE,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FRAMES: usize = 1000;
const SLOTS: usize = 8;

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const NV12: PixelFormat = PixelFormat::NV12;
const RGB565: PixelFormat = PixelFormat::RGB565;
const XBGR: PixelFormat = PixelFormat::XBGR8888;

const APP_FORMATS: [PixelFormat; 3] = [XRGB, ARGB, NV12];

/// A plane of the model; the oracle reads this table, not the planner.
struct Model {
    id: u32,
    zpos: i32,
    formats: &'static [PixelFormat],
    scaling: bool,
    alpha: bool,
}

/// Fixed stacking, bottom to top. RGB565 is taken by plane 13 only and XBGR
/// by plane 14 only, so those are the planes a priority layer is pinned to.
const PLANES: [Model; 5] = [
    Model {
        id: 10,
        zpos: 0,
        formats: &[XRGB, ARGB, NV12],
        scaling: true,
        alpha: false,
    },
    Model {
        id: 11,
        zpos: 1,
        formats: &[XRGB, ARGB, NV12],
        scaling: false,
        alpha: false,
    },
    Model {
        id: 12,
        zpos: 2,
        formats: &[XRGB, ARGB],
        scaling: true,
        alpha: false,
    },
    Model {
        id: 13,
        zpos: 3,
        formats: &[ARGB, RGB565],
        scaling: false,
        alpha: true,
    },
    Model {
        id: 14,
        zpos: 4,
        formats: &[ARGB, XBGR],
        scaling: false,
        alpha: true,
    },
];

fn capabilities() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for m in &PLANES {
        let mut plane = PlaneCaps {
            id: PlaneId(m.id),
            kind: PlaneKind::Overlay,
            outputs: 1,
            zpos: Zpos::Fixed(m.zpos),
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            plane_alpha: m.alpha,
            scaling: m.scaling.then_some(ScaleLimits {
                max_upscale: 4 << 16,
                max_downscale: 4 << 16,
            }),
            ..PlaneCaps::default()
        };
        for f in m.formats {
            plane.formats.push(FormatModifier::linear(*f)).unwrap();
        }
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// Small deterministic generator (Numerical Recipes LCG).
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 >> 8
    }
    fn below(&mut self, bound: u32) -> u32 {
        self.next() % bound
    }
}

#[derive(Clone, Copy)]
struct App {
    slot: usize,
    format: usize,
    w: u32,
    h: u32,
    x: i32,
    y: i32,
    /// 0: shown 1:1, 1: enlarged 2x, 2: halved.
    scale: u32,
    z: i32,
}

fn app_buffer(slot: usize, format: usize) -> BufferId {
    BufferId(100 + (slot * APP_FORMATS.len() + format) as u32)
}

impl App {
    fn random(rng: &mut Lcg, slot: usize) -> Self {
        let mut app = App {
            slot,
            format: rng.below(3) as usize,
            w: 0,
            h: 0,
            x: 0,
            y: 0,
            scale: 0,
            z: rng.below(100) as i32,
        };
        app.resize(rng);
        app
    }

    /// New size and scale, then a position that keeps it on the output.
    fn resize(&mut self, rng: &mut Lcg) {
        self.w = 32 * (1 + rng.below(10));
        self.h = 32 * (1 + rng.below(10));
        self.scale = rng.below(3);
        self.mv(rng);
    }

    fn mv(&mut self, rng: &mut Lcg) {
        let (dw, dh) = self.dest_size();
        self.x = rng.below(SCREEN.width - dw + 1) as i32;
        self.y = rng.below(SCREEN.height - dh + 1) as i32;
    }

    fn dest_size(&self) -> (u32, u32) {
        match self.scale {
            0 => (self.w, self.h),
            1 => (self.w * 2, self.h * 2),
            _ => (self.w / 2, self.h / 2),
        }
    }

    fn layer(&self) -> Layer {
        let (dw, dh) = self.dest_size();
        Layer::new(
            app_buffer(self.slot, self.format),
            Rect::new(0, 0, self.w, self.h),
            Rect::new(self.x, self.y, dw, dh),
            self.z,
        )
    }
}

/// A priority layer: top of the stack, half transparent, premultiplied.
#[derive(Clone, Copy)]
struct Priority {
    buffer: u32,
    format: PixelFormat,
    z: i32,
    dest: Rect,
}

impl Priority {
    fn layer(&self) -> Layer {
        Layer {
            alpha: 0x8000,
            blend: BlendMode::Premultiplied,
            ..Layer::new(
                BufferId(self.buffer),
                Rect::new(0, 0, 320, 120),
                self.dest,
                self.z,
            )
        }
    }

    /// The plane the priority layer can only be on, from the model table.
    fn pinned_plane(&self) -> &'static Model {
        let mut pinned = PLANES.iter().filter(|m| m.formats.contains(&self.format));
        let first = pinned.next().unwrap();
        assert!(pinned.next().is_none(), "format is meant to pin one plane");
        first
    }
}

/// Everything the oracle needs of one layer.
struct Item {
    z: i32,
    format: PixelFormat,
    scaled: bool,
    alpha: bool,
}

fn item(layer: &Layer, format: PixelFormat) -> Item {
    Item {
        z: layer.z_order,
        format,
        scaled: layer.source.width != layer.destination.width
            || layer.source.height != layer.destination.height,
        alpha: layer.alpha != ALPHA_OPAQUE,
    }
}

/// Does some assignment of the layers (bottom to top, equal z in frame order)
/// to distinct planes of strictly rising stacking position exist?
fn feasible(items: &[Item]) -> bool {
    fn go(order: &[&Item], used: u32, below: Option<i32>) -> bool {
        let Some((first, rest)) = order.split_first() else {
            return true;
        };
        PLANES.iter().enumerate().any(|(p, m)| {
            used & (1 << p) == 0
                && below.is_none_or(|b| m.zpos > b)
                && m.formats.contains(&first.format)
                && (!first.scaled || m.scaling)
                && (!first.alpha || m.alpha)
                && go(rest, used | 1 << p, Some(m.zpos))
        })
    }
    let mut order: Vec<&Item> = items.iter().collect();
    order.sort_by_key(|i| i.z); // stable
    go(&order, 0, None)
}

fn engine(priorities: &[Priority]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(capabilities()));
    let mut register = |id: BufferId, format: PixelFormat| {
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: SCREEN,
                    format,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    };
    for slot in 0..SLOTS {
        for (i, f) in APP_FORMATS.iter().enumerate() {
            register(app_buffer(slot, i), *f);
        }
    }
    for p in priorities {
        register(BufferId(p.buffer), p.format);
    }
    engine
}

#[derive(Default)]
struct Tally {
    accepted: usize,
    refused: usize,
    /// Refused frames whose application layers alone are placeable, that is
    /// frames lost only because of the priority layers.
    refused_for_priority: usize,
}

/// Runs the churn with the given priority layers and returns the tally.
fn run(seed: u32, priorities: &[Priority]) -> Tally {
    let mut rng = Lcg(seed);
    let mut engine = engine(priorities);
    let mut apps: Vec<App> = Vec::new();
    let mut tally = Tally::default();
    // What each accepted frame must show for the priority layers.
    let expected: Vec<(u32, u32, i32)> = priorities
        .iter()
        .map(|p| {
            let plane = p.pinned_plane();
            (p.buffer, plane.id, plane.zpos)
        })
        .collect();

    for frame_no in 0..FRAMES {
        // Churn: one to three edits per frame.
        for _ in 0..1 + rng.below(3) {
            match rng.below(6) {
                0 if apps.len() < SLOTS => {
                    let slot = (0..SLOTS)
                        .find(|s| apps.iter().all(|a| a.slot != *s))
                        .unwrap();
                    apps.push(App::random(&mut rng, slot));
                }
                1 if !apps.is_empty() => {
                    let i = rng.below(apps.len() as u32) as usize;
                    apps.remove(i);
                }
                2 if !apps.is_empty() => {
                    let i = rng.below(apps.len() as u32) as usize;
                    apps[i].resize(&mut rng);
                }
                3 if !apps.is_empty() => {
                    let i = rng.below(apps.len() as u32) as usize;
                    apps[i].mv(&mut rng);
                }
                4 if !apps.is_empty() => {
                    let i = rng.below(apps.len() as u32) as usize;
                    apps[i].format = rng.below(3) as usize;
                }
                _ => {}
            }
        }
        // Keep the mix around the plane count so both outcomes are common.
        while apps.len() > PLANES.len() {
            let i = rng.below(apps.len() as u32) as usize;
            apps.remove(i);
        }

        let mut layers: Vec<Layer> = apps.iter().map(App::layer).collect();
        let mut items: Vec<Item> = apps
            .iter()
            .map(|a| item(&a.layer(), APP_FORMATS[a.format]))
            .collect();
        let app_only = feasible(&items);
        let first_priority = layers.len();
        for p in priorities {
            layers.push(p.layer());
            items.push(item(&p.layer(), p.format));
        }
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let should_place = feasible(&items);

        let scan_before = engine.backend().scanout(OUT).map(<[_]>::to_vec);
        let commits = engine.backend().commit_count();
        let validated = engine.validate(&frame);
        let presented = engine.present(&frame);
        assert_eq!(
            validated.is_ok(),
            presented.is_ok(),
            "frame {frame_no}: validate and present disagree"
        );

        if !should_place {
            // Refused as a whole, and the display keeps what it showed.
            assert!(
                matches!(validated, Err(Error::Plan(PlanError::NoPlane { .. }))),
                "frame {frame_no}: expected NoPlane, got {validated:?}"
            );
            assert_eq!(engine.backend().commit_count(), commits, "frame {frame_no}");
            assert_eq!(engine.backend().pending(OUT), None, "frame {frame_no}");
            assert_eq!(
                engine.backend().scanout(OUT).map(<[_]>::to_vec),
                scan_before,
                "frame {frame_no}: display changed by a refused frame"
            );
            tally.refused += 1;
            tally.refused_for_priority += usize::from(app_only);
            continue;
        }

        let plan = validated.unwrap_or_else(|e| {
            panic!("frame {frame_no}: an assignment exists but the frame was refused: {e:?}")
        });
        presented.unwrap();
        engine.backend_mut().vsync();
        while engine.poll_event().unwrap().is_some() {}
        assert_eq!(engine.backend().commit_count(), commits + 1);

        let scanout = engine.backend().scanout(OUT).unwrap();
        assert_eq!(scanout.len(), layers.len(), "frame {frame_no}: layer lost");
        for (k, p) in priorities.iter().enumerate() {
            let index = first_priority + k;
            let (buffer, plane, zpos) = expected[k];
            let a = plan
                .assignments()
                .iter()
                .find(|a| a.layer == index)
                .unwrap_or_else(|| panic!("frame {frame_no}: priority layer {k} unplaced"));
            assert_eq!(
                a.plane,
                PlaneId(plane),
                "frame {frame_no}: priority {k} moved"
            );
            assert_eq!(a.zpos, zpos, "frame {frame_no}: priority {k} restacked");
            assert_eq!(a.source, p.layer().source, "frame {frame_no}: priority {k}");
            assert_eq!(
                a.destination,
                p.layer().destination,
                "frame {frame_no}: priority {k} destination"
            );
            let shown = scanout
                .iter()
                .find(|s| s.plane == PlaneId(plane))
                .unwrap_or_else(|| panic!("frame {frame_no}: priority plane {plane} empty"));
            assert_eq!(
                shown.buffer,
                BufferId(buffer),
                "frame {frame_no}: priority {k}"
            );
            assert_eq!(shown.zpos, zpos, "frame {frame_no}: priority {k}");
        }
        tally.accepted += 1;
    }
    assert_eq!(tally.accepted + tally.refused, FRAMES);
    tally
}

const PRIORITY_A: Priority = Priority {
    buffer: 1,
    format: RGB565,
    z: 1000,
    dest: Rect::new(900, 20, 320, 120),
};

const PRIORITY_B: Priority = Priority {
    buffer: 2,
    format: XBGR,
    z: 2000,
    dest: Rect::new(20, 560, 320, 120),
};

#[test]
fn one_priority_layer_is_kept_or_the_frame_is_refused() {
    for seed in [1, 2, 0x5eed] {
        let tally = run(seed, &[PRIORITY_A]);
        assert!(
            tally.accepted >= 100,
            "seed {seed}: {} accepted",
            tally.accepted
        );
        assert!(
            tally.refused >= 100,
            "seed {seed}: {} refused",
            tally.refused
        );
        assert!(
            tally.refused_for_priority > 0,
            "seed {seed}: no frame was lost for the priority layer"
        );
    }
}

#[test]
fn two_priority_layers_are_kept_or_the_frame_is_refused() {
    for seed in [3, 4, 0xbeef] {
        let tally = run(seed, &[PRIORITY_A, PRIORITY_B]);
        assert!(
            tally.accepted >= 50,
            "seed {seed}: {} accepted",
            tally.accepted
        );
        assert!(
            tally.refused >= 100,
            "seed {seed}: {} refused",
            tally.refused
        );
        assert!(tally.refused_for_priority > 0, "seed {seed}");
    }
}

#[test]
fn priority_layers_that_need_the_same_plane_are_always_refused() {
    // Both formats are only taken by plane 13: no frame can hold both.
    let clash = Priority {
        format: RGB565,
        ..PRIORITY_B
    };
    let mut engine = engine(&[PRIORITY_A, clash]);
    let layers = [PRIORITY_A.layer(), clash.layer()];
    for _ in 0..10 {
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        assert!(matches!(
            engine.present(&frame),
            Err(Error::Plan(PlanError::NoPlane { .. }))
        ));
        assert_eq!(engine.backend().commit_count(), 0);
        assert_eq!(engine.backend().scanout(OUT), None);
    }
}
