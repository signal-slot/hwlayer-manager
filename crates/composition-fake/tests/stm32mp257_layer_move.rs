//! A layer moving on, partly off, and fully off screen across frames on the
//! modelled STM32MP257F-DK (LTDC) topology, on the fake backend (SoW §5.4
//! and §10, portability).
//!
//! INFERRED HOST EVIDENCE, NOT A HARDWARE RESULT. The topology is typed in
//! from `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC; NV12 on plane 42 only; no scaling and no
//! transform claimed). Nothing here ran on the board and how the real LTDC
//! driver handles a window leaving the screen is not claimed. These tests
//! record what the shared planner and the engine do today, frame to frame,
//! and never count toward M1, M2 or M3.
//!
//! The setup repeats that of `stm32mp257_clipping.rs`, which this file does
//! not change.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, NoTrace, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps,
    PlaneId, PlaneKind, Rect, RejectReasons, Size, Zpos,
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

fn no_plane(error: Error) -> (usize, RejectReasons) {
    match error {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

/// Presents a frame, latches it and drains the events.
fn step(e: &mut Eng, layers: &[Layer]) -> Vec<DisplayEvent> {
    e.present(&frame(layers)).unwrap();
    e.backend_mut().vsync();
    drain(e)
}

fn plan_of(log: &Log) -> Vec<Seen> {
    log.borrow().last().unwrap().clone()
}

/// The five positions of the moving layer, one per frame.
const MOVER: [Rect; 5] = [
    Rect::new(100, 100, 384, 540),     // 1 fully on
    Rect::new(1700, 800, 384, 540),    // 2 partly off right and bottom
    Rect::new(-100, -40, 384, 540),    // 3 partly off left and top
    Rect::new(-5000, -5000, 384, 540), // 4 fully off
    Rect::new(100, 100, 384, 540),     // 5 back on
];

/// One layer moves through the five frames over the background. Every frame
/// is valid and presents; the layer has a plane in frames 1, 2, 3 and 5
/// only, always plane 42 at zpos 1, and is never rejected.
#[test]
fn moving_layer_plane_per_frame() {
    let (mut e, log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let mut seen = Vec::new();
    for at in MOVER {
        let layers = [layer(bg, FULL_HD, full(FULL_HD), 0), layer(ovl, WIN, at, 1)];
        step(&mut e, &layers);
        seen.push(plan_of(&log));
    }
    for plan in &seen {
        assert_eq!(plan[0], (0, 34, 0, full(FULL_HD), full(FULL_HD)));
    }
    assert_eq!(
        seen[0][1],
        (1, 42, 1, full(WIN), Rect::new(100, 100, 384, 540))
    );
    // 1700+384-1920 = 164 columns and 800+540-1080 = 260 rows are lost.
    assert_eq!(
        seen[1][1],
        (
            1,
            42,
            1,
            Rect::new(0, 0, 220, 280),
            Rect::new(1700, 800, 220, 280)
        )
    );
    // 100 columns and 40 rows are lost; the source starts inside the buffer.
    assert_eq!(
        seen[2][1],
        (
            1,
            42,
            1,
            Rect::new(100, 40, 284, 500),
            Rect::new(0, 0, 284, 500)
        )
    );
    // Fully off: no assignment for the layer, and no rejection.
    assert_eq!(seen[3].len(), 1);
    assert_eq!(seen[4], seen[0]);
}

/// The scanout names the overlay on plane 42 in frames 1, 2, 3 and 5, and
/// only the background in frame 4. The overlay buffer is released with the
/// frame that stops using it, and only then.
#[test]
fn moving_layer_scanout_and_release_per_frame() {
    let (mut e, _log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let bg_only = [PlaneState {
        plane: P34,
        buffer: bg,
        zpos: 0,
    }];
    let with_ovl = [
        bg_only[0],
        PlaneState {
            plane: P42,
            buffer: ovl,
            zpos: 1,
        },
    ];
    let released = DisplayEvent::Released { buffer: ovl };
    for (i, at) in MOVER.iter().enumerate() {
        let layers = [
            layer(bg, FULL_HD, full(FULL_HD), 0),
            layer(ovl, WIN, *at, 1),
        ];
        let events = step(&mut e, &layers);
        let hidden = i == 3;
        let want: &[PlaneState] = if hidden { &bg_only } else { &with_ovl };
        assert_eq!(e.backend().scanout(OUT).unwrap(), want, "frame {}", i + 1);
        assert_eq!(events.contains(&released), hidden, "frame {}", i + 1);
    }
}

/// The plane freed in frame 4 is usable again. While the mover is hidden a
/// visitor layer takes plane 42; when the mover returns in frame 5 both fit
/// (plane 42 and plane 49, by zpos order). With the visitor gone the mover
/// is on plane 42 again.
#[test]
fn plane_freed_while_hidden_is_usable_again() {
    let (mut e, log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let visitor = register(&mut e, 3, WIN, AR24);
    let bgl = layer(bg, FULL_HD, full(FULL_HD), 0);
    let vis = layer(visitor, WIN, Rect::new(600, 100, 384, 540), 2);
    step(&mut e, &[bgl, layer(ovl, WIN, MOVER[3], 1), vis]);
    let p4 = plan_of(&log);
    assert_eq!(p4.len(), 2);
    assert_eq!((p4[1].0, p4[1].1, p4[1].2), (2, 42, 1));
    step(&mut e, &[bgl, layer(ovl, WIN, MOVER[4], 1), vis]);
    let p5 = plan_of(&log);
    assert_eq!(p5.len(), 3);
    assert_eq!((p5[1].0, p5[1].1, p5[1].2), (1, 42, 1));
    assert_eq!((p5[2].0, p5[2].1, p5[2].2), (2, 49, 2));
    step(&mut e, &[bgl, layer(ovl, WIN, MOVER[4], 1)]);
    let p6 = plan_of(&log);
    assert_eq!(p6.len(), 2);
    assert_eq!((p6[1].0, p6[1].1), (1, 42));
}

/// Both overlay planes taken by two other layers and the mover hidden: the
/// frame is valid. Moving the mover fully or partly on screen is refused
/// with NoPlane and IN_USE; moving it off again is valid again.
#[test]
fn hidden_layer_needs_no_plane_but_a_visible_one_is_refused() {
    let (mut e, _log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let a = register(&mut e, 3, WIN, AR24);
    let b = register(&mut e, 4, WIN, AR24);
    let bgl = layer(bg, FULL_HD, full(FULL_HD), 0);
    let la = layer(a, WIN, Rect::new(100, 100, 384, 540), 1);
    let lb = layer(b, WIN, Rect::new(600, 100, 384, 540), 2);
    let build = |at| [bgl, la, lb, layer(ovl, WIN, at, 3)];
    let off = build(MOVER[3]);
    assert_eq!(e.validate(&frame(&off)).unwrap().assignments().len(), 3);
    for at in [MOVER[0], MOVER[1], MOVER[2]] {
        let (index, reasons) = no_plane(e.validate(&frame(&build(at))).unwrap_err());
        assert_eq!(index, 3, "{at:?}");
        assert!(reasons.contains(RejectReasons::IN_USE), "{at:?}");
    }
    step(&mut e, &off);
    assert_eq!(e.backend().scanout(OUT).unwrap().len(), 3);
}

/// A refused move leaves the latched frame in place and the engine usable.
#[test]
fn refused_move_leaves_the_previous_frame_in_place() {
    let (mut e, _log) = engine();
    let (bg, ovl) = scene_buffers(&mut e);
    let a = register(&mut e, 3, WIN, AR24);
    let b = register(&mut e, 4, WIN, AR24);
    let bgl = layer(bg, FULL_HD, full(FULL_HD), 0);
    let la = layer(a, WIN, Rect::new(100, 100, 384, 540), 1);
    let lb = layer(b, WIN, Rect::new(600, 100, 384, 540), 2);
    step(&mut e, &[bgl, la, lb, layer(ovl, WIN, MOVER[3], 3)]);
    let before = e.backend().scanout(OUT).unwrap().to_vec();
    assert!(e
        .present(&frame(&[bgl, la, lb, layer(ovl, WIN, MOVER[2], 3)]))
        .is_err());
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT).unwrap(), before.as_slice());
    step(&mut e, &[bgl, la, lb, layer(ovl, WIN, MOVER[3], 3)]);
    assert_eq!(e.backend().scanout(OUT).unwrap(), before.as_slice());
}
