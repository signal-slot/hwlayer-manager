//! Placement, clipping and off-screen layers on the modelled STM32MP257F-DK
//! (LTDC) topology, on the fake backend (SoW §5.4 and §10, portability).
//!
//! INFERRED, NOT OBSERVED. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC; NV12 on plane 42 only; no scaling and no
//! transform claimed). Nothing here ran on the board. How the real LTDC
//! driver clips or refuses a window that leaves the screen is not tested and
//! not claimed. These tests are host evidence of what the shared planner and
//! the engine do on this model, and never count toward M1, M2 or M3.
//!
//! What "the fake backend receives" is read through its check hook: the hook
//! sees the `Plan` the planner proposes, so the clipped source and
//! destination of every assignment can be compared with the layers.
//!
//! The setup repeats that of `stm32mp257_scenarios.rs`, which this file does
//! not change.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, NoTrace, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps,
    PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const WIN: Size = Size::new(384, 540);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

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

fn caps_for(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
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

/// One assignment as the backend's check hook saw it:
/// (layer index, plane, zpos, source, destination).
type Seen = (usize, u32, i32, Rect, Rect);
type Log = Rc<RefCell<Vec<Vec<Seen>>>>;

type Eng = Engine<FakeBackend, NoTrace>;

/// An engine on the 1920x1080 model and the log of plans its backend checked.
fn engine() -> (Eng, Log) {
    let log: Log = Rc::default();
    let sink = Rc::clone(&log);
    let mut backend = FakeBackend::new(caps_for(FULL_HD));
    backend.set_check_hook(move |_frame, plan| {
        sink.borrow_mut().push(
            plan.assignments()
                .iter()
                .map(|a| (a.layer, a.plane.0, a.zpos, a.source, a.destination))
                .collect(),
        );
        true
    });
    (Engine::new(backend), log)
}

fn register(engine: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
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
}

fn full(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

fn layer(buffer: BufferId, size: Size, dst: Rect, z: i32) -> Layer {
    let mut l = Layer::new(buffer, full(size), dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(e) = engine.poll_event().unwrap() {
        events.push(e);
    }
    events
}

/// The background (buffer 1) and a 384x540 overlay (buffer 2).
fn scene_buffers(e: &mut Eng) -> (BufferId, BufferId) {
    (register(e, 1, FULL_HD, XR24), register(e, 2, WIN, AR24))
}

/// Presents the background plus an overlay at `at`. Returns what the
/// backend's check saw for the overlay, or `None` if it got no plane.
fn overlay_at(at: Rect) -> Option<Seen> {
    let (mut e, log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let layers = [layer(bg, FULL_HD, full(FULL_HD), 0), layer(ovl, WIN, at, 1)];
    e.present(&frame(&layers)).unwrap();
    let log = log.borrow();
    let plan = log.last().unwrap();
    // The background is always placed whole on the primary plane.
    assert_eq!(plan[0], (0, 34, 0, full(FULL_HD), full(FULL_HD)));
    plan.get(1).copied()
}

fn no_plane(error: Error) -> (usize, RejectReasons) {
    match error {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

// ------------------------------------------------------ partly off-screen

/// Past the right edge: destination and source both lose the 164 columns
/// that fall outside; the 1:1 mapping stays exact, so no scaling is needed.
#[test]
fn partly_off_right_is_clipped_with_matching_source() {
    let seen = overlay_at(Rect::new(1700, 300, 384, 540)).unwrap();
    assert_eq!(
        seen,
        (
            1,
            42,
            1,
            Rect::new(0, 0, 220, 540),
            Rect::new(1700, 300, 220, 540)
        )
    );
}

/// Past the left edge (negative x): the source starts 100 columns in.
#[test]
fn negative_x_is_clipped_and_source_starts_inside_the_buffer() {
    let seen = overlay_at(Rect::new(-100, 300, 384, 540)).unwrap();
    assert_eq!(
        seen,
        (
            1,
            42,
            1,
            Rect::new(100, 0, 284, 540),
            Rect::new(0, 300, 284, 540)
        )
    );
}

/// Past the top (negative y) and past the bottom edge.
#[test]
fn negative_y_and_bottom_overflow_are_clipped() {
    let top = overlay_at(Rect::new(500, -40, 384, 540)).unwrap();
    assert_eq!(
        (top.3, top.4),
        (Rect::new(0, 40, 384, 500), Rect::new(500, 0, 384, 500))
    );
    let bottom = overlay_at(Rect::new(500, 900, 384, 540)).unwrap();
    assert_eq!(
        (bottom.3, bottom.4),
        (Rect::new(0, 0, 384, 180), Rect::new(500, 900, 384, 180))
    );
}

/// Both axes at once, at the corner.
#[test]
fn corner_overflow_clips_both_axes() {
    let seen = overlay_at(Rect::new(-50, -60, 384, 540)).unwrap();
    assert_eq!(
        (seen.3, seen.4),
        (Rect::new(50, 60, 334, 480), Rect::new(0, 0, 334, 480))
    );
}

/// A layer larger than the output on every side keeps the visible middle.
#[test]
fn layer_larger_than_the_output_keeps_the_visible_middle() {
    let (mut e, log) = engine();
    let big = Size::new(2000, 1200);
    let b = register(&mut e, 1, big, XR24);
    let layers = [layer(b, big, Rect::new(-40, -60, 2000, 1200), 0)];
    e.present(&frame(&layers)).unwrap();
    assert_eq!(
        log.borrow().last().unwrap()[0],
        (0, 34, 0, Rect::new(40, 60, 1920, 1080), full(FULL_HD))
    );
}

/// The scanout of a clipped frame names planes, buffers and zpos only. The
/// fake does not keep the rectangles, so a clip is visible only through the
/// check hook used above.
#[test]
fn scanout_of_a_clipped_frame_names_planes_and_buffers_only() {
    let (mut e, _log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let layers = [
        layer(bg, FULL_HD, full(FULL_HD), 0),
        layer(ovl, WIN, Rect::new(1700, 300, 384, 540), 1),
    ];
    let s = e.present(&frame(&layers)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s
    }));
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [
            PlaneState {
                plane: P34,
                buffer: bg,
                zpos: 0
            },
            PlaneState {
                plane: P42,
                buffer: ovl,
                zpos: 1
            },
        ]
    );
}

// --------------------------------------------------------- fully off-screen

/// A layer with no visible pixel gets no plane; the backend sees a plan
/// without it.
#[test]
fn fully_off_screen_layers_get_no_plane() {
    for at in [
        Rect::new(1920, 300, 384, 540),  // touches the right edge
        Rect::new(-384, 300, 384, 540),  // touches the left edge
        Rect::new(500, 1080, 384, 540),  // touches the bottom edge
        Rect::new(500, -540, 384, 540),  // touches the top edge
        Rect::new(9000, 9000, 384, 540), // far away
        Rect::new(i32::MIN, i32::MIN, 384, 540),
        Rect::new(i32::MAX, i32::MAX, 384, 540),
    ] {
        assert_eq!(overlay_at(at), None, "{at:?}");
    }
}

/// One visible pixel still gets a plane: the edge excludes only the outside.
#[test]
fn one_visible_pixel_still_gets_a_plane() {
    let seen = overlay_at(Rect::new(1919, 300, 384, 540)).unwrap();
    assert_eq!(
        (seen.3, seen.4),
        (Rect::new(0, 0, 1, 540), Rect::new(1919, 300, 1, 540))
    );
    let seen = overlay_at(Rect::new(-383, 300, 384, 540)).unwrap();
    assert_eq!(
        (seen.3, seen.4),
        (Rect::new(383, 0, 1, 540), Rect::new(0, 300, 1, 540))
    );
}

/// A destination wider than the i32 range does not overflow the clip
/// arithmetic. The source is only 1920 wide, so the clip would need a scale
/// and is refused as unclippable.
#[test]
fn extreme_destination_does_not_overflow() {
    let (mut e, log) = engine();
    let b = register(&mut e, 1, FULL_HD, XR24);
    let layers = [layer(b, FULL_HD, Rect::new(i32::MIN, 0, u32::MAX, 1080), 0)];
    assert!(matches!(
        e.validate(&frame(&layers)),
        Err(Error::Plan(PlanError::CannotClip { layer: 0 }))
    ));
    assert!(log.borrow().is_empty());
}

/// Every layer off-screen: the frame has no assignment. The engine accepts
/// it as an empty plan and the backend shows nothing.
#[test]
fn frame_with_only_off_screen_layers_is_an_empty_plan() {
    let (mut e, log) = engine();
    let (_bg, ovl) = scene_buffers(&mut e);
    let layers = [layer(ovl, WIN, Rect::new(5000, 0, 384, 540), 0)];
    let plan = e.validate(&frame(&layers)).unwrap();
    assert!(plan.assignments().is_empty());
    let s = e.present(&frame(&layers)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s
    }));
    assert_eq!(e.backend().scanout(OUT).unwrap(), []);
    assert!(log.borrow().iter().all(Vec::is_empty));
}

/// Moving an overlay from visible to off-screen: the next frame leaves its
/// plane unused and the overlay buffer is released once that frame latches.
#[test]
fn overlay_moved_off_screen_frees_its_plane_and_buffer() {
    let (mut e, _log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let on = [
        layer(bg, FULL_HD, full(FULL_HD), 0),
        layer(ovl, WIN, Rect::new(100, 100, 384, 540), 1),
    ];
    let off = [
        layer(bg, FULL_HD, full(FULL_HD), 0),
        layer(ovl, WIN, Rect::new(-384, 100, 384, 540), 1),
    ];
    e.present(&frame(&on)).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    let s = e.present(&frame(&off)).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s
    }));
    assert!(events.contains(&DisplayEvent::Released { buffer: ovl }));
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [PlaneState {
            plane: P34,
            buffer: bg,
            zpos: 0
        }]
    );
}

/// An off-screen layer does not take a plane from the visible ones: three
/// visible layers use the three planes and a fourth, hidden one is free. Once
/// the fourth is visible, the frame no longer fits.
#[test]
fn off_screen_layer_does_not_count_against_the_plane_limit() {
    let (mut e, log) = engine();
    let bg = register(&mut e, 1, FULL_HD, XR24);
    let a = register(&mut e, 2, WIN, AR24);
    let b = register(&mut e, 3, WIN, AR24);
    let c = register(&mut e, 4, WIN, AR24);
    let mut layers = vec![
        layer(bg, FULL_HD, full(FULL_HD), 0),
        layer(a, WIN, Rect::new(100, 100, 384, 540), 1),
        layer(b, WIN, Rect::new(600, 100, 384, 540), 2),
        layer(c, WIN, Rect::new(4000, 100, 384, 540), 3),
    ];
    e.present(&frame(&layers)).unwrap();
    let planes: Vec<_> = log
        .borrow()
        .last()
        .unwrap()
        .iter()
        .map(|s| (s.0, s.1))
        .collect();
    assert_eq!(planes, [(0, 34), (1, 42), (2, 49)]);
    layers[3].destination = Rect::new(1200, 100, 384, 540);
    let (index, reasons) = no_plane(e.validate(&frame(&layers)).unwrap_err());
    assert_eq!(index, 3);
    assert!(reasons.contains(RejectReasons::IN_USE));
}

// ------------------------------------------------------------ zero size

/// A destination of zero width or height is refused on or off the screen:
/// the check comes before the clip.
#[test]
fn zero_size_destination_is_invalid_on_and_off_screen() {
    let (mut e, log) = engine();
    let (_bg, ovl) = scene_buffers(&mut e);
    for dst in [
        Rect::new(100, 100, 0, 540),
        Rect::new(100, 100, 384, 0),
        Rect::new(100, 100, 0, 0),
        Rect::new(9000, 9000, 0, 0),
        Rect::new(-5, -5, 0, 10),
    ] {
        let layers = [layer(ovl, WIN, dst, 0)];
        assert!(
            matches!(
                e.validate(&frame(&layers)),
                Err(Error::Plan(PlanError::InvalidDestination { layer: 0 }))
            ),
            "{dst:?}"
        );
    }
    assert!(log.borrow().is_empty());
}

/// An empty or out-of-buffer source is refused, also when the destination is
/// off-screen.
#[test]
fn empty_or_outside_source_is_invalid() {
    let (mut e, log) = engine();
    let (_bg, ovl) = scene_buffers(&mut e);
    for src in [
        Rect::new(0, 0, 0, 540),
        Rect::new(0, 0, 384, 0),
        Rect::new(1, 0, 384, 540),
        Rect::new(-1, 0, 384, 540),
        Rect::new(0, 0, 385, 540),
    ] {
        for dst in [Rect::new(100, 100, 384, 540), Rect::new(5000, 0, 384, 540)] {
            let mut l = layer(ovl, WIN, dst, 0);
            l.source = src;
            let layers = [l];
            assert!(
                matches!(
                    e.validate(&frame(&layers)),
                    Err(Error::Plan(PlanError::InvalidSource { layer: 0 }))
                ),
                "{src:?} {dst:?}"
            );
        }
    }
    assert!(log.borrow().is_empty());
}

// ----------------------------------------------------- unclippable layers

/// The modelled planes claim no scaling. A scaled layer whose cut falls
/// inside a source pixel is refused as CannotClip; one cut on a pixel
/// boundary is clipped and then refused for SCALING.
#[test]
fn scaled_layer_off_the_edge_is_refused_either_way() {
    let (mut e, log) = engine();
    let small = Size::new(100, 100);
    let b = register(&mut e, 1, small, XR24);
    // 100 source columns over 200 destination columns: one destination
    // column is half a source pixel.
    let odd = layer(b, small, Rect::new(-1, 0, 200, 200), 0);
    assert!(matches!(
        e.validate(&frame(&[odd])),
        Err(Error::Plan(PlanError::CannotClip { layer: 0 }))
    ));
    let even = layer(b, small, Rect::new(-2, 0, 200, 200), 0);
    let (index, reasons) = no_plane(e.validate(&frame(&[even])).unwrap_err());
    assert_eq!(index, 0);
    assert!(reasons.contains(RejectReasons::SCALING));
    assert!(log.borrow().is_empty());
}

/// A rotated layer that crosses the edge cannot be clipped; fully inside it
/// is refused for TRANSFORM (no plane claims one); fully outside it is
/// dropped without a plane.
///
/// Possible defect (not confirmed on hardware, not changed here): a layer
/// whose transform no plane supports is accepted when it is fully
/// off-screen, because the planner clips before it looks at the planes. It is
/// harmless while the layer is hidden, but the same layer moved one pixel
/// inside makes the frame invalid, so a client sees "valid" then "invalid"
/// from a move alone.
#[test]
fn rotated_layer_clip_depends_on_where_it_is() {
    let (mut e, _log) = engine();
    let (_bg, ovl) = scene_buffers(&mut e);
    let rotated = |dst| {
        let mut l = layer(ovl, WIN, dst, 0);
        l.transform = Transform::Rotate90;
        l
    };
    assert!(matches!(
        e.validate(&frame(&[rotated(Rect::new(1700, 300, 384, 540))])),
        Err(Error::Plan(PlanError::CannotClip { layer: 0 }))
    ));
    let (_, reasons) = no_plane(
        e.validate(&frame(&[rotated(Rect::new(100, 100, 384, 540))]))
            .unwrap_err(),
    );
    assert!(reasons.contains(RejectReasons::TRANSFORM));
    let plan = e
        .validate(&frame(&[rotated(Rect::new(5000, 0, 384, 540))]))
        .unwrap();
    assert!(plan.assignments().is_empty());
}

/// A flip is clipped exactly by the planner, but the model has no transform
/// on any plane, so a flipped layer on screen is refused for TRANSFORM even
/// when it crosses the edge. Fully off-screen it is accepted (same possible
/// defect as above).
#[test]
fn flipped_layer_is_refused_on_screen_and_accepted_off_screen() {
    let (mut e, _log) = engine();
    let (_bg, ovl) = scene_buffers(&mut e);
    for t in [Transform::FlipH, Transform::FlipV] {
        let mut l = layer(ovl, WIN, Rect::new(1700, 300, 384, 540), 0);
        l.transform = t;
        let (_, reasons) = no_plane(e.validate(&frame(&[l])).unwrap_err());
        assert!(reasons.contains(RejectReasons::TRANSFORM), "{t:?}");
        l.destination = Rect::new(9000, 0, 384, 540);
        assert!(e.validate(&frame(&[l])).unwrap().assignments().is_empty());
    }
}

// ------------------------------------------------------------- consistency

/// For a grid of overlay positions around the output, whatever the backend is
/// shown lies inside the output and inside the source buffer, keeps the 1:1
/// size, and keeps the source-to-destination offset of the unclipped layer.
#[test]
fn every_plan_the_backend_sees_is_inside_output_and_buffer() {
    let xs = [
        -500, -384, -383, -1, 0, 1, 1000, 1536, 1537, 1919, 1920, 2500,
    ];
    let ys = [-600, -540, -539, -1, 0, 1, 500, 540, 541, 1079, 1080, 1500];
    for x in xs {
        for y in ys {
            let dst = Rect::new(x, y, 384, 540);
            let visible = x > -384 && x < 1920 && y > -540 && y < 1080;
            match overlay_at(dst) {
                None => assert!(!visible, "{dst:?} should be visible"),
                Some((_, plane, zpos, src, out)) => {
                    assert!(visible, "{dst:?} should be hidden");
                    assert_eq!((plane, zpos), (42, 1));
                    assert!(out.fits_within(FULL_HD), "{dst:?} -> {out:?}");
                    assert!(src.fits_within(WIN), "{dst:?} -> {src:?}");
                    assert_eq!((src.width, src.height), (out.width, out.height));
                    assert_eq!((out.x - src.x, out.y - src.y), (x, y), "{dst:?}");
                }
            }
        }
    }
}

/// Clipping happens in the planner, not per plane: the clipped rectangles
/// are as expected on plane 42 and on plane 49.
#[test]
fn clip_is_the_same_on_plane_42_and_plane_49() {
    let (mut e, log) = engine();
    let bg = register(&mut e, 1, FULL_HD, XR24);
    let a = register(&mut e, 2, WIN, AR24);
    let b = register(&mut e, 3, WIN, AR24);
    let layers = [
        layer(bg, FULL_HD, full(FULL_HD), 0),
        layer(a, WIN, Rect::new(-100, 0, 384, 540), 1),
        layer(b, WIN, Rect::new(1800, 600, 384, 540), 2),
    ];
    e.present(&frame(&layers)).unwrap();
    let plan = log.borrow().last().unwrap().clone();
    assert_eq!(
        plan[1],
        (
            1,
            42,
            1,
            Rect::new(100, 0, 284, 540),
            Rect::new(0, 0, 284, 540)
        )
    );
    assert_eq!(
        plan[2],
        (
            2,
            49,
            2,
            Rect::new(0, 0, 120, 480),
            Rect::new(1800, 600, 120, 480)
        )
    );
}
