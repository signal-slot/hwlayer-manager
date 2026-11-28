//! A modelled STM32H7 LTDC (an MCU-class part) planned by `composition-core`.
//!
//! The model is inferred from `docs/stm32-ltdc-h7-mp257-compare.md` (itself a
//! comparison of docs that were read from source); nothing was measured on
//! hardware, no H7 board was used, and RM0433 was not read. This test pins
//! what the planner and `advise` do on that shape. It does not show what a
//! real STM32H7 does.
//!
//! Model, one row per fact of the compare doc:
//!
//! - two layers, fixed order, layer 2 over layer 1 (`Zpos::Fixed(0)` and
//!   `Zpos::Fixed(1)`);
//! - no scaler (`scaling: None`), no transform (`Normal` only), no YUV;
//! - formats ARGB8888, RGB888, RGB565, ARGB1555, ARGB4444 (L8, AL44 and AL88
//!   are CLUT formats the model cannot express);
//! - per-layer constant alpha, blend factors `CA` and `PAxCA` read as straight
//!   and premultiplied alpha.
//!
//! GUESS: the 480x272 output (a typical H7 panel), and that both layers may
//! be windows (`full_output_only: false`).
//!
//! Only the public API of `composition-core` is used.

#![forbid(unsafe_code)]

use composition_core::planner::plan;
use composition_core::{
    advise, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const W: u32 = 480;
const H: u32 = 272;
const RGB888: PixelFormat = PixelFormat::fourcc(b"RG24");
const ARGB1555: PixelFormat = PixelFormat::fourcc(b"AR15");
const ARGB4444: PixelFormat = PixelFormat::fourcc(b"AR12");

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, w: u32, h: u32, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size: Size::new(w, h),
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

fn ltdc_h7() -> Capabilities {
    let blends =
        BlendMode::Opaque.mask() | BlendMode::Coverage.mask() | BlendMode::Premultiplied.mask();
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..2u32 {
        let mut p = PlaneCaps {
            id: PlaneId(i + 1),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            scaling: None,
            plane_alpha: true,
            blend_modes: blends,
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(i as i32),
            ..PlaneCaps::default()
        };
        for f in [
            PixelFormat::ARGB8888,
            RGB888,
            PixelFormat::RGB565,
            ARGB1555,
            ARGB4444,
        ] {
            p.formats.push(FormatModifier::linear(f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

fn layer(id: u32, dest: Rect, z: i32) -> Layer {
    Layer::new(
        BufferId(id),
        Rect::new(0, 0, dest.width, dest.height),
        dest,
        z,
    )
}

fn argb_buffers(layers: &[Layer]) -> Buffers {
    Buffers(
        layers
            .iter()
            .map(|l| {
                buf(
                    l.buffer.0,
                    l.source.width,
                    l.source.height,
                    PixelFormat::ARGB8888,
                )
            })
            .collect(),
    )
}

fn placed(layers: &[Layer], b: &Buffers) -> Result<Vec<(u32, i32)>, PlanError> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    plan(&frame, &ltdc_h7(), b).map(|p| {
        p.assignments()
            .iter()
            .map(|a| (a.plane.0, a.zpos))
            .collect()
    })
}

fn no_plane_with(p: &Result<Vec<(u32, i32)>, PlanError>, index: usize, reason: RejectReasons) {
    match p {
        Err(PlanError::NoPlane { layer, reasons })
            if *layer == index && reasons.contains(reason) => {}
        other => panic!("expected NoPlane on layer {index} with {reason:?}, got {other:?}"),
    }
}

#[test]
fn two_layers_are_placed_in_fixed_order() {
    let layers = [
        layer(1, Rect::new(0, 0, W, H), 0),
        layer(2, Rect::new(20, 20, 160, 90), 1),
    ];
    let b = argb_buffers(&layers);
    assert_eq!(placed(&layers, &b), Ok(vec![(1, 0), (2, 1)]));
}

#[test]
fn every_modelled_format_is_accepted_on_both_layers() {
    for f in [
        PixelFormat::ARGB8888,
        RGB888,
        PixelFormat::RGB565,
        ARGB1555,
        ARGB4444,
    ] {
        let layers = [
            layer(1, Rect::new(0, 0, W, H), 0),
            layer(2, Rect::new(0, 0, 100, 50), 1),
        ];
        let b = Buffers(vec![buf(1, W, H, f), buf(2, 100, 50, f)]);
        assert_eq!(placed(&layers, &b), Ok(vec![(1, 0), (2, 1)]), "{f:?}");
    }
}

#[test]
fn a_yuv_layer_is_refused_for_format() {
    let layers = [layer(1, Rect::new(0, 0, 160, 90), 0)];
    let b = Buffers(vec![buf(1, 160, 90, PixelFormat::NV12)]);
    no_plane_with(&placed(&layers, &b), 0, RejectReasons::FORMAT);
}

#[test]
fn a_third_layer_has_no_plane() {
    let layers = [
        layer(1, Rect::new(0, 0, W, H), 0),
        layer(2, Rect::new(10, 10, 100, 50), 1),
        layer(3, Rect::new(200, 100, 100, 50), 2),
    ];
    let b = argb_buffers(&layers);
    no_plane_with(&placed(&layers, &b), 2, RejectReasons::IN_USE);
}

#[test]
fn a_third_layer_is_composed_when_a_target_is_given() {
    let layers = [
        layer(1, Rect::new(0, 0, W, H), 0),
        layer(2, Rect::new(10, 10, 100, 50), 1),
        layer(3, Rect::new(200, 100, 100, 50), 2),
    ];
    let b = argb_buffers(&layers);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let caps = ltdc_h7();

    // Without a target nothing is composed: every layer is reported as
    // left to the caller, with no composition plane, and it is not direct.
    let none = advise(
        &frame,
        &caps,
        &b,
        &AdviseOptions {
            compose: None,
            ..AdviseOptions::default()
        },
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(!none.is_direct());
    assert!(none.compose().is_none());
    assert!(none
        .layers()
        .iter()
        .all(|l| l.placement == Placement::Compose));

    // With a target a run of layers is composed into one plane; every layer
    // is either on a plane or in that run, and only two planes exist.
    let target = ComposeTarget {
        format: PixelFormat::ARGB8888,
        modifier: Modifier::LINEAR,
        blend: BlendMode::Opaque,
    };
    let a = advise(
        &frame,
        &caps,
        &b,
        &AdviseOptions {
            compose: Some(target),
            ..AdviseOptions::default()
        },
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(!a.is_direct());
    let (lo, hi) = a.compose_run().expect("a composed run");
    assert!(hi > lo, "a run composes at least two layers");
    assert!(a.compose().is_some());
    let on_planes = a
        .layers()
        .iter()
        .filter(|l| matches!(l.placement, Placement::Plane(_)))
        .count();
    let composed = a
        .layers()
        .iter()
        .filter(|l| l.placement == Placement::Compose)
        .count();
    assert_eq!(on_planes + composed, 3);
    assert!(composed >= 2);
    assert!(on_planes <= 1, "the compose plane takes one of two planes");
}

#[test]
fn a_scaling_request_is_refused_for_scaling() {
    // A 100x50 source shown at 200x100: 2x upscale.
    let layers = [
        layer(1, Rect::new(0, 0, W, H), 0),
        Layer::new(
            BufferId(2),
            Rect::new(0, 0, 100, 50),
            Rect::new(10, 10, 200, 100),
            1,
        ),
    ];
    let b = Buffers(vec![
        buf(1, W, H, PixelFormat::ARGB8888),
        buf(2, 100, 50, PixelFormat::ARGB8888),
    ]);
    no_plane_with(&placed(&layers, &b), 1, RejectReasons::SCALING);

    // Downscale is refused the same way.
    let layers = [Layer::new(
        BufferId(1),
        Rect::new(0, 0, W, H),
        Rect::new(0, 0, W / 2, H / 2),
        0,
    )];
    let b = Buffers(vec![buf(1, W, H, PixelFormat::ARGB8888)]);
    no_plane_with(&placed(&layers, &b), 0, RejectReasons::SCALING);
}

#[test]
fn a_scaled_layer_is_blocked_statically_by_advise() {
    let layers = [Layer::new(
        BufferId(1),
        Rect::new(0, 0, 100, 50),
        Rect::new(0, 0, 200, 100),
        0,
    )];
    let b = Buffers(vec![buf(1, 100, 50, PixelFormat::ARGB8888)]);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let a = advise(
        &frame,
        &ltdc_h7(),
        &b,
        &AdviseOptions {
            compose: None,
            ..AdviseOptions::default()
        },
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(!a.is_direct());
    let l = a.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Static);
    assert!(l.reasons.contains(RejectReasons::SCALING));
}

#[test]
fn rotation_and_mirroring_are_refused() {
    for t in [
        Transform::Rotate90,
        Transform::Rotate180,
        Transform::Rotate270,
        Transform::FlipH,
        Transform::FlipV,
    ] {
        let layers = [Layer {
            transform: t,
            ..layer(1, Rect::new(0, 0, 100, 100), 0)
        }];
        let b = argb_buffers(&layers);
        no_plane_with(&placed(&layers, &b), 0, RejectReasons::TRANSFORM);
    }
}

#[test]
fn constant_alpha_and_straight_blend_are_accepted() {
    let layers = [
        layer(1, Rect::new(0, 0, W, H), 0),
        Layer {
            alpha: 0x8000,
            blend: BlendMode::Coverage,
            ..layer(2, Rect::new(10, 10, 100, 50), 1)
        },
    ];
    let b = argb_buffers(&layers);
    assert_eq!(placed(&layers, &b), Ok(vec![(1, 0), (2, 1)]));
}

#[test]
fn the_plane_order_follows_the_frame_z_order() {
    // The frame lists the small layer first but with the lower z: the
    // planes' positions are fixed, so the lower layer takes plane 1.
    let layers = [
        layer(2, Rect::new(10, 10, 100, 50), 0),
        layer(1, Rect::new(0, 0, W, H), 1),
    ];
    let b = argb_buffers(&layers);
    let p = placed(&layers, &b).unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].1, 0);
    assert_eq!(p[1].1, 1);
}
