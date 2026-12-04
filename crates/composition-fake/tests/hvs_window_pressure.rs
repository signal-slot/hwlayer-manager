//! Window pressure on the recorded vc4 HVS topologies: 1..=16 windows on one
//! output, past the number of planes the engine can use.
//!
//! A MODEL, not a hardware result. Topologies are copied from
//! `docs/platform-capabilities.md` (BCM2712 section), `docs/platform-capabilities.md` (BCM2712 section) (RPi5, HVS6,
//! kernel 6.18.50+rpt-rpi-2712) and `docs/platform-capabilities.md` (BCM2711 section) (reTerminal
//! CM4, HVS5, kernel 6.12.47+rpt-rpi-v8), observed 2026-11-28. The cut applied
//! to the kernel planes is a model of `keep_planes` in composition-drm
//! (reachable first, primaries, cursors, then overlays, `MAX_PLANES`).
//!
//! Observed: BCM2712 has 56 planes; CRTC index 2 reaches primary 83, 16 shared
//! overlays 107..=272 and plane 657 (18 planes). BCM2711 has 60 planes; the DSI
//! CRTC (pixelvalve-1) reaches primary 79 and 16 shared overlays 127..=292.
//! Inferred, not observed: the extra per-CRTC planes are cursors; BCM2712
//! CRTC 0's 33 other planes are overlays (ids 283 + 11 n); BCM2711 has one
//! cursor per CRTC with ids 655 + 11 n; the 32 TXP overlays (ids 303 + 11 n)
//! reach only the writeback CRTC.
//!
//! What the engine does past the planes: `validate` and `present` return a plan
//! error and commit nothing, so the caller composes the overflow itself. The
//! tests check that refusal happens in the planner (commit count unchanged),
//! and that composing the overflow into fewer windows makes the frame fit.

use composition_core::limits::{MAX_LAYERS, MAX_PLANES};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Zpos,
};
use composition_fake::FakeBackend;

const FORMATS: [&[u8; 4]; 32] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RX24", b"RA24", b"BX24", b"BA24", b"RG16", b"BG16",
    b"AR15", b"XR15", b"RG24", b"BG24", b"YU16", b"YV16", b"YU24", b"YV24", b"YU12", b"YV12",
    b"NV12", b"NV21", b"NV16", b"NV61", b"XR30", b"AR30", b"AB30", b"XB30", b"RGB8", b"BGR8",
    b"XR12", b"AR12",
];

/// A kernel plane: id, kind, bit mask of the CRTC indices it can reach.
type Kernel = (u32, PlaneKind, u32);

struct Topology {
    name: &'static str,
    size: Size,
    /// The kernel's planes.
    kernel: Vec<Kernel>,
    /// The CRTC index probed as output 0.
    crtc: u32,
    /// Planes of the kernel that reach the CRTC.
    reachable: usize,
    /// Planes that can carry a layer after the cut (primary + overlays).
    usable: usize,
}

fn bcm2712(crtc: u32, reachable: usize, usable: usize, name: &'static str) -> Topology {
    let mut k: Vec<Kernel> = vec![
        (48, PlaneKind::Primary, 1 << 0),
        (67, PlaneKind::Primary, 1 << 1),
        (83, PlaneKind::Primary, 1 << 2),
        (95, PlaneKind::Primary, 1 << 3),
    ];
    k.extend((0..16).map(|n| (107 + 11 * n, PlaneKind::Overlay, 0b1110)));
    k.extend((0..33).map(|n| (283 + 11 * n, PlaneKind::Overlay, 1 << 0)));
    k.extend([
        (646, PlaneKind::Cursor, 1 << 1),
        (657, PlaneKind::Cursor, 1 << 2),
        (668, PlaneKind::Cursor, 1 << 3),
    ]);
    Topology {
        name,
        size: Size::new(1920, 1080),
        kernel: k,
        crtc,
        reachable,
        usable,
    }
}

fn bcm2711() -> Topology {
    // CRTC indices in debugfs order: txp 0, pv0 1, pv1 2 (DSI), pv2 3, pv4 4, pv3 5.
    let mut k: Vec<Kernel> = vec![
        (48, PlaneKind::Primary, 1 << 0),
        (67, PlaneKind::Primary, 1 << 1),
        (79, PlaneKind::Primary, 1 << 2),
        (91, PlaneKind::Primary, 1 << 3),
        (103, PlaneKind::Primary, 1 << 4),
        (115, PlaneKind::Primary, 1 << 5),
    ];
    // 16 shared overlays reach every pixelvalve CRTC, not the writeback one.
    k.extend((0..16).map(|n| (127 + 11 * n, PlaneKind::Overlay, 0b11_1110)));
    k.extend((0..32).map(|n| (303 + 11 * n, PlaneKind::Overlay, 1 << 0)));
    k.extend((0..6).map(|n| (655 + 11 * n, PlaneKind::Cursor, 1 << n)));
    Topology {
        name: "bcm2711 dsi",
        size: Size::new(720, 1280),
        kernel: k,
        crtc: 2,
        reachable: 18,
        usable: 15,
    }
}

fn topologies() -> Vec<Topology> {
    vec![
        // CRTC 2 (HDMI-A-1): primary + 16 overlays + cursor, cut to 16.
        bcm2712(2, 18, 15, "bcm2712 crtc2"),
        // CRTC 0: primary + 33 own overlays (34 planes), no cursor; the cut
        // fills with primary + 15 overlays.
        bcm2712(0, 34, 16, "bcm2712 crtc0"),
        bcm2711(),
    ]
}

/// Model of composition-drm `keep_planes` for one probed output.
fn kept(t: &Topology) -> Vec<Kernel> {
    let reach = |p: &Kernel| p.2 & (1 << t.crtc) != 0;
    let prio = |k: PlaneKind| match k {
        PlaneKind::Primary => 0,
        PlaneKind::Cursor => 1,
        PlaneKind::Overlay => 2,
    };
    let mut planes = t.kernel.clone();
    planes.sort_by_key(|p| (!reach(p), prio(p.1)));
    planes.truncate(MAX_PLANES);
    let order = |k: PlaneKind| match k {
        PlaneKind::Primary => 0,
        PlaneKind::Overlay => 1,
        PlaneKind::Cursor => 2,
    };
    planes.sort_by_key(|p| (!reach(p), order(p.1)));
    planes
}

fn caps(t: &Topology) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: t.size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind, mask) in kept(t) {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: u32::from(mask & (1 << t.crtc) != 0),
            zpos: match kind {
                PlaneKind::Overlay => Zpos::Range { min: 1, max: 17 },
                _ => Zpos::Fixed(0),
            },
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask()
                | BlendMode::Premultiplied.mask()
                | BlendMode::Coverage.mask(),
            ..PlaneCaps::default()
        };
        for code in FORMATS {
            plane
                .formats
                .push(FormatModifier::linear(PixelFormat::fourcc(code)))
                .unwrap();
        }
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn engine(t: &Topology) -> (Engine<FakeBackend>, Vec<Layer>) {
    let mut e = Engine::new(FakeBackend::new(caps(t)));
    let layers = (0..MAX_LAYERS as u32)
        .map(|n| {
            let id = BufferId(1 + n);
            e.register_buffer(
                id,
                BufferInfo {
                    size: Size::new(64, 64),
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
            e.finish_write(id).unwrap();
            Layer::new(
                id,
                Rect::new(0, 0, 64, 64),
                Rect::new(20 * n as i32, 20 * n as i32, 64, 64),
                n as i32,
            )
        })
        .collect();
    (e, layers)
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OutputId(0),
        layers,
    }
}

#[test]
fn model_tables_match_the_recorded_counts() {
    for t in topologies() {
        let want = if t.name.starts_with("bcm2712") {
            56
        } else {
            60
        };
        assert_eq!(t.kernel.len(), want, "{}", t.name);
        let reach = t.kernel.iter().filter(|p| p.2 & (1 << t.crtc) != 0).count();
        assert_eq!(reach, t.reachable, "{}", t.name);
    }
}

// Finding, not a change: the engine holds MAX_PLANES planes, the kernel gives
// these CRTCs more. The cap is visible as a full view that still leaves
// reachable kernel planes out.
#[test]
fn max_planes_cap_is_visible_on_every_topology() {
    for t in topologies() {
        let c = caps(&t);
        assert!(c.planes.len() <= MAX_PLANES, "{}", t.name);
        if t.reachable > MAX_PLANES {
            assert_eq!(c.planes.len(), MAX_PLANES, "{}", t.name);
        }
        let on_output = c.planes.iter().filter(|p| p.outputs != 0).count();
        let cursors = c
            .planes
            .iter()
            .filter(|p| p.outputs != 0 && p.kind == PlaneKind::Cursor)
            .count();
        assert_eq!(on_output - cursors, t.usable, "{}", t.name);
        assert!(
            t.reachable - cursors > t.usable,
            "{}: the cut must hide reachable planes",
            t.name
        );
    }
}

#[test]
fn windows_past_the_planes_fall_back_to_composition_not_a_refused_commit() {
    for t in topologies() {
        let (mut e, layers) = engine(&t);
        let mut commits = 0;
        for n in 1..=MAX_LAYERS {
            let frame = frame(&layers[..n]);
            let before = e.backend().commit_count();
            if n <= t.usable {
                let plan = e.validate(&frame).unwrap();
                let mut ids: Vec<u32> = plan.assignments().iter().map(|a| a.plane.0).collect();
                assert_eq!(ids.len(), n, "{} n={n}", t.name);
                ids.sort_unstable();
                ids.dedup();
                assert_eq!(ids.len(), n, "{} n={n}: a plane was assigned twice", t.name);
                for a in plan.assignments() {
                    let p = t.kernel.iter().find(|k| k.0 == a.plane.0).unwrap();
                    assert_ne!(p.1, PlaneKind::Cursor, "{} n={n}", t.name);
                    assert!(
                        p.2 & (1 << t.crtc) != 0,
                        "{} n={n}: unreachable plane",
                        t.name
                    );
                }
                e.present(&frame).unwrap();
                commits += 1;
                e.backend_mut().vsync();
                while e.poll_event().unwrap().is_some() {}
            } else {
                let r = e.present(&frame);
                assert!(
                    matches!(
                        r,
                        Err(Error::Plan(
                            PlanError::NoPlane { .. } | PlanError::LimitExceeded
                        ))
                    ),
                    "{} n={n}: {r:?}",
                    t.name
                );
                assert_eq!(e.backend().commit_count(), before, "{} n={n}", t.name);
            }
        }
        assert_eq!(e.backend().commit_count(), commits, "{}", t.name);

        // The caller's fallback: the overflow is composed into the last
        // window; the frame then fits the planes and commits.
        if t.usable < MAX_LAYERS {
            let fallback = &layers[..t.usable];
            let plan = e.validate(&frame(fallback)).unwrap();
            assert_eq!(plan.assignments().len(), t.usable, "{}", t.name);
            e.present(&frame(fallback)).unwrap();
        }
    }
}

#[test]
fn one_window_past_the_usable_planes_is_refused_by_the_planner() {
    for t in topologies() {
        let (mut e, layers) = engine(&t);
        if t.usable >= MAX_LAYERS {
            // Every layer slot has a plane: the layer cap is the limit.
            e.validate(&frame(&layers)).unwrap();
            continue;
        }
        e.validate(&frame(&layers[..t.usable])).unwrap();
        assert!(
            e.validate(&frame(&layers[..t.usable + 1])).is_err(),
            "{}",
            t.name
        );
        assert_eq!(e.backend().commit_count(), 0, "{}", t.name);
    }
}
