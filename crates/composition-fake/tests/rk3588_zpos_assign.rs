//! zpos values the shared planner and engine commit on the recorded NanoPC-T6
//! (RK3588 VOP2) two-port topology, on the fake backend.
//!
//! FAKE-BACKEND MODEL, not a hardware result. Nothing here ran on a board and
//! no kernel saw these values. The topology is the one `rk3588_two_ports.rs`
//! and `rk3588_scenarios.rs` type in (planes 33 and 39 Primary, six Overlay
//! planes, outputs 0 and 1, zpos 0..=7, per-plane reach); the fixture code is
//! copied, those files are not changed.
//!
//! The tests pin what `PlaneState::zpos` holds in the fake's committed
//! scanout today. Whether VOP2 treats zpos as global or per CRTC, and what it
//! does on equal values, is not said here: that is for
//! `docs/rk3588-vop2-zpos-source.md` and the zpos session.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame,
    Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const VP0: OutputId = OutputId(0);
const VP1: OutputId = OutputId(1);
const FULL_HD: Size = Size::new(1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

/// (plane id, kind, possible_crtcs mask over [vp0, vp1], is Esmart).
const PLANES: [(u32, PlaneKind, u32, bool); 8] = [
    (33, PlaneKind::Primary, 0b01, false),
    (39, PlaneKind::Primary, 0b10, false),
    (45, PlaneKind::Overlay, 0b11, false),
    (51, PlaneKind::Overlay, 0b11, false),
    (57, PlaneKind::Overlay, 0b11, true),
    (63, PlaneKind::Overlay, 0b11, true),
    (69, PlaneKind::Overlay, 0b11, true),
    (75, PlaneKind::Overlay, 0b11, true),
];

fn two_ports() -> Capabilities {
    let mut caps = Capabilities::default();
    for id in [VP0, VP1] {
        caps.outputs
            .push(OutputCaps {
                id,
                size: FULL_HD,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    for (id, kind, outputs, esmart) in PLANES {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs,
            zpos: Zpos::Range { min: 0, max: 7 },
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask()
                | BlendMode::Premultiplied.mask()
                | BlendMode::Coverage.mask(),
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(XR24)).unwrap();
        p.formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        if esmart {
            p.formats.push(FormatModifier::linear(NV12)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    let mut e = Engine::new(FakeBackend::new(two_ports()));
    for i in 1..=8 {
        e.register_buffer(
            BufferId(i),
            BufferInfo {
                size: FULL_HD,
                format: XR24,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        e.finish_write(BufferId(i)).unwrap();
    }
    e
}

fn layer(buffer: u32, z: i32) -> Layer {
    let full = Rect::new(0, 0, FULL_HD.width, FULL_HD.height);
    Layer::new(BufferId(buffer), full, full, z)
}

fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        events.push(ev);
    }
    events
}

/// Commit `layers` on `output`, latch it and return the scanout.
fn committed(e: &mut Eng, output: OutputId, layers: &[Layer]) -> Vec<PlaneState> {
    e.present(&Frame { output, layers }).unwrap();
    e.backend_mut().vsync();
    drain(e);
    e.backend().scanout(output).unwrap().to_vec()
}

fn zs(states: &[PlaneState]) -> Vec<i32> {
    states.iter().map(|s| s.zpos).collect()
}

#[test]
fn n_layers_on_port_0_get_distinct_rising_zpos_in_the_recorded_range() {
    for n in 1..=6u32 {
        let mut e = engine();
        let ls: Vec<Layer> = (0..n).map(|i| layer(i + 1, i as i32)).collect();
        let z = zs(&committed(&mut e, VP0, &ls));
        assert_eq!(z.len(), n as usize);
        // Pinned today: zpos is the layer's rank on the output, from 0.
        assert_eq!(z, (0..n as i32).collect::<Vec<_>>(), "{n} layers");
        assert!(z.windows(2).all(|w| w[0] < w[1]), "{z:?}");
        assert!(z.iter().all(|v| (0..=7).contains(v)), "{z:?}");
    }
}

#[test]
fn layer_z_values_do_not_leak_into_zpos() {
    // Equal and large layer z values: the committed zpos is still the rank.
    let mut e = engine();
    let ls = [layer(1, 0), layer(2, 5), layer(3, 5)];
    assert_eq!(zs(&committed(&mut e, VP0, &ls)), [0, 1, 2]);
}

#[test]
fn both_outputs_are_numbered_per_output_not_globally() {
    let mut e = engine();
    let a = committed(&mut e, VP0, &[layer(1, 0), layer(2, 1), layer(3, 2)]);
    let b = committed(&mut e, VP1, &[layer(4, 0), layer(5, 1)]);
    // Pinned: each output restarts at 0, so zpos 0 and 1 occur on both.
    assert_eq!(zs(&a), [0, 1, 2]);
    assert_eq!(zs(&b), [0, 1]);
    let planes = |s: &[PlaneState]| s.iter().map(|p| p.plane.0).collect::<Vec<_>>();
    assert_eq!(planes(&a), [33, 45, 51]);
    assert_eq!(planes(&b), [39, 45]);
    for s in [&a, &b] {
        let z = zs(s);
        assert!(z.windows(2).all(|w| w[0] < w[1]), "{z:?}");
    }
    // Committing port 1 leaves port 0's values alone.
    assert_eq!(e.backend().scanout(VP0).unwrap(), a.as_slice());
}

#[test]
fn overlay_45_zpos_follows_its_rank_when_it_moves_from_port_0_to_port_1() {
    let mut e = engine();
    let on0 = committed(&mut e, VP0, &[layer(1, 0), layer(2, 1)]);
    assert_eq!((on0[1].plane, on0[1].zpos), (PlaneId(45), 1));
    // Same rank on port 1: plane 45 and zpos 1 are kept.
    let on1 = committed(&mut e, VP1, &[layer(3, 0), layer(2, 1)]);
    assert_eq!(on1[1].plane, PlaneId(45));
    assert_eq!(on1[1].zpos, 1);
    // A different rank on port 1: the zpos changes with it.
    let on1 = committed(&mut e, VP1, &[layer(3, 0), layer(4, 1), layer(2, 2)]);
    let moved = on1.iter().find(|s| s.buffer == BufferId(2)).unwrap();
    assert_eq!(moved.zpos, 2);
    assert_ne!(moved.zpos, on0[1].zpos);
}

