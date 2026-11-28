//! Premultiplied and opaque layers on the modelled STM32MP257F-DK (LTDC)
//! planes, on the fake backend (SoW §10).
//!
//! MODELLED / INFERRED. Nothing here is a hardware result. The plane caps
//! model the `Stm32Ltdc` profile claim pinned by
//! `crates/composition-drm/tests/stm32_ltdc_profile.rs`
//! (`blend_is_coverage_only_on_every_plane`): coverage (straight alpha) only.
//! That claim is observed on plane 42 (CRC) and inferred from source for
//! planes 34 and 49; pixel colours were never seen on screen. KMS itself
//! reports premultiplied only, and `topology_stm32mp257.rs` models that.
//! This file models the profile's replacement instead.
//!
//! Planes 34 (Primary), 42 and 49 (Overlay) at 1920x1080 as in
//! `topology_stm32mp257.rs`; the cursor plane is not modelled, so the
//! "every plane except the cursor" claim is exercised on the three planes
//! only. The tests assert the engine's current behaviour: a premultiplied
//! layer finds no plane (BLEND) wherever it sits; an opaque layer is accepted
//! on a plane that claims only coverage when its buffer format is known
//! opaque (XR24, NV12), and refused (BLEND) when the format may carry alpha
//! (AR24).

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn ltdc_plane(id: u32, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        plane_alpha: true,
        // The Stm32Ltdc profile claim: coverage only.
        blend_modes: BlendMode::Coverage.mask(),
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

fn profile_caps() -> Capabilities {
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
        ltdc_plane(34, PlaneKind::Primary, &PACKED_YUV),
        ltdc_plane(42, PlaneKind::Overlay, &yuv42),
        ltdc_plane(49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn buf(index: u32) -> BufferId {
    BufferId(index + 1)
}

/// An engine with three full-screen buffers: `format` for each of `formats`.
fn engine_with(formats: [PixelFormat; 3]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(profile_caps()));
    for (i, format) in formats.into_iter().enumerate() {
        let id = buf(i as u32);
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
    }
    engine
}

/// Three full-screen layers (zpos 0..2) with the given blend modes.
fn layers(blends: [BlendMode; 3]) -> [Layer; 3] {
    let mut out = [Layer::new(buf(0), FULL, FULL, 0); 3];
    for (i, blend) in blends.into_iter().enumerate() {
        out[i] = Layer::new(buf(i as u32), FULL, FULL, i as i32);
        out[i].blend = blend;
    }
    out
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn no_plane(error: Error) -> (usize, RejectReasons) {
    match error {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

/// (layer, plane id) of every assignment.
fn placement(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Vec<(usize, u32)> {
    engine
        .validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0))
        .collect()
}

// Control: coverage layers fill 34, 42, 49 in z order.
#[test]
fn coverage_layers_fill_all_three_planes() {
    let mut engine = engine_with([AR24; 3]);
    let l = layers([BlendMode::Coverage; 3]);
    assert_eq!(placement(&mut engine, &l), [(0, 34), (1, 42), (2, 49)]);
    engine.present(&frame(&l)).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
}

// A premultiplied layer is refused with BLEND at whichever position (and so
// whichever plane) it takes: every plane claims coverage only.
#[test]
fn premultiplied_layer_is_refused_on_every_plane() {
    for at in 0..3 {
        let mut engine = engine_with([AR24; 3]);
        let mut blends = [BlendMode::Coverage; 3];
        blends[at] = BlendMode::Premultiplied;
        let l = layers(blends);
        let error = engine.present(&frame(&l)).unwrap_err();
        assert_eq!(no_plane(error), (at, RejectReasons::BLEND), "layer {at}");
        assert_eq!(engine.backend().check_count(), 0, "TEST_ONLY not reached");
        assert_eq!(engine.backend().commit_count(), 0);
    }
}

// A premultiplied layer alone (the lowest, would take the primary plane) and
// a premultiplied XR24 layer are refused too: only Opaque is waived for
// opaque formats, Premultiplied never is.
#[test]
fn premultiplied_is_refused_even_for_an_opaque_format() {
    for format in [AR24, XR24] {
        let mut engine = engine_with([format; 3]);
        let l = layers([BlendMode::Premultiplied; 3]);
        let error = engine.validate(&frame(&l[..1])).unwrap_err();
        assert_eq!(no_plane(error), (0, RejectReasons::BLEND), "{format:?}");
    }
}

// An opaque layer of an opaque-by-format buffer needs no blend support, so
// it lands on every plane even though no plane claims Opaque.
#[test]
fn opaque_xrgb_layer_is_accepted_on_every_plane() {
    for at in 0..3 {
        let mut engine = engine_with([AR24, AR24, AR24]);
        // Re-register the buffer at `at` as XR24 by using a spare id.
        let spare = BufferId(10);
        engine
            .register_buffer(
                spare,
                BufferInfo {
                    size: SCREEN,
                    format: XR24,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(spare).unwrap();
        let mut l = layers([BlendMode::Coverage; 3]);
        l[at].buffer = spare;
        l[at].blend = BlendMode::Opaque;
        let planes = placement(&mut engine, &l);
        assert_eq!(planes, [(0, 34), (1, 42), (2, 49)], "opaque at {at}");
        engine.present(&frame(&l)).unwrap();
    }
}

// An opaque layer whose format may carry alpha (AR24) gets no waiver: BLEND.
#[test]
fn opaque_argb_layer_is_refused_by_blend() {
    for at in 0..3 {
        let mut engine = engine_with([AR24; 3]);
        let mut blends = [BlendMode::Coverage; 3];
        blends[at] = BlendMode::Opaque;
        let l = layers(blends);
        let error = engine.validate(&frame(&l)).unwrap_err();
        assert_eq!(no_plane(error), (at, RejectReasons::BLEND), "layer {at}");
    }
}

// NV12 is known opaque, so an Opaque NV12 layer is accepted, and only plane
// 42 lists the format.
#[test]
fn opaque_nv12_layer_lands_on_plane_42() {
    let mut engine = engine_with([PixelFormat::NV12, AR24, AR24]);
    let mut l = layers([BlendMode::Opaque, BlendMode::Coverage, BlendMode::Coverage]);
    l[0].blend = BlendMode::Opaque;
    // Lowest layer is NV12: it goes to 42, the others take 34 and 49.
    let p = placement(&mut engine, &l);
    let plane_of = |layer: usize| p.iter().find(|a| a.0 == layer).unwrap().1;
    assert_eq!(plane_of(0), 42);
    assert_ne!(plane_of(1), 42);
    assert_ne!(plane_of(2), 42);
}
