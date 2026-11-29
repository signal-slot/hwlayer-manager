//! A6 recovery candidate path on the fake backend, on the recorded
//! STM32MP257F-DK (LTDC) topology (host test, X-02): the display is lost, the
//! engine has not polled the loss, the next frame is refused, and the
//! previously scanning buffers stay Scanning until a good commit.
//!
//! MODELLED, no hardware claim, not evidence toward M1, M2 or M3. The board
//! run of 2026-11-28 (A6 FAIL, buffers left Scanning) is the reason for the
//! question; this file does not say what happened on the board.
//!
//! What the fake can do: the only refusal that leaves buffers Scanning after
//! a loss is a refused `validate` while the loss is still unpolled (the fake's
//! check fails with `DeviceLost`; `validate` does not poll the backend). A
//! `commit` always polls first, so a commit refused after a loss has already
//! released the buffers (last test). What it cannot model: the board's
//! `Platform(13)` (NotMaster) at validate, or `Rejected` at commit; and a
//! kernel that loses master without any event reaching the engine.
//!
//! The helpers repeat those of `stm32mp257_recovery_a6.rs` (no shared module).

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const WIN: Size = Size::new(384, 540);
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
        plane(PlaneId(34), PlaneKind::Primary, &PACKED_YUV),
        plane(PlaneId(42), PlaneKind::Overlay, &yuv42),
        plane(PlaneId(49), PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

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

fn layer(buffer: BufferId, size: Size, dst: Rect, z: i32) -> Layer {
    let mut l = Layer::new(buffer, Rect::new(0, 0, size.width, size.height), dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(e) = engine.poll_event().unwrap() {
        events.push(e);
    }
    events
}

/// Two buffer pairs: pair 0 goes on screen first, pair 1 is the next frame.
struct Scene {
    bg: [BufferId; 2],
    ov: [BufferId; 2],
}

impl Scene {
    fn new(e: &mut Eng) -> Self {
        Self {
            bg: [register(e, 1, FULL_HD, XR24), register(e, 2, FULL_HD, XR24)],
            ov: [register(e, 3, WIN, AR24), register(e, 4, WIN, AR24)],
        }
    }

    fn layers(&self, n: usize) -> [Layer; 2] {
        [
            layer(self.bg[n], FULL_HD, Rect::new(0, 0, 1920, 1080), 0),
            layer(self.ov[n], WIN, Rect::new(960, 270, 384, 540), 1),
        ]
    }

    fn pair(&self, n: usize) -> [BufferId; 2] {
        [self.bg[n], self.ov[n]]
    }
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn states(e: &Eng, ids: &[BufferId]) -> Vec<Option<BufferState>> {
    ids.iter().map(|b| e.buffer_state(*b)).collect()
}

const SCANNING: Option<BufferState> = Some(BufferState::Scanning);
const READY: Option<BufferState> = Some(BufferState::Ready);

/// Two layers committed and latched: pair 0 is Scanning.
fn on_screen() -> (Eng, Scene) {
    let mut e = Engine::new(FakeBackend::new(caps_for(FULL_HD)));
    let s = Scene::new(&mut e);
    e.present(&frame(&s.layers(0))).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
    (e, s)
}

fn released(events: &[DisplayEvent]) -> Vec<BufferId> {
    events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect()
}

fn count_lost(events: &[DisplayEvent]) -> usize {
    events
        .iter()
        .filter(|e| **e == DisplayEvent::DeviceLost)
        .count()
}

/// (1) The loss has happened in the backend but the engine has not polled it.
/// `validate` does not poll, so it is refused with `DeviceLost` (the fake's
/// check fails while lost) and the scanning pair stays Scanning, with nothing
/// reported.
#[test]
fn refused_after_unpolled_loss_keeps_buffers_scanning() {
    let (mut e, s) = on_screen();
    e.backend_mut().lose_device();
    let next = s.layers(1);
    for _ in 0..2 {
        assert!(matches!(
            e.validate(&frame(&next)),
            Err(Error::Backend(BackendError::DeviceLost))
        ));
        assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
        assert_eq!(states(&e, &s.pair(1)), [READY, READY]);
    }
}

/// (2) A good commit after the refusal and the restore releases the old pair
/// exactly once (one `Released` per buffer, one `DeviceLost`) and the new
/// pair reaches Scanning at the next vblank.
#[test]
fn good_commit_after_refusal_releases_exactly_once() {
    let (mut e, s) = on_screen();
    e.backend_mut().lose_device();
    let next = s.layers(1);
    assert!(e.validate(&frame(&next)).is_err());
    assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);

    e.backend_mut().restore(caps_for(FULL_HD));
    let sub = e.present(&frame(&next)).unwrap();
    assert_eq!(states(&e, &s.pair(0)), [READY, READY]);
    let mut events = drain(&mut e);
    e.backend_mut().vsync();
    events.extend(drain(&mut e));
    let mut rel = released(&events);
    rel.sort_by_key(|b| b.0);
    assert_eq!(rel, [s.bg[0], s.ov[0]], "each old buffer released once");
    assert_eq!(count_lost(&events), 1);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
}

/// (3) A loss the engine polls between the refusal and the good commit gives
/// the Ready release at that poll; the good commit then releases nothing
/// more.
#[test]
fn poll_between_refusal_and_commit_gives_ready_release() {
    let (mut e, s) = on_screen();
    e.backend_mut().lose_device();
    let next = s.layers(1);
    assert!(e.validate(&frame(&next)).is_err());
    assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);

    let polled = drain(&mut e);
    assert_eq!(count_lost(&polled), 1);
    assert_eq!(polled.last(), Some(&DisplayEvent::DeviceLost));
    assert_eq!(released(&polled).len(), 2);
    assert_eq!(states(&e, &s.pair(0)), [READY, READY]);

    e.backend_mut().restore(caps_for(FULL_HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    let sub = e.present(&frame(&next)).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(released(&events).is_empty(), "no second release");
    assert_eq!(count_lost(&events), 0);
    assert_eq!(
        events,
        [DisplayEvent::Presented {
            output: OUT,
            submission: sub
        }]
    );
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
}

/// Not the candidate path, recorded for contrast: `commit` takes the
/// backend's queued events first, so a commit (with a plan made before the
/// loss) that is refused with `DeviceLost` has ALREADY released the old pair
/// to Ready. Only `validate` refuses without polling.
#[test]
fn refused_commit_after_loss_has_polled_and_released() {
    let (mut e, s) = on_screen();
    let next = s.layers(1);
    let plan = e.validate(&frame(&next)).unwrap();
    e.backend_mut().lose_device();
    assert_eq!(
        e.commit(&frame(&next), &plan),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(states(&e, &s.pair(0)), [READY, READY]);
}
