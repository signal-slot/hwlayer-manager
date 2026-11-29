//! SoW WP0 "Later" scenarios, engine side, on the fake backend.
//!
//! Three scenarios the board harness runs for real are modelled here so the
//! engine's decisions are pinned on the host: video plus UI on a YUV plane,
//! a priority layer held across changing application layers, and a producer
//! that stops (crashes) with a buffer on screen and another pending.
//!
//! Host-only results on a MODEL. The fake backend has no scanout, timing or
//! driver. Nothing here is a hardware claim, a safety claim or a milestone
//! result. Gaps found:
//!
//! * the core never falls back to composition: a layer no plane can take
//!   makes the whole frame fail with `PlanError::NoPlane` and the reasons;
//! * the core has no "priority" flag: a priority layer is an ordinary layer
//!   whose plane is pinned by what only that plane supports.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, ReadyToken, Rect, RejectReasons, Size,
    SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const RGB565: PixelFormat = PixelFormat::RGB565;
const NV12: PixelFormat = PixelFormat::NV12;

fn plane(id: u32, kind: PlaneKind, zpos: i32, formats: &[PixelFormat]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    for format in formats {
        caps.formats.push(FormatModifier::linear(*format)).unwrap();
    }
    caps
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for plane in planes {
        caps.planes.push(*plane).unwrap();
    }
    caps
}

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: SCREEN,
        format,
        modifier: Modifier::LINEAR,
    }
}

fn register(engine: &mut Engine<FakeBackend>, id: u32, format: PixelFormat) {
    engine.register_buffer(BufferId(id), info(format)).unwrap();
    engine.finish_write(BufferId(id)).unwrap();
}

/// An engine with ready buffers 1.. in the given formats.
fn engine(caps: Capabilities, formats: &[PixelFormat]) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for (i, format) in formats.iter().enumerate() {
        register(&mut engine, i as u32 + 1, *format);
    }
    engine
}

fn layer(buffer: u32, z_order: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z_order)
}

fn present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<SubmissionId, Error> {
    engine.present(&Frame {
        output: OUT,
        layers,
    })
}

/// The (layer, plane, zpos) placement the planner picks, without committing.
fn placement(
    engine: &mut Engine<FakeBackend>,
    layers: &[Layer],
) -> Result<Vec<(usize, u32, i32)>, Error> {
    engine
        .validate(&Frame {
            output: OUT,
            layers,
        })
        .map(|plan| {
            plan.assignments()
                .iter()
                .map(|a| (a.layer, a.plane.0, a.zpos))
                .collect()
        })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn no_plane(layer: usize, reasons: RejectReasons) -> Error {
    Error::Plan(PlanError::NoPlane { layer, reasons })
}

fn state(plane: u32, buffer: u32, zpos: i32) -> PlaneState {
    PlaneState {
        plane: PlaneId(plane),
        buffer: BufferId(buffer),
        zpos,
    }
}

// ---- (1) Video + UI ----

/// A YUV-capable overlay (NV12, XRGB) at the bottom and an ARGB UI plane
/// above it, as on the BCM2712 model.
fn video_ui_caps() -> Capabilities {
    caps(&[
        plane(10, PlaneKind::Overlay, 0, &[NV12, XRGB]),
        plane(11, PlaneKind::Overlay, 1, &[ARGB]),
    ])
}

#[test]
fn video_goes_to_the_yuv_plane_and_the_ui_above_it() {
    // Buffer 1 is the NV12 video, buffer 2 the ARGB UI.
    let mut e = engine(video_ui_caps(), &[NV12, ARGB]);
    let frame = [layer(1, 0), layer(2, 1)];
    assert_eq!(placement(&mut e, &frame), Ok(vec![(0, 10, 0), (1, 11, 1)]));

    let submission = present(&mut e, &frame).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(submission)]);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [state(10, 1, 0), state(11, 2, 1)]
    );
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Scanning));
}

#[test]
fn video_without_a_yuv_plane_is_refused_with_the_format_reason() {
    // The YUV plane is missing: only RGB planes. The core has no GPU
    // composition path, so the frame is refused whole, not degraded.
    let mut e = engine(
        caps(&[
            plane(10, PlaneKind::Overlay, 0, &[XRGB]),
            plane(11, PlaneKind::Overlay, 1, &[ARGB]),
        ]),
        &[NV12, ARGB],
    );
    let frame = [layer(1, 0), layer(2, 1)];
    assert_eq!(
        present(&mut e, &frame),
        Err(no_plane(0, RejectReasons::FORMAT))
    );
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(drain(&mut e), []);
    // The UI alone still goes up: the refusal is about the video layer.
    assert!(present(&mut e, &[layer(2, 1)]).is_ok());
}

#[test]
fn video_with_the_yuv_plane_taken_is_refused() {
    // Two NV12 layers, one YUV plane: the second finds none. The reasons
    // are whatever the planner reports; the refusal and the untouched
    // display are what is pinned.
    let mut e = engine(video_ui_caps(), &[NV12, NV12, ARGB]);
    let frame = [layer(1, 0), layer(2, 1), layer(3, 2)];
    let result = present(&mut e, &frame);
    assert!(
        matches!(result, Err(Error::Plan(PlanError::NoPlane { .. }))),
        "{result:?}"
    );
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().scanout(OUT), None);
}

#[test]
fn video_fallback_is_the_same_on_every_run() {
    let run = || {
        let mut e = engine(
            caps(&[
                plane(10, PlaneKind::Overlay, 0, &[XRGB]),
                plane(11, PlaneKind::Overlay, 1, &[ARGB]),
            ]),
            &[NV12, ARGB],
        );
        let frame = [layer(1, 0), layer(2, 1)];
        (
            present(&mut e, &frame),
            placement(&mut e, &frame),
            e.backend().commit_count(),
        )
    };
    let first = run();
    for _ in 0..5 {
        assert_eq!(run(), first);
    }
    assert_eq!(first.0, Err(no_plane(0, RejectReasons::FORMAT)));
}

#[test]
fn a_refused_video_frame_keeps_the_previous_frame_on_screen() {
    // UI alone is up; a frame that adds NV12 video the planes cannot take
    // must not disturb it.
    let mut e = engine(
        caps(&[plane(11, PlaneKind::Primary, 0, &[ARGB])]),
        &[ARGB, NV12],
    );
    let ui = present(&mut e, &[layer(1, 0)]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(ui)]);
    let commits = e.backend().commit_count();

    assert!(present(&mut e, &[layer(2, 0), layer(1, 1)]).is_err());
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT).unwrap(), [state(11, 1, 0)]);
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
    assert_eq!(drain(&mut e), []);
}

// ---- (2) Priority layer ----
//
// Plane 12 is the only plane that takes RGB565, and buffer 1 is the priority
// layer (RGB565). That pins it to plane 12 whatever the application does.

fn priority_caps() -> Capabilities {
    caps(&[
        plane(10, PlaneKind::Primary, 0, &[XRGB]),
        plane(11, PlaneKind::Overlay, 1, &[ARGB]),
        plane(12, PlaneKind::Overlay, 2, &[RGB565]),
    ])
}

/// Buffers: 1 priority RGB565, 2 and 3 XRGB, 4 and 5 ARGB.
fn priority_engine() -> Engine<FakeBackend> {
    engine(priority_caps(), &[RGB565, XRGB, XRGB, ARGB, ARGB])
}

fn priority(buffer: u32) -> Layer {
    Layer {
        blend: BlendMode::Premultiplied,
        ..layer(buffer, 100)
    }
}

fn show(e: &mut Engine<FakeBackend>, layers: &[Layer]) {
    present(e, layers).unwrap();
    e.backend_mut().vsync();
    drain(e);
}

fn priority_on_plane_12(e: &Engine<FakeBackend>) -> bool {
    e.backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .any(|p| p.plane == PlaneId(12) && p.buffer == BufferId(1) && p.zpos == 2)
}

#[test]
fn priority_layer_keeps_its_plane_while_the_application_changes() {
    let mut e = priority_engine();
    let frames: [Vec<Layer>; 5] = [
        vec![layer(2, 0), priority(1)],
        // Add an ARGB layer.
        vec![layer(2, 0), layer(4, 1), priority(1)],
        // Move: the application layers change buffer and z-order.
        vec![layer(3, 0), layer(4, 5), priority(1)],
        // Recolour: another ARGB buffer on the same layer.
        vec![layer(3, 0), layer(5, 5), priority(1)],
        // Remove everything but the priority layer.
        vec![priority(1)],
    ];
    for frame in &frames {
        let plan = placement(&mut e, frame).unwrap();
        let top = plan.iter().find(|a| a.0 == frame.len() - 1).unwrap();
        assert_eq!((top.1, top.2), (12, 2), "{frame:?}");
        show(&mut e, frame);
        assert!(priority_on_plane_12(&e));
        // Never released while it is on screen.
        assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
    }
}

#[test]
fn priority_layer_geometry_is_kept_across_frames() {
    let mut e = priority_engine();
    let mut prio = priority(1);
    // A strip cropped from the bottom of the buffer, shown unscaled.
    prio.source = Rect::new(0, 600, 1280, 120);
    prio.destination = Rect::new(0, 600, 1280, 120);
    let frames = [
        vec![layer(2, 0), prio],
        vec![layer(2, 0), layer(4, 1), prio],
        vec![prio],
    ];
    for frame in &frames {
        show(&mut e, frame);
        assert!(priority_on_plane_12(&e));
    }
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
}

#[test]
fn a_frame_that_cannot_keep_the_priority_layer_is_refused_not_degraded() {
    let mut e = priority_engine();
    show(&mut e, &[layer(2, 0), layer(4, 1), priority(1)]);
    let before = e.backend().scanout(OUT).unwrap().to_vec();
    let commits = e.backend().commit_count();

    // (a) Too many application layers for the planes left.
    let crowded = [layer(2, 0), layer(3, 1), layer(4, 2), priority(1)];
    let result = present(&mut e, &crowded);
    assert!(
        matches!(result, Err(Error::Plan(PlanError::NoPlane { .. }))),
        "{result:?}"
    );
    // (b) The priority layer swapped for a buffer no plane can show.
    register(&mut e, 6, PixelFormat::fourcc(b"HWL0"));
    assert!(present(&mut e, &[layer(2, 0), priority(6)]).is_err());

    // The last good frame is untouched and nothing of it was released.
    assert_eq!(e.backend().scanout(OUT).unwrap(), &before[..]);
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(drain(&mut e), []);
    for buffer in [1, 2, 4] {
        assert_eq!(
            e.buffer_state(BufferId(buffer)),
            Some(BufferState::Scanning)
        );
    }
    // The refusal repeats, and a good frame still goes up afterwards.
    assert_eq!(present(&mut e, &crowded), result);
    show(&mut e, &[layer(3, 0), priority(1)]);
    assert!(priority_on_plane_12(&e));
}

#[test]
fn losing_the_priority_plane_refuses_the_frame() {
    // The priority plane disappears from the capabilities (a model of a
    // plane taken by another owner): the same frame is now refused and the
    // display keeps its last frame.
    let mut e = priority_engine();
    show(&mut e, &[layer(2, 0), priority(1)]);
    e.backend_mut().set_capabilities(caps(&[
        plane(10, PlaneKind::Primary, 0, &[XRGB]),
        plane(11, PlaneKind::Overlay, 1, &[ARGB]),
    ]));
    assert_eq!(
        present(&mut e, &[layer(2, 0), priority(1)]),
        Err(no_plane(1, RejectReasons::FORMAT))
    );
    // Only the capability change is reported; nothing is released.
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
}

// ---- (3) Producer crash mid-rotation ----

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const D: BufferId = BufferId(4);
const E: BufferId = BufferId(5);

fn show_buffer(e: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    present(e, &[Layer::new(buffer, FULL, FULL, 0)])
}

fn scanout_buffer(e: &Engine<FakeBackend>) -> Option<BufferId> {
    e.backend().scanout(OUT).map(|p| p[0].buffer)
}

/// The producer rotates A, B, C. A is latched, B is pending (its fence never
/// signals because the producer died), C was being written. Returns the
/// engine and the submission of B.
fn crashed_producer() -> (Engine<FakeBackend>, SubmissionId) {
    let mut backend = FakeBackend::new(caps(&[plane(1, PlaneKind::Primary, 0, &[XRGB])]));
    backend.set_waits_for_readiness(true);
    let mut e = Engine::new(backend);
    e.set_readiness_timeout(Some(100));
    for buffer in [A, B, C] {
        e.register_buffer(buffer, info(XRGB)).unwrap();
    }
    e.finish_write(A).unwrap();
    let first = show_buffer(&mut e, A).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(first)]);

    e.finish_write_pending(B, ReadyToken(7)).unwrap();
    let pending = show_buffer(&mut e, B).unwrap();
    e.begin_write(C).unwrap();
    // ... and the producer is killed here.
    (e, pending)
}

#[test]
fn a_dead_producer_never_causes_a_release_of_a_buffer_in_use() {
    let (mut e, pending) = crashed_producer();
    for now in (1..=9u64).map(|n| n * 10) {
        e.advance_time(now);
        e.backend_mut().vsync();
        // Before the readiness timeout (100) nothing is reported.
        assert_eq!(e.poll_event(), Ok(None), "at {now}");
        assert_eq!(scanout_buffer(&e), Some(A));
        assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(B), Some(BufferState::Submitted));
        assert_eq!(e.backend().pending(OUT), Some(pending));
    }
    // Neither the buffer on screen nor the pending one can be unregistered.
    let in_use = |b| Err(Error::Present(PresentError::BufferInUse(b)));
    assert_eq!(e.unregister_buffer(A), in_use(A));
    assert_eq!(e.unregister_buffer(B), in_use(B));
    // The half-written buffer is not presentable.
    assert_eq!(
        show_buffer(&mut e, C),
        Err(Error::Present(PresentError::BufferNotReady(C)))
    );
}

#[test]
fn after_the_timeout_only_the_pending_buffer_is_dropped_and_released() {
    let (mut e, pending) = crashed_producer();
    e.advance_time(1_000);
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: pending
            },
            released(B),
        ]
    );
    // The last good frame stays and is reported no more.
    assert_eq!(scanout_buffer(&e), Some(A));
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
    assert_ne!(e.buffer_state(B), Some(BufferState::Scanning));
    assert_ne!(e.buffer_state(B), Some(BufferState::Submitted));
    for _ in 0..20 {
        e.advance_time(1_000_000);
        e.backend_mut().vsync();
    }
    assert_eq!(drain(&mut e), []);
    assert_eq!(scanout_buffer(&e), Some(A));
}

#[test]
fn a_new_producer_recovers_with_the_release_order_correct() {
    let (mut e, _) = crashed_producer();
    e.advance_time(1_000);
    drain(&mut e);

    // The restarted producer registers fresh buffers and rotates D, E.
    for buffer in [D, E] {
        e.register_buffer(buffer, info(XRGB)).unwrap();
    }
    e.finish_write(D).unwrap();
    let d = show_buffer(&mut e, D).unwrap();
    // A stays on screen until D latches.
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(d), released(A)]);
    assert_eq!(scanout_buffer(&e), Some(D));

    e.finish_write(E).unwrap();
    let next = show_buffer(&mut e, E).unwrap();
    assert_eq!(e.buffer_state(D), Some(BufferState::Scanning));
    assert_eq!(drain(&mut e), []);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(D)]);
    assert_eq!(scanout_buffer(&e), Some(E));
}

#[test]
fn a_crash_and_recovery_run_is_deterministic() {
    let run = || {
        let (mut e, _) = crashed_producer();
        let mut log = Vec::new();
        e.advance_time(1_000);
        log.extend(drain(&mut e));
        e.register_buffer(D, info(XRGB)).unwrap();
        e.finish_write(D).unwrap();
        show_buffer(&mut e, D).unwrap();
        e.backend_mut().vsync();
        log.extend(drain(&mut e));
        (log, scanout_buffer(&e), e.backend().commit_count())
    };
    let first = run();
    assert_eq!(run(), first);
    assert_eq!(first.1, Some(D));
}
