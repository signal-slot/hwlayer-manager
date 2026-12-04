//! App stop and restart on the modelled STM32MP257F-DK (LTDC) topology.
//!
//! MODEL, NOT A HARDWARE RESULT. The planes are typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (as in `topology_stm32mp257.rs`):
//! 34 Primary, 42 Overlay (also NV12), 49 Overlay, all LINEAR, zpos 0..=2,
//! one 1920x1080@60 Hz CRTC. Nothing here says anything about the board.
//!
//! An application stopping is modelled as its layer vanishing from the frames
//! and its buffers being unregistered, as in `lifecycle.rs`: there is no
//! client connection, fd or dma-buf lifetime in the fake backend.
//!
//! Left out: lease loss and refused commits (`fake-a6-shape`), and any
//! process-level behaviour the fake backend cannot express.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const WINDOW_SRC: Rect = Rect::new(0, 0, 384, 540);
const WINDOW: Rect = Rect::new(960, 270, 384, 540);
const WINDOW_SIZE: Size = Size::new(384, 540);

const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

/// App A: a full-screen background. App B: a window above it.
const A1: BufferId = BufferId(1);
const A2: BufferId = BufferId(2);
const B1: BufferId = BufferId(11);
const B2: BufferId = BufferId(12);
const B3: BufferId = BufferId(13);

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn ltdc_plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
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

fn observed_caps() -> Capabilities {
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
        ltdc_plane(P34, PlaneKind::Primary, &PACKED_YUV),
        ltdc_plane(P42, PlaneKind::Overlay, &yuv42),
        ltdc_plane(P49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn register(engine: &mut Engine<FakeBackend>, id: BufferId, size: Size, format: PixelFormat) {
    let info = BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    };
    engine.register_buffer(id, info).unwrap();
    engine.finish_write(id).unwrap();
}

fn register_a(engine: &mut Engine<FakeBackend>, id: BufferId) {
    register(engine, id, SCREEN, XR24);
}

fn register_b(engine: &mut Engine<FakeBackend>, id: BufferId) {
    register(engine, id, WINDOW_SIZE, AR24);
}

/// Both apps' first buffers registered.
fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(observed_caps()));
    register_a(&mut engine, A1);
    register_b(&mut engine, B1);
    engine
}

fn premul(mut layer: Layer) -> Layer {
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn app_a(buffer: BufferId) -> Layer {
    premul(Layer::new(buffer, FULL, FULL, 0))
}

fn app_b(buffer: BufferId) -> Layer {
    premul(Layer::new(buffer, WINDOW_SRC, WINDOW, 1))
}

fn present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> SubmissionId {
    engine
        .present(&Frame {
            output: OUT,
            layers,
        })
        .unwrap()
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn released(events: &[DisplayEvent], buffer: BufferId) -> usize {
    events
        .iter()
        .filter(|e| **e == DisplayEvent::Released { buffer })
        .count()
}

/// Present, latch, and return the events; the first is the commit's own
/// `Presented`.
fn latched(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Vec<DisplayEvent> {
    let submission = present(engine, layers);
    engine.backend_mut().vsync();
    let events = drain(engine);
    assert_eq!(
        events[0],
        DisplayEvent::Presented {
            output: OUT,
            submission
        },
        "the commit latches"
    );
    events
}

fn plane(plane: PlaneId, buffer: BufferId, zpos: i32) -> PlaneState {
    PlaneState {
        plane,
        buffer,
        zpos,
    }
}

fn scanout(engine: &Engine<FakeBackend>) -> Vec<PlaneState> {
    engine.backend().scanout(OUT).unwrap().to_vec()
}

// Stopping app B frees plane 42 on the next commit and releases B's buffer
// once; app A keeps plane 34 and its buffer.
#[test]
fn stopping_the_window_app_frees_its_plane_and_releases_its_buffer_once() {
    let mut engine = engine();
    let first = latched(&mut engine, &[app_a(A1), app_b(B1)]);
    assert_eq!(first.len(), 1);
    assert_eq!(
        scanout(&engine),
        [plane(P34, A1, 0), plane(P42, B1, 1)],
        "plane 49 stays off"
    );

    let events = latched(&mut engine, &[app_a(A1)]);
    assert_eq!(released(&events, B1), 1);
    assert_eq!(released(&events, A1), 0);
    assert_eq!(events.len(), 2, "Presented and B's Released only");
    assert_eq!(scanout(&engine), [plane(P34, A1, 0)]);
    assert_eq!(engine.buffer_state(A1), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B1), Some(BufferState::Ready));

    // More frames for A alone never release B again.
    for _ in 0..3 {
        let events = latched(&mut engine, &[app_a(A1)]);
        assert_eq!(released(&events, B1), 0);
    }
    engine.unregister_buffer(B1).unwrap();
    assert_eq!(engine.buffer_state(B1), None);
}

// Stopping app A (the background app) releases its buffer once and leaves
// B's window on screen with its buffer.
#[test]
fn stopping_the_background_app_releases_its_buffer_and_keeps_the_window() {
    let mut engine = engine();
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    let events = latched(&mut engine, &[app_b(B1)]);
    assert_eq!(released(&events, A1), 1);
    assert_eq!(released(&events, B1), 0);
    assert_eq!(events.len(), 2);
    // The plan is rebuilt: the lone window moves to the primary plane at
    // zpos 0 (the planner's choice, as in `swap_z_moves_layers_between_planes`).
    assert_eq!(scanout(&engine), [plane(P34, B1, 0)]);
    assert_eq!(engine.buffer_state(B1), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(A1), Some(BufferState::Ready));
}

// A stopped app's buffers are unregistered; a frame still naming them is
// refused without a commit; the restarted app registers new buffers, gets a
// plane again, and commits latch.
#[test]
fn restarted_app_with_new_buffers_gets_a_plane_and_latches() {
    let mut engine = engine();
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    latched(&mut engine, &[app_a(A1)]);
    engine.unregister_buffer(B1).unwrap();

    let commits = engine.backend().commit_count();
    let stale = [app_a(A1), app_b(B1)];
    assert!(
        engine
            .present(&Frame {
                output: OUT,
                layers: &stale
            })
            .is_err(),
        "a gone client's buffer is refused"
    );
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(scanout(&engine), [plane(P34, A1, 0)], "A is unaffected");

    register_b(&mut engine, B2);
    latched(&mut engine, &[app_a(A1), app_b(B2)]);
    assert_eq!(scanout(&engine), [plane(P34, A1, 0), plane(P42, B2, 1)]);
    assert_eq!(engine.buffer_state(B2), Some(BufferState::Scanning));

    // It keeps latching with a rotation of its new buffers.
    register_b(&mut engine, B3);
    let events = latched(&mut engine, &[app_a(A1), app_b(B3)]);
    assert_eq!(released(&events, B2), 1);
    assert_eq!(scanout(&engine), [plane(P34, A1, 0), plane(P42, B3, 1)]);
}

// The restarted app may reuse its old buffer ids once they are unregistered.
#[test]
fn restarted_app_may_reuse_buffer_ids() {
    let mut engine = engine();
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    latched(&mut engine, &[app_a(A1)]);
    engine.unregister_buffer(B1).unwrap();
    register_b(&mut engine, B1);
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    assert_eq!(scanout(&engine), [plane(P34, A1, 0), plane(P42, B1, 1)]);
}

// A buffer the display still holds cannot be unregistered: stopping is only
// complete after the frame without the app has latched.
#[test]
fn a_stopping_app_buffer_stays_held_until_the_frame_without_it_latches() {
    let mut engine = engine();
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    let without = [app_a(A1)];
    let submission = present(&mut engine, &without);
    assert_eq!(
        engine.unregister_buffer(B1),
        Err(Error::Present(PresentError::BufferInUse(B1))),
        "still scanning"
    );
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert_eq!(
        events[0],
        DisplayEvent::Presented {
            output: OUT,
            submission
        }
    );
    assert_eq!(released(&events, B1), 1);
    engine.unregister_buffer(B1).unwrap();
}

// Stopping both apps leaves no buffer held: each is released once and every
// buffer can be unregistered.
#[test]
fn stopping_both_apps_leaves_no_buffer_held() {
    let mut engine = engine();
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    register_a(&mut engine, A2);
    register_b(&mut engine, B2);
    let events = latched(&mut engine, &[app_a(A2), app_b(B2)]);
    assert_eq!(released(&events, A1), 1);
    assert_eq!(released(&events, B1), 1);

    let events = latched(&mut engine, &[]);
    assert_eq!(released(&events, A2), 1);
    assert_eq!(released(&events, B2), 1);
    assert_eq!(events.len(), 3, "Presented and two Released only");
    assert!(scanout(&engine).is_empty());

    for b in [A1, A2, B1, B2] {
        assert_eq!(engine.buffer_state(b), Some(BufferState::Ready), "{b:?}");
        engine.unregister_buffer(b).unwrap();
        assert_eq!(engine.buffer_state(b), None);
    }
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).is_empty());
}

// Both apps restart after both stopped: planes are assigned afresh.
#[test]
fn both_apps_restart_after_both_stopped() {
    let mut engine = engine();
    latched(&mut engine, &[app_a(A1), app_b(B1)]);
    latched(&mut engine, &[]);
    for b in [A1, B1] {
        engine.unregister_buffer(b).unwrap();
    }
    register_a(&mut engine, A2);
    register_b(&mut engine, B2);
    latched(&mut engine, &[app_a(A2), app_b(B2)]);
    assert_eq!(scanout(&engine), [plane(P34, A2, 0), plane(P42, B2, 1)]);
}
