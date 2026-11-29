//! The core planner over the eight AM62P board scenes, in order and in
//! reverse. Host test on a model: nothing here was observed on a board.
//!
//! The topology is a copy of the one in `am62p_dss.rs` (not imported): the
//! twoplane backend's capabilities as read from `backends/twoplane/ce_twoplane.c`
//! (app plane: Primary, zpos 0, Opaque, RGB565/XRGB8888/ARGB8888; safety plane:
//! Overlay, zpos 1, Premultiplied, ARGB8888; one output; both full-output-only).
//!
//! The layer sets are hard-coded from `tests/board/am62p_r5f/src/scenes.c`
//! (`scenes_run`, buffer ids and formats from `setup`): safety buffers 10, 11
//! and 12 are ARGB8888, application buffers 1 and 2 are RGB565; the safety
//! layer is premultiplied with z 10, the application layer opaque with z 0.
//!
//! Scenes 6, 7 and 8 are refused by the *backend* on the board (no safety
//! layer, no layer, a safety buffer that is not the driver's). The planner
//! knows none of those rules, so what is asserted for them is what the planner
//! does, whatever the reason the backend refuses.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Transform, Zpos,
};

const APP: u32 = 0;
const SAFETY: u32 = 1;
const OUT: OutputId = OutputId(0);
/// A test shape, not read from a panel.
const PANEL: Size = Size::new(1280, 800);

// Buffer ids of scenes.c.
const SAFETY_A: u32 = 10;
const SAFETY_B: u32 = 11;
const APP_1: u32 = 1;
const APP_2: u32 = 2;
const FOREIGN: u32 = 12;

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size: PANEL,
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

fn buffers() -> Buffers {
    Buffers(vec![
        buf(SAFETY_A, PixelFormat::ARGB8888),
        buf(SAFETY_B, PixelFormat::ARGB8888),
        buf(FOREIGN, PixelFormat::ARGB8888),
        buf(APP_1, PixelFormat::RGB565),
        buf(APP_2, PixelFormat::RGB565),
    ])
}

fn plane(id: u32, kind: PlaneKind, z: i32, blend: BlendMode, formats: &[PixelFormat]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: false,
        blend_modes: blend.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(z),
        full_output_only: true,
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

fn caps() -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    c.planes
        .push(plane(
            APP,
            PlaneKind::Primary,
            0,
            BlendMode::Opaque,
            &[
                PixelFormat::RGB565,
                PixelFormat::XRGB8888,
                PixelFormat::ARGB8888,
            ],
        ))
        .unwrap();
    c.planes
        .push(plane(
            SAFETY,
            PlaneKind::Overlay,
            1,
            BlendMode::Premultiplied,
            &[PixelFormat::ARGB8888],
        ))
        .unwrap();
    c.replace_pending = true;
    c
}

fn full() -> Rect {
    Rect::new(0, 0, PANEL.width, PANEL.height)
}

/// `full_layer(id, safety)` of scenes.c.
fn layer(id: u32, safety: bool) -> Layer {
    let l = Layer::new(BufferId(id), full(), full(), if safety { 10 } else { 0 });
    if safety {
        Layer {
            blend: BlendMode::Premultiplied,
            ..l
        }
    } else {
        l
    }
}

/// (layer index, plane, zpos) per assignment, sorted by layer index.
type Plan = Result<Vec<(usize, u32, i32)>, PlanError>;

fn run(layers: &[Layer]) -> Plan {
    let c = caps();
    let b = buffers();
    plan(
        &Frame {
            output: OUT,
            layers,
        },
        &c,
        &b,
    )
    .map(|p| {
        let mut v: Vec<_> = p
            .assignments()
            .iter()
            .map(|a| (a.layer, a.plane.0, a.zpos))
            .collect();
        v.sort();
        v
    })
}

/// The scene layer sets of `scenes_run`, in the board order (1 to 8).
fn scenes() -> Vec<(&'static str, Vec<Layer>)> {
    vec![
        ("safety-only", vec![layer(SAFETY_B, true)]),
        (
            "app-under-safety",
            vec![layer(SAFETY_A, true), layer(APP_1, false)],
        ),
        (
            "app-replaced",
            vec![layer(SAFETY_A, true), layer(APP_2, false)],
        ),
        (
            "safety-flipped",
            vec![layer(SAFETY_B, true), layer(APP_2, false)],
        ),
        ("app-off", vec![layer(SAFETY_B, true)]),
        ("refused-no-safety", vec![layer(APP_1, false)]),
        ("refused-blank", vec![]),
        ("refused-foreign-safety", vec![layer(FOREIGN, true)]),
    ]
}

/// What the planner does with scene `n` (0-based): the safety layer takes the
/// safety plane and the application layer the application plane; an
/// application layer alone takes the application plane; the foreign safety
/// buffer is, to the planner, an ordinary premultiplied ARGB8888 layer.
fn expected(n: usize) -> Plan {
    match n {
        0 | 4 | 7 => Ok(vec![(0, SAFETY, 1)]),
        1..=3 => Ok(vec![(0, SAFETY, 1), (1, APP, 0)]),
        5 => Ok(vec![(0, APP, 0)]),
        // Blank frame: the planner returns an empty plan (the backend refuses it).
        6 => Ok(vec![]),
        _ => unreachable!(),
    }
}

#[test]
fn each_scene_matches_its_expectation() {
    for (n, (name, layers)) in scenes().iter().enumerate() {
        assert_eq!(run(layers), expected(n), "scene {} {name}", n + 1);
    }
}

#[test]
fn order_does_not_matter() {
    let s = scenes();
    let forward: Vec<Plan> = s.iter().map(|(_, l)| run(l)).collect();
    let mut reverse: Vec<Plan> = s.iter().rev().map(|(_, l)| run(l)).collect();
    reverse.reverse();
    for (i, (f, r)) in forward.iter().zip(&reverse).enumerate() {
        assert_eq!(f, r, "scene {} {}", i + 1, s[i].0);
    }
    // A second forward pass after the reverse one: still the same.
    let again: Vec<Plan> = s.iter().map(|(_, l)| run(l)).collect();
    assert_eq!(forward, again);
}
