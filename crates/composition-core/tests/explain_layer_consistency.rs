//! `explain_layer` agrees with the blockers `advise` reports
//! (`advise.rs` module and function documentation).
//!
//! Agreement rule, derived from the source. For each layer `i` of a scene,
//! with `r = explain_layer(layer, info, caps, output)` (per-plane static
//! reasons of the layer alone, after clipping to the output) and
//! `a = advise(..).layers()[i]`:
//!
//! 1. `Placement::Hidden`: `a.blocker` is `None`, and `r` is empty on every
//!    plane (a layer entirely off the output gets no reasons).
//! 2. `Placement::Plane(asg)`: `a.blocker` is `None`, and `r` for the plane
//!    `asg.plane` is empty (that plane is not rejected for the layer).
//! 3. `Blocker::Static`: every plane has non-empty `r`; the planes that
//!    reach the output share exactly `a.reasons` (the intersection of their
//!    `r`), or `a.reasons == RejectReasons::OUTPUT` when none reaches it.
//!    So `a.reasons` is contained in `r` of every plane reaching the output.
//! 4. `Blocker::Combination`: the layer is composed and some plane takes it
//!    alone, i.e. `r` is empty on at least one plane; `a.reasons` is empty.
//! 5. `Blocker::Clip`: the layer is composed; `explain_layer` judges it as
//!    given, so it must succeed. For the scene here (rotation that cannot be
//!    clipped, planes without rotation) every plane has TRANSFORM in `r`.
//! 6. Any other blocker on a composed layer does not occur in these scenes.
//!
//! Hand-typed shapes, not recorded capability tables.

use composition_core::limits::MAX_PLANES;
use composition_core::{
    advise, explain_layer, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const HWL0: PixelFormat = PixelFormat::fourcc(b"HWL0");

fn plane(id: u32, primary: bool, outputs: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: if primary {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        },
        outputs,
        plane_alpha: true,
        blend_modes: 0b111,
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: 3 },
        ..PlaneCaps::default()
    };
    for f in [XR24, PixelFormat::ARGB8888] {
        p.formats.push(FormatModifier::linear(f)).unwrap();
    }
    p
}

fn caps(planes: usize) -> Capabilities {
    caps_on(planes, 1)
}

fn caps_on(planes: usize, outputs: u32) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        c.planes
            .push(plane(10 + i as u32, i == 0, outputs))
            .unwrap();
    }
    c
}

struct Scene {
    name: &'static str,
    caps: Capabilities,
    /// (layer, buffer format); buffer id is the index.
    layers: Vec<(Layer, PixelFormat)>,
    compose: bool,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (_, f) = self.layers.get(buffer.0 as usize)?;
        Some(BufferInfo {
            size: Size::new(2000, 1200),
            format: *f,
            modifier: Modifier::LINEAR,
        })
    }
}

fn layer(i: u32, dst: Rect, z: i32) -> Layer {
    Layer::new(BufferId(i), Rect::new(0, 0, dst.width, dst.height), dst, z)
}

fn full(i: u32, z: i32) -> (Layer, PixelFormat) {
    (layer(i, Rect::new(0, 0, 640, 360), z), XR24)
}

/// Checks the rule on every layer of the scene; returns the blockers seen.
fn check(s: &Scene) -> Vec<Blocker> {
    let layers: Vec<Layer> = s.layers.iter().map(|(l, _)| *l).collect();
    let options = AdviseOptions {
        compose: s.compose.then_some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let advice = advise(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &s.caps,
        s,
        &options,
        |_, _| Verdict::Accept,
    )
    .unwrap_or_else(|e| panic!("{}: advise failed: {e:?}", s.name));
    let mut seen = Vec::new();
    for (i, a) in advice.layers().iter().enumerate() {
        let info = s.buffer_info(layers[i].buffer).unwrap();
        let mut r = [RejectReasons::NONE; MAX_PLANES];
        explain_layer(&layers[i], &info, &s.caps, OUT, &mut r)
            .unwrap_or_else(|e| panic!("{} layer {i}: explain_layer failed: {e:?}", s.name));
        let r = &r[..s.caps.planes.len()];
        let who = format!("{} layer {i} ({:?})", s.name, a.blocker);
        seen.push(a.blocker);
        match a.placement {
            Placement::Hidden => {
                assert_eq!(a.blocker, Blocker::None, "{who}");
                assert!(r.iter().all(|x| x.is_empty()), "{who}: hidden but {r:?}");
                continue;
            }
            Placement::Plane(asg) => {
                assert_eq!(a.blocker, Blocker::None, "{who}");
                let k = s
                    .caps
                    .planes
                    .iter()
                    .position(|p| p.id == asg.plane)
                    .unwrap();
                assert!(
                    r[k].is_empty(),
                    "{who}: placed on rejected plane: {:?}",
                    r[k]
                );
                continue;
            }
            Placement::Compose => {}
        }
        match a.blocker {
            Blocker::Static => {
                assert!(r.iter().all(|x| !x.is_empty()), "{who}: {r:?}");
                let reaching: Vec<RejectReasons> = s
                    .caps
                    .planes
                    .iter()
                    .zip(r)
                    .filter(|(p, _)| p.outputs & 1 != 0)
                    .map(|(_, x)| *x)
                    .collect();
                if reaching.is_empty() {
                    assert_eq!(a.reasons, RejectReasons::OUTPUT, "{who}");
                } else {
                    let common = reaching.iter().fold(u32::MAX, |c, x| c & x.bits());
                    assert_eq!(a.reasons.bits(), common, "{who}: {r:?}");
                    for x in &reaching {
                        assert_eq!(x.bits() & a.reasons.bits(), a.reasons.bits(), "{who}");
                    }
                }
            }
            Blocker::Combination => {
                assert!(r.iter().any(|x| x.is_empty()), "{who}: {r:?}");
                assert!(a.reasons.is_empty(), "{who}");
            }
            Blocker::Clip => {
                assert!(
                    r.iter()
                        .all(|x| x.bits() & RejectReasons::TRANSFORM.bits() != 0),
                    "{who}: {r:?}"
                );
            }
            other => panic!("{who}: unexpected blocker {other:?} for a composed layer"),
        }
    }
    seen
}

#[test]
fn fits_a_plane_and_hidden() {
    let s = Scene {
        name: "fit+hidden",
        caps: caps(2),
        layers: vec![
            full(0, 0),
            // Entirely right of the output.
            (layer(1, Rect::new(5000, 0, 640, 360), 1), XR24),
        ],
        compose: false,
    };
    let seen = check(&s);
    assert_eq!(seen, [Blocker::None, Blocker::None]);
}

#[test]
fn static_blocked_format() {
    let s = Scene {
        name: "static-format",
        caps: caps(2),
        layers: vec![full(0, 0), (layer(1, Rect::new(0, 0, 640, 360), 1), HWL0)],
        compose: true,
    };
    let seen = check(&s);
    assert_eq!(seen[1], Blocker::Static);
}

#[test]
fn static_blocked_on_no_plane_reaching_output() {
    let c = caps_on(1, 0);
    let s = Scene {
        name: "static-output",
        caps: c,
        layers: vec![full(0, 0)],
        // With composition the planner has no plane for the target and
        // gives up (`NoComposePlane`), so there is no per-layer advice.
        compose: false,
    };
    let seen = check(&s);
    assert_eq!(seen[0], Blocker::Static);
}

#[test]
fn combination_blocked_three_layers_two_planes() {
    let s = Scene {
        name: "combination",
        caps: caps(2),
        layers: vec![full(0, 0), full(1, 1), full(2, 2)],
        compose: true,
    };
    let seen = check(&s);
    assert!(seen.contains(&Blocker::Combination), "{seen:?}");
}

#[test]
fn clip_unclippable_rotated_layer() {
    let mut rot = layer(1, Rect::new(-100, 0, 640, 360), 1);
    rot.transform = Transform::Rotate90;
    let s = Scene {
        name: "clip",
        caps: caps(2),
        layers: vec![full(0, 0), (rot, XR24)],
        compose: true,
    };
    let seen = check(&s);
    assert_eq!(seen[1], Blocker::Clip);
}

#[test]
fn mixed_scene_all_kinds() {
    let mut rot = layer(3, Rect::new(1800, 0, 640, 360), 3);
    rot.transform = Transform::Rotate90;
    let s = Scene {
        name: "mixed",
        caps: caps(2),
        layers: vec![
            full(0, 0),
            (layer(1, Rect::new(0, 0, 640, 360), 1), HWL0),
            full(2, 2),
            (rot, XR24),
            (layer(4, Rect::new(-900, 0, 640, 360), 4), XR24),
        ],
        compose: true,
    };
    let seen = check(&s);
    assert!(seen.contains(&Blocker::Static), "{seen:?}");
}
