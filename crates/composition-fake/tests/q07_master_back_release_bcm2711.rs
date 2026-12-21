//! Q-07 on the BCM2711 (reTerminal, vc4 / HVS5) topology: after refused
//! attempts ("master loss"), the last latched buffers stay `Scanning`; when
//! the refusal ends ("master back") the next good commit latches, releases
//! the old pair exactly once, and the new pair is `Scanning`.
//!
//! MODELLED. No hardware claim, never counts toward M1-M3. The topology is
//! the one of `topology_bcm2711.rs` (helpers copied, there is no shared
//! module). Pins `docs/stm32mp257-open-questions.md` Q-07 and
//! `3ec4792b:docs/stm32mp257-a6-recovery-analysis.md` C2 on this topology.
//!
//! Knobs of `FakeBackend`:
//! - `fail_next_commits(n)`: the next `n` commits fail with
//!   `BackendError::Platform(-5)` (surfaced as `Error::Backend`). This is NOT
//!   `NotMaster`; the fake has no master notion.
//! - `set_check_hook`: a hook returning false refuses the check, so
//!   `present` fails in validate with a plan error and nothing is committed.
//!
//! What the fake cannot model: the kernel's `Platform(13)` (EACCES) at
//! validate (`TEST_ONLY` refused for lack of DRM master), real lease or
//! master loss, and real vblank timing. A refusal here is only the knob
//! above, and "master back" is the knob ending.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, ScaleLimits, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const W: u32 = 720;
const H: u32 = 1280;
const OUTPUT_RECT: Rect = Rect::new(0, 0, W, H);
/// The overlay of the harness: 144x640 at 360,320.
const OVERLAY_SIZE: Size = Size::new(144, 640);
const OVERLAY_RECT: Rect = Rect::new(360, 320, 144, 640);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

const PRIMARY_IDS: [u32; 6] = [48, 67, 79, 91, 103, 115];
/// Primary of the DSI CRTC (pixelvalve-1).
const PRIMARY: PlaneId = PlaneId(79);
const OVERLAY_IDS: [u32; 10] = [127, 138, 149, 160, 171, 182, 193, 204, 215, 226];

/// The 32 formats probe printed, on every plane.
const FORMATS: [&[u8; 4]; 32] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RG16", b"BG16", b"AR15", b"XR15", b"RG24", b"BG24",
    b"YU16", b"YV16", b"YU24", b"YV24", b"YU12", b"YV12", b"NV12", b"NV21", b"NV16", b"NV61",
    b"XR30", b"AR30", b"AB30", b"XB30", b"RGB8", b"BGR8", b"XR12", b"AR12", b"XB12", b"AB12",
    b"BX12", b"BA12",
];

fn plane(id: u32, kind: PlaneKind, outputs: u32, scaling: Option<ScaleLimits>) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        scaling,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        transforms: 0,
        zpos: match kind {
            PlaneKind::Overlay => Zpos::Range { min: 1, max: 17 },
            _ => Zpos::Fixed(0),
        },
        ..PlaneCaps::default()
    };
    for code in FORMATS {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

/// Probe's 16 planes of the board, with the given scaling claim.
fn caps_with(scaling: Option<ScaleLimits>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for id in PRIMARY_IDS {
        // Only primary 79 reaches the DSI CRTC; the others belong to
        // unconnected CRTCs (probe mask 0b0).
        let outputs = u32::from(PlaneId(id) == PRIMARY);
        caps.planes
            .push(plane(id, PlaneKind::Primary, outputs, scaling))
            .unwrap();
    }
    for id in OVERLAY_IDS {
        caps.planes
            .push(plane(id, PlaneKind::Overlay, 1, scaling))
            .unwrap();
    }
    caps
}

/// What composition-drm reported: no scaling claimed.
fn board_caps() -> Capabilities {
    caps_with(None)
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

const BG: BufferId = BufferId(1);
const OV: BufferId = BufferId(2);

fn background(id: BufferId) -> Layer {
    Layer::new(id, OUTPUT_RECT, OUTPUT_RECT, 0)
}

fn overlay(id: BufferId) -> Layer {
    let source = Rect::new(0, 0, OVERLAY_SIZE.width, OVERLAY_SIZE.height);
    let mut layer = Layer::new(id, source, OVERLAY_RECT, 1);
    layer.blend = BlendMode::Premultiplied;
    layer
}

/// Engine with a harness-like background (XR24, full output) and overlay
/// (AR24, 144x640).
fn engine_with(caps: Capabilities) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    register(&mut engine, BG, Size::new(W, H), XR24);
    register(&mut engine, OV, OVERLAY_SIZE, AR24);
    engine
}

const BG2: BufferId = BufferId(11);
const OV2: BufferId = BufferId(12);

fn world() -> Engine<FakeBackend> {
    let mut engine = engine_with(board_caps());
    register(&mut engine, BG2, Size::new(W, H), XR24);
    register(&mut engine, OV2, OVERLAY_SIZE, AR24);
    engine
}

/// Events since the last call, with no `Released` / `DeviceLost` dropped.
fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn present(engine: &mut Engine<FakeBackend>, bg: BufferId, ov: BufferId) -> Result<(), Error> {
    let layers = [background(bg), overlay(ov)];
    engine
        .present(&Frame {
            output: OUT,
            layers: &layers,
        })
        .map(|_| ())
}

fn latch(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    engine.backend_mut().vsync();
    drain(engine)
}

fn assert_state(engine: &Engine<FakeBackend>, ids: [BufferId; 2], state: BufferState) {
    for id in ids {
        assert_eq!(engine.buffer_state(id), Some(state), "buffer {id:?}");
    }
}

fn count_released(events: &[DisplayEvent], id: BufferId) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, DisplayEvent::Released { buffer } if *buffer == id))
        .count()
}

fn assert_no_release_or_loss(events: &[DisplayEvent]) {
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, DisplayEvent::Released { .. } | DisplayEvent::DeviceLost)),
        "{events:?}"
    );
}

fn first_pair_scanning() -> Engine<FakeBackend> {
    let mut engine = world();
    present(&mut engine, BG, OV).unwrap();
    let events = latch(&mut engine);
    assert_no_release_or_loss(&events);
    assert_state(&engine, [BG, OV], BufferState::Scanning);
    engine
}

fn assert_master_back_releases_once(engine: &mut Engine<FakeBackend>) {
    present(engine, BG2, OV2).unwrap();
    let events = latch(engine);
    assert_eq!(count_released(&events, BG), 1, "{events:?}");
    assert_eq!(count_released(&events, OV), 1, "{events:?}");
    assert_eq!(
        count_released(&events, BG2) + count_released(&events, OV2),
        0
    );
    assert!(!events.contains(&DisplayEvent::DeviceLost), "{events:?}");
    assert_state(engine, [BG2, OV2], BufferState::Scanning);
    assert_ne!(engine.buffer_state(BG), Some(BufferState::Scanning));
    assert_ne!(engine.buffer_state(OV), Some(BufferState::Scanning));
    // Exactly once: nothing further is released later.
    assert_no_release_or_loss(&latch(engine));
}

/// Commit refused (`Platform(-5)`), then the fake commits again.
#[test]
fn refused_commit_keeps_scanning_and_next_latch_releases() {
    let mut engine = first_pair_scanning();
    engine.backend_mut().fail_next_commits(1);
    let err = present(&mut engine, BG2, OV2).unwrap_err();
    assert!(matches!(err, Error::Backend(_)), "{err:?}");
    assert_no_release_or_loss(&latch(&mut engine));
    assert_state(&engine, [BG, OV], BufferState::Scanning);
    assert_master_back_releases_once(&mut engine);
}

/// Check refused through the hook, then the hook accepts.
#[test]
fn refused_check_keeps_scanning_and_next_latch_releases() {
    let mut engine = first_pair_scanning();
    let refuse = std::rc::Rc::new(std::cell::Cell::new(true));
    let flag = refuse.clone();
    engine.backend_mut().set_check_hook(move |_, _| !flag.get());
    let err = present(&mut engine, BG2, OV2).unwrap_err();
    assert!(matches!(err, Error::Plan(_)), "{err:?}");
    assert_no_release_or_loss(&latch(&mut engine));
    assert_state(&engine, [BG, OV], BufferState::Scanning);
    refuse.set(false);
    assert_master_back_releases_once(&mut engine);
}

/// Several refusals in a row, of both kinds, with a latch between each.
#[test]
fn several_refusals_in_a_row_then_master_back() {
    let mut engine = first_pair_scanning();
    let refuse = std::rc::Rc::new(std::cell::Cell::new(true));
    let flag = refuse.clone();
    engine.backend_mut().set_check_hook(move |_, _| !flag.get());
    for _ in 0..3 {
        assert!(matches!(
            present(&mut engine, BG2, OV2).unwrap_err(),
            Error::Plan(_)
        ));
        assert_no_release_or_loss(&latch(&mut engine));
        assert_state(&engine, [BG, OV], BufferState::Scanning);
    }
    refuse.set(false);
    engine.backend_mut().fail_next_commits(3);
    for _ in 0..3 {
        assert!(matches!(
            present(&mut engine, BG2, OV2).unwrap_err(),
            Error::Backend(_)
        ));
        assert_no_release_or_loss(&latch(&mut engine));
        assert_state(&engine, [BG, OV], BufferState::Scanning);
    }
    assert_master_back_releases_once(&mut engine);
}
