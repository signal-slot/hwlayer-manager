//! A6 recovery FAIL shape on the fake backend, on the recorded STM32MP257F-DK
//! (LTDC) topology (host test, X-02). It asks whether "buffers stay Scanning
//! after a refused commit" comes from the engine or from the LTDC.
//!
//! HOST RESULTS ON A MODEL, never a hardware result, never M1, M2 or M3.
//! The board run of 2026-11-28 (`docs/stm32mp257-board-scenarios-2026-11-28-
//! trace.md`, "A6 recovery: FAIL") saw: the first commit after the loss
//! refused at validate with `Platform(13)` (NotMaster), the second refused at
//! commit with `Rejected`, and buffers 5 and 6 (the on-screen pair) still
//! `Scanning` after the loss was reported.
//!
//! What the fake can inject without changing its source: `Rejected` at
//! validate/check (check hook), `Platform(-5)` at commit
//! (`fail_next_commits`), and `DeviceLost` (`lose_device`). It cannot inject
//! `Platform(13)` at check, nor `Rejected` at commit; `Rejected` at check and
//! `Platform(-5)` at commit stand in (the engine handles every backend error
//! alike). That is a gap, reported in the handoff.
//!
//! The topology helpers repeat those of `topology_stm32mp257.rs`, which this
//! file does not change.

#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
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

/// A refused validate (the board's first NotMaster refusal; here `Rejected`)
/// refuses the next frame only: the on-screen buffers are KEPT Scanning,
/// none is released, nothing is reported. A later good commit recovers and
/// releases pair 0. This matches the board's "still Scanning" for a refusal
/// that is not a reported loss; it is the engine's documented rule "on
/// failure the display and all buffer states are unchanged".
#[test]
fn refused_validate_keeps_scanning_buffers_and_next_commit_recovers() {
    let (mut e, s) = on_screen();
    let refuse = Rc::new(Cell::new(true));
    let r = refuse.clone();
    e.backend_mut().set_check_hook(move |_, _| !r.get());
    let next = s.layers(1);
    // The planner tries every candidate; when the backend refuses them all
    // the error is a plan error, not the raw backend error.
    assert!(matches!(
        e.present(&frame(&next)),
        Err(Error::Plan(PlanError::BackendRejected { .. }))
    ));
    assert!(drain(&mut e).is_empty(), "a refusal reports nothing");
    assert_eq!(
        states(&e, &s.pair(0)),
        [SCANNING, SCANNING],
        "scanning buffers kept, not released"
    );
    assert_eq!(states(&e, &s.pair(1)), [READY, READY]);

    refuse.set(false);
    let sub = e.present(&frame(&next)).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
    assert_eq!(
        states(&e, &s.pair(0)),
        [READY, READY],
        "recovery releases the old pair"
    );
}

/// A refused commit (the board's second failure; the fake can only fail a
/// commit with `Platform(-5)`) likewise keeps the scanning buffers and
/// leaves the new pair Ready, twice in a row; the next commit recovers.
#[test]
fn refused_commit_keeps_scanning_buffers_and_next_commit_recovers() {
    let (mut e, s) = on_screen();
    e.backend_mut().fail_next_commits(2);
    let next = s.layers(1);
    for _ in 0..2 {
        assert_eq!(
            e.present(&frame(&next)),
            Err(Error::Backend(BackendError::Platform(-5)))
        );
        assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
        assert_eq!(states(&e, &s.pair(1)), [READY, READY]);
    }
    let sub = e.present(&frame(&next)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
}

/// A REPORTED loss is different: DeviceLost resets every buffer, so the
/// scanning buffers are RELEASED (back to Ready) and the loss is reported.
/// This does NOT match the board's A6 FAIL, where buffers 5 and 6 stayed
/// Scanning after the loss was reported. On the host the engine releases the
/// scanning buffers whenever it polls a DeviceLost; so "still Scanning" on
/// the board does not come from that path of the engine. It fits a loss that
/// never reached the engine as a DeviceLost event (only as refused commits,
/// which keep Scanning as above), or a state read before the engine polled.
/// It is not a property of the LTDC, but this model cannot tell which of the
/// two happened on the board. A commit after the restore recovers.
#[test]
fn reported_loss_releases_scanning_buffers_and_recovery_commit_works() {
    let (mut e, s) = on_screen();
    e.backend_mut().lose_device();
    assert_eq!(
        states(&e, &s.pair(0)),
        [SCANNING, SCANNING],
        "not released before the engine polls the loss"
    );
    assert_eq!(drain(&mut e).last(), Some(&DisplayEvent::DeviceLost));
    assert_eq!(
        states(&e, &s.pair(0)),
        [READY, READY],
        "scanning buffers released by the reported loss"
    );

    let again = s.layers(0);
    assert_eq!(
        e.present(&frame(&again)),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    e.backend_mut().restore(caps_for(FULL_HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    let sub = e.present(&frame(&again)).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
}
