//! `composition_core::advise` over a modelled TWO-output STM32MP257F-DK.
//!
//! INFERRED MODEL for WP5-07, not an observed board result. The recorded
//! topology (`docs/platform-capabilities.md` (STM32MP257 section)) has ONE CRTC with planes
//! 34 (Primary), 42 and 49 (Overlay). Nothing here was seen on a board with a
//! second output. The two-output caps below are a hypothetical split (for
//! example DSI plus LVDS): planes 34 and 42 belong to output 0, plane 49 and
//! an invented plane 50 belong to output 1. The check closure always accepts,
//! so these tests only show what the shared advisor does with the plane
//! `outputs` masks: it keeps each output's layers on that output's planes.

#![forbid(unsafe_code)]

use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Verdict, Zpos,
};

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

fn plane(id: u32, kind: PlaneKind, outputs: u32) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for f in [XR24, AR24] {
        caps.formats.push(FormatModifier::linear(f)).unwrap();
    }
    caps
}

fn output(id: OutputId) -> OutputCaps {
    OutputCaps {
        id,
        size: SCREEN,
        refresh_mhz: 60_000,
    }
}

/// Hypothetical: planes 34, 42 on output 0; 49 and 50 on output 1.
fn two_output_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs.push(output(OUT0)).unwrap();
    caps.outputs.push(output(OUT1)).unwrap();
    for p in [
        plane(34, PlaneKind::Primary, 0b01),
        plane(42, PlaneKind::Overlay, 0b01),
        plane(49, PlaneKind::Primary, 0b10),
        plane(50, PlaneKind::Overlay, 0b10),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

/// The recorded topology: one output, planes 34, 42, 49 all on it.
fn recorded_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs.push(output(OUT0)).unwrap();
    for p in [
        plane(34, PlaneKind::Primary, 0b1),
        plane(42, PlaneKind::Overlay, 0b1),
        plane(49, PlaneKind::Overlay, 0b1),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer.0 {
            1 => (SCREEN, XR24),
            2..=9 => (Size::new(384, 540), AR24),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

fn layer(buffer: u32, dst: Rect, z: i32) -> Layer {
    let src = if buffer == 1 {
        FULL
    } else {
        Rect::new(0, 0, 384, 540)
    };
    let mut l = Layer::new(BufferId(buffer), src, dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn window(buffer: u32, x: i32, z: i32) -> Layer {
    layer(buffer, Rect::new(x, 100, 384, 540), z)
}

fn run(caps: &Capabilities, out: OutputId, layers: &[Layer]) -> Result<Advice, AdviceError> {
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Premultiplied,
        }),
        ..AdviseOptions::default()
    };
    let frame = Frame {
        output: out,
        layers,
    };
    advise(&frame, caps, &Buffers, &options, |_, _| Verdict::Accept)
}

fn planes_used(advice: &Advice, n: usize) -> Vec<u32> {
    let mut v: Vec<u32> = (0..n)
        .filter_map(|i| match advice.layers()[i].placement {
            Placement::Plane(a) => Some(a.plane.0),
            _ => None,
        })
        .collect();
    if let Some(c) = advice.compose() {
        v.push(c.plane.0);
    }
    v.sort_unstable();
    v
}

#[test]
fn each_output_keeps_its_layers_on_its_own_planes() {
    let caps = two_output_caps();
    let layers = [layer(1, FULL, 0), window(2, 960, 1)];
    let a0 = run(&caps, OUT0, &layers).unwrap();
    assert!(a0.is_direct());
    assert_eq!(planes_used(&a0, 2), [34, 42]);
    let a1 = run(&caps, OUT1, &layers).unwrap();
    assert!(a1.is_direct());
    assert_eq!(planes_used(&a1, 2), [49, 50]);
}

#[test]
fn a_third_layer_does_not_borrow_the_other_outputs_plane() {
    // Output 1's planes are free, but output 0 has only two.
    let caps = two_output_caps();
    let layers = [layer(1, FULL, 0), window(2, 100, 1), window(3, 400, 2)];
    let a = run(&caps, OUT0, &layers).unwrap();
    assert!(!a.is_direct());
    let used = planes_used(&a, 3);
    assert!(used.iter().all(|p| *p == 34 || *p == 42), "{used:?}");
    assert!(a.compose().is_some());
}

#[test]
fn composition_target_stays_on_the_output_of_the_frame() {
    let caps = two_output_caps();
    let layers = [layer(1, FULL, 0), window(2, 100, 1), window(3, 400, 2)];
    let a = run(&caps, OUT1, &layers).unwrap();
    let t = a.compose().expect("target").plane.0;
    assert!(t == 49 || t == 50);
}

#[test]
fn one_output_falls_back_to_three_planes_and_composition() {
    // Recorded topology: no second output, so OutputId(1) is unknown.
    let caps = recorded_caps();
    let layers = [layer(1, FULL, 0), window(2, 960, 1)];
    assert_eq!(
        run(&caps, OUT1, &layers).err(),
        Some(AdviceError::UnknownOutput(OUT1))
    );
    let a = run(&caps, OUT0, &layers).unwrap();
    assert!(a.is_direct());
    assert_eq!(planes_used(&a, 2), [34, 42]);

    let four = [
        layer(1, FULL, 0),
        window(2, 100, 1),
        window(3, 300, 2),
        window(4, 500, 3),
    ];
    let a = run(&caps, OUT0, &four).unwrap();
    assert!(!a.is_direct());
    assert_eq!(planes_used(&a, 4), [34, 42, 49]);
}
