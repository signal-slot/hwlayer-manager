//! Per-layer plane alpha on the modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODEL, NOT A HARDWARE RESULT. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section): planes 34 (Primary), 42 and 49
//! (Overlay), zpos 0..=2. Nothing here ran on the board and nothing counts
//! toward M1, M2 or M3.
//!
//! Where the expectations come from (read from source / inferred, not
//! observed in these tests):
//! - `docs/stm32mp257-ltdc-blend-source.md` section 2 (read from source): every
//!   LTDC plane has the KMS `alpha` property, 0..=0xffff, and the driver
//!   truncates it to 8 bits for the constant-alpha register.
//! - `crates/composition-drm/tests/stm32_ltdc_profile.rs`
//!   (`plane_alpha_and_zpos_stay_as_kms_reported`, read from source): the
//!   profile leaves `plane_alpha` as KMS reports it, so the model sets it
//!   true on all three planes. That the alpha value *works* on the board is
//!   what session C Q1 (`--plane-alpha 32768`) still has to show.
//!
//! API: `Layer::alpha` (u16, `ALPHA_OPAQUE` = 0xffff) exists. The planner
//! (`composition-core/src/planner.rs`) rejects a layer with alpha other than
//! opaque on a plane whose `plane_alpha` is false (`RejectReasons::ALPHA`).
//! The fake backend does not record the alpha value: `PlaneState` has only
//! plane, buffer and zpos. So the tests show acceptance and refusal, not that
//! the value reached the plane. Not tested: the 8-bit truncation (driver
//! behaviour, outside the fake) and pixel blending.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos, ALPHA_OPAQUE,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const P34: u32 = 34;
const P42: u32 = 42;
const P49: u32 = 49;
const HALF: u16 = 32768;

fn plane(id: u32, kind: PlaneKind, alpha: bool) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: alpha,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in [b"AR24", b"XR24"] {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

/// `alpha` per plane in order 34, 42, 49.
fn caps(alpha: [bool; 3]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in [
        plane(P34, PlaneKind::Primary, alpha[0]),
        plane(P42, PlaneKind::Overlay, alpha[1]),
        plane(P49, PlaneKind::Overlay, alpha[2]),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine(alpha: [bool; 3]) -> Eng {
    Engine::new(FakeBackend::new(caps(alpha)))
}

fn register(engine: &mut Eng, id: u32) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size: SIZE,
                format: PixelFormat::ARGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, z: i32, alpha: u16) -> Layer {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let mut l = Layer::new(buffer, full, full, z);
    l.blend = BlendMode::Premultiplied;
    l.alpha = alpha;
    l
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn placement(engine: &mut Eng, layers: &[Layer]) -> Vec<(usize, u32)> {
    engine
        .validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0))
        .collect()
}

fn refusal(engine: &mut Eng, layers: &[Layer]) -> (usize, RejectReasons) {
    match engine.validate(&frame(layers)).unwrap_err() {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

/// Half alpha is accepted on each plane when all three report plane alpha,
/// as the profile leaves them.
#[test]
fn half_alpha_is_accepted_on_every_plane() {
    let mut e = engine([true; 3]);
    let bufs: Vec<_> = (1..=3).map(|i| register(&mut e, i)).collect();
    let layers: Vec<_> = bufs
        .iter()
        .enumerate()
        .map(|(i, b)| layer(*b, i as i32, HALF))
        .collect();
    let got = placement(&mut e, &layers);
    let mut planes: Vec<u32> = got.iter().map(|a| a.1).collect();
    planes.sort_unstable();
    assert_eq!(planes, [P34, P42, P49]);
}

/// Alpha values below the driver's 8-bit step are values like any other to
/// the planner: accepted, not clamped or refused.
#[test]
fn extreme_alpha_values_are_accepted() {
    for alpha in [0u16, 1, 0x00ff, 0xfffe] {
        let mut e = engine([true; 3]);
        let b = register(&mut e, 1);
        assert_eq!(
            placement(&mut e, &[layer(b, 0, alpha)]),
            [(0, P34)],
            "alpha={alpha}"
        );
    }
}

/// A plane without the property is skipped: with 34 lacking plane alpha, a
/// half-alpha bottom layer moves to an overlay instead of being refused.
#[test]
fn plane_without_alpha_is_skipped_for_a_translucent_layer() {
    let mut e = engine([false, true, true]);
    let b = register(&mut e, 1);
    let got = placement(&mut e, &[layer(b, 0, HALF)]);
    assert_ne!(got[0].1, P34, "{got:?}");
}

/// An opaque layer needs no plane alpha, so it still takes plane 34 on planes
/// that lack the property.
#[test]
fn opaque_layer_needs_no_plane_alpha() {
    let mut e = engine([false; 3]);
    let b = register(&mut e, 1);
    assert_eq!(placement(&mut e, &[layer(b, 0, ALPHA_OPAQUE)]), [(0, P34)]);
}

/// With no plane carrying the property, a half-alpha layer is refused with
/// ALPHA. It is not ignored and not composed.
#[test]
fn half_alpha_is_refused_when_no_plane_has_it() {
    let mut e = engine([false; 3]);
    let b = register(&mut e, 1);
    let (idx, reasons) = refusal(&mut e, &[layer(b, 0, HALF)]);
    assert_eq!(idx, 0);
    assert!(reasons.contains(RejectReasons::ALPHA), "{reasons:?}");
}

/// Only one plane keeps the property: two translucent layers cannot both
/// place; the second is refused for ALPHA (and IN_USE for the one that has it).
#[test]
fn second_translucent_layer_is_refused_with_one_alpha_plane() {
    let mut e = engine([false, false, true]);
    let a = register(&mut e, 1);
    let b = register(&mut e, 2);
    let (idx, reasons) = refusal(&mut e, &[layer(a, 0, HALF), layer(b, 1, HALF)]);
    assert_eq!(idx, 1);
    assert!(reasons.contains(RejectReasons::ALPHA), "{reasons:?}");
    assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
}

/// The fake's scanout state carries plane, buffer and zpos only: the alpha
/// value is not observable. This pins that limit, so a later fake that does
/// record alpha has to update this test on purpose.
#[test]
fn fake_scanout_does_not_expose_the_alpha_value() {
    let mut e = engine([true; 3]);
    let b = register(&mut e, 1);
    let layers = [layer(b, 0, HALF)];
    e.present(&frame(&layers)).unwrap();
    e.backend_mut().vsync();
    let state = e.backend().scanout(OUT).expect("scanout after present");
    assert_eq!(state.len(), 1);
    assert_eq!(state[0].plane, PlaneId(P34));
    assert_eq!(state[0].buffer, b);
}
