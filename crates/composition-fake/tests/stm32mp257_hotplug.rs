//! Connector disconnect and reconnect on the recorded STM32MP257F-DK (LTDC)
//! topology, on the fake backend (SoW §10, X-02; open-issues X-07).
//!
//! HOST EVIDENCE, TAGGED INFERRED. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC, connector HDMI-A-1 behind the ADV7535
//! bridge; NV12 on plane 42 only; no scaling claimed). Nothing here ran on
//! the board. These tests never count toward M1, M2 or M3. They show only
//! how the shared planner and engine react when the output vanishes and
//! returns, with the same mode and with another one.
//!
//! Two stand-ins for an unplugged connector are used:
//!  * `lose_device`, then `restore`: everything is gone and comes back;
//!  * `set_capabilities` with an empty output list, then again with the
//!    output: the device lives, only the CRTC/connector pair disappears.
//!
//! What the fake CANNOT model: the HPD interrupt and its debounce; EDID
//! reads and the mode list (the new mode is simply chosen by the test); the
//! ADV7535 and DSI link state, link training and the pixel clock; the kernel
//! disabling the CRTC and its planes, a failed atomic commit with ENODEV, or
//! the connector status property; plane property reset to defaults; the
//! page-flip event the kernel completes or drops on disconnect; and timing
//! of any of it. In the second stand-in the fake keeps its per-output
//! scanout state across the capability change, so it says nothing about
//! what the display shows while the connector is absent.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, DropReason, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, SubmissionId, Trace, TraceEvent,
    Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const HD: Size = Size::new(1280, 720);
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

/// The observed planes with the one CRTC running `size`.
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

/// The same planes with the connector gone: no output at all.
fn caps_without_output() -> Capabilities {
    let mut caps = caps_for(FULL_HD);
    caps.outputs.clear();
    caps
}

// ------------------------------------------------------------------ trace

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Dropped(SubmissionId, DropReason),
    DeviceLost,
    CapabilitiesChanged,
    Other,
}

#[derive(Default)]
struct Recorder(Vec<Ev>);

impl Trace for Recorder {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Dropped {
                submission, reason, ..
            } => Ev::Dropped(submission, reason),
            TraceEvent::Compose { .. } => panic!("the engine does not compose yet"),
            TraceEvent::DeviceLost => Ev::DeviceLost,
            TraceEvent::CapabilitiesChanged => Ev::CapabilitiesChanged,
            _ => Ev::Other,
        });
    }
}

type Eng = Engine<FakeBackend, Recorder>;

fn engine(size: Size) -> Eng {
    Engine::new(FakeBackend::new(caps_for(size))).with_trace(Recorder::default())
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

fn placement(engine: &mut Eng, layers: &[Layer]) -> Vec<(usize, u32, i32)> {
    engine
        .validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0, a.zpos))
        .collect()
}

fn no_plane(error: Error) -> (usize, RejectReasons) {
    match error {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

fn unknown_output(error: Error) {
    match error {
        Error::Plan(PlanError::UnknownOutput(o)) => assert_eq!(o, OUT),
        other => panic!("expected UnknownOutput, got {other:?}"),
    }
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn scene_for(bg: BufferId, ovl: BufferId, size: Size, x: i32, y: i32) -> [Layer; 2] {
    [
        layer(bg, size, full(size), 0),
        layer(ovl, WIN, Rect::new(x, y, 384, 540), 1),
    ]
}

// ------------------------------------------- output removed, device alive

/// The output disappears while the device stays: validation and present
/// report an unknown output and commit nothing. The same mode returns: the
/// same scene plans on the same planes and frames latch again.
#[test]
fn output_gone_then_same_mode_returns() {
    let mut e = engine(FULL_HD);
    let bg = register(&mut e, 1, FULL_HD, XR24);
    let ovl = register(&mut e, 2, WIN, AR24);
    let scene = scene_for(bg, ovl, FULL_HD, 960, 270);
    let before = placement(&mut e, &scene);
    assert_eq!(before, [(0, 34, 0), (1, 42, 1)]);
    let s1 = e.present(&frame(&scene)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s1)));

    e.backend_mut().set_capabilities(caps_without_output());
    // The frame on screen is forgotten: its buffers are returned before the
    // change is reported.
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Released { buffer: bg },
            DisplayEvent::Released { buffer: ovl },
            DisplayEvent::CapabilitiesChanged
        ]
    );
    assert!(e.capabilities().outputs.is_empty());
    let commits = e.backend().commit_count();
    unknown_output(e.validate(&frame(&scene)).unwrap_err());
    unknown_output(e.present(&frame(&scene)).unwrap_err());
    assert_eq!(e.backend().commit_count(), commits);

    e.backend_mut().set_capabilities(caps_for(FULL_HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(placement(&mut e, &scene), before);
    let s2 = e.present(&frame(&scene)).unwrap();
    assert!(s2 > s1, "submission ids keep increasing");
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s2)));
}

/// The output returns in a different mode: a buffer sized for the old mode
/// needs a downscale no plane claims and is refused for SCALING; buffers
/// sized for the new mode plan on planes 34, 42 and 49.
#[test]
fn output_gone_then_different_mode_returns() {
    let mut e = engine(FULL_HD);
    let big = register(&mut e, 1, FULL_HD, XR24);
    let ovl = register(&mut e, 2, WIN, AR24);
    e.present(&frame(&scene_for(big, ovl, FULL_HD, 960, 270)))
        .unwrap();
    e.backend_mut().vsync();
    drain(&mut e);

    e.backend_mut().set_capabilities(caps_without_output());
    drain(&mut e);
    e.backend_mut().set_capabilities(caps_for(HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs[0].size, HD);

    let stale = [layer(big, FULL_HD, full(HD), 0)];
    assert_eq!(
        no_plane(e.validate(&frame(&stale)).unwrap_err()),
        (0, RejectReasons::SCALING)
    );

    let small = register(&mut e, 3, HD, XR24);
    let third = register(&mut e, 4, WIN, AR24);
    let layers = [
        layer(small, HD, full(HD), 0),
        layer(ovl, WIN, Rect::new(448, 90, 384, 540), 1),
        layer(third, WIN, Rect::new(10, 10, 384, 540), 2),
    ];
    assert_eq!(
        placement(&mut e, &layers),
        [(0, 34, 0), (1, 42, 1), (2, 49, 2)]
    );
    let s = e.present(&frame(&layers)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s)));
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [
            PlaneState {
                plane: P34,
                buffer: small,
                zpos: 0
            },
            PlaneState {
                plane: P42,
                buffer: ovl,
                zpos: 1
            },
            PlaneState {
                plane: P49,
                buffer: third,
                zpos: 2
            },
        ]
    );
}

// -------------------------------------------- device lost, then restored

/// Disconnect as a device loss with a frame pending: the pending frame is
/// dropped with DeviceLost, nothing commits while lost, and reconnecting in
/// the same mode lets the same scene plan as before.
#[test]
fn device_loss_with_pending_frame_then_same_mode() {
    let mut e = engine(FULL_HD);
    let bgs = [
        register(&mut e, 1, FULL_HD, XR24),
        register(&mut e, 2, FULL_HD, XR24),
    ];
    let ovl = register(&mut e, 3, WIN, AR24);
    let scene = |n: usize| scene_for(bgs[n], ovl, FULL_HD, 960, 270);
    e.present(&frame(&scene(0))).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    let pending = e.present(&frame(&scene(1))).unwrap();

    e.backend_mut().lose_device();
    assert_eq!(drain(&mut e).last(), Some(&DisplayEvent::DeviceLost));
    assert!(e
        .trace()
        .0
        .contains(&Ev::Dropped(pending, DropReason::DeviceLost)));
    assert_eq!(e.backend().scanout(OUT), None);
    let commits = e.backend().commit_count();
    assert_eq!(
        e.present(&frame(&scene(0))),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(e.backend().commit_count(), commits);

    e.backend_mut().restore(caps_for(FULL_HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(placement(&mut e, &scene(0)), [(0, 34, 0), (1, 42, 1)]);
    let s = e.present(&frame(&scene(0))).unwrap();
    assert!(s > pending);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s)));

    let log = &e.trace().0;
    let lost = log.iter().position(|x| *x == Ev::DeviceLost).unwrap();
    let back = log
        .iter()
        .position(|x| *x == Ev::CapabilitiesChanged)
        .unwrap();
    assert!(lost < back, "loss is reported before recovery");
}

/// Repeated disconnect/reconnect cycles, both stand-ins, alternating the
/// mode each time: every cycle recovers, submission ids keep increasing and
/// the plane assignment is the same each time.
#[test]
fn repeated_cycles_with_alternating_modes_recover() {
    let mut e = engine(FULL_HD);
    let ovl = register(&mut e, 1, WIN, AR24);
    let bg_big = register(&mut e, 2, FULL_HD, XR24);
    let bg_small = register(&mut e, 3, HD, XR24);
    let mut last: Option<SubmissionId> = None;
    for cycle in 0..6u32 {
        let (size, bg, next) = if cycle % 2 == 0 {
            (FULL_HD, bg_big, HD)
        } else {
            (HD, bg_small, FULL_HD)
        };
        let scene = scene_for(bg, ovl, size, 100, 100);
        assert_eq!(placement(&mut e, &scene), [(0, 34, 0), (1, 42, 1)]);
        let s = e.present(&frame(&scene)).unwrap();
        if let Some(prev) = last {
            assert!(s > prev);
        }
        last = Some(s);
        e.backend_mut().vsync();
        assert!(drain(&mut e).contains(&presented(s)));

        if cycle % 3 == 2 {
            e.backend_mut().lose_device();
            assert_eq!(drain(&mut e).last(), Some(&DisplayEvent::DeviceLost));
            e.backend_mut().restore(caps_for(next));
        } else {
            e.backend_mut().set_capabilities(caps_without_output());
            assert_eq!(
                drain(&mut e),
                [
                    DisplayEvent::Released { buffer: bg },
                    DisplayEvent::Released { buffer: ovl },
                    DisplayEvent::CapabilitiesChanged
                ]
            );
            e.backend_mut().set_capabilities(caps_for(next));
        }
        assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    }
}
