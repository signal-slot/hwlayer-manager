//! Session C Q1 on the modelled STM32MP257F-DK (LTDC) topology: the layer
//! set of each twoplane case and the plane assignment the engine expects.
//!
//! MODELLED, NOT A HARDWARE RESULT. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC; no scaling claimed). The layer set repeats
//! what `crates/composition-drm/examples/twoplane.rs` builds at 1920x1080:
//! a full-screen XRGB8888 background (blend Opaque, z 0) and an ARGB8888
//! premultiplied overlay of w/5 x h/2 = 384x540 at (w/2, h/4) = (960, 270)
//! (z 1; with `--swap-z` the z values flip to 1 and 0 from frame
//! `frames / 2`; the planner then swaps the layers over the planes, see
//! the swap test). The tests give the engine side for judging the Q1 pictures
//! later: which plane each layer lands on, the zpos per phase, and the plane
//! alpha the engine requests. Nothing here says what the LTDC shows; the
//! pictures are still 'not run'. Never counts toward M1, M2 or M3.
//!
//! Plane alpha is not part of the plan, so it is read from the frame in the
//! fake backend's check hook, which sees the frame and plan of each commit.
//!
//! The topology helper repeats that of `stm32mp257_scenarios.rs`.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer, Modifier,
    NoTrace, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
    ALPHA_OPAQUE,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const OVERLAY: Size = Size::new(384, 540);
const OVERLAY_AT: Rect = Rect::new(960, 270, 384, 540);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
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

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: FULL_HD,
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
        caps.planes.push(p).unwrap();
    }
    caps
}

/// (plane, zpos, alpha requested for the layer) per assignment, in plan order.
type Seen = Rc<RefCell<Vec<Vec<(u32, i32, u16)>>>>;

struct Rig {
    engine: Engine<FakeBackend, NoTrace>,
    background: BufferId,
    overlay: BufferId,
    seen: Seen,
}

fn rig() -> Rig {
    let mut backend = FakeBackend::new(caps());
    let seen: Seen = Rc::default();
    let log = Rc::clone(&seen);
    backend.set_check_hook(move |frame, plan| {
        log.borrow_mut().push(
            plan.assignments()
                .iter()
                .map(|a| (a.plane.0, a.zpos, frame.layers[a.layer].alpha))
                .collect(),
        );
        true
    });
    let mut engine = Engine::new(backend);
    let mut register = |id: u32, size: Size, format: PixelFormat| {
        let id = BufferId(id);
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size,
                    format,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
        id
    };
    let background = register(1, FULL_HD, PixelFormat::XRGB8888);
    let overlay = register(11, OVERLAY, PixelFormat::ARGB8888);
    Rig {
        engine,
        background,
        overlay,
        seen,
    }
}

/// The two twoplane layers: layer 0 the background, layer 1 the overlay.
fn layers(r: &Rig, z: [i32; 2], overlay_alpha: u16) -> [Layer; 2] {
    let full = Rect::new(0, 0, FULL_HD.width, FULL_HD.height);
    [
        Layer {
            blend: BlendMode::Opaque,
            ..Layer::new(r.background, full, full, z[0])
        },
        Layer {
            alpha: overlay_alpha,
            blend: BlendMode::Premultiplied,
            ..Layer::new(
                r.overlay,
                Rect::new(0, 0, OVERLAY.width, OVERLAY.height),
                OVERLAY_AT,
                z[1],
            )
        },
    ]
}

/// Commit one frame; returns the plan as (layer, plane, zpos).
fn commit(r: &mut Rig, layers: &[Layer]) -> Vec<(usize, u32, i32)> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    let plan = r.engine.validate(&frame).unwrap();
    let key = plan
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0, a.zpos))
        .collect();
    r.engine.commit(&frame, &plan).unwrap();
    r.engine.backend_mut().vsync();
    while r.engine.poll_event().unwrap().is_some() {}
    key
}

fn scanout(r: &Rig) -> Vec<PlaneState> {
    r.engine.backend().scanout(OUT).unwrap().to_vec()
}

/// Q1 default: background on the primary plane 34 at zpos 0, overlay on
/// plane 42 at zpos 1, plane alpha left opaque.
#[test]
fn default_background_on_34_overlay_on_42_opaque_alpha() {
    let mut r = rig();
    let l = layers(&r, [0, 1], ALPHA_OPAQUE);
    assert_eq!(commit(&mut r, &l), [(0, 34, 0), (1, 42, 1)]);
    assert_eq!(
        scanout(&r),
        [
            PlaneState {
                plane: P34,
                buffer: r.background,
                zpos: 0
            },
            PlaneState {
                plane: P42,
                buffer: r.overlay,
                zpos: 1
            },
        ]
    );
    assert_eq!(
        r.seen.borrow().last().unwrap(),
        &[(34, 0, ALPHA_OPAQUE), (42, 1, ALPHA_OPAQUE)]
    );
}

/// Q1a: both phases of `--swap-z`. The planner places by stacking order, not
/// by layer: in the second phase the overlay layer (z 0) is the lowest and
/// takes plane 34 at zpos 0, the background (z 1) takes plane 42 at zpos 1.
/// So the planes do not stay with their layers; the zpos order of the planes
/// is unchanged (34 below 42) and the overlay layer sits below the
/// background layer. twoplane's "overlay is not on a primary plane" check
/// runs on the first plan only, so it does not see this.
#[test]
fn swap_z_reorders_layers_over_the_same_planes() {
    let mut r = rig();
    let normal = layers(&r, [0, 1], ALPHA_OPAQUE);
    let swapped = layers(&r, [1, 0], ALPHA_OPAQUE);
    assert_eq!(commit(&mut r, &normal), [(0, 34, 0), (1, 42, 1)]);
    assert_eq!(commit(&mut r, &swapped), [(1, 34, 0), (0, 42, 1)]);
    assert_eq!(
        scanout(&r),
        [
            PlaneState {
                plane: P34,
                buffer: r.overlay,
                zpos: 0
            },
            PlaneState {
                plane: P42,
                buffer: r.background,
                zpos: 1
            },
        ]
    );
    // And back to normal: nothing sticks.
    assert_eq!(commit(&mut r, &normal), [(0, 34, 0), (1, 42, 1)]);
    // Plane alpha stays opaque in every phase, for both layers; the alpha
    // follows the layer, not the plane.
    let seen = r.seen.borrow();
    assert!(seen.iter().flatten().all(|&(_, _, a)| a == ALPHA_OPAQUE));
    assert_eq!(seen.len(), 3);
}

/// Q1b: `--plane-alpha 32768`. Placement and zpos are those of the default;
/// the engine requests 32768 for the overlay layer on plane 42 and the
/// opaque value for the background on plane 34.
#[test]
fn plane_alpha_half_changes_only_the_overlay_request() {
    let mut r = rig();
    let l = layers(&r, [0, 1], 32768);
    assert_eq!(commit(&mut r, &l), [(0, 34, 0), (1, 42, 1)]);
    assert_eq!(
        r.seen.borrow().last().unwrap(),
        &[(34, 0, ALPHA_OPAQUE), (42, 1, 32768)]
    );
    // The same plane set as the default case.
    let planes: Vec<_> = scanout(&r).iter().map(|s| (s.plane, s.zpos)).collect();
    assert_eq!(planes, [(P34, 0), (P42, 1)]);
}

/// Plane 49 stays free in every Q1 case: two layers use two of three planes.
#[test]
fn plane_49_is_unused_in_every_case() {
    let mut r = rig();
    for (z, alpha) in [
        ([0, 1], ALPHA_OPAQUE),
        ([1, 0], ALPHA_OPAQUE),
        ([0, 1], 32768),
    ] {
        let l = layers(&r, z, alpha);
        commit(&mut r, &l);
        assert!(scanout(&r).iter().all(|s| s.plane != P49));
    }
}
