//! Q-07 (docs/stm32mp257-open-questions.md; 3ec4792b:docs/stm32mp257-a6-recovery-analysis.md
//! C2) on the fake backend, on the recorded STM32MP257F-DK (LTDC) topology
//! (host test): after a refused attempt the last latched buffers stay
//! `Scanning` (nothing released, no `DeviceLost`); when the refusal ends
//! ("master back") the next good commit latches and releases the old pair
//! exactly once, and the new pair reaches `Scanning`.
//!
//! MODELLED, no hardware claim, never counts toward M1, M2 or M3. The board
//! observation of 2026-12-08 (buffers 7 and 8 left Scanning) is the reason
//! for the question; this file does not say what happened on the board.
//!
//! Refusals used, from the fake's knobs: `set_check_hook` makes `validate`
//! fail: the fake check answers `Rejected`, which the engine reports as
//! `Error::Plan(PlanError::BackendRejected)` (no assignment is left); `fail_next_commits(n)` makes the next
//! `n` commits fail with `BackendError::Platform(-5)` (a fixed EIO-like code,
//! not 13). "Master back" is the hook accepting again / the counter running
//! out. What the fake cannot model: `Platform(13)` (NotMaster) at validate,
//! `Rejected` at commit, a real DRM master change, or a loss that never
//! reaches the engine as an event. No `lose_device` is used here: a commit
//! after a polled loss releases the buffers (see `stm32mp257_a6_refused_commit.rs`).
//!
//! The helpers repeat those of `stm32mp257_a6_refused_commit.rs` (no shared
//! module).

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;
use std::{cell::Cell, rc::Rc};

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

/// Both pairs and the engine have no events left to report.
fn assert_quiet(e: &mut Eng) {
    assert_eq!(drain(e), []);
}

/// Hook refusing every check while `refuse` is set.
fn refusing_hook(e: &mut Eng) -> Rc<Cell<bool>> {
    let refuse = Rc::new(Cell::new(false));
    let flag = Rc::clone(&refuse);
    e.backend_mut().set_check_hook(move |_, _| !flag.get());
    refuse
}

/// Check refused (`Rejected`), then master back, then the next latch releases.
#[test]
fn refused_check_then_master_back_releases_once() {
    let (mut e, s) = on_screen();
    let refuse = refusing_hook(&mut e);
    refuse.set(true);
    let next = s.layers(1);
    assert!(matches!(
        e.validate(&frame(&next)),
        Err(Error::Plan(PlanError::BackendRejected { .. }))
    ));
    assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
    assert_eq!(states(&e, &s.pair(1)), [READY, READY]);
    assert_quiet(&mut e);

    refuse.set(false);
    let sub = e.present(&frame(&next)).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    let mut rel = released(&events);
    rel.sort_by_key(|b| b.0);
    assert_eq!(rel, [s.bg[0], s.ov[0]], "each old buffer released once");
    assert_eq!(count_lost(&events), 0);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(0)), [READY, READY]);
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
}

/// Commit refused (`Platform(-5)` from `fail_next_commits`), then master back.
#[test]
fn refused_commit_then_master_back_releases_once() {
    let (mut e, s) = on_screen();
    let next = s.layers(1);
    let plan = e.validate(&frame(&next)).unwrap();
    e.backend_mut().fail_next_commits(1);
    assert_eq!(
        e.commit(&frame(&next), &plan),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
    assert_eq!(states(&e, &s.pair(1)), [READY, READY]);
    assert_quiet(&mut e);

    let sub = e.present(&frame(&next)).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    let mut rel = released(&events);
    rel.sort_by_key(|b| b.0);
    assert_eq!(rel, [s.bg[0], s.ov[0]], "each old buffer released once");
    assert_eq!(count_lost(&events), 0);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
}

/// Several refusals in a row (refused checks, then refused commits) before
/// master is back: nothing changes meanwhile, and the old pair is released
/// exactly once at the one good latch.
#[test]
fn several_refusals_in_a_row_then_master_back() {
    let (mut e, s) = on_screen();
    let refuse = refusing_hook(&mut e);
    let next = s.layers(1);

    refuse.set(true);
    for _ in 0..3 {
        assert!(matches!(
            e.validate(&frame(&next)),
            Err(Error::Plan(PlanError::BackendRejected { .. }))
        ));
        assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
        assert_quiet(&mut e);
    }

    refuse.set(false);
    e.backend_mut().fail_next_commits(3);
    for _ in 0..3 {
        let plan = e.validate(&frame(&next)).unwrap();
        assert_eq!(
            e.commit(&frame(&next), &plan),
            Err(Error::Backend(BackendError::Platform(-5)))
        );
        assert_eq!(states(&e, &s.pair(0)), [SCANNING, SCANNING]);
        assert_eq!(states(&e, &s.pair(1)), [READY, READY]);
        assert_quiet(&mut e);
    }

    let sub = e.present(&frame(&next)).unwrap();
    let mut events = drain(&mut e);
    e.backend_mut().vsync();
    events.extend(drain(&mut e));
    let mut rel = released(&events);
    rel.sort_by_key(|b| b.0);
    assert_eq!(rel, [s.bg[0], s.ov[0]], "each old buffer released once");
    assert_eq!(count_lost(&events), 0);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: sub
    }));
    assert_eq!(states(&e, &s.pair(0)), [READY, READY]);
    assert_eq!(states(&e, &s.pair(1)), [SCANNING, SCANNING]);
    assert_quiet(&mut e);
}
