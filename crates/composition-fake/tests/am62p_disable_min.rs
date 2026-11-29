//! M3-03 on the fake engine: the safety plane while the producer plane is
//! disabled and re-enabled (AM62P DSS two-plane topology).
//!
//! HOST SIMULATION, NOT A HARDWARE RESULT. Nothing here ran on a board, a
//! DSS, an R5F or a Linux kernel. The topology is typed in from
//! `docs/am62p-dss-source.md` (source reading only), as in
//! `am62p_safety.rs`; the setup is copied, not imported.
//!
//! The engine has no per-plane enable. A plane is "disabled" by a frame
//! that does not carry its layer and "re-enabled" by a frame that does. The
//! cases here are not those of `am62p_safety.rs` (a producer fails) or
//! `am62p_recovery.rs` (stop and restart with the same id): they follow the
//! plane through disable, re-enable with a different buffer, both within
//! one vsync, and the safety layer disabled itself.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1024, 600);
const BAR: Size = Size::new(1024, 100);
/// `vidl1` is hardware plane 1 (primary), `vid` is plane 0 (overlay).
const VIDL1: PlaneId = PlaneId(1);
const VID: PlaneId = PlaneId(0);
const TIMEOUT: u64 = 200;

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [(VIDL1, PlaneKind::Primary), (VID, PlaneKind::Overlay)] {
        let mut p = PlaneCaps {
            id,
            kind,
            outputs: 1,
            scaling: None,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Opaque.mask(),
            transforms: 0,
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        for f in [
            PixelFormat::ARGB8888,
            PixelFormat::XRGB8888,
            PixelFormat::RGB565,
        ] {
            p.formats.push(FormatModifier::linear(f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps.replace_pending = replace_pending;
    caps
}

type Eng = Engine<FakeBackend>;

fn engine(replace_pending: bool) -> Eng {
    let mut e = Engine::new(FakeBackend::new(caps(replace_pending)));
    e.set_latch_timeout(Some(TIMEOUT));
    e
}

fn register(e: &mut Eng, id: u32, size: Size) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        v.push(ev);
    }
    v
}

/// The scene: an application layer below, the safety bar on top.
fn scene(app: Option<BufferId>, safety: BufferId) -> Vec<Layer> {
    let mut layers = Vec::new();
    if let Some(app) = app {
        let mut l = Layer::new(app, rect(PANEL), rect(PANEL), 0);
        l.blend = BlendMode::Opaque;
        layers.push(l);
    }
    let z = layers.len() as i32;
    let mut l = Layer::new(
        safety,
        rect(BAR),
        Rect::new(0, 500, BAR.width, BAR.height),
        z,
    );
    l.blend = BlendMode::Opaque;
    layers.push(l);
    layers
}

fn rect(s: Size) -> Rect {
    Rect::new(0, 0, s.width, s.height)
}

fn present(e: &mut Eng, layers: &[Layer]) -> Result<SubmissionId, Error> {
    e.present(&Frame {
        output: OUT,
        layers,
    })
}

fn presented(s: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission: s,
    }
}

fn dropped(s: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission: s,
    }
}

fn released(b: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer: b }
}

fn scanout(e: &Eng) -> Vec<(u32, BufferId)> {
    e.backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|PlaneState { plane, buffer, .. }| (plane.0, *buffer))
        .collect()
}

const SAFE0: BufferId = BufferId(100);
const SAFE1: BufferId = BufferId(101);
const APP0: BufferId = BufferId(10);
const APP1: BufferId = BufferId(11);

fn world() -> Eng {
    let mut e = engine(true);
    register(&mut e, APP0.0, PANEL);
    register(&mut e, APP1.0, PANEL);
    register(&mut e, SAFE0.0, BAR);
    register(&mut e, SAFE1.0, BAR);
    e
}

/// Latches and releases as the board report counts them.
#[derive(Default)]
struct Tally {
    latched: u32,
    released: Vec<BufferId>,
}

impl Tally {
    fn vsync(&mut self, e: &mut Eng) -> Vec<DisplayEvent> {
        e.backend_mut().vsync();
        let ev = drain(e);
        for x in &ev {
            match x {
                DisplayEvent::Presented { .. } => self.latched += 1,
                DisplayEvent::Released { buffer } => self.released.push(*buffer),
                _ => {}
            }
        }
        ev
    }
}

fn bar_only(safety: BufferId) -> Vec<Layer> {
    scene(None, safety)
}

/// The producer plane is disabled and the bar keeps presenting for several
/// vsyncs: the producer buffer is released once, the bar flips on its own
/// plane, the producer plane stays absent from the scanout.
#[test]
fn producer_disabled_while_the_bar_keeps_presenting() {
    let mut e = world();
    let mut t = Tally::default();
    present(&mut e, &scene(Some(APP0), SAFE0)).unwrap();
    t.vsync(&mut e);
    assert_eq!(scanout(&e).len(), 2);

    let s = present(&mut e, &bar_only(SAFE0)).unwrap();
    assert_eq!(t.vsync(&mut e), [presented(s), released(APP0)]);
    let bar_plane = scanout(&e);
    assert_eq!(bar_plane.len(), 1);
    assert_eq!(bar_plane[0].1, SAFE0);

    for (prev, next) in [(SAFE0, SAFE1), (SAFE1, SAFE0), (SAFE0, SAFE1)] {
        let s = present(&mut e, &bar_only(next)).unwrap();
        assert_eq!(t.vsync(&mut e), [presented(s), released(prev)]);
        assert_eq!(scanout(&e), [(bar_plane[0].0, next)]);
        assert_eq!(e.buffer_state(APP0), Some(BufferState::Ready));
    }
    assert_eq!(e.backend().commit_count(), 5);
    assert_eq!(t.latched, 5);
    assert_eq!(t.released, [APP0, SAFE0, SAFE1, SAFE0]);
}

/// The producer plane returns with a new buffer: the old one stays released
/// and unused, the new one scans out, nothing is released by the return, and
/// the bar's buffer does not move.
#[test]
fn producer_re_enabled_with_a_new_buffer() {
    let mut e = world();
    let mut t = Tally::default();
    present(&mut e, &scene(Some(APP0), SAFE0)).unwrap();
    t.vsync(&mut e);
    let s = present(&mut e, &bar_only(SAFE0)).unwrap();
    assert_eq!(t.vsync(&mut e), [presented(s), released(APP0)]);

    let s = present(&mut e, &scene(Some(APP1), SAFE0)).unwrap();
    assert_eq!(t.vsync(&mut e), [presented(s)]);
    let on: Vec<BufferId> = scanout(&e).into_iter().map(|(_, b)| b).collect();
    assert_eq!(on, [APP1, SAFE0]);
    assert_eq!(e.buffer_state(APP0), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(APP1), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(SAFE0), Some(BufferState::Scanning));
    assert_eq!(e.backend().commit_count(), 3);
    assert_eq!(t.latched, 3);
    assert_eq!(t.released, [APP0]);
}

/// Disabled and re-enabled within one vsync: the disabling frame is
/// replaced before it latches, so it is dropped and never presented; only
/// the re-enabling frame latches, and the producer's old buffer is released
/// by it (it is not in the new frame).
#[test]
fn producer_disabled_and_re_enabled_within_one_vsync() {
    let mut e = world();
    let mut t = Tally::default();
    present(&mut e, &scene(Some(APP0), SAFE0)).unwrap();
    t.vsync(&mut e);

    let off = present(&mut e, &bar_only(SAFE0)).unwrap();
    assert_eq!(e.backend().pending(OUT), Some(off));
    let on = present(&mut e, &scene(Some(APP1), SAFE0)).unwrap();
    assert_eq!(e.backend().pending(OUT), Some(on));
    let ev = t.vsync(&mut e);
    assert!(ev.contains(&dropped(off)), "{ev:?}");
    assert!(ev.contains(&presented(on)), "{ev:?}");
    assert!(!ev.contains(&presented(off)), "{ev:?}");
    assert_eq!(t.released, [APP0]);
    assert_eq!(e.backend().commit_count(), 3);
    // Two latches: the first frame and the re-enabling frame.
    assert_eq!(t.latched, 2);
    let planes: Vec<BufferId> = scanout(&e).into_iter().map(|(_, b)| b).collect();
    assert_eq!(planes, [APP1, SAFE0]);
    assert_eq!(e.buffer_state(APP1), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(SAFE0), Some(BufferState::Scanning));
    assert_eq!(e.backend().pending(OUT), None);
}

/// The safety plane itself disabled: the engine treats it like any layer. A
/// frame without the bar latches, the bar's buffer is released, and the
/// producer plane stays on screen. Nothing marks the bar as special, so
/// keeping it on is the client's duty, not the engine's. The bar comes back
/// with the next frame that carries it.
#[test]
fn safety_plane_disabled_is_allowed_and_released() {
    let mut e = world();
    let mut t = Tally::default();
    present(&mut e, &scene(Some(APP0), SAFE0)).unwrap();
    t.vsync(&mut e);

    let mut app_only = Layer::new(APP0, rect(PANEL), rect(PANEL), 0);
    app_only.blend = BlendMode::Opaque;
    let s = present(&mut e, &[app_only]).unwrap();
    assert_eq!(t.vsync(&mut e), [presented(s), released(SAFE0)]);
    let on: Vec<BufferId> = scanout(&e).into_iter().map(|(_, b)| b).collect();
    assert_eq!(on, [APP0]);
    assert_eq!(e.buffer_state(SAFE0), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(APP0), Some(BufferState::Scanning));

    let s = present(&mut e, &scene(Some(APP0), SAFE1)).unwrap();
    assert_eq!(t.vsync(&mut e), [presented(s)]);
    let on: Vec<BufferId> = scanout(&e).into_iter().map(|(_, b)| b).collect();
    assert_eq!(on, [APP0, SAFE1]);
    assert_eq!(e.backend().commit_count(), 3);
    assert_eq!(t.latched, 3);
    assert_eq!(t.released, [SAFE0]);
}
