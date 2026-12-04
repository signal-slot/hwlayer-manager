//! zpos order and swap-z on the modelled STM32MP257F-DK (LTDC) planes.
//!
//! MODEL, NOT A HARDWARE RESULT. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section): planes 34 (Primary), 42 and 49
//! (Overlay), each with a mutable zpos range 0..=2, all taking RGB. The
//! expected behaviour is read from source, not observed:
//! `docs/stm32mp257-ltdc-blend-source.md` section 1 (every plane has a
//! mutable zpos of range 0 to `nb_layers - 1`; lower values are underneath)
//! and the `--swap-z` case of session C Q1 (two layers exchange planes and
//! zpos in one atomic commit). Nothing here ran on the board and nothing
//! counts toward M1, M2 or M3.
//!
//! The fake reports the committed state as `scanout()`, bottom to top, with
//! the zpos the planner assigned. It does not model `BOR`, blending or the
//! picture, so which layer is visible is not tested, only the committed
//! plane/zpos order.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

fn plane(id: PlaneId, kind: PlaneKind) -> PlaneCaps {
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
    for f in [XR24, AR24] {
        caps.formats.push(FormatModifier::linear(f)).unwrap();
    }
    caps
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in [
        plane(P34, PlaneKind::Primary),
        plane(P42, PlaneKind::Overlay),
        plane(P49, PlaneKind::Overlay),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps()))
}

fn register(engine: &mut Eng, id: u32, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size: SIZE,
                format,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let mut l = Layer::new(buffer, full, full, z);
    l.blend = BlendMode::Premultiplied;
    l
}

/// Presents `layers`, latches them and returns the committed state.
fn commit(engine: &mut Eng, layers: &[Layer]) -> Vec<PlaneState> {
    engine
        .present(&Frame {
            output: OUT,
            layers,
        })
        .unwrap();
    engine.backend_mut().vsync();
    engine.backend().scanout(OUT).unwrap().to_vec()
}

fn zpos_of(state: &[PlaneState], buffer: BufferId) -> i32 {
    state.iter().find(|s| s.buffer == buffer).unwrap().zpos
}

fn plane_of(state: &[PlaneState], buffer: BufferId) -> PlaneId {
    state.iter().find(|s| s.buffer == buffer).unwrap().plane
}

/// Three layers: the committed state is bottom to top with zpos 0, 1, 2, the
/// bottom layer on the primary plane 34, and all three planes used once.
#[test]
fn three_layers_commit_in_zpos_order() {
    let mut e = engine();
    let a = register(&mut e, 1, XR24);
    let b = register(&mut e, 2, AR24);
    let c = register(&mut e, 3, AR24);
    let state = commit(&mut e, &[layer(a, 0), layer(b, 1), layer(c, 2)]);

    assert_eq!(state.len(), 3, "{state:?}");
    assert_eq!(state.iter().map(|s| s.zpos).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(
        state.iter().map(|s| s.buffer).collect::<Vec<_>>(),
        [a, b, c]
    );
    assert_eq!(plane_of(&state, a), P34);
    let mut planes: Vec<_> = state.iter().map(|s| s.plane.0).collect();
    planes.sort_unstable();
    assert_eq!(planes, [34, 42, 49]);
}

/// Two layers, the session C Q1 default: background below, overlay above.
#[test]
fn two_layers_background_below_overlay() {
    let mut e = engine();
    let bg = register(&mut e, 1, XR24);
    let ovl = register(&mut e, 2, AR24);
    let state = commit(&mut e, &[layer(bg, 0), layer(ovl, 1)]);

    assert_eq!(zpos_of(&state, bg), 0);
    assert_eq!(zpos_of(&state, ovl), 1);
    assert_eq!(plane_of(&state, bg), P34);
    assert_eq!(state[0].buffer, bg);
    assert_eq!(state[1].buffer, ovl);
}

/// The `--swap-z` case: the same two buffers presented with their z values
/// exchanged commit with the zpos exchanged, so the committed order is
/// reversed. Whether the plane assignment also moves is a planner choice and
/// is not asserted; zpos is.
#[test]
fn swap_z_reverses_committed_order() {
    let mut e = engine();
    let bg = register(&mut e, 1, XR24);
    let ovl = register(&mut e, 2, AR24);

    let before = commit(&mut e, &[layer(bg, 0), layer(ovl, 1)]);
    assert_eq!((zpos_of(&before, bg), zpos_of(&before, ovl)), (0, 1));

    let after = commit(&mut e, &[layer(bg, 1), layer(ovl, 0)]);
    assert_eq!(after.len(), 2, "{after:?}");
    assert_eq!((zpos_of(&after, bg), zpos_of(&after, ovl)), (1, 0));
    assert_eq!(after[0].buffer, ovl, "{after:?}");
    assert_eq!(after[1].buffer, bg, "{after:?}");
    // Both planes stay distinct and in the modelled set.
    assert_ne!(plane_of(&after, bg), plane_of(&after, ovl));
    for s in &after {
        assert!([P34, P42, P49].contains(&s.plane), "{after:?}");
    }

    // Swapping back restores the original order.
    let back = commit(&mut e, &[layer(bg, 0), layer(ovl, 1)]);
    assert_eq!((zpos_of(&back, bg), zpos_of(&back, ovl)), (0, 1));
}
