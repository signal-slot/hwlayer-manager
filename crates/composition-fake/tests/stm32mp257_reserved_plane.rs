//! STM32MP257 LTDC with one of its three planes held by another domain.
//!
//! INFERRED, NOT OBSERVED. On the real board all three planes (34, 42, 49)
//! were visible and usable from Linux. This test models the case where RIF
//! (resource isolation) gave one layer to a secure or other domain, so Linux
//! sees only two planes. Whether the STM32MP257 can do that is being read
//! from source by another item; nothing here is a hardware result. The
//! plane formats and zpos range follow `topology_stm32mp257.rs`.
//!
//! The engine has no composition fallback (see `stm32mp257_formats.rs`): a
//! frame either maps completely onto the visible planes or `validate` and
//! `present` refuse it with `NoPlane`. So "falls back" here means: the frame
//! is refused whole, nothing is committed, and the missing plane is never
//! named in a commit. The caller composes on its own and presents fewer
//! layers.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const SRC: Rect = Rect::new(0, 0, 384, 540);
const SIZE: Size = Size::new(384, 540);

const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

const RGB_FORMATS: [&[u8; 4]; 4] = [b"AR24", b"XR24", b"RG16", b"BG24"];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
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

/// The three planes of the observed board, minus `reserved`.
fn caps_without(reserved: PlaneId) -> Capabilities {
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
    for p in [
        plane(P34, PlaneKind::Primary, &PACKED_YUV),
        plane(P42, PlaneKind::Overlay, &yuv42),
        plane(P49, PlaneKind::Overlay, &[]),
    ] {
        if p.id != reserved {
            caps.planes.push(p).unwrap();
        }
    }
    caps
}

fn engine_with(caps: Capabilities, buffers: u32) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for n in 0..buffers {
        let (size, format) = if n == 0 { (SCREEN, XR24) } else { (SIZE, AR24) };
        engine
            .register_buffer(
                BufferId(n + 1),
                BufferInfo {
                    size,
                    format,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(n + 1)).unwrap();
    }
    engine
}

/// `count` layers: a full-screen background, then windows, zpos 0..count.
fn layers(count: u32) -> Vec<Layer> {
    (0..count)
        .map(|n| {
            let (src, dst) = if n == 0 {
                (FULL, FULL)
            } else {
                (SRC, Rect::new(100 * n as i32, 100 * n as i32, 384, 540))
            };
            let mut layer = Layer::new(BufferId(n + 1), src, dst, n as i32);
            layer.blend = BlendMode::Premultiplied;
            layer
        })
        .collect()
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn planes_of(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Vec<u32> {
    engine
        .validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| a.plane.0)
        .collect()
}

fn no_plane(error: Error) -> (usize, RejectReasons) {
    match error {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

#[test]
fn two_layers_use_the_remaining_planes_never_the_reserved_one() {
    for reserved in [P49, P42, P34] {
        let mut engine = engine_with(caps_without(reserved), 2);
        let ls = layers(2);
        let planes = planes_of(&mut engine, &ls);
        assert_eq!(planes.len(), 2);
        assert!(!planes.contains(&reserved.0), "{reserved:?}: {planes:?}");
        engine.present(&frame(&ls)).unwrap();
        assert_eq!(engine.backend().commit_count(), 1);
        for state in engine.backend().scanout(OUT).unwrap_or(&[]) {
            assert_ne!(state.plane, reserved);
        }
    }
}

#[test]
fn reserving_plane_49_keeps_the_two_plane_scene_unchanged() {
    let mut engine = engine_with(caps_without(P49), 2);
    assert_eq!(planes_of(&mut engine, &layers(2)), [34, 42]);
}

#[test]
fn a_third_layer_is_refused_whole_and_nothing_is_committed() {
    for reserved in [P49, P42] {
        let mut engine = engine_with(caps_without(reserved), 3);
        let ls = layers(3);
        let error = engine.present(&frame(&ls)).unwrap_err();
        assert_eq!(no_plane(error), (2, RejectReasons::IN_USE), "{reserved:?}");
        assert_eq!(engine.backend().commit_count(), 0);
        assert_eq!(engine.backend().check_count(), 0);
    }
}

#[test]
fn four_layers_are_refused_at_the_first_layer_without_a_plane() {
    let mut engine = engine_with(caps_without(P49), 4);
    let ls = layers(4);
    let error = engine.present(&frame(&ls)).unwrap_err();
    assert_eq!(no_plane(error), (2, RejectReasons::IN_USE));
    assert_eq!(engine.backend().commit_count(), 0);
}

#[test]
fn caller_side_flattening_of_three_layers_to_two_still_presents() {
    let mut engine = engine_with(caps_without(P49), 3);
    let ls = layers(3);
    assert!(engine.present(&frame(&ls)).is_err());
    let flattened = [ls[0], ls[1]];
    engine.present(&frame(&flattened)).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
    for state in engine.backend().scanout(OUT).unwrap_or(&[]) {
        assert_ne!(state.plane, P49);
    }
}

#[test]
fn nv12_needs_plane_42_so_reserving_it_refuses_the_layer() {
    let mut engine = Engine::new(FakeBackend::new(caps_without(P42)));
    engine
        .register_buffer(
            BufferId(1),
            BufferInfo {
                size: SCREEN,
                format: PixelFormat::NV12,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(BufferId(1)).unwrap();
    let mut layer = Layer::new(BufferId(1), FULL, FULL, 0);
    layer.blend = BlendMode::Premultiplied;
    let error = engine.validate(&frame(&[layer])).unwrap_err();
    assert_eq!(no_plane(error), (0, RejectReasons::FORMAT));
    assert_eq!(engine.backend().commit_count(), 0);
}
